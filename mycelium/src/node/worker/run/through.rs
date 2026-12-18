//! A run that names a machine which is no worker beside this one
//! ([`super::sprout::lacking`]) and not the machine that made it
//! ([`super::maker`]): asked through the machine that made this one,
//! the one machine that reaches the person's others. This node
//! keeps no record to place such a run by, so it places nothing: it
//! asks that machine a run needing the machine named, and that
//! machine's own end of the link and its node judge it, say strict
//! again, count it and place it, or refuse it in their own words,
//! which reach the asker as they came. It is asked as a strictly
//! fenced agent's, as a run on that machine itself is, since where
//! it lands is that machine's to say and a person's things may be
//! there.
//!
//! The road makes the machine that made this one a hub, which the
//! person's words of 4 December 2026 forbid as where this ends
//! ("mycelium cannot be a hub and spoke"), so it is taken only where
//! this node can name the machine no other way: never for one a
//! link here reaches, which is asked itself or refused for what it
//! lacks, and never for a worker beside this one that a run here
//! may name, whose link is this node's own to bring: a run that
//! names one waits for that link ([`super::awaited`]) or is refused
//! as naming a machine no link here reaches, and no other machine
//! is asked it. Such a run wants the machine that made this one
//! up, and counts among the runs that machine takes for its
//! workers.
//!
//! This machine itself is asked through no other: its session runs
//! a command there itself. Nor is a machine this node keeps as
//! having made it on a looser reading than its own
//! ([`super::sprout::maker::made_this`]), which stays refused as this
//! machine's home.

use serde_json::json;
use tokio::sync::mpsc;

use super::super::super::{Shared, run_asked, run_at_commit};
use crate::run::at_commit;
use crate::share::exchange::Places;
use crate::store::Store;
use crate::wire::{Ran, Run};

/// The machine a run naming `named`, which is no worker beside this
/// one, is asked through: the one this node reads for itself as
/// having made it, where a link here reaches it now. Nothing where
/// `named` is this machine or the machine kept as having made it,
/// where a link here reaches `named` itself, where this node reads
/// no machine as having made it, where no link reaches that one, or
/// where `named` is a worker beside this one that a run here may
/// name ([`super::sprout::stands::is_beside`]).
pub(super) fn machine<S: Store>(shared: &Shared<S>, named: &str) -> Option<String> {
    let kept = shared.shares.as_deref().map(Places::maker);
    if named == shared.machine || matches!(kept, Some(Ok(Some(kept))) if kept == named) {
        return None;
    }
    let maker = shared.reads_its_maker().ok()?;
    let links = shared.asks.reached();
    let reaches = |machine: &str| links.iter().any(|one| one == machine);
    let through = maker != named && reaches(&maker) && !reaches(named);
    (through && !super::sprout::stands::is_beside(shared, named)).then_some(maker)
}

/// Asks `maker`, which made this machine, the run `asked`, which
/// needs the machine `named`, for `node`, which vouches the session
/// that asks: where it was asked to run, and what it says as it
/// goes, fed `input` where it is an act that is fed. The record of
/// runs keeps it as any run asked here, with the
/// machine it was asked through, and how it ended; an act
/// ([`Run::act`]) by its name and who asked it, in its command's
/// place, as the node keeps any act, with the count of its input
/// where it is fed, and a run at a commit with its commit, its
/// command the one beside it.
///
/// # Errors
///
/// Where `asked` is a stranger's run and `maker` says no words for
/// one, with nothing asked of it: a node there from before the word
/// would hand the run on as the person's own. And where the link to
/// that machine takes no run now, in its words.
pub(super) async fn asked<S: Store>(
    node: &Shared<S>,
    (maker, named): (&str, &str),
    asked: Run,
    input: Option<run_asked::Input>,
) -> Result<(String, mpsc::Receiver<Ran>), String> {
    node.strangers_go_to(&asked, maker)?;
    let now = jiff::Timestamp::now();
    let id = format!("{}.{}", node.machine, now.as_nanosecond());
    let session = node.vouched.as_ref().and_then(|one| one.charged.clone());
    let mut started = json!({
        "run": id,
        "at": now.to_string(),
        "by": asked.by,
        "sessions": session.into_iter().collect::<Vec<_>>(),
        "from": node.machine,
        "on": named,
        "through": maker,
        "folder": asked.folder,
        "quest": asked.quest,
    });
    if let Some(act) = asked.act.as_deref() {
        started["act"] = json!(act.name);
        started["asker"] = json!(act.asker);
    } else {
        started["command"] = json!(crate::run::kept_command(at_commit::command(&asked)));
        run_at_commit::noted(&asked, &mut started);
    }
    let (pieces, taken) = run_asked::noted(input, &mut started);
    let said = run_asked::afar(&node.asks, (maker, &node.machine), asked, pieces).await?;
    crate::run::journal(&node.runs.journal, &started);
    let journal = node.runs.journal.clone();
    let said = crate::run::journaled(journal, (id, taken), said, node.stopped.let_go());
    Ok((named.to_owned(), said))
}
