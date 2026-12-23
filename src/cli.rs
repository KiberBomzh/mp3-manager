pub enum MetadataEntry {
    Title(Option<String>),
    Artist(Option<String>),
    Album(Option<String>),
    AlbumArtist(Option<String>),
    Genre(Option<String>),
    Year(Option<usize>),
    TrackNumber(Option<usize>),
    // Lyricist,
    // Lyrics,
}
impl MetadataEntry {
    fn from(s: &str) -> Option<Self> {
        if let Some(i) = s.find(':') {
            let field_s = &s[0..i];
            let value_s = &s[i..];
            match field_s {
                "title" => Some( Self::Title(Some(value_s.to_string())) ),
                "artist" => Some( Self::Artist(Some(value_s.to_string())) ),
                "album" => Some( Self::Album(Some(value_s.to_string())) ),
                "album-artist" => Some( Self::AlbumArtist(Some(value_s.to_string())) ),
                "genre" => Some( Self::Genre(Some(value_s.to_string())) ),
                "year" => Some( Self::Year(value_s.parse().ok()) ),
                "track-number" => Some( Self::TrackNumber(value_s.parse().ok()) ),
                _ => None,
            }
        } else {
            match s {
                "title" => Some(Self::Title(None)),
                "artist" => Some(Self::Artist(None)),
                "album" => Some(Self::Album(None)),
                "album-artist" => Some(Self::AlbumArtist(None)),
                "genre" => Some(Self::Genre(None)),
                "year" => Some(Self::Year(None)),
                "track-number" => Some(Self::TrackNumber(None)),
                _ => None,
            }
        }
    }
}

pub struct Args {
    pub inputs: Vec<String>,
    pub recursive: bool,
    // pub pipe: bool,

    pub get: Vec<MetadataEntry>,
}

impl Args {
    pub fn parse() -> Result<Self, lexopt::Error> {
        use lexopt::prelude::*;


        let mut inputs = Vec::new();
        let mut recursive = false;

        let mut get = Vec::new();

        let mut parser = lexopt::Parser::from_env();
        while let Some(arg) = parser.next()? {
            match arg {
                Value(v) => {
                    let s = v.string()?;
                    inputs.push(s);
                }

                Long("recursive") | Short('r') if !recursive =>
                    recursive = true,

                Long("get") | Short('g') => {
                    let v = parser.value()?.string()?;
                    if let Some(e) = MetadataEntry::from(&v) {
                        get.push(e);
                    }
                },

                _ => return Err(arg.unexpected()),
            }
        }
        if inputs.is_empty() {
            return Err( lexopt::Error::Custom( "At least one input must be provided!".into() ) );
        }


        get.reverse();
        Ok(Self {inputs, recursive, get})
    }
}
