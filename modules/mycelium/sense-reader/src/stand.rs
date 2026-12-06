//! How the reader stands as its source's receptor, said to each realm's
//! node once a round is made (`mycelium receptors say`), so what reads a
//! source for the cells that sense it is that source's receptor cell on
//! mycelium's networks, and the node says in its record how many units
//! cells want of it (mycelium's PROTOCOL.md, Receptors).
//!
//! Only fixed words and integers are said: the source the reader was
//! started for, a state of mycelium's own, how often its sayings come
//! and the process that keeps them. It counts nothing for its person, so
//! it says no count, which mycelium takes as none, and nothing a host's
//! program said reaches the saying.
//!
//! A round is made by a timer and its process ends with it, so the
//! process said is the one that keeps the rounds coming, the reader's
//! parent: mycelium marks a receptor off once that is gone, and failing
//! once it is three rounds late. That process outlives a reader the
//! machine stops running, so one that leaves says itself `off` on the
//! way (`--off`, which ../readers.nix has a unit run as it is stopped
//! or taken away), by a process of its own that is gone the moment it
//! has spoken. The rounds are a timer's wait apart from one's end to
//! the next's start, so what is said is that wait and how long the
//! round itself ran ([`said_every`]): a slow round is then not read as
//! a late one.
//!
//! A mycelium built before a receptor could be of the reader's source
//! refuses the saying. The round is no shorter for it, since reading is
//! what a round is for, and the refusal is said once, again when its
//! words change, and again each day it lasts, kept between rounds in
//! the reader's state folder (`unsaid.json`): a node refusing every
//! round doesn't fill the journal with one line a minute, and one that
//! refuses for weeks still says so where somebody will look.

use std::collections::BTreeMap;
use std::fs;
use std::io::{self, Write};
use std::os::unix::fs::OpenOptionsExt;
use std::path::{Path, PathBuf};
use std::time::Duration;

use serde::{Deserialize, Serialize};

/// How long a refusal that lasts goes unsaid, in seconds: a day.
const SAID_AGAIN_AFTER: u64 = 24 * 60 * 60;

/// The seconds a round's own length is counted in, so two rounds of
/// about one length say one number.
const ROUND_TO: u64 = 10;

/// What keeps the reader's rounds coming, which it says itself by.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Kept {
    /// How many seconds pass between one round's end and the next.
    pub every: u64,
    /// The process that starts each round, which mycelium marks the
    /// receptor off without.
    pub keeper: u32,
}

/// How often the reader's sayings come, for one whose rounds are
/// `every` seconds apart and whose round `ran` this long before it
/// spoke: the two together, the round's length in whole tens of
/// seconds, since a saying follows the last by the wait and the round.
pub fn said_every(every: u64, ran: Duration) -> u64 {
    every.max(1) + ran.as_secs() / ROUND_TO * ROUND_TO
}

/// How a realm's part of a round went, in mycelium's words for a
/// receptor.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum State {
    /// Its cells want something, and none of it went unread or untaken.
    Reading,
    /// Its cells want nothing of the source.
    Quiet,
    /// Its node didn't say what is wanted or take what was found, or
    /// something wanted is of a host that wasn't read.
    Failing,
}

/// The state a reader says as it leaves, in mycelium's word. No round
/// ends in it, so it is no [`State`]: nothing is asked or read to say it.
pub const OFF: &str = "off";

impl State {
    /// The state's word, as mycelium takes it.
    pub fn word(self) -> &'static str {
        match self {
            Self::Reading => "reading",
            Self::Quiet => "quiet",
            Self::Failing => "failing",
        }
    }
}

/// One realm's refusal as it was last said: its words, and when, in
/// seconds since the epoch.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct Refusal {
    why: String,
    at: u64,
}

/// A refusal as the file keeps it: with when it was said, or as a
/// reader before this one kept it, its words alone, which reads as said
/// long ago.
#[derive(Deserialize)]
#[serde(untagged)]
enum KeptRefusal {
    Dated(Refusal),
    Undated(String),
}

/// Why each realm's node last refused to be told how the reader stands,
/// by the realm, kept so a refusal is said once a day.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Unsaid {
    refusals: BTreeMap<String, Refusal>,
}

/// The refusals' file in the reader's state `folder`.
pub fn file(folder: &Path) -> PathBuf {
    folder.join("unsaid.json")
}

impl Unsaid {
    /// The refusals `file` keeps: none where no round has kept any, and
    /// otherwise why they can't be read, when the worst of taking them
    /// as none is a refusal said once more.
    pub fn read(file: &Path) -> Result<Self, String> {
        let text = match fs::read_to_string(file) {
            Ok(text) => text,
            Err(why) if why.kind() == io::ErrorKind::NotFound => return Ok(Self::default()),
            Err(why) => return Err(why.to_string()),
        };
        let kept: BTreeMap<String, KeptRefusal> =
            serde_json::from_str(&text).map_err(|why| why.to_string())?;
        let refusals = kept
            .into_iter()
            .map(|(realm, kept)| {
                let refusal = match kept {
                    KeptRefusal::Dated(refusal) => refusal,
                    KeptRefusal::Undated(why) => Refusal { why, at: 0 },
                };
                (realm, refusal)
            })
            .collect();
        Ok(Self { refusals })
    }

    /// Takes that `realm`'s node refused at `now`, saying `why`: whether
    /// that is news, so said, or what it refused with the last time,
    /// said less than a day ago. A clock set back reads as a day gone,
    /// so a refusal is never held unsaid by a stamp ahead of the clock.
    pub fn refused(&mut self, realm: &str, why: &str, now: u64) -> bool {
        let known = self.refusals.get(realm).is_some_and(|last| {
            last.why == why && last.at <= now && now - last.at < SAID_AGAIN_AFTER
        });
        if !known {
            let refusal = Refusal {
                why: why.to_owned(),
                at: now,
            };
            self.refusals.insert(realm.to_owned(), refusal);
        }
        !known
    }

    /// Takes that `realm`'s node was told, so its next refusal is news.
    pub fn told(&mut self, realm: &str) {
        self.refusals.remove(realm);
    }

    /// Forgets every realm `named` doesn't hold, so a realm the machine
    /// left leaves no refusal behind.
    pub fn keep_only(&mut self, named: impl Fn(&str) -> bool) {
        self.refusals.retain(|realm, _| named(realm));
    }

    /// Keeps the refusals at `file`, its owner's alone, or leaves no
    /// file where there are none.
    pub fn keep(&self, file: &Path) -> io::Result<()> {
        if self.refusals.is_empty() {
            return match fs::remove_file(file) {
                Err(why) if why.kind() != io::ErrorKind::NotFound => Err(why),
                _ => Ok(()),
            };
        }
        let beside = file.with_extension("json.new");
        let mut draft = fs::OpenOptions::new()
            .write(true)
            .create(true)
            .truncate(true)
            .mode(0o600)
            .open(&beside)?;
        draft.write_all(&serde_json::to_vec(&self.refusals).map_err(io::Error::other)?)?;
        draft.sync_all()?;
        fs::rename(&beside, file)
    }
}

#[cfg(test)]
mod tests {
    use std::os::unix::fs::PermissionsExt;

    use super::*;

    #[test]
    fn a_refusal_is_news_once_and_again_only_when_its_words_change_or_it_was_told_between() {
        let mut unsaid = Unsaid::default();
        assert!(
            unsaid.refused("home", "it ended 2", 1000),
            "the first is news"
        );
        assert!(
            !unsaid.refused("home", "it ended 2", 1060),
            "the same again isn't"
        );
        assert!(
            unsaid.refused("work", "it ended 2", 1060),
            "another realm's is"
        );
        assert!(
            unsaid.refused("home", "it ended 1", 1120),
            "other words are"
        );
        unsaid.told("home");
        assert!(
            unsaid.refused("home", "it ended 1", 1180),
            "and the same words are, once it was told between"
        );
    }

    #[test]
    fn a_refusal_that_lasts_is_said_again_each_day_and_never_held_by_a_clock_set_back() {
        let mut unsaid = Unsaid::default();
        let day = SAID_AGAIN_AFTER;
        assert!(
            unsaid.refused("home", "it ended 2", 1000),
            "the first is news"
        );
        assert!(
            !unsaid.refused("home", "it ended 2", 1000 + day - 1),
            "within the day it was said in, it isn't said again"
        );
        assert!(
            unsaid.refused("home", "it ended 2", 1000 + day),
            "a day on it is said again"
        );
        assert!(
            !unsaid.refused("home", "it ended 2", 1000 + day + 60),
            "and that saying starts its day anew"
        );
        assert!(
            unsaid.refused("home", "it ended 2", 500),
            "a saying stamped ahead of the clock holds nothing unsaid"
        );
    }

    #[test]
    fn what_is_said_of_how_often_is_the_wait_and_the_round_s_own_length() {
        for (every, ran, said) in [
            (60, 0, 60),
            (60, 9, 60),
            (60, 10, 70),
            (60, 125, 180),
            (0, 0, 1),
        ] {
            assert_eq!(
                said_every(every, Duration::from_secs(ran)),
                said,
                "rounds {every} s apart, one that ran {ran} s"
            );
        }
    }

    #[test]
    fn refusals_are_kept_for_their_owner_alone_and_none_leaves_no_file() {
        let folder = tempfile::tempdir().expect("a folder");
        let file = file(folder.path());
        assert_eq!(
            Unsaid::read(&file),
            Ok(Unsaid::default()),
            "none kept is none"
        );
        let mut unsaid = Unsaid::default();
        unsaid.refused("home", "it ended 2", 1000);
        unsaid.refused("gone", "it ended 2", 1000);
        unsaid.keep_only(|realm| realm == "home");
        unsaid.keep(&file).expect("they are kept");
        assert_eq!(
            Unsaid::read(&file),
            Ok(unsaid.clone()),
            "what was kept is read back as it was"
        );
        let mode = fs::metadata(&file)
            .expect("the file is there")
            .permissions()
            .mode();
        assert_eq!(mode & 0o777, 0o600, "the refusals are their owner's alone");
        unsaid.told("home");
        unsaid.keep(&file).expect("none are kept");
        assert_eq!(
            fs::read_dir(folder.path())
                .expect("the folder is read")
                .count(),
            0,
            "with none to keep neither the file nor its draft is left"
        );
    }

    #[test]
    fn refusals_that_cant_be_read_say_why_and_one_kept_undated_is_said_once_more() {
        let folder = tempfile::tempdir().expect("a folder");
        let file = file(folder.path());
        fs::write(&file, "{\"home\": ").expect("half a file is written");
        let why = Unsaid::read(&file).expect_err("half a file is no refusals");
        assert!(why.contains("EOF"), "{why}");
        fs::write(&file, "{\"home\": \"it ended 2\"}").expect("an earlier reader's file");
        let mut unsaid = Unsaid::read(&file).expect("an earlier reader's file is read");
        assert!(
            unsaid.refused("home", "it ended 2", 1_800_000_000),
            "what an earlier reader kept with no date reads as said long ago"
        );
        assert!(
            !unsaid.refused("home", "it ended 2", 1_800_000_060),
            "and once said again it holds for its day"
        );
    }
}
