pub const HELP_MSG: &str = r#"Usage: mp3-manager [COMMAND] [OPTIONS] [INPUTS]...

Global arguments:
    [INPUTS]...                 Input files/dirs
    -r, --recursive             Search inputs in subdirs

Commands:
    print                       Print metadata
    set                         Set metadata
    remove                      Remove metadata
    rename                      Rename inputs with template
    count                       Count and print inputs
    help                        Show this message and exit

print:
    --v1                        Print ID3v1 metadata
    --v2                        Print ID3v2 metadata

set:
    --force                     Remove old v2 metadata and write new
    --interactive               Offer to edit metadata fields
    -t, --title VALUE           Set VALUE to title
    -a, --artist VALUE          Set VALUE to artist
    -b, --album VALUE           Set VALUE to album
    -A, --album-artist VALUE    Set VALUE to album-artist
    -g, --genre VALUE           Set VALUE to genre
    -y, --year VALUE            Set VALUE to year
    -d, --disc VALUE            Set VALUE to disc
    -T, --track VALUE           Set VALUE to track

remove:
    --v1                        Remove all v1 metadata
    --v2                        Remove all v2 metadata
    --title                     Remove title
    --artist                    Remove artist
    --album                     Remove album
    --album-artist              Remove album-artist
    --genre                     Remove genre
    --year                      Remove year
    --disc                      Remove disc
    --track                     Remove track

rename:
    -f, --force                 Really rename file, dry-run by default
    -p, --base-path PATH        Base path for renaming
    -t, --template TEMPLATE     Template for renaming
"#;

pub struct Args {
    pub inputs: Vec<String>,
    pub recursive: bool,
    pub command: Command,

    pub v1: bool,
    pub v2: bool,

    pub entries: Vec<MetadataEntry>,
    pub force: bool,
    pub interactive: bool,

    pub base_path: String,
    pub template: String,
}

impl Args {
    pub fn parse() -> Result<Self, String> {
        let mut args = std::env::args();
        let _ = args.next();

        let command = if let Some(a) = args.next() {
            match a.as_str() {
                "print" => Command::Print,
                "set" => Command::Set,
                "remove" => Command::Remove,
                "rename" => Command::Rename,
                "count" => Command::Count,
                "-h" | "--help" | "help" => {
                    print!("{}", HELP_MSG);
                    std::process::exit(0);
                },
                u => return Err( format!("Unknown command {:?}!", u) ),
            }
        } else {
            return Err( "Command must be!".into() );
        };


        let mut inputs = Vec::new();
        let mut recursive = false;

        let mut v1 = false;
        let mut v2 = false;

        let mut entries = Vec::new();
        let mut force = false;
        let mut interactive = false;

        let mut base_path = String::new();
        let mut template = String::new();

        while let Some(arg) = args.next() {
            if let Some(a) = arg.strip_prefix('-') {
                if let Some(long) = a.strip_prefix("-") {
                    match command {
                        Command::Print => match long {
                            "v1" if !v1 => {
                                v1 = true;
                                continue;
                            },
                            "v2" if !v2 => {
                                v2 = true;
                                continue;
                            },

                            _ => {},
                        },
                        Command::Set => match long {
                            "force" if !force => {
                                force = true;
                                continue;
                            },

                            "interactive" if !interactive => {
                                interactive = true;
                                continue;
                            },

                            e => {
                                if let Some(mut entry) = MetadataEntry::from(e, None) {
                                    if interactive {
                                        if !entries.contains(&entry) {
                                            entries.push(entry);
                                            continue;
                                        }
                                    } else if let Some(v) = args.next() {
                                        entry.set_value(Some(v));
                                        if !entries.contains(&entry) {
                                            entries.push(entry);
                                            continue;
                                        }
                                    } else {
                                        return Err( format!("Missing value for {:?} option!", e) );
                                    }
                                }
                            },
                        },
                        Command::Remove => match long {
                            "v1" if !v1 => { // remove all id3v1 tags
                                v1 = true;
                                continue;
                            },
                            "v2" if !v2 && entries.is_empty() => { // remove all id3v2 tags
                                v2 = true;
                                continue;
                            },
                            e if !v2 => {
                                if let Some(entry) = MetadataEntry::from(e, None)
                                && !entries.contains(&entry) {
                                    entries.push(entry);
                                    continue;
                                }
                            },

                            _ => {},
                        },
                        Command::Rename => match long {
                            "force" if !force => {
                                force = true;
                                continue;
                            },

                            "base-path" if base_path.is_empty() => {
                                if let Some(v) = args.next() {
                                    base_path = v;
                                    continue;
                                } else {
                                    return Err( "Missing value for \"base-path\" option!".into() );
                                }
                            },
                            "template" if template.is_empty() => {
                                if let Some(v) = args.next() {
                                    template = v;
                                    continue;
                                } else {
                                    return Err( "Missing value for \"template\" option!".into() );
                                }
                            },

                            _ => {},
                        },

                        _ => {},
                    }

                    // global
                    match long {
                        "recursive" if !recursive => recursive = true,

                        _ => return Err( format!("Unknown long argument: {:?}!", long) ),
                    }
                } else {
                    let mut value: Option<String> = None;
                    for short in arg[1..].chars() {
                        match command {
                            Command::Set => match short {
                                'f' if !force => {
                                    force = true;
                                    continue;
                                },

                                'i' if !interactive => {
                                    interactive = true;
                                    continue;
                                },

                                't' | 'a' | 'g' | 'b' | 'A' | 'y' | 'd' | 'T' => {
                                    let mut entry = match short {
                                        't' => MetadataEntry::Title(None),
                                        'a' => MetadataEntry::Artist(None),
                                        'g' => MetadataEntry::Genre(None),
                                        'b' => MetadataEntry::Album(None),
                                        'A' => MetadataEntry::AlbumArtist(None),
                                        'y' => MetadataEntry::Year(None),
                                        'd' => MetadataEntry::Disc(None, None),
                                        'T' => MetadataEntry::Track(None, None),

                                        // must be never reached
                                        _ => MetadataEntry::Title(None),
                                    };
                                    if interactive {
                                        if !entries.contains(&entry) {
                                            entries.push(entry);
                                            continue;
                                        }
                                    } else if let Some(v) = &value {
                                        entry.set_value(Some(v.clone()));
                                        if !entries.contains(&entry) {
                                            entries.push(entry);
                                            continue;
                                        }
                                    } else if let Some(v) = args.next() {
                                        value = Some(v.clone());
                                        entry.set_value(Some(v));
                                        if !entries.contains(&entry) {
                                            entries.push(entry);
                                            continue;
                                        }
                                    } else {
                                        return Err( format!("Missing value for short {:?} option!", short) );
                                    }
                                },

                                _ => {},
                            },
                            Command::Rename => match short {
                                'f' if !force => {
                                    force = true;
                                    continue;
                                },

                                'p' if base_path.is_empty() => {
                                    if let Some(v) = args.next() {
                                        base_path = v;
                                        break;
                                    } else {
                                        return Err( "Missing value for \"base-path\" option!".into() );
                                    }
                                },
                                't' if template.is_empty() => {
                                    if let Some(v) = args.next() {
                                        template = v;
                                        break;
                                    } else {
                                        return Err( "Missing value for \"template\" option!".into() );
                                    }
                                },

                                _ => {},
                            },

                            _ => {},
                        }

                        // global
                        match short {
                            'r' if !recursive => recursive = true,

                            _ => return Err( format!("Unknown short argument: {:?}!", short) ),
                        }
                    }
                }
            } else {
                inputs.push(arg);
            }
        }

        if inputs.is_empty() {
            return Err( "Inputs must not be empty!".into() );
        }

        if command == Command::Rename {
            if base_path.is_empty() {
                return Err( "base-path must not be empty!".into() );
            }
            if template.is_empty() {
                return Err( "template must not be empty!".into() );
            }
        }

        if interactive && force {
            return Err( "interactive and force are mutually exclusive!".into() );
        }


        Ok(Self {
            inputs, recursive, command,
            v1, v2, entries, force, interactive,
            base_path, template,
        })
    }
}

#[derive(PartialEq)]
pub enum Command {
    Print,
    Set,
    Remove,
    Rename,
    Count,
}

#[derive(PartialEq, Clone)]
pub enum MetadataEntry {
    Title(Option<String>),
    Artist(Option<String>),
    Album(Option<String>),
    AlbumArtist(Option<String>),
    Genre(Option<String>),
    Year(Option<i32>),
    Disc(Option<u32>, Option<u32>),
    Track(Option<u32>, Option<u32>),
}
impl MetadataEntry {
    fn from(field: &str, value: Option<String>) -> Option<Self> {
        match field {
            "title" => Some( Self::Title(value) ),
            "artist" => Some( Self::Artist(value) ),
            "album" => Some( Self::Album(value) ),
            "album-artist" => Some( Self::AlbumArtist(value) ),
            "genre" => Some( Self::Genre(value) ),
            "year" => Some( Self::Year(if let Some(v) = value { v.parse().ok() } else { None }) ),
            "disc" => {
                let (d, t) = Self::parse_with_total(value);
                Some( Self::Disc(d, t) )
            },
            "track" => {
                let (n, t) = Self::parse_with_total(value);
                Some( Self::Track(n, t) )
            },
            _ => None,
        }
    }

    pub fn set_value(&mut self, value: Option<String>) {
        match self {
            Self::Title(v)
            | Self::Artist(v)
            | Self::Album(v)
            | Self::AlbumArtist(v)
            | Self::Genre(v) => *v = value,
            Self::Year(v) => *v = if let Some(s) = value {
                s.parse().ok()
            } else {
                None
            },
            Self::Disc(n, t) | Self::Track(n, t) => {
                let (number, total) = Self::parse_with_total(value);
                *n = number;
                *t = total;
            },
        }
    }

    fn parse_with_total(value: Option<String>) -> (Option<u32>, Option<u32>) {
        if let Some(v) = value {
            if let Some(i) = v.find('/') {
                let n = &v[..i];
                let t = &v[i + 1..];
                (n.parse().ok(), t.parse().ok())
            } else {
                (v.parse().ok(), None)
            }
        } else {
            (None, None)
        }
    }
}
