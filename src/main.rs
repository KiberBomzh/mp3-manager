mod cli;

use std::path::{PathBuf, Path};
use id3::{Tag, TagLike};


fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args = cli::Args::parse()?;
    let inputs = collect_inputs(&args.inputs, args.recursive)?;
    if inputs.is_empty() {
        return Err("There's no valid inputs!".into());
    }

    for song in &inputs {
        if args.id3v1 {
            let tag = match id3::v1::Tag::read_from_path(song) {
                Ok(t) => t,
                Err(e) => {
                eprintln!("Song {:?} error: {e}", song);
                continue;
                },
            };
            if !args.get.is_empty() {
                if inputs.len() > 1 {
                    println!("\nSong: {:?}", song);
                }

                for entry in &args.get {
                    use cli::MetadataEntry as ME;

                    match entry {
                        ME::Title(_) => println!("title: {}", tag.title),

                        ME::Artist(_) => println!("artist: {}", tag.artist),

                        ME::Album(_) => println!("album: {}", tag.album),

                        ME::Year(_) => println!("year: {}", tag.year),

                        ME::Genre(_) => if let Some(g) = tag.genre() {
                            println!("genre: {g}");
                        },

                        ME::TrackNumber(_, _) => if let Some(n) = tag.track {
                            println!("track number: {n}");
                        },

                        _ => {},
                    }
                }
            }

        } else {
            let mut tag = match Tag::read_from_path(song) {
                Ok(t) => t,
                Err(e) => {
                    eprintln!("Song {:?} error: {e}", song);
                    continue;
                },
            };

            if !args.get.is_empty() {
                if inputs.len() > 1 {
                    println!("\nSong: {:?}", song);
                }
                print_meta(&tag, &args.get);
            }

            if !args.set.is_empty() {
                write_metadata(&mut tag, &args.set);
                if let Err(e) = tag.write_to_path(song, tag.version()) {
                    eprintln!("Song {:?} error: {e}", song);
                }
            }
        }

        if args.remove_id3v1 {
            match id3::v1::Tag::remove_from_path(song) {
                Ok(_) => {},
                Err(e) => eprintln!("Error while removing id3v1 from {:?}: {e}", song),
            }
        }
    }


    Ok(())
}

fn print_meta<T: TagLike>(tag: &T, get_entries: &[cli::MetadataEntry]) {
    for entry in get_entries {
        use cli::MetadataEntry as ME;

        match entry {
            ME::Title(_) => if let Some(t) = tag.title() {
                println!("title: {t}");
            },

            ME::Artist(_) => if let Some(a) = tag.artist() {
                println!("artist: {a}");
            },

            ME::Album(_) => if let Some(a) = tag.album() {
                println!("album: {a}");
            },

            ME::AlbumArtist(_) => if let Some(a) = tag.album_artist() {
                println!("album artist: {a}");
            },

            ME::Genre(_) => if let Some(g) = tag.genre() {
                println!("genre: {g}");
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

            ME::TrackNumber(_, _) => if let Some(n) = tag.track() {
                if let Some(t) = tag.total_tracks() {
                    println!("track number: {n}/{t}");
                } else {
                    println!("track number: {n}");
                }
            },
        }
    }
}

fn write_metadata<T: TagLike>(tag: &mut T, set_entries: &[cli::MetadataEntry]) {
    for entry in set_entries {
        use cli::MetadataEntry as ME;

        match entry {
            ME::Title(Some(v)) => tag.set_title(v),
            ME::Title(None) => tag.remove_title(),

            ME::Artist(Some(v)) => tag.set_artist(v),
            ME::Artist(None) => tag.remove_artist(),

            ME::Album(Some(v)) => tag.set_album(v),
            ME::Album(None) => tag.remove_album(),

            ME::AlbumArtist(Some(v)) => tag.set_album_artist(v),
            ME::AlbumArtist(None) => tag.remove_album_artist(),

            ME::Genre(Some(v)) => tag.set_genre(v),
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

            ME::TrackNumber(None, None) => tag.remove_track(),
            ME::TrackNumber(Some(n), total) => {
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
