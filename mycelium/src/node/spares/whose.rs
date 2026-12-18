//! Whose the broker's records and pi's are, and how each is read.
//!
//! Found under the node's own state home they are its own account's,
//! and are read as they always were. A node told where its sessions'
//! harness keeps its state reads them there, where the sessions'
//! account writes them, a fenced session of it among them. So the
//! folders they lie in are then each opened once as a run is judged
//! and asked as opened (`theirs.rs`); each record is opened without
//! following a link at its name and without waiting, and read no
//! further than a bound, as are their number and what they hold
//! together; and one is believed only in ids that are plain names
//! and only of a folder owned by the account that owns the folder
//! the records lie in, or for a tree known by the root alone the
//! root, where neither is a folder its group or anyone may write.
//! That keeps the account from stopping the node by how much it lays
//! there, and from having another account's folder believed its own
//! tree. A refusal by them, and the log's line of one, names the
//! folder as its asker did and never the tree, whose name is that
//! account's to choose; and where the node didn't read them it says
//! so, and not that nothing is recorded. It is no boundary against
//! that account, which may rewrite or remove its records: they
//! refuse a run and spare none.

use std::borrow::Borrow;
use std::cell::{Cell, RefCell};
use std::ffi::OsStr;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use super::said::{Fault, Of};
use super::theirs::{HOLDERS_MOST, SESSIONS_MOST, Theirs, believed, each_once};
use super::{Record, Trees, quest_of, tree_under};
use crate::acts::TELLS;

/// The most ids of one kind a refusal by another account's records
/// says: past it, how many more there are.
const SAID_MOST: usize = 8;

/// Whose the records are, and what the log is told of them by.
pub(super) struct Whose<'a> {
    of: Of<'a>,
    /// Another account's, as opened for this run's judging: none
    /// where they are the node's own account's.
    theirs: Option<Theirs>,
    /// The trees of another account's records that each name more
    /// than [`HOLDERS_MOST`] sessions, so who holds them isn't known.
    crowded: RefCell<Vec<PathBuf>>,
    /// Whether a record of another account's was there and named
    /// nothing, by its own fault: whose tree it is isn't known.
    unnamed: Cell<bool>,
    /// Whether the records, either account's, name less than is
    /// there: one was at fault, or names a tree that stands and
    /// makes none, or a session that isn't believed.
    short: Cell<bool>,
}

impl<'a> Whose<'a> {
    /// Whose the records of `trees` are, as `machine`'s node judges a
    /// run. Under a folder told, the folders they lie in are opened
    /// here, once, so one made since the node started counts.
    pub(super) fn of(trees: &'a Trees, machine: &'a str) -> Self {
        let of = Of {
            machine,
            records: &trees.records,
            root: &trees.root,
            sessions: &trees.sessions,
            faulted: RefCell::default(),
        };
        let theirs = trees.told.is_some().then(|| Theirs::opened(trees, &of));
        let (crowded, unnamed) = (RefCell::default(), Cell::new(false));
        Self {
            of,
            theirs,
            crowded,
            unnamed,
            short: Cell::new(false),
        }
    }

    /// Whether the records' folder is believed as it was opened, or
    /// is the node's own or not there: what a node says of a folder
    /// told as it is made.
    pub(super) fn believed(&self) -> bool {
        !self.theirs.as_ref().is_some_and(Theirs::unread)
    }

    /// Whether a run may be spared its fence by them: by the node's
    /// own alone.
    pub(super) const fn spares(&self) -> bool {
        self.theirs.is_none()
    }

    /// The tree `real`, the path of a folder opened, stands in under
    /// the root the trees are cut under. The node's own root makes a
    /// tree of any folder in it; another account's as
    /// [`Theirs::rooted`] says.
    pub(super) fn rooted(&self, real: &Path) -> Option<PathBuf> {
        match &self.theirs {
            None => tree_under(real, self.of.root),
            Some(theirs) => theirs.rooted(real),
        }
    }

    /// The broker's records, each with its tree's path resolved. A
    /// record that can't be read, or whose tree is gone, names
    /// nothing, and one another account writes is read and believed
    /// as [`Theirs`] says. One there and unread is said in the log.
    pub(super) fn records(&self) -> Vec<Record> {
        let record = |(name, text): (String, Vec<u8>)| self.record(&name, &text);
        let records = self.read().into_iter().filter_map(record).collect();
        if !self.of.faulted.borrow().is_empty() {
            self.short.set(true);
        }
        self.of.listed();
        records
    }

    /// Lists and reads the records as [`Self::records`] does, and
    /// tells the log what that tells it of their folder and of each
    /// record unread, opening no tree a record names: for a node as
    /// it is made, which no path a record names may keep from
    /// starting. A record naming too many sessions is said by the
    /// judging that makes its tree.
    pub(super) fn tells(&self) {
        for (name, text) in self.read() {
            if serde_json::from_slice::<Record>(&text).is_err() {
                self.of.record(&name, Fault::Shapeless);
            }
        }
        self.of.listed();
    }

    /// The records, each by its name with what it holds: the node's
    /// own, or another account's as [`Theirs::listed`] reads them.
    fn read(&self) -> Vec<(String, Vec<u8>)> {
        match &self.theirs {
            None => self.own(),
            Some(theirs) => theirs.listed(&self.of, &self.unnamed),
        }
    }

    /// The node's own records, each by its name with what it holds.
    fn own(&self) -> Vec<(String, Vec<u8>)> {
        let Ok(entries) = fs::read_dir(self.of.records) else {
            return Vec::new();
        };
        let read = |path: PathBuf| {
            let name = path.file_name()?.to_string_lossy().into_owned();
            match fs::read(&path) {
                Ok(text) => Some((name, text)),
                // One gone since it was listed records no tree.
                Err(error) if error.kind() == io::ErrorKind::NotFound => None,
                Err(error) => {
                    self.of.record(&name, Fault::Unread(error));
                    None
                }
            }
        };
        entries
            .filter_map(Result::ok)
            .map(|entry| entry.path())
            .filter(|path| path.extension() == Some(OsStr::new("json")))
            .filter_map(read)
            .collect()
    }

    /// What the record `name` holding `text` records, or none where
    /// it names nothing: it is no record, which the log is told; or
    /// its tree is gone or, another account's, isn't one it may make
    /// a work tree of ([`Theirs::bound`]). Another account's naming
    /// more than [`HOLDERS_MOST`] sessions, which the log is told,
    /// names its tree and no session, and its tree as one whose
    /// holders aren't known ([`Self::unheld`]).
    fn record(&self, name: &str, text: &[u8]) -> Option<Record> {
        let Ok(record) = serde_json::from_slice::<Record>(text) else {
            self.of.record(name, Fault::Shapeless);
            self.unnamed.set(self.theirs.is_some());
            return None;
        };
        let Some(theirs) = &self.theirs else {
            let path = fs::canonicalize(&record.path);
            return Some(Record {
                path: path.ok().or_else(|| self.unmade(&record.path))?,
                sessions: record.sessions,
            });
        };
        let bound = theirs.bound(&record.path);
        let path = bound.or_else(|| self.unmade(&record.path))?;
        let crowded = record.sessions.len() > HOLDERS_MOST;
        if crowded {
            self.of.record(name, Fault::Crowded);
            self.crowded.borrow_mut().push(path.clone());
        }
        let named = each_once(if crowded { Vec::new() } else { record.sessions });
        let (named, sessions) = (named.len(), believed(named));
        if sessions.len() < named {
            self.short.set(true);
        }
        Some(Record { path, sessions })
    }

    /// Notes that the records name less than is there where `tree`,
    /// which a record names and which makes no work tree, is not
    /// gone: it stands, or whether it does can't be told. None, as
    /// the tree it makes.
    fn unmade(&self, tree: &Path) -> Option<PathBuf> {
        let gone = |error: io::Error| error.kind() == io::ErrorKind::NotFound;
        if !(tree.is_absolute() && fs::symlink_metadata(tree).is_err_and(gone)) {
            self.short.set(true);
        }
        None
    }

    /// The `holders` of one tree, as its records together name them:
    /// of another account's records, each once.
    pub(super) fn held(&self, holders: Vec<String>) -> Vec<String> {
        if self.spares() {
            holders
        } else {
            each_once(holders)
        }
    }

    /// Whether the records name every tree there and each one's
    /// holders, asked once [`Self::records`] has read them: their
    /// folder was read, no record was at fault, none names a tree
    /// that stands and makes no work tree, and none a session that
    /// isn't believed. A record whose tree is gone names nothing
    /// and leaves nothing out.
    pub(super) fn all_read(&self) -> bool {
        self.believed() && !self.unnamed.get() && !self.short.get()
    }

    /// The quest `session` works, one a record names, as pi's record
    /// of it in `sessions` says ([`quest_of`]): of another account's
    /// record, as [`Theirs::quest_of`] reads it from the folder
    /// opened.
    pub(super) fn quest_of(&self, session: &str, sessions: &Path) -> Option<String> {
        match &self.theirs {
            None => quest_of(session, sessions),
            Some(theirs) => theirs.quest_of(session),
        }
    }

    /// What refuses a run `asker` asked in `tree`, held by `holders`
    /// as the records read name them, before any holder's quest is
    /// asked, opening as `refused`; none where its holders are known
    /// and few enough to ask of. Another account's records unread,
    /// or one of this tree naming too many, leave its holders not
    /// known, which the refusal says, with who mends it and who is
    /// told ([`TELLS`]); so does one no record read names a holder
    /// of, where a record there named nothing by its own fault and
    /// may be this tree's; and so does a tree more than
    /// [`SESSIONS_MOST`] hold, whose quests would cost a read of
    /// each.
    pub(super) fn unheld(
        &self,
        tree: &Path,
        holders: &[String],
        refused: &str,
        asker: &str,
    ) -> Option<String> {
        let machine = self.of.machine;
        let crowded = || self.crowded.borrow().iter().any(|one| one == tree);
        let unnamed = || holders.is_empty() && self.unnamed.get();
        let unread = |theirs: &Theirs| theirs.unread() || crowded() || unnamed();
        if self.theirs.as_ref().is_some_and(unread) {
            return Some(format!(
                "{refused} whose records {machine}'s node does not read, so who holds it \
                 isn't known. What mends it is {machine}'s node reading those records \
                 again, which is for whoever keeps {machine} to bring about. No run {asker} \
                 asks is let into that work tree until then: {TELLS}"
            ));
        }
        if holders.is_empty() {
            return Some(format!("{refused} no session here is recorded holding"));
        }
        if self.spares() || holders.len() <= SESSIONS_MOST {
            return None;
        }
        Some(format!(
            "{refused} held by {}, more sessions than the {SESSIONS_MOST} whose hyphae \
             {machine}'s node reads as it judges one run, so what hypha each works isn't \
             known. No run {asker} asks is let into that work tree while so many hold it: \
             {TELLS}",
            self.says(holders)
        ))
    }

    /// What refuses a run `asker` asked in a tree held by `holders`,
    /// of whom pi keeps no quest for `loose`, opening as `refused`.
    /// Where pi's folder is another account's and not believed, no
    /// record of it was read, which the refusal says, with who
    /// mends it and who is told ([`TELLS`]).
    pub(super) fn loose(
        &self,
        holders: &[String],
        loose: &[&str],
        refused: &str,
        asker: &str,
    ) -> String {
        let (machine, held) = (self.of.machine, self.says(holders));
        if self.theirs.as_ref().is_some_and(Theirs::unquested) {
            return format!(
                "{refused} held by {held}, whose hyphae {machine}'s node does not read, \
                 pi's records of its sessions not being believed there. What mends it is \
                 {machine}'s node reading those records again, which is for whoever keeps \
                 {machine} to bring about. No run {asker} asks is let into that work tree \
                 until then: {TELLS}"
            );
        }
        let loose = self.says(loose);
        format!("{refused} held by {held}, where pi keeps no hypha for {loose}")
    }

    /// `tree`, in which `folder` stands, as a line of the log names
    /// it: by the node's own records its path, and by another
    /// account's the folder as it was asked.
    pub(super) const fn named<'p>(&self, folder: &'p Path, tree: &'p Path) -> &'p Path {
        if self.spares() { tree } else { folder }
    }

    /// How the refusal of a run `asker` asked in `folder`, which
    /// stands in `tree`, opens: by the node's own records it names
    /// the tree, and by another account's the folder as it was asked,
    /// since the tree's name is that account's to choose.
    pub(super) fn refuses(&self, asker: &str, folder: &Path, tree: &Path) -> String {
        if self.spares() {
            format!("{asker} asked to run in {}, a work tree", tree.display())
        } else {
            let folder = folder.display();
            format!("{asker} asked to run in {folder}, which lies in a work tree")
        }
    }

    /// What a refusal says no run is let into, of `tree`: by the
    /// node's own records its path, and by another account's no name.
    pub(super) fn into(&self, tree: &Path) -> String {
        if self.spares() {
            tree.display().to_string()
        } else {
            "that work tree".to_owned()
        }
    }

    /// `ids` as a refusal says them: by the node's own records each,
    /// and by another account's the first [`SAID_MOST`] and how many
    /// more there are.
    pub(super) fn says<S: Borrow<str>>(&self, ids: &[S]) -> String {
        if self.spares() || ids.len() <= SAID_MOST {
            return ids.join(", ");
        }
        let more = ids.len() - SAID_MOST;
        format!("{} and {more} more", ids[..SAID_MOST].join(", "))
    }
}

/// Whether `id` is a plain name: letters, digits, `-` and `_`, and at
/// least one.
pub(super) fn plain(id: &str) -> bool {
    let of_a_name = |c: char| c.is_ascii_alphanumeric() || c == '-' || c == '_';
    !id.is_empty() && id.chars().all(of_a_name)
}

/// The quest a run asked at `machine`'s own socket runs for, where
/// `session` is proved to ask it: the one pi's record of it under
/// `trees` names.
///
/// # Errors
///
/// When pi keeps no quest for it, or the node was told where its
/// sessions' harness keeps its state: that quest picks the scratch
/// the run's fence may write, and a record another account writes
/// hands no run one.
pub(in crate::node) fn quest_asked_here(
    session: &str,
    trees: &Trees,
    machine: &str,
) -> Result<String, String> {
    if trees.told.is_some() {
        return Err(format!(
            "pi's record of {session:?} is another account's to write, where {machine}'s node \
             is told its sessions' harness keeps its state, so it names the run no hypha"
        ));
    }
    quest_of(session, &trees.sessions).ok_or_else(|| format!("pi keeps no hypha for {session:?}"))
}
