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
//! other list, and every file no list names, is removed as a run
//! starts, so no session is shown another's copies. The directory should
//! be the runtime directory, which is memory and this account's alone.
//! It goes when the account's last session does only where the account
//! doesn't linger; one that lingers keeps it until the machine goes
//! down, and this program can't tell a session's end from a restart of
//! its own, so removing the copies as their session ends is its unit's
//! to arrange (modules/quickshell/home.nix does, by a unit that stops
//! after this one). Where nothing does, they stand on file from a
//! session's end to the next start (a council, 2026-12-11).
//!
//! A copy and the list are each made under another name and renamed, so
//! a write that fails part way leaves nothing a list could name: a
//! text's file cut short was taken up as his copy (a council,
//! 2026-12-11).
//!
//! The list was memory alone, and a change of the launcher's words
//! restarts this program, since its unit names them, so Copies emptied
//! at every such change (2026-12-11).

use std::env;
use std::ffi::OsString;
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
/// Where its directory is gone it is made again first: the copies'
/// directory is made at a start alone (`prepared`), and removed under a
/// run still going, as the unit that removes it at the session's end
/// does when it is stopped by itself, it left every copy after that
/// with nowhere to be kept until the next start (a council,
/// 2026-12-11).
pub fn written(path: &Path, bytes: &[u8]) -> io::Result<()> {
    let open = || {
        OpenOptions::new()
            .write(true)
            .create_new(true)
            .mode(0o600)
            .open(path)
    };
    let made = match (open(), path.parent()) {
        (Err(why), Some(dir)) if why.kind() == io::ErrorKind::NotFound => {
            prepared(dir)?;
            open()
        }
        (made, _) => made,
    };
    made?.write_all(bytes)
}

/// Writes a file whole or not at all: under a name of its making, then
/// renamed over whatever stood there. One that fails leaves nothing
/// under the name, nor its making.
pub fn replaced(path: &Path, bytes: &[u8]) -> io::Result<()> {
    let mut making = OsString::from(path);
    making.push(".making");
    let making = PathBuf::from(making);
    // One a run before this left half made would refuse the new one.
    let _ = fs::remove_file(&making);
    let made = written(&making, bytes).and_then(|()| fs::rename(&making, path));
    if made.is_err() {
        let _ = fs::remove_file(&making);
    }
    made
}

/// What a copy's file holds, where it is a file: a link, a pipe or a
/// directory under a copy's name is not his copy, and reading a pipe
/// would never end.
pub fn read(path: &Path) -> Option<Vec<u8>> {
    fs::symlink_metadata(path)
        .ok()
        .filter(fs::Metadata::is_file)?;
    // A copy that can't be read is left out of what's taken up, and the
    // start says how many it took up of those listed (main.rs).
    fs::read(path).ok()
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
    session_of(&socket)
}

/// The session a compositor's socket names, or none where it has no
/// file.
pub fn session_of(socket: &Path) -> Option<String> {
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
    replaced(&dir.join(LIST), said.to_string().as_bytes())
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

/// Removes everything in the directory but the files named, a directory
/// with what it holds, since one left there would otherwise refuse
/// every start after it. It goes on past one it can't remove, and says
/// the first such.
pub fn cleared(dir: &Path, kept: &[String]) -> io::Result<()> {
    let mut refused = Ok(());
    for entry in fs::read_dir(dir)? {
        let entry = entry?;
        let name = entry.file_name().to_string_lossy().into_owned();
        if kept.contains(&name) {
            continue;
        }
        // Asked of the entry itself, so a link to a directory goes alone.
        let removed = if entry.file_type()?.is_dir() {
            fs::remove_dir_all(entry.path())
        } else {
            fs::remove_file(entry.path())
        };
        refused = refused.and(removed);
    }
    refused
}

/// A directory of its own for one test's copies, empty, which no two
/// tests may ask for by one name: they run beside each other, and each
/// would empty the other's (a council, 2026-12-11).
#[cfg(test)]
pub fn directory(name: &str) -> PathBuf {
    use std::collections::BTreeSet;
    use std::sync::{Mutex, PoisonError};
    static TAKEN: Mutex<BTreeSet<String>> = Mutex::new(BTreeSet::new());
    let fresh = TAKEN
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .insert(name.to_owned());
    assert!(fresh, "two tests keep their copies in {name}");
    let dir = env::temp_dir().join(format!("clipboard-history-{}-{name}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    prepared(&dir).unwrap();
    dir
}

#[cfg(test)]
mod tests {
    use super::{
        LIST, List, Listed, cleared, directory, listed, read, replaced, save, session_of, written,
    };
    use std::fs;
    use std::os::unix::fs::{MetadataExt, PermissionsExt, symlink};
    use std::os::unix::net::UnixListener;
    use std::path::Path;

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
        let dir = directory("files-round");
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
        let dir = directory("files-again");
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
        let dir = directory("files-torn");
        assert_eq!(listed(&dir, "s"), None, "a list was read where none is");
        written(&dir.join(LIST), b"{\"session\": \"s\", \"next\": 4, \"cop").unwrap();
        assert_eq!(listed(&dir, "s"), None, "a torn list was read as one");
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn a_copy_named_by_a_path_is_left_out() {
        let dir = directory("files-paths");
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

    /// A session is its compositor's socket: the same asked twice,
    /// another once a compositor binds the name anew, and none with no
    /// socket there. The first socket is kept by another name, as no
    /// compositor would, so the second can't be given its file's number.
    #[test]
    fn a_session_is_its_compositors_socket_and_no_other() {
        let dir = directory("files-session");
        let socket = dir.join("wayland-1");
        assert_eq!(session_of(&socket), None, "a session with no socket");
        let first = UnixListener::bind(&socket).unwrap();
        let named = session_of(&socket);
        assert!(named.is_some(), "a bound socket names no session");
        assert_eq!(session_of(&socket), named, "one socket named two sessions");
        let number = format!("{}:", fs::metadata(&socket).unwrap().ino());
        assert!(
            named.as_deref().is_some_and(|by| by.starts_with(&number)),
            "a session isn't named by its socket's file number: {named:?}"
        );
        fs::rename(&socket, dir.join("before")).unwrap();
        let second = UnixListener::bind(&socket).unwrap();
        assert_ne!(
            session_of(&socket),
            named,
            "a compositor started again is the session before"
        );
        drop((first, second));
        fs::remove_dir_all(dir).unwrap();
    }

    /// A file is written whole or not at all: over one already there,
    /// past a making a run before left, and with nothing left under
    /// either name where its making can't be made.
    #[test]
    fn a_file_is_replaced_whole_or_not_at_all() {
        let dir = directory("files-replaced");
        let file = dir.join("1.txt");
        written(&dir.join("1.txt.making"), b"half").unwrap();
        replaced(&file, b"one").unwrap();
        replaced(&file, b"two").unwrap();
        assert_eq!(fs::read(&file).unwrap(), b"two", "the first stood");
        let mode = fs::metadata(&file).unwrap().permissions().mode();
        assert_eq!(mode & 0o777, 0o600, "it is another account's to read");
        // A directory where its making goes refuses the making.
        let refused = dir.join("2.txt");
        fs::create_dir(dir.join("2.txt.making")).unwrap();
        assert!(
            replaced(&refused, b"three").is_err(),
            "it was written with no making"
        );
        assert!(!refused.exists(), "a file that failed was left");
        fs::remove_dir(dir.join("2.txt.making")).unwrap();
        let left: Vec<_> = fs::read_dir(&dir).unwrap().collect();
        assert_eq!(left.len(), 1, "a making was left beside it: {left:?}");
        fs::remove_dir_all(dir).unwrap();
    }

    /// As the copies' directory is after the unit that removes it at
    /// the session's end was stopped by itself.
    #[test]
    fn a_file_whose_directory_is_gone_has_it_made_again() {
        let dir = directory("files-remade");
        fs::remove_dir_all(&dir).unwrap();
        written(&dir.join("1.png"), b"one").unwrap();
        replaced(&dir.join("2.txt"), b"two").unwrap();
        assert_eq!(
            (
                fs::read(dir.join("1.png")).unwrap(),
                fs::read(dir.join("2.txt")).unwrap()
            ),
            (b"one".to_vec(), b"two".to_vec()),
            "a copy written after its directory went wasn't kept"
        );
        let mode = fs::metadata(&dir).unwrap().permissions().mode();
        assert_eq!(
            mode & 0o777,
            0o700,
            "the directory made again is another account's to read"
        );
        assert!(
            written(&dir.join("1.png"), b"again").is_err(),
            "one already there was written over"
        );
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn only_a_file_is_read_as_a_copy() {
        let dir = directory("files-read");
        written(&dir.join("1.txt"), b"one").unwrap();
        symlink(dir.join("1.txt"), dir.join("2.txt")).unwrap();
        fs::create_dir(dir.join("3.txt")).unwrap();
        assert_eq!(read(&dir.join("1.txt")), Some(b"one".to_vec()));
        assert_eq!(read(&dir.join("2.txt")), None, "a link was read");
        assert_eq!(read(&dir.join("3.txt")), None, "a directory was read");
        assert_eq!(read(&dir.join("4.txt")), None, "no file was read");
        fs::remove_dir_all(dir).unwrap();
    }

    /// The names left in a directory, in their order.
    fn left_in(dir: &Path) -> Vec<String> {
        let mut left: Vec<String> = fs::read_dir(dir)
            .unwrap()
            .map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned())
            .collect();
        left.sort();
        left
    }

    #[test]
    fn clearing_leaves_only_what_is_named() {
        let dir = directory("files-cleared");
        for name in ["1.txt", "2.png", LIST, "stray"] {
            written(&dir.join(name), b"x").unwrap();
        }
        // A directory left there goes with what it holds.
        fs::create_dir(dir.join("folder")).unwrap();
        written(&dir.join("folder/inside"), b"x").unwrap();
        cleared(&dir, &["1.txt".to_owned(), LIST.to_owned()]).unwrap();
        assert_eq!(
            left_in(&dir),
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

    /// One that won't go doesn't keep the rest: a directory that can't
    /// be emptied is said, and everything else not named still goes.
    /// Strays are made on both sides of it, so whichever way the
    /// directory is read some come after the one that fails.
    #[test]
    fn clearing_goes_on_past_what_wont_go() {
        let dir = directory("files-refused");
        let strays = |side: &str| {
            for at in 0..6 {
                written(&dir.join(format!("{side}-{at}")), b"x").unwrap();
            }
        };
        written(&dir.join("1.txt"), b"x").unwrap();
        strays("before");
        let held = dir.join("held");
        fs::create_dir(&held).unwrap();
        written(&held.join("inside"), b"x").unwrap();
        fs::set_permissions(&held, fs::Permissions::from_mode(0o500)).unwrap();
        strays("after");
        let said = cleared(&dir, &["1.txt".to_owned()]);
        fs::set_permissions(&held, fs::Permissions::from_mode(0o700)).unwrap();
        assert!(said.is_err(), "one that wouldn't go wasn't said: {said:?}");
        assert_eq!(
            left_in(&dir),
            ["1.txt", "held"],
            "one that wouldn't go kept others"
        );
        fs::remove_dir_all(dir).unwrap();
    }
}
