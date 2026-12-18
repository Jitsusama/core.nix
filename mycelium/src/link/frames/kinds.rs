//! The frames a link says, a line each: every kind one end sends the
//! other, with what it carries, and whether a presence says
//! its body alone.

use crate::facts::Machine;
use crate::hold;
use crate::lend::{Hands, Lend, Lent};
use crate::link::asks::chemosense::Sought;
use crate::link::asks::joins_back::JoinBack;
use crate::link::asks::senses::Senses;
use crate::link::hyphae::reader::Reader;
use crate::link::membership::Hello;
use crate::link::steers::Replies;
use crate::link::{before, path_read, ways};
use crate::record::Returning;
use crate::run::fed::Feed;
use crate::share::exchange::{Say, carried_beside::sworn, carried_beside::sworn::SwornBy};
use crate::wire::relayed_ended::HoldEnded;
use crate::wire::{Entered, Ran, Reply, Run, Start, StartedOnSaid};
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
        /// another shape is read as no machine's name ([`path_read`]).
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
        /// node said it, where it says so, and beside a stub what the
        /// machine its session lives on said. It is a node's word,
        /// what that node found or what it read the session saying
        /// of itself, which is why it is no part of `body`, whose
        /// own key of that name no end reads. The
        /// end that hears it keeps it beside the presence, whole and
        /// unread, and lets it go at a presence that says none
        /// ([`stuck`]). A word of more than 1024 bytes as it is
        /// written here is kept by no store, which drops it whole
        /// and keeps the presence ([`crate::store::stuck::MOST`]),
        /// so a writer of this frame says none longer. An end older
        /// than this names none and passes over one said.
        ///
        /// [`stuck`]: crate::link::presence::told::stuck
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
        /// The holds on other machines its cell started, said as
        /// they move ([`StartedOnSaid`]).
        #[serde(default, skip_serializing_if = "StartedOnSaid::is_none")]
        started_on: StartedOnSaid,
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
        /// The holds its cell started, as a presence says them.
        #[serde(default, skip_serializing_if = "StartedOnSaid::is_none")]
        started_on: StartedOnSaid,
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
    /// and said by an end as `presence/told/going.rs` tells.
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
    /// A bidding this end's node keeps (`mycelium bid`), as that
    /// node's file lays one out, for the other end's node to keep
    /// beside its own. It is owed only an end whose hello says
    /// `biddings` ([`Hello::biddings`]); an end its node keeps says it.
    Bidding {
        /// The bidding, which the node that takes it reads and
        /// refuses for itself.
        bidding: Value,
    },
    /// An arrangement this end's node keeps, as that node's file lays
    /// one out, for the other end's node to keep beside its own. It
    /// is owed only an end whose hello says `arrangements`
    /// ([`Hello::arrangements`]); an end its node keeps says it.
    Arrangement {
        /// The arrangement, which the node that takes it reads and
        /// refuses for itself.
        #[serde(deserialize_with = "crate::heard::word")]
        arrangement: Value,
    },
    /// How holds that the other end's machine's relayed starts began
    /// on this end's machine ended, as this end's node's book of
    /// starts says them, for the other end's node, which counted the
    /// starts. It is owed only an end whose hello says `ended_here`
    /// ([`Hello::ended_here`]).
    EndedHere {
        /// How each hold ended, 64 at the most.
        ended: Vec<HoldEnded>,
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
        /// Which of the person's surfaces asked it, as this end's
        /// node proved: a word of 32 bytes at the most, of lowercase
        /// letters. Said only of a steer that node checked and
        /// proved a surface of, and believed only as `checked` is.
        /// Anything else said in its place, a longer word among
        /// them, reads as none said; an end built before the word
        /// says none and drops it unread.
        #[serde(
            default,
            deserialize_with = "text_said",
            skip_serializing_if = "Option::is_none"
        )]
        surface: Option<String>,
        /// The machine the steer's session lives on, where that is
        /// another than the other end's: one whose session the
        /// other end's node told this one of by a stub, and passes
        /// the steer on to. Left out of a steer for the other end's
        /// own machine, and said only to an end that says
        /// `steers_on`: one older drops it unread and writes the
        /// steer into an inbox of its own machine. Read whatever
        /// its shape, a null among them, and never as left out: a
        /// word that names no machine the hearing end told a stub
        /// from refuses the steer, and fails no frame.
        #[serde(
            default,
            deserialize_with = "as_said",
            skip_serializing_if = "Option::is_none"
        )]
        on: Option<Value>,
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
    /// other end and its record names that machine as the one that made this one.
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
        /// Whose starts, where a worker asks its maker of a machine's.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        machine: Option<String>,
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
        /// Whether the asking end's node judged that session to
        /// run looser than strictly fenced, so the other end's
        /// node may read it a session it may send. Left out when
        /// not. An end from before the word passes over the key,
        /// and its node reads the session only what it started.
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        looser: bool,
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
    /// The asker of a session's entries has let go of them, so their reader is ended.
    Unentries {
        /// Which ask.
        ask: u64,
    },
    /// Ask the other end's node whether the arrival of a carried
    /// session this end's machine asked it began no session there
    /// ([`crate::wire::Unbegun`]), answered by [`Frame::Started`]:
    /// that none did, or why that can't be said. An end hands it to
    /// its node only where something proved which machine the other end is.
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
    /// Ask the other end's node to regrow a session its machine
    /// keeps the line of ([`crate::wire::RegrowFor`]), answered once
    /// by [`Frame::Started`]: the session regrown, or why none was,
    /// in that node's words. Sent only to an end whose hello says
    /// `regrows` ([`Hello::regrows`]), over the link between the two
    /// machines and by no third. An end hands it to its node only
    /// where something proved which machine the other end is, and
    /// never for a worker of its own machine.
    Regrow {
        /// Which ask, so its answer finds it.
        ask: u64,
        /// The session, by its id or the address it went by.
        session: String,
        /// Who asked this end's node, as that node judged them.
        by: crate::wire::By,
        /// The address of the cell that asked, where that node proved one.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        asker: Option<String>,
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
    /// Ask the other end what each of `sessions` uses on its
    /// machine, by its id, as its node says it of its own holds
    /// ([`crate::wire::Request::UsesOn`], named that machine):
    /// answered by [`Frame::Started`] with
    /// [`crate::wire::Response::Uses`]. It changes nothing there,
    /// and is sent only when a socket's asker asks. An end hands it
    /// to its node as it hands an ask how sessions stand
    /// ([`Frame::Stands`]).
    Uses {
        /// Which ask, so its answer finds it.
        ask: u64,
        /// The sessions asked of, each by its id.
        sessions: Vec<String>,
    },
    /// Ask the other end, where it dialled this link, to join back a
    /// window that waits here ([`JoinBack`]); [`Frame::Started`] answers.
    JoinBack(JoinBack),
    /// Ask the other end of its machine's own sessions, as its node
    /// says them ([`crate::wire::SessionOn`]). Sent only to an end
    /// that said it `sessions`, and answered by [`Frame::Started`]
    /// with [`crate::wire::Response::SessionsOn`].
    Sessions {
        /// Which ask, so its answer finds it.
        ask: u64,
    },
    /// Ask the other end's node to let go the trees a carry left
    /// there ([`crate::wire::SettleAsked`]); [`Frame::Started`] answers.
    Settle {
        /// Which ask, so its answer finds it.
        ask: u64,
        /// The session whose carry left the trees.
        session: String,
        /// The one tree to let go, where the ask names one.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        tree: Option<String>,
    },
    /// Ask the other end's node to lay a pass ahead of a session's
    /// scratch, or to drop the one laid ([`LayAhead`]), answered by
    /// [`Frame::Started`] with what that node said came of it.
    ///
    /// [`LayAhead`]: crate::link::asks::lay_ahead::LayAhead
    LayAhead(crate::link::asks::lay_ahead::LayAhead),
    /// Ask the other end's node to take the scratch a carry left; [`Frame::Started`] answers.
    SettleLanded(crate::link::settle::landed::Landed),
    /// Ask the other end's node for the moves it holds over the last `hours`
    /// ([`crate::moves::asked`]), as only this end's maker does; [`Frame::Started`] answers.
    Moves {
        /// Which ask, so its answer finds it.
        ask: u64,
        /// How many hours back it reads.
        hours: u16,
    },
    /// Ask the other end's node whether a carry would land there
    /// ([`Lands`]), answered by [`Frame::Started`] with what that
    /// node said would refuse it.
    ///
    /// [`Lands`]: crate::link::settle::lands::Lands
    Lands(crate::link::settle::lands::Lands),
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
    /// Have the other end's machine take a signed build ([`crate::take`]).
    Take {
        /// Which ask, so its answer finds it.
        ask: u64,
        /// The machine whose node was asked it by a client of its own,
        /// which the other end takes it from only where its key proved
        /// that machine is this end's, so none handed on over a second link is taken.
        from: String,
        /// Which build it is.
        kind: crate::take::Kind,
        /// Its store path.
        path: PathBuf,
        /// Whether this end's node proved the build by its own health
        /// and passes it on ([`crate::take::passed`]). A machine takes a
        /// build from a machine beside it only where this is said, and only
        /// on top of what proved that machine; an end older than this never says so.
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        passed: bool,
        /// Whether whoever asked it asked for the build to go onward,
        /// from the other end's machine to machines beside it once it
        /// proves it there, and to which ([`crate::take::Onward`]): the
        /// machines named as `to`, never with `onward` beside them, so an
        /// end from before machines were named drops them and reads a take
        /// of the one machine; every machine as `onward` with `to_all`,
        /// which such an end reads as it always read `onward`.
        #[serde(flatten)]
        onward: crate::take::Onward,
    },
    /// Carry a quest's sessions off the other end's machine, as the
    /// person asked on this one; or, said with `asked`, its one session
    /// there to a machine beside it, as a program on this one asks.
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
    /// Run a command on the other end's machine, which takes it where
    /// this end's key proved it, or that end's own dial of a line did.
    Run {
        /// Which ask, so what it says finds it.
        ask: u64,
        /// What to run.
        run: Run,
    },
    /// What a run asked of this end's machine says as it goes, its end last.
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
    /// What a lend asked of this end's machine answers as it comes, its end last.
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
    /// ([`hyphae::reaches_beside`]), or one beside it whose ask names
    /// a hold this machine's book of starts reads as a worker's.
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
    /// place of all this end said before. Said by an end whose node
    /// a viewer's program told what it shows (`shows`), to each
    /// machine a session shown runs on: as its link comes up, an
    /// empty set too, and as the set moves; only to an end whose
    /// hello says `watched_most`. An end takes as many names as its
    /// hello says ([`WATCHED_MOST`]) and drops a longer frame whole,
    /// which is how it is told that more are shown than it takes.
    ///
    /// [`WATCHED_MOST`]: crate::link::presence::told::watched::WATCHED_MOST
    Watched {
        /// The ids of the sessions shown.
        sessions: Vec<String>,
    },
    /// The ids of lines the sending end's machine, a worker, kept
    /// that it heard over another link: its word of what it holds,
    /// which proves nothing of what a line says. Sent to an end
    /// that is no worker to it, [`GOT_MOST`] ids a frame at most
    /// and never none, and only to an end that said it `got`. That
    /// end sends no copy of a line so named ([`End::hear_got`]);
    /// it passes over an id longer than 255 bytes and drops a
    /// frame of more ids whole.
    ///
    /// [`GOT_MOST`]: crate::link::messages::sent::got::GOT_MOST
    /// [`End::hear_got`]: crate::link::End::hear_got
    Got {
        /// The ids of the lines kept.
        ids: Vec<String>,
    },
    /// What the sending end's machine, an agents' machine, wants told of an
    /// outside source the other end's machine reads: the units its own
    /// cells sense there, whole, in place of all it said of that source
    /// before, and the count it has read up to. Sent only to an end
    /// that said it `senses`. Answered by [`Frame::Started`], at once
    /// where something moved after that count and else once something
    /// does, and only where the asking end is a worker of this machine
    /// or a machine its node made, under a name its way in pinned
    /// ([`End::senses_here`]).
    ///
    /// [`End::senses_here`]: crate::link::End::senses_here
    Senses(Senses),
    /// Say which of this end's machine's quests say a need's words,
    /// as a `"Chemosense"` request says it of its node's own
    /// records ([`crate::wire::Chemosense`]). Sent only to an end
    /// that said it `chemosense`. Answered by [`Frame::Started`]
    /// with that node's own answer, and only where the asking end is
    /// a worker of this machine or a machine its node made, for a
    /// session this machine's book of starts reads as one of its own
    /// ([`End::chemosense_here`]): any other is refused before the
    /// node hears of it.
    ///
    /// [`End::chemosense_here`]: crate::link::End::chemosense_here
    Chemosense {
        /// Which ask, so what it answers finds it.
        ask: u64,
        /// The words asked, who asked them and where its session runs.
        #[serde(flatten)]
        sought: Sought,
    },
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
    /// The key the other end's machine, a worker this end's made,
    /// swears its carries by (`asks/sworn.rs`): in no log.
    SwearBy {
        /// The key.
        key: SwornBy,
    },
    /// The lines of carries a worker swore to (`asks/sworn.rs`).
    Sworn {
        /// The lines.
        #[serde(deserialize_with = "sworn::heard")]
        carries: Vec<Value>,
    },
}

mod alone;
pub(in crate::link) use alone::says_its_body_alone;
#[cfg(test)]
mod built;
mod said;
use said::{as_said, text_said};
#[cfg(test)]
mod tests;
