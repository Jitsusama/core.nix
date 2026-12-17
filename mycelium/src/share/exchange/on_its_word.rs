//! A quest this machine holds on the word of a worker machine
//! beside it, the machine that made both having said nothing of it.
//!
//! A worker machine carries a session of a quest it writes to a
//! worker machine beside it on its own word. The machine the session
//! lands on takes the quest's handover on that word only where it
//! holds nothing of the quest: no ledger of it, no stop of a
//! person's, no record, no scratch, and nothing standing between it
//! and any machine beside it of that quest. A quest it holds any of
//! goes by the word of the machine that made it, as before. It keeps
//! a mark of its own beside the carry's that the quest came so
//! ([`ON_ITS_WORD`]), and holds so many quests on one machine's word
//! and so many on all such words and no more ([`HELD_ON_ONE_WORD`],
//! [`HELD_ON_WORDS`]).
//!
//! The mark is this machine's record of whose word it took, and is
//! read as the word of the machine that made it by nothing: no
//! machine beside is answered for a quest by it, no run is let by
//! it, and what this machine writes of the quest reaches the machine
//! that made it by no road it opens. It stands until a person takes
//! the quest back from that machine here
//! ([`Places::take_back`]), and a quest once taken back so is held
//! on that machine's word no more.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use super::{Places, gifts_held_still, is_quest, sibling_name};

/// The mark, among what stands between this machine and a worker
/// machine beside it of one quest, that this machine holds the quest
/// on that machine's own word.
pub(super) const ON_ITS_WORD: &str = "on-its-word";

/// How many quests a machine holds on the word of one worker machine
/// beside it.
pub const HELD_ON_ONE_WORD: usize = 32;

/// How many quests a machine holds on the words of all the worker
/// machines beside it.
pub const HELD_ON_WORDS: usize = 64;

/// Why a quest is taken on no word of the machine beside this one
/// that asks ([`Places::takes_on_its_word`]).
#[derive(Debug)]
pub enum OnNoWord {
    /// This machine holds some of the quest already, which this
    /// names, so the quest goes by the word of the machine that made
    /// this one.
    Held(&'static str),
    /// It holds as many quests so as it may, or what it holds
    /// couldn't be read: which, for this machine's log.
    Kept(String),
}

impl OnNoWord {
    /// Why, in words for this machine's log.
    fn said(&self) -> String {
        match self {
            Self::Held(what) => format!("this machine holds {what} already"),
            Self::Kept(why) => why.clone(),
        }
    }
}

impl Places {
    /// Whether this machine holds quest `id` on the own word of
    /// `from`, a worker machine beside it: its mark stands
    /// ([`ON_ITS_WORD`]), a file in folders that are each a folder
    /// and no link. Never where the names can't be a quest's and a
    /// machine's.
    ///
    /// # Errors
    ///
    /// When the mark can't be looked for.
    pub fn held_on_its_word(&self, from: &str, id: &str) -> io::Result<bool> {
        if !is_quest(id) || !sibling_name(from) {
            return Ok(false);
        }
        let pair = self.carry_from(from, id);
        Ok(is_folder(&pair)? && is_file(&pair.join(ON_ITS_WORD))?)
    }

    /// Whether this machine would take quest `id` on the own word of
    /// `from`, a worker machine beside it, the machine that made this
    /// one having said nothing of the two: it holds the quest on
    /// that word already, or it holds nothing of the quest and fewer
    /// quests so than it may. Nothing is written. What a person took
    /// back from `from` here is the caller's to hold against it.
    ///
    /// # Errors
    ///
    /// Why not, for this machine's log alone: said to the machine
    /// that asks, it would tell that machine what this one holds.
    pub fn takes_on_its_word(&self, from: &str, id: &str) -> Result<(), OnNoWord> {
        let unread = |error: io::Error| {
            OnNoWord::Kept(format!(
                "what this machine holds of {id} can't be read: {error}"
            ))
        };
        if !is_quest(id) || !sibling_name(from) {
            return Err(OnNoWord::Kept(format!(
                "{id:?} and {from:?} name no quest and machine beside this one"
            )));
        }
        if self.held_on_its_word(from, id).map_err(unread)? {
            return Ok(());
        }
        if let Some(what) = self.holds_some_of(id).map_err(unread)? {
            return Err(OnNoWord::Held(what));
        }
        let (one, all) = self.held_on_words(from).map_err(unread)?;
        if one >= HELD_ON_ONE_WORD {
            return Err(OnNoWord::Kept(format!(
                "this machine holds {one} quests on {from}'s own word, as many as it holds on \
                 one machine's"
            )));
        }
        if all >= HELD_ON_WORDS {
            return Err(OnNoWord::Kept(format!(
                "this machine holds {all} quests on the words of machines beside it, as many \
                 as it holds so"
            )));
        }
        Ok(())
    }

    /// Keeps that this machine holds quest `id` on the own word of
    /// `from` ([`ON_ITS_WORD`]), for an arrival judged let on that
    /// word, judged again here holding this machine's gifts: marked
    /// already it stands; else only where the quest was never taken
    /// back from `from` here and would still be taken
    /// ([`Self::takes_on_its_word`]). So of arrivals judged at once
    /// no more make a mark than the counts hold.
    ///
    /// # Errors
    ///
    /// When it is kept no more than it was. The machine that asked
    /// is told this, so it says only that the arrival is to be asked
    /// again; the log says why.
    pub(super) fn hold_on_its_word(&self, from: &str, id: &str) -> io::Result<()> {
        let gifts = self.holds_gifts().map_err(|error| match error.kind() {
            io::ErrorKind::WouldBlock => io::Error::new(
                io::ErrorKind::WouldBlock,
                format!(
                    "{}, so this arrival makes no mark of {id} and is refused: ask it again \
                     once that one has ended",
                    gifts_held_still()
                ),
            ),
            _ => error,
        })?;
        let kept = self.marked_on_its_word(from, id);
        drop(gifts);
        kept.map_err(|why| {
            said!(
                "carry: an arrival of {id} that {from} asked was let on {from}'s own word as \
                 it was judged, and isn't as its mark is made: {why}"
            );
            io::Error::other(format!(
                "what let this arrival on {from}'s own word as it was judged stands no more, \
                 so it is refused: ask it again"
            ))
        })
    }

    /// [`Self::hold_on_its_word`], for one that holds this machine's
    /// gifts: why the mark isn't made, for the log.
    fn marked_on_its_word(&self, from: &str, id: &str) -> Result<(), String> {
        let unread = |error: io::Error| format!("what stands of {id} can't be read: {error}");
        if self.held_on_its_word(from, id).map_err(unread)? {
            return Ok(());
        }
        if let Some(at) = self.taken_back(from, id).map_err(unread)? {
            return Err(format!("{id} was taken back from {from} here at {at}"));
        }
        self.takes_on_its_word(from, id).map_err(|why| why.said())?;
        let pair = self.carry_from(from, id);
        let made = fs::create_dir_all(&pair).and_then(|()| fs::write(pair.join(ON_ITS_WORD), ""));
        made.map_err(|error| {
            // A folder left with no mark would read as some of the
            // quest held here, and refuse it for good.
            let _ = fs::remove_dir(&pair);
            format!("its mark can't be written: {error}")
        })
    }

    /// What this machine holds of quest `id`, where it holds any: a
    /// ledger of it or the mark of a person's stop, its record, its
    /// scratch, or anything standing between this machine and a
    /// machine beside it of that quest, a taking back among them.
    fn holds_some_of(&self, id: &str) -> io::Result<Option<&'static str>> {
        let ledgers = self.ledgers();
        if ledgers.shares_surely(id)? || ledgers.unshared(id) {
            return Ok(Some("a ledger of that quest, or a person's stop of it"));
        }
        if stands(&self.record(id))? {
            return Ok(Some("that quest's record"));
        }
        if stands(&self.scratch.join(id))? {
            return Ok(Some("that quest's scratch"));
        }
        for (_, machine) in folders_in(&self.state.join("siblings"))? {
            if stands(&machine.join(id))? {
                return Ok(Some("a word of that quest and a machine beside it"));
            }
        }
        Ok(None)
    }

    /// How many quests this machine holds on `from`'s own word, and
    /// how many on the words of all the machines beside it, counted
    /// no further than [`HELD_ON_WORDS`] in all.
    fn held_on_words(&self, from: &str) -> io::Result<(usize, usize)> {
        let (mut one, mut all) = (0, 0);
        for (machine, folder) in folders_in(&self.state.join("siblings"))? {
            for (_, pair) in folders_in(&folder)? {
                if !is_file(&pair.join(ON_ITS_WORD))? {
                    continue;
                }
                all += 1;
                one += usize::from(machine == from);
                if all >= HELD_ON_WORDS {
                    return Ok((one, all));
                }
            }
        }
        Ok((one, all))
    }
}

/// Whether anything stands at `path`, a link to nothing among it.
fn stands(path: &Path) -> io::Result<bool> {
    match fs::symlink_metadata(path) {
        Ok(_) => Ok(true),
        Err(error) if gone(&error) => Ok(false),
        Err(error) => Err(named(path, &error)),
    }
}

/// Whether `path` is a folder, and no link to one.
fn is_folder(path: &Path) -> io::Result<bool> {
    match fs::symlink_metadata(path) {
        Ok(found) => Ok(found.is_dir()),
        Err(error) if gone(&error) => Ok(false),
        Err(error) => Err(named(path, &error)),
    }
}

/// Whether `path` is a file, and no link to one.
fn is_file(path: &Path) -> io::Result<bool> {
    match fs::symlink_metadata(path) {
        Ok(found) => Ok(found.is_file()),
        Err(error) if gone(&error) => Ok(false),
        Err(error) => Err(named(path, &error)),
    }
}

/// The folders in `path`, each with its name, links and names that
/// are no text left out; none where `path` isn't there.
fn folders_in(path: &Path) -> io::Result<Vec<(String, PathBuf)>> {
    let entries = match fs::read_dir(path) {
        Ok(entries) => entries,
        Err(error) if gone(&error) => return Ok(Vec::new()),
        Err(error) => return Err(named(path, &error)),
    };
    let mut folders = Vec::new();
    for entry in entries {
        let entry = entry.map_err(|error| named(path, &error))?;
        let kind = entry.file_type().map_err(|error| named(path, &error))?;
        if let (true, Ok(name)) = (kind.is_dir(), entry.file_name().into_string()) {
            folders.push((name, entry.path()));
        }
    }
    Ok(folders)
}

/// Whether `error` says nothing is there.
fn gone(error: &io::Error) -> bool {
    let kind = error.kind();
    kind == io::ErrorKind::NotFound || kind == io::ErrorKind::NotADirectory
}

/// `error`, naming the last of `path` it came of.
fn named(path: &Path, error: &io::Error) -> io::Error {
    let name = path.file_name().map(|name| name.to_string_lossy());
    io::Error::new(
        error.kind(),
        format!("{}: {error}", name.unwrap_or_default()),
    )
}

#[cfg(test)]
mod tests {
    mod lifted;
}
