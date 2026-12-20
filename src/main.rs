use std::{
    ffi::OsString,
    fs::{self, ReadDir},
    os::unix::fs::MetadataExt,
};

use colored::{Color, Colorize};
#[derive(Default)]
struct Entry{
    
    isFile:bool,
    Name:OsString,
    Size:u64,
}



fn main() -> Result<(), Box<dyn std::error::Error>> {
    //this is a comment! WOOAH
    let current_path = std::env::current_dir().expect("Failed to get current directory");
    let mut cliargs = std::env::args_os().skip(1).collect::<Vec<_>>();
    let argC:usize = cliargs.len();


let mut paths: ReadDir;

if argC > 0 {
    let path = match cliargs[0].to_str() {
    Some(path) => path,
    None => {
        eprintln!("dim: cannot access '{}'.",cliargs[0].display());
        return Ok(());
    }
};

paths = match fs::read_dir(path) {
    Ok(paths) => paths,
    Err(_) => {
        eprintln!("dim: cannot access '{}'.",cliargs[0].display());
        return Ok(());
    }
};
} else {
    paths = fs::read_dir("./").unwrap();
}

let mut Entries: Vec<Entry> = Vec::new();

for path in paths {
    let path = path.unwrap();
    let mut curEntry: Entry = Entry::default();
    curEntry.Name = path.file_name();
    let full_path = path.path();
    
    let metadata = fs::metadata(&full_path)?;
    metadata.is
    curEntry.Size = metadata.len();
    curEntry.isFile = metadata.is_file();
    Entries.push(curEntry);
}


for i in 0..Entries.len(){
    if Entries[i].isFile == false{
        print!("{}",Entries[i].Name.display().to_string().bright_blue().bold());
    }else if Entries[i].isFile == true{
        print!("{}",Entries[i].Name.display());
    }
    print!("   ");
}

    return Ok(());
}

