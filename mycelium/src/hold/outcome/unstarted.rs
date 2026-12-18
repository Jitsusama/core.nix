//! What a holder tried when a start of its program failed, kept beside
//! how its hold ends.
//!
//! A holder starts its parked program again with the command named
//! for it, and of one that can't start a line in its window is not
//! enough: of a hold named a bare `pi` its holder can't find, it
//! says «No such file or directory» of nothing, and nothing on the
//! machine says which program that was. So a holder whose start
//! fails keeps what it tried, as `<id>.unstarted` in the folder of
//! held sessions ([`keep`]): the program it ran, which is the first
//! of the words it started, launcher included; how many words those
//! were; the system's error;
//! whether it was the program or the folder it starts in that failed;
//! which naming gave the command; the build the holder itself runs
//! from; and, where it then fell back to the command its record held
//! before, how that start fared. It never keeps the words themselves:
//! a first command holds whatever its session was asked.
//!
//! It is kept by an outcome's rules ([`super`]): whole or not at all,
//! readable by this login alone, on this machine and over no link,
//! for [`super::KEPT_FOR`]. It stands through a fall-back's own good
//! start, since that is when it is read, and goes when a later start
//! of a command named for that hold succeeds, or when a hold begins
//! again as that id ([`super::forget`]). It is the holder's own, one a
//! hold: no node keeps or counts it. A node that tells what it says
//! marks beside it that it did ([`told`]), and the mark goes when it
//! does.

use std::fs;
use std::io::{self, Read as _, Write as _};
use std::os::unix::fs::OpenOptionsExt as _;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use super::{LINE_MOST, shows};

/// The most of the file read, far past what it keeps.
const READ_MOST: u64 = 8 * 1024;

/// The most characters kept of the system's error, which names a
/// folder where the folder is what failed.
const ERROR_MOST: usize = 2 * LINE_MOST;

/// Which naming gave the command that didn't start.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Named {
    /// The one anyone else named for it ([`crate::hold::next`]).
    Next,
    /// The one its program named as it parked ([`crate::hold::again`]).
    Again,
    /// The one its node resumes it by ([`crate::hold::resume`]).
    Resume,
}

/// What of a start failed.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Failed {
    /// The program: the system wouldn't run the first of its words.
    Program,
    /// The folder it starts in, which its account can't enter.
    Folder,
}

/// How the start of the command a hold's record held before fared.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum AsHeld {
    /// It started, so the hold runs its older command.
    Started,
    /// It didn't start either, so the hold is parked.
    Unstarted,
}

/// What a holder tried when a start of its program failed.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Unstarted {
    /// The hold's id.
    pub id: String,
    /// When the start failed, as an RFC 3339 time.
    pub at: String,
    /// Which naming gave the command, left out where it was the one
    /// the hold's record already held.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub named: Option<Named>,
    /// The program it ran: the first of the words it started, the
    /// launcher's where it starts through one.
    pub program: String,
    /// How many words it started, the program among them.
    pub words: u32,
    /// The system's error, in the words a first start that fails
    /// keeps as its hold's last.
    pub error: String,
    /// The system's number for that error, where it gave one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub errno: Option<i32>,
    /// Whether the program or the folder failed.
    pub failed: Failed,
    /// The path the holder's own program runs from, where the system
    /// says it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub build: Option<String>,
    /// How the command its record held before fared, where the holder
    /// fell back to it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub as_held: Option<AsHeld>,
}

/// Where what the holder of the hold `id` in `dir` tried is kept.
#[must_use]
pub fn path(dir: &Path, id: &str) -> PathBuf {
    dir.join(format!("{id}.unstarted"))
}

/// Where the node of this machine marks that it told what the holder
/// of the hold `id` in `dir` tried: the node's own word beside the
/// hold, holding when the start it told of failed, so a node started
/// after it tells none twice. It goes whenever what was tried goes.
#[must_use]
pub fn told(dir: &Path, id: &str) -> PathBuf {
    dir.join(format!("{id}.unstarted.told"))
}

/// The holds in `dir` of which something tried is kept, by their
/// ids, from one reading of the folder.
#[must_use]
pub fn kept_in(dir: &Path) -> Vec<String> {
    let entries = fs::read_dir(dir).into_iter().flatten();
    let names = entries.filter_map(|entry| entry.ok()?.file_name().into_string().ok());
    names
        .filter_map(|name| name.strip_suffix(".unstarted").map(str::to_owned))
        .filter(|id| crate::hold::is_an_id(id))
        .collect()
}

/// `word` as it is kept and said: at most `most` characters, none a
/// terminal would act on.
fn kept_word(word: &str, most: usize) -> String {
    word.chars()
        .filter(|shown| shows(*shown))
        .take(most)
        .collect()
}

impl Unstarted {
    /// This as it is kept, read and said: each of its words cut, with
    /// nothing in it a terminal would act on.
    #[must_use]
    pub fn plain(self) -> Self {
        Self {
            id: kept_word(&self.id, LINE_MOST),
            at: kept_word(&self.at, LINE_MOST),
            program: kept_word(&self.program, LINE_MOST),
            error: kept_word(&self.error, ERROR_MOST),
            build: self.build.map(|build| kept_word(&build, ERROR_MOST)),
            ..self
        }
    }
}

/// Keeps `tried` in `dir`, whole or not at all, readable by this login
/// alone, over whatever was kept of that hold before.
///
/// # Errors
///
/// Where the file can't be written.
pub fn keep(dir: &Path, tried: &Unstarted) -> io::Result<()> {
    let writing = dir.join(format!(".{}.unstarted.part", tried.id));
    // One left part-written goes first, and one put there since is
    // refused rather than followed, as an outcome's is.
    let _ = fs::remove_file(&writing);
    let said = serde_json::to_vec(&tried.clone().plain()).map_err(io::Error::other)?;
    let written = fs::File::options()
        .write(true)
        .create_new(true)
        .mode(0o600)
        .open(&writing)
        .and_then(|mut file| file.write_all(&said))
        .and_then(|()| fs::rename(&writing, path(dir, &tried.id)));
    if written.is_err() {
        let _ = fs::remove_file(&writing);
    }
    written
}

/// What the holder of the hold `id` in `dir` tried when a start of
/// its program last failed, if that is kept: none where nothing is,
/// where what is kept won't read, or where it names another hold.
/// Never a link followed, a pipe waited on or a terminal taken, since
/// anything of this login may have put one there.
#[must_use]
pub fn read(dir: &Path, id: &str) -> Option<Unstarted> {
    use rustix::fs::{Mode, OFlags};
    let flags =
        OFlags::RDONLY | OFlags::NOFOLLOW | OFlags::NONBLOCK | OFlags::NOCTTY | OFlags::CLOEXEC;
    let file = fs::File::from(rustix::fs::open(path(dir, id), flags, Mode::empty()).ok()?);
    if !file.metadata().ok()?.is_file() {
        return None;
    }
    let mut said = Vec::new();
    file.take(READ_MOST).read_to_end(&mut said).ok()?;
    let tried: Unstarted = serde_json::from_slice(&said).ok()?;
    Some(tried.plain()).filter(|tried| tried.id == id)
}

/// Takes away what is kept of the hold `id` in `dir`, as a start of a
/// command named for it that succeeds does, and with it the node's
/// mark that it told it ([`told`]).
pub fn forget(dir: &Path, id: &str) {
    // One never kept leaves nothing to take away.
    let _ = fs::remove_file(path(dir, id));
    let _ = fs::remove_file(told(dir, id));
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tried(id: &str) -> Unstarted {
        Unstarted {
            id: id.to_owned(),
            at: "2026-12-18T05:44:10Z".to_owned(),
            named: Some(Named::Again),
            program: "pi".to_owned(),
            words: 3,
            error: "No such file or directory (os error 2)".to_owned(),
            errno: Some(2),
            failed: Failed::Program,
            build: Some("/nix/store/mycelium/bin/mycelium".to_owned()),
            as_held: Some(AsHeld::Started),
        }
    }

    #[test]
    fn what_a_holder_tried_is_kept_whole_for_its_login_alone() {
        use std::os::unix::fs::PermissionsExt as _;
        let dir = tempfile::tempdir().expect("a temporary folder");
        keep(dir.path(), &tried("t1")).expect("it is kept");
        assert_eq!(read(dir.path(), "t1"), Some(tried("t1")));
        let file = path(dir.path(), "t1");
        let mode = fs::metadata(&file).expect("it is there").permissions();
        assert_eq!(mode.mode() & 0o777, 0o600, "this login's alone");
        let said: serde_json::Value =
            serde_json::from_slice(&fs::read(&file).expect("it reads")).expect("JSON");
        assert_eq!(
            said,
            serde_json::json!({
                "id": "t1",
                "at": "2026-12-18T05:44:10Z",
                "named": "again",
                "program": "pi",
                "words": 3,
                "error": "No such file or directory (os error 2)",
                "errno": 2,
                "failed": "program",
                "build": "/nix/store/mycelium/bin/mycelium",
                "as_held": "started",
            }),
            "by the names its readers take"
        );
    }

    #[test]
    fn what_a_holder_tried_says_only_what_it_has() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let bare = Unstarted {
            named: None,
            errno: None,
            failed: Failed::Folder,
            build: None,
            as_held: None,
            ..tried("t2")
        };
        keep(dir.path(), &bare).expect("it is kept");
        let said = fs::read_to_string(path(dir.path(), "t2")).expect("it reads");
        for left_out in ["named", "errno", "build", "as_held"] {
            assert!(!said.contains(left_out), "{left_out} is left out: {said}");
        }
        assert!(said.contains(r#""failed":"folder""#), "{said}");
        assert_eq!(read(dir.path(), "t2"), Some(bare));
    }

    #[test]
    fn what_a_holder_tried_is_kept_cut_and_plain() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let long = Unstarted {
            program: format!("\u{1b}[31m{}", "p".repeat(LINE_MOST * 2)),
            error: "e".repeat(ERROR_MOST * 2),
            ..tried("t3")
        };
        keep(dir.path(), &long).expect("it is kept");
        let kept = read(dir.path(), "t3").expect("it reads");
        assert_eq!(
            kept.program,
            format!("[31m{}", "p".repeat(LINE_MOST - 4)),
            "no escape, and no more than a line"
        );
        assert_eq!(kept.error.chars().count(), ERROR_MOST);
    }

    #[test]
    fn what_was_tried_of_another_hold_or_wont_read_says_nothing() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        assert_eq!(read(dir.path(), "t4"), None, "none kept");
        keep(dir.path(), &tried("t4")).expect("it is kept");
        fs::rename(path(dir.path(), "t4"), path(dir.path(), "t5")).expect("named for another");
        assert_eq!(read(dir.path(), "t5"), None, "one named for another hold");
        fs::write(path(dir.path(), "t6"), b"not json").expect("written");
        assert_eq!(read(dir.path(), "t6"), None, "one that won't read");
        std::os::unix::fs::symlink(path(dir.path(), "t5"), path(dir.path(), "t7"))
            .expect("a link is laid");
        assert_eq!(read(dir.path(), "t7"), None, "a link is never followed");
    }

    #[test]
    fn what_a_holder_tried_goes_when_forgotten_and_when_its_hold_begins_again() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        keep(dir.path(), &tried("t8")).expect("it is kept");
        forget(dir.path(), "t8");
        assert_eq!(read(dir.path(), "t8"), None, "forgotten");
        keep(dir.path(), &tried("t8")).expect("it is kept again");
        crate::hold::outcome::forget(dir.path(), "t8");
        assert_eq!(read(dir.path(), "t8"), None, "a hold begun again as its id");
    }

    // A node marks beside a hold that it told what its holder tried.
    // A mark that outlived what it is of would say a later failure of
    // that hold was told, were it written at the same moment, and
    // would lie in the folder for good.
    #[test]
    fn the_nodes_mark_that_it_told_goes_whenever_what_was_tried_goes() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let mark = told(dir.path(), "t9");
        assert_eq!(
            mark,
            dir.path().join("t9.unstarted.told"),
            "the mark lies beside what was tried, named for its hold"
        );
        let each: [fn(&Path, &str); 2] = [forget, crate::hold::outcome::forget];
        for forgets in each {
            keep(dir.path(), &tried("t9")).expect("it is kept");
            fs::write(&mark, "2026-12-18T05:44:10Z").expect("the node marks it told");
            forgets(dir.path(), "t9");
            assert!(!mark.exists(), "the mark goes with it");
        }
    }

    // The node reads which holds keep something tried at each look it
    // makes, so it reads the folder once and opens no record: only
    // what is named as an id's own file counts, never a mark, a part
    // written one or a name that is no id.
    #[test]
    fn the_holds_that_keep_something_tried_are_listed_by_their_ids() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        assert!(kept_in(dir.path()).is_empty(), "none kept");
        for id in ["b2", "a1"] {
            keep(dir.path(), &tried(id)).expect("it is kept");
        }
        fs::write(told(dir.path(), "c3"), "a mark alone").expect("written");
        fs::write(dir.path().join(".d4.unstarted.part"), "{").expect("written");
        fs::write(dir.path().join("no id.unstarted"), "{}").expect("written");
        fs::write(dir.path().join("a1.ended"), "{}").expect("written");

        let mut kept = kept_in(dir.path());
        kept.sort();

        assert_eq!(
            kept,
            ["a1", "b2"],
            "each hold a holder kept a failed start of, and no other file's"
        );
    }
}
