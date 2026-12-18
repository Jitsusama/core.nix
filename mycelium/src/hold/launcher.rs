//! The launcher a held program starts within, as its machine declares
//! it by then.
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
//! What this leaves as it is. The words after the launcher's, which
//! cut or enter a session's tree, stay the node's own of the day the
//! hold began, with the program they name. A hold from a terminal and
//! a pi that fences its own commands run within no declared launcher
//! and follow none. And the holder is the build that began its hold,
//! so one begun by a build that says nothing to follow follows
//! nothing until its hold ends.

use std::path::{Path, PathBuf};
use std::sync::{Mutex, PoisonError};

use serde::{Deserialize, Serialize};

use crate::declared::Kind;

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
        };
        Ok((launcher, follows))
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

/// What a holder knows of the launcher its program last started
/// within.
#[derive(Default)]
struct Last {
    /// The launcher's words, or none before the program's first start.
    ran: Option<Vec<String>>,
    /// Whether the log was told that the launcher can't be read, so it
    /// is told once for each stretch it can't be read in.
    unread: bool,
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
    /// now in place of the one they open with, and the rest as they
    /// are. Where no launcher can be read now, the one its last start
    /// ran within stays, and the log is told so, once until one is
    /// read again; it is told too of a launcher that is another than
    /// the last start's. A hold that follows nothing, or was told of
    /// more words than it runs through, is answered `begun` whole.
    #[must_use]
    pub fn through(&self, id: &str, begun: &[String]) -> Vec<String> {
        let Some((follows, (first, rest))) = self
            .follows
            .as_ref()
            .and_then(|follows| Some((follows, begun.split_at_checked(follows.words)?)))
        else {
            return begun.to_vec();
        };
        let mut last = self.last.lock().unwrap_or_else(PoisonError::into_inner);
        let (before, by) = match last.ran.take() {
            Some(ran) => (ran, "its last start ran within"),
            None => (first.to_vec(), "its node began it within"),
        };
        let file = follows.file.display();
        let ran = match crate::declared::launcher(&follows.file, follows.kind, &follows.declarers) {
            Ok(now) => {
                if now != before {
                    said!(
                        "hold {id} starts its program within the launcher {file} declares now, \
                         {now:?}, where {by} {before:?}"
                    );
                }
                last.unread = false;
                now
            }
            Err(why) => {
                if !last.unread {
                    said!(
                        "hold {id} starts its program within the launcher {by}, {before:?}, \
                         since the one {file} declares now can't be read, and each start asks \
                         for it again: {why}"
                    );
                }
                last.unread = true;
                before
            }
        };
        last.ran = Some(ran.clone());
        ran.into_iter().chain(rest.iter().cloned()).collect()
    }
}
