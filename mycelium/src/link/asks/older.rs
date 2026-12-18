//! What an end is too old to be asked: what each ask needs the other
//! end to have said in its hello.

use crate::hold::end::Asker;
use crate::link::asks::{lay_ahead, moves, regrows, roads};
use crate::link::membership::Hello;
use crate::link::stands::sessions_here;
use crate::link::starts::Asked;
use crate::link::{settle, stands, weigh};
use crate::wire::Maker;

/// What an end that never said it keeps a start as one nobody
/// attends ([`Hello::unattended`]) can't do, as the asker of such a
/// start is told after that end's name: what it would do with the
/// word, what mends it and whose that is, and where such a start is
/// kept so meanwhile, which [`too_old_for`] ends with the name of
/// the machine whose link refused and with who is told.
pub(in crate::link) const KEEPS_NONE_UNATTENDED: &str = "\
    keep a start as one nobody attends: its node would read the start without the word and \
    start a session that asks as an attended one does, so it was asked nothing. What mends it \
    is a build of mycelium there that keeps the word, this one or a later, which is for \
    whoever keeps that machine to bring about; until then such a start is kept so where it \
    names";

/// What an end that never said it keeps a start as a rehearsal
/// ([`Hello::rehearsal`]) can't do, as the asker of such a start is
/// told after that end's name, in the shape of
/// [`KEEPS_NONE_UNATTENDED`] and ended by [`too_old_for`] as that
/// is: what it would do with the word, what mends it and whose that
/// is, and where a rehearsal is started meanwhile.
pub(in crate::link) const KEEPS_NO_REHEARSAL: &str = "\
    keep a start as a rehearsal: its node would read the start without the word and start a \
    session whose asks reach the person, so it was asked nothing. What mends it is a build of \
    mycelium there that keeps the word, this one or a later, which is for whoever keeps that \
    machine to bring about; until then a rehearsal is started where it names";

/// Whether an end that said `said` in its hello keeps each word
/// `start` says of its session, and what it can't do where it
/// doesn't: the word that nobody attends it is judged first, so a
/// start that says both is refused by that one of an end that keeps
/// neither, and the word that it is a rehearsal after.
fn keeps_its_words(start: &crate::wire::Start, said: &Hello) -> (bool, &'static str) {
    if start.unattended.said() && !said.unattended {
        return (false, KEEPS_NONE_UNATTENDED);
    }
    (
        start.rehearsal.unsaid() || said.rehearsal,
        KEEPS_NO_REHEARSAL,
    )
}

/// What an end from before a run's input crossed a link can't do
/// ([`cannot_carry`]). Its asker is told in words of its own
/// ([`crate::run::fed::from_an_older_end`]), which say that none of
/// the input was sent and end on who is told.
pub(in crate::link) const TAKES_NO_INPUT: &str = "take a run's input";

/// What an end from before a lane's starter asked its carry can't
/// do ([`cannot_carry`]): it would drop who asks and carry the lane
/// as its maker's program's, so it is asked nothing.
pub(in crate::link) const CARRIES_FOR_NO_STARTER: &str = "carry a lane for its starter";

/// What the starter of a lane on `machine` is told where this
/// machine's own link with it is from before such a carry: that
/// link would hand the carry on with its starter unsaid, so it is
/// handed none.
pub(in crate::link) fn link_from_before_a_starters_carry(machine: &str) -> String {
    format!(
        "this machine's link with {machine} is from before a lane's starter could ask its \
         carry, so {machine} was asked nothing; ask again once that link is made afresh"
    )
}

/// What no end is asked, whatever its hello says ([`cannot_carry`]):
/// the end a start's starter passed, once it had ended, to its
/// orchestrator. No session answers to one above it, so no node
/// proves such an end and no hello says it is taken. A node from
/// before this that still asks one is told what ends such a start
/// ([`for_no_ended_starter`]).
pub(in crate::link) const ENDS_FOR_NO_ENDED_STARTER: &str =
    "end a start for its ended starter's orchestrator";

/// What whoever asks the machine `here` an end for an ended
/// starter's orchestrator is told, asked of its own link or over
/// one: that it carries none, and who ends such a start.
pub(in crate::link) fn for_no_ended_starter(here: &str) -> String {
    format!(
        "{here} carries no end of a start for the orchestrator of a starter that has ended: \
         the person ends it, or the session itself, its starter while it stands, or a worker \
         a provider lent, of the lane it sprouted"
    )
}

/// What the asker of something the end of `other` is too old for
/// ([`cannot_carry`], which says what it `cannot`) is told by the
/// link of the machine `here`. A regrow's asker is told in words of
/// its own ([`regrows::from_before`]), which end on the way that
/// stands, and so is that of an end for an ended starter's
/// orchestrator ([`for_no_ended_starter`]), which no end's age
/// refuses. A start nobody attends, and one that is a rehearsal,
/// is refused for
/// the far node's age, which no asker mends: its refusal goes on to
/// name `here`, where such a start is kept so, and ends on who is
/// told ([`crate::acts::TELLS`]).
pub(in crate::link) fn too_old_for(other: &str, here: &str, cannot: &str) -> String {
    if cannot == TAKES_NO_INPUT {
        return crate::run::fed::from_an_older_end(other);
    }
    if cannot == regrows::CANNOT {
        return regrows::from_before(other);
    }
    if cannot == ENDS_FOR_NO_ENDED_STARTER {
        return for_no_ended_starter(here);
    }
    if cannot == settle::CANNOT {
        return settle::from_before(other);
    }
    if cannot == lay_ahead::CANNOT {
        return lay_ahead::from_before(other);
    }
    if cannot == settle::landed::CANNOT {
        return settle::landed::from_before(other);
    }
    if cannot == moves::CANNOT {
        return crate::moves::asked::from_before(other);
    }
    let why = format!("{other}'s mycelium is too old to {cannot}");
    if ![KEEPS_NONE_UNATTENDED, KEEPS_NO_REHEARSAL].contains(&cannot) {
        return why;
    }
    let tells = crate::acts::TELLS;
    format!("{why} {here}, or another machine whose mycelium is such a build: {tells}")
}

/// What an end that said `said` in its hello is too old to do of what is
/// `asked`, if it is: it carries only what it said it carries, a take
/// of pi only where it says it takes one, since an older end would end
/// its link at one, a reopening only where its node judges one too, and
/// a run saying who
/// asked it (`asked_by`) only where its node runs that through a shell
/// reading no profile, since an older one drops who asked and runs it as
/// any agent's, through the login shell, and a start or a reopening
/// that says nobody attends its session only where it says its node
/// keeps that word, since an older one starts the session as one
/// somebody attends ([`KEEPS_NONE_UNATTENDED`]), nor one that says
/// its session is a rehearsal but where it says its node keeps that
/// word too ([`KEEPS_NO_REHEARSAL`]), and a run that is
/// fed only where it says it carries a run's input, since an older
/// one would read no piece of it and end the link at the first, and
/// a steer for another machine only where it says it passes one on,
/// since an older one writes it into an inbox of its own machine,
/// and a carry its lane's starter asks only where it says its node
/// takes one ([`CARRIES_FOR_NO_STARTER`]).
pub(in crate::link) fn cannot_carry(asked: &Asked, said: &Hello) -> Option<&'static str> {
    let (carries, cannot) = match asked {
        Asked::Start(_) if !said.starts => (false, "start sessions"),
        Asked::Reopen(_) if !(said.starts && said.reopens) => (false, "judge a reopening"),
        Asked::Start(start) | Asked::Reopen(start) => keeps_its_words(start, said),
        Asked::Steer(steer) if said.steers && steer.passes_to().is_some() => {
            (said.steers_on, "pass a steer on")
        }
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
        Asked::Regrow { .. } => (said.regrows, regrows::CANNOT),
        Asked::Weigh { .. } => (said.weighs, weigh::CANNOT),
        Asked::Stands { .. } => (said.stands, stands::CANNOT),
        Asked::Uses { .. } => (said.uses, crate::wire::uses::AN_OLDER_END_CANNOT),
        Asked::JoinBack(_) => (said.joins_back, crate::wire::join_back::AN_OLDER_END_CANNOT),
        Asked::Sessions => (said.sessions, sessions_here::CANNOT),
        Asked::Settle { .. } => (said.settles, settle::CANNOT),
        Asked::LayAhead(_) => (said.lays_ahead, lay_ahead::CANNOT),
        Asked::SettleLanded(_) => (said.settles_landed, settle::landed::CANNOT),
        Asked::Moves { .. } => (said.moves, moves::CANNOT),
        Asked::Take(take) | Asked::Passed(take) if take.kind == crate::take::Kind::Pi => {
            (said.takes && said.takes_pi, "be asked to take pi")
        }
        Asked::Take(_) | Asked::Passed(_) => (said.takes, "be asked to take a build"),
        Asked::Run(run, ..) if run.fed.is_some() && !(said.runs && said.feeds) => {
            (false, TAKES_NO_INPUT)
        }
        Asked::Run(run, ..) if run.asked_by.is_some() => (
            said.runs && said.plain_runs,
            "run the person's command without its home's profile and tools",
        ),
        Asked::Run(..) => (said.runs, "run commands"),
        Asked::Lend(..) => (said.lends, "lend model calls"),
        Asked::Entries(which, _) if which.asker.is_some() => (
            said.entries && said.entries_as,
            "say a session's entries to the session that asks",
        ),
        Asked::Entries(..) => (said.entries, "say a session's entries"),
        Asked::Carry {
            asked: Some(by), ..
        } if by.starter.is_some() => (said.carries && said.carries_starts, CARRIES_FOR_NO_STARTER),
        Asked::Carry { .. } => (said.carries, "carry sessions"),
        Asked::End {
            by: Asker::Starter(_),
            ..
        } => (said.ends && said.ends_starts, "end a start for its starter"),
        Asked::End {
            by: Asker::Orphaned(_),
            ..
        } => (false, ENDS_FOR_NO_ENDED_STARTER),
        Asked::End { .. } => (said.ends, "end held sessions"),
        Asked::Hypha {
            document: Some(name),
            ..
        } if crate::wire::View::named(name).is_some() => {
            (said.hyphae && said.views, "answer a hypha's view")
        }
        Asked::Hypha { .. } => (said.hyphae, "answer a quest asked of it"),
        Asked::Senses { .. } => (said.senses, "tell a room what it senses"),
        Asked::Chemosense(_) => (said.chemosense, "answer a chemosense asked of it"),
    };
    (!carries).then_some(cannot)
}

/// What the asker of `asked` hears where `other`'s end is too old
/// for it: `why`, and, of an ask a cell makes, that no ask of a
/// cell's brings a machine a newer mycelium, so its asker tells its
/// orchestrator, naming the machine. Any other is answered `why`
/// alone, as it was. Four of those this machine's node reads whole,
/// or by its last words, to tell a build from before the ask from
/// an ask unanswered: how a session stands, a machine's starts, a stop kept
/// and a quest by no view's name. The rest this machine's node or the
/// person asks, or may: a node's own goes into its log, and the person has
/// no orchestrator to tell, so the ending would tell neither what to do
/// ([`a_cells`]). A `why` that ends on who is told already, as that of a
/// start nobody attends does ([`too_old_for`]), is answered alone too, a
/// cell's as any other's, so nobody is told whom to tell twice.
pub(in crate::link) fn refusal(asked: &Asked, why: &str, other: &str) -> String {
    if !a_cells(asked) || why.ends_with(crate::acts::TELLS) {
        return why.to_owned();
    }
    // A session's entries have a road meanwhile, which no other ask
    // a cell makes of an older end has.
    let meanwhile = match asked {
        Asked::Entries(..) => "; until then ask the hypha of the session they are of",
        _ => "",
    };
    format!("{why}: {}{meanwhile}", roads::of_an_older_end(other))
}

/// Whether `asked` says a cell made it, by a word a node proved or
/// counted: a start or a reopening its node counted as a cell's; an
/// end of a hold by a session or by its starter; a session's entries
/// that say which session asks. One that says the person asked
/// isn't, nor is an end for an ended starter's orchestrator, which
/// no machine's newer mycelium takes, and neither is one that
/// says nothing of a cell, which the person may be the asker of: a
/// start no node counted, a steer, a carry, a lend, a session's
/// entries naming no asker, a quest's view, whose `by` is words for a
/// log, and a run, whatever it says: its node says an agent asks it
/// wherever it couldn't tell who did, and sends the person's own to
/// a machine as an agent's.
fn a_cells(asked: &Asked) -> bool {
    match asked {
        Asked::Start(start) | Asked::Reopen(start) => start
            .asked
            .as_ref()
            .is_some_and(|counted| matches!(counted.by, Maker::Cell(_))),
        Asked::End { by, .. } => match by {
            Asker::Session(_) | Asker::Starter(_) => true,
            Asker::Person | Asker::Orphaned(_) => false,
        },
        Asked::Entries(which, _) => which.asker.is_some(),
        Asked::Run(..)
        | Asked::Steer(_)
        | Asked::Carry { .. }
        | Asked::Hypha { .. }
        | Asked::Lend(..)
        | Asked::Update
        | Asked::Stood
        | Asked::Stays { .. }
        | Asked::Stops(_)
        | Asked::StartsOf(_)
        | Asked::Unbegun { .. }
        | Asked::Regrow { .. }
        | Asked::Weigh { .. }
        | Asked::Stands { .. }
        | Asked::Uses { .. }
        | Asked::JoinBack(_)
        | Asked::Sessions
        // Its refusal ends on what its asker does, in its own words.
        | Asked::Settle { .. }
        | Asked::LayAhead(_)
        | Asked::SettleLanded(_)
        | Asked::Moves { .. }
        | Asked::Take(_)
        | Asked::Passed(_)
        | Asked::Senses { .. }
        | Asked::Chemosense(_) => false,
    }
}
