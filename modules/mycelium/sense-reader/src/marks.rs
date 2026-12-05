//! When each host was last read, kept between rounds so no host is read
//! sooner than its `every` seconds after the last time, whatever starts
//! the rounds. One file in the reader's state folder, written whole
//! through a file beside it and renamed over it.

use std::collections::BTreeMap;
use std::fs;
use std::io::{self, Write};
use std::os::unix::fs::OpenOptionsExt;
use std::path::{Path, PathBuf};

/// When each host was last read, in seconds since the epoch, by its name.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Marks {
    read_at: BTreeMap<String, u64>,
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
        serde_json::from_str(&text)
            .map(|read_at| Self { read_at })
            .map_err(|why| why.to_string())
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

    /// Marks `host` as read at `now`.
    pub fn mark(&mut self, host: &str, now: u64) {
        self.read_at.insert(host.to_owned(), now);
    }

    /// Forgets every host `named` doesn't hold, so a host the machine no
    /// longer names leaves no mark behind.
    pub fn keep_only(&mut self, named: impl Fn(&str) -> bool) {
        self.read_at.retain(|host, _| named(host));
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
        draft.write_all(&serde_json::to_vec(&self.read_at).map_err(io::Error::other)?)?;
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
        marks.mark("git.example", 1000);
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
        marks.mark("git.example", 1000);
        marks.mark("gone.example", 900);
        marks.keep_only(|host| host == "git.example");
        marks.keep(&file).expect("they are kept");
        assert_eq!(Marks::read(&file), Ok(marks));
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
}
