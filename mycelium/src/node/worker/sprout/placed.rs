//! Where a sprout that names nothing begins: no machine, no folder
//! and no zone. Its lane would begin in its asker's hold's folder,
//! and on a machine whose launcher runs its sessions as an account
//! of their own that folder is often that account's home, where the
//! launcher began the hold: no place of its work, which stands in a
//! tree cut for it or in none. Such a lane loses nothing by beginning
//! on another machine, and pinned to its asker's it is weighed by
//! nothing, so each cell that splits on a full machine begins its
//! new cell there and the machine only fills. So on a cloud machine,
//! one that costs money, the node places it, as it places any start
//! that needs a cloud machine, among this machine and the cloud
//! machines beside it that a sprout here may name. Placed beside, it
//! begins in a tree that machine cuts for the zone its asker's tree
//! was cut for, which the node keeps with the lines of its holds; or
//! with no repository, where its asker's hold was cut no tree.
//!
//! Every other lane is answered on its asker's machine: one that
//! names a folder, a zone or a machine, its own among them, since
//! what an asker names is never changed for another; one from a hold
//! that stands in a folder of its work, whose tree is there alone;
//! one asked on a machine that costs nothing, whose work is held to
//! it, since what was lent with it may be reached from no cloud
//! machine; one that asks for the strict fence or comes from a hold
//! that may sprout nothing looser, which no machine beside begins;
//! and one the placing
//! leaves on this machine or places nowhere.
//!
//! One of these begins in no folder of its asker's hold all the
//! same: a lane that names nothing from a hold whose own tree its
//! start cut. Such a hold stands where its launcher began it, the
//! folder this machine begins every such start in, and its session
//! works in the tree, so a lane begun in that folder stands in no
//! tree, and a launcher that begins a sprout's own command only in
//! a tree or a folder of its own ends it at once. It begins in a
//! tree this machine cuts for what its asker's tree is cut of, as a
//! lane naming that zone here does ([`super::cut_here`]).
//!
//! Where this machine cuts it none, or the lane would be strict, and
//! where its asker's hold was cut no tree and stands in its sessions'
//! home, that launcher begins nothing in the hold's folder, and the
//! node can tell so as the lane is asked. A lane that names nothing
//! is held to no folder, so it begins with no repository, as one
//! asked for so does ([`own_where_none_begins`]), and its answer
//! says that ([`super::Lane`]). One that names a folder is never
//! begun elsewhere for it.

use std::path::{Path, PathBuf};

use super::super::super::{Shared, cut};
use super::Sprouting;
use super::beside::{Begins, strict_here};
use super::{emptied, repository};
use crate::declared;
use crate::placement::{Need, Work};
use crate::store::Store;

/// Whether `folder`, found as the disk has it, is the home of the
/// account this machine's launcher runs its sessions as: where that
/// launcher begins a hold whatever tree its session works in, and no
/// folder of a hold's work. A node that runs its sessions as its own
/// account says no such home, and none of its folders is one.
fn is_sessions_home<S>(shared: &Shared<S>, folder: &Path) -> bool {
    (shared.launches_home.as_deref())
        .and_then(|home| home.canonicalize().ok())
        .is_some_and(|home| home == folder)
}

/// The work a lane of `asked` that names nothing is, asked on a
/// cloud machine, one that costs money: what its start would name
/// but the machine ([`emptied::unnamed`]), needing a cloud machine,
/// so placement weighs it among the cloud machines, where work that
/// names no worker is held to the one it was asked on
/// ([`crate::placement::asked_on`]). None on a machine that costs
/// nothing: what was lent with it may be reached from no cloud
/// machine, so its lanes begin on it.
fn among_cloud<S>(shared: &Shared<S>, asked: &Sprouting) -> Option<Work> {
    let cloud = declared::kept(&shared.declared).is_some_and(|said| said.costs_money);
    cloud.then(|| {
        let mut work = emptied::unnamed(asked);
        work.needs.push(Need::Cloud);
        work
    })
}

/// Where a lane of `asked` that names nothing, from `hold`, begins
/// on this machine, its asker's tree cut of `cut_of`: in a tree cut
/// here of the same, the zone or the repository, named afresh by
/// its start. In `folder`, its asker's hold's, where this machine
/// declares no program that cuts a tree of that ([`cut::of`]), and
/// where a lane begun here is strict ([`strict_here`]), which no
/// machine begins in a tree it cuts.
fn here<S: Store>(
    shared: &Shared<S>,
    (hold, asked): (&str, &Sprouting),
    cut_of: PathBuf,
    folder: PathBuf,
) -> Begins {
    let declared = declared::kept(&shared.declared);
    let cuts = (declared.as_ref().and_then(|said| said.trees.as_ref()))
        .zip(cut::of::of(&cut_of))
        .is_some_and(|(trees, of)| cut::of::program(trees, &of).is_some());
    if cuts && strict_here(shared, asked.looser(shared, hold)).is_none() {
        let machine = shared.machine.clone();
        return Begins::Beside {
            machine,
            zone: cut_of,
        };
    }
    Begins::Here(folder)
}

/// Where a lane of `asked` that names nothing, from `hold`, begins
/// where it `begins` in its asker's hold's folder on a machine whose
/// launcher runs its sessions as an account of their own: with no
/// repository ([`Begins::Own`]), where that launcher begins none in
/// that folder. It begins none there where the hold's own tree was
/// cut by its start ([`Shared::tree_said`]), since the folder is then
/// where the launcher began the hold and no tree; and where the
/// folder is its sessions' home ([`is_sessions_home`]) and the lane
/// is not strict ([`strict_here`]), a strict one being refused that
/// home by its start, in words. Anywhere else, and on a machine
/// whose node runs its sessions itself, it begins as it `begins`.
fn own_where_none_begins<S: Store>(
    shared: &Shared<S>,
    (hold, asked): (&str, &Sprouting),
    begins: Begins,
) -> Begins {
    let Begins::Here(folder) = &begins else {
        return begins;
    };
    if shared.launches_home.is_none() {
        return begins;
    }
    let cut = shared.tree_said(hold).is_some();
    let at_home = || {
        is_sessions_home(shared, folder)
            && strict_here(shared, asked.looser(shared, hold)).is_none()
    };
    if cut || at_home() {
        return Begins::Own;
    }
    begins
}

/// Where the sprout `asked` from `hold`, which `begins` so, begins
/// instead: as [`emptied::sent_on`] answers it, and whether it was
/// so sent on, but for a lane that names nothing and would begin
/// here in its asker's hold's folder. One whose hold stands in its
/// sessions' home ([`is_sessions_home`]), where it may be looser
/// than strict ([`Sprouting::looser`]),
/// begins on the machine placement would choose for it now
/// among the cloud machines ([`among_cloud`], [`emptied::placed`]),
/// looked for once: on a machine beside this
/// one, in a tree cut there for the zone its asker's tree was cut
/// for, or of the repository it was cut of ([`Shared::tree_said`]),
/// or with no repository where none was kept; and here
/// where this machine costs nothing, where placement chooses this
/// machine or none, where the machine chosen declares no way to cut
/// a tree of that repository, or which machine made this one can't
/// be read. Every one that begins here, its hold in that home or
/// not, begins as [`here`] says where its asker's hold was cut a
/// tree, and in that hold's folder, as it asked, where it was cut
/// none; but for one this machine's launcher begins none of there,
/// which begins with no repository ([`own_where_none_begins`]).
///
/// # Errors
///
/// Those of [`emptied::sent_on`].
pub(super) fn sent_on<S: Store>(
    shared: &Shared<S>,
    hold: &str,
    asked: &Sprouting,
    begins: Begins,
) -> Result<(Begins, bool), String> {
    let (begins, sent_on) = emptied::sent_on(shared, hold, asked, begins)?;
    let names_nothing = asked.on.is_none() && asked.folder.is_none() && asked.zone.is_none();
    let folder = match begins {
        Begins::Here(folder) if names_nothing => folder,
        other => return Ok((other, sent_on)),
    };
    let beside = (is_sessions_home(shared, &folder).then_some(()))
        .and_then(|()| asked.looser(shared, hold).ok())
        .and_then(|()| among_cloud(shared, asked))
        .and_then(|work| emptied::placed(shared, &work).ok())
        .flatten()
        .filter(|machine| *machine != shared.machine);
    let cut_of = shared.tree_said(hold).and_then(|cut| cut.asked());
    let begins = match (beside, cut_of) {
        (Some(machine), None) => Begins::OwnBeside(machine),
        (Some(machine), Some(cut_of)) => {
            match repository::zone_beside(shared, hold, &machine, Some(&cut_of)) {
                Ok(zone) => Begins::Beside { machine, zone },
                Err(_) => here(shared, (hold, asked), cut_of, folder),
            }
        }
        (None, Some(cut_of)) => here(shared, (hold, asked), cut_of, folder),
        (None, None) => Begins::Here(folder),
    };
    let begins = own_where_none_begins(shared, (hold, asked), begins);
    Ok((begins, sent_on))
}
