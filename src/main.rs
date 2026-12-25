mod cli;

use std::path::{PathBuf, Path};
use id3::{Tag, TagLike, v1};


struct Metadata {
    title: Option<String>,
    artist: Vec<String>,
    album: Option<String>,
    album_artist: Option<String>,
    genre: Vec<String>,
    year: Option<String>,
    disc: Option<u32>,
    total_discs: Option<u32>,
    track: Option<u32>,
    total_tracks: Option<u32>,
}
impl Metadata {
    fn from_path(p: &Path) -> Self {
        let mut title = None;
        let mut artist = Vec::new();
        let mut album = None;
        let mut album_artist = None;
        let mut genre = Vec::new();
        let mut year = None;
        let mut disc = None;
        let mut total_discs = None;
        let mut track = None;
        let mut total_tracks = None;

        if let Ok(v1) = v1::Tag::read_from_path(p) {
            if let Some(g) = v1.genre() {
                genre.push(g.to_string());
            }
            artist.push(v1.artist);

            title = Some(v1.title);
            album = Some(v1.album);
            year = Some(v1.year);
            track = v1.track.map(|t| t.into());
        }
        if let Ok(v2) = Tag::read_from_path(p) {
            if let Some(artists) = v2.artists() {
                artist = artists.into_iter().map(String::from).collect();
            }
            genre = v2.genres_parsed().into_iter().map(String::from).collect();

            title = v2.title().map(String::from);
            album = v2.album().map(String::from);
            album_artist = v2.album_artist().map(String::from);
            year = v2.year().map(|y| y.to_string());
            disc = v2.disc();
            total_discs = v2.total_discs();
            track = v2.track();
            total_tracks = v2.total_tracks();
        }

        Self {
            title, artist, album, album_artist, genre,
            year, disc, total_discs, track, total_tracks,
        }
    }

    fn is_none(&self) -> bool {
        self.title.is_none()
            && self.artist.is_empty()
            && self.album.is_none()
            && self.album_artist.is_none()
            && self.genre.is_empty()
            && self.year.is_none()
            && self.disc.is_none()
            && self.total_discs.is_none()
            && self.track.is_none()
            && self.total_tracks.is_none()
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args = cli::Args::parse()?;
    let inputs = collect_inputs(&args.inputs, args.recursive)?;
    if inputs.is_empty() {
        return Err("There's no valid inputs!".into());
    }

    for (index, song) in inputs.iter().enumerate() {
        if inputs.len() > 1 && (args.show_id3v1 || !args.get.is_empty()) {
            if index > 0 {
                if args.show_id3v1 {
                    print!("\n\n");
                } else {
                    println!();
                }
            }
            println!("Song: {:?}", song);
        }

        if args.show_id3v1 {
            print_id3v1_meta(song);
        }
        if args.remove_id3v1 {
            match id3::v1::Tag::remove_from_path(song) {
                Ok(_) => {},
                Err(e) => eprintln!("Error while removing id3v1 from {:?}: {e}", song),
            }
        }


        if args.get.is_empty() && args.set.is_empty() {
            if args.remove_id3v2
            && let Err(e) = Tag::remove_from_path(song) {
                eprintln!("Song {:?} error: {e}", song);
            } else if !args.rename.is_empty() {
                rename(song, &args.rename);
            }
            continue;
        }

        let mut tag = if args.force_set {
            Tag::new()
        } else {
            match Tag::read_from_path(song) {
                Ok(t) => t,
                Err(e) => {
                    eprintln!("Song {:?} error: {e}", song);
                    continue;
                },
            }
        };
        if !args.get.is_empty() {
            if args.show_id3v1 {
                println!();
            }
            println!("{} tags:", tag.version());
            print_meta(&tag, &args.get);
        }
        if !args.set.is_empty() {
            write_metadata(&mut tag, &args.set);
            if let Err(e) = tag.write_to_path(song, tag.version()) {
                eprintln!("Song {:?} error: {e}", song);
            }
        }

        if !args.rename.is_empty() {
            rename(song, &args.rename);
        }
    }

    if args.count {
        println!("\nSongs total: {}", inputs.len());
    }


    Ok(())
}

enum MetadataKeyword {
    Title,
    Artist,
    Album,
    AlbumArtist,
    Genre,
    Year,
    Disc,
    TotalDiscs,
    Track,
    TotalTracks,
}
impl MetadataKeyword {
    fn all() -> Vec<MetadataKeyword> {
        vec![
            Self::Title,
            Self::Artist,
            Self::Album,
            Self::AlbumArtist,
            Self::Genre,
            Self::Year,
            Self::Disc,
            Self::TotalDiscs,
            Self::Track,
            Self::TotalTracks,
        ]
    }

    fn value(&self, meta: &Metadata, artists: &MultipleValues, genres: &MultipleValues) -> Option<String> {
        match self {
            Self::Artist => match artists {
                MultipleValues::First => meta.artist.first().cloned(),
                MultipleValues::All => {
                    if meta.artist.is_empty() {
                        None
                    } else {
                        Some(meta.artist.join("; "))
                    }
                },
            },
            Self::Genre => match genres {
                MultipleValues::First => meta.genre.first().cloned(),
                MultipleValues::All => {
                    if meta.genre.is_empty() {
                        None
                    } else {
                        Some(meta.genre.join(" "))
                    }
                },
            },

            Self::Title => meta.title.clone(),
            Self::Album => meta.album.clone(),
            Self::AlbumArtist => meta.album_artist.clone(),
            Self::Year => meta.year.clone(),
            Self::Disc => meta.disc.map(|v| v.to_string()),
            Self::TotalDiscs => meta.total_discs.map(|v| v.to_string()),
            Self::Track => meta.track.map(|v| v.to_string()),
            Self::TotalTracks => meta.total_tracks.map(|v| v.to_string()),
        }
    }
}
impl std::fmt::Display for MetadataKeyword {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let s = match self {
            Self::Title => "title",
            Self::Artist => "artist",
            Self::Album => "album",
            Self::AlbumArtist => "album-artist",
            Self::Genre => "genre",
            Self::Year => "year",
            Self::Disc => "disc",
            Self::TotalDiscs => "total-discs",
            Self::Track => "track",
            Self::TotalTracks => "total-tracks",
        };
        write!(f, "{s}")
    }
}

enum MultipleValues {
    First,
    All,
}
const FORBIDDEN_CHARS: [char; 10] = ['<', '>', ':', '/', '\\', '|', '?', '*', '`', '"'];

// template format: base/path:{meta-field} - {maybe-field<text before}/{and-another}:flags
fn rename(song: &Path, raw_template: &str) {
    let meta = Metadata::from_path(song);
    if meta.is_none() {
        eprintln!("Song {:?}, cannot read metadata!", song);
        return;
    }

    let first_index = match raw_template.find(':') {
        Some(i) => i,
        None => {
            eprintln!("Song {:?}, malformed template!", song);
            return;
        }
    };

    let base_s = if raw_template.starts_with('~')
    && let Some(home) = std::env::home_dir() {
        home.to_string_lossy().to_string() + &raw_template[1..first_index]
    } else {
        String::from(&raw_template[..first_index])
    };

    let base_path = match PathBuf::from(&base_s).canonicalize() {
        Ok(p) => p,
        Err(e) => {
            eprintln!("Song {:?}, invalid base path {:?}: {e}!", song, base_s);
            return;
        }
    };

    let (template, flags) = if let Some(last_index) = raw_template.rfind(':') && last_index > first_index {
        (
            String::from(&raw_template[first_index + 1..last_index]),
            raw_template[last_index + 1..].split(',').collect()
        )
    } else {
        (
            String::from(&raw_template[first_index + 1..]),
            Vec::new()
        )
    };

    // flags
    let force = flags.contains(&"f");
    let dry_run = flags.contains(&"d");
    let artists = if flags.contains(&"a=first") {
        MultipleValues::First
    } else {
        MultipleValues::All
    };
    let genres = if flags.contains(&"g=all") {
        MultipleValues::All
    } else {
        MultipleValues::First
    };

    let mut s = String::new();
    parse_template(
        &mut s,
        &template.chars().collect::<Vec<char>>(),
        &mut 0,
        (&meta, &artists, &genres)
    );

    s.push_str(".mp3");
    let path = base_path.join(&s);
    if path.is_dir() || (path.exists() && !force) {
        return;
    }

    if path == song {
        return;
    }

    if dry_run {
        println!("{:?}", path);
        if path.exists() {
            println!("Such path is already exists!");
        }
        return;
    }

    use std::fs;
    #[allow(clippy::collapsible_if)]
    if path.is_file() || path.is_symlink() {
        if let Err(e) = fs::remove_file(&path) {
            eprintln!("Song {:?}, cannot remove exitsing file on target path: {e}!", song);
            return;
        }
    }
    if let Err(e) = fs::create_dir_all(path.parent().unwrap_or(&path)) {
        eprintln!("Song {:?}, cannot create dirs for new path: {e}!", song);
        return;
    }
    if let Err(e) = fs::copy(song, &path) {
        eprintln!("Song {:?}, cannot copy song to new path: {e}!", song);
        return;
    }
    if let Err(e) = fs::remove_file(song) {
        eprintln!("Song {:?}, cannot remove song on old path after copying: {e}!", song);
        #[allow(clippy::needless_return)]
        return;
    }
}
fn parse_template(
    s: &mut String,
    template: &[char],
    index: &mut usize,
    triple: (&Metadata, &MultipleValues, &MultipleValues),
) {
    let mut current = String::new();
    let mut in_keyword = false;
    let keywords = MetadataKeyword::all();
    while let Some(c) = template.get(*index) {
        *index += 1;
        match *c {
            '}' if in_keyword => {
                for keyword in &keywords {
                    let k = keyword.to_string();
                    if !current.starts_with(&k) {
                        continue;
                    }
                    let value = keyword.value(triple.0, triple.1, triple.2);

                    let additional = &current[k.len()..];
                    if additional.is_empty() {
                        if let Some(v) = value {
                            s.push_str(&v.replace(FORBIDDEN_CHARS, "_"));
                        }
                        break;
                    }

                    let mut before = String::new();
                    if let Some(i) = additional.find('<') {
                        let all = &additional[i + 1..];
                        if let Some(e) = all.find('>') {
                            before.push_str(&all[..e]);
                        } else {
                            before.push_str(all);
                        }
                    }

                    let mut after = String::new();
                    if let Some(i) = additional.find('>') {
                        let all = &additional[i + 1..];
                        if let Some(e) = all.find('<') {
                            after.push_str(&all[..e]);
                        } else {
                            after.push_str(all);
                        }
                    }

                    if let Some(v) = value {
                        s.push_str(&before);
                        s.push_str(&v.replace(FORBIDDEN_CHARS, "_"));
                        s.push_str(&after);
                    }
                    break;
                }

                in_keyword = false;
                current.clear();
            },
            '}' => {
                *index -= 1;
                break;
            },
            '{' => in_keyword = true,
            c if in_keyword => {
                current.push(c);
                if c == '<' || c == '>' {
                    parse_template(&mut current, template, index, triple);
                }
            },
            c => s.push(c),
        }
    }
}

fn print_id3v1_meta(song: &Path) {
    let tag = match v1::Tag::read_from_path(song) {
        Ok(t) => t,
        Err(e) => {
            eprintln!("Song {:?} error: {e}", song);
            return;
        },
    };

    println!("ID3v1 tags:");
    println!("title: {}", tag.title);
    println!("artist: {}", tag.artist);
    println!("album: {}", tag.album);
    println!("year: {}", tag.year);
    if let Some(n) = tag.track {
        println!("track number: {n}");
    }
    if let Some(g) = tag.genre() {
        println!("genre: {g}");
    }
}

fn print_meta<T: TagLike>(tag: &T, get_entries: &[cli::MetadataEntry]) {
    for entry in get_entries {
        use cli::MetadataEntry as ME;

        match entry {
            ME::Title(_) => if let Some(t) = tag.title() {
                println!("title: {t}");
            },

            ME::Artist(_) => if let Some(artists) = tag.artists() && !artists.is_empty() {
                print!("artist: ");
                for (i, a) in artists.iter().enumerate() {
                    print!("{a}");
                    if i != artists.len() - 1 {
                        print!("; ");
                    } else {
                        println!();
                    }
                }
            },

            ME::Album(_) => if let Some(a) = tag.album() {
                println!("album: {a}");
            },

            ME::AlbumArtist(_) => if let Some(a) = tag.album_artist() {
                println!("album artist: {a}");
            },

            ME::Genre(_) => if let genres = tag.genres_parsed() && !genres.is_empty() {
                print!("genre: ");
                for (i, g) in genres.iter().enumerate() {
                    print!("{g}");
                    if i != genres.len() - 1 {
                        print!(" ");
                    } else {
                        println!();
                    }
                }
            },

            ME::Year(_) => if let Some(y) = tag.year() {
                println!("year: {y}");
            },

            ME::Disc(_, _) => if let Some(d) = tag.disc() {
                if let Some(t) = tag.total_discs() {
                    println!("disc: {d}/{t}");
                } else {
                    println!("disc: {d}");
                }
            },

            ME::Track(_, _) => if let Some(n) = tag.track() {
                if let Some(t) = tag.total_tracks() {
                    println!("track: {n}/{t}");
                } else {
                    println!("track: {n}");
                }
            },
        }
    }
}

fn write_metadata<T: TagLike>(tag: &mut T, set_entries: &[cli::MetadataEntry]) {
    let mut artists = Vec::new();
    let mut genres = Vec::new();

    for entry in set_entries {
        use cli::MetadataEntry as ME;

        match entry {
            ME::Title(Some(v)) => tag.set_title(v),
            ME::Title(None) => tag.remove_title(),

            ME::Artist(Some(v)) => artists.push(v),
            ME::Artist(None) => tag.remove_artist(),

            ME::Album(Some(v)) => tag.set_album(v),
            ME::Album(None) => tag.remove_album(),

            ME::AlbumArtist(Some(v)) => tag.set_album_artist(v),
            ME::AlbumArtist(None) => tag.remove_album_artist(),

            ME::Genre(Some(v)) => genres.push(v),
            ME::Genre(None) => tag.remove_genre(),

            ME::Year(Some(v)) => tag.set_year(*v),
            ME::Year(None) => tag.remove_year(),

            ME::Disc(None, None) => tag.remove_disc(),
            ME::Disc(Some(d), total) => {
                tag.set_disc(*d);
                if let Some(t) = total {
                    tag.set_total_discs(*t);
                } else {
                    tag.remove_total_discs();
                }
            },

            ME::Track(None, None) => tag.remove_track(),
            ME::Track(Some(n), total) => {
                tag.set_track(*n);
                if let Some(t) = total {
                    tag.set_total_tracks(*t);
                } else {
                    tag.remove_total_tracks();
                }
            },

            _ => {},
        }
    }

    if !artists.is_empty() {
        tag.set_text_values("TPE1", artists);
    }
    if !genres.is_empty() {
        tag.set_text_values("TCON", genres);
    }
}

fn collect_inputs(i: &[String], recursive: bool) -> std::io::Result<Vec<PathBuf>> {
    let mut inputs = Vec::new();
    for s in i {
        let p = PathBuf::from(s).canonicalize()?;
        if p.is_file() {
            if !inputs.contains(&p) && is_song(&p) {
                inputs.push(p);
            }
        } else if p.is_dir() {
            let mut in_dir_inputs = Vec::new();
            collect_from_dir(&p, &mut in_dir_inputs, recursive)?;
            for i in in_dir_inputs {
                if !inputs.contains(&i) {
                    inputs.push(i);
                }
            }
        }
    }

    
    Ok(inputs)
}

fn collect_from_dir(dir: &Path, inputs: &mut Vec<PathBuf>, recursive: bool) -> std::io::Result<()> {
    for entry in dir.read_dir()? {
        let path = entry?.path();
        if path.is_file() {
            if is_song(&path) {
                inputs.push(path);
            }
        } else if path.is_dir() && recursive {
            collect_from_dir(&path, inputs, recursive)?;
        }
    }

    Ok(())
}

fn is_song(path: &Path) -> bool {
    if let Some(ext) = path.extension().and_then(|e| e.to_str()) {
        ext.to_lowercase() == "mp3"
    } else {
        false
    }
}
