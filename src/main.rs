use std::{
    ffi::OsString, fs::{self, ReadDir}, ops::ControlFlow::Continue, os::unix::{
        ffi::OsStrExt,
        fs::{MetadataExt, PermissionsExt},
    },
};

use colored::{Color, Colorize};
#[derive(Default)]
struct Entry {
    isFile: bool,
    isDir: bool,
    isExecutable: bool,
    isSymLink: bool,
    Name: OsString,
    Size: u64,
    Extension: Option<String>,
}

//if the cli arg starts with - its a flag. If not it will get treated as a path.

//flag: -<flag>
//flags with values: -<flag>:<value>
enum Flags {
    ShowHidden,
    NoSort,
    ReverseSort,
    SortBySize,
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let image_extensions: [&str; 50] = [
        // Common raster
        "png", "jpg", "jpeg", "jpe", "jfif", "gif", "bmp", "dib", "webp", "tif", "tiff", "ico",
        "cur", "heic", "heif", "avif", "jxl", // Vector
        "svg", "svgz", "eps", "ai", "ps", "pdf", // RAW camera formats
        "raw", "cr2", "cr3", "nef", "nrw", "arw", "srf", "sr2", "dng", "orf", "rw2", "raf", "pef",
        "ptx", "3fr", "fff", "iiq", "kdc", "dcr", "erf", "mef", "mos", "mrw", "x3f",
        // Other
        "exr", "hdr", "tga",
    ];
    let video_extensions: [&str; 49] = [
        // Common video
        "mp4", "m4v", "mkv", "avi", "mov", "wmv", "flv", "webm", "mpeg", "mpg", "mpe", "mpv", "m2v",
        "3gp", "3g2", // Modern codecs and containers
        "ts", "mts", "m2ts", "vob", "ogv", "ogg", "asf", "rm", "rmvb", "divx", "f4v", "mxf",
        // Apple formats
        "qt", "dv", // Other formats
        "nsv", "yuv", "roq", "nuv", "amv", "mp2", "mp4v", "m2p", "mpe", "mjpeg", "mjpg",
        // Streaming and playlists
        "m3u8", "m3u", "mpd", "ism", "ismv", "ismc", "f4p", "f4a", "f4b",
    ];
    let audio_extensions: [&str; 45] = [
        // Common audio
        "mp3", "wav", "wave", "flac", "ogg", "oga", "opus", "aac", "m4a", "wma", "aiff", "aif",
        "alac", "ape", "ac3", "eac3", "amr", "awb", // Lossless and high-resolution
        "aifc", "wv", "tta", "tak", "dsf", "dff", "pcm", "caf", "au", "snd",
        // MIDI and tracker formats
        "mid", "midi", "kar", "mod", "xm", "it", "s3m", // Other audio formats
        "mka", "ra", "ram", "voc", "w64", "spx", "mpc", "mp+", "mpp", "opus",
    ];

    //this is a comment! WOOAH
    let current_path = std::env::current_dir().expect("Failed to get current directory");
    let cliargs = std::env::args_os().skip(1).collect::<Vec<_>>();
    let argC: usize = cliargs.len();

    let mut paths: ReadDir;

    if argC > 0 {
        let path = match cliargs[0].to_str() {
            Some(path) => path,
            None => {
                eprintln!("dim: cannot access '{}'.", cliargs[0].display());
                return Ok(());
            }
        };

        paths = match fs::read_dir(path) {
            Ok(paths) => paths,
            Err(_) => {
                eprintln!("dim: cannot access '{}'.", cliargs[0].display());
                return Ok(());
            }
        };
    } else {
        paths = fs::read_dir("./").unwrap();
    }

    let mut Entries: Vec<Entry> = Vec::new();

    for path in paths {
        let path = path.unwrap();
        //this is for passing hidden files directly without adding them to the entry.
        if path.file_name().as_bytes().starts_with(b".") {
            continue;
        }
        let mut curEntry: Entry = Entry::default();
        curEntry.Name = path.file_name();
        let filename_os = path.file_name();
        let filename = filename_os.to_string_lossy();
        let extension = filename.rsplit_once('.').map(|(_, ext)| ext.to_lowercase());
        let full_path = path.path();
        let metadata = fs::symlink_metadata(&full_path)?;
        let permissions = metadata.permissions();
        curEntry.isExecutable = permissions.mode() & 0o111 != 0;
        curEntry.isSymLink = metadata.file_type().is_symlink();
        curEntry.Size = metadata.len();
        curEntry.isDir = metadata.is_dir();
        curEntry.isFile = metadata.is_file();
        curEntry.Extension = extension;
        Entries.push(curEntry);
    }
    //for Alphabetical sorting.
    Entries.sort_by(|a, b| a.Name.cmp(&b.Name));
    for i in 0..Entries.len() {
        if i != 0{
            print!("   ");
        }
        //println!("Name: {}, isDir: {} isSymLink: {} isFile: {} isExecutable: {}",Entries[i].Name.display(),Entries[i].isDir,Entries[i].isSymLink,Entries[i].isFile,Entries[i].isExecutable);
        if Entries[i].isDir == true {
            print!(
                "{}",
                Entries[i].Name.display().to_string().bright_blue().bold()
            );
            continue;
        } else if Entries[i].isFile == true {
            if (Entries[i].isExecutable) {
                print!(
                    "{}",
                    Entries[i].Name.display().to_string().bright_green().bold()
                    
                );
                continue;
            }
            if let Some(extension) = Entries[i].Extension.as_ref() {
                if video_extensions.contains(&extension.as_str()) {
                    print!("{}", Entries[i].Name.display().to_string().magenta().bold());
                    continue;
                } else if image_extensions.contains(&extension.as_str()) {
                    print!(
                        "{}",
                        Entries[i]
                            .Name
                            .display()
                            .to_string()
                            .bright_magenta()
                            .bold()
                    );
                    continue;
                } else if audio_extensions.contains(&extension.as_str()) {
                    print!("{}", Entries[i].Name.display().to_string().yellow().bold());
                    continue;
                }else{
                    print!("{}", Entries[i].Name.display());
                    continue;
                }
            } else {
                print!("{}", Entries[i].Name.display());
                continue;
            }
        } else if Entries[i].isSymLink == true {
            print!("{}", Entries[i].Name.display().to_string().cyan().bold());
            continue;
        }

    }
    println!();
    return Ok(());
}
