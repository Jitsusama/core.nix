//! What an end is too old to be asked: what each ask needs the other
//! end to have said in its hello.

use crate::hold::end::Asker;
use crate::link::asks::roads;
use crate::link::membership::Hello;
use crate::link::starts::Asked;
use crate::link::{stands, weigh};
use crate::wire::{By, Maker};

/// What an end that said `said` in its hello is too old to do of what is
/// `asked`, if it is: it carries only what it said it carries, a take
/// of pi only where it says it takes one, since an older end would end
/// its link at one, a reopening only where its node judges one too, and
/// a run saying who
/// asked it (`asked_by`) only where its node runs that through a shell
/// reading no profile, since an older one drops who asked and runs it as
/// any agent's, through the login shell.
pub(in crate::link) fn cannot_carry(asked: &Asked, said: &Hello) -> Option<&'static str> {
    let (carries, cannot) = match asked {
        Asked::Start(_) => (said.starts, "start sessions"),
        Asked::Reopen(_) => (said.starts && said.reopens, "judge a reopening"),
        Asked::Steer(_) => (said.steers, "carry steers"),
        Asked::Update => (said.updates, "be asked to update"),
        Asked::Stood => (said.stood, "say how its take went"),
        Asked::Stays { .. } => (said.stays, "be asked to stay on the build it runs"),
        Asked::Stops(_) => (said.stops, crate::stop_kept::AN_OLDER_END_CANNOT),
        Asked::StartsOf(_) => (said.starts_of, crate::starts_of::AN_OLDER_END_CANNOT),
        Asked::Unbegun { .. } => (
            said.unbegun,
            "say whether an arrival began no session there",
        ),
        Asked::Weigh { .. } => (said.weighs, weigh::CANNOT),
        Asked::Stands { .. } => (said.stands, stands::CANNOT),
        Asked::Take(take) | Asked::Passed(take) if take.kind == crate::take::Kind::Pi => {
            (said.takes && said.takes_pi, "be asked to take pi")
        }
        Asked::Take(_) | Asked::Passed(_) => (said.takes, "be asked to take a build"),
        Asked::Run(run, _) if run.asked_by.is_some() => (
            said.runs && said.plain_runs,
            "run the person's command without its home's profile and tools",
        ),
        Asked::Run(..) => (said.runs, "run commands"),
        Asked::Lend(..) => (said.lends, "lend model calls"),
        Asked::Entries(..) => (said.entries, "say a session's entries"),
        Asked::Carry { .. } => (said.carries, "carry sessions"),
        Asked::End {
            by: Asker::Starter(_),
            ..
        } => (said.ends && said.ends_starts, "end a start for its starter"),
        Asked::End {
            by: Asker::Orphaned(_),
            ..
        } => (
            said.ends && said.ends_starts && said.ends_orphans,
            "end a start for its ended starter's orchestrator",
        ),
        Asked::End { .. } => (said.ends, "end held sessions"),
        Asked::Hypha {
            document: Some(name),
            ..
        } if crate::wire::View::named(name).is_some() => {
            (said.hyphae && said.views, "answer a quest's view")
        }
        Asked::Hypha { .. } => (said.hyphae, "answer a quest asked of it"),
        Asked::Senses { .. } => (said.senses, "tell a room what it senses"),
    };
    (!carries).then_some(cannot)
}

/// What the asker of `asked` hears where `other`'s end is too old
/// for it: `why`, and, of an ask a cell makes, that no ask of a
/// cell's brings a machine a newer mycelium, so its asker tells its
/// orchestrator, naming the machine. Any other is answered `why`
/// alone, as it was. Four of those this machine's node reads whole,
/// or by its last words, to tell a build from before the ask from
/// an ask unanswered: how a session stands, a room's starts, a stop
/// kept and a quest by no view's name. The rest this machine's node
/// or the person asks, or may: a node's own goes into its log, and
/// the person has no orchestrator to tell, so the ending would tell
/// neither what to do ([`a_cells`]).
pub(in crate::link) fn refusal(asked: &Asked, why: &str, other: &str) -> String {
    if !a_cells(asked) {
        return why.to_owned();
    }
    format!("{why}: {}", roads::of_an_older_end(other))
}

/// Whether `asked` says a cell made it, by a word a node proved or
/// counted: a start or a reopening its node counted as a cell's; a
/// run that says an agent asked it, and for itself; an end of a hold
/// by a session, by its starter or by that starter's orchestrator.
/// One that says the person asked isn't, and neither is one that
/// says nothing of a cell, which the person may be the asker of: a
/// start no node counted, a steer, a carry, a run that doesn't say
/// who asks, a lend, a session's entries and a quest's view, whose
/// `by` is words for a log.
fn a_cells(asked: &Asked) -> bool {
    match asked {
        Asked::Start(start) | Asked::Reopen(start) => start
            .asked
            .as_ref()
            .is_some_and(|counted| matches!(counted.by, Maker::Cell(_))),
        Asked::Run(run, _) => run.asked_by.is_none() && matches!(run.by, Some(By::Agent(_))),
        Asked::End { by, .. } => match by {
            Asker::Session(_) | Asker::Starter(_) | Asker::Orphaned(_) => true,
            Asker::Person => false,
        },
        Asked::Steer(_)
        | Asked::Carry { .. }
        | Asked::Hypha { .. }
        | Asked::Lend(..)
        | Asked::Entries(..)
        | Asked::Update
        | Asked::Stood
        | Asked::Stays { .. }
        | Asked::Stops(_)
        | Asked::StartsOf(_)
        | Asked::Unbegun { .. }
        | Asked::Weigh { .. }
        | Asked::Stands { .. }
        | Asked::Take(_)
        | Asked::Passed(_)
        | Asked::Senses { .. } => false,
    }
}
