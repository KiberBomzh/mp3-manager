# Description
mp3-manager is a cli tool for editing ID3v2 metadata in mp3 files. As well it can read ID3v1 metadata.
Under the hood it uses id3 rust crate for all metadata manipulations.

# CLI
## Global arguments
- `INPUT` - Positional argument. Can be a mp3 file or a directory whith mp3 files. At least one, can be many
- `-r`, `--recursive` - Flag. Search songs in subdirectories

## Commands
**The first argument is always a command!**

### print
Print metadata. ID3v1 and ID3v2 metadata will be printed in different color.
If there isn't metadata will be printed a warning.

#### Flags
- `--v1` - Print all ID3v1 metadata.
- `--v2` - Print all ID3v2 metadata.

if `--v1` and `--v2` is mixed then will be printed all ID3v1 metadata then all ID3v2 metadata.

### set
Set values for metadata fields. Only for ID3v2 metadata.
If there isn't v2 metadata will be printed a warning, song will be skiped.

#### Flags
- `-f`, `--force` - Remove all v2 metadata and write only given fields. Mutually exclusive with `--interactive`.
- `-i`, `--interactive` - Read field and offer it for editing. Mutually exclusive with `--force`. All field options after this flag must *not* have a value.

#### Options
It is possible to set one value to multiple fields.
For example `-aAt` `VALUE` will set `VALUE` for artist, album-artist and title.

For field options values needed only if there wasn't `--interactive` flag before. 
So again, it is possible to mix interactive and not interactive fields.
Here is an example: `-T 7/12` `--year 2010` `--interactive` `--artist` `-A`.
Or even: `-Aaitd` `VALUE`, where `VALUE` will be set only for album-artist and artist, but title and disc will be set interactive.

If you want to set multiple artists or multiple genres (only ID3v2.4 or later) you can use something like this: `--artist First` `--artist Second`

- `-t`, `--title` `VALUE` - Set `VALUE` to title field.
- `-a`, `--artist` `VALUE` - Set `VALUE` to artist field.
- `-b`, `--album` `VALUE` - Set `VALUE` to album field.
- `-A`, `--album-artist` `VALUE` - Set `VALUE` to album-artist field.
- `-g`, `--genre` `VALUE` - Set `VALUE` to genre field.
- `-y`, `--year` `VALUE` - Set `VALUE` to year field.
- `-d`, `--disc` `VALUE` - Set `VALUE` to disc field. Total discs can be set with next `VALUE`: `d/t`. Where `d` is disc and `t` is total discs
- `-T`, `--track` `VALUE` - Set `VALUE` to track field. Total tracks can be set with next `VALUE`: `n/t`. Where `n` is track and `t` is total tracks

### remove
#### Flags
- `--v1` - Remove all ID3v1 metadata.
- `--v2` - Remove all ID3v2 metadata. Mutually exclusive with any field flag.
- `--title` - Remove ID3v2 title. Mutually exclusive with `--v2`.
- `--artist` - Remove ID3v2 artist. Mutually exclusive with `--v2`.
- `--album` - Remove ID3v2 album. Mutually exclusive with `--v2`.
- `--album-artist` - Remove ID3v2 album-artist. Mutually exclusive with `--v2`.
- `--genre` - Remove ID3v2 genre. Mutually exclusive with `--v2`.
- `--year` - Remove ID3v2 year. Mutually exclusive with `--v2`.
- `--disc` - Remove ID3v2 disc. Mutually exclusive with `--v2`.
- `--track` - Remove ID3v2 track. Mutually exclusive with `--v2`.

### rename
Rename inputs using given template and base path.
Default behavior is dry-run (just print new path). For realy moving files use `--force`.

#### Arguments
- `-p`, `--base-path` `PATH` - Base path for renaming. The path must be a directory and must exists.
- `-t`, `--template` `TEMPLATE` - Template for renaming.
- `-f`, `--force` - Flag. Really move file. If file at target path is already exitsts the file will be rewriten.

#### Template syntax
Here is an example: "`{artists & <(>)}{album</>/{track>. {total-tracks>.}} - }{title}`" .

**Let's break it apart:**

**First part** will be: "`{artists & <(>)}`".

Where "`artists`" is a keyword, "` & `" is a separator between artists, "`<(`" is text before and "`>)`" text after.
If artist is only one this part will be unwraped in "(One Artist)". If there's a more than one artist it will be "(One & Two & Three)".
If you want to use only the first artist even when there's more than one artist then you should use "`artist`" keyword.
There's also "`genres`" and "`genre`" keywords that work the same. Other keywords don't have multiple variants.

**Second part** will be: "`{album</>/{track>. {total-tracks>.}} - }`".

Pretty long, isn't it? Don't worry, actually this is three keywords. Here, look:
```
{
    album
    </
    >/{
        track
        >. {
            total-tracks
            >.
        }
    } - 
}
```
So, one keyword can have another in text before or in text after.
If you forgot, text before is any text after "`<`" and text after is any text after "`>`".
So, if album is SomeAlbum and track is 1 and total-tracks is 19 then is will be unwraped in: "/SomeAlbum/1. 19. - "
If there's not any total-tracks then it will be: "/SomeAlbum/1.  - ".
Yes, with two spaces because first is from "`track>. `" and second is from "` - `".
If there's not any album then it part will be droped.
And if there's an album, but there's not a track then track and total-tracks will be droped.
But not "` - `", because it's a part of album keyword (text after).

Okay, **the last part** is: "`{title}`".

This is just plain keyword. With title "Some Song Title" it will be unwraped in "Some Song Title".

So, let's collect it in one file name. Song metadata will be:
"Cool title" for title, "First" and "Second" for artists, "coool songs" for album, 3 for track number and total tracks is 12.
Then, with base path "`/home/user/Music`" full song path will be:
"`/home/user/Music/First & Second/coool songs/3. 12. - Cool title.mp3`" .

##### Keywords
- `title`
- `artists`
- `artist`
- `album`
- `album-artist`
- `genre`
- `genres`
- `year`
- `disc`
- `total-discs`
- `track`
- `total-tracks`

### count
Just print total inputs count.
