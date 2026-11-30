//! The record eero keeps on the disk for net and the shell, kept so a cycle
//! that can't be written costs only the file. On 24 Nov the runtime folder
//! filled, the write failed, and eero stopped; its listeners, which are
//! sent the model from memory, lost it for the minute systemd took to
//! start it again, and the daemon began its schedule afresh. Now it keeps
//! serving, says once that the record can't be kept, again when the
//! cause changes, and again when it is. net judges the record by how long
//! its `read` has stood, so one left stale through a spell is soon taken
//! as stopped. A folder cleared away takes the daemon's socket with it,
//! which only a start makes again, so then the daemon stops for systemd
//! to start it.

use std::io;
use std::path::PathBuf;

use daemon_serve::whole::{self, Folder};

/// The record's file, and why the last cycle's couldn't be kept.
pub struct Record {
    file: PathBuf,
    failing: Option<io::ErrorKind>,
}

impl Record {
    pub const fn at(file: PathBuf) -> Self {
        Self {
            file,
            failing: None,
        }
    }

    /// Whether the last write failed, so the file lags what the daemon
    /// holds until a write works again.
    pub const fn failing(&self) -> bool {
        self.failing.is_some()
    }

    /// Keeps what a cycle `drawn`, answering as `keep` does. A cycle that
    /// drew nothing leaves the record be, unless its last write failed: a
    /// model that stands still, as while the cloud is out, is never drawn
    /// again, so the `held` one is written each wake until the file holds
    /// what the daemon does. `held` is asked only then, since it's the
    /// model written out.
    pub fn after_cycle(
        &mut self,
        drawn: Option<String>,
        held: impl FnOnce() -> Option<String>,
    ) -> Result<Option<String>, String> {
        let kept = drawn.or_else(|| if self.failing() { held() } else { None });
        kept.map_or(Ok(None), |contents| self.keep(&contents))
    }

    /// Writes `contents` whole, answering with what to say of it: the
    /// first failure of a spell, a failure of another kind than the last,
    /// since its cause changed, and the first write after one. It answers
    /// why the daemon must stop when the record's folder is gone, since the
    /// socket beside it went too and listeners can't reach a daemon whose
    /// socket only a start binds again.
    pub fn keep(&mut self, contents: &str) -> Result<Option<String>, String> {
        // Never made here: the daemon makes the folder at its start, closed
        // to every other account, beside its socket.
        match whole::write(&self.file, contents, Folder::LeftGone) {
            Ok(()) => Ok(self
                .failing
                .take()
                .map(|_| format!("eero: the record is kept again at {}", self.file.display()))),
            Err(error) if error.kind() == io::ErrorKind::NotFound => Err(format!(
                "eero's folder for the record at {} is gone, and its socket with it, \
                 so eero stops for systemd to make both again: {error}",
                self.file.display()
            )),
            Err(error) if self.failing == Some(error.kind()) => Ok(None),
            Err(error) => {
                self.failing = Some(error.kind());
                Ok(Some(format!(
                    "eero: can't write the record at {}: {error}; serving on from memory",
                    self.file.display()
                )))
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::os::unix::fs::PermissionsExt;
    use std::path::PathBuf;

    use super::Record;

    fn folder(name: &str) -> PathBuf {
        let folder =
            std::env::temp_dir().join(format!("eero-record-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&folder);
        fs::create_dir_all(&folder).expect("a folder for the test");
        folder
    }

    /// What a write says while its folder stays, as it does in every test
    /// but the one that clears it.
    fn kept(record: &mut Record, contents: &str) -> Option<String> {
        record
            .keep(contents)
            .expect("the record's folder stayed, so the daemon goes on")
    }

    #[test]
    fn a_record_is_written_whole_and_said_nothing_of() {
        let folder = folder("whole");
        let file = folder.join("home-network.json");
        let mut record = Record::at(file.clone());
        assert_eq!(kept(&mut record, "{}"), None, "a kept record was spoken of");
        assert_eq!(
            fs::read_to_string(&file).expect("the record"),
            "{}",
            "the record isn't what was kept"
        );
        assert!(
            !folder.join("home-network.json.new").exists(),
            "the partial file outlived a write"
        );
        let _ = fs::remove_dir_all(&folder);
    }

    #[test]
    fn a_record_that_cant_be_written_is_said_once_and_leaves_no_partial() {
        let folder = folder("refused");
        // A folder where the record goes can't be renamed over, so the
        // partial file is written and the rename fails, as a full disk
        // fails partway through.
        let file = folder.join("home-network.json");
        fs::create_dir_all(file.join("in-the-way")).expect("a folder in the record's place");
        let mut record = Record::at(file);
        let first = kept(&mut record, "{}");
        assert!(
            first
                .as_deref()
                .is_some_and(|said| said.contains("can't write the record")),
            "the first failure wasn't said: {first:?}"
        );
        assert_eq!(
            kept(&mut record, "{}"),
            None,
            "a failure was said twice in one spell"
        );
        assert!(
            !folder.join("home-network.json.new").exists(),
            "a failed write left its partial file holding the space"
        );
        let _ = fs::remove_dir_all(&folder);
    }

    #[test]
    fn a_record_kept_after_a_failure_says_so() {
        let folder = folder("again");
        let file = folder.join("home-network.json");
        fs::create_dir_all(file.join("in-the-way")).expect("a folder in the record's place");
        let mut record = Record::at(file.clone());
        assert!(!record.failing(), "a record never written was failing");
        assert!(kept(&mut record, "{}").is_some(), "the failure wasn't said");
        assert!(record.failing(), "a failed write wasn't held as failing");
        fs::remove_dir_all(&file).expect("the folder taken away");
        let again = kept(&mut record, "{}");
        assert!(
            again
                .as_deref()
                .is_some_and(|said| said.contains("kept again")),
            "the record kept again wasn't said: {again:?}"
        );
        assert!(!record.failing(), "a record kept again was still failing");
        assert_eq!(
            kept(&mut record, "{}"),
            None,
            "a kept record was spoken of after the spell"
        );
        let _ = fs::remove_dir_all(&folder);
    }

    #[test]
    fn a_failed_write_is_tried_again_by_a_cycle_that_drew_nothing() {
        let folder = folder("retried");
        let file = folder.join("home-network.json");
        // A folder in the record's place fails the rename, as a full disk
        // fails a write partway through.
        fs::create_dir_all(file.join("in-the-way")).expect("a folder in the record's place");
        let mut record = Record::at(file.clone());
        let failed = record
            .after_cycle(Some("{}".into()), || Some("{}".into()))
            .expect("the folder stayed");
        assert!(failed.is_some(), "the failed write wasn't said");
        fs::remove_dir_all(&file).expect("the way cleared");
        let again = record
            .after_cycle(None, || Some("{}".into()))
            .expect("the folder stayed");
        assert!(
            again
                .as_deref()
                .is_some_and(|said| said.contains("kept again")),
            "a cycle that drew nothing didn't try the failed write again: {again:?}"
        );
        assert_eq!(
            fs::read_to_string(&file).expect("the record written again"),
            "{}",
            "the record tried again isn't the model the daemon holds"
        );
        let _ = fs::remove_dir_all(&folder);
    }

    #[test]
    fn a_cycle_that_drew_nothing_leaves_a_kept_record_be() {
        let folder = folder("unmoved");
        let file = folder.join("home-network.json");
        let mut record = Record::at(file.clone());
        record
            .after_cycle(Some("{}".into()), || Some("{}".into()))
            .expect("the folder stayed");
        fs::remove_file(&file).expect("the record taken away");
        let mut asked = false;
        record
            .after_cycle(None, || {
                asked = true;
                Some("{}".into())
            })
            .expect("the folder stayed");
        assert!(
            !file.exists(),
            "a cycle that drew nothing wrote a record that hadn't failed"
        );
        assert!(
            !asked,
            "the held model was written out with nothing to keep"
        );
        let _ = fs::remove_dir_all(&folder);
    }

    #[test]
    fn a_folder_cleared_away_stops_the_daemon_rather_than_being_made_again() {
        let folder = folder("cleared");
        fs::create_dir_all(folder.join("eero")).expect("the record's folder");
        let file = folder.join("eero").join("home-network.json");
        let mut record = Record::at(file);
        assert_eq!(
            record.keep("{}"),
            Ok(None),
            "the first record was spoken of"
        );
        fs::remove_dir_all(folder.join("eero")).expect("the folder cleared");
        let stopped = record.keep("{}");
        assert!(
            stopped
                .as_ref()
                .is_err_and(|why| why.contains("is gone, and its socket with it")),
            "a cleared folder didn't stop the daemon: {stopped:?}"
        );
        assert!(
            !folder.join("eero").exists(),
            "the folder was made again, at no mode its start would give it"
        );
        let _ = fs::remove_dir_all(&folder);
    }

    #[test]
    fn a_failure_that_changes_cause_is_said_again_and_the_last_record_stays_whole() {
        let folder = folder("changed");
        let file = folder.join("home-network.json");
        let mut record = Record::at(file.clone());
        assert_eq!(
            kept(&mut record, "last"),
            None,
            "the first record was spoken of"
        );
        // A folder that can't be written to refuses the partial file
        // itself, as a full disk refuses it before a byte is written.
        fs::set_permissions(&folder, fs::Permissions::from_mode(0o500)).expect("the folder shut");
        if fs::write(folder.join("probe"), "").is_ok() {
            // Run as root, which no folder's mode refuses: nothing to show.
            let _ = fs::remove_file(folder.join("probe"));
            fs::set_permissions(&folder, fs::Permissions::from_mode(0o700))
                .expect("the folder open");
            let _ = fs::remove_dir_all(&folder);
            return;
        }
        let refused = kept(&mut record, "next");
        assert!(
            refused
                .as_deref()
                .is_some_and(|said| said.contains("can't write the record")),
            "a refused write wasn't said: {refused:?}"
        );
        assert_eq!(
            fs::read_to_string(&file).expect("the last record"),
            "last",
            "a refused write cost the last record"
        );
        fs::set_permissions(&folder, fs::Permissions::from_mode(0o700)).expect("the folder open");
        fs::remove_file(&file).expect("the record taken away");
        fs::create_dir_all(file.join("in-the-way")).expect("a folder in the record's place");
        assert!(
            kept(&mut record, "next").is_some(),
            "a failure of another cause went unsaid in the same spell"
        );
        let _ = fs::remove_dir_all(&folder);
    }
}
