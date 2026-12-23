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
        let tag = match Tag::read_from_path(song) {
            Ok(t) => t,
            Err(e) => {
                eprintln!("Song {:?} error: {}", song, e);
                continue;
            },
        };

        if !args.get.is_empty() && inputs.len() > 1 {
            println!("Song: {:?}", song);
        }
        for entry in &args.get {
            use cli::MetadataEntry as ME;

            match entry {
                ME::Title(_) => if let Some(a) = tag.artist() {
                    println!("artist: {a}");
                },

                ME::Artist(_) => if let Some(t) = tag.title() {
                    println!("title: {t}");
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

                ME::TrackNumber(_) => if let Some(n) = tag.track() {
                    println!("track number: {n}");
                },
            }
        }
    }


    Ok(())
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
