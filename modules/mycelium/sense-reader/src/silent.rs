//! Since when each realm's node has given no answer of what its cells
//! sense, kept between rounds so a node that is only starting ends no
//! round short.
//!
//! A machine takes a new node now and then, and the node answers
//! nothing while it starts: fourteen seconds after one began it still
//! hadn't, as seen. A round made meanwhile reads nothing for that
//! realm, which is no failure of the reader's, and a unit that failed
//! at each such start would be read as one that needs looking at. So a
//! silence counts against a round only once it has lasted
//! [`STARTS_WITHIN`], counted from the round that first met it and kept
//! in the reader's state folder (`silent.json`). A node that answers
//! is forgotten, so its next silence starts over.
//!
//! When a silence began is known only from that file. Where it can't
//! be read or kept, no silence is given any time: a reader that could
//! never write the file would otherwise take a node down for good as
//! one forever starting.

use std::collections::BTreeMap;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use crate::kept;

/// How long a node may give no answer before its silence ends a round
/// short, in seconds: several times what a node takes to start, and a
/// few of the reader's rounds, which come a minute apart at the least.
pub const STARTS_WITHIN: u64 = 300;

/// When each realm's node was first met giving no answer, in seconds
/// since the epoch, by the realm.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Silent {
    since: BTreeMap<String, u64>,
}

/// The silences' file in the reader's state `folder`.
pub fn file(folder: &Path) -> PathBuf {
    folder.join("silent.json")
}

impl Silent {
    /// The silences `file` keeps: none where no round has kept any, and
    /// otherwise why they can't be read.
    pub fn read(file: &Path) -> Result<Self, String> {
        let text = match fs::read_to_string(file) {
            Ok(text) => text,
            Err(why) if why.kind() == io::ErrorKind::NotFound => return Ok(Self::default()),
            Err(why) => return Err(why.to_string()),
        };
        let since = serde_json::from_str(&text).map_err(|why| why.to_string())?;
        Ok(Self { since })
    }

    /// Takes that `realm`'s node gave no answer at `now`, and says how
    /// many seconds it has given none: nought at the first. A silence
    /// stamped ahead of the clock is counted from `now`, so a clock set
    /// back gives it [`STARTS_WITHIN`] more and never holds it short of
    /// that for good.
    pub fn lasted(&mut self, realm: &str, now: u64) -> u64 {
        let since = self.since.entry(realm.to_owned()).or_insert(now);
        if *since > now {
            *since = now;
        }
        now - *since
    }

    /// Takes that `realm`'s node answered, so its next silence is new.
    pub fn answered(&mut self, realm: &str) {
        self.since.remove(realm);
    }

    /// Forgets every realm `named` doesn't hold, so a realm the machine
    /// left leaves no silence behind.
    pub fn keep_only(&mut self, named: impl Fn(&str) -> bool) {
        self.since.retain(|realm, _| named(realm));
    }

    /// Keeps the silences at `file`, its owner's alone, or leaves no
    /// file where there are none.
    pub fn keep(&self, file: &Path) -> io::Result<()> {
        if self.since.is_empty() {
            return match fs::remove_file(file) {
                Err(why) if why.kind() != io::ErrorKind::NotFound => Err(why),
                _ => Ok(()),
            };
        }
        kept::write(
            file,
            &serde_json::to_vec(&self.since).map_err(io::Error::other)?,
        )
    }
}

#[cfg(test)]
mod tests {
    use std::os::unix::fs::PermissionsExt;

    use super::*;

    #[test]
    fn a_silence_is_counted_from_the_round_that_first_met_it_and_anew_once_answered() {
        let mut silent = Silent::default();
        for (now, lasted) in [(1000, 0), (1060, 60), (1300, 300)] {
            assert_eq!(silent.lasted("work", now), lasted, "at {now}");
        }
        assert_eq!(
            silent.lasted("home", 1300),
            0,
            "another realm's silence is its own"
        );
        silent.answered("work");
        assert_eq!(
            silent.lasted("work", 1360),
            0,
            "one that answered between is silent anew"
        );
        assert_eq!(
            (silent.lasted("work", 900), silent.lasted("work", 960)),
            (0, 60),
            "a silence stamped ahead of the clock is counted from now, and on from there"
        );
    }

    #[test]
    fn silences_are_kept_for_their_owner_alone_and_none_leaves_no_file() {
        let folder = tempfile::tempdir().expect("a folder");
        let file = file(folder.path());
        assert_eq!(
            Silent::read(&file),
            Ok(Silent::default()),
            "none kept is none"
        );
        let mut silent = Silent::default();
        silent.lasted("work", 1000);
        silent.lasted("gone", 1000);
        silent.keep_only(|realm| realm == "work");
        silent.keep(&file).expect("they are kept");
        assert_eq!(
            Silent::read(&file),
            Ok(silent.clone()),
            "what was kept is read back as it was"
        );
        let mode = fs::metadata(&file)
            .expect("the file is there")
            .permissions()
            .mode();
        assert_eq!(mode & 0o777, 0o600, "the silences are their owner's alone");
        silent.answered("work");
        silent.keep(&file).expect("none are kept");
        assert_eq!(
            fs::read_dir(folder.path())
                .expect("the folder is read")
                .count(),
            0,
            "with none to keep neither the file nor its draft is left"
        );
    }

    #[test]
    fn silences_that_cant_be_read_say_why() {
        let folder = tempfile::tempdir().expect("a folder");
        let file = file(folder.path());
        fs::write(&file, "{\"work\": ").expect("half a file is written");
        let why = Silent::read(&file).expect_err("half a file is no silences");
        assert!(why.contains("EOF"), "{why}");
    }
}
