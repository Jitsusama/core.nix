//! When each host was last read, kept between rounds so no host is read
//! sooner than its `every` seconds after the last time, whatever starts
//! the rounds, and whether that read came to nothing, so a host that
//! failed isn't taken as read through the rounds it isn't due. One file
//! in the reader's state folder, written whole through a file beside it
//! and renamed over it.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::io::{self, Write};
use std::os::unix::fs::OpenOptionsExt;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use serde_json::Value;

/// When each host was last read, in seconds since the epoch, by its
/// name, and the hosts whose last read read none.
#[derive(Debug, Default, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Marks {
    read_at: BTreeMap<String, u64>,
    #[serde(default)]
    read_none: BTreeSet<String>,
}

/// The marks' file in the reader's state `folder`.
pub fn file(folder: &Path) -> PathBuf {
    folder.join("read-at.json")
}

impl Marks {
    /// The marks `file` keeps: none where no round has kept any yet, and
    /// otherwise why they can't be read.
    pub fn read(file: &Path) -> Result<Self, String> {
        let text = match fs::read_to_string(file) {
            Ok(text) => text,
            Err(why) if why.kind() == io::ErrorKind::NotFound => return Ok(Self::default()),
            Err(why) => return Err(why.to_string()),
        };
        let kept: Value = serde_json::from_str(&text).map_err(|why| why.to_string())?;
        // A reader before this one kept the times alone, a host each: no
        // host is named `read_at`, so the two are told apart by it.
        if kept.get("read_at").is_some_and(Value::is_object) {
            serde_json::from_value(kept).map_err(|why| why.to_string())
        } else {
            serde_json::from_value(kept)
                .map(|read_at| Self {
                    read_at,
                    read_none: BTreeSet::new(),
                })
                .map_err(|why| why.to_string())
        }
    }

    /// Whether `host`, read at most every `every` seconds, may be read at
    /// `now`: it was never read, `every` seconds have passed since it
    /// was, or its mark is ahead of the clock, as after the clock is set
    /// back, when waiting for the mark could wait for good.
    pub fn due(&self, host: &str, every: u64, now: u64) -> bool {
        self.read_at
            .get(host)
            .is_none_or(|&read_at| read_at > now || now - read_at >= every)
    }

    /// Marks `host` as tried at `now`, and whether anything `read` it.
    pub fn mark(&mut self, host: &str, now: u64, read: bool) {
        self.read_at.insert(host.to_owned(), now);
        if read {
            self.read_none.remove(host);
        } else {
            self.read_none.insert(host.to_owned());
        }
    }

    /// Whether `host`'s last read read none of it.
    pub fn read_none(&self, host: &str) -> bool {
        self.read_none.contains(host)
    }

    /// Forgets every host `named` doesn't hold, so a host the machine no
    /// longer names leaves no mark behind.
    pub fn keep_only(&mut self, named: impl Fn(&str) -> bool) {
        self.read_at.retain(|host, _| named(host));
        self.read_none.retain(|host| named(host));
    }

    /// Keeps the marks at `file`, its owner's alone.
    pub fn keep(&self, file: &Path) -> io::Result<()> {
        let beside = file.with_extension("json.new");
        let mut draft = fs::OpenOptions::new()
            .write(true)
            .create(true)
            .truncate(true)
            .mode(0o600)
            .open(&beside)?;
        draft.write_all(&serde_json::to_vec(self).map_err(io::Error::other)?)?;
        draft.sync_all()?;
        fs::rename(&beside, file)
    }
}

#[cfg(test)]
mod tests {
    use std::os::unix::fs::PermissionsExt;

    use super::*;

    #[test]
    fn a_host_is_due_once_its_seconds_have_passed_and_never_sooner() {
        let mut marks = Marks::default();
        assert!(
            marks.due("git.example", 60, 1000),
            "a host never read is due"
        );
        marks.mark("git.example", 1000, true);
        for (now, due) in [(1000, false), (1059, false), (1060, true), (5000, true)] {
            assert_eq!(marks.due("git.example", 60, now), due, "at {now}");
        }
        assert!(
            marks.due("forge", 60, 1001),
            "another host's mark holds no other back"
        );
        assert!(
            marks.due("git.example", 60, 900),
            "a mark ahead of the clock holds nothing back"
        );
    }

    #[test]
    fn marks_are_kept_whole_for_their_owner_alone_and_read_back() {
        let folder = tempfile::tempdir().expect("a folder");
        let file = file(folder.path());
        assert_eq!(
            Marks::read(&file),
            Ok(Marks::default()),
            "none kept yet is none"
        );
        let mut marks = Marks::default();
        marks.mark("git.example", 1000, false);
        marks.mark("gone.example", 900, false);
        marks.keep_only(|host| host == "git.example");
        marks.keep(&file).expect("they are kept");
        assert_eq!(
            Marks::read(&file),
            Ok(marks.clone()),
            "what was kept is read back as it was"
        );
        assert!(
            marks.read_none("git.example") && !marks.read_none("gone.example"),
            "a host read none of is kept so, and one forgotten leaves nothing"
        );
        marks.mark("git.example", 1060, true);
        assert!(
            !marks.read_none("git.example"),
            "a host read again is no longer one read none of"
        );
        let mode = fs::metadata(&file)
            .expect("the file is there")
            .permissions()
            .mode();
        assert_eq!(mode & 0o777, 0o600, "the marks are their owner's alone");
        assert_eq!(
            fs::read_dir(folder.path())
                .expect("the folder is read")
                .count(),
            1,
            "the draft beside it is gone"
        );
    }

    #[test]
    fn marks_that_cant_be_read_say_why_rather_than_reading_as_none() {
        let folder = tempfile::tempdir().expect("a folder");
        let file = file(folder.path());
        fs::write(&file, "{\"git.example\": ").expect("half a file is written");
        let why = Marks::read(&file).expect_err("half a file is no marks");
        assert!(why.contains("EOF"), "{why}");
    }

    #[test]
    fn marks_an_earlier_reader_kept_are_read_as_every_host_read_well() {
        let folder = tempfile::tempdir().expect("a folder");
        let file = file(folder.path());
        fs::write(&file, "{\"git.example\": 1000}").expect("an earlier reader's file");
        let marks = Marks::read(&file).expect("an earlier reader's marks are read");
        assert!(
            !marks.due("git.example", 60, 1030) && !marks.read_none("git.example"),
            "its time holds, and it is taken as read"
        );
    }
}
