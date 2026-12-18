//! The launcher a held program starts within, as its machine declares
//! it by then, and the program of the session's tree that launcher
//! takes.
//!
//! A node that begins a hold within the launcher its machine declares
//! reads that launcher's words once, and they name a program in the
//! store: the launcher as the machine is laid that day, and with it
//! whatever that launcher names in turn, the pi and the tools its
//! sessions run. A holder outlives what its machine is laid with and
//! starts its program again many times, so one told the words alone
//! runs every later start within the launcher of the day its hold
//! began, whatever the machine declares by then. So the node says
//! beside the words where they are declared ([`Follows`]), and the
//! holder reads the launcher there as each start begins
//! ([`Launcher::through`]), held to all the node holds it to
//! ([`crate::declared::launcher`]). Where it can't be read then, the
//! start runs within the launcher the last one ran within, and the
//! node's log is told so once until it reads again: a declaration
//! that can't be read parks nothing and ends nothing.
//!
//! The words after the launcher's may cut the session's tree, or make
//! a folder of its own, by a program the machine declares too, and a
//! launcher takes them for a session's start only where they name the
//! program it declares itself: handed another, it runs them as a
//! plain command, which ends the session. So a holder that reads the
//! launcher anew reads that program with it. The node says which word
//! it is and the key of `trees` it is declared under ([`TreeWord`]),
//! and the holder takes the two of one reading of the file
//! ([`crate::declared::launcher_and_tree`]), so no start pairs one
//! laying's launcher with another's program. Where the launcher can't
//! be read, the pair of the last start stays. Where it reads and the
//! program doesn't, the start runs within it with the program of the
//! last start, and the log is told once, as it is of the launcher,
//! and once more where why the program isn't read becomes another.
//! The place is the node's to say, since the node makes those words,
//! and nothing here knows their shape. A program is put only in the
//! place of a word that stands after the launcher's and is a whole
//! path, as the hold was begun: of any other the log is told once,
//! and every word after the launcher's stays as begun.
//!
//! What this leaves as it is. Every other word after the launcher's,
//! the words that cut or enter the tree, its name and what it is cut
//! of, stays the node's own of the day the hold began. A hold from a
//! terminal and a pi that fences its own commands run within no
//! declared launcher and follow none. And the holder is the build
//! that began its hold, so one begun by a build that says nothing to
//! follow follows nothing until its hold ends, and one begun by a
//! build that says no tree's program keeps that word.

use std::fmt::Debug;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, PoisonError};

use serde::{Deserialize, Deserializer, Serialize};

use crate::declared::{Kind, TreeProgram};

/// The word, of those a hold runs within, that names the program its
/// machine declares for the session's tree, as the node that makes
/// those words tells its holder.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct TreeWord {
    /// Its place among the words the hold runs within, counted from 0.
    pub word: usize,
    /// The key of `trees` the program is declared under.
    pub key: TreeProgram,
}

/// A tree's word as `said`, or none where it is said in a shape this
/// build doesn't read, a key it doesn't know among them: such a one
/// is read past, and the hold follows its launcher alone.
fn tree_or_none<'de, D: Deserializer<'de>>(said: D) -> Result<Option<TreeWord>, D::Error> {
    Ok(serde_json::from_value(crate::heard::word(said)?).ok())
}

/// Where the launcher a hold is begun within is declared, as the node
/// that begins the hold tells its holder (`holder --within-follows`),
/// which reads it there again as each start of its program begins.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Follows {
    /// The file that says what the machine declares.
    pub file: PathBuf,
    /// The accounts that may write that file, or a folder on the way
    /// to it: a launcher is read of no file another could change.
    pub declarers: Vec<u32>,
    /// The fence the launcher is declared for.
    pub kind: Kind,
    /// How many of the words the hold runs within are the launcher's,
    /// counted from the first.
    pub words: usize,
    /// Which word after those names the program of the session's
    /// tree, where the hold runs one: read where the launcher is, as
    /// each start begins.
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "tree_or_none"
    )]
    pub tree: Option<TreeWord>,
}

impl Follows {
    /// The launcher `file` declares for the `kind` fence now, and what
    /// a holder begun within it is told to read it by again.
    ///
    /// # Errors
    ///
    /// As [`crate::declared::launcher`].
    pub fn read(file: &Path, kind: Kind, declarers: &[u32]) -> Result<(Vec<String>, Self), String> {
        let launcher = crate::declared::launcher(file, kind, declarers)?;
        let follows = Self {
            file: file.to_owned(),
            declarers: declarers.to_vec(),
            kind,
            words: launcher.len(),
            tree: None,
        };
        Ok((launcher, follows))
    }

    /// This, saying too which word the hold runs within names the
    /// program of its tree, where `tree` says one.
    #[must_use]
    pub fn naming(mut self, tree: Option<TreeWord>) -> Self {
        self.tree = tree;
        self
    }
}

/// What a hold is begun within, as a node tells its starter: the
/// words, a launcher's first where it runs within one, and where that
/// launcher is declared, where it is one its machine declares.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Launched {
    /// The words each start of the hold's program runs within.
    pub within: Vec<String>,
    /// Where the launcher those words open with is declared.
    pub follows: Option<Follows>,
}

/// What a holder knows of a thing its machine declares that it reads
/// as each start begins: a launcher's words, or a tree's program.
#[derive(Default)]
struct Followed<Thing> {
    /// What the program last started with, or none before its first
    /// start.
    ran: Option<Thing>,
    /// Whether the log was told that it can't be read, so it is told
    /// once for each stretch it can't be read in.
    unread: bool,
}

/// How the log names a thing a hold follows: the hold, the file that
/// declares the thing, what it is called and the word that joins a
/// start to it, as a start runs `within` a launcher and `with` a
/// program.
struct Named<'named> {
    /// The hold.
    id: &'named str,
    /// The file that declares it.
    file: &'named Path,
    /// The word that joins a start to it.
    joined: &'named str,
    /// What it is called.
    what: &'named str,
}

impl<Thing: Clone + PartialEq + Debug> Followed<Thing> {
    /// What this start runs with: the thing as read `now`, or, where
    /// it couldn't be read, the one the last start ran with, which is
    /// the one the hold was `begun` with before any. The log is told
    /// of one that is another than the last start's, and of one that
    /// can't be read, once until it is read again.
    fn taken(&mut self, begun: &Thing, now: Result<Thing, String>, named: &Named<'_>) -> Thing {
        let Named {
            id,
            file,
            joined,
            what,
        } = named;
        let file = file.display();
        let (before, by) = match self.ran.take() {
            Some(ran) => (ran, "its last start ran"),
            None => (begun.clone(), "its node began it"),
        };
        let ran = match now {
            Ok(now) => {
                if now != before {
                    said!(
                        "hold {id} starts its program {joined} the {what} {file} declares \
                         now, {now:?}, where {by} {joined} {before:?}"
                    );
                }
                self.unread = false;
                now
            }
            Err(why) => {
                if !self.unread {
                    said!(
                        "hold {id} starts its program {joined} the {what} {by} {joined}, \
                         {before:?}, since the one {file} declares now can't be read, and \
                         each start asks for it again: {why}"
                    );
                }
                self.unread = true;
                before
            }
        };
        self.ran = Some(ran.clone());
        ran
    }
}

/// What a holder knows of what its program last started with.
#[derive(Default)]
struct Last {
    /// The launcher it started within.
    launcher: Followed<Vec<String>>,
    /// The program of its tree it started with.
    tree: Followed<String>,
    /// Whether the log was told that no program stands where the hold
    /// was told one does.
    misplaced: bool,
    /// Whether the last start read a launcher and no program beside
    /// it: the log is told of an unread program again where this
    /// turns, since why it isn't read is then another.
    alone: bool,
}

impl Last {
    /// Whether the word `tree` names, of those the hold was `begun`
    /// with, is one a program may be put in the place of: it stands
    /// after the launcher's `words` and is a whole path. Of one that
    /// isn't, the log is told once.
    fn placed(&mut self, id: &str, words: usize, begun: &[String], tree: TreeWord) -> bool {
        let TreeWord { word, key } = tree;
        let whole = |said: &String| said.starts_with('/');
        let stands = word >= words && begun.get(word).is_some_and(whole);
        if !stands && !std::mem::replace(&mut self.misplaced, true) {
            said!(
                "hold {id} is told word {word} of those it runs within is its `trees.{key}` \
                 program, and no whole path stands there after its launcher's words, so \
                 every word after them stays as its node began it"
            );
        }
        stands
    }
}

/// The launcher a holder starts its program within, read where its
/// machine declares it as each start begins.
pub struct Launcher {
    /// Where it is declared; none for a hold that follows nothing.
    follows: Option<Follows>,
    /// What the last start ran within.
    last: Mutex<Last>,
}

impl Launcher {
    /// That of a hold told nothing to follow, as a terminal's is: each
    /// start of its program runs through the words it was begun with.
    #[must_use]
    pub fn as_begun() -> Self {
        Self {
            follows: None,
            last: Mutex::default(),
        }
    }

    /// That of a hold told where its launcher is declared.
    #[must_use]
    pub fn following(follows: Follows) -> Self {
        Self {
            follows: Some(follows),
            last: Mutex::default(),
        }
    }

    /// The words a start of the hold `id`'s program runs through now,
    /// of those it was `begun` with: the launcher its machine declares
    /// now in place of the one they open with; in place of the word
    /// it was told names its tree's program, the one the same reading
    /// declares under that key; and the rest as they are. Where no
    /// launcher can be read now, the one its last start ran within
    /// stays, and its tree's program with it; where the launcher is
    /// read and the program isn't, the program its last start ran
    /// with stays. The log is told so of each, once until it is read
    /// again or why it isn't becomes another, and of one that is
    /// another than the last start's. A
    /// hold that follows nothing, or was told of more words than it
    /// runs through, is answered `begun` whole.
    #[must_use]
    pub fn through(&self, id: &str, begun: &[String]) -> Vec<String> {
        let Some((follows, (first, rest))) = self
            .follows
            .as_ref()
            .and_then(|follows| Some((follows, begun.split_at_checked(follows.words)?)))
        else {
            return begun.to_vec();
        };
        let (file, kind, declarers) = (&follows.file, follows.kind, &follows.declarers);
        let mut last = self.last.lock().unwrap_or_else(PoisonError::into_inner);
        let tree = (follows.tree).filter(|tree| last.placed(id, follows.words, begun, *tree));
        let read = match tree {
            Some(tree) => crate::declared::launcher_and_tree(file, kind, declarers, tree.key)
                .map(|(launcher, program)| (launcher, Some(program))),
            None => crate::declared::launcher(file, kind, declarers).map(|now| (now, None)),
        };
        // A launcher that can't be read leaves its program unread too:
        // the two stay the pair the last start ran with.
        let (now, program) = match read {
            Ok((now, program)) => (Ok(now), program),
            Err(why) => (Err(why.clone()), Some(Err(why))),
        };
        let mut named = Named {
            id,
            file,
            joined: "within",
            what: "launcher",
        };
        let alone = now.is_ok() && program.as_ref().is_some_and(Result::is_err);
        let ran = last.launcher.taken(&first.to_vec(), now, &named);
        let mut rest = rest.to_vec();
        let after = follows.words;
        let placed = tree.and_then(|tree| Some((tree.key, rest.get_mut(tree.word - after)?)));
        if let (Some((key, word)), Some(program)) = (placed, program) {
            let what = format!("`trees.{key}` program");
            (named.joined, named.what) = ("with", &what);
            if std::mem::replace(&mut last.alone, alone) != alone {
                last.tree.unread = false;
            }
            *word = last.tree.taken(word, program, &named);
        }
        ran.into_iter().chain(rest).collect()
    }
}
