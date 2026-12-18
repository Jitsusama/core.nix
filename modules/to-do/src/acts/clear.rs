//! His clear on a to-do: he says «not this» of one he will not do, and
//! it leaves what waits on him without being told done to anyone. It
//! is a word of its own beside his done and his put-off, written at
//! the act, and it drops neither: taken back (back.rs), the to-do
//! stands where it stood.
//!
//! The folder's is kept in `mission/settled.json` with what the to-do
//! asked (settle.rs). One a session on another machine says can't go
//! there, where a key alone names a to-do (acts.rs), and his put-off
//! on such a one lives in memory alone; a clear so kept would bring
//! every cleared row back when the daemon starts again. So it is
//! written whole, at the act, to a file of the daemon's own, by the
//! to-do's key and who says it, with what the to-do asked and the
//! count of the saying he saw, and read back at a start. With no such
//! file the act is refused in words, and nothing is kept.
//!
//! His clear holds to what the to-do asks and to no saying of it
//! (stream.rs's `joel`): the same asked anew stays cleared. So one
//! kept here is told for as long as that session says a to-do of that
//! key. One on a to-do still told is never let go for room: its row
//! would come back for no reason he gave, saying nothing. Those take
//! no bound of their own, since no more are told than far.rs lists.
//! Past [`MOST`], only clears whose to-do is told no longer are let
//! go, the one kept longest first, which the journal is told.
//!
//! The file holds beside them what each cleared to-do's owner is
//! owed or was told of it (owner.rs), the folder's too, so a clear
//! not yet told its owner is owed still after a start.
//!
//! The journal is told one line of each clear and of each refused,
//! with why, so they can be counted.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::PoisonError;

use daemon_serve::asks::error;
use serde_json::{Value, json};

use super::owner::Owner;
use super::{Acts, Afar, Sayer};
use crate::interface::Act;
use crate::settle::{CLEARED, Refused, refused, written};
use crate::stream::Settled;

/// The act that clears a to-do.
pub(super) const ACT: &str = "clear";

/// The most clears on far to-dos kept before one whose to-do is told
/// no longer is let go: as many as far to-dos no session says are
/// kept (far/kept.rs), past which no list of his could show them.
pub(super) const MOST: usize = 256;

/// The version of the file his clears on far to-dos are kept in.
const VERSION: u64 = 1;

/// His clear on a to-do a session on another machine said: which
/// to-do, who says it, what it asked as he cleared it, when, and the
/// count of the saying he saw.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Clear {
    key: String,
    of: String,
    said: String,
    at: u64,
    seen: u64,
}

impl Clear {
    /// One as the file holds it; none where it names no to-do, nobody
    /// who says it, or nothing it asked.
    fn read(kept: &Value) -> Option<Self> {
        let text = |name: &str| kept[name].as_str().map(str::to_owned);
        Some(Clear {
            key: text("key")?,
            of: text("of")?,
            said: text("said")?,
            at: kept["at"].as_u64()?,
            seen: kept["seen"].as_u64().unwrap_or(0),
        })
    }

    fn written(&self) -> Value {
        json!({"key": self.key, "of": self.of, "said": self.said, "at": self.at,
            "seen": self.seen})
    }
}

/// His clears on far to-dos, in the order he gave them; what the
/// owner of each to-do he cleared is owed of it, the folder's too; the
/// file both are kept in, none until one is given; and how many words
/// owed an owner were let go for room since the journal was last told
/// the count.
#[derive(Default)]
pub(super) struct Book {
    path: Option<PathBuf>,
    kept: Vec<Clear>,
    owners: Vec<Owner>,
    let_go: usize,
}

/// The clears the file at `path` holds, and what their owners are
/// owed; none where there is no file, which is so until he clears a
/// first to-do, or one that isn't this version's, and none, said to
/// the journal, where a file there can't be read.
fn read(path: &Path) -> (Vec<Clear>, Vec<Owner>) {
    let text = match fs::read_to_string(path) {
        Ok(text) => text,
        Err(error) if error.kind() == io::ErrorKind::NotFound => String::new(),
        Err(error) => {
            eprintln!(
                "<4>todo: the to-dos he cleared couldn't be read, so none stands cleared \
                 from before: {}: {error}",
                path.display()
            );
            String::new()
        }
    };
    let file = serde_json::from_str::<Value>(&text).unwrap_or_default();
    if file["version"] != VERSION {
        return (Vec::new(), Vec::new());
    }
    let listed = |name: &str| file[name].as_array().into_iter().flatten();
    let kept = listed("cleared").filter_map(Clear::read).collect();
    (kept, listed("owners").filter_map(Owner::read).collect())
}

/// Writes `kept` and `owners` whole to the file at `path`.
fn write(path: &Path, kept: &[Clear], owners: &[Owner]) -> io::Result<()> {
    let cleared: Vec<Value> = kept.iter().map(Clear::written).collect();
    let owners: Vec<Value> = owners.iter().map(Owner::written).collect();
    let file = json!({"version": VERSION, "cleared": cleared, "owners": owners});
    written(path, &file.to_string())
}

impl Book {
    /// Whether his clear is kept on the to-do `key` that `of` says.
    pub(super) fn holds(&self, key: &str, of: &str) -> bool {
        self.kept
            .iter()
            .any(|one| (one.key.as_str(), one.of.as_str()) == (key, of))
    }

    /// Drops his clear on the to-do `key` that `of` says, once the file
    /// holds it no longer; kept as it was where that can't be written.
    pub(super) fn drop_on(&mut self, key: &str, of: &str) -> Result<(), Refused> {
        let mut kept = self.kept.clone();
        kept.retain(|one| (one.key.as_str(), one.of.as_str()) != (key, of));
        self.keep(kept).map_err(|error| {
            let why = format!(
                "his clear on {key} could not be taken out of the file it is kept in, so \
                 it stands: {error}"
            );
            refused("refused", why)
        })
    }

    /// Takes `kept` as his clears once the file holds them.
    fn keep(&mut self, kept: Vec<Clear>) -> io::Result<()> {
        let path = self.path.as_deref().ok_or(io::ErrorKind::NotFound)?;
        write(path, &kept, &self.owners)?;
        self.kept = kept;
        Ok(())
    }

    /// What each cleared to-do's owner is owed of it.
    pub(super) fn owners(&self) -> &[Owner] {
        &self.owners
    }

    /// Takes `owners` as what the owners are owed, and writes it where
    /// there is a file and it reads otherwise than before. It is held
    /// in memory whether or not it could be written, so this run of the
    /// daemon tells by it all the same.
    pub(super) fn own(&mut self, owners: Vec<Owner>) -> io::Result<()> {
        if owners == self.owners {
            return Ok(());
        }
        self.owners = owners;
        match self.path.as_deref() {
            Some(path) => write(path, &self.kept, &self.owners),
            None => Ok(()),
        }
    }

    /// Counts `more` words owed an owner as let go for room.
    pub(super) fn let_go(&mut self, more: usize) {
        self.let_go += more;
    }

    /// How many words owed an owner were let go for room since this
    /// was last asked.
    pub(super) fn let_go_since(&mut self) -> usize {
        std::mem::take(&mut self.let_go)
    }

    /// Says each clear in `here` as his word on its to-do, where the
    /// one who says a to-do of that key in `afar` is the one whose
    /// to-do he cleared.
    pub(super) fn say(&self, here: &mut Settled, afar: &Afar) {
        for one in &self.kept {
            if afar.get(&one.key).is_some_and(|says| says.of == one.of) {
                here.say(CLEARED, &one.key, &one.said, one.at);
            }
        }
    }
}

/// Tells the journal of the act `act` where it is a clear: kept, or
/// refused as `answer` says, with why in a few words of its own.
pub(super) fn heard(act: &Act, answer: &Value) {
    if act.word != ACT {
        return;
    }
    let item = &act.item;
    let why = match answer["error"]["code"].as_str() {
        None => return eprintln!("<6>todo: he cleared {item:?}, not done"),
        Some("unknown-item") => "no such to-do is told now",
        Some("bad-ask") => "its ask named who says the to-do, or what its row said, in no words",
        Some("changed") => "it is no longer the to-do that was shown",
        Some(_) if act.of.is_some() => {
            "no file is given to keep a far to-do's clear in, or it could not be written"
        }
        Some(_) => "his word could not be read or written",
    };
    eprintln!("<5>todo: his clear on {item:?} was not kept: {why}");
}

impl Acts {
    /// Keeps his clears on far to-dos in the file at `path` from now
    /// on, and takes those kept there before as his word again, so a
    /// row he cleared never comes back with a start.
    pub fn clearing(&self, path: PathBuf) {
        let mut cleared = self.cleared.lock().unwrap_or_else(PoisonError::into_inner);
        (cleared.kept, cleared.owners) = read(&path);
        cleared.path = Some(path);
    }

    /// Keeps his clear on the to-do `item` of `says`, which says `said`
    /// now, and answers done once the file holds it; refused, with
    /// nothing kept, where no file is given or it can't be written.
    /// Past [`MOST`], clears whose to-do `afar` tells no longer are
    /// let go, the one kept longest first, and none on a to-do still
    /// told.
    pub(super) fn clear_afar(&self, item: &str, says: &Sayer, said: String, afar: &Afar) -> Value {
        let mut cleared = self.cleared.lock().unwrap_or_else(PoisonError::into_inner);
        if cleared.path.is_none() {
            let nowhere = format!(
                "the to-do daemon was given no file to keep his clear on {item} in, and one \
                 held in memory alone would be lost when it starts again, so nothing was \
                 cleared and it still waits on him: put it off instead, which needs no file"
            );
            return error(&Value::Null, "refused", &nowhere);
        }
        let mut kept = cleared.kept.clone();
        kept.retain(|one| (one.key.as_str(), one.of.as_str()) != (item, says.of.as_str()));
        kept.push(Clear {
            key: item.to_owned(),
            of: says.of.clone(),
            said,
            at: super::now_ms(),
            seen: says.raised,
        });
        let untold = |one: &Clear| afar.get(&one.key).is_none_or(|says| says.of != one.of);
        let mut let_go = Vec::new();
        while kept.len() > MOST {
            let Some(longest) = kept.iter().position(untold) else {
                break;
            };
            let_go.push(kept.remove(longest));
        }
        if let Err(unwritten) = cleared.keep(kept) {
            let unkept = format!(
                "his clear on {item} could not be written to the file it is kept in, so \
                 nothing was cleared and it still waits on him: {unwritten}"
            );
            return error(&Value::Null, "refused", &unkept);
        }
        drop(cleared);
        for one in let_go {
            eprintln!(
                "<5>todo: his clear on {:?} was let go for room, the one kept longest whose \
                 to-do is told no longer: said again, that to-do waits on him again",
                one.key
            );
        }
        (self.wake)();
        json!({"done": true})
    }
}
