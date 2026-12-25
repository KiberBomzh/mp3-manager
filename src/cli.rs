pub enum MetadataEntry {
    Title(Option<String>),
    Artist(Option<String>),
    Album(Option<String>),
    AlbumArtist(Option<String>),
    Genre(Option<String>),
    Year(Option<i32>),
    Disc(Option<u32>, Option<u32>),
    Track(Option<u32>, Option<u32>),
    // Lyricist,
    // Lyrics,
}
impl MetadataEntry {
    fn from(s: &str) -> Option<Self> {
        if let Some(i) = s.find(':') {
            let field_s = &s[..i];
            let value_s = &s[i + 1..];
            match field_s {
                "title" => Some( Self::Title(Some(value_s.to_string())) ),
                "artist" => Some( Self::Artist(Some(value_s.to_string())) ),
                "album" => Some( Self::Album(Some(value_s.to_string())) ),
                "album-artist" => Some( Self::AlbumArtist(Some(value_s.to_string())) ),
                "genre" => Some( Self::Genre(Some(value_s.to_string())) ),
                "year" => Some( Self::Year(value_s.parse().ok()) ),
                "disc" => {
                    if let Some(i) = value_s.find('/') {
                        let d = &value_s[..i];
                        let t = &value_s[i + 1..];
                        Some( Self::Disc(d.parse().ok(), t.parse().ok()) )
                    } else {
                        Some( Self::Disc(value_s.parse().ok(), None) )
                    }
                },
                "track" => {
                    if let Some(i) = value_s.find('/') {
                        let n = &value_s[..i];
                        let t = &value_s[i + 1..];
                        Some( Self::Track(n.parse().ok(), t.parse().ok()) )
                    } else {
                        Some( Self::Track(value_s.parse().ok(), None) )
                    }
                },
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
                "disc" => Some(Self::Disc(None, None)),
                "track" => Some(Self::Track(None, None)),
                _ => None,
            }
        }
    }

    fn all() -> Vec<Self> {
        vec![
            Self::Title(None),
            Self::Artist(None),
            Self::Album(None),
            Self::AlbumArtist(None),
            Self::Genre(None),
            Self::Year(None),
            Self::Disc(None, None),
            Self::Track(None, None),
        ]
    }
}

pub struct Args {
    pub inputs: Vec<String>,
    pub recursive: bool,
    pub count: bool,
    pub rename: String,

    pub get: Vec<MetadataEntry>,
    pub set: Vec<MetadataEntry>,
    pub force_set: bool,

    pub show_id3v1: bool,
    pub remove_id3v1: bool,
    pub remove_id3v2: bool,
}

impl Args {
    pub fn parse() -> Result<Self, lexopt::Error> {
        use lexopt::prelude::*;


        let mut inputs = Vec::new();
        let mut recursive = false;
        let mut count = false;
        let mut rename = String::new();

        let mut get_all = false;
        let mut get = Vec::new();

        let mut set_all = false;
        let mut set = Vec::new();
        let mut force_set = false;

        let mut show_id3v1 = false;
        let mut remove_id3v1 = false;
        let mut remove_id3v2 = false;

        let mut parser = lexopt::Parser::from_env();
        while let Some(arg) = parser.next()? {
            match arg {
                Value(v) => {
                    let s = v.string()?;
                    inputs.push(s);
                }

                Long("recursive") | Short('r') if !recursive =>
                    recursive = true,

                Long("count") if !count =>
                    count = true,

                Long("rename") | Short('R') if rename.is_empty() => {
                    rename = parser.value()?.string()?;
                },

                Long("get-all") if get.is_empty() => 
                    get_all = true,

                Long("set-all") if set.is_empty() && !set_all => {
                    let v = parser.value()?.string()?;
                    set = v.split('\n').filter_map(MetadataEntry::from).collect();
                    set_all = true;
                },

                Long("get") | Short('g') if !get_all => {
                    let v = parser.value()?.string()?;
                    if let Some(e) = MetadataEntry::from(&v) {
                        get.push(e);
                    }
                },

                Long("set") | Short('s') => {
                    let v = parser.value()?.string()?;
                    if let Some(e) = MetadataEntry::from(&v) {
                        set.push(e);
                    }
                },

                Long("force-set") | Short('f') if !force_set =>
                    force_set = true,

                Long("show-id3v1") if !show_id3v1 => 
                    show_id3v1 = true,

                Long("remove-id3v1") if !remove_id3v1 =>
                    remove_id3v1 = true,

                Long("remove-id3v2") if !remove_id3v2 =>
                    remove_id3v2 = true,

                _ => return Err(arg.unexpected()),
            }
        }
        if inputs.is_empty() {
            return Err( "At least one input must be provided!".into() );
        }
        if get_all {
            get = MetadataEntry::all();
        }
        if remove_id3v2 && (!get.is_empty() || !set.is_empty()) {
            return Err( "--get or --set must not be used with --remove-id3v2!".into() );
        }

        Ok(Self {
            inputs, recursive, count, rename,
            get, set, force_set,
            show_id3v1, remove_id3v1, remove_id3v2,
        })
    }
}
