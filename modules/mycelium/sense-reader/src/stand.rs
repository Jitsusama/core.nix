//! How the reader stands as its source's receptor, said to each realm's
//! node once a round is made (`mycelium receptors say`), so what reads a
//! source for the cells that sense it is that source's receptor cell on
//! mycelium's networks, and the node says in its record how many units
//! cells want of it (mycelium's PROTOCOL.md, Receptors).
//!
//! Only fixed words and integers are said: the source the reader was
//! started for, a state of mycelium's own, how often its rounds are made
//! and the process that keeps them. It counts nothing for its person, so
//! it says no count, and nothing a host's program said reaches the
//! saying.
//!
//! A round is made by a timer and its process ends with it, so the
//! process said is the one that keeps the rounds coming, the reader's
//! parent: mycelium marks a receptor off once that is gone, and failing
//! once it is three rounds late.
//!
//! A mycelium built before a receptor could be of the reader's source
//! refuses the saying. The round is no shorter for it, since reading is
//! what a round is for, and the refusal is said once, and again only
//! when its words change, kept between rounds in the reader's state
//! folder (`unsaid.json`), so a node refusing every round doesn't fill
//! the journal with one line a minute.

use std::collections::BTreeMap;
use std::fs;
use std::io::{self, Write};
use std::os::unix::fs::OpenOptionsExt;
use std::path::{Path, PathBuf};

/// What keeps the reader's rounds coming, which it says itself by.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Kept {
    /// How many seconds pass between two rounds.
    pub every: u64,
    /// The process that starts each round, which mycelium marks the
    /// receptor off without.
    pub keeper: u32,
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

/// Why each realm's node last refused to be told how the reader stands,
/// by the realm, kept so a refusal is said once.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Unsaid {
    why: BTreeMap<String, String>,
}

/// The refusals' file in the reader's state `folder`.
pub fn file(folder: &Path) -> PathBuf {
    folder.join("unsaid.json")
}

impl Unsaid {
    /// The refusals `file` keeps: none where it holds none or can't be
    /// read, when a refusal is only said once more.
    pub fn read(file: &Path) -> Self {
        // A file not there, or not read, holds no refusal already said:
        // the worst of it is one said a second time.
        fs::read_to_string(file)
            .ok()
            .and_then(|text| serde_json::from_str(&text).ok())
            .map(|why| Self { why })
            .unwrap_or_default()
    }

    /// Takes that `realm`'s node refused, saying `why`: whether that is
    /// news, so said, or what it refused with the last time.
    pub fn refused(&mut self, realm: &str, why: &str) -> bool {
        let known = self.why.get(realm).is_some_and(|last| last == why);
        if !known {
            self.why.insert(realm.to_owned(), why.to_owned());
        }
        !known
    }

    /// Takes that `realm`'s node was told, so its next refusal is news.
    pub fn told(&mut self, realm: &str) {
        self.why.remove(realm);
    }

    /// Forgets every realm `named` doesn't hold, so a realm the machine
    /// left leaves no refusal behind.
    pub fn keep_only(&mut self, named: impl Fn(&str) -> bool) {
        self.why.retain(|realm, _| named(realm));
    }

    /// Keeps the refusals at `file`, its owner's alone, or leaves no
    /// file where there are none.
    pub fn keep(&self, file: &Path) -> io::Result<()> {
        if self.why.is_empty() {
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
        draft.write_all(&serde_json::to_vec(&self.why).map_err(io::Error::other)?)?;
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
        assert!(unsaid.refused("home", "it ended 2"), "the first is news");
        assert!(
            !unsaid.refused("home", "it ended 2"),
            "the same again isn't"
        );
        assert!(unsaid.refused("work", "it ended 2"), "another realm's is");
        assert!(unsaid.refused("home", "it ended 1"), "other words are");
        unsaid.told("home");
        assert!(
            unsaid.refused("home", "it ended 1"),
            "and the same words are, once it was told between"
        );
    }

    #[test]
    fn refusals_are_kept_for_their_owner_alone_and_none_leaves_no_file() {
        let folder = tempfile::tempdir().expect("a folder");
        let file = file(folder.path());
        assert_eq!(Unsaid::read(&file), Unsaid::default(), "none kept is none");
        let mut unsaid = Unsaid::default();
        unsaid.refused("home", "it ended 2");
        unsaid.refused("gone", "it ended 2");
        unsaid.keep_only(|realm| realm == "home");
        unsaid.keep(&file).expect("they are kept");
        assert_eq!(Unsaid::read(&file), unsaid);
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
        fs::write(&file, "{\"home\": ").expect("half a file is written");
        assert_eq!(
            Unsaid::read(&file),
            Unsaid::default(),
            "a file that can't be read is none, so a refusal is said once more"
        );
    }
}
