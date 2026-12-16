//! A glimpse a session asks at the worker socket, on a connection of
//! its own: judged in the page's order (protocol/the-socket/glimpses.md),
//! its bounds first, then the hold it is asked from, the machine, the
//! daemon and its kinds, and how many the node reads, before anything
//! is asked of the daemon. Each refusal past its bounds is said in the
//! log, once an hour for each reason.

use tokio::net::unix::OwnedWriteHalf;

use super::super::{Shared, write};
use super::{Reply, Said};
use crate::facts::Readiness;
use crate::node::glimpse::{self, Asked, Glimpsed, Refusal};
use crate::store::Store;

/// Answers `writing` the glimpse `asked` by `client`.
pub(super) async fn tell<S: Store>(
    shared: &Shared<S>,
    client: (i32, Option<u64>),
    asked: Asked,
    mut writing: OwnedWriteHalf,
) {
    let reply = match asked.bounded() {
        Err(bound) => Reply::Err(bound.to_owned()),
        Ok(()) => (glimpsed(shared, client, &asked).await).map_err(|(refusal, why)| {
            shared.glimpses.refused(refusal, &asked.of, &why);
            why
        }),
    };
    let _ = write(&mut writing, &reply).await;
}

/// What a glimpse within its bounds read, or the kind of reason it
/// was refused for and why.
async fn glimpsed<S: Store>(
    shared: &Shared<S>,
    client: (i32, Option<u64>),
    asked: &Asked,
) -> Result<Said, (Refusal, String)> {
    let held = super::own::asker_hold(&shared.held, client, &shared.processes)
        .map_err(|why| (Refusal::Unheld, why))?;
    if asked.on != shared.machine {
        return Err((Refusal::Unlinked, unlinked(shared, &asked.on)));
    }
    let glimpses = &shared.glimpses;
    let daemon = glimpses.daemon(&shared.machine, &asked.of, &asked.kinds)?;
    let _out = glimpses.begin(&held, &shared.machine)?;
    let Some((lines, ended)) = glimpse::read(daemon, asked).await else {
        return Err((
            Refusal::Unanswered,
            format!(
                "{}'s daemon {} didn't answer at its socket: ask again once it runs there",
                shared.machine, asked.of
            ),
        ));
    };
    Ok(Said::Glimpsed(Glimpsed {
        on: asked.on.clone(),
        of: asked.of.clone(),
        lines,
        ended,
    }))
}

/// Why a glimpse of `machine`, not this node's own, is refused: a node
/// reads only its own machine's daemons, so one linked and ready is
/// too old to pass a glimpse on, and any other has no link.
fn unlinked<S: Store>(shared: &Shared<S>, machine: &str) -> String {
    let ready = shared
        .others()
        .iter()
        .any(|one| one.name == machine && one.state == Readiness::Ready);
    if ready {
        format!(
            "{machine}'s mycelium is too old to be asked a glimpse: ask again once it has \
             taken a newer build, or of another machine"
        )
    } else {
        format!("no link stands with {machine}: ask again once one does")
    }
}
