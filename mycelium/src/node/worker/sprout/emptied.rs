//! Where a sprout asked on a cloud machine being emptied begins: its
//! sessions are being moved off, so no lane begins there. One that
//! asks for no repository and names no machine begins on a machine
//! beside it that a sprout there may name, chosen as placement
//! chooses among cloud machines; one that names a folder of its
//! asker's tree, or that machine itself, is refused in a line that
//! ends on what its asker can do, since the tree is nowhere else and
//! a machine named is never changed for another.

use super::Sprouting;
use super::beside::{Asks, Begins, Known};
use crate::declared::{self, Kind};
use crate::node::{Admits, Counts, Shared, held_screen};
use crate::placement::{self, Because, DeclaredFence, FenceFrom, FenceKind, Miss, Placement, Work};
use crate::store::Store;

/// The work a lane of `asked` is before its start names a machine:
/// what that start would name but the machine, so placement holds it
/// to the cloud machines as it does any work asked on one being
/// emptied ([`placement::asked_on`]).
pub(super) fn unnamed(asked: &Sprouting) -> Work {
    Work {
        needs: asked.needs.clone(),
        prefers: Vec::new(),
        tolerates: asked.tolerates.clone(),
        may_wait: false,
        lasts: None,
        fence: Some(DeclaredFence {
            kind: FenceKind::Fence,
            from: FenceFrom::Spawn,
        }),
    }
}

/// The machine placement would choose now for `work`, a lane's
/// before its start names a machine ([`unnamed`]), among this
/// machine and the worker machines beside it that a sprout here may
/// name ([`Known::worker_machines`]); none where no machine takes
/// it now. Weighed and kept nowhere: the lane's own start names the
/// machine answered, and is counted as it is placed.
///
/// # Errors
///
/// Where which machine made this one can't be read ([`Known::of`]).
pub(super) fn placed<S: Store>(shared: &Shared<S>, work: &Work) -> Result<Option<String>, String> {
    let this = &shared.machine;
    let may_name = Known::of(shared, Asks::Sprout)?.worker_machines(shared);
    let passed: Vec<Miss> = (shared.store.machines().into_iter())
        .filter(|one| one.name != *this && !may_name.contains(&one.name))
        .map(|one| Miss {
            machine: one.name,
            because: vec![Because::Unreachable],
        })
        .collect();
    let fence = Some(Kind::Fence);
    let ground = (fence, held_screen(fence), &Admits::All);
    let (record, _) = shared.weigh(work, Counts::Never, ground, &passed);
    match record.decision.placement {
        Placement::Placed { machine, .. } => Ok(Some(machine)),
        Placement::Pending { .. } | Placement::Refused { .. } => Ok(None),
    }
}

/// Where the sprout `asked` from `hold`, which `begins` so, begins
/// instead where this is a cloud machine being emptied
/// ([`placement::emptied_for`]), and whether it was so sent on. One
/// that begins on another machine already, or that tolerates the mark,
/// begins as it asked, as every sprout does on a machine that is not
/// being emptied. A lane with no repository that names no machine
/// begins on a cloud machine beside this one that a sprout here may
/// name ([`Known::worker_machines`]), the one placement would choose
/// now, looked for once: its start names that machine, so a start
/// that may have begun is never asked of a second.
///
/// # Errors
///
/// Where it names this machine, a folder of its asker's tree, which
/// is here alone, or a repository this machine would cut a tree of
/// ([`super::repository`]); where it asks for the strict fence or its
/// hold may sprout nothing looser, which no machine beside this one
/// begins ([`Sprouting::looser`]); where which
/// machine made this one can't be read ([`Known::of`]); and where no
/// such machine takes a lane now. Each says what its asker can do.
pub(super) fn sent_on<S: Store>(
    shared: &Shared<S>,
    hold: &str,
    asked: &Sprouting,
    begins: Begins,
) -> Result<(Begins, bool), String> {
    let work = unnamed(asked);
    let emptied = declared::kept(&shared.declared)
        .is_some_and(|said| said.costs_money && placement::emptied_for(&said, &work));
    let this = &shared.machine;
    let folder = match begins {
        Begins::Here(folder) if emptied => Some(folder),
        Begins::Own if emptied => None,
        Begins::Beside { machine, zone } if emptied && machine == *this => {
            return Err(format!(
                "{this} is being emptied, so {hold} sprouts nothing in a tree cut on it for \
                 {}: name a machine beside it with --on, or ask again once its session \
                 has moved",
                zone.display()
            ));
        }
        other => return Ok((other, false)),
    };
    if asked.on.is_some() {
        return Err(format!(
            "{this} is being emptied, so {hold} sprouts nothing on it by name: name no \
             machine and no repository (--in none), or a machine beside it with a zone \
             (--on MACHINE --in ZONE)"
        ));
    }
    if let Some(folder) = folder {
        return Err(format!(
            "{this} is being emptied and {hold}'s tree is on it alone, so nothing sprouts in \
             {}: sprout with no repository (--in none), or ask again once its session has \
             moved",
            folder.display()
        ));
    }
    asked.looser(shared, hold).map_err(|why| {
        super::super::unlike::counted(shared, crate::unlike::Kind::SproutFence, None);
        format!(
            "{why}, so its lane would be strict, which no machine beside {this} begins, \
             and that one is being emptied: ask again once {hold}'s session has moved"
        )
    })?;
    match placed(shared, &work)? {
        Some(machine) => Ok((Begins::OwnBeside(machine), true)),
        None => Err(format!(
            "{this} is being emptied and no machine beside it that a sprout on it may \
                 name takes a lane now, so {hold} sprouts nothing: ask again once one does, \
                 or once its session has moved"
        )),
    }
}
