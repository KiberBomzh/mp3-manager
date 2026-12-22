use id3::{Tag, TagLike};


fn main() -> Result<(), Box<dyn std::error::Error>> {
    let path = std::env::args().nth(1).ok_or("Usage: mp3-manager <song.mp3>")?;
    let path = std::path::Path::new(&path);
    let tag = Tag::read_from_path(path)?;

    if let Some(a) = tag.artist() {
        println!("artist: {a}");
    }
    if let Some(t) = tag.title() {
        println!("title: {t}");
    }


    Ok(())
}
