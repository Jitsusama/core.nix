//! Who asked a hold's end, kept beside how it ended.
//!
//! A hold ended as asked says so in its outcome ([`super::Outcome`]),
//! which its holder writes, and a holder knows nothing of who asked:
//! it is told by a mark and a signal, and whoever asks is judged by
//! the node. So the node keeps the asker itself, as `<id>.asker` in
//! the folder of held sessions, before it passes the end on
//! ([`keep`]), and reads it beside the outcome that hold then
//! leaves ([`of`]). It is kept before the hold is told anything, so
//! whatever reads the outcome finds the asker already beside it.
//!
//! What is kept names when its hold began, as the hold's record says
//! it, and is read only beside an outcome that began then and says
//! it was ended as asked. An end the node asks of itself keeps no
//! asker, so without that the asker of an earlier hold would be read
//! as the asker of a later one started under its id. What is kept of
//! an end that then failed stands: where that hold ends later by an
//! end nobody is kept as asking, before it is started again, it reads
//! as asked by whoever asked the end that failed.
//!
//! The asker is one word: a cell's address, as the node the end was
//! first asked of proved it, said in capitals as the mesh says one;
//! [`PERSON`], where the person's own login asked; or [`ITSELF`],
//! where the ask came from inside the hold, which the kernel proves
//! and no address does. Neither of those two is in capitals, so no
//! address reads as one. The file is this login's, as the outcome
//! is: where sessions run as the node's own account either may be a
//! session's writing, and where they run as another the folder is
//! the node's alone.

use std::fs;
use std::io::{self, Write as _};
use std::os::unix::fs::OpenOptionsExt as _;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use super::Outcome;
use crate::hold::end::Asker;

/// The asker that is the person's own login.
pub const PERSON: &str = "person";

/// The asker that is a process inside the hold itself.
pub const ITSELF: &str = "itself";

/// What is kept of an asked end: when its hold began, and who asked.
#[derive(Serialize, Deserialize)]
struct Kept {
    since: String,
    by: String,
}

/// Where the asker of the end of the hold `id` in `dir` is kept.
#[must_use]
pub fn path(dir: &Path, id: &str) -> PathBuf {
    dir.join(format!("{id}.asker"))
}

/// Whether `by` is a word an asker is kept as: [`PERSON`], [`ITSELF`]
/// or an address in capitals.
fn is_one(by: &str) -> bool {
    let capitals = !by.bytes().any(|byte| byte.is_ascii_lowercase());
    by == PERSON || by == ITSELF || capitals && crate::forage::is_address(by)
}

/// The word `asker` is kept as, `own` saying the ask came from inside
/// the hold it ends; none where its address is none a cell could have.
#[must_use]
pub fn word(asker: &Asker, own: bool) -> Option<String> {
    if own {
        return Some(ITSELF.to_owned());
    }
    let said = match asker {
        Asker::Person => PERSON.to_owned(),
        Asker::Session(address) | Asker::Starter(address) => address.to_ascii_uppercase(),
        // An end for the cell that led an ended starter is refused
        // wherever it is asked, so nobody is kept as its asker.
        Asker::Orphaned(_) => return None,
    };
    Some(said).filter(|said| is_one(said))
}

/// Keeps that `by` asked the end of the hold `id` in `dir`, whole or
/// not at all, as whoever passes an end on does just before it: only
/// of a hold whose record reads there, since it says when the hold
/// began, and only a word an asker is kept as. One that can't be kept
/// costs its end nothing but the word of who asked, so nothing is
/// answered of it.
pub fn keep(dir: &Path, id: &str, by: &str) {
    if !crate::hold::is_an_id(id) || !is_one(by) {
        return;
    }
    let Some(held) = crate::hold::recorded(&dir.join(format!("{id}.json"))) else {
        return;
    };
    let kept = Kept {
        since: held.since,
        by: by.to_owned(),
    };
    let writing = dir.join(format!(".{id}.asker.part"));
    // One left part-written goes first, and one put there since is
    // refused rather than followed, as an outcome's is.
    let _ = fs::remove_file(&writing);
    let written = serde_json::to_vec(&kept)
        .map_err(io::Error::other)
        .and_then(|said| {
            let mut file = fs::File::options()
                .write(true)
                .create_new(true)
                .mode(0o600)
                .open(&writing)?;
            file.write_all(&said)
        })
        .and_then(|()| fs::rename(&writing, path(dir, id)));
    if written.is_err() {
        let _ = fs::remove_file(&writing);
    }
}

/// Who asked the end `outcome` tells of, as kept in `dir`: none where
/// that hold wasn't ended as asked, where nothing is kept of its id,
/// where what is kept is of a hold that began at another time, or
/// where it names no word an asker is kept as.
#[must_use]
pub fn of(dir: &Path, outcome: &Outcome) -> Option<String> {
    if !outcome.asked || !crate::hold::is_an_id(&outcome.id) {
        return None;
    }
    // Nothing kept, and what won't read, both say no asker: the end
    // is then told as asked by nobody known, which is what it is.
    let said = crate::hold::read_small(&path(dir, &outcome.id))?;
    let kept: Kept = serde_json::from_str(&said).ok()?;
    (kept.since == outcome.since && is_one(&kept.by)).then_some(kept.by)
}
