//! What works where an end refuses a start or a run: the words such
//! a refusal ends by, so whoever asked reads what to ask in its
//! place, or that no ask of theirs does it and who is told.
//! Nothing here is written as a call, since none of it is one its
//! asker types: what to change of the ask is said in words, as is
//! what its asker can't do.

use crate::acts::TELLS;
use crate::gate;

/// How a refusal ends where no ask from `whose` kind of machine does
/// what was asked: that it isn't the person's to do by hand either,
/// and that its asker tells its orchestrator `what`.
fn told(whose: &str, what: &str) -> String {
    format!(
        "no ask of a {whose}'s lifts that, and that isn't the person's to do by hand: tell your \
         orchestrator, as a finding, {what}"
    )
}

/// What `worker` does where `here` refused its start for `why`
/// ([`gate::Gates::admit`]): how the same gate or lend is asked so
/// that it is answered, or that none is and whom its asker tells.
/// What is said of a file alone refuses no start.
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
        Refused::NotGiven => told(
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
        | Refused::Write => told("worker", &format!("that {worker} asked {here} for a start")),
    }
}

/// What the asker of an end too old for its ask does: no ask of a
/// cell's brings `other` a newer mycelium.
pub(super) fn of_an_older_end(other: &str) -> String {
    told("cell", &format!("naming {other}"))
}

/// How the refusal of a room's run ends where no ask of a room's
/// does what was asked. A run doesn't say that a cell asked it: its
/// node says an agent does wherever it couldn't tell who did, and
/// the person's own goes to a room as an agent's. So this tells its
/// reader to do nothing, and says what a session that meets it
/// does ([`TELLS`]) and `what` it tells.
fn a_session_tells(what: &str) -> String {
    format!(
        "no ask of a room's lifts that, and that isn't the person's to do by hand: {TELLS}, \
         {what}"
    )
}

/// Why a run a room beside asked isn't let, and what its asker does
/// next: the log is told why alone, and the room both.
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

    /// Not let for `why`, where no ask of a room's is: a session
    /// that asked it tells its orchestrator `what`.
    pub(super) fn told(why: impl Into<String>, what: &str) -> Self {
        Self::next(why, a_session_tells(what))
    }

    /// Not let for `why`, where its asker does `next`.
    pub(super) fn next(why: impl Into<String>, next: String) -> Self {
        let why = why.into();
        Self { why, next }
    }

    /// The refusal whole, as the room `room` that asked `here` hears
    /// it.
    pub(super) fn said(&self, here: &str, room: &str) -> String {
        let Self { why, next } = self;
        format!("{here} runs nothing for {room}: {why}: {next}")
    }
}
