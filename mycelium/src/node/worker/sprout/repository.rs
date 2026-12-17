//! A lane sprouted in a tree cut of another repository.
//!
//! A cell's work is often in another repository than the one its
//! hold's tree is of, and a folder outside that tree is refused it
//! ([`super::within`]), since it could be anyone's. So a sprout names
//! the repository, as a tree's record spells one,
//! `<host>:<owner>/<repo>` ([`crate::sprout::carried`]), and the
//! machine it begins on cuts it a tree of its own checkout of that
//! repository, by the program it declares for one
//! ([`crate::declared::Trees::repository`]): on this machine, where
//! its folder is that word and its asker's tree holds nothing so
//! named, or its zone is and it names this machine or none; and on a
//! machine beside this one, where its zone is that word. The session
//! names a repository and never a folder or a program, and its lane
//! is fenced as any begun in a tree a machine cuts
//! ([`super::beside::fenced_as`]).

use std::path::{Path, PathBuf};
use std::{fs, io};

use super::super::super::{Shared, cut};
use super::Sprouting;
use super::beside::{self, Asks, Begins, Known, fenced_as};
use crate::store::Store;

/// Where the sprout `asked` from `hold` begins: on the machine that
/// made this one, where it names that ([`super::maker::begins`]); on
/// this machine in a tree cut for the zone it names
/// ([`super::cut_here::begins`]) or of the repository it names
/// ([`here`]); or as [`beside::begins`] judges every other.
///
/// # Errors
///
/// Those of each.
pub(super) fn begins<S: Store>(
    shared: &Shared<S>,
    hold: &str,
    asked: &Sprouting,
) -> Result<Begins, String> {
    if let Some(on_its_maker) = super::maker::begins(shared, hold, asked)? {
        return Ok(on_its_maker);
    }
    if let Some(in_its_zone) = super::cut_here::begins(shared, hold, asked)? {
        return Ok(in_its_zone);
    }
    let Some(spelled) = here(shared, hold, asked) else {
        return beside::begins(shared, hold, asked);
    };
    // Judged before what this machine declares, as beside.
    fenced_as(shared, hold, true, asked.looser(shared, hold))?;
    let this = &shared.machine;
    let declared = crate::declared::kept(&shared.declared);
    let trees = declared.as_ref().and_then(|said| said.trees.as_ref());
    if !cut::of::cuts_repository(trees, Path::new(&spelled)) {
        return Err(undeclared(shared, hold, this, &spelled)?);
    }
    Ok(Begins::Beside {
        machine: this.clone(),
        zone: PathBuf::from(spelled),
    })
}

/// The repository the sprout `asked` from `hold` names to begin in a
/// tree of on this machine, as a start carries one: where it names
/// this machine or none, and either its folder spells one, with no
/// zone, and the hold's tree holds nothing so named, a folder there
/// being meant before the word as it is before the word for no
/// repository ([`super::asks_none`]); or its zone spells one, with
/// no folder. None for every other, a word that spells none whole
/// among them, which is judged as the folder or the zone it is.
fn here<S: Store>(shared: &Shared<S>, hold: &str, asked: &Sprouting) -> Option<String> {
    if (asked.on.as_deref()).is_some_and(|on| on != shared.machine) {
        return None;
    }
    let (word, in_the_tree) = match (asked.folder.as_deref(), asked.zone.as_deref()) {
        (Some(folder), None) => (folder, true),
        (None, Some(zone)) => (zone, false),
        _ => return None,
    };
    let spelled = word.to_str().and_then(crate::sprout::carried)?.ok()?;
    if in_the_tree {
        let tree = crate::hold::held(&shared.held)
            .into_iter()
            .find(|one| one.id == hold)
            .map(|one| one.folder)?;
        fs::symlink_metadata(tree.join(word))
            .is_err_and(|error| error.kind() == io::ErrorKind::NotFound)
            .then_some(())?;
    }
    Some(spelled)
}

/// The zone a sprout from `hold` on `named`, a machine beside this
/// one that a sprout here may name, carries there, as it says `zone`:
/// a zone a cut may be given ([`cut::is_a_zone`]), or a repository
/// as a start carries one, where that machine's record declares a
/// way to cut a tree of one.
///
/// # Errors
///
/// Where it is neither, or names a forge this node doesn't know; and
/// where that machine declares no such way, naming those that do.
pub(super) fn zone_beside<S: Store>(
    shared: &Shared<S>,
    hold: &str,
    named: &str,
    zone: Option<&Path>,
) -> Result<PathBuf, String> {
    if let Some(zone) = zone.filter(|zone| cut::is_a_zone(zone)) {
        return Ok(zone.to_owned());
    }
    match zone.and_then(Path::to_str).and_then(crate::sprout::carried) {
        Some(Ok(spelled)) if cuts_one(shared, named, &spelled) => Ok(PathBuf::from(spelled)),
        Some(Ok(spelled)) => Err(undeclared(shared, hold, named, &spelled)?),
        _ => Err(names_none(hold, named, zone)),
    }
}

/// Why a sprout from `hold` on `named`, this machine or one beside
/// it, begins nothing where `zone` is neither a zone a cut may be
/// given nor a repository as a start carries one: it names a forge
/// this node doesn't know, said as that is, or nothing a tree is cut
/// of, said with the word that asks for no repository beside them.
/// A harness reads that one by its opening, from ` names a zone` to
/// `its checkout`, so those words stand as they are.
pub(super) fn names_none(hold: &str, named: &str, zone: Option<&Path>) -> String {
    match zone.and_then(Path::to_str).and_then(crate::sprout::carried) {
        Some(Err(unknown)) => format!("{hold} sprouts nothing on {named}: {}", unknown.why),
        _ => format!(
            "a sprout on {named} names a zone, a path of plain parts within its checkout, \
             a repository, as <host>:<owner>/<repo>, or no repository, as `none`, so \
             {hold} sprouts nothing there"
        ),
    }
}

/// Whether the record this node keeps of `named` declares a way to
/// cut a tree of the repository `spelled`.
fn cuts_one<S: Store>(shared: &Shared<S>, named: &str, spelled: &str) -> bool {
    let machines = shared.store.machines();
    let record = machines.iter().find(|one| one.name == named);
    let trees = record
        .and_then(|one| one.declared.as_ref())
        .and_then(|said| said.trees.as_ref());
    cut::of::cuts_repository(trees, Path::new(spelled))
}

/// The refusal a sprout from `hold` is answered where `machine`, this
/// one or one beside it, declares no way to cut a tree of a
/// repository, so none of `spelled` is cut there: it ends on the
/// machines beside this one that a sprout here may name and that
/// declare one, or says that none does.
///
/// # Errors
///
/// Where which machine made this one can't be read ([`Known::of`]).
fn undeclared<S: Store>(
    shared: &Shared<S>,
    hold: &str,
    machine: &str,
    spelled: &str,
) -> Result<String, String> {
    let may_name = Known::of(shared, Asks::Sprout)?.worker_machines(shared);
    let cut_one: Vec<_> = (may_name.into_iter())
        .filter(|one| cuts_one(shared, one, spelled))
        .collect();
    let could_be = match cut_one.as_slice() {
        [] => "no machine a sprout here may name declares one".to_owned(),
        beside => format!("it could be {}, named with --on", beside.join(", ")),
    };
    Ok(format!(
        "{machine} declares no way to cut a tree of a repository, so {hold} sprouts \
         nothing in {spelled} there: {could_be}"
    ))
}
