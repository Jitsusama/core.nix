//! The journal turned: written anew holding only the lines that
//! still follow a whole, once it has grown past its bound.
//!
//! Each keep adds a line and none takes one away, so a journal
//! grows by every ledger's lines, those of wholes written again
//! since among them. Past [`TURNS_PAST`] bytes, and past twice what
//! its last turn carried over, the keep that finds it so turns it:
//! it holds the journal's lock alone, so no line is added
//! meanwhile, writes beside it each line whose ledger's whole still
//! names the number the line follows, and puts that in the
//! journal's place. A line of a ledger whose whole stands and names
//! no number is carried over too: a mycelium older than the journal
//! wrote that whole, and the lines are joined to it by the next
//! read ([`super::older`]), whose keep numbers the whole, so they
//! go at the turn after. A reader holds the journal it read open, finds
//! another under its name, and reads that from its start
//! ([`super::journal`]).
//!
//! A turned journal opens with a line saying how many bytes of
//! lines it carried over, `{"carried":N}`, which is no ledger's
//! line. Twice that is the least it is turned at next, so a journal
//! whose lines mostly stand is not written again at each keep.

use std::collections::HashMap;
use std::fs;
use std::io::{self, Read as _};
use std::os::unix::fs::FileExt as _;
use std::path::Path;

use rustix::fs::FlockOperation;
use serde::{Deserialize, Serialize};

use super::super::is_quest;
use super::journal::{self, Named};
use super::number_of;

/// The bytes a journal holds at the least before it is turned.
pub(super) const TURNS_PAST: u64 = 1024 * 1024;

/// The bytes read of a file's start to find what it opens with, a
/// whole's number or what a turned journal carried: more than
/// either key and the longest number take.
const NUMBER_WITHIN: usize = 64;

/// The first line of a turned journal: the bytes of lines its turn
/// carried over.
#[derive(Serialize, Deserialize)]
struct Carried {
    carried: u64,
}

/// Whether the journal `file` holds is past its bound: past
/// [`TURNS_PAST`] bytes, and past twice what its last turn carried
/// over.
fn due(file: &fs::File) -> io::Result<bool> {
    let len = file.metadata()?.len();
    if len <= TURNS_PAST {
        return Ok(false);
    }
    let mut first = [0; NUMBER_WITHIN];
    let read = file.read_at(&mut first, 0)?;
    let first = first.get(..read).unwrap_or_default();
    let first = first
        .split(|byte| *byte == b'\n')
        .next()
        .unwrap_or_default();
    let carried = serde_json::from_slice::<Carried>(first).map_or(0, |turned| turned.carried);
    Ok(len > carried.saturating_mul(2))
}

/// Whether a line that follows the whole numbered `follows` is
/// read still, by what stands at `whole`: a whole that names that
/// number, or one that names none, to which every line of its
/// hypha is joined. No whole standing there reads none.
fn read_still(whole: &Path, follows: u64) -> io::Result<bool> {
    let mut file = match fs::File::open(whole) {
        Ok(file) => file,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(false),
        Err(error) => return Err(error),
    };
    let mut text = Vec::with_capacity(NUMBER_WITHIN);
    let first = u64::try_from(NUMBER_WITHIN).unwrap_or(u64::MAX);
    file.by_ref().take(first).read_to_end(&mut text)?;
    if !text.starts_with(br#"{"whole":"#) {
        // A whole a hand or a tool wrote again may name its number
        // anywhere, or nowhere.
        file.read_to_end(&mut text)?;
    }
    Ok(number_of(&text).is_none_or(|number| number == follows))
}

/// Turns the journal at `journal`, found `len` bytes long by the
/// keep that just added to it, where it is past its bound. A line
/// of a quest whose whole can't be asked of is carried over: it
/// may follow that whole still.
///
/// # Errors
///
/// When the journal or its lock can't be read or held, or the
/// journal can't be written anew: it is then left as it stood.
pub(super) fn turned_where_due(journal: &Path, len: u64) -> io::Result<()> {
    if len <= TURNS_PAST || !due(&fs::File::open(journal)?)? {
        return Ok(());
    }
    let lock = journal::locked(journal, FlockOperation::LockExclusive)?;
    let mut file = fs::File::open(journal)?;
    // Another keep may have turned it while this one waited.
    if !due(&file)? {
        return Ok(());
    }
    let mut text = Vec::new();
    file.read_to_end(&mut text)?;
    let mut stand: HashMap<(&str, u64), bool> = HashMap::new();
    let mut anew = Vec::new();
    for line in text.split(|byte| *byte == b'\n') {
        let Ok(named) = serde_json::from_slice::<Named>(line) else {
            continue;
        };
        // A line names its quest as a file's text does: one that is
        // no quest's id names no ledger, and is asked of nowhere.
        if !is_quest(named.quest) {
            continue;
        }
        let asked = stand.entry((named.quest, named.follows));
        let stands = *asked.or_insert_with(|| {
            let whole = journal.with_file_name(format!("{}.json", named.quest));
            read_still(&whole, named.follows).unwrap_or(true)
        });
        if stands {
            anew.extend_from_slice(line);
            anew.push(b'\n');
        }
    }
    let carried = u64::try_from(anew.len()).unwrap_or(u64::MAX);
    let mut turned = serde_json::to_vec(&Carried { carried })?;
    turned.push(b'\n');
    turned.append(&mut anew);
    let staged = journal.with_extension("since.mycelium.tmp");
    fs::write(&staged, turned)?;
    fs::rename(staged, journal)?;
    drop(lock);
    Ok(())
}
