//! A daemon's record written whole, by way of `<file>.new` and a rename, so
//! a reader never reads half of one. A failed write takes its partial file
//! with it, since on a full disk that file is what holds the space. net and
//! eero keep their records with it.

use std::ffi::OsString;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

/// What a write does with a record's folder that's gone.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Folder {
    /// Made again, as a runtime folder cleared under a running daemon is,
    /// which a restart used to mend.
    MadeAgain,
    /// Left gone, for a folder only the daemon's start may make, as one
    /// holding its socket, closed to every other account.
    LeftGone,
}

/// Writes `contents` to `file` whole, doing with its folder as `folder`
/// says.
pub fn write(file: &Path, contents: &str, folder: Folder) -> io::Result<()> {
    if folder == Folder::MadeAgain
        && let Some(parent) = file.parent()
    {
        fs::create_dir_all(parent)?;
    }
    let mut fresh = OsString::from(file.as_os_str());
    fresh.push(".new");
    let fresh = PathBuf::from(fresh);
    let written = fs::write(&fresh, contents).and_then(|()| fs::rename(&fresh, file));
    if written.is_err() {
        // Gone already when the folder itself couldn't be written to.
        let _ = fs::remove_file(&fresh);
    }
    written
}

#[cfg(test)]
mod tests {
    use super::*;

    fn folder(name: &str) -> PathBuf {
        let folder = std::env::temp_dir().join(format!(
            "daemon-serve-whole-{name}-{}",
            std::process::id()
        ));
        let _ = fs::remove_dir_all(&folder);
        folder
    }

    #[test]
    fn a_gone_folder_is_made_again_only_when_asked() {
        let made = folder("made").join("record.json");
        write(&made, "{}", Folder::MadeAgain).expect("the folder was made again");
        assert_eq!(
            fs::read_to_string(&made).expect("the record"),
            "{}",
            "the record isn't what was written"
        );
        let gone = folder("gone").join("record.json");
        assert!(
            write(&gone, "{}", Folder::LeftGone).is_err(),
            "a folder to be left gone was made"
        );
        assert!(
            !gone.parent().expect("a folder").exists(),
            "a folder to be left gone was made"
        );
        let _ = fs::remove_dir_all(made.parent().expect("a folder"));
    }

    #[test]
    fn a_failed_write_leaves_no_partial() {
        let base = folder("partial");
        let file = base.join("record.json");
        // A folder in the record's place fails the rename, as a full disk
        // fails a write partway through.
        fs::create_dir_all(file.join("in-the-way")).expect("a folder in the record's place");
        assert!(
            write(&file, "{}", Folder::LeftGone).is_err(),
            "a write over a folder succeeded"
        );
        assert!(
            !base.join("record.json.new").exists(),
            "a failed write left its partial file holding the space"
        );
        let _ = fs::remove_dir_all(&base);
    }
}
