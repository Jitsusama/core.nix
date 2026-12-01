//! `quarantine-holds <folder> <file>`: say, a line each, what's wrong with
//! the net's quarantine list as a tree lays it out, its folder and the one
//! file it was, either of which may be gone, and fail where anything is
//! (`quarantine_list::holds`). The check the-quarantine-holds-one-test-a-file
//! runs it over the tree as it builds, so a file that doesn't parse is
//! named rather than stopping the evaluation of every check.
//!
//! It takes its help, exits and failures from the terminal kit
//! (docs/commands.md).

use std::fs;
use std::io::ErrorKind;
use std::path::Path;
use std::process::ExitCode;

use terminal_kit::{Exit, Failure, Help};

fn help() -> Help {
    Help::new(
        "quarantine-holds",
        "says what breaks the quarantine list's rule",
    )
    .example(
        "quarantine-holds quarantine quarantine.json",
        "the list in tools/merge-net, as its check reads it",
    )
    .argument("<folder>", "the folder of a file for each test")
    .argument("<file>", "the one file the list was")
    .exit(
        Exit::Failed,
        "the list breaks its rule, each way said on stdout",
    )
    .exit(Exit::NotFound, "the folder stands but doesn't list")
}

/// What a file says, or why it doesn't read as text.
fn read(path: &Path) -> Result<String, String> {
    let bytes = fs::read(path).map_err(|_| "doesn't read as a file".to_owned())?;
    String::from_utf8(bytes).map_err(|_| "isn't UTF-8 text".to_owned())
}

/// A file's name, with what it says or why it doesn't read.
type File = (String, Result<String, String>);

/// Each file in `folder`, by its name, with what it says. Only a folder
/// that isn't there holds no file, as the check passes one for a tree
/// without it; one that won't list fails, since a check that can't see
/// the files mustn't vouch for them.
fn files(folder: &str) -> Result<Vec<File>, Failure> {
    let unlisted = |error: std::io::Error| {
        Failure::new(Exit::NotFound, format!("{folder} doesn't list: {error}"))
    };
    let entries = match fs::read_dir(folder) {
        Ok(entries) => entries,
        Err(error) if error.kind() == ErrorKind::NotFound => return Ok(Vec::new()),
        Err(error) => return Err(unlisted(error)),
    };
    let mut files = Vec::new();
    for entry in entries {
        let entry = entry.map_err(unlisted)?;
        files.push((
            entry.file_name().to_string_lossy().into_owned(),
            read(&entry.path()),
        ));
    }
    files.sort();
    Ok(files)
}

fn main() -> ExitCode {
    terminal_kit::main(&help(), env!("CARGO_PKG_VERSION"), |context| {
        let [folder, file] = context.args.as_slice() else {
            return Err(
                Failure::new(Exit::Usage, "give the list's folder and its one file")
                    .try_this("quarantine-holds quarantine quarantine.json"),
            );
        };
        let files = files(folder)?;
        let one = Path::new(file);
        let one = one.exists().then(|| read(one));
        let said = quarantine_list::holds::wrong(&files, one.as_ref());
        for line in &said {
            println!("{line}");
        }
        if said.is_empty() {
            Ok(())
        } else {
            Err(Failure::new(
                Exit::Failed,
                "the quarantine list breaks its rule, each way said above",
            ))
        }
    })
}
