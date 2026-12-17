//! A lane sprouted in a tree its asker's own machine cuts for a zone.
//!
//! A worker machine cuts a tree for the zone a start carries,
//! whichever machine asked it ([`cut::is_a_zone`]), so a session on
//! one that names a zone with its own machine, or with none, begins
//! its lane here in such a tree, as the person's session begins a
//! cell in a fresh tree on the machine it sits on. Its lane is one
//! begun in a tree a machine cuts ([`Begins::Beside`], the machine
//! this one), fenced and started as one in a tree cut here of a
//! repository is ([`super::repository`]): the start itself cuts the
//! tree, by the one cutter a start from a machine beside goes
//! through. A machine that declares no way to cut a tree is asked
//! nothing.

use std::path::Path;

use super::super::super::{Shared, cut, no_repository};
use super::Sprouting;
use super::beside::{Begins, fenced_as};
use crate::store::Store;

/// Where the sprout `asked` from `hold` begins, where it names a
/// zone, no folder, and this machine or none: in a tree cut here for
/// the zone, or with no repository where the zone is the word that
/// asks for none ([`no_repository::is_the_word`]), as on a machine
/// beside. None for every other: a zone no cut may be given among
/// them, which is judged as the word it is ([`super::repository`],
/// [`refused`]).
///
/// # Errors
///
/// Where its hold sprouts nothing in a tree a machine cuts
/// ([`fenced_as`]), judged first, as beside; and where this machine
/// declares no way to cut a tree, so the lane would begin in its
/// sessions' home: the line ends on the two asks that do begin.
pub(super) fn begins<S: Store>(
    shared: &Shared<S>,
    hold: &str,
    asked: &Sprouting,
) -> Result<Option<Begins>, String> {
    let this = &shared.machine;
    let elsewhere = (asked.on.as_deref()).is_some_and(|on| on != shared.machine);
    let (Some(zone), None, false) = (asked.zone.as_deref(), asked.folder.as_deref(), elsewhere)
    else {
        return Ok(None);
    };
    if no_repository::is_the_word(Some(zone)) {
        return Ok(Some(Begins::Own));
    }
    if !cut::is_a_zone(zone) {
        return Ok(None);
    }
    fenced_as(shared, hold, true, asked.looser(shared, hold))?;
    let cuts = crate::declared::kept(&shared.declared).is_some_and(|said| said.trees.is_some());
    if !cuts {
        return Err(format!(
            "{this} declares no way to cut a tree, so {hold} sprouts nothing in a tree of the \
             zone: name a machine beside it with the zone, or leave the zone out and the lane \
             begins within its asker's tree"
        ));
    }
    Ok(Some(Begins::Beside {
        machine: this.clone(),
        zone: zone.to_owned(),
    }))
}

/// Why a sprout from `hold` that names `zone` with this machine, or
/// with none, begins nothing where [`begins`] and a repository named
/// here ([`super::repository`]) begin none: it names a folder too
/// (`folder_too`), which is within its asker's tree and no tree of
/// its own, said with what each alone begins; or its zone is nothing
/// a tree is cut of ([`super::repository::names_none`]).
pub(super) fn refused<S: Store>(
    shared: &Shared<S>,
    hold: &str,
    zone: &Path,
    folder_too: bool,
) -> String {
    let this = &shared.machine;
    if folder_too {
        return format!(
            "{this} takes a sprout's zone or its folder, not both, so {hold} sprouts nothing: \
             leave the folder out and the lane begins in a tree cut for the zone, or the zone \
             out and it begins within its asker's tree"
        );
    }
    super::repository::names_none(hold, this, Some(zone))
}
