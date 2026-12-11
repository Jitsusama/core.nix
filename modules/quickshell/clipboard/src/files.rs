//! The copies kept, as files, so the list outlives a restart of this
//! program and still goes when the session does.
//!
//! Each copy is a file of its own in the directory `--files` names, only
//! this account's to read: a picture as it was copied, and text as
//! `<N>.txt`. Beside them `kept.json` lists them newest first, each with
//! when it came, then the next number, the copy the clipboard is given
//! back once its program lets go, and the session they were kept in:
//! the compositor's socket, as its file's number and making say it. A
//! run that finds its own session's list takes it up (main.rs); any
//! other list, and every file no list names, is removed, so a copy
//! never outlives the session it was made in, whatever keeps the
//! directory. That should be the runtime directory, which is memory.
//!
//! The list was memory alone, and a change of the launcher's words
//! restarts this program, since its unit names them, so Copies emptied
//! at every such change (2026-12-11).

use std::env;
use std::fs::{self, OpenOptions};
use std::io::{self, Write};
use std::os::unix::fs::{MetadataExt, OpenOptionsExt, PermissionsExt};
use std::path::{Path, PathBuf};

use serde_json::{Value, json};

/// The list's own file.
pub const LIST: &str = "kept.json";

/// One copy as the list names it: its number, when it came, its file's
/// name in the directory, and for a picture the type it was copied as.
#[derive(Clone, Debug, PartialEq)]
pub struct Listed {
    pub id: u64,
    pub at: u128,
    pub file: String,
    pub kind: Option<String>,
}

/// The list: the number the next copy takes, the copy the clipboard is
/// given back, and the copies, newest first.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct List {
    pub next: u64,
    pub holds: Option<u64>,
    pub copies: Vec<Listed>,
}

/// Writes a file only this account can read, refusing one already there.
pub fn written(path: &Path, bytes: &[u8]) -> io::Result<()> {
    OpenOptions::new()
        .write(true)
        .create_new(true)
        .mode(0o600)
        .open(path)?
        .write_all(bytes)
}

/// The name of the file a text copy is kept in.
pub fn text_file(id: u64) -> String {
    format!("{id}.txt")
}

/// Makes the directory, only this account's.
pub fn prepared(dir: &Path) -> io::Result<()> {
    fs::create_dir_all(dir)?;
    fs::set_permissions(dir, fs::Permissions::from_mode(0o700))
}

/// The session this run is in, as a list names it: the compositor's
/// socket by its file's number and when it was made, which a compositor
/// started again never shares with the one before. None with no socket
/// to name, when no list is taken up or written.
pub fn session() -> Option<String> {
    let display = env::var_os("WAYLAND_DISPLAY")?;
    // An absolute display stands alone, as joining one does.
    let socket = env::var_os("XDG_RUNTIME_DIR")
        .map(PathBuf::from)
        .unwrap_or_default()
        .join(display);
    let made = fs::metadata(socket).ok()?;
    Some(format!(
        "{}:{}.{:09}",
        made.ino(),
        made.ctime(),
        made.ctime_nsec()
    ))
}

/// Writes the list whole beside its copies, by a rename, so a run that
/// reads it finds the one before whole or this one.
pub fn save(dir: &Path, session: &str, list: &List) -> io::Result<()> {
    let copies: Vec<Value> = list
        .copies
        .iter()
        .map(|copy| {
            json!({
                "id": copy.id,
                "at": u64::try_from(copy.at).unwrap_or(u64::MAX),
                "file": copy.file,
                "kind": copy.kind,
            })
        })
        .collect();
    let said = json!({
        "session": session,
        "next": list.next,
        "holds": list.holds,
        "copies": copies,
    });
    let making = dir.join(format!("{LIST}.making"));
    // One a run before this left half made would refuse the new one.
    let _ = fs::remove_file(&making);
    written(&making, said.to_string().as_bytes())?;
    fs::rename(making, dir.join(LIST))
}

/// The list a run before this one left for the same session. None where
/// there is none, where it can't be read as one, or where it's another
/// session's. A copy it names by anything but a file's own name in the
/// directory is left out of it.
pub fn listed(dir: &Path, session: &str) -> Option<List> {
    // No list to read is no copies kept, as a session's first run finds;
    // one torn is dropped with its files by whoever clears the directory.
    let said: Value = serde_json::from_slice(&fs::read(dir.join(LIST)).ok()?).ok()?;
    if said["session"].as_str() != Some(session) {
        return None;
    }
    let copies = said["copies"]
        .as_array()?
        .iter()
        .filter_map(|copy| {
            let file = copy["file"].as_str()?;
            if file.is_empty() || file.starts_with('.') || file.contains('/') {
                return None;
            }
            Some(Listed {
                id: copy["id"].as_u64()?,
                at: u128::from(copy["at"].as_u64()?),
                file: file.to_owned(),
                kind: copy["kind"].as_str().map(str::to_owned),
            })
        })
        .collect();
    Some(List {
        next: said["next"].as_u64()?,
        holds: said["holds"].as_u64(),
        copies,
    })
}

/// Removes every file in the directory but those named.
pub fn cleared(dir: &Path, kept: &[String]) -> io::Result<()> {
    for entry in fs::read_dir(dir)? {
        let entry = entry?;
        let name = entry.file_name().to_string_lossy().into_owned();
        if !kept.contains(&name) {
            fs::remove_file(entry.path())?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::{LIST, List, Listed, cleared, listed, prepared, save, written};
    use std::env;
    use std::fs;
    use std::os::unix::fs::PermissionsExt;
    use std::path::PathBuf;

    /// A directory of its own for one test.
    fn directory(name: &str) -> PathBuf {
        let dir = env::temp_dir().join(format!("clipboard-files-{}-{name}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        prepared(&dir).unwrap();
        dir
    }

    fn list() -> List {
        List {
            next: 9,
            holds: Some(7),
            copies: vec![
                Listed {
                    id: 7,
                    at: 1_796_000_000_123,
                    file: "7.txt".to_owned(),
                    kind: None,
                },
                Listed {
                    id: 3,
                    at: 1_796_000_000_001,
                    file: "3.png".to_owned(),
                    kind: Some("image/png".to_owned()),
                },
            ],
        }
    }

    #[test]
    fn a_list_is_read_back_as_it_was_written_by_its_own_session_alone() {
        let dir = directory("round");
        save(&dir, "41:1.000000002", &list()).unwrap();
        assert_eq!(
            listed(&dir, "41:1.000000002"),
            Some(list()),
            "its own session read another list than it wrote"
        );
        assert_eq!(
            listed(&dir, "42:1.000000002"),
            None,
            "another session took up this one's copies"
        );
        let mode = fs::metadata(dir.join(LIST)).unwrap().permissions().mode();
        assert_eq!(mode & 0o777, 0o600, "the list is another account's to read");
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn a_list_written_again_replaces_the_one_before() {
        let dir = directory("again");
        save(&dir, "s", &list()).unwrap();
        let fewer = List {
            copies: Vec::new(),
            holds: None,
            ..list()
        };
        save(&dir, "s", &fewer).unwrap();
        assert_eq!(
            listed(&dir, "s"),
            Some(fewer),
            "the first list stood after the second was written"
        );
        let left: Vec<_> = fs::read_dir(&dir).unwrap().collect();
        assert_eq!(left.len(), 1, "its making was left beside it: {left:?}");
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn a_list_that_reads_as_none_is_no_list() {
        let dir = directory("torn");
        assert_eq!(listed(&dir, "s"), None, "a list was read where none is");
        written(&dir.join(LIST), b"{\"session\": \"s\", \"next\": 4, \"cop").unwrap();
        assert_eq!(listed(&dir, "s"), None, "a torn list was read as one");
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn a_copy_named_by_a_path_is_left_out() {
        let dir = directory("paths");
        let said = serde_json::json!({
            "session": "s", "next": 9, "holds": null,
            "copies": [
                { "id": 1, "at": 1, "file": "../1.txt", "kind": null },
                { "id": 2, "at": 2, "file": "/etc/hostname", "kind": null },
                { "id": 3, "at": 3, "file": ".hidden", "kind": null },
                { "id": 4, "at": 4, "file": "", "kind": null },
                { "id": 5, "at": 5, "file": "5.txt", "kind": null },
            ],
        });
        written(&dir.join(LIST), said.to_string().as_bytes()).unwrap();
        let read = listed(&dir, "s").unwrap();
        let files: Vec<&str> = read.copies.iter().map(|copy| copy.file.as_str()).collect();
        assert_eq!(
            files,
            ["5.txt"],
            "a copy was named outside its directory, or its own lost"
        );
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn clearing_leaves_only_what_is_named() {
        let dir = directory("cleared");
        for name in ["1.txt", "2.png", LIST, "stray"] {
            written(&dir.join(name), b"x").unwrap();
        }
        cleared(&dir, &["1.txt".to_owned(), LIST.to_owned()]).unwrap();
        let mut left: Vec<String> = fs::read_dir(&dir)
            .unwrap()
            .map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned())
            .collect();
        left.sort();
        assert_eq!(
            left,
            ["1.txt", LIST],
            "clearing took a named file or left one unnamed"
        );
        let mode = fs::metadata(&dir).unwrap().permissions().mode();
        assert_eq!(
            mode & 0o777,
            0o700,
            "the directory is another account's to read"
        );
        fs::remove_dir_all(dir).unwrap();
    }
}
