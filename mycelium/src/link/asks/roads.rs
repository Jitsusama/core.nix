//! What works where an end refuses a start or a run: the words such
//! a refusal ends by, so whoever asked reads what to ask in its
//! place, or that no ask of theirs does it and who is told.
//! Nothing here is written as a call, since none of it is one its
//! asker types: what to change of the ask is said in words, as is
//! what its asker can't do.

use crate::acts::TELLS;
use crate::gate;

/// How a refusal ends where no ask of a cell's does what was asked
/// and the ask says, by a word a node counted or proved, that a
/// cell made it: that it isn't the person's to do by hand either,
/// and that its asker tells its orchestrator `what`.
fn a_cell_tells(what: &str) -> String {
    format!(
        "no ask of a cell's lifts that, and that isn't the person's to do by hand: tell your \
         orchestrator, as a finding, {what}"
    )
}

/// How a refusal ends where no ask from `whose` kind of machine does
/// what was asked and the ask doesn't say that a cell made it. A
/// worker's start says nothing of who asked it that this end goes
/// by, since that word is kept only from the machine that made this
/// one. A made machine's run doesn't either: its node says an agent
/// asks one wherever it couldn't tell who did, and the person's own
/// goes to a made machine as an agent's. So this tells its reader to
/// do nothing, and says what a session that meets it does ([`TELLS`])
/// and `what` it tells.
pub(super) fn a_session_tells(whose: &str, what: &str) -> String {
    format!(
        "no ask of a {whose}'s lifts that, and that isn't the person's to do by hand: {TELLS}, \
         {what}"
    )
}

/// What `worker` does where `here` refused its start for `why`
/// ([`gate::Gates::admit`]): how the same gate or lend is asked so
/// that it is answered, or that none is and what a session that
/// meets it tells ([`a_session_tells`]). What is said of a file
/// alone refuses no start.
pub(super) fn of_a_gate(why: gate::Refused, here: &str, worker: &str) -> String {
    use gate::Refused;
    match why {
        Refused::Arguments | Refused::Quest | Refused::Commit => {
            "ask it again with a quest's id and then forty lowercase hex digits, and nothing \
             after them"
                .to_owned()
        }
        Refused::Folder => "ask it again naming no folder".to_owned(),
        Refused::Carry => "ask it again carrying nothing".to_owned(),
        Refused::Busy => "ask it again once that one has ended".to_owned(),
        Refused::Full => "ask it again once one of them has ended".to_owned(),
        Refused::NotGiven => a_session_tells(
            "worker",
            &format!("that {worker} asked {here} a gate or a lend of a quest it wasn't given"),
        ),
        Refused::Unlisted
        | Refused::Program
        | Refused::Name
        | Refused::Unnamed
        | Refused::Many
        | Refused::Unasked
        | Refused::Exists
        | Refused::Large
        | Refused::Link
        | Refused::Hash
        | Refused::Write => {
            a_session_tells("worker", &format!("that {worker} asked {here} for a start"))
        }
    }
}

/// What the asker of an end too old for its ask does: no ask of a
/// cell's brings `other` a newer mycelium.
pub(super) fn of_an_older_end(other: &str) -> String {
    a_cell_tells(&format!("naming {other}"))
}

/// Why a run a made machine asked isn't let, and what its asker does
/// next: the log is told why alone, and the made machine both.
pub(super) struct Unrun {
    /// Why it isn't let.
    pub(super) why: String,
    /// What its asker does next.
    next: String,
}

impl Unrun {
    /// Not let for `why`, where the same run asked again `how` is
    /// weighed past this.
    pub(super) fn again(why: impl Into<String>, how: &str) -> Self {
        Self::next(why, format!("ask it again {how}"))
    }

    /// Not let for `why`, where no ask of a made machine's is: a
    /// session that asked it tells its orchestrator `what`.
    pub(super) fn told(why: impl Into<String>, what: &str) -> Self {
        Self::next(why, a_session_tells("made machine", what))
    }

    /// Not let for `why`, nothing having proved `machine`, where the
    /// run says it is the person's: the person's road first, to
    /// ask it `from` where its runs are taken, and then that no ask
    /// of a made machine's lifts what went unproved and `what` a
    /// session that meets this tells, since a made machine's node
    /// says a person asked wherever the run's own words do.
    pub(super) fn unproved_persons(
        why: impl Into<String>,
        from: &str,
        machine: &str,
        what: &str,
    ) -> Self {
        let next = format!(
            "{from}; no ask of a made machine's lifts that nothing proved {machine}, and that \
             isn't the person's to do by hand: {TELLS}, {what}"
        );
        Self::next(why, next)
    }

    /// Not let for `why`, where its asker does `next`.
    pub(super) fn next(why: impl Into<String>, next: String) -> Self {
        let why = why.into();
        Self { why, next }
    }

    /// The refusal whole, as the made machine `machine` that asked
    /// `here` hears it.
    pub(super) fn said(&self, here: &str, machine: &str) -> String {
        let Self { why, next } = self;
        format!("{here} runs nothing for {machine}: {why}: {next}")
    }
}
