//! The machines an armed node fills beside those it may stop: a
//! file of root's, at [`FILLS_TOO_AT`], that names them, read whole
//! at each look of a node that acts and kept by none.
//!
//! A node fills the machines its arming file names and the makes
//! of its book ([`Shared::to_fill`]). A machine that no look must
//! ever stop is kept out of the arming file on purpose, and boots
//! as any machine does, losing the sign-ins a session there needs.
//! This file names such machines. Each is filled as its link is
//! let in, as a machine the node may stop is, by the same program
//! and under every bound of a filling, and nothing else is done
//! to it: its names go to the fillings alone and never among the
//! machines the node may stop, so no look stops, cordons, empties
//! or starts a machine for this file's word.
//!
//! It is taken as the arming file is ([`armed::text_of`]) and held
//! to its bounds, its bytes and [`armed::NAMED_MOST`] machines. It
//! reads [`FILLS_TOO`] on its first line and then a machine's name
//! alone a line, where a line of the arming file may say more. No
//! file names none. Anything else is a file not taken, which names
//! none and costs the other machines nothing of their filling; the
//! log is told why once for as long as the reason stands.
//!
//! Only a look that is armed and the one to act reads it
//! ([`Shared::names_by`]): with the word a node looks by away, or
//! the arming file gone, the node fills nobody, these or any.
//!
//! A name here hands what the program lays, sign-ins among it, to
//! whatever proves that name at a let-in. So the list is root's,
//! and whoever lays it holds it to machines that run.

use std::collections::BTreeSet;
use std::path::Path;

use super::super::Shared;
use super::super::demand::names_a_machine;
use super::armed::{self, May};
use super::fills::Fills;
use crate::store::Store;

/// Where the file that names more machines to fill lies.
pub(super) const FILLS_TOO_AT: &str = "/etc/mycelium/fills-too";

/// The word its first line reads.
pub(super) const FILLS_TOO: &str = "fills-too";

/// What the file at [`FILLS_TOO_AT`] says at a look.
#[derive(Debug, PartialEq, Eq)]
pub(super) enum Too {
    /// No file: it names no machine.
    Off,
    /// A file that isn't taken, or couldn't be read at this look,
    /// and why: it names no machine.
    Untaken(String),
    /// The machines it names, by name and each once.
    On(Vec<String>),
}

/// What the file at `file` says, taken only where the user `owner`
/// owns it and its folder, as the file that arms a node is
/// ([`armed::text_of`]): root, but for a test, which can lay nothing
/// as root.
pub(super) fn too_as(file: &Path, owner: u32) -> Too {
    match armed::text_of(file, owner) {
        Ok(None) => Too::Off,
        Ok(Some(text)) => named(&text).map_or_else(Too::Untaken, Too::On),
        Err(why) => Too::Untaken(why),
    }
}

/// The machines `text` names, or why it isn't taken: [`FILLS_TOO`]
/// on its first line, then a name that could be a machine's alone
/// a line, the last line ended or not, [`armed::NAMED_MOST`] of
/// them at the most. A machine named twice is named once.
fn named(text: &str) -> Result<Vec<String>, String> {
    let mut lines = text.strip_suffix('\n').unwrap_or(text).split('\n');
    if lines.next() != Some(FILLS_TOO) {
        return Err(format!(
            "its first line reads another word than {FILLS_TOO}"
        ));
    }
    let mut names = BTreeSet::new();
    for name in lines {
        if !names_a_machine(name) {
            return Err("a line of it could be no machine's name".to_owned());
        }
        names.insert(name.to_owned());
        if names.len() > armed::NAMED_MOST {
            let most = armed::NAMED_MOST;
            return Err(format!("it names more than {most} machines"));
        }
    }
    Ok(names.into_iter().collect())
}

impl<S: Store> Shared<S> {
    /// Lays in `fills` the machines a look names to fill, answering
    /// whether it names any: none, and no file read, where the node
    /// wasn't armed and the one to act (`acting`); else those
    /// [`Self::to_fill`] names for the machines it may stop and for
    /// what `file` says as `owner`'s at this look ([`too_as`]). A
    /// file not taken adds none, the log is told why once, and what
    /// the node keeps of a machine it named before is not let go
    /// ([`Fills::named_short`]).
    pub(super) async fn names_by(
        &self,
        acting: Option<&May>,
        (file, owner): (&Path, u32),
        fills: &Fills,
    ) -> bool {
        let Some(may) = acting else {
            fills.named(None);
            return false;
        };
        let file = file.to_owned();
        let read = tokio::task::spawn_blocking(move || too_as(&file, owner)).await;
        let (too, why) = match read.unwrap_or_else(|error| Too::Untaken(error.to_string())) {
            Too::Off => (Some(Vec::new()), None),
            Too::Untaken(why) => (None, Some(why)),
            Too::On(names) => (Some(names), None),
        };
        if let Some(said) = fills.untaken_too(why) {
            said!("{said}");
        }
        let names = (self.to_fill(may, too.as_deref().unwrap_or_default())).await;
        match too {
            Some(_) => fills.named(Some(names)),
            None => fills.named_short(names),
        }
        true
    }
}
