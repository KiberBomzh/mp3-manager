mod cli;

use std::path::{PathBuf, Path};
use id3::{Tag, TagLike, v1};


const V1_STYLE: console::Style = console::Style::new().green().dim();
const V2_STYLE: console::Style = console::Style::new().blue();

fn log<T: std::fmt::Display>(s: T) {
    eprintln!("{}", console::style(s).yellow().for_stderr());
}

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

    is_title_v1: bool,
    is_artist_v1: bool,
    is_album_v1: bool,
    is_genre_v1: bool,
    is_year_v1: bool,
    is_track_v1: bool,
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

        let mut is_title_v1 = true;
        let mut is_artist_v1 = true;
        let mut is_album_v1 = true;
        let mut is_genre_v1 = true;
        let mut is_year_v1 = true;
        let mut is_track_v1 = true;

        if let Ok(v1) = v1::Tag::read_from_path(p) {
            if let Some(g) = v1.genre() {
                genre.push(g.to_string());
            }
            if !v1.artist.is_empty() {
                artist.push(v1.artist);
            }

            if !v1.title.is_empty() {
                title = Some(v1.title);
            }
            if !v1.album.is_empty() {
                album = Some(v1.album);
            }
            if !v1.year.is_empty() {
                year = Some(v1.year);
            }
            track = v1.track.map(|t| t.into());
        }
        if let Ok(v2) = Tag::read_from_path(p) {
            if let Some(artists) = v2.artists() {
                artist = artists.into_iter().map(String::from).collect();
                is_artist_v1 = false;
            }
            let genres: Vec<String> = v2.genres_parsed().into_iter().map(String::from).collect();
            if !genres.is_empty() {
                genre = genres;
                is_genre_v1 = false;
            }

            if let Some(t) = v2.title().map(String::from) {
                title = Some(t);
                is_title_v1 = false;
            }
            if let Some(a) = v2.album().map(String::from) {
                album = Some(a);
                is_album_v1 = false;
            }
            if let Some(a) = v2.album_artist().map(String::from) {
                album_artist = Some(a);
            }
            if let Some(y) = v2.year().map(|y| y.to_string()) {
                year = Some(y);
                is_year_v1 = false;
            }
            if let Some(d) = v2.disc() {
                disc = Some(d);
            }
            if let Some(t) = v2.total_discs() {
                total_discs = Some(t);
            }
            if let Some(t) = v2.track() {
                track = Some(t);
                is_track_v1 = false;
            }
            if let Some(t) = v2.total_tracks() {
                total_tracks = Some(t);
            }
        }

        Self {
            title, artist, album, album_artist, genre,
            year, disc, total_discs, track, total_tracks,
            is_title_v1, is_artist_v1, is_album_v1, is_genre_v1, is_year_v1, is_track_v1,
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

    fn print(&self) {
        if let Some(t) = &self.title {
            println!("{}: {t}", 
                if self.is_title_v1 {
                    V1_STYLE.apply_to("title")
                } else {
                    V2_STYLE.apply_to("title")
                }
            );
        }
        if !self.artist.is_empty() {
            print!("{}: ", 
                if self.is_artist_v1 {
                    V1_STYLE.apply_to("artist")
                } else {
                    V2_STYLE.apply_to("artist")
                }
            );
            for (i, a) in self.artist.iter().enumerate() {
                print!("{a}");
                if i != self.artist.len() - 1 {
                    print!("{} ", console::style(";").dim());
                } else {
                    println!();
                }
            }
        }
        if let Some(a) = &self.album {
            println!("{}: {a}",
                if self.is_album_v1 {
                    V1_STYLE.apply_to("album")
                } else {
                    V2_STYLE.apply_to("album")
                }
            );
        }
        if let Some(a) = &self.album_artist {
            println!("{}: {a}", V2_STYLE.apply_to("album artist"));
        }
        if !self.genre.is_empty() {
            print!("{}: ",
                if self.is_genre_v1 {
                    V1_STYLE.apply_to("genre")
                } else {
                    V2_STYLE.apply_to("genre")
                }
            );
            for (i, g) in self.genre.iter().enumerate() {
                print!("{g}");
                if i != self.genre.len() - 1 {
                    print!(" ");
                } else {
                    println!();
                }
            }
        }
        if let Some(y) = &self.year {
            println!("{}: {y}",
                if self.is_year_v1 {
                    V1_STYLE.apply_to("year")
                } else {
                    V2_STYLE.apply_to("year")
                }
            );
        }
        if let Some(d) = self.disc {
            print!("{}: ", V2_STYLE.apply_to("disc"));
            if let Some(t) = self.total_discs {
                println!("{d}/{t}");
            } else {
                println!("{d}");
            }
        }
        if let Some(n) = self.track {
            print!("{}: ",
                if self.is_track_v1 {
                    V1_STYLE.apply_to("track")
                } else {
                    V2_STYLE.apply_to("track")
                }
            );
            if let Some(t) = self.total_tracks {
                println!("{n}/{t}");
            } else {
                println!("{n}");
            }
        }
    }
}

fn main() {
    if let Err(e) = run() {
        eprintln!("{}", console::style(e).red().for_stderr());
    }
}
fn run() -> Result<(), Box<dyn std::error::Error>> {
    let args = cli::Args::parse()?;
    let inputs = collect_inputs(&args.inputs, args.recursive)?;
    if inputs.is_empty() {
        return Err("There's no valid inputs!".into());
    }

    match args.command {
        cli::Command::Print => {
            for (index, song) in inputs.iter().enumerate() {
                if inputs.len() > 1 {
                    if index > 0 {
                        if args.v1 && args.v2 {
                            print!("\n\n");
                        } else {
                            println!();
                        }
                    }
                    println!("Song: {:?}", console::style(song).magenta());
                }

                if args.v1 {
                    print_id3v1_meta(song);
                    if args.v2 {
                        println!();
                    }
                }
                if args.v2 {
                    print_id3v2_meta(song);
                }

                if !args.v1 && !args.v2 {
                    let meta = Metadata::from_path(song);
                    meta.print();
                }
            }
        },

        cli::Command::Set => {
            if !args.entries.is_empty() {
                for song in inputs {
                    let mut tag = if args.force {
                        Tag::new()
                    } else {
                        match Tag::read_from_path(&song) {
                            Ok(t) => t,
                            Err(e) => {
                                log(format!("Cannot read ID3v2 from song {:?}: {e}", song));
                                continue;
                            },
                        }
                    };

                    let mut artists = Vec::new();
                    let mut genres = Vec::new();
                    for entry in &args.entries {
                        use cli::MetadataEntry as ME;
                        let mut local: Option<ME> = None;
                        if args.interactive {
                            fn dialog(prompt: &str, initial_text: &str) -> dialoguer::Result<String> {
                                dialoguer::Input::<String>::new()
                                    .with_prompt(prompt)
                                    .with_initial_text(initial_text)
                                    .interact_text()
                            }

                            match entry {
                                ME::Title(None) => {
                                    let title = tag.title().unwrap_or("");
                                    let new_title = dialog("title", title)?;
                                    local = Some(ME::Title(Some(new_title)));
                                },

                                ME::Artist(None) => {
                                    let artists_in_tag = tag.artists().unwrap_or(Vec::new());
                                    for artist in &artists_in_tag {
                                        let new_artist = dialog("artist", artist)?;
                                        artists.push(new_artist);
                                    }
                                    if artists_in_tag.is_empty() {
                                        let new_artist = dialog("artist", "")?;
                                        local = Some(ME::Artist(Some(new_artist)));
                                    } else {
                                        continue;
                                    }
                                },

                                ME::Genre(None) => {
                                    let genres_in_tag = tag.genres_parsed();
                                    for genre in &genres_in_tag {
                                        let new_genre = dialog("genre", genre)?;
                                        genres.push(new_genre);
                                    }
                                    if genres_in_tag.is_empty() {
                                        let new_genre = dialog("genre", "")?;
                                        local = Some(ME::Genre(Some(new_genre)));
                                    } else {
                                        continue;
                                    }
                                },

                                ME::Album(None) => {
                                    let album = tag.album().unwrap_or("");
                                    let new_album = dialog("album", album)?;
                                    local = Some(ME::Album(Some(new_album)));
                                },

                                ME::AlbumArtist(None) => {
                                    let album_artist = tag.album_artist().unwrap_or("");
                                    let new_artist = dialog("album-artist", album_artist)?;
                                    local = Some(ME::AlbumArtist(Some(new_artist)));
                                },

                                ME::Year(None) => {
                                    let year = tag.year()
                                        .map(|y| y.to_string())
                                        .unwrap_or(String::new());
                                    let new_year = dialoguer::Input::<i32>::new()
                                        .with_prompt("year")
                                        .with_initial_text(year)
                                        .interact_text()?;
                                    local = Some(ME::Year(Some(new_year)));
                                },

                                ME::Disc(None, None) => {
                                    let disc = tag.disc()
                                        .map(|d| d.to_string())
                                        .unwrap_or(String::new());
                                    let total = tag.total_discs()
                                        .map(|t| t.to_string())
                                        .unwrap_or(String::new());

                                    let new_disc = dialoguer::Input::<u32>::new()
                                        .with_prompt("disc")
                                        .with_initial_text(disc)
                                        .interact_text()?;
                                    let new_total = dialoguer::Input::<String>::new()
                                        .with_prompt("total")
                                        .with_initial_text(total)
                                        .validate_with(|input: &String| -> Result<(), &str> {
                                            if input.is_empty() {
                                                Ok(())
                                            } else if input.parse::<u32>().is_err() {
                                                Err("cannot parse input into integer")
                                            } else {
                                                Ok(())
                                            }
                                        }).allow_empty(true)
                                        .interact_text()?;

                                    local = Some(ME::Disc(Some(new_disc), new_total.parse().ok()));
                                },

                                ME::Track(None, None) => {
                                    let track = tag.track()
                                        .map(|t| t.to_string())
                                        .unwrap_or(String::new());
                                    let total = tag.total_tracks()
                                        .map(|t| t.to_string())
                                        .unwrap_or(String::new());

                                    let new_track = dialoguer::Input::<u32>::new()
                                        .with_prompt("track")
                                        .with_initial_text(track)
                                        .interact_text()?;
                                    let new_total = dialoguer::Input::<String>::new()
                                        .with_prompt("total")
                                        .with_initial_text(total)
                                        .validate_with(|input: &String| -> Result<(), &str> {
                                            if input.is_empty() {
                                                Ok(())
                                            } else if input.parse::<u32>().is_err() {
                                                Err("cannot parse input into integer")
                                            } else {
                                                Ok(())
                                            }
                                        }).allow_empty(true)
                                        .interact_text()?;

                                    local = Some(ME::Track(Some(new_track), new_total.parse().ok()));
                                },

                                _ => {},
                            }
                        }

                        let to_apply = local.as_ref().unwrap_or(entry);
                        match to_apply {
                            ME::Title(Some(v)) => tag.set_title(v),
                            ME::Artist(Some(v)) => artists.push(v.clone()),
                            ME::Album(Some(v)) => tag.set_album(v),
                            ME::AlbumArtist(Some(v)) => tag.set_album_artist(v),
                            ME::Genre(Some(v)) => genres.push(v.clone()),
                            ME::Year(Some(v)) => tag.set_year(*v),
                            ME::Disc(Some(d), total) => {
                                tag.set_disc(*d);
                                if let Some(t) = total {
                                    tag.set_total_discs(*t);
                                } else {
                                    tag.remove_total_discs();
                                }
                            },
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

                    if let Err(e) = tag.write_to_path(&song, tag.version()) {
                        log(format!("Cannot write ID3v2 to song {:?}: {e}", song));
                        continue;
                    }
                }
            }
        },

        cli::Command::Remove => {
            for song in inputs {
                if !args.entries.is_empty() {
                    let mut tag = match Tag::read_from_path(&song) {
                        Ok(t) => t,
                        Err(e) => {
                            log(format!("Cannot read ID3v2 from song {:?}: {e}", song));
                            continue;
                        },
                    };
                    for entry in &args.entries {
                        use cli::MetadataEntry as ME;
                        match entry {
                            ME::Title(None) => tag.remove_title(),
                            ME::Artist(None) => tag.remove_artist(),
                            ME::Album(None) => tag.remove_album(),
                            ME::AlbumArtist(None) => tag.remove_album_artist(),
                            ME::Genre(None) => tag.remove_genre(),
                            ME::Year(None) => tag.remove_year(),
                            ME::Disc(None, None) => {
                                tag.remove_disc();
                                tag.remove_total_discs();
                            },
                            ME::Track(None, None) => {
                                tag.remove_track();
                                tag.remove_total_tracks();
                            },

                            _ => {},
                        }
                    }
                    if let Err(e) = tag.write_to_path(&song, tag.version()) {
                        log(format!("Cannot write ID3v2 to song {:?}: {e}", song));
                        continue;
                    }
                }

                if args.v1 {
                    match v1::Tag::remove_from_path(&song) {
                        Ok(_) => {},
                        Err(e) => log(format!("Error while removing id3v1 from {:?}: {e}", song)),
                    }
                }
                if args.v2 {
                    match Tag::remove_from_path(&song) {
                        Ok(_) => {},
                        Err(e) => log(format!("Error while removing id3v2 from {:?}: {e}", song)),
                    }
                }
            }
        },

        cli::Command::Rename => {
            let path = match PathBuf::from(args.base_path).canonicalize() {
                Ok(p) => p,
                Err(e) => {
                    return Err( format!("Invalid base-path: {e}").into() );
                },
            };
            for song in inputs {
                if let Err(e) = rename(&song, &path, &args.template, args.force) {
                    log(format!("Song {:?} error: {e}", song));
                }
            }
        },

        cli::Command::Count => println!("Total songs: {}", inputs.len()),
    }


    Ok(())
}

enum MetadataKeyword {
    Artists,
    Genres,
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
            Self::Artists,
            Self::Genres,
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

    fn value(&self, meta: &Metadata, separator: Option<&str>) -> Option<String> {
        match self {
            Self::Artists => {
                if meta.artist.is_empty() {
                    None
                } else {
                    Some(meta.artist.join(separator.unwrap_or("; ")))
                }
            },
            Self::Artist => meta.artist.first().cloned(),

            Self::Genres => {
                if meta.genre.is_empty() {
                    None
                } else {
                    Some(meta.genre.join(separator.unwrap_or(" ")))
                }
            },
            Self::Genre => meta.genre.first().cloned(),

            Self::Title => meta.title.clone(),
            Self::Album => meta.album.clone(),
            Self::AlbumArtist => meta.album_artist.clone(),
            Self::Year => meta.year.clone(),
            Self::TotalDiscs => meta.total_discs.map(|v| v.to_string()),
            Self::TotalTracks => meta.total_tracks.map(|v| v.to_string()),
            
            Self::Disc => if let Some(d) = meta.disc {
                if let Some(t) = meta.total_discs {
                    Some(Self::with_padding(&d.to_string(), &t.to_string()))
                } else {
                    Some(d.to_string())
                }
            } else { None },

            Self::Track => if let Some(n) = meta.track {
                if let Some(t) = meta.total_tracks {
                    Some(Self::with_padding(&n.to_string(), &t.to_string()))
                } else {
                    Some(n.to_string())
                }
            } else { None },
        }
    }

    fn with_padding(number: &str, total: &str) -> String {
        format!("{}{number}", "0".repeat(total.len() - number.len()))
    }
}
impl std::fmt::Display for MetadataKeyword {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let s = match self {
            Self::Title => "title",
            Self::Artist => "artist",
            Self::Artists => "artists",
            Self::Album => "album",
            Self::AlbumArtist => "album-artist",
            Self::Genre => "genre",
            Self::Genres => "genres",
            Self::Year => "year",
            Self::Disc => "disc",
            Self::TotalDiscs => "total-discs",
            Self::Track => "track",
            Self::TotalTracks => "total-tracks",
        };
        write!(f, "{s}")
    }
}

const FORBIDDEN_CHARS: [char; 10] = ['<', '>', ':', '/', '\\', '|', '?', '*', '`', '"'];

// template format: {artists & <(>)}{album</>/{track>. {total-tracks>.}} - }{title}
fn rename(song: &Path, base_path: &Path, template: &str, force: bool) -> Result<(), String> {
    let meta = Metadata::from_path(song);
    if meta.is_none() {
        return Err( "cannot read metadata!".into() );
    }

    let mut s = String::new();
    parse_template(
        &mut s,
        &template.chars().collect::<Vec<char>>(),
        &mut 0,
        &meta,
    );

    s.push_str(".mp3");
    let path = base_path.join(&s);
    if path.is_dir() || (path.exists() && !force) {
        return Err( format!("path: {:?} is already exists or is directory", path) );
    }

    if path == song {
        return Ok(());
    }

    if !force { // dry-run
        println!("{:?}", path);
        return Ok(());
    }

    use std::fs;
    #[allow(clippy::collapsible_if)]
    if path.is_file() || path.is_symlink() {
        if let Err(e) = fs::remove_file(&path) {
            return Err( format!("cannot remove exitsing file on target path: {e}") );
        }
    }
    if let Err(e) = fs::create_dir_all(path.parent().unwrap_or(&path)) {
        return Err( format!("cannot create dirs for new path: {e}") );
    }
    if let Err(e) = fs::copy(song, &path) {
        return Err( format!("cannot copy song to new path: {e}") );
    }
    if let Err(e) = fs::remove_file(song) {
        return Err( format!("cannot remove song at old path after copying: {e}") );
    }

    Ok(())
}
fn parse_template(
    s: &mut String,
    template: &[char],
    index: &mut usize,
    meta: &Metadata,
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

                    let additional = &current[k.len()..];
                    if additional.is_empty() {
                        if let Some(v) = keyword.value(meta, None) {
                            s.push_str(&v.replace(FORBIDDEN_CHARS, "_"));
                        }
                        break;
                    }

                    let separator = {
                        let start = additional.find('<');
                        let end = additional.find('>');
                        if let Some(s) = start && let Some(e) = end {
                            if e > s {
                                Some(&additional[..s])
                            } else {
                                Some(&additional[..e])
                            }
                        } else if let Some(s) = start {
                            Some(&additional[..s])
                        } else if let Some(e) = end {
                            Some(&additional[..e])
                        } else {
                            Some(additional)
                        }
                    }.filter(|s| !s.is_empty());
                    let value = keyword.value(meta, separator);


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
                    parse_template(&mut current, template, index, meta);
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
            log(format!("Song {:?} error: cannot read id3v1 metadata: {e}", song));
            return;
        },
    };

    println!("ID3v1 tags:");
    println!("{}: {}", V1_STYLE.apply_to("title"), tag.title);
    println!("{}: {}", V1_STYLE.apply_to("artist"), tag.artist);
    println!("{}: {}", V1_STYLE.apply_to("album"), tag.album);
    println!("{}: {}", V1_STYLE.apply_to("year"), tag.year);
    if let Some(n) = tag.track {
        println!("{}: {n}", V1_STYLE.apply_to("track"));
    }
    if let Some(g) = tag.genre() {
        println!("{}: {g}", V1_STYLE.apply_to("genre"));
    }
}

fn print_id3v2_meta(song: &Path) {
    let tag = match Tag::read_from_path(song) {
        Ok(t) => t,
        Err(e) => {
            log(format!("Song {:?} error: cannot read id3v2 metadata: {e}", song));
            return;
        }
    };

    println!("{} tags:", tag.version());
    if let Some(t) = tag.title() {
        println!("{}: {t}", V2_STYLE.apply_to("title"));
    }
    if let Some(artists) = tag.artists() && !artists.is_empty() {
        print!("{}: ", V2_STYLE.apply_to("artist"));
        for (i, a) in artists.iter().enumerate() {
            print!("{a}");
            if i != artists.len() - 1 {
                print!("; ");
            } else {
                println!();
            }
        }
    }
    if let Some(a) = tag.album() {
        println!("{}: {a}", V2_STYLE.apply_to("album"));
    }
    if let Some(a) = tag.album_artist() {
        println!("{}: {a}", V2_STYLE.apply_to("album artist"));
    }
    if let genres = tag.genres_parsed() && !genres.is_empty() {
        print!("{}: ", V2_STYLE.apply_to("genre"));
        for (i, g) in genres.iter().enumerate() {
            print!("{g}");
            if i != genres.len() - 1 {
                print!(" ");
            } else {
                println!();
            }
        }
    }
    if let Some(y) = tag.year() {
        println!("{}: {y}", V2_STYLE.apply_to("year"));
    }
    if let Some(d) = tag.disc() {
        print!("{}: ", V2_STYLE.apply_to("disc"));
        if let Some(t) = tag.total_discs() {
            println!("{d}/{t}");
        } else {
            println!("{d}");
        }
    }
    if let Some(n) = tag.track() {
        print!("{}: ", V2_STYLE.apply_to("track"));
        if let Some(t) = tag.total_tracks() {
            println!("{n}/{t}");
        } else {
            println!("{n}");
        }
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
