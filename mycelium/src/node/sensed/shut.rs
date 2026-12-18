//! What the machine that made an agents' machine shut to cells there,
//! as its node keeps it across a start: one file, `shut.json`, in the
//! folder beside the receptors' folder that the day's feedings are
//! kept in ([`super::tied`]), since a file in the receptors' folder
//! named for no source would be read as a receptor's at every look.
//!
//! A node holds what its maker shut in memory, and one that starts
//! again asks its maker anew. Until the answer it would take every
//! sense of such a unit, and a cell whose harness keeps a refused
//! sense said would read that as its unit open, then be refused again
//! within the minute. So each unit a cell is refused rests here with
//! the machine that shut it, the fence it was shut at and the
//! strictest fence of the cells refused it: a node that starts over
//! the file refuses those cells at its first gathering as it did, and
//! asks its maker of each at once. No time rests in it, since every
//! unit taken up is due to be asked of as the node starts.
//!
//! A unit named as refused to no cell rests nowhere, and is forgotten
//! by a start as it always was; one stays named for an hour after a
//! cell was last refused it, so it rests while its cell is only away.
//! The file is written only as what it holds
//! moves and is not waited on to its disk
//! ([`rest::written_unsynced`]): one lost as a machine falls over
//! costs a cell one sense taken and refused again, which is what
//! every start cost before it was kept. It is written and read as the
//! tray's own file is ([`rest`]), so a link or a pipe planted at its
//! name is never written through, followed or waited on, and only
//! what a node could have kept is taken from it.

use std::collections::BTreeMap;
use std::io;
use std::path::{Path, PathBuf};

use serde_json::{Map, Value, json};

use super::rest;
use crate::declared::Kind;
use crate::sense::Unit;

/// The folder the file lies in, beside the receptors' folder.
const FOLDER: &str = "sensed";

/// The file's name there.
const FILE: &str = "shut.json";

/// The most the file is read to, in bytes: what the most units a node
/// keeps come to at half a kibibyte each.
const LARGEST: u64 = 512 << 10;

/// The longest name of a machine taken from the file, in bytes.
const LONGEST_MAKER: usize = 255;

/// One unit as it rests: who shut it and to whom.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(in crate::node) struct Shut {
    /// The machine that said it is shut.
    pub(in crate::node) maker: String,
    /// The loosest fence it was said to be shut at.
    pub(in crate::node) fence: Kind,
    /// The strictest fence of the cells refused it.
    pub(in crate::node) refused: Kind,
}

/// Where the node whose receptors' folder is `receptors` keeps what
/// its maker shut.
pub(in crate::node) fn file(receptors: &Path) -> PathBuf {
    receptors.with_file_name(FOLDER).join(FILE)
}

/// `shut`, each unit a cell is refused, as the file holds it.
pub(in crate::node) fn resting(shut: &BTreeMap<String, Shut>) -> Vec<u8> {
    let units: Map<String, Value> = shut
        .iter()
        .map(|(unit, held)| {
            let held = json!({"maker": held.maker, "fence": held.fence, "refused": held.refused});
            (unit.clone(), held)
        })
        .collect();
    json!({"shut": units}).to_string().into_bytes()
}

/// Writes `resting` to `file`, for this account alone and with no
/// wait on its disk.
///
/// # Errors
///
/// When the file can't be written or moved into place.
pub(in crate::node) fn rest(file: &Path, resting: &[u8]) -> io::Result<()> {
    rest::written_unsynced(file, resting)
}

/// What the file `file` says the node before this one kept as shut:
/// none where no file is there. Taken from it are only a unit as one
/// is written, shut by a machine that is named, at fences a node
/// knows, and `most` of them at the most, the lowest.
///
/// # Errors
///
/// When the file can't be read, is no file of its own, is larger than
/// [`LARGEST`], or isn't the object a node keeps there. Why names the
/// file and nothing in it.
pub(in crate::node) fn rested(file: &Path, most: usize) -> Result<BTreeMap<String, Shut>, String> {
    let unread = |why: &str| {
        format!(
            "what this machine's maker shut isn't taken up again, so each sense of it is \
             taken until its maker says so once more: {} {why}",
            file.display()
        )
    };
    let Some(kept) = rest::read(file, LARGEST).map_err(|why| unread(&why))? else {
        return Ok(BTreeMap::new());
    };
    let kept: Option<Value> = (kept.len() as u64 <= LARGEST)
        .then(|| serde_json::from_slice(&kept).ok())
        .flatten();
    let Some(shut) = kept.as_ref().and_then(|kept| kept.get("shut")?.as_object()) else {
        return Err(unread("isn't what a node keeps there"));
    };
    let fence =
        |held: &Value, word: &str| serde_json::from_value::<Kind>(held.get(word)?.clone()).ok();
    let one = |(unit, held): (&String, &Value)| {
        let maker = held.get("maker")?.as_str()?;
        let named = !maker.is_empty() && maker.len() <= LONGEST_MAKER;
        let written = Unit::parse(unit).is_ok_and(|parsed| parsed.to_string() == *unit);
        let held = Shut {
            maker: maker.to_owned(),
            fence: fence(held, "fence")?,
            refused: fence(held, "refused")?,
        };
        (named && written).then(|| (unit.clone(), held))
    };
    Ok(shut.iter().filter_map(one).take(most).collect())
}
