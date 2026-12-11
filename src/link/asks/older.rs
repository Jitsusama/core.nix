//! What an end is too old to be asked: what each ask needs the other
//! end to have said in its hello.

use crate::hold;
use crate::link::membership::Hello;
use crate::link::starts::Asked;
use crate::link::{stands, weigh};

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
            by: hold::end::Asker::Starter(_),
            ..
        } => (said.ends && said.ends_starts, "end a start for its starter"),
        Asked::End {
            by: hold::end::Asker::Orphaned(_),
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
