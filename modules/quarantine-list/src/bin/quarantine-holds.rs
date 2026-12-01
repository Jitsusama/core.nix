//! `quarantine-holds <folder> <file>`: say, a line each, what's wrong with
//! the net's quarantine list as a tree lays it out, its folder and the one
//! file it was, either of which may be gone, and exit 1 where anything is
//! (`quarantine_list::holds`). The check the-quarantine-holds-one-test-a-file
//! runs it over the tree as it builds, so a file that doesn't parse is
//! named rather than stopping the evaluation of every check.

use std::fs;
use std::path::Path;
use std::process::ExitCode;

/// What a file says, or why it doesn't read as text.
fn read(path: &Path) -> Result<String, String> {
    let bytes = fs::read(path).map_err(|_| "doesn't read as a file".to_owned())?;
    String::from_utf8(bytes).map_err(|_| "isn't UTF-8 text".to_owned())
}

fn main() -> ExitCode {
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    let [folder, file] = arguments.as_slice() else {
        eprintln!("quarantine-holds: give the list's folder and its one file");
        return ExitCode::from(2);
    };
    let mut files: Vec<(String, Result<String, String>)> = fs::read_dir(folder)
        .into_iter()
        .flatten()
        .flatten()
        .map(|entry| {
            (
                entry.file_name().to_string_lossy().into_owned(),
                read(&entry.path()),
            )
        })
        .collect();
    files.sort();
    let one = Path::new(file);
    let one = one.exists().then(|| read(one));
    let said = quarantine_list::holds::wrong(&files, one.as_ref());
    for line in &said {
        println!("{line}");
    }
    if said.is_empty() {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}
