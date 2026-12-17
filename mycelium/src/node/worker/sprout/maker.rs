//! A lane sprouted on the machine that made this one.
//!
//! A cell begins a cell wherever it runs, so a session on a worker
//! may name the machine that made its worker, which is no worker
//! beside it ([`super::beside`]): it cuts no tree, and a person's
//! things are there. That machine's end of the link takes one start
//! of a worker, a lane sprouted with no repository, so a sprout that
//! names it is asked as that start and no other: in a folder of the
//! sprout's own, and strict whatever fence its asker's hold runs in,
//! as that machine's own node declares a lane it sprouts on a
//! worker. It is the machine this node reads for itself as the one
//! that made this one ([`Shared::reads_its_maker`]), on the reading
//! it grants that maker's relay by: one kept on a looser reading
//! stays refused as this machine's home.

use super::super::super::{Shared, no_repository};
use super::Sprouting;
use super::beside::Begins;
use crate::placement::FenceKind;
use crate::store::Store;

/// Whether `named` is the machine this node reads for itself as the
/// one that made this one.
pub(in crate::node::worker) fn made_this<S: Store>(shared: &Shared<S>, named: &str) -> bool {
    shared.reads_its_maker().is_ok_and(|maker| maker == named)
}

/// Where the sprout `asked` from `hold` begins, where it names the
/// machine that made this one ([`made_this`]): there, with no
/// repository, in a folder of its own that machine makes. Nothing
/// where it names another machine or none, which
/// [`super::beside::begins`] judges.
///
/// # Errors
///
/// Where no link here reaches that machine now; or where the sprout
/// names a folder, or a zone that isn't the word for no repository,
/// since that machine cuts no tree and the asking hold's isn't
/// there. Each in a line that ends on what its asker can do.
pub(super) fn begins<S: Store>(
    shared: &Shared<S>,
    hold: &str,
    asked: &Sprouting,
) -> Result<Option<Begins>, String> {
    let names_it = |named: &&str| made_this(shared, named);
    let Some(named) = asked.on.as_deref().filter(names_it) else {
        return Ok(None);
    };
    let here = &shared.machine;
    if !shared.asks.reached().iter().any(|one| one == named) {
        return Err(format!(
            "no link here reaches {named}, which made {here}, so {hold} sprouts nothing \
             there now: ask again once one does"
        ));
    }
    let zone = asked.zone.as_deref();
    if asked.folder.is_some() || !(zone.is_none() || no_repository::is_the_word(zone)) {
        return Err(format!(
            "{named} made {here} and cuts no tree for a sprout, nor is {hold}'s tree there, \
             so a lane there begins with no repository: ask it there with no folder and no \
             zone"
        ));
    }
    Ok(Some(Begins::OwnBeside(named.to_owned())))
}

/// The fence a lane that `begins` so declares, where it begins on the
/// machine that made this one ([`made_this`]): strict, as a lane is
/// wherever a person's things may be, so it is no looser than its
/// asker's hold whatever that runs in, and no hold is refused it for
/// its fence. That machine's agent fence may open what a worker's
/// opens none of, and placement sends no agent's start to looser
/// ground. Nothing where it begins anywhere else, which
/// [`super::beside::fenced_as`] judges.
pub(super) fn fenced<S: Store>(shared: &Shared<S>, begins: &Begins) -> Option<FenceKind> {
    match begins {
        Begins::OwnBeside(on) if made_this(shared, on) => Some(FenceKind::Strict),
        _ => None,
    }
}
