//! Whether a quest this machine holds is marked to keep its documents
//! home, as a link asks of each session it tells an agents' machine of:
//! read from the quest's README as every answer reads the mark, and no more
//! than once in a while a quest, since a link asks it of every
//! session each time it tells of them.

use std::cell::RefCell;
use std::collections::HashMap;
use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use std::time::Duration;

use rustix::io::Errno;
use tokio::time::Instant;

use super::{file_in, folder_in, marked_home, root_at};
use crate::share::ledger::is_quest;

/// How long one reading of a quest's mark stands: half a link's
/// keep, so the first telling of presence this long after a quest
/// was marked, or its mark taken off, reads it so, and each minute's
/// telling reads a mark laid since the last.
const STANDS: Duration = Duration::from_secs(30);

/// The most quests whose reading is kept, past which each is read
/// afresh: a session names its own quest, so any number may be asked
/// of.
const MOST: usize = 4096;

/// What this machine's own copy of a quest says of keeping its
/// documents home ([`mark_here`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Mark {
    /// It keeps them home, by its mark or because what is there can't
    /// be read to say it doesn't, as every reading of the mark takes
    /// it: a README torn, a folder with none, a link, a store that
    /// won't open. Words that are no quest's id as the share reads
    /// one ([`is_quest`]) read so too, and name no file: a session
    /// says its quest in its own words, an agents' machine's session in the
    /// machine's, and nothing is looked for by words that may be a path, or
    /// the name of a folder that is no quest's.
    Home,
    /// It keeps nothing home: its README reads so.
    Open,
    /// This machine holds nothing by that id, which is a quest's
    /// by its shape, so no mark is here to read. Whoever asks says what
    /// that means: of a session living here it says nothing the quest
    /// may be told by, and a quest an agents' machine began that nobody
    /// took up here is the machine's to name.
    Absent,
}

/// The quests of one store, when each one's mark was last read and
/// what it read as.
#[derive(Default)]
struct Read {
    store: PathBuf,
    quests: HashMap<String, (Instant, Mark)>,
}

thread_local! {
    /// What was last read on this thread, of the store last asked of:
    /// a node keeps one store, and nothing waits on another thread to
    /// ask.
    static READ: RefCell<Read> = RefCell::default();
}

/// What `store`'s copy of the quest `quest` says of keeping its
/// documents home, as its README read within [`STANDS`] says
/// ([`marked_home`]).
pub(crate) fn mark_here(store: &Path, quest: &str) -> Mark {
    if !is_quest(quest) {
        return Mark::Home;
    }
    READ.with_borrow_mut(|read| {
        if read.store != store {
            *read = Read {
                store: store.to_owned(),
                quests: HashMap::new(),
            };
        }
        if let Some((at, mark)) = read.quests.get(quest)
            && at.elapsed() < STANDS
        {
            return *mark;
        }
        let mark = mark_now(store, quest);
        if read.quests.len() >= MOST {
            read.quests.clear();
        }
        read.quests.insert(quest.to_owned(), (Instant::now(), mark));
        mark
    })
}

/// What `store`'s copy of `quest` says, read now ([`mark_here`]).
fn mark_now(store: &Path, quest: &str) -> Mark {
    let readme = || -> Result<Option<fs::File>, Errno> {
        let Some(root) = root_at(store)? else {
            return Ok(None);
        };
        let Some(folder) = folder_in(&root, quest)? else {
            return Ok(None);
        };
        file_in(&folder, "README.md")
    };
    match readme() {
        Ok(Some(readme)) => match marked_home(store, readme) {
            Ok(false) => Mark::Open,
            _ => Mark::Home,
        },
        // No quest read: nothing is there by that id, or what is
        // there is no quest that can be read.
        Ok(None)
            if matches!(
                store.join(quest).symlink_metadata(),
                Err(error) if error.kind() == ErrorKind::NotFound
            ) =>
        {
            Mark::Absent
        }
        _ => Mark::Home,
    }
}
