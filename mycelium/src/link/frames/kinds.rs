//! The frames a link says, a line each: every kind one end sends the
//! other, with what it carries, and whether a presence says
//! its body alone.

use crate::facts::Machine;
use crate::hold;
use crate::lend::{Hands, Lend, Lent};
use crate::link::asks::senses::Senses;
use crate::link::hyphae::reader::Reader;
use crate::link::membership::Hello;
use crate::link::steers::Replies;
use crate::link::{before, path_read, ways};
use crate::record::Returning;
use crate::run::fed::Feed;
use crate::share::exchange::Say;
use crate::wire::{Entered, Ran, Reply, Run, Start};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::path::PathBuf;

/// One line on a link.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum Frame {
    /// Who this end is; always first.
    Hello(Hello),
    /// The ids of the messages this end holds within reach, the newest
    /// that fit where they are past a most ([`HAVE_LARGEST`]), and of
    /// its machine's living sessions.
    ///
    /// [`HAVE_LARGEST`]: crate::link::messages::sent::have::HAVE_LARGEST
    Have {
        /// Their ids.
        messages: Vec<String>,
        /// The living sessions' ids; an end older than this names none.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        living: Option<Vec<String>>,
    },
    /// A message, as its sender wrote it.
    Message {
        /// Its id.
        id: String,
        /// The message.
        body: Value,
        /// The machines this end links itself that a session
        /// answering the message lives on, as a worker's end says of
        /// its own session's word to an end that is no worker to it
        /// ([`End::path_of`]). An end older than this names none
        /// and passes one over, and what a later one writes in
        /// another shape is read as no machine's name
        /// ([`path_read`]).
        ///
        /// [`End::path_of`]: crate::link::End::path_of
        #[serde(
            default,
            skip_serializing_if = "Vec::is_empty",
            deserialize_with = "path_read"
        )]
        path: Vec<String>,
    },
    /// A living session of this end's machine, as its presence says.
    Presence {
        /// Its id.
        session: String,
        /// The presence.
        body: Value,
        /// The change leases it holds that the other machine can weigh; an
        /// end older than this names none.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        leases: Option<Vec<Value>>,
        /// The id a holder on this end's machine keeps it by, if one does.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        held: Option<String>,
        /// What this end's node says it is stuck on, whole as that
        /// node said it, where it says so; never a word of the
        /// session's own, which is why it is no part of `body`. An
        /// end older than this names none and passes over one said.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        stuck: Option<Value>,
        /// The cell this end's node's book says started it, if the book
        /// names one; an end older than this names none.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        started_by: Option<String>,
        /// The holds it stood in before the one it is held by now, as
        /// this end's node says them, newest first ([`before`]); an
        /// end older than this names none, and what a later one
        /// writes in another shape is read as none.
        #[serde(
            default,
            skip_serializing_if = "Vec::is_empty",
            deserialize_with = "before::ids_read"
        )]
        held_before: Vec<String>,
        /// How bringing it back after a boot stands, as this end's
        /// node says it, without that node's own sentence
        /// ([`before`]); an end older than this says none, and what
        /// a later one writes in another shape is read as none.
        #[serde(
            default,
            skip_serializing_if = "Option::is_none",
            deserialize_with = "before::returning_read"
        )]
        returning: Option<Box<Returning>>,
    },
    /// A living session of this end's machine, as what moved of its
    /// presence since this link last said it ([`patch`]), with its leases,
    /// holder, starter, holds before and return as a presence says them.
    /// Sent only to an end that said it takes `patches`, and only of a
    /// session it was said.
    ///
    /// [`patch`]: crate::link::presence::told::patch
    Patch {
        /// Its id.
        session: String,
        /// The fields of its body new or changed, as they now stand.
        #[serde(default, skip_serializing_if = "serde_json::Map::is_empty")]
        set: serde_json::Map<String, Value>,
        /// The fields of its body gone.
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        unset: Vec<String>,
        /// The change leases it holds that the other machine can weigh.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        leases: Option<Vec<Value>>,
        /// The id a holder on this end's machine keeps it by, if one does.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        held: Option<String>,
        /// The cell this end's node's book says started it, if it names one.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        started_by: Option<String>,
        /// The holds it stood in before, as a presence says them.
        #[serde(
            default,
            skip_serializing_if = "Vec::is_empty",
            deserialize_with = "before::ids_read"
        )]
        held_before: Vec<String>,
        /// How bringing it back stands, as a presence says it.
        #[serde(
            default,
            skip_serializing_if = "Option::is_none",
            deserialize_with = "before::returning_read"
        )]
        returning: Option<Box<Returning>>,
    },
    /// A session of this end's machine has ended.
    Ended {
        /// Its id.
        session: String,
    },
    /// This end's node answers it no more, and this end, which runs
    /// apart from it, stands: the sessions named are those whose
    /// presence that node's own process kept, which this end can
    /// say neither living nor ended until the node answers. It is
    /// owed only an end whose hello says `away` ([`Hello::away`]),
    /// and no end says it or reads it yet.
    Away {
        /// When this end first found its node gone, by its own
        /// clock, in milliseconds since 1970.
        since: i64,
        /// The ids of the sessions its node's process kept present.
        sessions: Vec<String>,
    },
    /// This end's node answers it again, after a [`Frame::Away`],
    /// and is owed the ends that one is.
    Back {
        /// When the node answered, by this end's own clock, in
        /// milliseconds since 1970.
        at: i64,
    },
    /// Something said about shared quests.
    Share(Say),
    /// What this end's machine is, as measured as it was sent.
    Machine(Box<Machine>),
    /// Start a session held on the other end's machine.
    Start {
        /// Which ask, so its answer finds it.
        ask: u64,
        /// What to start, boxed as a machine is: a start was the largest
        /// thing a frame held whole, so a frame was as large as a start
        /// and grew with each field one gained.
        start: Box<Start>,
        /// How many milliseconds more its asker waits for the answer,
        /// as this frame was written: the other end, where its node
        /// is away, holds the start no longer than that less what a
        /// node may take to begin it ([`node_away`]). Left out where
        /// the asker says no wait, and by an end built before 10
        /// December 2026; an end that old drops it unread.
        ///
        /// [`node_away`]: crate::link::node_away
        #[serde(default, skip_serializing_if = "Option::is_none")]
        within: Option<u64>,
    },
    /// Put a steer into a session's inbox on the other end's machine.
    Steer {
        /// Which ask, so its answer finds it.
        ask: u64,
        /// The session's address.
        address: String,
        /// What is said, in the harness's own shape.
        steer: Value,
        /// Whether this end's node saw who asked and found them the
        /// person's own; an end older than this never says so.
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        checked: bool,
    },
    /// Update the other end's machine to its configuration's main.
    Update {
        /// Which ask, so its answer finds it.
        ask: u64,
    },
    /// Have the other end's machine say how the take of the build it
    /// runs went ([`crate::take::stood`]), answered by
    /// [`Frame::Started`]. It changes nothing there. An end asks its
    /// node only where its link proved the other end, by its key or
    /// by this node's own dial of a line, and sends one only to an
    /// end something held to its name before it said one
    /// ([`End::takes_no_word_because`]).
    ///
    /// [`End::takes_no_word_because`]: crate::link::End::takes_no_word_because
    Stood {
        /// Which ask, so its answer finds it.
        ask: u64,
    },
    /// Have the other end's machine lay the mark that keeps it on the
    /// build it runs, or lift it ([`crate::take::passed::STAYS`]),
    /// answered by [`Frame::Started`] with what stands there after.
    /// An end hands it to its node only where its key proved the
    /// other end and its record names that machine as the one that
    /// made this one.
    Stays {
        /// Which ask, so its answer finds it.
        ask: u64,
        /// Whether the mark is lifted, where it is laid otherwise.
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        lift: bool,
    },
    /// Have the other end's machine keep the record of a stop the
    /// person said, or drop one ([`crate::stop_kept::Act`]), answered
    /// by [`Frame::Started`] with how that ended. An end hands it to
    /// its node only where its key proved the other end and its
    /// record names that machine as the one that made this one.
    Stops {
        /// Which ask, so its answer finds it.
        ask: u64,
        /// What is asked of the stops folder there.
        act: crate::stop_kept::Act,
    },
    /// Have the other end's machine stop, resume or list its agents'
    /// starts ([`crate::starts_of`]), answered by [`Frame::Started`]
    /// with how that ended. An end hands it to its node only where
    /// its key proved the other end and its record names that
    /// machine as the one that made this one, as it hands on
    /// [`Frame::Stops`].
    StartsOf {
        /// Which ask, so its answer finds it.
        ask: u64,
        /// What is asked of the starts there.
        act: crate::wire::StartsAct,
    },
    /// Say the entries of a session's log on the other end's machine
    /// ([`crate::wire::Entries`]), answered by [`Frame::Entered`] a
    /// line for each piece. An end hands it to its node only where
    /// its key proved the other end ([`entries`]), and its node
    /// judges whom it answers.
    ///
    /// [`entries`]: crate::link::entries
    Entries {
        /// Which ask, so what it says finds it.
        ask: u64,
        /// The entries asked.
        asked: crate::wire::Entries,
        /// The session that asks, by its id, where the asking
        /// end's node proved one. Left out when none does. It is
        /// sent only to an end that says `entries_as`: an older
        /// one passes over the key.
        #[serde(default, deserialize_with = "crate::link::entries::asker_said")]
        #[serde(skip_serializing_if = "Option::is_none")]
        asker: Option<String>,
    },
    /// What the entries asked of this end's machine say as its
    /// reader says them, how they ended last. No more pieces are
    /// sent than a window ahead of those [`Frame::Taken`].
    Entered {
        /// Which ask.
        ask: u64,
        /// What was entered.
        entered: Entered,
    },
    /// The asker of a session's entries has let go of them, so their
    /// reader is ended.
    Unentries {
        /// Which ask.
        ask: u64,
    },
    /// Ask the other end's node whether the arrival of a carried
    /// session this end's machine asked it began no session there
    /// ([`crate::wire::Unbegun`]), answered by [`Frame::Started`]:
    /// that none did, or why that can't be said. An end hands it to
    /// its node only where something proved which machine the other
    /// end is.
    Unbegun {
        /// Which ask, so its answer finds it.
        ask: u64,
        /// The session the arrival would have run.
        session: String,
        /// The hold the arrival's start was answered with, where the
        /// asking node kept it.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        held: Option<String>,
    },
    /// Ask the other end whether it would let the arrival of a
    /// carried session, as this end's machine would ask it
    /// ([`Frame::Start`]), before that machine tells the session
    /// anything: answered by [`Frame::Started`], with
    /// [`crate::wire::Response::Weighed`] where it would, or why
    /// not. An end that weighs one marks nothing, hands its node
    /// nothing and starts nothing.
    Weigh {
        /// Which ask, so its answer finds it.
        ask: u64,
        /// The start the arrival would be asked by.
        start: Box<Start>,
    },
    /// Ask the other end how each of `sessions` stands on its
    /// machine, by its id, as its node says it of any asked at its
    /// socket ([`crate::wire::Request::Stands`]): answered by
    /// [`Frame::Started`] with [`crate::wire::Response::Stands`]. It
    /// changes nothing there. An end hands it to its node only
    /// where something proved which machine the other end is, and
    /// where it names no more than a node answers of
    /// ([`crate::wire::Stands::named_within`]).
    Stands {
        /// Which ask, so its answer finds it.
        ask: u64,
        /// The sessions asked of, each by its id.
        sessions: Vec<String>,
    },
    /// Hand the other end's node a secret's value the person
    /// released at this end's machine, with the one command he
    /// approved for it ([`crate::wire::Secret`]), answered by
    /// [`Frame::Started`]: what came of running it, or why it wasn't
    /// run. No end of this build sends one. An end hands it to its
    /// node only where something proved which machine the other end
    /// is and that is no worker, and that node takes it only from
    /// the machine that made it.
    Secret {
        /// Which ask, so its answer finds it.
        ask: u64,
        /// The value, and what runs with it.
        secret: Box<crate::wire::Secret>,
    },
    /// Have the other end's machine take a signed build
    /// ([`crate::take`]).
    Take {
        /// Which ask, so its answer finds it.
        ask: u64,
        /// The machine whose node was asked it by a client of its own,
        /// which the other end takes it from only where its key proved
        /// that machine is this end's, so none handed on over a second
        /// link is taken.
        from: String,
        /// Which build it is.
        kind: crate::take::Kind,
        /// Its store path.
        path: PathBuf,
        /// Whether this end's node proved the build by its own health
        /// and passes it on ([`crate::take::passed`]). A room takes a
        /// build from a room beside it only where this is said, and
        /// only on top of what proved that room; an end older than
        /// this never says so.
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        passed: bool,
        /// Whether whoever asked it asked for the build to go onward,
        /// from the other end's machine to rooms beside it once it
        /// proves it there, and to which ([`crate::take::Onward`]):
        /// the rooms named as `to`, never with `onward` beside them,
        /// so an end from before rooms were named drops them and reads
        /// a take of the one machine; every room as `onward` with
        /// `to_all`, which such an end reads as it always read
        /// `onward`.
        #[serde(flatten)]
        onward: crate::take::Onward,
    },
    /// Carry a quest's sessions off the other end's machine, as the
    /// person asked on this one; or, said with `asked`, its one seat
    /// there to a room beside it, as a program on this one asks.
    Carry {
        /// Which ask, so its answer finds it.
        ask: u64,
        /// The quest, by its id.
        quest: String,
        /// The machine it goes to.
        to: String,
        /// Whether this end's node saw the person's own login ask, which
        /// the other end carries nothing without, unless `asked` says
        /// who asks in the person's place.
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        checked: bool,
        /// Who on this end's machine asks it where the person didn't,
        /// and why ([`crate::wire::ByAProgram`]): left out of the
        /// person's carry, and never said with `checked`. An end
        /// from before the word drops it, and so refuses the carry
        /// as one nobody saw the person ask.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        asked: Option<crate::wire::ByAProgram>,
    },
    /// End a session held on the other end's machine for good, as this
    /// end's node judged who asked.
    End {
        /// Which ask, so its answer finds it.
        ask: u64,
        /// The session's held id there.
        held: String,
        /// Who asked, as this end's node judged them.
        by: hold::end::Asker,
    },
    /// The talks this end follows and how much of each it has, so the
    /// other end carries on with those whose sessions run there.
    Follow {
        /// The talks.
        talks: Vec<crate::steer::Talk>,
    },
    /// Lines a session on this end's machine added to a talk.
    Replies(Replies),
    /// Run a command on the other end's machine, if this end's key proved
    /// which machine asks.
    Run {
        /// Which ask, so what it says finds it.
        ask: u64,
        /// What to run.
        run: Run,
    },
    /// What a run asked of this end's machine says as it goes, its end
    /// last.
    Ran {
        /// Which ask.
        ask: u64,
        /// What it says.
        ran: Ran,
    },
    /// The asker of a run or a lend has taken a piece of what it says, so
    /// one more may be sent.
    Taken {
        /// Which ask.
        ask: u64,
    },
    /// The asker of a run has let go of it, so it is stopped.
    Unrun {
        /// Which ask.
        ask: u64,
    },
    /// A piece of the input of a fed run asked of this end's machine,
    /// or that it ended: said only against a [`Frame::FeedTaken`].
    Feed {
        /// Which ask.
        ask: u64,
        /// The piece, or the end.
        feed: Feed,
    },
    /// The end that runs a fed run takes one more piece of its input:
    /// first once its node answered the run as running, and again as
    /// each piece is written to that node.
    FeedTaken {
        /// Which ask.
        ask: u64,
    },
    /// Make a model call with the other end's machine's credentials, if
    /// this end's machine is a worker of it.
    Lend {
        /// Which ask, so what it answers finds it.
        ask: u64,
        /// The call.
        lend: Lend,
    },
    /// What a lend asked of this end's machine answers as it comes, its
    /// end last.
    Lent {
        /// Which ask.
        ask: u64,
        /// A piece of its answer.
        lent: Lent,
    },
    /// The asker of a lend has let go of it, so it is let go.
    Unlend {
        /// Which ask.
        ask: u64,
    },
    /// Answer a quest this end's machine's node holds: its record, and
    /// one document of it where one is named, as a `"Hypha"` request
    /// says it ([`hyphae`]). Sent only to an end that said it `hyphae`.
    /// Answered by [`Frame::Started`], and only where the asking end is
    /// a worker of this machine or a machine its node made, and reaches
    /// the quest by this machine's own marks ([`hyphae::reaches`]), or
    /// is a machine beside this one that the machine that made this
    /// one said was given the quest or reaches it
    /// ([`hyphae::reaches_beside`]).
    ///
    /// [`hyphae`]: crate::link::hyphae
    /// [`hyphae::reaches`]: crate::link::hyphae::reaches
    /// [`hyphae::reaches_beside`]: crate::link::hyphae::reaches_beside
    Hypha {
        /// Which ask, so what it answers finds it.
        ask: u64,
        /// The quest's id.
        quest: String,
        /// The document's name, as the quest's record lists it; none
        /// asks for the record alone.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        document: Option<String>,
        /// Who asked the asking end's node, in its words, which the
        /// answering end's log says and nothing weighs.
        by: String,
        /// Where the session that asked runs on the asking end's
        /// machine, as `held`, `below` and `session`, each left out
        /// where its node says none ([`Reader`]).
        #[serde(flatten)]
        reader: Reader,
    },
    /// What this end's machine hands the other's, a machine it lends to,
    /// to lend its own sessions from, its key with it, in place of all it
    /// handed before ([`hands`]). Sent only to an end that said it
    /// `hands`, as the link comes up and again every [`hands::EVERY`].
    ///
    /// [`hands`]: crate::link::hands
    /// [`hands::EVERY`]: crate::link::hands::EVERY
    Hands(Hands),
    /// The ways this end's machine holds to machines like its own, its
    /// own first, each with when its own machine said it ([`ways`]).
    /// Sent only to an end that said it `ways`, and only between a
    /// machine and the one that made it, or two that both declare
    /// themselves workers.
    Ways {
        /// The ways said.
        ways: Vec<ways::Said>,
    },
    /// The sessions of the other end's machine that a viewer on this
    /// end's machine shows now, by their ids: whole each time, in
    /// place of all this end said before, [`WATCHED_MOST`] at most.
    /// Said by a worker's end alone, to its home and to a machine
    /// beside it that it links alike, as its link comes up where
    /// any is shown and as the set moves, and only to an end that
    /// said it `watched`.
    ///
    /// [`WATCHED_MOST`]: crate::link::presence::told::watched::WATCHED_MOST
    Watched {
        /// The ids of the sessions shown.
        sessions: Vec<String>,
    },
    /// What the sending end's machine, a room, wants told of an outside
    /// source the other end's machine reads: the units its own cells
    /// sense there, whole, in place of all it said of that source
    /// before, and the count it has read up to. Sent only to an end
    /// that said it `senses`. Answered by [`Frame::Started`], at once
    /// where something moved after that count and else once something
    /// does, and only where the asking end is a worker of this machine
    /// or a machine its node made, under a name its way in pinned
    /// ([`End::senses_here`]).
    ///
    /// [`End::senses_here`]: crate::link::End::senses_here
    Senses(Senses),
    /// The other end's machine's answer to an ask, a start's or a steer's.
    Started {
        /// Which ask.
        ask: u64,
        /// Its node's answer.
        reply: Reply,
    },
    /// This end's machine, which leaves, has handed over: no session runs
    /// there now, and all it holds of the quests it shares has been said.
    /// Sent only to an end that said it `releases`.
    HandedOver,
    /// The carries this end's machine's node ordered within the last
    /// day, newest first, as [`kept::told`] says each, so the person sees
    /// them from the other end's machine too. Sent only where both ends
    /// said they `shows`, and on a link that `releases` a machine, whose
    /// lent machine's person is not the person's own, only by the end
    /// that releases it: only those that go to that machine from
    /// another than its own, and of each only what an arrival there
    /// is held to rather than all [`kept::told`] says.
    ///
    /// [`kept::told`]: crate::carry::kept::told
    Carries {
        /// The carries, at most [`kept::MOST_TOLD`].
        ///
        /// [`kept::MOST_TOLD`]: crate::carry::kept::MOST_TOLD
        carries: Vec<Value>,
    },
}

#[cfg(test)]
impl Frame {
    /// A presence that says its body alone: `session`'s `body`, with
    /// no lease, no hold, no starter, no hold stood in before and no
    /// return beside it, as [`says_its_body_alone`] weighs one, and
    /// no word of its node's that it is stuck, which that lets by.
    pub(crate) fn presence(session: impl Into<String>, body: Value) -> Self {
        let alone = Self::Presence {
            session: session.into(),
            body,
            leases: None,
            held: None,
            stuck: None,
            started_by: None,
            held_before: Vec::new(),
            returning: None,
        };
        assert!(
            says_its_body_alone(&alone),
            "a presence built to say its body alone: {alone:?}"
        );
        alone
    }
}

/// Whether a presence says no lease: an end says a stub with a list of
/// no leases, and a word that says no list says none either.
fn unleased(leases: Option<&[Value]>) -> bool {
    leases.is_none_or(<[Value]>::is_empty)
}

/// Whether `frame`, a presence, says its body alone: no lease, no
/// hold, no starter, no hold stood in before and no return beside
/// it. A word that is no presence says none of them, and is none.
/// What its node says it is stuck on is not weighed: an end keeps
/// nothing of one, so a word that bears it says no more that is
/// taken than one that doesn't, and a worker's word of a session
/// elsewhere stands with it as it does at an end older than the key.
/// Every word of a presence is named, so one added later is weighed
/// here or let by here by a line that says so.
pub(in crate::link) fn says_its_body_alone(frame: &Frame) -> bool {
    matches!(
        frame,
        Frame::Presence {
            session: _,
            body: _,
            leases,
            held: None,
            stuck: _,
            started_by: None,
            held_before,
            returning: None,
        } if unleased(leases.as_deref()) && held_before.is_empty()
    )
}

#[cfg(test)]
mod tests {
    //! `stuck`, `Away` and `Back`, each read from the line that crosses
    //! and written back, and what `tally.rs`, `turns.rs` and `copies.rs`
    //! make of the two frames; a case names no variant or key of them.

    use serde_json::{Value, json};

    use super::*;
    use crate::link::frames::copies::{Side, Way, crosses};
    use crate::link::frames::tally::kind;
    use crate::link::frames::turns::{heard_ahead, jumps_shares};

    /// `line` read as a frame, as the end that hears it reads it.
    fn read(line: &Value) -> Frame {
        serde_json::from_value(line.clone()).expect("the line is a frame")
    }

    /// `frame` as the line the end that says it writes.
    fn written(frame: &Frame) -> Value {
        serde_json::to_value(frame).expect("a frame writes")
    }

    // What a node says a session is stuck on is the node's word, never
    // the session's, so it crosses beside the body and whole, as the
    // node laid it.
    #[test]
    fn a_presence_keeps_what_its_node_says_it_is_stuck_on() {
        let stuck = json!({"why": "its turn ended on a question", "since": 1_000,
                           "by": "node", "of": "QEST-20261115-3QK7XW"});
        let line = json!({"Presence": {
            "session": "tern01",
            "body": {"session": "tern01"},
            "stuck": stuck,
        }});

        let back = written(&read(&line));
        assert_eq!(
            back["Presence"]["stuck"], stuck,
            "what the frame says of it, written back: {back}"
        );
        assert_eq!(
            back["Presence"]["body"],
            json!({"session": "tern01"}),
            "its body gains no key by it: {back}"
        );
    }

    // A presence that says no such word is written with no key for it,
    // nor any other beside its body, so the line an end older than the
    // key reads is the line it read before.
    #[test]
    fn a_presence_that_says_no_stuck_is_written_with_no_such_key() {
        let alone = json!({"Presence": {"session": "tern01", "body": {"session": "tern01"}}});

        assert_eq!(
            written(&read(&alone)),
            alone,
            "a presence of a body alone, written back"
        );
    }

    // No end keeps what a presence says its session is stuck on, so one
    // that bears it is weighed as one that says its body alone: a
    // worker's word of a session elsewhere stands with it or without.
    #[test]
    fn a_presence_that_says_its_session_stuck_is_weighed_as_one_that_says_none() {
        let alone = json!({"Presence": {"session": "tern01", "body": {"session": "tern01"}}});
        let mut stuck = alone.clone();
        stuck["Presence"]["stuck"] = json!({"why": "waits", "since": 1_000, "by": "node"});

        assert!(
            says_its_body_alone(&read(&alone)),
            "one that says its body and no more"
        );
        assert!(
            says_its_body_alone(&read(&stuck)),
            "one that says it is stuck besides"
        );
    }

    // An end whose node answers it no more says so with when it found
    // the node gone and which sessions that node's process kept, and
    // says when the node answers again. Neither reads with a word left
    // out: such a line is no frame, and a link that carries one ends,
    // as it does at any kind an end knows whose body it can't read.
    #[test]
    fn away_and_back_are_frames_read_and_written_as_they_cross() {
        let away = json!({"Away": {"since": 1_000, "sessions": ["tern01", "tern02"]}});
        let back = json!({"Back": {"at": 2_000}});

        assert_eq!(written(&read(&away)), away, "an away written back");
        assert_eq!(written(&read(&back)), back, "a back written back");
        for short in [
            json!({"Away": {"since": 1_000}}),
            json!({"Away": {"sessions": ["tern01"]}}),
            json!({"Back": {}}),
        ] {
            let read = serde_json::from_value::<Frame>(short.clone());
            let why = read.expect_err("a frame that leaves a word out is none");
            assert!(
                why.to_string().contains("missing field"),
                "why {short} is no frame: {why}"
            );
        }
    }

    // Each is what an end says of its sessions: said at once and heard
    // ahead of the shares before it, as an end is, counted under its
    // own name, and no word for the machine that keeps copies.
    #[test]
    fn away_and_back_go_as_what_an_end_says_of_its_sessions() {
        let frames = [
            (
                "Away",
                read(&json!({"Away": {"since": 1_000, "sessions": ["tern01"]}})),
            ),
            ("Back", read(&json!({"Back": {"at": 2_000}}))),
        ];
        for (name, frame) in &frames {
            assert_eq!(kind(frame), *name, "the name it is counted under");
            assert!(
                jumps_shares(frame),
                "{name} is said ahead of shares that wait"
            );
            assert!(
                heard_ahead(frame),
                "{name} is heard ahead of shares before it"
            );
            for side in [Side::Dialled, Side::DialledIn] {
                for way in [Way::Said, Way::Heard] {
                    assert!(
                        !crosses(frame, side, way),
                        "{name} crosses no link with the machine that keeps copies"
                    );
                }
            }
        }
    }
}
