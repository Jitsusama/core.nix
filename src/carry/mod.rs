//! A quest carried to another machine of the realm, as the person takes
//! their work from one laptop to another.
//!
//! The harness does what only it knows how to: each session of the quest
//! here, told to carry (a steer act naming the machine), puts every tree
//! it holds and its own file into the quest's scratch, under
//! `handover/<this machine>/`, writes `<session>.done.json` beside them
//! saying what it put there, and ends. `pi-carry` does the same for what
//! no session runs for. This module puts those in order and says each
//! step as it goes: it tells the sessions, waits until each has carried,
//! carries the rest, shares the quest with its handover, waits until
//! the other machine says it holds each done file where its link
//! serves a shared quest at once, starts each
//! carried session again on the other machine, held, once `pi-carry
//! arrive` has its trees there, marking each started so no later carry
//! starts it again, waits until the sessions here have ended, and then
//! until each runs on the other machine. A step that fails says why
//! and nothing after it runs; what was done stays done, since each
//! step before the answer can be taken again. One that fails at the
//! answer has nothing left to carry, its sessions here ended and each
//! start there marked started, though a session may still come up there.
//!
//! What it does to the world goes through [`Hands`], whose one
//! implementation is the command's, so the order is proved over a fake.
//! Who may order one session's carry other than the person, its
//! orchestrator by the quests' record, is [`ordered`]'s to say. Which of
//! a machine's sessions it carries away to ease itself, while it is over
//! and another has room, is [`ease`]'s to choose, and how its reason
//! quotes what a peer refused with is `refusal`'s to write. What a carried
//! session's cell brings, its ties, is [`cell`]'s to say.

pub mod cell;
pub mod chain;
pub mod ease;
pub mod easing;
pub mod ground;
pub mod kept;
pub mod ordered;
pub(crate) mod refusal;
pub mod secrets;
pub mod settle;
pub mod sleep;
pub mod through;

use std::collections::BTreeSet;
use std::fmt::Write as _;

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

pub use self::ground::Lent;
use crate::link::dial::quoted;
use crate::placement::{Need, Work};
use crate::record::{Session, State};
pub use crate::share::crossing::Uncrossed;
use crate::timings::{Clock, Took, millis};
use crate::wire::{Start, Started, Taking};

/// The program the harness carries with and arrives with.
pub const PI_CARRY: &str = "pi-carry";

/// A step of a carry, in the order they run.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Step {
    /// The quest's sessions here, and the machine it goes to.
    Find,
    /// Each session's work, and the rest, put in the quest's handover.
    Push,
    /// The quest shared with its handover, and each done file held
    /// where it goes, unless that machine is asked each start first.
    Share,
    /// Each carried session started on the other machine.
    Start,
    /// The sessions here ended.
    Close,
    /// Each session started on the other machine seen running there.
    Answer,
}

impl Step {
    /// The step as a line names it.
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Self::Find => "find",
            Self::Push => "push",
            Self::Share => "share",
            Self::Start => "start",
            Self::Close => "close",
            Self::Answer => "answer",
        }
    }
}

/// How a step stands as a line says it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Stood {
    /// Begun.
    Doing,
    /// Done.
    Done,
    /// Nothing to do.
    Skipped,
    /// Failed, and the carry with it.
    Failed,
}

/// Where a carry's failure arose, as the program that failed it
/// says beside its step: on the machine the carry was made from, on
/// the machine it went to, or in that the first placed its start on
/// no machine. It is said in a word of its own
/// ([`WHERE`]), written where the failure is raised and never read
/// back out of what the step said, so whatever acts on it acts on
/// no prose.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Arose {
    /// On the machine the carry was made from.
    Here,
    /// On the machine it went to.
    There,
    /// On no machine: the node the carry was made from placed its
    /// start nowhere, which it answers for the one machine the
    /// carry named and nothing else of its own.
    Unplaced,
}

/// The field that says where a carry's failure arose ([`Arose`]): on
/// a carry's own failed line, and on the line a node keeps of the
/// failure. A line that holds none says nothing of it.
pub const WHERE: &str = "where";

impl Arose {
    /// The word as a line says it.
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Self::Here => "here",
            Self::There => "there",
            Self::Unplaced => "unplaced",
        }
    }

    /// What `line` says of where its failure arose: none where it
    /// says nothing of it, or says a word that is none of them.
    #[must_use]
    pub fn said(line: &Value) -> Option<Self> {
        [Self::Here, Self::There, Self::Unplaced]
            .into_iter()
            .find(|one| line.get(WHERE).and_then(Value::as_str) == Some(one.name()))
    }
}

/// One line a carry says: a step, how it stands, and one plain line.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Line {
    /// The step.
    pub step: Step,
    /// How it stands.
    pub state: Stood,
    /// What happened, in one plain line.
    pub said: String,
    /// How long the step took, in milliseconds, once it is done, skipped
    /// or failed: from the first line that said it was begun.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ms: Option<u64>,
    /// Where the failure arose, on a failed line whose step can tell
    /// ([`Arose`]); left out of every other line.
    #[serde(rename = "where", skip_serializing_if = "Option::is_none")]
    pub arose: Option<Arose>,
}

/// A session started again on the other machine.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Arrived {
    /// Its session's id, as its done file names it.
    #[serde(skip)]
    pub session: String,
    /// The address it went by here.
    pub address: String,
    /// Its held id there.
    pub held: String,
    /// The words that join it from a terminal here.
    pub attach: Vec<String>,
}

/// The last line of a carry that went through.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Carried {
    /// Always `carried`.
    pub step: &'static str,
    /// Always `done`.
    pub state: Stood,
    /// The machine it went to.
    pub machine: String,
    /// Each session started there.
    pub sessions: Vec<Arrived>,
    /// Each session of the quest here passed over, by address, each
    /// staying as it was: the others, where a session carries itself, or
    /// the parked ones an ordered carry passed over, since no quest's
    /// record holds them, so who orchestrates them can't be told.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub skipped: Vec<String>,
    /// Each session this machine's node carries on, by address, which
    /// the node times as it finishes them: every one where it was
    /// `handed`, and otherwise some, where the node carries on only part.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub handed: Vec<String>,
    /// How long this carry took here, all told, in milliseconds.
    pub ms: u64,
    /// How long each step took, in the order they finished.
    pub steps: Vec<Took>,
}

/// Who asks for a carry, which each session told hears it is from.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Asked<'a> {
    /// The person, at their own login.
    Person,
    /// The quest's orchestrator, for the reason it gives.
    Ordered(&'a str),
    /// The session going by the id `session`, for the reason `why`: only
    /// that session goes, the quest's others staying where they run.
    Itself {
        /// The session's id, as its own pi names it.
        session: &'a str,
        /// Why it carries itself.
        why: &'a str,
    },
}

impl Asked<'_> {
    /// The reason it was asked for, where one is given.
    fn why(&self) -> Option<&str> {
        match self {
            Self::Person => None,
            Self::Ordered(why) | Self::Itself { why, .. } => Some(why),
        }
    }
}

/// A carry that went no further than `step`, which said why as it failed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Failed {
    /// The step that failed.
    pub step: Step,
}

/// What a session, or `pi-carry`, says it carried: the session. The
/// harness says more, such as its folder and trees, which `pi-carry` on
/// the other machine reads to say where it arrives.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct Done {
    /// The session's id.
    pub session: String,
    /// What stands for this session's last start on another machine from
    /// here, as the mark that said so, where it ever started: a carry
    /// taken again after its start went unanswered asks under the name
    /// it asked before, and joins that start, where one carried since
    /// asks afresh.
    #[serde(skip)]
    pub started_before: Option<String>,
}

/// A session's refusal of its carry, as it writes it beside where its
/// done file would go: holding a lease, mid-push or mid-rebase, or with
/// background work running.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct Refused {
    /// The session's id.
    pub session: String,
    /// Why, in one plain line.
    pub why: String,
}

/// Who ordered a carry and why, which each session carried arrives as,
/// so none reads as the person's own.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Ordered {
    /// The orchestrator's address, as the node proved it.
    pub by: String,
    /// Why it was ordered, as the orchestrator said.
    pub why: String,
}

/// The word a carry is kept by where the person asked it. No cell goes
/// by it: an address is kept in capitals, and an arrival that names
/// it as its orderer is refused ([`seats_own_arrival`]).
pub const BY_THE_PERSON: &str = "person";

impl Ordered {
    /// The person's own carry, as a room's node carries it on: nobody
    /// ordered it and it has no reason, so it stands by the word such
    /// a carry is kept by ([`BY_THE_PERSON`]).
    #[must_use]
    pub fn by_the_person() -> Self {
        Self {
            by: BY_THE_PERSON.to_owned(),
            why: String::new(),
        }
    }

    /// Whether this stands for the person's own carry
    /// ([`Self::by_the_person`]), whose sessions arrive naming nobody.
    #[must_use]
    pub fn is_the_persons(&self) -> bool {
        self.by == BY_THE_PERSON
    }
}

/// What the node answered of a session it told to carry.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Told {
    /// Who the node proved ordered it, for an `ordered-carry`.
    pub by: Option<String>,
    /// Whether the node carries the rest on itself once the session has
    /// carried and ended, so the command that asked has nothing left to
    /// wait for.
    pub carries_on: bool,
    /// Whether it carries on with it every session its steer named
    /// `with`, so the command has none of them left to carry either.
    pub carries_with: bool,
}

/// Why a carry's starts weren't found taken.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Untaken {
    /// This machine's node would refuse them, as it says.
    Refused(String),
    /// This machine's node couldn't say, as said: one too old to know
    /// the ask, or one that didn't answer.
    Unasked(String),
}

/// What a carry does to the world.
pub trait Hands {
    /// The other machines of the realm this one reaches, by name.
    ///
    /// # Errors
    ///
    /// When the node can't say.
    fn machines(&mut self) -> Result<Vec<String>, String>;
    /// What the machine `to` is: one of the person's own, or a worker
    /// that takes carries or takes none.
    ///
    /// # Errors
    ///
    /// When the node can't say.
    fn lent(&mut self, to: &str) -> Result<Lent, String>;
    /// Every session the node knows of.
    ///
    /// # Errors
    ///
    /// When the node can't say.
    fn sessions(&mut self) -> Result<Vec<Session>, String>;
    /// This boot, which a parked session's owner names the boot it began
    /// in, where the machine says it.
    fn boot(&self) -> Option<String>;
    /// Puts `steer` in the inbox of the session going by `address`, and
    /// answers who the node proved ordered it, for an `ordered-carry`,
    /// and whether it carries the rest on itself.
    ///
    /// # Errors
    ///
    /// When the node refuses it.
    fn steer(&mut self, address: &str, steer: Value) -> Result<Told, String>;
    /// The sessions that refused this carry since it began.
    ///
    /// # Errors
    ///
    /// When a refusal can't be read.
    fn refused(&mut self) -> Result<Vec<Refused>, String>;
    /// What has been carried into the quest's handover from here and not
    /// yet started on another machine.
    ///
    /// A done file there that nothing starts from is left out
    /// ([`Hands::unread`]).
    ///
    /// # Errors
    ///
    /// When the handover can't be read.
    fn done(&mut self) -> Result<Vec<Done>, String>;
    /// The sessions whose done files [`Hands::done`] last found in the
    /// handover and left out, since nothing starts from one as it
    /// stands, each with why: one that can't be read as a carry's, and
    /// one filed as another session's than it says.
    fn unread(&mut self) -> Vec<(String, String)> {
        Vec::new()
    }
    /// Whether `session`'s done file, as [`Hands::done`] finds it in
    /// the handover, was written since this carry began, so it is this
    /// carry's. One an earlier carry left, that carry failed before
    /// anything started and its session back here and told again, is
    /// written afresh by the session, so it is waited on as one not
    /// yet written ([`gathered`]). Until 8 December 2026 any done file
    /// not yet started counted, whenever it was written: a session
    /// started again here after its carry failed, and carried again,
    /// would have been taken as carried at once by the file that
    /// failed carry left, and started where it went from that.
    fn left_since_told(&mut self, session: &str) -> bool {
        let _ = session;
        true
    }
    /// Takes away what an earlier carry that failed left in the
    /// handover for the harness, the word that nothing of a session
    /// started where it went, for each of the sessions `of`, whose
    /// done files this carry holds ([`Hands::hold`]), before it
    /// shares what is there again ([`rest`]).
    fn forget_failed(&mut self, of: &BTreeSet<&str>) {
        let _ = of;
    }
    /// Whether the word that a carry of `session` failed with nothing
    /// started stands in the handover. A carry takes away the words
    /// of what it holds once it holds it ([`Hands::forget_failed`]), so
    /// one standing as it comes to start was left since: by another
    /// carry over the same done file that failed meanwhile, whose
    /// node may be bringing the session back here by that word.
    fn failed_stands(&mut self, session: &str) -> bool {
        let _ = session;
        false
    }
    /// Holds the done file of each of `sessions` in the handover for
    /// this carry alone, until it ends, and answers those it couldn't:
    /// another carry holds each, or this machine's node bringing its
    /// session back. Nothing else keeps two carries from one done
    /// file, since each reads the handover as it gathers: both started
    /// its session, on two machines where they went to two, and a
    /// failed carry's node could start it here beside the other
    /// (council 000005 of 8 December 2026).
    fn hold(&mut self, sessions: &[&str]) -> Vec<String> {
        let _ = sessions;
        Vec::new()
    }
    /// The sessions whose refusals [`Hands::refused`] last found in
    /// the handover and couldn't open or read, each with why: nothing
    /// is known of what such a session meant, so it refuses nothing
    /// and its file is read again at the next look.
    fn refusals_unread(&mut self) -> Vec<(String, String)> {
        Vec::new()
    }
    /// Marks `one` started on the machine `to`, so [`Hands::done`] answers
    /// it no more until it is carried again, and what reads the mark can
    /// tell where it started, and from which done file.
    ///
    /// # Errors
    ///
    /// When the mark can't be made.
    fn started(&mut self, one: &Done, to: &str) -> Result<(), String>;
    /// Every tie the node holds, each record whole as the tie kind
    /// lists it.
    ///
    /// # Errors
    ///
    /// When the node can't say.
    fn ties(&mut self) -> Result<Vec<Value>, String>;
    /// Every cell the node holds, each record whole as the cell kind
    /// lists it, so a session that arrived here under another cell's name
    /// is carried on under that name.
    ///
    /// # Errors
    ///
    /// When the node can't say.
    fn cells(&mut self) -> Result<Vec<Value>, String>;
    /// Every `formed` record the node holds: each tree and files network
    /// formed here, with when it formed.
    ///
    /// # Errors
    ///
    /// When the node can't say.
    fn formed(&mut self) -> Result<Vec<Value>, String>;
    /// Every quest's record the node holds, each whole as the quest kind
    /// lists it, so an ordered carry passes over a parked session none
    /// holds rather than ask the node to tell it, which it would refuse.
    ///
    /// # Errors
    ///
    /// When the node can't say.
    fn quests(&mut self) -> Result<Vec<Value>, String>;
    /// Puts what a carried session's cell brings beside its done file,
    /// whole, for the node it arrives on to keep.
    ///
    /// # Errors
    ///
    /// When it can't be put there.
    fn bring(&mut self, brought: &cell::Brought) -> Result<(), String>;

    /// Takes away each cell in the handover but those of `keeping`, by
    /// session id, whose done file is gone or started: an earlier
    /// carry's. One beside a done file not yet started, as a failed carry
    /// leaves it, stays. Answers the sessions whose cells went.
    ///
    /// # Errors
    ///
    /// When the handover can't be read, or a cell can't be taken away.
    fn forget(&mut self, keeping: &BTreeSet<String>) -> Result<Vec<String>, String>;
    /// Carries what no session carried, with `pi-carry`.
    ///
    /// # Errors
    ///
    /// When it fails, with what it said.
    fn carry_rest(&mut self, quest: &str, to: &str) -> Result<(), String>;
    /// Whether the quest may be shared from here once its sessions have
    /// carried, asked before any is told, since a share refused after
    /// they have ended leaves nothing running here or there.
    ///
    /// # Errors
    ///
    /// When it may not, with why.
    fn shareable(&mut self, quest: &str) -> Result<(), String>;
    /// Marks the done file of each of `done` as one this carry takes
    /// to `to`, before the quest is shared for it: a handover keeps
    /// every carry made through it, and what shares it sends a worker
    /// only what a carry going to that worker, or started on it,
    /// names.
    ///
    /// # Errors
    ///
    /// When a mark can't be made, with why.
    fn going(&mut self, done: &[Done], to: &str) -> Result<(), String>;
    /// Shares the quest, with its handover, for the machine `to`: given
    /// to it alone where it is a worker that takes carries, once no file
    /// in the handover names a secret.
    ///
    /// # Errors
    ///
    /// When it can't be shared, or the handover holds a secret.
    fn share(&mut self, quest: &str, to: &str) -> Result<(), String>;
    /// Starts a program held where `start` says.
    ///
    /// # Errors
    ///
    /// When the node can't start it.
    fn start(&mut self, start: Start) -> Result<Started, String>;
    /// Whether `start` would be placed as [`Hands::start`] places it,
    /// starting nothing, asked before any session is told, since a start
    /// refused after they have ended leaves nothing running here or
    /// there.
    ///
    /// # Errors
    ///
    /// When it wouldn't be, with the refusal its start would answer, or
    /// when this machine's node couldn't say.
    fn takes(&mut self, taking: &Taking) -> Result<(), Untaken>;
    /// Waits a moment before what is waited for is looked at again, and
    /// says whether there is patience left for another look.
    fn wait(&mut self) -> bool;
    /// Gives what is waited for next a patience of its own, whatever the
    /// waits before it spent.
    fn wait_afresh(&mut self);
    /// What of `quest` has yet to reach `to`, as this machine last kept
    /// it, where it can tell: its files `to` hasn't said it holds, and
    /// how far those crossing in pieces were asked for. None where it
    /// can't tell, as before `to` has said anything of the quest.
    fn owed(&mut self, quest: &str, to: &str) -> Option<Uncrossed>;
    /// Waits a moment before what `to` holds of the done files is
    /// looked at again, and says whether the share step's own
    /// patience has more: a wait apart from the carry's
    /// ([`Self::wait`]), which it neither spends nor begins afresh,
    /// so what the sessions here have left to end in, and the
    /// starts there to run in, is what it was.
    fn hold_wait(&mut self) -> bool;
    /// Begins the share step's own patience afresh
    /// ([`Self::hold_wait`]).
    fn hold_afresh(&mut self);
    /// Whether `to`, as these hands found it when they last shared a
    /// quest with it ([`Self::share`]), is asked each start before it
    /// holds a done file: a worker, as this machine is, that no
    /// provider's link reaches, whose end takes a quest's handover
    /// only once it has let an arrival of the carry. Every other
    /// machine's link serves what it was shared at once. It is what
    /// the share read of the two, asked of the node no second time,
    /// so the two never differ; none before any share. It is no
    /// word on who is given a quest, which leaves out the worker
    /// that made this machine where this takes it in.
    fn started_first(&mut self, to: &str) -> bool;
    /// Says that what the last [`Self::share`] gave `to` of `quest`
    /// for this carry, where it gave any, stands from now as a gift
    /// made by hand does: said once the quest is shared and before
    /// any start is asked, since a session started there writes the
    /// quest, and no carry that fails later may take the gift from
    /// under it.
    ///
    /// # Errors
    ///
    /// When it can't be said, or `to` is given the quest to write no
    /// longer, with why as words that follow `but`, so nothing is
    /// started.
    fn gift_stands(&mut self, quest: &str, to: &str) -> Result<(), String>;
    /// Takes back what the last [`Self::share`] gave `to` of `quest`
    /// for this carry, as the share step fails, and answers whether
    /// any was taken: none where `to` was given the quest before
    /// the carry, where a person gave it since, or where the share
    /// gave nothing. What `to` holds already stays there.
    ///
    /// # Errors
    ///
    /// When what the carry gave couldn't be taken back, with why.
    fn gift_back(&mut self, quest: &str, to: &str) -> Result<bool, String>;
    /// The sessions among `done` whose done file `to` hasn't said it
    /// holds as it stands here: none where it holds each, and each
    /// where it has said nothing of the quest.
    ///
    /// # Errors
    ///
    /// When what `to` holds can't be told, as where the quest's
    /// ledger can't be read, with why.
    fn done_owed(&mut self, quest: &str, to: &str, done: &[Done]) -> Result<Vec<String>, String>;
    /// Whether this machine's own part of each of `done` stands: it
    /// read the done file here and its ledger holds the file as
    /// read, so that one the other machine hasn't said it holds
    /// ([`Self::done_owed`]) lacks that machine's word alone. Not
    /// so where that can't be told.
    fn done_stands(&mut self, quest: &str, done: &[Done]) -> bool;
    /// Says `line` as a log line of the process that carries too,
    /// the node's where the node carries, where these hands say any.
    fn note(&mut self, _line: &str) {}
    /// Where the carry reads the time, to say how long each step took.
    fn clock(&self) -> Clock;
    /// Whether whoever carries has stopped, as this machine's node does
    /// as it shuts down, so a wait ended for that rather than for want
    /// of patience.
    fn stopped(&self) -> bool;
}

/// Carries `quest` from `here` to the machine `to`, saying each step to
/// `say` as it goes, and its last line once it has gone through, or
/// `Err` once a step has failed and said why. Ordered, an orchestrator
/// orders it: each session is told with `ordered-carry`, which the node
/// takes only from the session's orchestrator, and each arrives as
/// carried by it for its reason. Asked by a session itself, only that
/// session goes, told with `self-carry`, which the node takes only from
/// that session, and it arrives as carried by itself; the quest's others
/// are passed over and named, and what none of them held stays with them.
///
/// # Errors
///
/// [`Failed`] when a step fails, its line having said why.
pub fn carry(
    hands: &mut impl Hands,
    quest: &str,
    here: &str,
    to: &str,
    asked: Asked,
    say: &mut impl FnMut(&Value),
) -> Result<Carried, Failed> {
    let mut said = Saying::new(say, hands.clock());
    said.line(
        Step::Find,
        Stood::Doing,
        format!("finding {quest}'s sessions here"),
    );
    let Found { sessions, skipped } =
        said.or_failed(Step::Find, find(hands, quest, here, to, asked))?;
    let names: Vec<&str> = sessions.iter().map(|one| one.address.as_str()).collect();
    let mut found = if names.is_empty() {
        format!("no session runs {quest} here; what it left goes as it is")
    } else {
        format!("{} for {quest}, going to {to}", names.join(", "))
    };
    match (asked, skipped.as_slice()) {
        (_, []) => {}
        (Asked::Itself { .. }, [one]) => {
            found = format!("{found}; {one} stays here, as a session carries only itself");
        }
        (Asked::Itself { .. }, many) => {
            found = format!(
                "{found}; {} stay here, as a session carries only itself",
                many.join(", ")
            );
        }
        (Asked::Person | Asked::Ordered(_), _) => {
            found = format!("{found}; {}", passed_over(quest, &skipped));
        }
    }
    said.line(Step::Find, Stood::Done, found);

    said.line(
        Step::Push,
        Stood::Doing,
        "carrying each session's work".to_owned(),
    );
    said.or_failed(Step::Push, bring_cells(hands, &sessions))?;
    let Telling {
        ordered,
        carried_on,
        untold,
    } = said.or_failed(Step::Push, tell(hands, to, asked, &sessions))?;
    if let Some((told, why)) = untold {
        return Err(told_in_part(
            hands,
            (quest, here, to),
            (&sessions[..told], &carried_on),
            ordered.as_ref(),
            (&mut said, &why),
        ));
    }
    // The person's carry too, where a room's node carries its seat's
    // on: the start is then the node's to ask, and where nothing
    // starts there the node runs the seat again where it was.
    if matches!(asked, Asked::Ordered(_) | Asked::Person) && !carried_on.is_empty() {
        return handed_on(
            hands,
            (quest, here, to),
            (&sessions, &carried_on),
            ordered.as_ref(),
            (&mut said, skipped),
        );
    }
    if let Asked::Itself { .. } = asked {
        // Its own session can't end while this runs below it, so the
        // node carries on from here, once it has ended.
        said.line(Step::Push, Stood::Done, handed_said(&names, to, false));
        said.handed = names.iter().map(|&name| name.to_owned()).collect();
        return Ok(said.carried("handed", to, Vec::new(), skipped));
    }
    let whole = skipped.is_empty();
    let arrived = rest(
        hands,
        (quest, here, to),
        (&sessions, whole, false),
        ordered.as_ref(),
        &mut said,
    )?;
    Ok(said.carried("carried", to, arrived, skipped))
}

/// The rest of an ordered carry once the node said it carries on those
/// of `sessions` going by an address in `carried_on`. Where it carries
/// on every one, it finishes the carry whatever becomes of this command,
/// so this waits for none of it, and two never carry one session on at
/// once. The node carries on only the sessions of a quest standing here,
/// the one alone or every one told, so it carries on some but not all
/// only where another came to stand since they were found, or it is too
/// old to carry several: this carries those others on, leaving the
/// quest's own trees to the node.
fn handed_on<F: FnMut(&Value)>(
    hands: &mut impl Hands,
    (quest, here, to): (&str, &str, &str),
    (sessions, carried_on): (&[Session], &BTreeSet<String>),
    ordered: Option<&Ordered>,
    (said, skipped): (&mut Saying<'_, F>, Vec<String>),
) -> Result<Carried, Failed> {
    let (theirs, ours): (Vec<Session>, Vec<Session>) = sessions
        .iter()
        .cloned()
        .partition(|one| carried_on.contains(&one.address));
    let told: Vec<&str> = theirs.iter().map(|one| one.address.as_str()).collect();
    said.handed = theirs.iter().map(|one| one.address.clone()).collect();
    if ours.is_empty() {
        said.line(
            Step::Push,
            Stood::Done,
            handed_said(&told, to, ordered.is_none()),
        );
        return Ok(said.carried("handed", to, Vec::new(), skipped));
    }
    said.line(
        Step::Push,
        Stood::Doing,
        format!(
            "{}: this machine's node carries the rest on",
            told.join(", ")
        ),
    );
    let arrived = rest(
        hands,
        (quest, here, to),
        (&ours, false, true),
        ordered,
        said,
    )?;
    Ok(said.carried("carried", to, arrived, skipped))
}

/// The rest of a carry whose node refused to tell a session once it
/// had told those before it, `told`, the refusal being `untold`,
/// which names the one not told. Those told carry their work and end
/// whatever follows, so they are carried on without it: by this
/// machine's node where it said it carries them on (`carried_on`),
/// and from here otherwise, their own work alone, since the quest's
/// own trees stay with the sessions that stay. The carry fails all
/// the same, as not every session found went, its last line naming
/// the one not told, why, and what became of each told.
///
/// What refused the one may refuse the starts of those told too, as
/// the person's stop of agents' starts does, so for those carried
/// on from here this machine's node is asked again whether they
/// would start on `to` before any of their work is moved
/// ([`Hands::takes`]). Where they wouldn't, or the node can't say,
/// nothing of theirs is shared or started, and the last line says
/// they end with their work in the handover, started nowhere. Of
/// those the node carries on nothing is asked here: they go on by
/// the node whatever it answers.
///
/// The step it fails at says whether a session may run on `to`,
/// since whoever asked the carry reads a failure at the find, the
/// push or the share as nothing started there
/// ([`through::landed_nowhere`]). So it fails at the push only where
/// none told may start there; where the node carries some on, or
/// those carried on from here arrived, it fails at the answer; and
/// where a step of theirs fails, at that step, in that step's words,
/// a line before their push having said which wasn't told, but at
/// the answer where it failed before the start and the node
/// carries others on. Until 10 December 2026 it ended at the
/// refusal, naming the one not told alone, and those told ended
/// with their work in the handover, started nowhere: a stop of
/// agents' starts the person made between two orders of one command
/// did it.
fn told_in_part<F: FnMut(&Value)>(
    hands: &mut impl Hands,
    (quest, here, to): (&str, &str, &str),
    (told, carried_on): (&[Session], &BTreeSet<String>),
    ordered: Option<&Ordered>,
    (said, untold): (&mut Saying<'_, F>, &str),
) -> Failed {
    let (theirs, ours): (Vec<Session>, Vec<Session>) = told
        .iter()
        .cloned()
        .partition(|one| carried_on.contains(&one.address));
    let names = |sessions: &[Session]| {
        let names: Vec<&str> = sessions.iter().map(|one| one.address.as_str()).collect();
        names.join(", ")
    };
    let mut became = Vec::new();
    // Whether any told may start on `to`.
    let mut may_land = !theirs.is_empty();
    if may_land {
        became.push(format!(
            "{}, told before it, this machine's node carries on to {to} without it",
            names(&theirs)
        ));
    }
    let taken =
        (!ours.is_empty()).then(|| takes_still(hands, (quest, here, to), &ours, ordered.is_some()));
    match taken {
        None => {}
        Some(Err(Untaken::Refused(why))) => became.push(format!(
            "{}, told before it, carry their work into the handover and end, started \
             nowhere, since they can't start on {to} now: {why}",
            names(&ours)
        )),
        Some(Err(Untaken::Unasked(why))) => became.push(format!(
            "{}, told before it, carry their work into the handover and end, started \
             nowhere, since this machine's node couldn't say whether {to} would start \
             them: {why}",
            names(&ours)
        )),
        Some(Ok(())) => {
            // What the node carries on is said here too, since this
            // may be the last line that names it.
            let by_node = (became.first())
                .map(|one| format!("{one}; "))
                .unwrap_or_default();
            said.line(
                Step::Push,
                Stood::Doing,
                format!(
                    "{untold}; {by_node}{}, told before it, carry their work and end, so \
                     this carries them on to {to} without it",
                    names(&ours)
                ),
            );
            let went = rest(
                hands,
                (quest, here, to),
                (&ours, false, true),
                ordered,
                said,
            );
            match went {
                Ok(_) => {
                    may_land = true;
                    became.push(format!(
                        "{}, told before it, went on to {to} without it",
                        names(&ours)
                    ));
                }
                Err(failed) if may_land && started_none(failed.step) => became.push(format!(
                    "{}, told before it, weren't carried on, as the line before this says",
                    names(&ours)
                )),
                Err(failed) => return failed,
            }
        }
    }
    let step = if may_land { Step::Answer } else { Step::Push };
    said.line(
        step,
        Stood::Failed,
        format!("{untold}; {}", became.join("; ")),
    );
    Failed { step }
}

/// Whether the arrivals of `told`, their own work alone, would
/// still start on `to`, as this machine's node judges it and as
/// [`find`] asked of every session before any was told: asked
/// again once the node refused to tell one after them, since what
/// refused it may refuse their starts too.
fn takes_still(
    hands: &mut impl Hands,
    (quest, here, to): (&str, &str, &str),
    told: &[Session],
    ordered: bool,
) -> Result<(), Untaken> {
    let starts = told
        .iter()
        .filter_map(session_id)
        .map(|session| Done {
            session: session.to_owned(),
            started_before: None,
        })
        .map(|one| arriving(quest, here, to, &one, None))
        .collect();
    hands.takes(&Taking {
        starts,
        ordered,
        proven: false,
    })
}

/// Whether a carry that failed at `step` started nothing on the
/// machine carried to, as whoever asked it reads the step
/// ([`through::landed_nowhere`]).
fn started_none(step: Step) -> bool {
    matches!(step, Step::Find | Step::Push | Step::Share)
}

/// What a carry says where it hands the rest of a carry to this machine's
/// node, those `told` being the sessions it carries on to `to`: that this
/// command is done but the carry isn't, how to see it land, and who
/// hears where it fails. It sent its reader to the node's log alone,
/// which a session can't read (7 December 2026). The person's own
/// carry (`persons`) was ordered by no cell, so it says what the node
/// does of one that starts nothing there instead of whom it tells.
fn handed_said(told: &[&str], to: &str, persons: bool) -> String {
    let failing = if persons {
        "where nothing starts there, the node runs each again here and asks it to go on"
    } else {
        "where it fails, the node tells whoever ordered it the step and why, as a finding"
    };
    format!(
        "{} told; the carry goes on in this machine's node, not here: once each has \
         carried and ended, the node carries the rest and starts it on {to}. It has \
         landed when `mycelium sessions` shows it on {to}; {failing}, and its log says \
         each step, on lines starting with the session's address and `carried by`",
        told.join(", ")
    )
}

/// The step a carry's `line` says failed, and what it said of it; none
/// where the line says anything else.
#[must_use]
pub fn failed_at(line: &Value) -> Option<(String, String)> {
    let word = |name: &str| line.get(name).and_then(Value::as_str);
    (word("state") == Some("failed")).then(|| {
        (
            word("step").unwrap_or_default().to_owned(),
            word("said").unwrap_or_default().to_owned(),
        )
    })
}

/// Whether a carry this machine's node carried on that failed at
/// `step`, as a line names it ([`failed_at`]), had asked no start on
/// the machine it went to by then: the push and the share come before
/// any start is asked ([`carry_told`]), so nothing of it runs there.
/// At its start step a start was asked whose answer may be lost, and
/// past it something started, so neither says that; where its node
/// proved that no start of it began anywhere, it keeps the step as
/// [`START_UNSENT`], which does.
#[must_use]
pub fn asked_no_start(step: &str) -> bool {
    step == START_UNSENT
        || [Step::Push, Step::Share]
            .iter()
            .any(|before| before.name() == step)
}

/// The step this machine's node keeps a carry it carried on as failed
/// at, in place of `start`, where every start the carry asked began
/// nowhere: this node's own placement answered it nowhere, or the
/// link it went to answered in words that prove nothing began there,
/// and none went to a link that answered otherwise or not at all.
/// Nothing of it runs where it went. The name is older than the
/// second reading and is kept, since the harness believes it letter
/// for letter. Until 9 December 2026 a room
/// stopped after the share had its carry stand failed at `start`, by
/// which a start may have been asked, so its session rested closed
/// here and started nowhere (a reader's read of that day). The word
/// left in the handover says the step by this string, which the
/// harness believes letter for letter.
pub const START_UNSENT: &str = "start-unsent";

/// How the step a carry failed at is said to a cell: the carry's own
/// `start` for [`START_UNSENT`], which is the node's word for its
/// record and for the harness, and any other as it is.
#[must_use]
pub fn step_said(step: &str) -> &str {
    if step == START_UNSENT {
        Step::Start.name()
    } else {
        step
    }
}

/// A failed step's own words, or why a session doesn't run again,
/// escaped and cut as [`ended_said`] cuts them and closed with a full
/// stop where they end in none, so what is said after them starts a
/// sentence of its own. Until 9 December 2026 words that ended in
/// none, as a failed pi-carry's end in a path, ran into the next
/// («it failed Nothing was started on tern», a lead's row of that
/// day), and words that ended in one were given a second. The stop
/// is looked for before any quote or bracket the words close with,
/// so «tern said "no room."» gains none after it (a keeper's row of
/// that day).
fn said_whole(said: &str) -> String {
    let mut said = through::escaped_and_cut_between(said, FAILED_SAID);
    if said.trim().is_empty() {
        return "it said nothing of why.".to_owned();
    }
    let closes = ['"', '\'', ')', ']', '»', '\u{201d}', '\u{2019}'];
    if !said.trim_end_matches(closes).ends_with(['.', '!', '?']) {
        said.push('.');
    }
    said
}

/// What a session is told, as a question so that its turn starts, once
/// it runs again on `here`: the carry of it to `to` failed at `step`,
/// which said `said`, with nothing started there. It is told to go on
/// here, and to carry again only once what the step says is mended,
/// since a carry asked again at once fails the same way; and that no
/// answer is needed, as the node reads none. The step's words are
/// escaped and cut as [`ended_said`] cuts them.
#[must_use]
pub fn back_here_said((quest, here, to): (&str, &str, &str), step: &str, said: &str) -> String {
    format!(
        "Your carry to {to} ({quest}) failed at its {} step, with nothing started on \
         {to}: {} You run again here, on {here}, from your log, so go on with your work \
         here. Carry again only once what that step says is mended, since a carry asked \
         again as things stand fails the same way. No answer is needed, and none is read.",
        step_said(step),
        said_whole(said)
    )
}

/// What follows [`ended_said`]'s words of a carry that failed, for
/// whoever ordered it: of `again`, the sessions that run again on
/// `here`, that they do; of `not`, each that doesn't, with why; and
/// where this machine's node started none because the carry failed at
/// a step by which a start may have been asked on `to` (`asked`),
/// that, and where to look. Nothing where it has nothing to add.
#[must_use]
pub fn failed_here_said(
    (here, to): (&str, &str),
    (again, not): (&[String], &[(String, String)]),
    asked: bool,
) -> String {
    let mut said = String::new();
    if !again.is_empty() {
        let _ = write!(
            said,
            " Nothing was started on {to}, so {} runs again here, on {here}, and was asked \
             to go on.",
            again.join(", ")
        );
    }
    for (address, why) in not {
        let _ = write!(
            said,
            " Nothing was started on {to}, and {address} doesn't run again here, on \
             {here}: {}",
            said_whole(why)
        );
    }
    if asked {
        let _ = write!(
            said,
            " A start may have been asked on {to} by that step, so this machine's node \
             starts nothing again here: `mycelium sessions` shows where each runs."
        );
    }
    said
}

/// The most of a failed step's words whoever ordered its carry is told,
/// in characters, cut from the middle, since a step most often says
/// what it was doing first and the cause last.
const FAILED_SAID: usize = 1000;

/// What whoever ordered the carry of `names`, the sessions of `quest`
/// going to `to`, is told once this machine's node has carried it on
/// and it `ended`: where it went through, how many started there and
/// which were passed over; where it failed, the step and that step's
/// own words, as [`failed_at`] read them, since they are the only place
/// the cause is said. Those words may quote another's, as a refusal's
/// are the session's own from a file any session here may write, and
/// the node says them in its own voice, so they are escaped and cut
/// ([`through::escaped_and_cut_between`]): one line of so much, in
/// which nothing a session wrote reads as the node's.
#[must_use]
pub fn ended_said(
    (quest, names, to): (&str, &str, &str),
    ended: Result<&Carried, Option<&(String, String)>>,
) -> String {
    let carry = format!("The carry of {names} ({quest}) to {to} that you ordered");
    match ended {
        Ok(carried) => {
            let started = plural(carried.sessions.len(), "session");
            let passed = if carried.skipped.is_empty() {
                String::new()
            } else {
                format!(
                    "; passed over, each as it was: {}",
                    carried.skipped.join(", ")
                )
            };
            format!("{carry} went through: {started} started on {to}{passed}.")
        }
        Err(Some((step, said))) => format!(
            "{carry} failed at its {} step, and this machine's node carries it no \
             further: {}",
            step_said(step),
            said_whole(said)
        ),
        Err(None) => format!(
            "{carry} failed, and this machine's node carries it no further; no step \
             said why."
        ),
    }
}

/// What the cell that orchestrates `quest` is told where a carry of
/// `names`, its sessions, to `to`, which `by` ordered and it didn't,
/// `failed` and left one of them closed where it was: the step and
/// that step's own words, escaped and cut as [`ended_said`] cuts
/// them. A session that asked its own carry, and one its node carried
/// to ease the machine, has nobody else that reads why it rests: the
/// first is told at an address it no longer reads, the second's
/// orderer is no address at all.
#[must_use]
pub fn orchestrator_said(
    (quest, names, to): (&str, &str, &str),
    by: &str,
    failed: Option<&(String, String)>,
) -> String {
    let carry =
        format!("The carry of {names} ({quest}, which you orchestrate) to {to}, ordered by {by},");
    no_further(&carry, failed)
}

/// What the cell that started `names`, sessions of `quest`, is told
/// where their carry to `to`, which `by` ordered and it didn't,
/// `failed` and left them closed where they were: that it hears as
/// the cell that started them, which says no more of whose they are
/// than that, then the step and that step's own words, escaped and
/// cut as [`ended_said`] cuts them. A cell that orchestrates a quest
/// from another machine is in no record of the carrying node's, and
/// is most often the cell that started the quest's sessions.
#[must_use]
pub fn starter_said(
    (quest, names, to): (&str, &str, &str),
    by: &str,
    failed: Option<&(String, String)>,
) -> String {
    let carry = format!(
        "You are told this as the cell that started {names}, whose carry ({quest}) to {to}, \
         ordered by {by},"
    );
    no_further(&carry, failed)
}

/// That what `carry` opens by naming `failed`, at the step and with
/// the step's own words where one said why, escaped and cut as
/// [`ended_said`] cuts them, and that the node carries it no further.
fn no_further(carry: &str, failed: Option<&(String, String)>) -> String {
    match failed {
        Some((step, said)) => format!(
            "{carry} failed at its {} step, and this machine's node carries it no \
             further: {}",
            step_said(step),
            said_whole(said)
        ),
        None => format!(
            "{carry} failed, and this machine's node carries it no further; no step \
             said why."
        ),
    }
}

/// Carries on a carry a session asked of itself, once it was told, as
/// this machine's node does, since the session can't end while the
/// command that asked runs below it: waits for `session` to carry, then
/// carries the rest where it is `whole`, the quest's only session here,
/// shares, starts it on `to` as carried by `ordered`, waits for it to
/// end here, and then for it to run on `to`. Only its own work starts
/// there, and the quest's where it was whole, never what an earlier
/// carry left. An orchestrator's carry of several of a quest's sessions,
/// told in a row, is carried on as one, `sessions` holding each. The
/// person's own carry of a room's seat, which that room's node carries
/// on ([`Ordered::is_the_persons`]), starts it naming nobody, as the
/// person's carry does from a command: the room it goes to lets that
/// arrival by what the machine that made it told of the carry.
///
/// # Errors
///
/// [`Failed`] when a step fails, its line having said why.
pub fn carry_told(
    hands: &mut impl Hands,
    (quest, here, to): (&str, &str, &str),
    (sessions, whole): (&[Session], bool),
    ordered: &Ordered,
    say: &mut impl FnMut(&Value),
) -> Result<Carried, Failed> {
    let mut said = Saying::new(say, hands.clock());
    let ordered = (!ordered.is_the_persons()).then_some(ordered);
    let arrived = rest(
        hands,
        (quest, here, to),
        (sessions, whole, true),
        ordered,
        &mut said,
    )?;
    Ok(said.carried("carried", to, arrived, Vec::new()))
}

/// What a push that is done says it carried into the handover. The
/// quest's own work is no session: counted as one, a hub alone read
/// "2 sessions carried" (7 December 2026).
fn pushed_said(quest: &str, done: &[Done]) -> String {
    let its_own = done.iter().filter(|one| one.session == quest).count();
    let count = plural(done.len() - its_own, "session");
    let rest = if its_own == 0 {
        ""
    } else {
        ", and the quest's own work,"
    };
    format!("{count}{rest} carried into the handover")
}

/// A carry's steps once its `sessions` were told: waits until each has
/// carried, carries the rest where `whole`, shares, waits until `to`
/// holds each done file where its link serves what it was shared at
/// once ([`shared_there`]), starts each on `to`, waits until they have
/// ended here, and then until each started runs on `to`. Where `own`,
/// only the told sessions' work starts, and the quest's where `whole`.
fn rest<F: FnMut(&Value)>(
    hands: &mut impl Hands,
    (quest, here, to): (&str, &str, &str),
    (sessions, whole, own): (&[Session], bool, bool),
    ordered: Option<&Ordered>,
    said: &mut Saying<'_, F>,
) -> Result<Vec<Arrived>, Failed> {
    let gathering = gathered(
        hands,
        (quest, here, to),
        (sessions, whole),
        &mut |waiting| {
            said.line(Step::Push, Stood::Doing, waiting);
        },
    );
    let mut done = said.or_failed(Step::Push, gathering)?;
    if own {
        let told: BTreeSet<&str> = sessions.iter().filter_map(session_id).collect();
        done.retain(|one| told.contains(one.session.as_str()) || (whole && one.session == quest));
        if done.is_empty() {
            said.or_failed(
                Step::Push,
                Err::<(), _>(format!("nothing of {quest} was carried into the handover")),
            )?;
        }
    }
    let holding = held_alone(hands, (quest, whole), &done, sessions);
    let done = said.or_failed(Step::Push, holding)?;
    // A done file at rest here from a carry that failed is started
    // from as it stands, so the word that failure left for it goes
    // first: nothing may say nothing started once this carry starts
    // it. Only the words of what it holds go, once it holds them:
    // another's still says what is so, and whoever holds that done
    // file, this machine's node bringing its session back among
    // them, may be starting it by that word this minute.
    let held: BTreeSet<&str> = done.iter().map(|one| one.session.as_str()).collect();
    hands.forget_failed(&held);
    said.line(Step::Push, Stood::Done, pushed_said(quest, &done));

    let first = shared_there(hands, (quest, to), (&done, sessions), said)?;

    said.line(
        Step::Start,
        Stood::Doing,
        format!("starting each session on {to}"),
    );
    let arrived = said.or_failed(
        Step::Start,
        start_each(hands, quest, here, to, &done, sessions, ordered),
    )?;
    let count = plural(arrived.len(), "session");
    said.line(
        Step::Start,
        Stood::Done,
        format!("{count} started on {to}, held"),
    );

    said.line(
        Step::Close,
        Stood::Doing,
        "waiting for the sessions here to end".to_owned(),
    );
    said.or_failed(Step::Close, closed(hands, here, sessions))?;
    if sessions.is_empty() {
        said.line(
            Step::Close,
            Stood::Skipped,
            "no session ran here".to_owned(),
        );
    } else {
        said.line(
            Step::Close,
            Stood::Done,
            "the sessions here have ended".to_owned(),
        );
    }

    said.line(
        Step::Answer,
        Stood::Doing,
        format!("waiting for each session started on {to} to run there"),
    );
    // A close that waited out a long turn leaves the starts there no
    // less to do, so they get a wait of their own.
    hands.wait_afresh();
    let watched = first.then_some((done.as_slice(), sessions));
    let answering = answered(hands, (quest, to), (&arrived, watched), &mut |waiting| {
        said.line(Step::Answer, Stood::Doing, waiting);
    });
    let parks = said.or_failed(Step::Answer, answering)?;
    if arrived.is_empty() {
        said.line(
            Step::Answer,
            Stood::Skipped,
            "no session started there".to_owned(),
        );
    } else {
        let running = plural(arrived.len() - parks, "session");
        said.line(
            Step::Answer,
            Stood::Done,
            if parks == 0 {
                format!("{running} running on {to}")
            } else {
                format!("{running} running on {to}, {parks} parked there")
            },
        );
    }
    Ok(arrived)
}

/// What of `done`, gathered, this carry holds for itself alone until
/// it ends ([`Hands::hold`]), as the handover holds each once held.
/// One another carry holds is left to that carry. The rest are read
/// again, since a look made before the hold says nothing of a start
/// made since: one started from meanwhile is left too, and one
/// written afresh is carried as written. That look is the carry's
/// last, so what it lost is judged as the gather's was
/// ([`none_lost`]).
///
/// # Errors
///
/// Where another holds the done file of a session this carry told,
/// which ended here for it, a carry or this machine's node as it
/// brings that session back, or `quest`'s own where the carry is
/// `whole`, which names the trees no session held, so the carry
/// can't go on without it; where the handover can't be read again or
/// that look left out one this carry counts on; and where nothing is
/// left.
fn held_alone(
    hands: &mut impl Hands,
    (quest, whole): (&str, bool),
    done: &[Done],
    sessions: &[Session],
) -> Result<Vec<Done>, String> {
    let gathered: Vec<&str> = done.iter().map(|one| one.session.as_str()).collect();
    let elsewhere = hands.hold(&gathered);
    let told = sessions.iter().find(|session| {
        session_id(session).is_some_and(|id| elsewhere.iter().any(|one| one == id))
    });
    if let Some(session) = told {
        return Err(format!(
            "{}'s done file is held by another carry, which starts it where it goes or \
             fails saying so, or by this machine's node as it brings that session back \
             here, so this carry goes no further",
            session.address
        ));
    }
    if whole && elsewhere.iter().any(|one| one == quest) {
        return Err(format!(
            "{quest}'s own done file, which names the trees no session held, is held by \
             another carry, so this carry goes no further rather than be said whole \
             without them"
        ));
    }
    let held: Vec<Done> = hands
        .done()?
        .into_iter()
        .filter(|one| gathered.contains(&one.session.as_str()) && !elsewhere.contains(&one.session))
        .collect();
    none_lost(hands, (quest, whole), sessions)?;
    if held.is_empty() {
        return Err(format!(
            "nothing of {quest} was here to carry that no other carry holds or has started"
        ));
    }
    Ok(held)
}

/// The words a person takes a carried session up here again by, once
/// its carry left it in the handover, it has ended here and nothing
/// started it. They are the harness's, which reads
/// `PI_CARRIED_OPEN_HERE` as it opens a session and starts no
/// arrival again by itself (its pull #3033, as KP0L6A's 262fc126 of
/// 8 December 2026 gives them): nothing here reads the harness, and
/// no test ties these words to it.
const BACK_HERE: &str = "`PI_CARRIED_OPEN_HERE=ID pi --session ID`";

/// Each done file a carry starts from, and the sessions it told.
type Watched<'a> = (&'a [Done], &'a [Session]);

/// Shares `quest` with its handover for the machine `to`, and answers
/// whether `to` is asked each start first ([`Hands::started_first`]). Where
/// it isn't, its link serves what it was shared at once, so this
/// waits, with a patience of its own ([`Hands::hold_wait`]) that
/// begins afresh while the quest is seen to cross, until `to` says
/// it holds the done file of each of `done` as it stands here, and
/// fails the step where it never does: a start was asked the moment
/// the quest was shared, whatever had crossed, so where the link
/// never served the handover each session had ended here and its
/// arrival waited on files that never came (KP0L6A's 262fc126, 8
/// December 2026). What the failure gives the person: nothing was
/// started there, each session's work is in the handover here, and
/// how to take up here again one that has ended. The wait is no part
/// of the carry's own: the sessions here have as long to end after
/// it as before it, and the starts there as long to run. A machine
/// asked each start first is so asked as before, and what it never
/// came to hold is said after ([`unheld`]). What this carry itself
/// gave `to` of the quest is taken back where the wait fails
/// ([`gift_said`]), and stands from the moment the step is done
/// ([`Hands::gift_stands`]), before any start is asked: a failed
/// carry left `to` given the quest to write until a person took it
/// back by hand, and a carry made by software has nobody to
/// (KP0L6A's abb0a17b, 8 December 2026). Before the quest is shared
/// each done file is marked as going to `to` ([`Hands::going`]),
/// and the step fails where one can't be: a worker is sent a
/// carry's files only where the carry is marked as going to it, so
/// a carry to one that went on unmarked would wait for files never
/// sent.
fn shared_there<F: FnMut(&Value)>(
    hands: &mut impl Hands,
    (quest, to): (&str, &str),
    (done, sessions): (&[Done], &[Session]),
    said: &mut Saying<'_, F>,
) -> Result<bool, Failed> {
    said.line(
        Step::Share,
        Stood::Doing,
        format!("sharing {quest} with its handover"),
    );
    let going = hands.going(done, to).map_err(|why| {
        format!(
            "this carry shares nothing of {quest} with {to}, since no mark could be made \
             that this carry goes there ({why}), and a worker is sent a carry's files \
             only where the carry is marked as going to it; each session waits in the \
             handover here, so carry again once one can be"
        )
    });
    said.or_failed(Step::Share, going)?;
    said.or_failed(Step::Share, hands.share(quest, to))?;
    let first = hands.started_first(to);
    if !first {
        let holding = held_there(hands, (quest, to), (done, sessions), &mut |waiting| {
            said.line(Step::Share, Stood::Doing, waiting);
        });
        // The one failure of a share that is the other machine's:
        // it never came to hold what was shared with it.
        if let Err(unheld) = holding {
            said.line_arisen(Step::Share, Stood::Failed, unheld.why, unheld.arose);
            return Err(Failed { step: Step::Share });
        }
    }
    if let Err(why) = hands.gift_stands(quest, to) {
        // A gift that can't be said to stand is taken back as one
        // whose wait failed is, and said so, rather than left with
        // nothing started under it.
        let gift = gift_said(hands, quest, to);
        let unsaid = format!(
            "{quest} is shared with {to}, but {why}, so no session was started there; \
             each waits in the handover here{gift}. Carry again, which gives {to} the \
             quest to write again and goes on from what it holds by then"
        );
        said.or_failed(Step::Share, Err::<(), _>(unsaid))?;
    }
    said.line(
        Step::Share,
        Stood::Done,
        format!("{quest} is shared, its handover with it"),
    );
    Ok(first)
}

/// How often a carry that waits for done files to be held says so
/// again, with how long it has waited: the wait may last half an
/// hour, and one line followed by nothing reads as a carry that
/// hung.
const STILL_EVERY: std::time::Duration = std::time::Duration::from_secs(60);

/// What a share step that fails says of the gift this carry made
/// `to` of `quest`, taking it back ([`Hands::gift_back`]): that it
/// is taken back, or, where it couldn't be, that it stands and how
/// a person takes it back. Nothing where the carry gave none, so a
/// gift that stood before it, or one a person made since, is left
/// and unsaid. Led by `, and `, to follow where the sessions wait.
fn gift_said(hands: &mut impl Hands, quest: &str, to: &str) -> String {
    match hands.gift_back(quest, to) {
        Ok(true) => {
            format!(", and {quest} is taken back from {to}, which this carry gave it to write")
        }
        Ok(false) => String::new(),
        Err(why) => format!(
            ", and {quest} stays given to {to} to write, as this carry gave it, since it \
             couldn't be taken back ({why}); `mycelium unshare {quest} --from {to}` takes \
             it back"
        ),
    }
}

/// Waits until `to` says it holds the done file of each of `done` as
/// it stands here, saying to `waiting` which it waits for, and again
/// each [`STILL_EVERY`] with how long it has; a
/// look that can't tell what `to` holds is waited on as one that
/// found each owed, and said as what it was where the wait ends on
/// it. The wait is the share step's own ([`Hands::hold_wait`]), and
/// begins afresh where fewer are owed than at any look before, or
/// the quest is seen to cross as a wait for its starts sees it
/// ([`Crossed::look`]), so a large quest's handover isn't given up
/// on while its files still arrive there.
///
/// Where the wait ends with `to` having said of none that it holds
/// it, the failure arose there ([`Arose::There`]): a machine that
/// takes no handover is that machine's to mend. Where this
/// machine's node stopped, or what `to` holds couldn't be told, it
/// says nothing of where.
fn held_there(
    hands: &mut impl Hands,
    (quest, to): (&str, &str),
    (done, sessions): (&[Done], &[Session]),
    waiting: &mut impl FnMut(String),
) -> Result<(), Unheld> {
    let each = || done.iter().map(|one| one.session.clone()).collect();
    let mut fewest: Option<usize> = None;
    let mut crossed = Crossed::default();
    let mut now = hands.clock();
    let began = now();
    let mut said_at = began;
    loop {
        let (owed, untold): (Vec<String>, _) = match hands.done_owed(quest, to, done) {
            Ok(owed) => (owed, None),
            Err(why) => (each(), Some(why)),
        };
        if owed.is_empty() {
            return Ok(());
        }
        let names = named(&owed, quest, sessions);
        let (moved, _) = crossed.look(hands.owed(quest, to));
        if fewest.is_none() {
            waiting(format!(
                "waiting for {to} to say it holds the done file of {names}"
            ));
        } else if now().duration_since(said_at) >= STILL_EVERY {
            said_at = now();
            waiting(format!(
                "still waiting for {to} to say it holds the done file of {names}, {} s",
                said_at.duration_since(began).as_secs()
            ));
        }
        if moved || fewest.is_none_or(|fewest| owed.len() < fewest) {
            hands.hold_afresh();
            fewest = Some(owed.len());
        }
        if !hands.hold_wait() {
            let ids = of_sessions(done.iter().map(|one| &one.session), sessions);
            // Nothing here has seen a session end, so the way back
            // is said of one that has.
            let back = if ids.is_empty() {
                String::new()
            } else {
                format!(
                    ", or take up here again a session that has ended here, with \
                     {BACK_HERE}, by its id: {ids}"
                )
            };
            let (why, arose) = match untold {
                _ if hands.stopped() => (
                    format!(
                        "this machine's node stopped before {to} said it holds the done \
                         file of {names} as it stands here"
                    ),
                    None,
                ),
                Some(why) => (
                    format!("whether {to} holds the done file of {names} can't be told ({why})"),
                    None,
                ),
                None => (
                    format!("{to} hasn't said it holds the done file of {names} as it stands here"),
                    // A done file is owed too where this machine
                    // read nothing of it, or its own ledger has yet
                    // to look at it as it stands, whatever `to`
                    // holds: that is no failure of the other's.
                    Some(if hands.done_stands(quest, done) {
                        Arose::There
                    } else {
                        Arose::Here
                    }),
                ),
            };
            // A carry made again shares again, which is what lets a
            // machine asked to carry back take the files once more:
            // the machine that asked stops taking them as this fails.
            let again = if hands.stopped() {
                " once this machine's node is back".to_owned()
            } else {
                format!(", which goes on from what {to} holds by then")
            };
            let why = format!(
                "{why}, so no session was started there; each waits in the handover \
                 here{}{}. Carry again{again}{back}",
                crossed.ended_said(quest, to),
                gift_said(hands, quest, to)
            );
            return Err(Unheld { why, arose });
        }
    }
}

/// Why [`held_there`]'s wait ended with a done file not held, and
/// where that arose, where it can be told.
struct Unheld {
    /// What the share step says failed it.
    why: String,
    /// Where it arose.
    arose: Option<Arose>,
}

/// The session among `sessions` whose own id is `id`.
fn of_id<'a>(sessions: &'a [Session], id: &str) -> Option<&'a Session> {
    sessions.iter().find(|one| session_id(one) == Some(id))
}

/// The done files of `ids` as a line names them: each by the address
/// its session among `sessions` goes by, or its id where none there
/// has it, and the quest's own done file as the quest's own work.
fn named(ids: &[String], quest: &str, sessions: &[Session]) -> String {
    let name = |id: &String| {
        if id == quest {
            "the quest's own work".to_owned()
        } else {
            of_id(sessions, id).map_or_else(|| id.clone(), |one| one.address.clone())
        }
    };
    ids.iter().map(name).collect::<Vec<_>>().join(", ")
}

/// Those of `ids` that one of `sessions` goes by, as a line lists
/// them: the sessions this carry told, which a person can take up
/// again, and not the quest's own work or that of a session that
/// ended before it.
fn of_sessions<'a>(ids: impl Iterator<Item = &'a String>, sessions: &[Session]) -> String {
    let told = ids.filter(|id| of_id(sessions, id).is_some());
    told.map(String::as_str).collect::<Vec<_>>().join(", ")
}

/// What is said, in the carry's line and as a log line too, of the
/// done files among `done` that `to`, asked each start first, hasn't
/// said it holds as a wait for its starts ends, for the starts
/// still `silent` alone: which, that an arrival there may have
/// nothing whole to begin from, and how a person takes up here
/// again one of `sessions`, which this carry told, once it has
/// ended here. What `to` holds is the ledger's word as last kept,
/// which a start seen to run there has outrun, so one that runs is
/// offered no way back, which would run it on two machines; and of
/// the rest it is no proof, so it is said as what may be. The
/// quest's own work is no session's and its start is never seen to
/// run, so its done file is named wherever it is owed. Where
/// what `to` holds can't be told, that is said, with why. Nothing
/// where it holds each. Led by `; `, to follow why the wait failed.
fn unheld(
    hands: &mut impl Hands,
    (quest, to): (&str, &str),
    watched: Option<Watched<'_>>,
    silent: &[&Arrived],
) -> String {
    let Some((done, sessions)) = watched else {
        return String::new();
    };
    let still = |id: &String| id == quest || silent.iter().any(|one| one.session == *id);
    let each = || done.iter().map(|one| one.session.clone()).collect();
    let (owed, untold): (Vec<String>, _) = match hands.done_owed(quest, to, done) {
        Ok(owed) => (owed, None),
        Err(why) => (each(), Some(why)),
    };
    let owed: Vec<String> = owed.into_iter().filter(still).collect();
    if owed.is_empty() {
        return String::new();
    }
    let names = named(&owed, quest, sessions);
    let ids = of_sessions(owed.iter(), sessions);
    let back = if ids.is_empty() {
        String::new()
    } else {
        format!(
            "; should it never run, take up here again a session that has ended here, \
             with {BACK_HERE}, by its id: {ids}"
        )
    };
    let why = match untold {
        Some(why) => format!("whether {to} holds the done file of {names} can't be told ({why})"),
        None => format!("{to} hasn't said it holds the done file of {names} as it stands here"),
    };
    let said = format!("{why}, so its arrival there may have nothing whole to begin from{back}");
    hands.note(&said);
    format!("; {said}")
}

/// Waits until each of `arrived` runs on `to`, as the node there says
/// it: its own session, busy or idle there. A start that landed only
/// holds the arrival, which may still fail before pi takes the session
/// up, so until then the session runs nowhere. Those that never run
/// are named, each with where to see why: its start, joined by words
/// quoted for a shell, then escaped for the log as the far node chose
/// them, while it may still be held, and the node log there, which
/// alone says once the hold went, as it does with a pi that ended there
/// or an arrival that exited. One with no record there at all may still
/// be arriving, its trees slower than the wait, as nothing here tells a
/// held start that lives from one that went, so it is said to be maybe
/// arriving, with how to look again, though the carry still fails, as
/// it can't say the session runs. One seen running on any
/// look has run there, so a link to `to` that drops between looks, which
/// reads each of its sessions out of reach, doesn't fail it after; one
/// out of reach and never seen running is named as one whose running
/// can't be told, not as one that ended. One parked there under the
/// hold its start made has run there too, though another machine's link
/// lists it as ended, since only a pi that took the session up parks it,
/// and that hold keeps it to wake; a park under any other hold, or none,
/// is left from before and says nothing of this start, so it is said as
/// one with no record there, maybe still arriving. A look that
/// fails, as at a node too busy to answer, is one more wait, judged by
/// the last look that read, and said in the end where the last look
/// failed. A wait cut short as this machine's node stops says only that,
/// as nothing follows from it of the starts. With nothing started there,
/// there is nothing to look for. Once each has run, it answers how many
/// of them were parked there, never seen running.
///
/// A start there runs once its work has reached it, so the wait is for
/// nothing only while nothing of `quest` moves toward `to`: it begins
/// again whenever a look finds it moved ([`Crossed`]), saying to
/// `waiting` what has yet to cross, and one that fails says what still
/// had. A hub's carry failed here after five minutes with its session's
/// work still crossing (7 December 2026). It begins again only while a
/// start may still come up: once every start not seen to run has a pi
/// that ended there ([`died`]), nothing that crosses is waited for, and
/// the wait it has left runs out. The same carry's pi ended as it
/// arrived and was waited on for the four hours its quest kept moving.
///
/// Where `to` was asked each start first, `watched` is each done
/// file the carry started from with the sessions it told, and a wait
/// that fails, or that this machine's node stopping cuts short, says
/// which of those files `to` never said it holds, of the starts
/// still silent ([`unheld`]).
fn answered(
    hands: &mut impl Hands,
    (quest, to): (&str, &str),
    (arrived, watched): (&[Arrived], Option<Watched<'_>>),
    waiting: &mut impl FnMut(String),
) -> Result<usize, String> {
    if arrived.is_empty() {
        return Ok(0);
    }
    let mut running: BTreeSet<&str> = BTreeSet::new();
    let mut parks: BTreeSet<&str> = BTreeSet::new();
    let mut there: Vec<Session> = Vec::new();
    let mut crossed = Crossed::default();
    loop {
        let unread = match hands.sessions() {
            Ok(looked) => {
                there = looked;
                None
            }
            Err(error) => Some(error),
        };
        for one in arrived {
            let Some(there) = record_there(&there, to, one) else {
                continue;
            };
            if runs(there) {
                running.insert(one.session.as_str());
            } else if parked(there, None) && there.held.as_deref() == Some(one.held.as_str()) {
                parks.insert(one.session.as_str());
            }
        }
        let silent: Vec<&Arrived> = arrived
            .iter()
            .filter(|one| {
                !running.contains(one.session.as_str()) && !parks.contains(one.session.as_str())
            })
            .collect();
        if silent.is_empty() {
            return Ok(parks.difference(&running).count());
        }
        let (moved, say) = crossed.look(hands.owed(quest, to));
        // A start whose pi has ended there waits for nothing that crosses.
        let awaited = silent
            .iter()
            .any(|one| !died(one, record_there(&there, to, one)));
        if moved && awaited {
            hands.wait_afresh();
        }
        // Nor is it said to be waited for, where no start waits.
        if let Some(owed) = crossed.last.filter(|_| say && awaited) {
            waiting(format!(
                "{} still to reach {to}, which a session started there may wait for",
                owed_said(quest, owed)
            ));
        }
        if !hands.wait() {
            if hands.stopped() {
                let addresses: Vec<&str> = silent.iter().map(|one| one.address.as_str()).collect();
                let unheld = unheld(hands, (quest, to), watched, &silent);
                return Err(format!(
                    "{} started on {to}, but this machine's node stopped before it could see \
                     them run, so look with `mycelium sessions` once it is back{unheld}",
                    addresses.join(", ")
                ));
            }
            let each: Vec<String> = silent
                .iter()
                .map(|one| never_ran(one, record_there(&there, to, one), to))
                .collect();
            let unread = unread
                .map(|error| format!("; the last look at what runs failed: {error}"))
                .unwrap_or_default();
            let owed = crossed.ended_said(quest, to);
            let unheld = unheld(hands, (quest, to), watched, &silent);
            return Err(format!(
                "{}{unread}{owed}{unheld}; a carry asked again carries only the quest's \
                 trees and won't say whether they run, so look with `mycelium sessions`",
                each.join("; ")
            ));
        }
    }
}

/// The record on `to`, among `there`, of the session `one` started as.
fn record_there<'a>(there: &'a [Session], to: &str, one: &Arrived) -> Option<&'a Session> {
    there
        .iter()
        .find(|session| session.machine == to && session_id(session) == Some(one.session.as_str()))
}

/// Whether `one`'s pi has ended where it started, its record there
/// being `there`: ended, not parked, under the hold its start made. A
/// park, or an end under another hold, is left from an earlier stay and
/// says nothing of this start.
fn died(one: &Arrived, there: Option<&Session>) -> bool {
    there.is_some_and(|there| {
        !parked(there, None)
            && there.state == State::Ended
            && there.held.as_deref() == Some(one.held.as_str())
    })
}

/// What is said of `one`, started on `to` and never seen to run there
/// within its wait, its record there being `there`: where to see why.
fn never_ran(one: &Arrived, there: Option<&Session>, to: &str) -> String {
    let attach: Vec<String> = one
        .attach
        .iter()
        .map(|word| crate::declared::controls_escaped(&quoted(word)))
        .collect();
    // A park here is under another hold than this start's, or it would
    // have run, so it says nothing of this start; nor does an end under
    // another hold, a pi of an earlier stay there.
    let ended = died(one, there);
    let there = there.filter(|there| !parked(there, None));
    match there.map(|there| there.state) {
        Some(State::Ended) if ended => format!(
            "{} started on {to} but its pi there has ended, its start with it, so {to}'s \
             node log says why",
            one.address
        ),
        Some(State::Unreachable) => format!(
            "{} started on {to}, but {to} is out of reach, so whether it runs there can't \
             be told; once {to} is back, join its start with `{}` to see, or, once it has \
             gone, read {to}'s node log",
            one.address,
            attach.join(" ")
        ),
        _ => format!(
            "{} started on {to} but isn't running there yet, and may still be arriving, as \
             its trees can take longer than this wait, so look again with `mycelium \
             sessions`; join its start with `{}` to see how it goes, or, once it has gone, \
             read {to}'s node log",
            one.address,
            attach.join(" ")
        ),
    }
}

/// How many looks pass, at the least, between two lines saying what of
/// a quest has yet to cross: half a minute of them, as the node looks.
const OWED_SAID_EVERY: usize = 15;

/// What a wait for starts to run has seen of their quest still crossing
/// to them, look by look.
#[derive(Default)]
struct Crossed {
    /// What the last look found owed, where it found any.
    last: Option<Uncrossed>,
    /// The fewest files any look found owed.
    fewest: Option<usize>,
    /// How many looks since what is owed was last said.
    looks: usize,
    /// Whether it moved since what is owed was last said.
    unsaid: bool,
    /// Whether any look found it moved.
    moved: bool,
}

impl Crossed {
    /// Takes what a look found `owed`, answering whether the quest moved
    /// since the look before, and whether to say now what is owed. It
    /// moved where fewer files are owed than at any look before, or
    /// where as many are as at the last and those in pieces were asked
    /// for further; a count that only rose or fell back says nothing,
    /// so files changing here and never crossing hold no wait open.
    /// Each is real movement, of which a quest at rest has only so
    /// much, a file asked from its start over and over beginning again
    /// only so often; one whose files keep changing and crossing is
    /// bounded by the hands' own longest wait.
    /// What is owed is said at its first sight, and then once it has
    /// moved, no more often than every [`OWED_SAID_EVERY`] looks.
    fn look(&mut self, owed: Option<Uncrossed>) -> (bool, bool) {
        let Some(owed) = owed.filter(|owed| owed.files > 0) else {
            self.last = None;
            return (false, false);
        };
        let first = self.fewest.is_none();
        let fewer = self.fewest.is_none_or(|fewest| owed.files < fewest);
        let further = self
            .last
            .is_some_and(|last| last.files == owed.files && owed.asked > last.asked);
        if fewer {
            self.fewest = Some(owed.files);
        }
        self.last = Some(owed);
        let moved = !first && (fewer || further);
        self.unsaid |= moved;
        self.moved |= moved;
        self.looks += 1;
        let say = first || (self.unsaid && self.looks >= OWED_SAID_EVERY);
        if say {
            self.looks = 0;
            self.unsaid = false;
        }
        (moved, say)
    }

    /// What a wait that ended with starts yet to run says of `quest`
    /// still owed `to` at its last look, to follow why it failed:
    /// nothing where nothing was. A wait that saw it move ended for
    /// nothing moving since, at the longest a carry waits, or with
    /// every start left a pi that ended there, which waits for nothing.
    fn ended_said(&self, quest: &str, to: &str) -> String {
        let Some(owed) = self.last else {
            return String::new();
        };
        let moved = if self.moved {
            "which was seen to move during the wait but not to arrive"
        } else {
            "none of it seen to move for the whole of it"
        };
        format!(
            "; {} still to reach {to} as the wait ended, {moved}, which `mycelium share \
             {quest} --to {to} --wait` waits for",
            owed_said(quest, owed)
        )
    }
}

/// What of `quest` is `owed` another machine, as a line says it: at
/// most, since a file never sent a worker for its size is counted.
fn owed_said(quest: &str, owed: Uncrossed) -> String {
    let size = if owed.bytes < 1_000_000 {
        format!("{} kB", owed.bytes.div_ceil(1000))
    } else {
        format!(
            "{}.{} MB",
            owed.bytes / 1_000_000,
            owed.bytes % 1_000_000 / 100_000
        )
    };
    format!(
        "at most {} of {quest}, {size} in all,",
        plural(owed.files, "file")
    )
}

/// What a carry's sessions were, once found: those it carries, and the
/// addresses of the parked ones it passed over.
struct Found {
    sessions: Vec<Session>,
    skipped: Vec<String>,
}

/// The parked sessions `skipped` passed over, and why, as said.
fn passed_over(quest: &str, skipped: &[String]) -> String {
    format!(
        "{} parked where {quest}'s record alone doesn't hold {}, so who orchestrates {} can't \
         be told, and {} here",
        skipped.join(", "),
        if skipped.len() == 1 { "it" } else { "them" },
        if skipped.len() == 1 { "it" } else { "them" },
        if skipped.len() == 1 {
            "it stays"
        } else {
            "they stay"
        },
    )
}

/// Where a carry says its lines, timing each step from the first line
/// that says it was begun to the one that says it finished, or, where no
/// line said it was begun, from when the step before it finished, or the
/// carry began, so every step that finishes or fails says how long.
struct Saying<'a, F> {
    say: &'a mut F,
    clock: Clock,
    /// When the carry began here.
    began: std::time::Instant,
    /// When the last step finished, or the carry began.
    last: std::time::Instant,
    /// Each step begun and not yet finished, with when it began.
    open: Vec<(Step, std::time::Instant)>,
    /// Each session handed to this machine's node to carry on, by address.
    handed: Vec<String>,
    /// How long each finished step took, in the order they finished.
    took: Vec<Took>,
}

impl<'a, F: FnMut(&Value)> Saying<'a, F> {
    /// Saying to `say`, reading the time from `clock`.
    fn new(say: &'a mut F, mut clock: Clock) -> Self {
        let began = clock();
        Self {
            say,
            clock,
            began,
            last: began,
            open: Vec::new(),
            handed: Vec::new(),
            took: Vec::new(),
        }
    }

    /// Says how `step` stands, with how long it took once it finished.
    fn line(&mut self, step: Step, state: Stood, said: String) {
        self.line_arisen(step, state, said, None);
    }

    /// As [`Self::line`], saying besides where a failure `arose`,
    /// where the step that failed can tell.
    fn line_arisen(&mut self, step: Step, state: Stood, said: String, arose: Option<Arose>) {
        let now = (self.clock)();
        let opened = self.open.iter().position(|(open, _)| *open == step);
        let ms = match (state, opened) {
            (Stood::Doing, None) => {
                self.open.push((step, now));
                None
            }
            (Stood::Doing, Some(_)) => None,
            (Stood::Done | Stood::Skipped | Stood::Failed, opened) => {
                let since = opened.map_or(self.last, |at| self.open.remove(at).1);
                self.last = now;
                let ms = millis(now.saturating_duration_since(since));
                self.took.push(Took {
                    step: step.name().to_owned(),
                    ms,
                });
                Some(ms)
            }
        };
        (self.say)(&json!(Line {
            step,
            state,
            said,
            ms,
            arose
        }));
    }

    /// The last line of a carry that went through as `step` says, to
    /// `to`, with each session started there and those `skipped`, and how
    /// long it and each of its steps took.
    fn carried(
        &mut self,
        step: &'static str,
        to: &str,
        sessions: Vec<Arrived>,
        skipped: Vec<String>,
    ) -> Carried {
        let now = (self.clock)();
        Carried {
            step,
            state: Stood::Done,
            machine: to.to_owned(),
            sessions,
            skipped,
            handed: self.handed.clone(),
            ms: millis(now.saturating_duration_since(self.began)),
            steps: self.took.clone(),
        }
    }

    /// What `done` answered, or, once it has failed, its step said failed
    /// with why, so the carry goes no further.
    fn or_failed<T>(&mut self, step: Step, done: Result<T, String>) -> Result<T, Failed> {
        done.map_err(|why| {
            self.line(step, Stood::Failed, why);
            Failed { step }
        })
    }
}

/// Starts each session `done` names again on `to`, by the address it went
/// by here, or its id where no session here named it, marking each started
/// as it goes, so neither a later carry nor this one taken again after a
/// failure starts it twice. The quest's own
/// done file, holding the trees no session held, arrives there too, but
/// no session starts for it, so it isn't among those answered. Each
/// arrives as `ordered` says, where an orchestrator ordered it. The
/// sessions told to carry start first, then the quest's own, as the
/// find asked of them, and only then those it couldn't ask of: a
/// session that had ended, or one an earlier carry left. One refused or
/// unanswered doesn't stop the rest, since each told has ended here;
/// those it names fail the step once every one was asked.
fn start_each(
    hands: &mut impl Hands,
    quest: &str,
    here: &str,
    to: &str,
    done: &[Done],
    sessions: &[Session],
    ordered: Option<&Ordered>,
) -> Result<Vec<Arrived>, String> {
    let told: BTreeSet<&str> = sessions.iter().filter_map(session_id).collect();
    let mut done: Vec<&Done> = done.iter().collect();
    done.sort_by_key(|one| {
        if told.contains(one.session.as_str()) {
            0
        } else if one.session == quest {
            1
        } else {
            2
        }
    });
    // Each is asked whatever the ones before it answered, since a session
    // told has ended here, and one whose start went unanswered may still
    // land there: asked again, under its name, it joins that start.
    let mut arrived = Vec::new();
    let mut failed = Vec::new();
    // Started there, but left marked here as not yet started.
    let mut unmarked = Vec::new();
    for one in done {
        let address = sessions
            .iter()
            .find(|session| session_id(session) == Some(one.session.as_str()))
            .map_or_else(|| one.session.clone(), |session| session.address.clone());
        // Nothing keeps two carries from one done file. Where the
        // other failed since this one gathered, its node said nothing
        // started and may run the session here again by that word,
        // so this one starts none (council 000005 of 8 December 2026).
        if hands.failed_stands(&one.session) {
            failed.push(format!(
                "{address} isn't started on {to}: a carry of it that failed since this one \
                 gathered left word that nothing of it started, so it may run here again"
            ));
            continue;
        }
        let started = match hands.start(arriving(quest, here, to, one, ordered)) {
            Ok(started) => started,
            Err(why) => {
                failed.push(format!("{address} didn't start on {to}: {why}"));
                continue;
            }
        };
        // Started, it arrived whatever its mark says, and only a later
        // carry, which would start it again, needs telling.
        if let Err(why) = hands.started(one, to) {
            unmarked.push(format!(
                "{address} started on {to}, but its done file here couldn't be marked \
                 started, so move it out of the handover before carrying again: {why}"
            ));
        }
        if one.session != quest {
            arrived.push(Arrived {
                session: one.session.clone(),
                address,
                held: started.held,
                attach: started.attach,
            });
        }
    }
    if failed.is_empty() && unmarked.is_empty() {
        return Ok(arrived);
    }
    let mut why = failed
        .iter()
        .chain(&unmarked)
        .cloned()
        .collect::<Vec<_>>()
        .join("; ");
    if !arrived.is_empty() {
        let went: Vec<&str> = arrived.iter().map(|one| one.address.as_str()).collect();
        // Writing to a string can't fail.
        let _ = write!(why, "; {} started there", went.join(", "));
    }
    if !failed.is_empty() {
        why.push_str("; what didn't start stays in the handover, for the person's carry to start");
    }
    Err(why)
}

/// The quest's sessions on `here` that can carry their own work: those
/// running, and those parked this boot, which wake for it; or why the
/// carry can't go to `to`. A carry ordered for a reason needs one at
/// least, since only the node's taking a session's steer proves who may
/// order it, and a reason that says something. An orchestrator's carry
/// passes over a parked session no quest's record holds, naming it,
/// since the node would refuse to tell it and so stop the carry over a
/// session asleep: one running stays, so its refusal is said. A
/// session's carry of itself goes with that session alone, which must
/// run the quest here, and answers the others' addresses as passed over.
fn find(
    hands: &mut impl Hands,
    quest: &str,
    here: &str,
    to: &str,
    asked: Asked,
) -> Result<Found, String> {
    let why = asked.why();
    let ordered = why.is_some();
    if why.is_some_and(|why| why.trim().is_empty()) {
        return Err("an ordered carry says why, and a blank reason says nothing".to_owned());
    }
    if to == here {
        return Err(stays(hands, quest, here));
    }
    let machines = hands.machines()?;
    if !machines.iter().any(|machine| machine == to) {
        return Err(format!(
            "{to} isn't a machine of the realm in reach; those are {}",
            if machines.is_empty() {
                "none".to_owned()
            } else {
                machines.join(", ")
            }
        ));
    }
    if hands.lent(to)? == Lent::TakesNone {
        return Err(ground::takes_none(to));
    }
    hands.shareable(quest)?;
    let boot = hands.boot();
    let sessions: Vec<Session> = hands
        .sessions()?
        .into_iter()
        .filter(|session| session.machine == here && session.quest.as_deref() == Some(quest))
        .filter(|session| runs(session) || parked(session, boot.as_deref()))
        .collect();
    let (sessions, skipped): (Vec<Session>, Vec<Session>) = match asked {
        Asked::Itself { session, .. } => {
            let (own, others): (Vec<Session>, Vec<Session>) = sessions
                .into_iter()
                .partition(|one| session_id(one) == Some(session));
            if own.is_empty() {
                return Err(format!(
                    "session {session} doesn't run {quest} here, so it can't carry itself"
                ));
            }
            (own, others)
        }
        Asked::Ordered(_) if !sessions.is_empty() => {
            let quests = hands.quests().map_err(|why| {
                format!(
                    "which quest's record holds each of {quest}'s sessions can't be told: {why}"
                )
            })?;
            sessions.into_iter().partition(|session| {
                runs(session) || ordered::held_only_by(easing::id(session), quest, &quests)
            })
        }
        Asked::Person | Asked::Ordered(_) => (sessions, Vec::new()),
    };
    let skipped: Vec<String> = skipped.into_iter().map(|one| one.address).collect();
    if ordered && sessions.is_empty() {
        let mut why = format!(
            "no session runs {quest} here, so the node can't prove who orchestrates it: \
             only the person carries what it left"
        );
        if !skipped.is_empty() {
            why = format!("{why} ({})", passed_over(quest, &skipped));
        }
        return Err(why);
    }
    // Each session's arrival and the quest's own trees', as the carry
    // would start them, the quest's own only where every session goes;
    // an ordered carry's order is proved only as it is taken, so the node
    // is told it is ordered.
    let starts = sessions
        .iter()
        .filter_map(session_id)
        .chain(skipped.is_empty().then_some(quest))
        .map(|session| Done {
            session: session.to_owned(),
            started_before: None,
        })
        .map(|one| arriving(quest, here, to, &one, None))
        .collect();
    hands
        .takes(&Taking {
            starts,
            ordered,
            proven: false,
        })
        .map_err(|untaken| match untaken {
            Untaken::Refused(why) => format!("{quest}'s sessions can't start on {to} now: {why}"),
            Untaken::Unasked(why) => format!(
                "{quest} isn't carried, since this machine's node couldn't say whether {to} \
                 would start its sessions: {why}"
            ),
        })?;
    Ok(Found { sessions, skipped })
}

/// Tells each session to carry its work to `to`, as the person, its
/// orchestrator or itself, as `asked` says, and answers who ordered it,
/// as the node proved, and the sessions the node carries on. An ordered
/// carry of several names the others `with` the last it tells, so the
/// node may carry them all on at once, as it does a quest's only one:
/// this command may then end before they have, as a timeout ends it,
/// without leaving the quest carried into the handover and started
/// nowhere. A node too old to read `with` carries none of them on.
/// Where the node refuses to tell the first, nothing was told and
/// that is the error; where it refuses one after, no more are told
/// and the answer says how many were and the refusal
/// ([`Telling::untold`]), since those told leave whatever follows.
fn tell(
    hands: &mut impl Hands,
    to: &str,
    asked: Asked,
    sessions: &[Session],
) -> Result<Telling, String> {
    let steer = match asked {
        Asked::Person => json!({"act": "carry", "to": to, "from": "person"}),
        Asked::Ordered(why) => json!({"act": ordered::ACT, "to": to, "why": why}),
        Asked::Itself { why, .. } => json!({"act": ordered::ITSELF, "to": to, "why": why}),
    };
    let why = asked.why();
    let together = matches!(asked, Asked::Ordered(_)) && sessions.len() > 1;
    let mut by: Option<String> = None;
    let mut carried_on = BTreeSet::new();
    let mut untold = None;
    for (told_before, session) in sessions.iter().enumerate() {
        let mut steer = steer.clone();
        if together && told_before == sessions.len() - 1 {
            let with: Vec<&str> = sessions[..told_before]
                .iter()
                .map(|one| one.address.as_str())
                .collect();
            steer["with"] = json!(with);
        }
        let told = match hands.steer(&session.address, steer) {
            Ok(told) => told,
            Err(why) => {
                let why = format!("{} wasn't told: {why}", session.address);
                if told_before == 0 {
                    return Err(why);
                }
                untold = Some((told_before, why));
                break;
            }
        };
        if told.carries_on {
            carried_on.insert(session.address.clone());
        }
        if told.carries_on && told.carries_with {
            carried_on.extend(sessions.iter().map(|one| one.address.clone()));
        }
        if why.is_none() {
            continue;
        }
        let proved = told.by.ok_or_else(|| {
            format!(
                "the node didn't say who ordered {}'s carry, so it can't arrive as theirs",
                session.address
            )
        })?;
        if let Some(first) = by.as_ref().filter(|first| **first != proved) {
            return Err(format!(
                "the node proved {first} ordered one session's carry and {proved} {}'s, so \
                 none arrives as either's",
                session.address
            ));
        }
        by = Some(proved);
    }
    let ordered = by.zip(why).map(|(by, why)| Ordered {
        by,
        why: why.to_owned(),
    });
    Ok(Telling {
        ordered,
        carried_on,
        untold,
    })
}

/// What [`tell`] told.
struct Telling {
    /// Who ordered the carry, as the node proved, and why.
    ordered: Option<Ordered>,
    /// The sessions told that the node carries on, by address.
    carried_on: BTreeSet<String>,
    /// Where the node refused to tell a session after the first: how
    /// many it told before that one, and the refusal, naming it.
    untold: Option<(usize, String)>,
}

/// Waits until each of `sessions`, told, has carried its work, then,
/// where `whole`, carries what none of them held, and answers everything
/// carried. A session that refuses stops it at once.
fn gathered(
    hands: &mut impl Hands,
    (quest, here, to): (&str, &str, &str),
    (sessions, whole): (&[Session], bool),
    say_waiting: &mut impl FnMut(String),
) -> Result<Vec<Done>, String> {
    let waiting: BTreeSet<&str> = sessions.iter().filter_map(session_id).collect();
    let mut said_left: Option<Vec<&str>> = None;
    loop {
        let refused = hands.refused()?;
        let refusal = sessions.iter().find_map(|session| {
            let id = session_id(session)?;
            let refusal = refused.iter().find(|one| one.session == id)?;
            Some((session, refusal))
        });
        if let Some((session, refusal)) = refusal {
            let failed = format!("{} refused its carry: {}", session.address, refusal.why);
            // Only the refusers' cells go: another told may still be
            // carrying, its done file not written yet.
            let keeping: BTreeSet<String> = sessions
                .iter()
                .filter_map(session_id)
                .filter(|id| !refused.iter().any(|one| one.session == *id))
                .map(str::to_owned)
                .collect();
            return Err(match hands.forget(&keeping) {
                Ok(_) => failed,
                Err(why) => format!("{failed}; a refuser's cell wasn't taken away: {why}"),
            });
        }
        let done = hands.done()?;
        let carried: BTreeSet<&str> = done.iter().map(|one| one.session.as_str()).collect();
        let left: Vec<&str> = waiting
            .iter()
            .copied()
            .filter(|id| !carried.contains(id) || !hands.left_since_told(id))
            .collect();
        if left.is_empty() {
            break;
        }
        // Said once, and again as each arrives, so whoever watches a
        // carry sees what it waits on and where to look for it.
        if said_left.as_ref() != Some(&left) {
            say_waiting(waiting_on(sessions, &left, (quest, here)));
            said_left = Some(left.clone());
        }
        if !hands.wait() {
            return Err(not_in_time(hands, sessions, &left));
        }
    }
    // What none of them held stays with the sessions that stay.
    if whole {
        hands.carry_rest(quest, to)?;
    }
    let done = hands.done()?;
    none_lost(hands, (quest, whole), sessions)?;
    if done.is_empty() {
        return Err(format!(
            "nothing of {quest} was here to carry that hadn't started already"
        ));
    }
    Ok(done)
}

/// What a carry whose patience ended says of `sessions`, told, whose
/// ids are still `left`: that each didn't carry in time, and of one
/// whose done file is in the handover but starts nothing as it stands
/// ([`Hands::unread`]), why. Such a file is waited on as one not yet
/// written, since one left by an earlier carry is written afresh by
/// the session told, so only a carry that waited it out fails for it.
/// And of one whose refusal the last look couldn't read
/// ([`Hands::refusals_unread`]), that and why: it may have refused,
/// and until the change after 7 December 2026's a carry that waited
/// such a file out said only that its session was late. It says
/// what is known and no more: something stands at the refusal's
/// name, and whether its session refused isn't known. Until the
/// change after that one it said the session `left a refusal nobody
/// could read`, which nothing had shown, ahead of a reason that said
/// it couldn't be read again.
fn not_in_time(hands: &mut impl Hands, sessions: &[Session], left: &[&str]) -> String {
    let unread = hands.unread();
    let refusals = hands.refusals_unread();
    let late: Vec<(&Session, &str)> = sessions
        .iter()
        .filter_map(|one| Some((one, session_id(one)?)))
        .filter(|(_, id)| left.contains(id))
        .collect();
    let names: Vec<&str> = late.iter().map(|(one, _)| one.address.as_str()).collect();
    let whys: String = late
        .iter()
        .filter_map(|(one, id)| {
            let (_, why) = unread.iter().find(|(filed, _)| filed == id)?;
            Some(format!(
                "; {} left a done file nothing starts from, since {why}",
                one.address
            ))
        })
        .chain(late.iter().filter_map(|(one, id)| {
            let (_, why) = refusals.iter().find(|(filed, _)| filed == id)?;
            Some(format!(
                "; whether {} refused isn't known: something stands at its refusal's \
                 name, and {why}",
                one.address
            ))
        }))
        .collect();
    format!("{} didn't carry its work in time{whys}", names.join(", "))
}

/// Fails where the carry's last look at the handover, taken once
/// `pi-carry` had run, left out a done file this carry counts on,
/// since nothing starts from it as it stands ([`Hands::unread`]): that
/// of one of `sessions`, each told and found carried while it was
/// waited on, or, where the carry is `whole`, `quest`'s own, which
/// names the trees no session held. Passed over unsaid, a session
/// would be ended here and started nowhere, or those trees left
/// behind, with the carry said whole. Every such file is named. One
/// of `sessions` whose done file that look neither read nor left out
/// so is in the handover no longer or was marked started by another
/// carry, and fails nothing here. A person's carry taken again tells
/// no session that has ended here, so it passes that one's done file
/// over as any other's; whole again, it judges `quest`'s own again,
/// and stops so while that starts nothing. The failure says both. A
/// carry an orchestrator or a session orders is refused when taken
/// again once no session runs `quest` here ([`find`]).
fn none_lost(
    hands: &mut impl Hands,
    (quest, whole): (&str, bool),
    sessions: &[Session],
) -> Result<(), String> {
    let unread = hands.unread();
    let why_of = |id: &str| {
        let left_out = unread.iter().find(|(filed, _)| filed == id);
        left_out.map(|(_, why)| why)
    };
    let mut lost: Vec<String> = sessions
        .iter()
        .filter_map(|one| Some((one, why_of(session_id(one)?)?)))
        .map(|(one, why)| {
            format!(
                "{} carried its work, but nothing starts from its done file now, since {why}",
                one.address
            )
        })
        .collect();
    if let Some(why) = why_of(quest).filter(|_| whole) {
        lost.push(format!(
            "{quest}'s own done file, which names the trees no session held, starts \
             nothing, since {why}"
        ));
    }
    if lost.is_empty() {
        return Ok(());
    }
    Err(format!(
        "{}: the carry stops rather than be said whole without them, and what else \
         was carried waits in the handover; a person's carry taken again goes on \
         without a session that has ended here, and stops so again while the quest's \
         own done file starts nothing",
        lost.join("; ")
    ))
}

/// What a carry says it waits on: each of `sessions` whose id is `left`,
/// by its address and id, and the done file it writes in `quest`'s
/// handover from `here` once it has carried.
fn waiting_on(sessions: &[Session], left: &[&str], (quest, here): (&str, &str)) -> String {
    let each: Vec<String> = sessions
        .iter()
        .filter_map(|one| Some((one.address.as_str(), session_id(one)?)))
        .filter(|(_, id)| left.contains(id))
        .map(|(address, id)| format!("{address} (handover/{here}/{id}{})", through::DONE))
        .collect();
    format!(
        "waiting for {} to carry into {quest}'s handover",
        each.join(", ")
    )
}

/// Puts in the handover what each session to be carried brings of its
/// cell, where its done file will be, before any session is told to
/// carry, having taken away every cell an earlier carry left beside a
/// done file gone or started: so a cell beside a done file not started is
/// the newest carry's for that session, and what fails here stops the carry while every
/// session still runs here. A carry taken again brings them afresh.
/// Answers the ids of the sessions whose cells it brought.
fn bring_cells(hands: &mut impl Hands, sessions: &[Session]) -> Result<BTreeSet<String>, String> {
    let carried: Vec<(&str, &Session)> = sessions
        .iter()
        .filter_map(|session| Some((session_id(session)?, session)))
        .collect();
    let keeping: BTreeSet<String> = carried.iter().map(|(id, _)| (*id).to_owned()).collect();
    hands
        .forget(&keeping)
        .map_err(|why| format!("an earlier carry's cells weren't taken away: {why}"))?;
    if carried.is_empty() {
        return Ok(BTreeSet::new());
    }
    let ties = hands
        .ties()
        .map_err(|why| format!("the node didn't say its ties: {why}"))?;
    let cells = hands
        .cells()
        .map_err(|why| format!("the node didn't say its cells: {why}"))?;
    let in_a_network = carried
        .iter()
        .any(|(_, session)| !crate::networks::formed_networks(&session.presence).is_empty());
    let formed = if in_a_network {
        hands
            .formed()
            .map_err(|why| format!("the node didn't say which networks formed: {why}"))?
    } else {
        Vec::new()
    };
    for (id, session) in &carried {
        let name = cell_named(&cells, &session.id).unwrap_or(&session.address);
        let brought = cell::Brought {
            formed: cell::formed_of(&session.presence, &formed),
            ..cell::brought(id, name, &ties)
        };
        hands.bring(&brought).map_err(|why| {
            format!(
                "{}'s cell wasn't put beside its work: {why}",
                session.address
            )
        })?;
    }
    Ok(keeping)
}

/// The name of the cell `cells` hold for the session `id`: the cell it
/// arrived as, where it arrived here, else its own address.
fn cell_named<'cells>(cells: &'cells [Value], id: &str) -> Option<&'cells str> {
    cells
        .iter()
        .find(|cell| cell["id"].as_str() == Some(id))
        .and_then(|cell| cell["name"].as_str())
        .filter(|name| !name.is_empty())
}

/// Waits until none of `sessions` runs on `here` any more.
fn closed(hands: &mut impl Hands, here: &str, sessions: &[Session]) -> Result<(), String> {
    let carried: BTreeSet<&str> = sessions.iter().map(|one| one.id.as_str()).collect();
    loop {
        let running: Vec<String> = hands
            .sessions()?
            .into_iter()
            .filter(|one| one.machine == here && carried.contains(one.id.as_str()) && runs(one))
            .map(|one| one.address)
            .collect();
        if running.is_empty() {
            return Ok(());
        }
        if !hands.wait() {
            return Err(format!(
                "{} carried but still runs here; close it from its window",
                running.join(", ")
            ));
        }
    }
}

/// The start of `one` again on `to`: in its home there, where `pi-carry
/// arrive` waits for its handover, fetches its trees and puts its file
/// in place, and only then pi takes it up in the folder `pi-carry where`
/// says it arrived in. The quest's own done file names no session, so
/// its arrival ends with its trees in place. Its words go to the shell
/// apart from the script, so none is read as the shell's. Pi is told
/// first to carry on, as a reopened session is, since one taken up again
/// with no first prompt sits idle until a message wakes it. One an
/// orchestrator ordered arrives as carried by it, for its reason, so it
/// never reads as the person's own.
pub(crate) fn arriving(
    quest: &str,
    from: &str,
    to: &str,
    one: &Done,
    ordered: Option<&Ordered>,
) -> Start {
    let script = arrival_script(one.session == quest, ordered.is_some());
    let told = carry_on(from);
    let mut command = [
        "sh",
        "-c",
        &script,
        PI_CARRY,
        quest,
        from,
        &one.session,
        &told,
    ]
    .map(str::to_owned)
    .to_vec();
    if let Some(ordered) = ordered {
        command.extend([ordered.by.clone(), ordered.why.clone()]);
    }
    Start {
        title: None,
        owner: None,
        work: Work {
            needs: vec![Need::Machine(to.to_owned())],
            prefers: Vec::new(),
            tolerates: Vec::new(),
            may_wait: false,
            lasts: None,
            fence: None,
        },
        folder: None,
        strict: false,
        command,
        may_cost: false,
        carries: false,
        none_joined: false.into(),
        once: Some(arrival_name(quest, to, one)),
        zone: None,
        made_by: None,
        asked: None,
        starter: None,
    }
}

/// The script a session's start on its new machine runs, as [`arriving`]
/// says: the quest's `own` trees' arriving alone, or a session's taken up
/// after; one an orchestrator `ordered` saying who and why.
fn arrival_script(own: bool, ordered: bool) -> String {
    let arrive = if ordered {
        // Each joined to its value, so a reason opening with a dash
        // isn't read as an option of pi-carry's.
        r#"pi-carry arrive "$1" --from "$2" --session "$3" --by="$5" --why="$6""#
    } else {
        r#"pi-carry arrive "$1" --from "$2" --session "$3""#
    };
    // The harness alone knows which trees came and where a quest's
    // scratch is, so it says the folder: the session's own where a tree
    // it brought holds it, else its quest's scratch, never a folder of
    // the person's that no tree brought. That folder is entered as it
    // stands, never made here. A session taken up again loads its quest
    // only when told, as the shell's starts tell it, so pi is told which.
    // It starts in the fence it ran in, as its done file says it, since
    // the node's own environment names none: a move never loosens a
    // session. Where the node started it in a fence of its own, the
    // tighter of the two holds, so a done file never loosens the fence
    // the node placed it in. One whose fence can't be told, as from a
    // harness that can't say it, doesn't start, rather than start
    // looser; one whose done file names none, from an older harness,
    // starts as the node started it.
    if own {
        arrive.to_owned()
    } else {
        [
            arrive,
            r#" || exit; folder=$(pi-carry where "$1" --from "$2" --session "$3") || exit; "#,
            r#"fence=$(pi-carry fence "$1" --from "$2" --session "$3") || exit; "#,
            r#"case "${PI_SANDBOX-}" in strict) ;; "#,
            r#"fence) if [ "$fence" = strict ]; then export PI_SANDBOX=strict; fi ;; "#,
            r#"*) if [ -n "$fence" ]; then export PI_SANDBOX="$fence"; fi ;; esac; "#,
            r#"cd "$folder" && QUEST_WORKFLOW_AUTOLOAD_ID="$1" exec pi --session "$3" -- "$4""#,
        ]
        .concat()
    }
}

/// The name `one`'s start on `to` is asked under: the same for a carry
/// taken again before it started, so the node answers that start where
/// it landed unanswered, and another once it has started, so a later
/// carry starts it again. Its hash is blake3's, the same from every
/// build, so a carry taken again after an update names the same start.
fn arrival_name(quest: &str, to: &str, one: &Done) -> String {
    let mut hasher = blake3::Hasher::new();
    for part in [quest, to, &one.session] {
        hasher.update(&part.len().to_le_bytes());
        hasher.update(part.as_bytes());
    }
    if let Some(before) = &one.started_before {
        hasher.update(b"started");
        hasher.update(before.as_bytes());
    }
    format!("carry-{}", &hasher.finalize().to_hex()[..16])
}

/// A session's arrival, as a start's command says it: the quest it was
/// carried in, the machine it left, as its done file's folder is named,
/// and its session.
#[derive(Debug, PartialEq, Eq)]
pub(crate) struct Arrives<'a> {
    /// The quest it was carried in.
    pub(crate) quest: &'a str,
    /// The machine it left.
    pub(crate) from: &'a str,
    /// The session that arrives.
    pub(crate) session: &'a str,
}

/// The arrival `command` starts, when it has the shape [`arriving`]
/// gives a carried session's start, or none: none for a quest's own
/// trees, since no session arrives with them.
pub(crate) fn arrives(command: &[String]) -> Option<Arrives<'_>> {
    let [sh, c, script, name, quest, from, session, ..] = command else {
        return None;
    };
    let shaped = sh == "sh"
        && c == "-c"
        && name == PI_CARRY
        && script.starts_with(r#"pi-carry arrive "$1" --from "$2" --session "$3""#)
        && script.contains("exec pi --session \"$3\"");
    (shaped && session != quest).then_some(Arrives {
        quest,
        from,
        session,
    })
}

/// A session's arrival an orchestrator ordered, as a start's command
/// says it, with who it says ordered it and why.
#[derive(Debug, PartialEq, Eq)]
pub(crate) struct OrderedArrival<'a> {
    /// The arrival itself.
    pub(crate) arrives: Arrives<'a>,
    /// The orchestrator it says carried it, by its address.
    pub(crate) by: &'a str,
    /// Why it says it was carried.
    pub(crate) why: &'a str,
}

/// How long after a carry was ordered its arrival may start uncounted:
/// an arrival follows its order within minutes, so a carry line older
/// than this frees nothing more.
pub(crate) const ORDERED_ARRIVES_WITHIN: jiff::SignedDuration = jiff::SignedDuration::from_hours(1);

/// The ordered arrival `command` starts, where it is word for word what
/// [`arriving`] gives a start for a carry an orchestrator ordered from
/// `from`, and nothing more, so no other work hides behind one: a
/// session's, or the quest's own trees', whose session is the quest; or
/// none. Its words prove nothing of who ordered it: its caller holds
/// them to the carry it kept.
pub(crate) fn ordered_arrival(command: &[String]) -> Option<OrderedArrival<'_>> {
    let [sh, c, script, name, quest, from, session, told, by, why] = command else {
        return None;
    };
    let exact = sh == "sh"
        && c == "-c"
        && name == PI_CARRY
        && *script == arrival_script(session == quest, true)
        && *told == carry_on(from);
    exact.then_some(OrderedArrival {
        arrives: Arrives {
            quest,
            from,
            session,
        },
        by,
        why,
    })
}

/// What a session carried from `from` is told as it starts, in the
/// words the harness opens its own turns with, so it reads as one.
fn carry_on(from: &str) -> String {
    format!(
        "[Automated message, no human input: {PI_CARRY} carried this session here from \
         {from}.] Carry on from where you left off: your plan's next open item."
    )
}

/// The arrival `command` starts, where it is word for word what
/// [`arriving`] gives a start for a carry nobody ordered from `from`,
/// and nothing more: a session's, or the quest's own trees', whose
/// session is the quest; or none.
pub(crate) fn unordered_arrival(command: &[String]) -> Option<Arrives<'_>> {
    let [sh, c, script, name, quest, from, session, told] = command else {
        return None;
    };
    let exact = sh == "sh"
        && c == "-c"
        && name == PI_CARRY
        && *script == arrival_script(session == quest, false)
        && *told == carry_on(from);
    exact.then_some(Arrives {
        quest,
        from,
        session,
    })
}

/// The arrival of a quest's own trees `command` starts, where it is
/// word for word what [`arriving`] gives that start, ordered or not,
/// and nothing more, and names a quest's id
/// ([`crate::share::ledger::is_quest`]); or none. Such a start runs
/// `pi-carry arrive`
/// alone, which puts in place the trees no session held and ends,
/// opening no session, so it takes no session's room where it lands.
/// Its words prove nothing of who carried it: its caller holds them to
/// a carry it kept, or to the machine that relayed them.
pub(crate) fn lays(command: &[String]) -> Option<Arrives<'_>> {
    ordered_arrival(command)
        .map(|ordered| ordered.arrives)
        .or_else(|| unordered_arrival(command))
        .filter(|arrives| arrives.session == arrives.quest)
        .filter(|arrives| crate::share::ledger::is_quest(arrives.quest))
}

/// The mark on a carry a machine keeps as told by the end that made
/// it. Only that machine's own end of that link writes it, and a
/// carry any end tells with it is refused, so no other end's word
/// reads as its maker's.
pub(crate) const MAKERS: &str = "maker";

/// Whether `command` opens as a carried session's arrival does, so a
/// start a sibling room asks is weighed as one ([`sibling_arrival`])
/// and refused by what it lacks, rather than as any other start.
pub(crate) fn opens_as_an_arrival(command: &[String]) -> bool {
    let [sh, c, script, name, ..] = command else {
        return false;
    };
    sh == "sh" && c == "-c" && name == PI_CARRY && script.starts_with("pi-carry arrive ")
}

/// A carried session's arrival that a sibling room asks.
#[derive(Debug, PartialEq, Eq)]
pub(crate) struct SiblingArrival<'a> {
    /// The arrival itself.
    pub(crate) arrives: Arrives<'a>,
    /// The orchestrator it says ordered its carry and why, or none
    /// where it says nobody did.
    pub(crate) ordered: Option<(&'a str, &'a str)>,
}

/// The arrival `start` asks for, where the room `from` may ask it of
/// its sibling `here`, or what it lacks: its command word for word
/// what [`arriving`] gives, ordered or not, so no other work hides
/// behind it; its quest and its session each an id's letters, 64
/// at most, so
/// neither is a path or an option to what runs; `from` named as the
/// machine it left; `here` needed by name and nothing else; no more
/// said of its start than a carry says, but the fence it declares,
/// whether it starts strict and its mark as the person's carry, which
/// go on as they were said for this machine's node to judge, and
/// whether it may cost, which the person's carry says as it names a
/// machine and this machine's end takes back from each start it hands
/// on; and a name it is asked under, by which one asked again joins
/// its start.
/// The name is the leaving room's node's to choose and proves
/// nothing, so how many start is that node's and this one's to bound.
/// Who it says ordered it is held to what was told
/// ([`told_by_its_maker`]).
pub(crate) fn sibling_arrival<'a>(
    start: &'a Start,
    from: &str,
    here: &str,
) -> Result<SiblingArrival<'a>, String> {
    let command = &start.command;
    let asked = if let Some(ordered) = ordered_arrival(command) {
        SiblingArrival {
            arrives: ordered.arrives,
            ordered: Some((ordered.by, ordered.why)),
        }
    } else {
        SiblingArrival {
            arrives: unordered_arrival(command)
                .ok_or("its command isn't word for word a carried session's arrival")?,
            ordered: None,
        }
    };
    let arrives = &asked.arrives;
    let an_id = |word: &str| {
        let lettered = |c: char| c.is_ascii_alphanumeric() || matches!(c, '-' | '_');
        let sized = !word.is_empty() && word.len() <= 64;
        sized && !word.starts_with('-') && word.chars().all(lettered)
    };
    if !an_id(arrives.quest) || !an_id(arrives.session) {
        return Err("its quest or its session isn't an id's letters, 64 at most".to_owned());
    }
    if arrives.from != from {
        return Err(format!(
            "it names another machine than {from} as the one its session left"
        ));
    }
    let work = &start.work;
    let this = Need::Machine(here.to_owned());
    if work.needs.is_empty() || work.needs.iter().any(|need| *need != this) {
        return Err(format!("it doesn't need {here} by name and nothing more"));
    }
    let plain = work.prefers.is_empty()
        && work.tolerates.is_empty()
        && !work.may_wait
        && work.lasts.is_none()
        && start.title.is_none()
        && start.owner.is_none()
        && start.folder.is_none()
        && start.zone.is_none()
        && start.made_by.is_none();
    if !plain {
        return Err("it says more of its start than a carry's arrival does".to_owned());
    }
    if start.once.as_deref().is_none_or(str::is_empty) {
        return Err(
            "it isn't asked under a name, by which one asked again joins its start".to_owned(),
        );
    }
    Ok(asked)
}

/// The most bytes of the reason a seat's own arrival says it was
/// carried for: why it goes, not a file sent as one.
const SEATS_WHY_MOST: usize = 1024;

/// Whether `why` may be the reason a seat's own arrival says it was
/// carried for: no more than [`SEATS_WHY_MOST`] bytes, and no
/// character a log or a prompt would show as none or as a line's end
/// ([`crate::declared::escaped`]), since it is the asking room's word
/// alone and goes to what runs. One rule, so the room a seat leaves
/// can judge its reason by the same before the seat ends.
pub(crate) fn seats_why_holds(why: &str) -> bool {
    why.len() <= SEATS_WHY_MOST && !why.chars().any(crate::declared::escaped)
}

/// Who ordered `asked`, where `start` asks it as the arrival of a
/// seat carried from the room beside by a carry no maker told of
/// ([`told_by_its_maker`]). `asked` is one [`sibling_arrival`] let,
/// so the machine it says it left is the room that asks. A seat that
/// carried itself names the cell that ordered it by a cell's address
/// ([`crate::forage::is_address`]), never as the person, whose carry
/// only its maker tells of. One the room's own node carried, to ease
/// its machine or at the asking of a program on the machine that
/// made it, names that node ([`ease::by`]), letter for letter,
/// and the node of no other machine; until 9 December 2026 that
/// name, being no address, was refused here. Nothing tells the two
/// apart but the name, and nothing proves it: it is the asking
/// room's word. Either comes with a reason that holds
/// ([`seats_why_holds`]), since both are the asking room's words
/// alone and go to what runs; and it is not marked the person's
/// carry, which only an arrival the maker told of may be, so it
/// starts as an agent's and stands as a new cell. Or which of these
/// it misses. What lets it start is not judged here: the maker's
/// word that the asking room was given its quest, which the end
/// that hears it reads.
pub(crate) fn seats_own_arrival<'a>(
    start: &Start,
    asked: &SiblingArrival<'a>,
) -> Result<&'a str, String> {
    let Some((by, why)) = asked.ordered else {
        return Err("it names no cell that ordered it, as a seat's own arrival does".to_owned());
    };
    if start.carries {
        return Err("it is marked the person's carry, which no seat's own arrival is".to_owned());
    }
    // The room's own word either way, so its node's name lets no
    // more than a cell's address it could as well have said.
    let its_node = by == ease::by(asked.arrives.from);
    let a_cell = crate::forage::is_address(by) && !by.eq_ignore_ascii_case("person");
    if !its_node && !a_cell {
        let most = crate::forage::ADDRESS_MOST;
        return Err(format!(
            "who it says ordered it is neither a cell's address, letters and digits, {most} \
             at most and never the person, nor the node of the room that asks"
        ));
    }
    if !seats_why_holds(why) {
        return Err(format!(
            "its reason is more than {SEATS_WHY_MOST} bytes or holds a control or format \
             character"
        ));
    }
    Ok(by)
}

/// The machine whose word lets `asked` start on `here`: one among
/// `told`, the carries each machine told this one, that this machine's
/// end kept as its maker's ([`MAKERS`]) and that told of a carry of
/// that quest from the machine it left to `here`, ordered as the
/// arrival says, by the person where it names nobody and else by the
/// cell it names for the reason it gives, no more than
/// [`ORDERED_ARRIVES_WITHIN`] before `now` and no further ahead of it
/// than two clocks may stand apart ([`kept::BEGUN_AHEAD`]); or why
/// none does, as the newest such carry told misses. One of no time
/// is no word, this machine's own telling is none, and the room that
/// asks is
/// never that machine. A told carry is matched by its quest and
/// machines and not by its session: the machine that ordered it can't
/// know, before the room answers, which sessions go, and which arrive
/// is the leaving room's word, as their files are.
pub(crate) fn told_by_its_maker<'a>(
    told: &'a std::collections::BTreeMap<String, Vec<Value>>,
    asked: &SiblingArrival<'_>,
    here: &str,
    now: jiff::Timestamp,
) -> Result<&'a str, String> {
    let arrives = &asked.arrives;
    let said = |line: &'a Value, name: &str| line.get(name).and_then(Value::as_str);
    let of_it = |line: &&'a Value| {
        line.get(MAKERS) == Some(&Value::Bool(true))
            && said(line, "quest") == Some(arrives.quest)
            && said(line, "from") == Some(arrives.from)
            && said(line, "to") == Some(here)
    };
    let as_ordered = |line: &'a Value| match asked.ordered {
        Some((by, why)) => {
            said(line, "by").is_some_and(|cell| cell.eq_ignore_ascii_case(by))
                && said(line, "why") == Some(why)
        }
        None => said(line, "by") == Some("person"),
    };
    let mut missed: Option<(jiff::Timestamp, &str)> = None;
    let another = |teller: &str| teller != arrives.from && teller != here;
    for (teller, lines) in told.iter().filter(|(teller, _)| another(teller)) {
        for line in lines.iter().filter(of_it) {
            let Some(at) = said(line, "at").and_then(|at| at.parse::<jiff::Timestamp>().ok())
            else {
                continue;
            };
            let how = if !as_ordered(line) {
                "wasn't ordered as this arrival says it was, by whom or why"
            } else if now.duration_since(at) > ORDERED_ARRIVES_WITHIN {
                "was ordered more than an hour before now"
            } else if at.duration_since(now) > kept::BEGUN_AHEAD {
                "is dated more than five minutes ahead of this machine's clock"
            } else {
                return Ok(teller);
            };
            if missed.is_none_or(|(newest, ..)| at > newest) {
                missed = Some((at, how));
            }
        }
    }
    let (quest, from) = (arrives.quest, arrives.from);
    Err(match missed {
        // The teller goes unnamed: the words go back to the room that
        // asked, which is never the teller, and would tell it which
        // machine this one's record names.
        Some((_, how)) => {
            format!("the carry of {quest} from {from} that the end that made {here} told of {how}")
        }
        None => format!(
            "nothing read here says the end that made {here} told of a carry of {quest} from \
             {from} to it"
        ),
    })
}

/// Takes out of `told`, the carries each machine told this one, those
/// of `quest` from the machine `from` that were ordered no later than
/// `taken_back`, when this machine last took that quest back from
/// that one, and answers when the newest of them was ordered, none
/// where none was taken out: the word that took the quest back is
/// the newer, so a carry ordered before it lets nothing more
/// ([`told_by_its_maker`]), while one ordered after it stands. One of
/// no time stays, being no word either way, and lets nothing there.
pub(crate) fn told_after(
    told: &mut std::collections::BTreeMap<String, Vec<Value>>,
    quest: &str,
    from: &str,
    taken_back: jiff::Timestamp,
) -> Option<jiff::Timestamp> {
    fn of<'a>(line: &'a Value, name: &str) -> Option<&'a str> {
        line.get(name).and_then(Value::as_str)
    }
    let before = |line: &Value| {
        let at = of(line, "at")?.parse::<jiff::Timestamp>().ok()?;
        let theirs = of(line, "quest") == Some(quest) && of(line, "from") == Some(from);
        (theirs && at <= taken_back).then_some(at)
    };
    let mut newest = None;
    for lines in told.values_mut() {
        lines.retain(|line| {
            let spent = before(line);
            newest = newest.max(spent);
            spent.is_none()
        });
    }
    newest
}

/// Whether a session's process runs.
fn runs(session: &Session) -> bool {
    matches!(session.state, State::Busy | State::Idle)
}

/// Whether a session is parked this boot: its process ended while idle,
/// for its holder to start again, which a holder can only do in the boot
/// it began in. Where the machine names no boot, any park is taken as
/// this boot's.
pub(crate) fn parked(session: &Session, boot: Option<&str>) -> bool {
    let presence = &session.presence;
    session.state == State::Ended
        && presence.get("state").and_then(Value::as_str) == Some("parked")
        && match (
            boot,
            presence.pointer("/owner/bootId").and_then(Value::as_str),
        ) {
            (Some(boot), Some(began)) => boot == began,
            _ => true,
        }
}

/// Why a carry of `quest` to `here`, the machine it is asked on,
/// carries nothing, by where the quest's sessions run as the node
/// lists them ([`runs_on`]): here already; on one other machine, with
/// what asks that machine to carry it back ([`through::asked_back`])
/// where the person works here, since a machine run unattended takes
/// that ask from nobody; on several, named; or nowhere. On 8 December 2026 it answered that
/// the quest was here already wherever they ran, which was false of
/// one whose sessions run on a room, and stopped the person who
/// typed it (KP0L6A's a4e80d38).
fn stays(hands: &mut impl Hands, quest: &str, here: &str) -> String {
    match hands
        .sessions()
        .and_then(|sessions| runs_on(&sessions, quest))
    {
        Ok(from) if from == here => {
            format!("{quest}'s sessions run on {here} already, so there's nothing to carry")
        }
        Ok(from) => format!(
            "{quest}'s sessions run on {from}, so {here} has nothing of it to carry; \
             where the person works on {here}, `mycelium carry {quest} --to {here}` typed \
             there in their own login asks {from} to carry it back"
        ),
        Err(why) => why,
    }
}

/// The one machine `quest`'s sessions run on, or are parked on, among
/// `sessions`, the realm's as a node sees them, which is where a carry of
/// it starts.
///
/// # Errors
///
/// When no session of the quest runs anywhere, or they run on more than
/// one machine, so which to carry it from can't be told.
pub fn runs_on(sessions: &[Session], quest: &str) -> Result<String, String> {
    let mut machines: Vec<&str> = sessions
        .iter()
        .filter(|session| session.quest.as_deref() == Some(quest))
        .filter(|session| runs(session) || parked(session, None))
        .map(|session| session.machine.as_str())
        .collect();
    machines.sort_unstable();
    machines.dedup();
    match machines.as_slice() {
        [one] => Ok((*one).to_owned()),
        [] => Err(format!(
            "no session of {quest} runs on any machine in reach, so there's nothing to carry"
        )),
        several => Err(format!(
            "{quest}'s sessions run on {}, so which machine to carry it from can't be told",
            several.join(" and ")
        )),
    }
}

/// `text` as a finding or a log line shows it: as it was written, but for
/// each control character, escaped, so none moves the terminal it is read
/// in or writes a line of its own.
pub(crate) fn shown(text: &str) -> String {
    let mut shown = String::new();
    for character in text.chars() {
        if character.is_control() {
            shown.extend(character.escape_default());
        } else {
            shown.push(character);
        }
    }
    shown
}

/// The session's own id, as its presence names it and its done file does.
pub(crate) fn session_id(session: &Session) -> Option<&str> {
    session.presence.get("session").and_then(Value::as_str)
}

/// `count` of `thing`, as a person says it.
fn plural(count: usize, thing: &str) -> String {
    if count == 1 {
        format!("1 {thing}")
    } else {
        format!("{count} {thing}s")
    }
}

#[cfg(test)]
mod tests {
    use std::cell::Cell;
    use std::collections::{BTreeMap, BTreeSet};
    use std::rc::Rc;
    use std::sync::Arc;
    use std::time::{Duration, Instant};

    use serde_json::{Value, json};

    use super::cell::Brought;
    use super::{
        Asked, Carried, Crossed, Done, Failed, Hands, Lent, OWED_SAID_EVERY, Ordered, PI_CARRY,
        Refused, Saying, Step, Stood, Told, Uncrossed, Untaken, carry, carry_told, ended_said,
        failed_at, ground, owed_said, runs_on, session_id, unordered_arrival,
    };
    use crate::mesh::HELD_AS;
    use crate::placement::Need;
    use crate::record::{Session, State};
    use crate::timings::{Clock, Took};
    use crate::wire::{Start, Started, Taking};

    const QUEST: &str = "QEST-20261107-HARBOR";

    /// What a carry waits for as it looks at the sessions: the starts
    /// there, then, once told to wait afresh, their answer.
    #[derive(Clone, Copy, Default, PartialEq, Eq)]
    enum Waiting {
        #[default]
        ForStarts,
        ForAnswer,
    }

    /// How the link to the machine a carry goes to serves a handover.
    #[derive(Clone, Copy, Default, PartialEq, Eq)]
    enum Far {
        /// At once, as a quest shared with it crosses.
        #[default]
        Serves,
        /// Only once its end let an arrival of the carry, so each
        /// start is asked of it first.
        StartedFirst,
    }

    /// Whose the gift a carry's share makes a worker is, as the
    /// carry finds it should the share fail.
    #[derive(Default)]
    enum Gift {
        /// The carry's own: the worker was given nothing before.
        #[default]
        Own,
        /// One that stood before the carry, so none of its own.
        StoodBefore,
        /// The carry's own, which can't be taken back, with why.
        Kept(String),
    }

    /// What this machine's node does once the starts there are waited for.
    #[derive(Clone, Copy, Default, PartialEq, Eq)]
    enum Node {
        #[default]
        Stays,
        Stops,
        /// It stops while the carry waits for done files to be held.
        StopsHolding,
    }

    /// A realm as a carry sees it: its machines, its sessions, and what
    /// each step did, kept to be looked at after.
    #[derive(Default)]
    struct Realm {
        machines: Vec<String>,
        sessions: Vec<Session>,
        boot: Option<String>,
        /// The sessions, by id, that carry once told to.
        carries: BTreeSet<String>,
        /// Whether the sessions here end once one has started there.
        ends: bool,
        /// How many more looks it waits for.
        patience: usize,
        /// How many looks it waits for once told to wait afresh.
        afresh: usize,
        /// What each look finds of the quest yet to reach the machine it
        /// goes to, in turn, the last for every look after; nothing can
        /// be told where there is none.
        owed: Vec<Uncrossed>,
        /// How the link to the machine it goes to serves a handover.
        far: Far,
        /// The sessions, by id, whose done file each look finds the
        /// machine it goes to yet to hold, in turn, the last for every
        /// look after: it holds each where there is none.
        done_owed: Vec<Vec<String>>,
        /// What the carry said as a log line too.
        noted: Vec<String>,
        /// Why what the machine it goes to holds can't be told, where
        /// it can't: as a ledger that can't be read.
        done_untold: Option<String>,
        /// How many times the wait for done files to be held began
        /// afresh.
        holds_afresh: usize,
        /// How many more looks the wait for done files lasts.
        held: usize,
        /// How many times the carry's own wait began afresh.
        afreshes: usize,
        /// How many looks at the sessions pass after a start before the
        /// sessions here end, where they do.
        ends_after: usize,
        steered: Vec<(String, Value)>,
        rest: Option<String>,
        /// Whether what no session held is the quest's own trees alone,
        /// with no ended session's work beside them.
        rest_trees_alone: bool,
        /// The sessions, by id, whose done files are in the handover
        /// but start nothing, each with why, until one is written.
        unfit: Vec<(String, String)>,
        /// What the last look named of `unfit`, which is all a carry
        /// is told of them.
        named: Vec<(String, String)>,
        /// The sessions, by id, whose done files start nothing once
        /// what no session held was carried, or from the look after
        /// the one that read them all, each with why.
        spoils: Vec<(String, String)>,
        /// What was `spoils` when the last look read the done file of
        /// each of them, which start nothing from the next.
        spoils_read: Vec<(String, String)>,
        /// The sessions, by id, that write their done files as the
        /// carry next waits.
        writes_as_waited: Vec<String>,
        /// The sessions, by id, whose done file in the handover an
        /// earlier carry left, written before this one began.
        earlier: Vec<String>,
        /// Whether the words an earlier failure left were taken away
        /// before anything was shared, once they were.
        forgot_before_share: Option<bool>,
        /// Each time words were taken away, the sessions whose were.
        forgot_of: Vec<Vec<String>>,
        /// The sessions, by id, whose done files another carry holds.
        held_elsewhere: Vec<String>,
        /// The sessions, by id, whose done files are started from as
        /// this carry takes hold of what it gathered.
        started_as_held: Vec<String>,
        /// The done files that start nothing by the time this carry
        /// holds what it gathered, each with why.
        spoils_as_held: Vec<(String, String)>,
        /// The sessions, by id, for which a failed carry's word stands
        /// in the handover as this carry comes to start each.
        worded: Vec<String>,
        /// The done files in the handover, each with whether it was
        /// marked started.
        handover: Vec<(Done, bool)>,
        /// How many times each session, by id, was marked started.
        marks: BTreeMap<String, usize>,
        /// The machine each session, by id, was last marked started on.
        marked_on: BTreeMap<String, String>,
        /// The session, by id, whose start there fails.
        refuses: Option<String>,
        /// The session, by id, whose done file can't be marked started.
        unmarkable: Option<String>,
        /// The session, by id, whose start there lands but whose answer
        /// never comes back, as a loaded node's over a link.
        unanswered: Option<String>,
        /// The sessions, by id, that start there but never run, as one
        /// whose arrival fails after it was held.
        silent: BTreeSet<String>,
        /// The sessions, by id, whose record once started reads on wren
        /// rather than the machine its start needs.
        astray: BTreeSet<String>,
        /// The sessions, by id, whose record once started reads ended
        /// there, as one whose pi exited as it was taken up.
        ended_there: BTreeSet<String>,
        /// The sessions, by id, whose record once started reads parked
        /// there, as one whose pi took it up and parked it idle, which
        /// another machine's link lists as ended.
        parked_there: BTreeSet<String>,
        /// The sessions, by id, whose record there reads parked under a
        /// hold of before this carry's start, as a park left from an
        /// earlier stay there that no pi of this start took up.
        parked_before: BTreeSet<String>,
        /// The sessions, by id, whose record there reads ended, not parked,
        /// under a hold of before this carry's start, as a pi of an earlier
        /// stay there that ended before this start took the session up.
        ended_before: BTreeSet<String>,
        /// The sessions, by id, whose record once started reads out of
        /// reach there, as one on a machine whose link has dropped.
        unreachable_there: BTreeSet<String>,
        /// The sessions, by id, that read running there only on looks of
        /// the parity given, and out of reach on the others, as over a
        /// link that keeps dropping.
        flapping: BTreeMap<String, usize>,
        /// The sessions, by id, listed once started under another
        /// session's id there, at the address they went by here, as a
        /// session the node there mistook.
        misnamed: BTreeSet<String>,
        /// Words each start's attach ends with, past its held id.
        attach_also: Vec<String>,
        /// How many looks at the sessions pass after a start before the
        /// sessions started run there.
        slow: usize,
        /// How many looks at the sessions there have been since the first
        /// start.
        looks: usize,
        /// How many looks at the sessions, from the first once told to
        /// wait afresh, fail, as a look at a node too busy to answer.
        unread: usize,
        /// How many looks at the sessions, from the first once told to
        /// wait afresh, read before every look after fails, as a node that
        /// grows too busy to answer.
        reads_then_unread: Option<usize>,
        /// What the carry waits for, its answer once told to wait afresh,
        /// as the answer step is.
        waiting: Waiting,
        /// What this machine's node does once the starts there are waited
        /// for.
        node: Node,
        /// Who the node proves ordered an `ordered-carry`.
        by: Option<String>,
        /// Who it proves ordered one session's instead, by its address.
        by_each: BTreeMap<String, String>,
        /// The sessions, by address, whose ordered carry, or the
        /// person's, the node says it carries on itself.
        carrying_on: BTreeSet<String>,
        /// Whether the node carries on, with the last session told, every
        /// session its steer names `with`, as one new enough to does.
        carrying_with: bool,
        /// The session, by address, the node refuses to tell, and why.
        untold: Option<(String, String)>,
        /// The sessions, by id, no quest's record holds; the record of
        /// the quest holds every other.
        unheld: BTreeSet<String>,
        /// Other quests' records, beside the quest's own.
        other_records: Vec<Value>,
        /// Why the node can't say its quests' records, where it can't.
        unsaid_quests: Option<String>,
        /// The sessions that refuse their carry once told, and why.
        refusing: Vec<Refused>,
        /// What each session told refused.
        refused: Vec<Refused>,
        shared: Vec<String>,
        /// What each machine is that isn't one of the person's own.
        lent: BTreeMap<String, Lent>,
        /// The workers each share was given to, as it was.
        given: Vec<String>,
        /// The machine each carry said its gift stands for, with how
        /// many starts had been asked by then.
        stood: Vec<(String, usize)>,
        /// The workers a failed share took the carry's own gift back
        /// from.
        taken_back: Vec<String>,
        /// Whose the gift a share makes the machine it goes to is.
        gift: Gift,
        /// Why the gift a share made can't be said to stand, where it
        /// can't.
        unsaid: Option<String>,
        started: Vec<Start>,
        /// Every tie the node holds.
        ties: Vec<Value>,
        /// Why the node can't say its ties, where it can't.
        unsaid_ties: Option<String>,
        /// How many times the ties were asked for.
        ties_asked: usize,
        /// Every cell the node holds, as the cell kind lists it.
        cell_records: Vec<Value>,
        /// Every formed network the node holds.
        formed: Vec<Value>,
        /// Why the node can't say its formed networks, where it can't.
        unsaid_formed: Option<String>,
        /// How many times the formed networks were asked for.
        formed_asked: usize,
        /// Why what a cell brings can't be put beside its work, where not.
        unbrought: Option<String>,
        /// What each cell brought, with how many sessions were told
        /// before.
        brought: Vec<(Brought, usize)>,
        /// The sessions, by id, with a cell in the handover.
        cells: BTreeSet<String>,
        /// Why the quest may not be shared from here, where it may not.
        unshareable: Option<String>,
        /// Why `to` wouldn't take the sessions' starts, where it wouldn't.
        untaken: Option<Untaken>,
        /// Why it wouldn't from the second time it is asked, where it
        /// would the first: what stops the starts came between.
        untaken_again: Option<Untaken>,
        /// Each start asked whether it would be taken.
        asked_takes: Vec<Taking>,
        /// Why an earlier carry's cells can't be taken away, where not.
        unforgotten: Option<String>,
        /// The sessions whose old cells were taken away, with how many
        /// sessions were told before.
        forgotten: Vec<(String, usize)>,
        /// How long has passed, as the carry's clock reads it: each look
        /// it waits, each share, each start and what `pi-carry` carries
        /// take a time of their own, so each step's is known.
        passed: Rc<Cell<Duration>>,
    }

    /// How long one look waits in the fake.
    const LOOK: Duration = Duration::from_secs(2);
    /// How long a share takes in the fake.
    const SHARING: Duration = Duration::from_millis(700);
    /// How long one start takes in the fake.
    const STARTING: Duration = Duration::from_millis(1_500);
    /// How long `pi-carry` takes with the rest in the fake.
    const RESTING: Duration = Duration::from_millis(300);

    impl Realm {
        /// Each session started, as the node it started on lists it once
        /// pi runs it there: by the address it went by here, or its id, on
        /// the machine its start needs, idle, but on wren for one `astray`
        /// and ended for one `ended_there`, `ended_before`, `parked_there`
        /// or `parked_before`, the last two parked, and under another id
        /// for one `misnamed`. Each is held by its start's hold, or an
        /// earlier one for one `parked_before` or `ended_before`, as the
        /// link writes a held session's hold into its presence there.
        /// None for the quest's own trees, which no pi takes up, nor for
        /// one `silent`.
        fn arrived_there(&self) -> Vec<Session> {
            self.started
                .iter()
                .enumerate()
                .filter_map(|(index, start)| {
                    let id = start.command.get(6)?;
                    let [Need::Machine(on)] = start.work.needs.as_slice() else {
                        return None;
                    };
                    if id == QUEST || self.silent.contains(id) {
                        return None;
                    }
                    let address = self
                        .sessions
                        .iter()
                        .find(|one| session_id(one) == Some(id.as_str()))
                        .map_or_else(|| id.clone(), |one| one.address.clone());
                    let machine = if self.astray.contains(id) {
                        "wren"
                    } else {
                        on.as_str()
                    };
                    let flapped = self
                        .flapping
                        .get(id)
                        .is_some_and(|parity| self.looks % 2 != *parity);
                    let ended_before = self.ended_before.contains(id);
                    let parked_before = self.parked_before.contains(id);
                    let earlier = parked_before || ended_before;
                    let parks = self.parked_there.contains(id) || parked_before;
                    let state = if self.ended_there.contains(id) || ended_before || parks {
                        "ended"
                    } else if self.unreachable_there.contains(id) || flapped {
                        "unreachable"
                    } else {
                        "idle"
                    };
                    let mut there = session(&address, machine, QUEST, state, &json!({}));
                    let listed = if self.misnamed.contains(id) {
                        format!("{id}-other")
                    } else {
                        id.clone()
                    };
                    let held = if earlier {
                        "h-earlier".to_owned()
                    } else {
                        format!("h{index}")
                    };
                    there.presence = Arc::new(if parks {
                        json!({"session": listed, "state": "parked", HELD_AS: held})
                    } else {
                        json!({"session": listed, HELD_AS: held})
                    });
                    there.held = Some(held);
                    Some(there)
                })
                .collect()
        }

        /// Writes `session`'s done file, afresh where one was there.
        fn write(&mut self, session: &str) {
            let one = Done {
                session: session.to_owned(),
                started_before: self.marks.get(session).map(usize::to_string),
            };
            self.unfit.retain(|(filed, _)| *filed != one.session);
            match self
                .handover
                .iter_mut()
                .find(|(at, _)| at.session == one.session)
            {
                Some(there) => *there = (one, false),
                None => self.handover.push((one, false)),
            }
        }

        /// Leaves the done file of each of `spoils` starting nothing.
        fn spoil(&mut self, spoils: Vec<(String, String)>) {
            for (spoilt, why) in spoils {
                self.handover.retain(|(one, _)| one.session != spoilt);
                self.unfit.push((spoilt, why));
            }
        }
    }

    impl Hands for Realm {
        fn machines(&mut self) -> Result<Vec<String>, String> {
            Ok(self.machines.clone())
        }
        fn sessions(&mut self) -> Result<Vec<Session>, String> {
            let mut sessions = self.sessions.clone();
            if !self.started.is_empty() {
                self.looks += 1;
            }
            if self.ends && !self.started.is_empty() && self.looks > self.ends_after {
                for one in &mut sessions {
                    one.state = State::Ended;
                }
            }
            if self.waiting == Waiting::ForAnswer && self.unread > 0 {
                self.unread -= 1;
                return Err("the node didn't answer in time".to_owned());
            }
            match self.reads_then_unread {
                Some(0) if self.waiting == Waiting::ForAnswer => {
                    return Err("the node didn't answer in time".to_owned());
                }
                Some(reads) if self.waiting == Waiting::ForAnswer => {
                    self.reads_then_unread = Some(reads - 1);
                }
                _ => {}
            }
            if self.looks > self.slow {
                sessions.extend(self.arrived_there());
            }
            Ok(sessions)
        }
        fn boot(&self) -> Option<String> {
            self.boot.clone()
        }
        fn steer(&mut self, address: &str, steer: Value) -> Result<Told, String> {
            if let Some((_, why)) = self.untold.as_ref().filter(|(one, _)| one == address) {
                return Err(why.clone());
            }
            // A session's carry of itself is proved as its own, by the
            // address it is put to, as the node proves the asker.
            let by = if steer["act"] == "self-carry" {
                self.by_each
                    .get(address)
                    .cloned()
                    .or(Some(address.to_owned()))
            } else {
                (steer["act"] == "ordered-carry")
                    .then(|| self.by_each.get(address).or(self.by.as_ref()).cloned())
                    .flatten()
            };
            let steer_is_ordered = steer["act"] == "ordered-carry";
            let carries_with =
                steer_is_ordered && self.carrying_with && steer.get("with").is_some();
            self.steered.push((address.to_owned(), steer));
            let id = self
                .sessions
                .iter()
                .filter(|one| one.address == address)
                .find_map(|one| one.presence.get("session")?.as_str())
                .map(str::to_owned);
            if let Some(id) = id {
                if self.carries.contains(&id) {
                    self.write(&id);
                }
                let refusing = self.refusing.iter().find(|one| one.session == id);
                self.refused.extend(refusing.cloned());
            }
            // Only the person's own carry, as its steps tell it: a
            // node carries on no other steer whose act is a carry.
            let persons = self.steered.last().is_some_and(|(_, steer)| {
                steer["act"] == "carry" && steer["from"] == super::BY_THE_PERSON
            });
            let carries_on = carries_with
                || ((steer_is_ordered || persons) && self.carrying_on.contains(address));
            Ok(Told {
                by,
                carries_on,
                carries_with,
            })
        }
        fn refused(&mut self) -> Result<Vec<Refused>, String> {
            Ok(self.refused.clone())
        }
        fn done(&mut self) -> Result<Vec<Done>, String> {
            let spoils = std::mem::take(&mut self.spoils_read);
            self.spoil(spoils);
            let read: Vec<Done> = self
                .handover
                .iter()
                .filter(|(_, started)| !started)
                .map(|(one, _)| one.clone())
                .collect();
            let reads = |id: &String| read.iter().any(|one| one.session == *id);
            if self.spoils.iter().all(|(id, _)| reads(id)) {
                self.spoils_read = std::mem::take(&mut self.spoils);
            }
            self.named.clone_from(&self.unfit);
            Ok(read)
        }
        fn unread(&mut self) -> Vec<(String, String)> {
            self.named.clone()
        }
        fn left_since_told(&mut self, session: &str) -> bool {
            !self.earlier.iter().any(|one| one == session)
        }
        fn forget_failed(&mut self, of: &BTreeSet<&str>) {
            self.forgot_before_share = Some(self.shared.is_empty());
            self.forgot_of
                .push(of.iter().map(|one| (*one).to_owned()).collect());
        }
        fn failed_stands(&mut self, session: &str) -> bool {
            self.worded.iter().any(|one| one == session)
        }
        fn hold(&mut self, sessions: &[&str]) -> Vec<String> {
            let spoils = std::mem::take(&mut self.spoils_as_held);
            self.spoil(spoils);
            for (one, started) in &mut self.handover {
                if self.started_as_held.contains(&one.session) {
                    *started = true;
                }
            }
            let elsewhere = |one: &&&str| self.held_elsewhere.iter().any(|held| held == **one);
            sessions
                .iter()
                .filter(elsewhere)
                .map(|one| (*one).to_owned())
                .collect()
        }
        fn started(&mut self, one: &Done, to: &str) -> Result<(), String> {
            if self.unmarkable.as_deref() == Some(one.session.as_str()) {
                return Err("the handover is read-only".to_owned());
            }
            self.marked_on.insert(one.session.clone(), to.to_owned());
            let there = self.handover.iter_mut().find(|(at, _)| at == one);
            there
                .map(|there| there.1 = true)
                .ok_or_else(|| format!("{} has no done file to mark", one.session))?;
            *self.marks.entry(one.session.clone()).or_default() += 1;
            Ok(())
        }
        fn ties(&mut self) -> Result<Vec<Value>, String> {
            self.ties_asked += 1;
            self.unsaid_ties
                .clone()
                .map_or_else(|| Ok(self.ties.clone()), Err)
        }
        fn cells(&mut self) -> Result<Vec<Value>, String> {
            Ok(self.cell_records.clone())
        }
        fn quests(&mut self) -> Result<Vec<Value>, String> {
            if let Some(why) = &self.unsaid_quests {
                return Err(why.clone());
            }
            let held: Vec<&str> = self
                .sessions
                .iter()
                .filter_map(session_id)
                .filter(|id| !self.unheld.contains(*id))
                .collect();
            let own = json!({"id": QUEST, "orchestrator": "WCJQSG", "sessions": held});
            Ok(std::iter::once(own)
                .chain(self.other_records.iter().cloned())
                .collect())
        }
        fn formed(&mut self) -> Result<Vec<Value>, String> {
            self.formed_asked += 1;
            self.unsaid_formed
                .clone()
                .map_or_else(|| Ok(self.formed.clone()), Err)
        }
        fn bring(&mut self, brought: &Brought) -> Result<(), String> {
            if let Some(why) = &self.unbrought {
                return Err(why.clone());
            }
            self.brought.push((brought.clone(), self.steered.len()));
            self.cells.insert(brought.session.clone());
            Ok(())
        }
        fn forget(&mut self, keeping: &BTreeSet<String>) -> Result<Vec<String>, String> {
            if let Some(why) = &self.unforgotten {
                return Err(why.clone());
            }
            let unstarted: BTreeSet<&str> = self
                .handover
                .iter()
                .filter(|(_, started)| !started)
                .map(|(one, _)| one.session.as_str())
                .collect();
            let stale: Vec<String> = self
                .cells
                .iter()
                .filter(|one| !keeping.contains(*one) && !unstarted.contains(one.as_str()))
                .cloned()
                .collect();
            for one in &stale {
                self.cells.remove(one);
                self.forgotten.push((one.clone(), self.steered.len()));
            }
            Ok(stale)
        }
        fn carry_rest(&mut self, quest: &str, to: &str) -> Result<(), String> {
            // What no session held goes the first time; nothing is left
            // of it for a later carry.
            if self.rest.is_none() {
                if !self.rest_trees_alone {
                    self.write("s-gone");
                }
                // The trees no session held, as `pi-carry` names them.
                self.write(QUEST);
            }
            self.rest = Some(format!("{quest} {to}"));
            let spoils = std::mem::take(&mut self.spoils);
            self.spoil(spoils);
            self.pass(RESTING);
            Ok(())
        }
        fn shareable(&mut self, _quest: &str) -> Result<(), String> {
            self.unshareable.clone().map_or(Ok(()), Err)
        }
        fn lent(&mut self, to: &str) -> Result<Lent, String> {
            Ok(self.lent.get(to).copied().unwrap_or(Lent::Not))
        }
        fn going(&mut self, _done: &[Done], _to: &str) -> Result<(), String> {
            Ok(())
        }
        fn share(&mut self, quest: &str, to: &str) -> Result<(), String> {
            self.pass(SHARING);
            self.shared.push(quest.to_owned());
            if self.lent(to)? == Lent::TakesCarries {
                self.given.push(to.to_owned());
            }
            Ok(())
        }
        fn start(&mut self, start: Start) -> Result<Started, String> {
            self.pass(STARTING);
            let session = start.command.get(6).cloned();
            if self.refuses.is_some() && self.refuses == session {
                return Err("the machine there refused it".to_owned());
            }
            // As the node does, an ask under a name it started already
            // is answered with that start, never a second.
            let joined = start.once.as_ref().and_then(|once| {
                self.started
                    .iter()
                    .position(|one| one.once.as_ref() == Some(once))
            });
            let held = format!("h{}", joined.unwrap_or(self.started.len()));
            if joined.is_none() {
                self.started.push(start);
            }
            if self.unanswered.is_some() && self.unanswered == session {
                self.unanswered = None;
                return Err("the node answered nothing in 35 s".to_owned());
            }
            Ok(Started {
                machine: "tern".to_owned(),
                held: held.clone(),
                folder: "/home/joel".into(),
                attach: ["mycelium".to_owned(), "attach".to_owned(), held]
                    .into_iter()
                    .chain(self.attach_also.iter().cloned())
                    .collect(),
                address: None,
            })
        }
        fn takes(&mut self, taking: &Taking) -> Result<(), Untaken> {
            self.asked_takes.push(taking.clone());
            let again = (self.asked_takes.len() > 1)
                .then(|| self.untaken_again.clone())
                .flatten();
            again.or_else(|| self.untaken.clone()).map_or(Ok(()), Err)
        }
        fn wait(&mut self) -> bool {
            if self.stopped() {
                return false;
            }
            let more = self.patience > 0;
            self.patience = self.patience.saturating_sub(1);
            if more {
                for session in std::mem::take(&mut self.writes_as_waited) {
                    self.write(&session);
                }
                self.pass(LOOK);
            }
            more
        }
        fn wait_afresh(&mut self) {
            self.afreshes += 1;
            self.patience = self.afresh;
            self.waiting = Waiting::ForAnswer;
        }
        fn owed(&mut self, _quest: &str, _to: &str) -> Option<Uncrossed> {
            if self.owed.len() > 1 {
                Some(self.owed.remove(0))
            } else {
                self.owed.first().copied()
            }
        }
        fn started_first(&mut self, _to: &str) -> bool {
            self.far == Far::StartedFirst
        }
        fn gift_stands(&mut self, _quest: &str, to: &str) -> Result<(), String> {
            if let Some(why) = &self.unsaid {
                return Err(why.clone());
            }
            self.stood.push((to.to_owned(), self.started.len()));
            Ok(())
        }
        fn gift_back(&mut self, _quest: &str, to: &str) -> Result<bool, String> {
            let given = self.given.iter().any(|one| one == to);
            match &self.gift {
                Gift::Kept(why) => Err(why.clone()),
                Gift::Own if given => {
                    self.taken_back.push(to.to_owned());
                    Ok(true)
                }
                Gift::Own | Gift::StoodBefore => Ok(false),
            }
        }
        fn hold_wait(&mut self) -> bool {
            if self.stopped() {
                return false;
            }
            let more = self.held > 0;
            self.held = self.held.saturating_sub(1);
            if more {
                self.pass(LOOK);
            }
            more
        }
        fn hold_afresh(&mut self) {
            self.holds_afresh += 1;
            self.held = self.afresh;
        }
        fn done_owed(
            &mut self,
            _quest: &str,
            _to: &str,
            _done: &[Done],
        ) -> Result<Vec<String>, String> {
            if let Some(why) = &self.done_untold {
                return Err(why.clone());
            }
            if self.done_owed.len() > 1 {
                Ok(self.done_owed.remove(0))
            } else {
                Ok(self.done_owed.first().cloned().unwrap_or_default())
            }
        }
        fn done_stands(&mut self, _quest: &str, _done: &[Done]) -> bool {
            true
        }
        fn note(&mut self, line: &str) {
            self.noted.push(line.to_owned());
        }
        fn stopped(&self) -> bool {
            match self.node {
                Node::Stays => false,
                Node::Stops => self.waiting == Waiting::ForAnswer,
                Node::StopsHolding => self.holds_afresh > 0,
            }
        }
        fn clock(&self) -> Clock {
            let (began, passed) = (Instant::now(), Rc::clone(&self.passed));
            Box::new(move || began + passed.get())
        }
    }

    impl Realm {
        /// Lets `took` pass on the carry's clock.
        fn pass(&self, took: Duration) {
            self.passed.set(self.passed.get() + took);
        }
    }

    /// A session of `quest` on `machine`, standing as `state` says, its
    /// presence with what `presence` adds.
    fn session(
        address: &str,
        machine: &str,
        quest: &str,
        state: &str,
        presence: &Value,
    ) -> Session {
        let mut whole = json!({"session": format!("s-{}", address.to_lowercase())});
        if let (Some(whole), Some(more)) = (whole.as_object_mut(), presence.as_object()) {
            whole.extend(more.clone());
        }
        serde_json::from_value(json!({
            "id": format!("r-{address}"), "address": address, "machine": machine,
            "groups": [], "state": state, "quest": quest, "at": "2026-11-07T21:00:00Z",
            "presence": whole,
        }))
        .expect("a session")
    }

    /// A realm of skiff and tern, where HARBOR runs busy and is
    /// parked this boot on skiff, was parked a boot before there, runs on
    /// tern already, and another quest runs beside it.
    fn realm() -> Realm {
        let none = json!({});
        let parked = |boot: &str| json!({"state": "parked", "owner": {"bootId": boot}});
        Realm {
            machines: vec!["tern".to_owned()],
            sessions: vec![
                session("BUSY01", "skiff", QUEST, "busy", &none),
                session("NAPS02", "skiff", QUEST, "ended", &parked("this-boot")),
                session("OLDNAP", "skiff", QUEST, "ended", &parked("a-boot-before")),
                session("THERE3", "tern", QUEST, "idle", &none),
                session("OTHER4", "skiff", "QEST-20261107-OTHERS", "idle", &none),
            ],
            boot: Some("this-boot".to_owned()),
            carries: ["s-busy01", "s-naps02"].map(str::to_owned).into(),
            ends: true,
            patience: 3,
            afresh: 3,
            ..Realm::default()
        }
    }

    /// Carries HARBOR from skiff to `to` in `realm`, with each line said.
    fn carried(realm: &mut Realm, to: &str) -> (Result<Carried, Failed>, Vec<Value>) {
        let mut lines = Vec::new();
        let done = carry(
            realm,
            QUEST,
            "skiff",
            to,
            Asked::Person,
            &mut |line: &Value| {
                lines.push(line.clone());
            },
        );
        (done, lines)
    }

    /// Carries HARBOR from skiff to tern in `realm` as its
    /// orchestrator orders it, for a camera, with each line said.
    fn ordered(realm: &mut Realm) -> (Result<Carried, Failed>, Vec<Value>) {
        let mut lines = Vec::new();
        let done = carry(
            realm,
            QUEST,
            "skiff",
            "tern",
            Asked::Ordered("it needs the camera"),
            &mut |line: &Value| lines.push(line.clone()),
        );
        (done, lines)
    }

    /// Carries the session `session` of HARBOR from skiff to tern in
    /// `realm` as it asks of itself, for load, with each line said.
    fn itself(realm: &mut Realm, session: &str) -> (Result<Carried, Failed>, Vec<Value>) {
        let mut lines = Vec::new();
        let done = carry(
            realm,
            QUEST,
            "skiff",
            "tern",
            Asked::Itself {
                session,
                why: "skiff is short of memory",
            },
            &mut |line: &Value| lines.push(line.clone()),
        );
        (done, lines)
    }

    /// Each line's step and how it stood, as "push done".
    fn steps(lines: &[Value]) -> Vec<String> {
        lines
            .iter()
            .map(|line| {
                let word = |field: &str| line[field].as_str().unwrap_or("").to_owned();
                format!("{} {}", word("step"), word("state"))
            })
            .collect()
    }

    /// What the last line said.
    fn last_said(lines: &[Value]) -> String {
        lines
            .last()
            .and_then(|line| line["said"].as_str())
            .unwrap_or("")
            .to_owned()
    }

    #[test]
    fn a_quest_is_carried_from_the_one_machine_its_sessions_run_on() {
        let none = json!({});
        let parked = json!({"state": "parked"});
        let only = |sessions: &[Session]| runs_on(sessions, QUEST);
        assert_eq!(
            only(&[
                session("GONE01", "skiff", QUEST, "ended", &none),
                session("THERE2", "tern", QUEST, "busy", &none),
                session("NAPS03", "tern", QUEST, "ended", &parked),
                session("OTHER4", "kestrel", "QEST-20261107-OTHERS", "idle", &none),
            ]),
            Ok("tern".to_owned()),
            "it runs, or is parked, on tern alone; an ended one and another quest don't count"
        );
        assert_eq!(
            only(&[session("GONE01", "skiff", QUEST, "ended", &none)]),
            Err(format!(
                "no session of {QUEST} runs on any machine in reach, so there's nothing to carry"
            )),
            "a quest nothing runs is carried from nowhere"
        );
        assert_eq!(
            only(&[
                session("THERE2", "tern", QUEST, "busy", &none),
                session("HERE01", "skiff", QUEST, "idle", &none),
            ]),
            Err(format!(
                "{QUEST}'s sessions run on skiff and tern, so which machine to carry it from \
                 can't be told"
            )),
            "a quest split across machines isn't guessed at"
        );
    }

    #[test]
    fn each_carried_sessions_cell_brings_its_ties_before_any_is_told() {
        let mut realm = realm_in_a_tree();
        let formed = |name: &str, at: i64| {
            json!({"key": format!("formed:{name}"), "kind": "formed",
                   "name": name, "at": at, "left": null})
        };
        realm.formed = vec![
            formed("tree.github:harbour/oars:jsama/tides", 7),
            formed("tree.github:harbour/sails:main", 8),
        ];
        realm.ties = vec![
            json!({"key": "tie:BUSY01~KESTRL", "kind": "tie", "strength": 2.5}),
            json!({"key": "tie:AAAAAA~NAPS02", "kind": "tie", "strength": 1.0}),
            json!({"key": "tie:BUSY01", "kind": "tie", "ties": 1}),
            json!({"key": "tie:OTHER4~ZZZZZZ", "kind": "tie"}),
        ];
        let (done, lines) = carried(&mut realm, "tern");
        assert!(done.is_ok(), "carried: {}", last_said(&lines));
        let cell =
            |session: &str, cell: &str, ties: &[usize], talk: Option<usize>, formed: &[usize]| {
                Brought {
                    session: session.to_owned(),
                    cell: cell.to_owned(),
                    ties: ties.iter().map(|at| realm.ties[*at].clone()).collect(),
                    talk: talk.map(|at| realm.ties[at].clone()),
                    formed: formed.iter().map(|at| realm.formed[*at].clone()).collect(),
                }
            };
        assert_eq!(
            realm.brought,
            [
                (cell("s-busy01", "BUSY01", &[0], Some(2), &[0]), 0),
                (cell("s-naps02", "NAPS02", &[1], None, &[]), 0),
            ],
            "each session to be carried brings its own ties, and the networks its trees \
             formed, before any session is told"
        );
        assert_eq!(
            (realm.ties_asked, realm.formed_asked),
            (1, 1),
            "the ties and the formed networks are asked for once"
        );
    }

    #[test]
    fn a_session_that_arrived_as_another_cell_is_carried_on_as_that_cell() {
        let mut realm = realm();
        realm.ties = vec![
            json!({"key": "tie:HARBOR~KELP01", "kind": "tie", "strength": 2.0}),
            json!({"key": "tie:BUSY01~HARBOR", "kind": "tie", "strength": 1.0}),
        ];
        // BUSY01 arrived here as KELP01, so the node names its cell so; a
        // cell of another session's, or with no name, names none.
        realm.cell_records = vec![
            json!({"key": "cell:KELP01", "kind": "cell", "name": "KELP01", "id": "r-BUSY01"}),
            json!({"key": "cell:OTHER4", "kind": "cell", "name": "OTHER4", "id": "r-OTHER4"}),
            json!({"key": "cell:", "kind": "cell", "name": "", "id": "r-NAPS02"}),
        ];
        let (done, lines) = carried(&mut realm, "tern");
        assert!(done.is_ok(), "carried: {}", last_said(&lines));
        let named: Vec<(&str, &str, Vec<&Value>)> = realm
            .brought
            .iter()
            .map(|(brought, _)| {
                (
                    brought.session.as_str(),
                    brought.cell.as_str(),
                    brought.ties.iter().collect(),
                )
            })
            .collect();
        assert_eq!(
            named,
            [
                ("s-busy01", "KELP01", vec![&realm.ties[0]]),
                ("s-naps02", "NAPS02", Vec::new()),
            ],
            "a second carry brings the cell the session arrived as, with its ties"
        );
    }

    #[test]
    fn an_earlier_carrys_cells_go_before_any_session_is_told_and_a_failed_ones_stay() {
        let done = |session: &str| Done {
            session: session.to_owned(),
            started_before: None,
        };
        let mut realm = realm();
        // An earlier carry's, which finished; one whose session refused
        // it; and a failed attempt's, beside its done file not started.
        realm.cells = ["s-gone", "s-refuse", "s-tried"].map(str::to_owned).into();
        realm.handover = vec![(done("s-gone"), true), (done("s-tried"), false)];
        let (outcome, lines) = carried(&mut realm, "tern");
        assert!(outcome.is_ok(), "carried: {}", last_said(&lines));
        assert_eq!(
            realm.forgotten,
            [("s-gone".to_owned(), 0), ("s-refuse".to_owned(), 0)],
            "an earlier carry's cells go before any session is told, though pi-carry \
             writes s-gone's done file afresh"
        );
        assert_eq!(
            realm.cells,
            ["s-busy01", "s-naps02", "s-tried"]
                .map(str::to_owned)
                .into(),
            "a failed attempt's cell stays beside its work, with this carry's own"
        );
    }

    #[test]
    fn ties_are_asked_for_only_when_a_session_is_carried() {
        let mut realm = realm();
        assert_eq!(super::bring_cells(&mut realm, &[]), Ok(BTreeSet::new()));
        assert_eq!(
            (realm.ties_asked, realm.formed_asked, realm.brought.len()),
            (0, 0, 0),
            "a quest with no session here asks nothing and brings nothing"
        );
        let mut unnamed = session("BUSY01", "skiff", QUEST, "busy", &json!({}));
        if let Some(presence) = Arc::make_mut(&mut unnamed.presence).as_object_mut() {
            presence.remove("session");
        }
        assert_eq!(
            super::bring_cells(&mut realm, &[unnamed]),
            Ok(BTreeSet::new())
        );
        assert_eq!(
            (realm.ties_asked, realm.formed_asked, realm.brought.len()),
            (0, 0, 0),
            "nor one whose presence names no session to carry"
        );
        let treeless = realm.sessions[0].clone();
        assert!(super::bring_cells(&mut realm, &[treeless]).is_ok());
        assert_eq!(
            (realm.ties_asked, realm.formed_asked, realm.brought.len()),
            (1, 0, 1),
            "a session whose trees make no network asks no formed networks"
        );
    }

    #[test]
    fn ties_not_said_or_not_put_stop_the_carry_before_any_session_is_told() {
        for (realm, why) in [
            (
                Realm {
                    unsaid_ties: Some("no answer".to_owned()),
                    ..realm()
                },
                "the node didn't say its ties: no answer",
            ),
            (
                Realm {
                    unsaid_formed: Some("no answer".to_owned()),
                    ..realm_in_a_tree()
                },
                "the node didn't say which networks formed: no answer",
            ),
            (
                Realm {
                    unsaid_formed: Some("no answer".to_owned()),
                    ..realm_sharing_a_folder()
                },
                "the node didn't say which networks formed: no answer",
            ),
            (
                Realm {
                    unbrought: Some("the disk is full".to_owned()),
                    ..realm()
                },
                "BUSY01's cell wasn't put beside its work: the disk is full",
            ),
            (
                Realm {
                    unforgotten: Some("the disk is gone".to_owned()),
                    ..realm()
                },
                "an earlier carry's cells weren't taken away: the disk is gone",
            ),
        ] {
            let mut realm = realm;
            let (done, lines) = carried(&mut realm, "tern");
            assert_eq!(done, Err(Failed { step: Step::Push }), "{why}");
            assert!(last_said(&lines).contains(why), "{}", last_said(&lines));
            assert!(
                realm.steered.is_empty() && realm.shared.is_empty() && realm.started.is_empty(),
                "no session told, and nothing shared or started: {why}"
            );
            assert!(realm.brought.is_empty(), "no cell brought: {why}");
        }
    }

    /// The realm, its first session holding a worktree, so its trees
    /// make a network.
    fn realm_in_a_tree() -> Realm {
        let mut realm = realm();
        let tides = json!({"trees": [
            {"key": "oars-tides", "repo": "github:harbour/oars", "branch": "jsama/tides"},
        ]});
        realm.sessions[0] = session("BUSY01", "skiff", QUEST, "busy", &tides);
        realm
    }

    /// The realm, its first session sharing a folder and holding no
    /// tree, so only its share makes a network.
    fn realm_sharing_a_folder() -> Realm {
        let mut realm = realm();
        let harbour = json!({"shares": [
            {"key": "quest:QEST-20261112-HARBOR", "for": "Harbour", "folder": "/h"},
        ]});
        realm.sessions[0] = session("BUSY01", "skiff", QUEST, "busy", &harbour);
        realm
    }

    /// The start a carry of [`QUEST`] from tern gives the arrival of
    /// `session` on skiff, as tern's node sends it on: under a name of
    /// that node's own and, where the person ordered it, saying it may
    /// cost, as his start that names a machine does, and a session's
    /// marked his carry.
    fn siblings(session: &str, ordered: Option<&Ordered>) -> Start {
        let one = Done {
            session: session.to_owned(),
            started_before: None,
        };
        let mut start = super::arriving(QUEST, "tern", "skiff", &one, ordered);
        start.once = Some("tern-0123456789abcdef".to_owned());
        start.may_cost = ordered.is_none();
        start.carries = ordered.is_none() && session != QUEST;
        start
    }

    /// What a test does to a start so it lacks one thing, or says one
    /// thing more.
    type Altered = fn(&mut Start);

    /// What skiff makes of `start` as tern, a sibling room, asks it:
    /// the session that arrives and who it says ordered it and why,
    /// or what it lacks.
    fn asked_of_skiff(start: &Start) -> Result<(String, Option<(String, String)>), String> {
        super::sibling_arrival(start, "tern", "skiff").map(|asked| {
            let ordered = asked.ordered;
            (
                asked.arrives.session.to_owned(),
                ordered.map(|(by, why)| (by.to_owned(), why.to_owned())),
            )
        })
    }

    // KP0L6A's a74e5f48 and 7c5d3382, 5 December 2026: the one start a
    // room takes of a sibling room is a carry's arrival word for word,
    // from that room, and each near miss is refused naming what it
    // lacks.
    #[test]
    fn a_sibling_rooms_arrival_is_a_carrys_word_for_word_from_the_room_that_asks() {
        let ordered = Ordered {
            by: "WCJQSG".to_owned(),
            why: "it needs the lens".to_owned(),
        };
        let s1 = || "s1".to_owned();
        assert_eq!(asked_of_skiff(&siblings("s1", None)), Ok((s1(), None)));
        assert_eq!(
            asked_of_skiff(&siblings(QUEST, None)),
            Ok((QUEST.to_owned(), None)),
            "the quest's own trees arrive as a session's does"
        );
        let by = ("WCJQSG".to_owned(), "it needs the lens".to_owned());
        assert_eq!(
            asked_of_skiff(&siblings("s1", Some(&ordered))),
            Ok((s1(), Some(by))),
            "one an orchestrator ordered says who and why"
        );
        let reworded = "its command isn't word for word a carried session's arrival";
        let unlettered = "its quest or its session isn't an id's letters, 64 at most";
        let mut longest = siblings("s1", None);
        longest.command[6] = "s".repeat(64);
        assert_eq!(asked_of_skiff(&longest), Ok(("s".repeat(64), None)));
        let cases: [(&str, Altered); 11] = [
            (reworded, |start| start.command[7].push('!')),
            (reworded, |start| start.command.push("more".to_owned())),
            (reworded, |start| start.command[2].push_str("; true")),
            (unlettered, |start| start.command[6].clear()),
            (unlettered, |start| start.command[6] = "-s1".to_owned()),
            (unlettered, |start| {
                start.command[6] = "/home/worker/s1.jsonl".to_owned();
            }),
            (unlettered, |start| start.command[4] = "QEST 1".to_owned()),
            (unlettered, |start| start.command[6] = "s".repeat(65)),
            (unlettered, |start| start.command[4] = "Q".repeat(65)),
            (
                "it isn't asked under a name, by which one asked again joins its start",
                |start| start.once = None,
            ),
            (
                "it isn't asked under a name, by which one asked again joins its start",
                |start| start.once = Some(String::new()),
            ),
        ];
        for (why, lacking) in cases {
            let mut start = siblings("s1", None);
            lacking(&mut start);
            assert_eq!(asked_of_skiff(&start), Err(why.to_owned()), "{start:?}");
        }
        let one = Done {
            session: s1(),
            started_before: None,
        };
        let mut wrens = super::arriving(QUEST, "wren", "skiff", &one, None);
        wrens.once = Some("tern-0123456789abcdef".to_owned());
        assert_eq!(
            asked_of_skiff(&wrens),
            Err("it names another machine than tern as the one its session left".to_owned())
        );
    }

    #[test]
    fn a_sibling_rooms_arrival_needs_this_machine_alone_and_says_no_more_of_its_start() {
        let machine = |name: &str| Need::Machine(name.to_owned());
        let unpinned = "it doesn't need skiff by name and nothing more";
        for needs in [
            vec![],
            vec![machine("osprey")],
            vec![machine("skiff"), machine("osprey")],
        ] {
            let mut start = siblings("s1", None);
            start.work.needs = needs;
            assert_eq!(
                asked_of_skiff(&start),
                Err(unpinned.to_owned()),
                "{start:?}"
            );
        }
        let cases: [Altered; 9] = [
            |start| start.work.prefers.push(Need::Machine("skiff".to_owned())),
            |start| start.work.tolerates.push("heat".to_owned()),
            |start| start.work.may_wait = true,
            |start| start.work.lasts = Some(jiff::SignedDuration::from_hours(1)),
            |start| start.title = Some("more".to_owned()),
            |start| start.owner = Some("WCJQSG".to_owned()),
            |start| start.folder = Some("/home/worker".into()),
            |start| start.zone = Some("/world".into()),
            |start| start.made_by = Some(crate::wire::Maker::Person),
        ];
        for more in cases {
            let mut start = siblings("s1", None);
            more(&mut start);
            assert_eq!(
                asked_of_skiff(&start),
                Err("it says more of its start than a carry's arrival does".to_owned()),
                "{start:?}"
            );
        }
        // What this machine's node judges is passed on as it was said,
        // and whether it may cost is this machine's end's to take back.
        let mut judged = siblings("s1", None);
        (judged.strict, judged.carries) = (true, true);
        judged.work.fence = Some(crate::placement::DeclaredFence {
            kind: crate::placement::FenceKind::Strict,
            from: crate::placement::FenceFrom::Default,
        });
        assert_eq!(asked_of_skiff(&judged), Ok(("s1".to_owned(), None)));
        assert!(judged.may_cost, "the person's carry says it may cost");
        judged.may_cost = false;
        assert_eq!(asked_of_skiff(&judged), Ok(("s1".to_owned(), None)));
    }

    /// A carry of [`QUEST`] from tern to skiff the person ordered at
    /// `at`, as skiff keeps one the end that made it told.
    fn makers_line(at: &str) -> Value {
        json!({"at": at, "by": "person", "quest": QUEST, "from": "tern", "to": "skiff",
               "left": false, "maker": true})
    }

    /// Whose word lets `asked` start on skiff at noon, where `teller`
    /// told it `lines`, or why none does.
    fn let_by(
        teller: &str,
        lines: Vec<Value>,
        asked: &super::SiblingArrival<'_>,
    ) -> Result<String, String> {
        let now: jiff::Timestamp = "2026-12-05T12:00:00Z".parse().expect("a time");
        let told = BTreeMap::from([(teller.to_owned(), lines)]);
        super::told_by_its_maker(&told, asked, "skiff", now).map(str::to_owned)
    }

    /// The arrival of `s1` in [`QUEST`] from tern, ordered as `ordered`
    /// says.
    fn arrival_as<'a>(ordered: Option<(&'a str, &'a str)>) -> super::SiblingArrival<'a> {
        super::SiblingArrival {
            arrives: super::Arrives {
                quest: QUEST,
                from: "tern",
                session: "s1",
            },
            ordered,
        }
    }

    // A council on this change, 6 December 2026: what a seat's own
    // arrival may say was proved only through a link, with one bad
    // cell and reasons of one-byte letters, so a cell named as the
    // person or a reason that turns a line's direction went untried.
    #[test]
    fn a_seats_own_arrival_names_a_cells_address_and_a_reason_that_shows_whole() {
        let one = Done {
            session: "s1".to_owned(),
            started_before: None,
        };
        let judged = |ordered: Option<(&str, &str)>, carries: bool| {
            let said = ordered.map(|(by, why)| Ordered {
                by: by.to_owned(),
                why: why.to_owned(),
            });
            let mut start = super::arriving(QUEST, "tern", "skiff", &one, said.as_ref());
            start.carries = carries;
            super::seats_own_arrival(&start, &arrival_as(ordered)).map(str::to_owned)
        };
        let most = 1024;
        let (widest, wider) = ("A".repeat(32), "A".repeat(33));
        // Two bytes a letter, so its bytes are counted and not its letters.
        let (full, over) = ("\u{e9}".repeat(most / 2), "\u{e9}".repeat(most / 2 + 1));
        for (by, why) in [
            ("ORCH01", "its room is full"),
            ("orch01", ""),
            (widest.as_str(), "y"),
            ("ORCH01", full.as_str()),
        ] {
            assert_eq!(
                judged(Some((by, why)), false),
                Ok(by.to_owned()),
                "{by:?} ordered it for a reason of {} bytes",
                why.len()
            );
        }
        let no_cell = "who it says ordered it is neither a cell's address, letters and digits, \
                       32 at most and never the person, nor the node of the room that asks";
        for by in [
            "", "a cell", "-ORCH", "ORCH-01", "ORCH_01", "person", "Person", &wider,
        ] {
            assert_eq!(
                judged(Some((by, "its room is full")), false),
                Err(no_cell.to_owned()),
                "{by:?} is no cell's address"
            );
        }
        let no_reason = "its reason is more than 1024 bytes or holds a control or format character";
        for why in [
            over.as_str(),
            "its room\nis full",
            "its room\tis full",
            "its room\u{7f}is full",
            "its room\u{2028}is full",
            "its room \u{202e}is full",
        ] {
            assert_eq!(
                judged(Some(("ORCH01", why)), false),
                Err(no_reason.to_owned()),
                "a reason of {} bytes: {why:?}",
                why.len()
            );
        }
        assert_eq!(
            judged(None, false),
            Err("it names no cell that ordered it, as a seat's own arrival does".to_owned())
        );
        assert_eq!(
            judged(Some(("ORCH01", "its room is full")), true),
            Err("it is marked the person's carry, which no seat's own arrival is".to_owned())
        );
    }

    // The owner seat's order of 9 December 2026, on the packing
    // cell's read: a carry a room's node makes to ease its machine
    // names that node as who ordered it, which is no cell's address,
    // and no maker is told of such a carry, so by reading the room
    // beside would start no arrival of it. The node's name comes
    // under the holds a cell's address does.
    #[test]
    fn a_seats_own_arrival_may_name_the_node_of_the_room_it_left_and_no_other() {
        let one = Done {
            session: "s1".to_owned(),
            started_before: None,
        };
        let judged = |by: &str, why: &str, carries: bool| {
            let said = Ordered {
                by: by.to_owned(),
                why: why.to_owned(),
            };
            let mut start = super::arriving(QUEST, "tern", "skiff", &one, Some(&said));
            start.carries = carries;
            super::seats_own_arrival(&start, &arrival_as(Some((by, why)))).map(str::to_owned)
        };
        assert_eq!(
            judged("node@tern", "to spread load", false),
            Ok("node@tern".to_owned()),
            "the node of tern, the room that asks, carried it to ease tern"
        );
        for by in [
            "node@wren",
            "node@skiff",
            "node@",
            "node@tern2",
            "NODE@tern",
            "node@Tern",
            " node@tern",
            "node@tern ",
        ] {
            let refused = judged(by, "to spread load", false)
                .expect_err("no other machine's node orders a seat of tern's");
            assert!(
                refused.contains("nor the node of the room that asks"),
                "{by:?} is neither a cell's address nor tern's node: {refused}"
            );
        }
        let no_reason = "its reason is more than 1024 bytes or holds a control or format character";
        assert_eq!(
            judged("node@tern", "to spread\nload", false),
            Err(no_reason.to_owned()),
            "its node's reason is held as a cell's is"
        );
        assert_eq!(
            judged("node@tern", "to spread load", true),
            Err("it is marked the person's carry, which no seat's own arrival is".to_owned()),
            "and its node's carry is never the person's"
        );
    }

    // HBZALA, 7 December 2026: why a told carry lets no arrival goes
    // back to the room that asked, which is never the end that told
    // of it, and named that end: the machine this one's record holds.
    #[test]
    fn a_told_carry_that_lets_no_arrival_is_said_with_no_name_of_the_end_that_told_of_it() {
        let asked = arrival_as(None);
        let late = let_by("kestrel", vec![makers_line("2026-12-05T09:00:00Z")], &asked);
        let why = late.expect_err("one told three hours before lets nothing");
        assert!(
            !why.contains("kestrel") && why.contains("that the end that made skiff told of"),
            "the words name the end that told of it: {why}"
        );
    }

    #[test]
    fn a_told_carry_lets_an_arrival_only_as_its_maker_told_it_within_the_hour() {
        let asked = arrival_as(None);
        let of = |how: &str| {
            format!("the carry of {QUEST} from tern that the end that made skiff told of {how}")
        };
        let untold = format!(
            "nothing read here says the end that made skiff told of a carry of {QUEST} from \
             tern to it"
        );
        let by = |at: &str| let_by("kestrel", vec![makers_line(at)], &asked);
        let kestrel = Ok("kestrel".to_owned());
        assert_eq!(by("2026-12-05T11:00:00Z"), kestrel, "an hour before");
        assert_eq!(
            by("2026-12-05T10:59:59.999Z"),
            Err(of("was ordered more than an hour before now"))
        );
        assert_eq!(by("2026-12-05T12:05:00Z"), kestrel, "five minutes ahead");
        assert_eq!(
            by("2026-12-05T12:05:00.001Z"),
            Err(of(
                "is dated more than five minutes ahead of this machine's clock"
            ))
        );
        assert_eq!(by("soon"), Err(untold.clone()), "one of no time is no word");
        let lines = vec![
            makers_line("2026-12-05T09:00:00Z"),
            makers_line("2026-12-05T11:30:00Z"),
        ];
        assert_eq!(
            let_by("kestrel", lines, &asked),
            kestrel,
            "one in the hour among older ones"
        );
        // As a node tells them, the newest first.
        let lines = vec![
            makers_line("2026-12-05T12:06:00Z"),
            makers_line("2026-12-05T09:00:00Z"),
        ];
        assert_eq!(
            let_by("kestrel", lines, &asked),
            Err(of(
                "is dated more than five minutes ahead of this machine's clock"
            )),
            "where none lets it, the newest told says why"
        );
        let altered: [fn(&mut Value); 9] = [
            |line| line["maker"] = json!(false),
            |line| line["maker"] = json!(null),
            |line| line["maker"] = json!("true"),
            |line| {
                line.as_object_mut().expect("a line").remove("maker");
            },
            |line| {
                line.as_object_mut().expect("a line").remove("at");
            },
            |line| line["to"] = json!("osprey"),
            |line| line["from"] = json!("wren"),
            |line| line["quest"] = json!("QEST-20261107-OTHER1"),
            |line| line["to"] = json!(null),
        ];
        for alter in altered {
            let mut line = makers_line("2026-12-05T11:55:00Z");
            alter(&mut line);
            let lines = vec![line];
            assert_eq!(
                let_by("kestrel", lines.clone(), &asked),
                Err(untold.clone()),
                "{lines:?}"
            );
        }
        let line = makers_line("2026-12-05T11:55:00Z");
        for teller in ["tern", "skiff"] {
            assert_eq!(
                let_by(teller, vec![line.clone()], &asked),
                Err(untold.clone()),
                "neither the room that asks nor this machine is the end whose word lets it"
            );
        }
        // Each machine's told is read, whichever name comes first.
        let now: jiff::Timestamp = "2026-12-05T12:00:00Z".parse().expect("a time");
        let two = |kestrels: &str, ospreys: &str| {
            let told = BTreeMap::from([
                ("kestrel".to_owned(), vec![makers_line(kestrels)]),
                ("osprey".to_owned(), vec![makers_line(ospreys)]),
            ]);
            super::told_by_its_maker(&told, &asked, "skiff", now).map(str::to_owned)
        };
        assert_eq!(
            two("2026-12-05T09:00:00Z", "2026-12-05T11:30:00Z"),
            Ok("osprey".to_owned()),
            "one machine's old carry doesn't hide another's in the hour"
        );
        let ospreys = format!(
            "the carry of {QUEST} from tern that the end that made skiff told of is dated \
             more than five minutes ahead of this machine's clock"
        );
        assert_eq!(
            two("2026-12-05T09:00:00Z", "2026-12-05T12:06:00Z"),
            Err(ospreys),
            "the newest told says why, whichever machine told it"
        );
    }

    // KP0L6A's e736e820, 5 December 2026: the person's later word
    // that takes a quest back outranks a carry ordered before it.
    #[test]
    fn a_carry_ordered_no_later_than_its_quest_was_taken_back_is_told_no_more() {
        let taken_back: jiff::Timestamp = "2026-12-05T11:50:00Z".parse().expect("a time");
        let altered = |alter: fn(&mut Value)| {
            let mut line = makers_line("2026-12-05T11:40:00Z");
            alter(&mut line);
            line
        };
        let others = altered(|line| line["quest"] = json!("QEST-20261107-OTHER1"));
        let wrens = altered(|line| line["from"] = json!("wren"));
        let undated = altered(|line| {
            line.as_object_mut().expect("a line").remove("at");
        });
        let after = makers_line("2026-12-05T11:50:01Z");
        let lines = vec![
            makers_line("2026-12-05T11:40:00Z"),
            makers_line("2026-12-05T11:50:00Z"),
            makers_line("2026-12-05T11:45:00Z"),
            after.clone(),
            others.clone(),
            wrens.clone(),
            undated.clone(),
        ];
        let mut told = BTreeMap::from([("kestrel".to_owned(), lines)]);
        assert_eq!(
            super::told_after(&mut told, QUEST, "tern", taken_back),
            Some(taken_back),
            "those ordered before the quest was taken back and the one ordered as it was \
             are taken out, and the newest of them, neither first nor last, is when it \
             answers"
        );
        assert_eq!(
            told["kestrel"],
            [after, others, wrens, undated],
            "one ordered after it stays, as does one of another quest or room, and one of \
             no time, which is no word either way"
        );
    }

    #[test]
    fn a_told_carry_lets_an_arrival_only_as_it_was_ordered() {
        let otherwise = Err(format!(
            "the carry of {QUEST} from tern that the end that made skiff told of wasn't ordered as this \
             arrival says it was, by whom or why"
        ));
        let persons = || vec![makers_line("2026-12-05T11:55:00Z")];
        let cells = || {
            let mut line = makers_line("2026-12-05T11:55:00Z");
            line["by"] = json!("wcjqsg");
            line["why"] = json!("it needs the lens");
            vec![line]
        };
        let kestrel = Ok("kestrel".to_owned());
        let lens = arrival_as(Some(("WCJQSG", "it needs the lens")));
        assert_eq!(let_by("kestrel", persons(), &arrival_as(None)), kestrel);
        assert_eq!(
            let_by("kestrel", cells(), &lens),
            kestrel,
            "a cell's, in whichever case its address is written"
        );
        assert_eq!(
            let_by("kestrel", persons(), &lens),
            otherwise,
            "the person's carry lets no arrival that says a cell ordered it"
        );
        assert_eq!(
            let_by("kestrel", cells(), &arrival_as(None)),
            otherwise,
            "a cell's carry lets none that reads as the person's"
        );
        let another = arrival_as(Some(("OTHER1", "it needs the lens")));
        assert_eq!(let_by("kestrel", cells(), &another), otherwise);
        let reason = arrival_as(Some(("WCJQSG", "it needs more")));
        assert_eq!(let_by("kestrel", cells(), &reason), otherwise);
    }

    // Round 1 (2026-11-20): an ordered carry's every start, the quest's
    // own trees' too, reads back as the arrival it is, and one shaped
    // otherwise by a single word reads as none.
    #[test]
    fn an_ordered_arrival_is_read_from_its_start_word_for_word() {
        let ordered = Ordered {
            by: "WCJQSG".to_owned(),
            why: "it needs the lens".to_owned(),
        };
        let done = |session: &str| Done {
            session: session.to_owned(),
            started_before: None,
        };
        for session in ["s-busy01", QUEST] {
            let start = super::arriving(QUEST, "skiff", "tern", &done(session), Some(&ordered));
            // A launcher that makes sessions by a road of its own, as a
            // room's does, reads an arrival by the place of each word
            // (PROTOCOL.md, Carrying A Quest), so each stays where it is
            // (KP0L6A 8d060ae6, 9R6RA6 b3a59ea5).
            let placed: Vec<&str> = start.command.iter().map(String::as_str).collect();
            assert_eq!(
                (&placed[..2], &placed[3..7], &placed[8..]),
                (
                    &["sh", "-c"][..],
                    &["pi-carry", QUEST, "skiff", session][..],
                    &["WCJQSG", "it needs the lens"][..]
                ),
                "{session}'s words, each in its place"
            );
            assert!(
                placed[7].starts_with("[Automated message"),
                "{session}'s first prompt, which never reads as an option or a file"
            );
            assert_eq!(
                super::ordered_arrival(&start.command),
                Some(super::OrderedArrival {
                    arrives: super::Arrives {
                        quest: QUEST,
                        from: "skiff",
                        session,
                    },
                    by: "WCJQSG",
                    why: "it needs the lens",
                }),
                "{session}'s arrival reads back"
            );
            let mut other = start.command.clone();
            other[2] = other[2].replace("--why=", "--reason=");
            assert_eq!(
                super::ordered_arrival(&other),
                None,
                "{session}'s, a word off"
            );
            // Pi takes word 7 as its first prompt, so one of the cell's
            // own choosing is other work, however right the script.
            let mut prompted = start.command.clone();
            prompted[7] = "build the whole thing".to_owned();
            assert_eq!(
                super::ordered_arrival(&prompted),
                None,
                "{session}'s, told something else"
            );
            let unordered = super::arriving(QUEST, "skiff", "tern", &done(session), None);
            assert_eq!(
                super::ordered_arrival(&unordered.command),
                None,
                "{session}'s, unordered"
            );
            let arrives = super::Arrives {
                quest: QUEST,
                from: "skiff",
                session,
            };
            assert_eq!(
                unordered_arrival(&unordered.command),
                Some(arrives),
                "{session}'s unordered arrival reads back as one"
            );
            assert_eq!(
                unordered_arrival(&start.command),
                None,
                "{session}'s, ordered"
            );
            let mut prompted = unordered.command.clone();
            prompted[7] = "build the whole thing".to_owned();
            assert_eq!(
                unordered_arrival(&prompted),
                None,
                "{session}'s unordered, told something else"
            );
        }
    }

    #[test]
    fn a_quest_is_carried_step_by_step_with_its_sessions_here() {
        let mut realm = realm();
        let (done, lines) = carried(&mut realm, "tern");
        let done = done.expect("carried");
        assert_eq!(
            steps(&lines),
            [
                "find doing",
                "find done",
                "push doing",
                "push done",
                "share doing",
                "share done",
                "start doing",
                "start done",
                "close doing",
                "close done",
                "answer doing",
                "answer done"
            ],
            "each step said as it begins and as it ends: {lines:?}"
        );
        let told: Vec<&str> = realm.steered.iter().map(|(at, _)| at.as_str()).collect();
        assert_eq!(
            told,
            ["BUSY01", "NAPS02"],
            "only those of the quest here that can carry"
        );
        assert_eq!(realm.steered[0].1["act"], "carry", "told to carry");
        assert_eq!(realm.steered[0].1["to"], "tern", "to the machine named");
        assert_eq!(
            realm.rest.as_deref(),
            Some("QEST-20261107-HARBOR tern"),
            "pi-carry takes what no session carried"
        );
        assert_eq!(realm.shared, [QUEST], "shared once, after the push");
        assert_eq!(
            realm.started.len(),
            4,
            "each carried session starts there, and the quest's trees arrive"
        );
        // After the sessions told, and before those found only after the
        // ask, as start_each orders them.
        let trees = &realm.started[2];
        assert_eq!(
            &trees.command[3..7],
            [PI_CARRY, QUEST, "skiff", QUEST],
            "the quest's own trees arrive by its done file"
        );
        assert!(
            !trees.command[2].contains("exec pi"),
            "and no session starts for them: {}",
            trees.command[2]
        );
        assert_eq!(super::arrives(&trees.command), None, "so none arrives");
        let first = &realm.started[0];
        assert!(
            matches!(first.work.needs.as_slice(), [Need::Machine(on)] if on == "tern"),
            "on the machine named: {:?}",
            first.work.needs
        );
        assert_eq!(
            &first.command[3..],
            [
                PI_CARRY,
                QUEST,
                "skiff",
                "s-busy01",
                &super::carry_on("skiff")
            ],
            "arriving with its own session, told to carry on, its folder left to pi-carry"
        );
        assert!(
            first.command[2].starts_with("pi-carry arrive"),
            "arrives before pi starts"
        );
        assert_eq!(
            super::arrives(&first.command),
            Some(super::Arrives {
                quest: QUEST,
                from: "skiff",
                session: "s-busy01",
            }),
            "its start says which session arrives, from where"
        );
        assert_eq!(done.machine, "tern", "said where it went");
        let addresses: Vec<&str> = done
            .sessions
            .iter()
            .map(|one| one.address.as_str())
            .collect();
        assert_eq!(
            addresses,
            ["BUSY01", "NAPS02", "s-gone"],
            "each session by its address here, and not the quest's trees"
        );
        assert_eq!(
            done.sessions[0].attach,
            ["mycelium", "attach", "h0"],
            "with words to join it"
        );
    }

    /// How long each line said its step took, as "push 2300", for each
    /// that said.
    fn timed(lines: &[Value]) -> Vec<String> {
        lines
            .iter()
            .filter_map(|line| {
                Some(format!(
                    "{} {}",
                    line["step"].as_str()?,
                    line["ms"].as_u64()?
                ))
            })
            .collect()
    }

    #[test]
    fn each_step_of_a_carry_says_how_long_it_took_and_its_last_line_sums_them() {
        let mut realm = realm();
        let (done, lines) = carried(&mut realm, "tern");
        let done = done.expect("carried");
        // The two sessions told carry at once, so the push waits no look
        // for them; pi-carry takes the rest, and four start there.
        let starts = u64::try_from(realm.started.len()).expect("a few") * 1_500;
        assert_eq!(
            timed(&lines),
            [
                "find 0".to_owned(),
                "push 300".to_owned(),
                "share 700".to_owned(),
                format!("start {starts}"),
                "close 0".to_owned(),
                "answer 0".to_owned(),
            ],
            "each step's time on the line that says it finished, and only there: {lines:?}"
        );
        assert!(
            lines
                .iter()
                .filter(|line| line["state"] == "doing")
                .all(|line| line.get("ms").is_none()),
            "a step begun says no time"
        );
        assert_eq!(
            done.steps,
            [
                ("find", 0),
                ("push", 300),
                ("share", 700),
                ("start", starts),
                ("close", 0),
                ("answer", 0)
            ]
            .map(|(step, ms)| Took {
                step: step.to_owned(),
                ms
            }),
            "the last line holds each step's"
        );
        assert_eq!(done.ms, 1_000 + starts, "and the whole carry's");
        assert_eq!(
            serde_json::to_value(&done).expect("a line")["steps"][1],
            json!({"step": "push", "ms": 300}),
            "as the line says it"
        );
    }

    #[test]
    fn a_step_said_only_once_finished_is_timed_from_the_step_before() {
        let passed = Rc::new(Cell::new(Duration::ZERO));
        let clock: Clock = {
            let (began, passed) = (Instant::now(), Rc::clone(&passed));
            Box::new(move || began + passed.get())
        };
        let mut lines = Vec::new();
        let mut say = |line: &Value| lines.push(line.clone());
        let mut said = Saying::new(&mut say, clock);
        passed.set(Duration::from_millis(40));
        said.line(Step::Find, Stood::Done, "found".to_owned());
        passed.set(Duration::from_millis(100));
        said.line(Step::Push, Stood::Failed, "refused".to_owned());
        drop(said);
        assert_eq!(
            timed(&lines),
            ["find 40", "push 60"],
            "neither said it was doing anything, yet each says its time, the \
             failed one too: {lines:?}"
        );
    }

    #[test]
    fn a_step_waited_on_is_timed_from_its_first_line_to_its_last() {
        let mut realm = realm();
        // Neither told carries at once: the push looks twice before
        // patience runs out, and fails.
        realm.carries.clear();
        realm.patience = 2;
        let (done, lines) = carried(&mut realm, "tern");
        assert_eq!(done, Err(Failed { step: Step::Push }));
        assert_eq!(
            timed(&lines),
            ["find 0", "push 4000"],
            "the failed push took both looks, though it said it was waiting between: {lines:?}"
        );
    }

    /// Runs a carried session's arrival as the shell there would, with
    /// `pi-carry` and `pi` stood in for under `home`: `pi-carry arrive`
    /// exiting as `arrives` says and `pi-carry where` printing `where`,
    /// or failing where it names none; `pi` writing its folder, its words
    /// and the quest it's told to load to `ran`, and its first prompt, the
    /// words after `--`, to `told`. The session ran in `~/checkout/src`
    /// where it left, which is here too, and no tree brought; its done
    /// file, as an older harness wrote it, names no fence.
    fn arrive(home: &std::path::Path, where_: Option<&str>, arrives: bool) -> Option<String> {
        arrive_fenced(home, where_, arrives, (Some(""), None))
    }

    /// The same, with `pi-carry fence` printing `fence`, or failing where
    /// it's none, the node starting it with `PI_SANDBOX` as `node` says,
    /// and `pi` writing the `PI_SANDBOX` it started under, or `unset`, to
    /// `sandbox`.
    fn arrive_fenced(
        home: &std::path::Path,
        where_: Option<&str>,
        arrives: bool,
        (fence, node): (Option<&str>, Option<&str>),
    ) -> Option<String> {
        let bin = home.join("bin");
        std::fs::create_dir_all(&bin).expect("bin");
        let ran = home.join("ran");
        let stand_in = |name: &str, body: &str| {
            crate::stand_in::program(&bin.join(name), &format!("#!/bin/sh\n{body}\n"));
        };
        std::fs::create_dir_all(home.join("checkout/src")).expect("a checkout");
        stand_in(
            PI_CARRY,
            &format!(
                "case \"$1\" in arrive) exit {} ;; where) {} ;; fence) {} ;; *) exit 2 ;; esac",
                if arrives { 0 } else { 3 },
                where_.map_or_else(|| "exit 1".to_owned(), |at| format!("echo '{at}'")),
                fence.map_or_else(|| "exit 1".to_owned(), |kind| format!("echo '{kind}'")),
            ),
        );
        stand_in(
            "pi",
            &format!(
                "echo \"$(pwd) $1 $2 for $QUEST_WORKFLOW_AUTOLOAD_ID\" > {}; \
                 echo \"${{PI_SANDBOX-unset}}\" > {}; \
                 [ \"$3\" = -- ] && printf '%s' \"$4\" > {}",
                ran.display(),
                home.join("sandbox").display(),
                home.join("told").display()
            ),
        );
        let one = Done {
            session: "s-busy01".to_owned(),
            started_before: None,
        };
        let start = super::arriving(QUEST, "skiff", "tern", &one, None);
        let path = format!(
            "{}:{}",
            bin.display(),
            std::env::var("PATH").unwrap_or_default()
        );
        let mut start = {
            let mut command = std::process::Command::new(&start.command[0]);
            command
                .args(&start.command[1..])
                .env("HOME", home)
                .env("PATH", path)
                .env_remove("PI_SANDBOX");
            command
        };
        if let Some(node) = node {
            start.env("PI_SANDBOX", node);
        }
        start.status().expect("the shell runs");
        std::fs::read_to_string(ran)
            .ok()
            .map(|said| said.trim().to_owned())
    }

    #[test]
    fn a_carried_session_starts_where_its_arrival_says_once_it_has_arrived() {
        let home = tempfile::tempdir().expect("a home");
        let home = home.path().canonicalize().expect("its path");
        let tree = home.join("src/harbour");
        std::fs::create_dir_all(&tree).expect("a tree");
        let tree = tree.display().to_string();
        assert_eq!(
            arrive(&home, Some(&tree), true),
            Some(format!("{tree} --session s-busy01 for {QUEST}")),
            "in the folder pi-carry says it arrived in, its quest loaded"
        );
        std::fs::remove_file(home.join("ran")).expect("forgotten");
        assert_eq!(
            arrive(&home, Some(&tree), false),
            None,
            "never once its arrival failed"
        );
        assert_eq!(
            arrive(&home, None, true),
            None,
            "nor when pi-carry names no folder"
        );
    }

    #[test]
    fn a_carried_session_never_enters_a_folder_no_tree_brought() {
        let home = tempfile::tempdir().expect("a home");
        let home = home.path().canonicalize().expect("its path");
        let scratch = home.join("quest-workspace").join(QUEST);
        std::fs::create_dir_all(&scratch).expect("its scratch");
        let scratch = scratch.display().to_string();
        assert_eq!(
            arrive(&home, Some(&scratch), true),
            Some(format!("{scratch} --session s-busy01 for {QUEST}")),
            "its checkout is here, but no tree brought it, so it arrives in its scratch"
        );
        std::fs::remove_file(home.join("ran")).expect("forgotten");
        let missing = home.join("src/never-brought");
        assert_eq!(
            arrive(&home, Some(&missing.display().to_string()), true),
            None,
            "and nothing starts in a folder that isn't there"
        );
        assert!(!missing.exists(), "which is never made");
    }

    #[test]
    fn a_carried_session_is_told_to_carry_on_where_it_left_off() {
        let home = tempfile::tempdir().expect("a home");
        let home = home.path().canonicalize().expect("its path");
        let at = home.display().to_string();
        arrive(&home, Some(&at), true).expect("pi started");
        let told = std::fs::read_to_string(home.join("told")).unwrap_or_default();
        assert_eq!(
            told,
            "[Automated message, no human input: pi-carry carried this session here \
             from skiff.] Carry on from where you left off: your plan's next open item.",
            "its first prompt says where it came from and sets it to work, \
             so it never sits idle until a message wakes it"
        );
    }

    #[test]
    fn a_carried_session_starts_in_the_fence_it_ran_in() {
        let home = tempfile::tempdir().expect("a home");
        let home = home.path().canonicalize().expect("its path");
        let at = home.display().to_string();
        let sandbox = || {
            std::fs::read_to_string(home.join("sandbox"))
                .map(|said| said.trim().to_owned())
                .unwrap_or_default()
        };
        for kind in ["strict", "fence", "off"] {
            arrive_fenced(&home, Some(&at), true, (Some(kind), None)).expect("pi started");
            assert_eq!(sandbox(), kind, "pi starts as the done file says it ran");
        }
        arrive_fenced(&home, Some(&at), true, (Some(""), None)).expect("pi started");
        assert_eq!(
            sandbox(),
            "unset",
            "a done file naming no fence leaves pi as the node starts it"
        );
        for (node, done, starts) in [
            ("strict", "off", "strict"),
            ("strict", "fence", "strict"),
            ("strict", "", "strict"),
            ("fence", "off", "fence"),
            ("fence", "", "fence"),
            ("fence", "strict", "strict"),
        ] {
            arrive_fenced(&home, Some(&at), true, (Some(done), Some(node))).expect("pi started");
            assert_eq!(
                sandbox(),
                starts,
                "the tighter of the node's fence ({node}) and the done file's ({done:?})"
            );
        }
        std::fs::remove_file(home.join("ran")).expect("forgotten");
        assert_eq!(
            arrive_fenced(&home, Some(&at), true, (None, None)),
            None,
            "and none starts where its fence can't be told, rather than start looser"
        );
    }

    #[test]
    fn a_machine_out_of_reach_or_this_one_is_refused_before_anything_moves() {
        for to in ["lighthouse", "skiff"] {
            let mut realm = realm();
            let (done, lines) = carried(&mut realm, to);
            assert_eq!(done, Err(Failed { step: Step::Find }), "{to} is refused");
            assert_eq!(
                steps(&lines),
                ["find doing", "find failed"],
                "{to}: {lines:?}"
            );
            assert!(
                realm.steered.is_empty() && realm.shared.is_empty(),
                "{to}: nothing moved"
            );
        }
    }

    // KP0L6A's a4e80d38, 8 December 2026: a carry to the machine it
    // was asked on answered "QUEST is on skiff already" wherever the
    // quest's sessions ran, which was false of one whose sessions run
    // on a room, and stopped the person who typed it.
    #[test]
    fn a_carry_to_this_machine_says_where_the_quests_sessions_run() {
        let on = |machines: &[&str]| {
            let mut realm = realm();
            realm
                .sessions
                .retain(|one| machines.contains(&one.machine.as_str()));
            let (done, lines) = carried(&mut realm, "skiff");
            assert_eq!(done, Err(Failed { step: Step::Find }), "{machines:?}");
            last_said(&lines)
        };
        assert_eq!(
            on(&["skiff"]),
            format!("{QUEST}'s sessions run on skiff already, so there's nothing to carry"),
            "where they run here, it says so and that nothing is to do"
        );
        assert_eq!(
            on(&["tern"]),
            format!(
                "{QUEST}'s sessions run on tern, so skiff has nothing of it to carry; \
                 where the person works on skiff, `mycelium carry {QUEST} --to skiff` \
                 typed there in their own login asks tern to carry it back"
            ),
            "where they run on one other machine, it says which and what asks it back"
        );
        assert_eq!(
            on(&["skiff", "tern"]),
            format!(
                "{QUEST}'s sessions run on skiff and tern, so which machine to carry it \
                 from can't be told"
            ),
            "where they run on more than one, it names them"
        );
        assert_eq!(
            on(&[]),
            format!(
                "no session of {QUEST} runs on any machine in reach, so there's nothing \
                 to carry"
            ),
            "and where they run nowhere, it says so"
        );
    }

    #[test]
    fn a_worker_that_takes_no_carries_is_refused_before_anything_moves() {
        let mut realm = Realm {
            lent: [("tern".to_owned(), Lent::TakesNone)].into(),
            ..realm()
        };
        let (done, lines) = carried(&mut realm, "tern");
        assert_eq!(done, Err(Failed { step: Step::Find }), "refused");
        assert_eq!(
            lines.last().and_then(|line| line["said"].as_str()),
            Some(ground::takes_none("tern").as_str()),
            "saying why: {lines:?}"
        );
        assert!(
            realm.steered.is_empty() && realm.shared.is_empty() && realm.started.is_empty(),
            "nothing moved"
        );
    }

    #[test]
    fn a_worker_that_takes_carries_is_given_the_quest_as_it_is_shared() {
        let mut worker = Realm {
            lent: [("tern".to_owned(), Lent::TakesCarries)].into(),
            ..realm()
        };
        let (done, _) = carried(&mut worker, "tern");
        done.expect("carried");
        assert_eq!(worker.shared, [QUEST], "shared once");
        assert_eq!(worker.given, ["tern"], "and given to the worker alone");
        let mut own = realm();
        carried(&mut own, "tern").0.expect("carried");
        assert!(
            own.given.is_empty(),
            "one of the person's own is given nothing"
        );
    }

    #[test]
    fn a_session_that_never_carries_stops_the_carry_before_its_share() {
        let mut realm = Realm {
            carries: ["s-busy01"].map(str::to_owned).into(),
            ..realm()
        };
        let (done, lines) = carried(&mut realm, "tern");
        assert_eq!(
            done,
            Err(Failed { step: Step::Push }),
            "it fails at the push"
        );
        let said = last_said(&lines);
        assert!(
            said.contains("NAPS02"),
            "naming the one that didn't: {said}"
        );
        assert!(
            realm.shared.is_empty() && realm.started.is_empty(),
            "nothing shared or started"
        );
        assert!(
            realm.cells.contains("s-naps02"),
            "and the slow one keeps its cell, since it may still be carrying: {:?}",
            realm.cells
        );
    }

    #[test]
    fn a_session_started_there_that_never_runs_fails_the_carry() {
        // 27 November: a carry onto a room was held there, but its
        // arrival exited at once, as the room had no pi-carry, so its
        // session ran nowhere.
        let mut realm = Realm {
            silent: ["s-naps02"].map(str::to_owned).into(),
            ..realm()
        };
        let (done, lines) = carried(&mut realm, "tern");
        assert_eq!(
            done,
            Err(Failed { step: Step::Answer }),
            "a start there isn't a carry until the session runs there"
        );
        let said = last_said(&lines);
        assert!(
            said.contains("NAPS02") && !said.contains("BUSY01"),
            "naming the one that doesn't run, not one that does: {said}"
        );
        assert!(
            said.contains("mycelium attach h1"),
            "with how to join its start, to see why: {said}"
        );
    }

    #[test]
    fn a_start_with_no_record_there_at_the_deadline_may_still_be_arriving() {
        // Its trees may take longer than the answer waits, and nothing
        // here tells a held start that lives from one that went.
        let mut realm = Realm {
            silent: ["s-naps02"].map(str::to_owned).into(),
            ..realm()
        };
        let (done, lines) = carried(&mut realm, "tern");
        assert_eq!(
            done,
            Err(Failed { step: Step::Answer }),
            "still failed, as it can't be said to run"
        );
        let said = last_said(&lines);
        assert!(
            said.contains(
                "NAPS02 started on tern but isn't running there yet, and may still be arriving"
            ),
            "said to be maybe arriving, not gone: {said}"
        );
        assert!(
            said.contains("so look again with `mycelium sessions`"),
            "with how to look again: {said}"
        );
    }

    #[test]
    fn a_look_that_fails_while_waiting_for_the_starts_is_one_more_wait() {
        let mut slow = Realm {
            unread: 2,
            ..realm()
        };
        let (done, lines) = carried(&mut slow, "tern");
        assert!(
            done.is_ok(),
            "carried, the third look seeing both run: {lines:?}"
        );

        let mut unanswering = Realm {
            unread: 10,
            ..realm()
        };
        let (done, lines) = carried(&mut unanswering, "tern");
        assert_eq!(done, Err(Failed { step: Step::Answer }));
        let said = last_said(&lines);
        assert!(
            said.contains("NAPS02 started on tern but isn't running there yet")
                && said
                    .contains("the last look at what runs failed: the node didn't answer in time"),
            "each start named, and why the looks saw none: {said}"
        );
    }

    // Our round on #612 (2026-11-29, F46): no look read a record and then
    // failed, so judging by a look that read, not the one that failed, was
    // never pinned. One look reads here, so this can't tell the last that
    // read from the first.
    #[test]
    fn a_look_that_fails_after_one_that_read_is_judged_by_the_one_that_read() {
        let mut realm = Realm {
            ended_there: ["s-naps02"].map(str::to_owned).into(),
            reads_then_unread: Some(1),
            ..realm()
        };
        let (done, lines) = carried(&mut realm, "tern");
        assert_eq!(done, Err(Failed { step: Step::Answer }));
        let said = last_said(&lines);
        assert!(
            said.contains("NAPS02 started on tern but its pi there has ended")
                && said
                    .contains("the last look at what runs failed: the node didn't answer in time"),
            "judged by the look that read, and the look that failed said: {said}"
        );
    }

    #[test]
    fn a_node_stopping_while_the_starts_are_waited_for_says_it_stopped() {
        let mut realm = Realm {
            silent: ["s-naps02"].map(str::to_owned).into(),
            node: Node::Stops,
            ..realm()
        };
        let (done, lines) = carried(&mut realm, "tern");
        assert_eq!(done, Err(Failed { step: Step::Answer }));
        let said = last_said(&lines);
        assert!(
            said.contains(
                "NAPS02 started on tern, but this machine's node stopped before it could see \
                 them run"
            ),
            "the stop said, not a start that never ran: {said}"
        );
    }

    #[test]
    fn a_carry_that_started_no_session_looks_for_none() {
        let none = json!({});
        let mut realm = Realm {
            sessions: vec![session("THERE3", "tern", QUEST, "idle", &none)],
            rest_trees_alone: true,
            unread: 10,
            ..realm()
        };
        let (done, lines) = carried(&mut realm, "tern");
        assert!(
            done.is_ok(),
            "a look that would fail is never taken: {lines:?}"
        );
        assert_eq!(last_said(&lines), "no session started there");
    }

    #[test]
    fn a_start_that_never_runs_is_joined_by_words_a_shell_reads_whole() {
        let mut realm = Realm {
            silent: ["s-naps02"].map(str::to_owned).into(),
            attach_also: ["--realm", "the home realm", "it's"]
                .map(str::to_owned)
                .into(),
            ..realm()
        };
        let (done, lines) = carried(&mut realm, "tern");
        assert_eq!(done, Err(Failed { step: Step::Answer }));
        let said = last_said(&lines);
        assert!(
            said.contains(r"`mycelium attach h1 --realm 'the home realm' 'it'\''s'`"),
            "each word quoted for a shell, so the line pasted joins the start: {said}"
        );
        assert!(
            said.contains("tern's node log"),
            "and where to look once its start has gone, as an arrival that exits takes it: \
             {said}"
        );
    }

    #[test]
    fn a_start_that_never_runs_is_joined_by_words_escaped_for_the_log() {
        // The words are the far node's to choose, and the line goes to
        // this node's log, so none can pass as its own words there.
        let mut realm = Realm {
            silent: ["s-naps02"].map(str::to_owned).into(),
            attach_also: ["\u{1b}[2J", "\u{202e}x"].map(str::to_owned).into(),
            ..realm()
        };
        let (done, lines) = carried(&mut realm, "tern");
        assert_eq!(done, Err(Failed { step: Step::Answer }));
        let said = last_said(&lines);
        assert!(
            !said.contains(['\u{1b}', '\u{202e}']),
            "neither a control nor a mark turning the line shows as itself: {said:?}"
        );
        assert!(
            said.contains(r"`mycelium attach h1 '\u{1b}[2J' '\u{202e}x'`"),
            "each quoted for a shell, then escaped, not dropped: {said}"
        );
    }

    #[test]
    fn a_session_whose_record_there_has_ended_fails_the_carry_pointing_at_the_node_log() {
        let mut realm = Realm {
            ended_there: ["s-naps02"].map(str::to_owned).into(),
            ..realm()
        };
        let (done, lines) = carried(&mut realm, "tern");
        assert_eq!(
            done,
            Err(Failed { step: Step::Answer }),
            "a session there that has ended doesn't run there"
        );
        let said = last_said(&lines);
        assert!(
            said.contains("NAPS02") && !said.contains("BUSY01"),
            "naming the one that ended, not one running there: {said}"
        );
        assert!(
            !said.contains("attach") && said.contains("tern's node log"),
            "its start went as its pi ended there, so only the log there says why: {said}"
        );
    }

    // Our stack round on #559 (2026-11-28, #577 F1): a record there out
    // of reach was named as a pi that ended, sending whoever read it to a
    // log that says nothing of it.
    #[test]
    fn a_session_out_of_reach_there_is_named_as_one_whose_running_cant_be_told() {
        let mut realm = Realm {
            unreachable_there: ["s-naps02"].map(str::to_owned).into(),
            ..realm()
        };
        let (done, lines) = carried(&mut realm, "tern");
        assert_eq!(done, Err(Failed { step: Step::Answer }));
        let said = last_said(&lines);
        assert!(
            said.contains("NAPS02") && !said.contains("BUSY01"),
            "naming the one out of reach, not one running there: {said}"
        );
        assert!(
            said.contains("tern is out of reach")
                && !said.contains("has ended")
                && said.contains("mycelium attach h1"),
            "as out of reach, not ended, with how to join its start once tern is back: {said}"
        );
    }

    // Our stack round on #559 (2026-11-28, F32): a session seen running
    // has arrived, whatever a later look reads of it.
    #[test]
    fn a_session_seen_running_on_any_look_has_run_there() {
        let mut realm = Realm {
            flapping: [("s-busy01", 0), ("s-naps02", 1)]
                .map(|(id, parity)| (id.to_owned(), parity))
                .into(),
            ..realm()
        };
        let (done, lines) = carried(&mut realm, "tern");
        assert!(
            done.is_ok(),
            "each ran there on a look of its own, though never both on one: {}",
            last_said(&lines)
        );
    }

    #[test]
    fn a_session_found_running_on_another_machine_fails_the_carry() {
        let mut realm = Realm {
            astray: ["s-naps02"].map(str::to_owned).into(),
            ..realm()
        };
        let (done, lines) = carried(&mut realm, "tern");
        assert_eq!(
            done,
            Err(Failed { step: Step::Answer }),
            "a session runs there only on the machine it was started on"
        );
        let said = last_said(&lines);
        assert!(
            said.contains("NAPS02") && !said.contains("BUSY01"),
            "naming the one running elsewhere, not one running there: {said}"
        );
    }

    #[test]
    fn a_session_parked_there_has_run_there() {
        let mut realm = Realm {
            parked_there: ["s-naps02"].map(str::to_owned).into(),
            ..realm()
        };
        let (done, lines) = carried(&mut realm, "tern");
        assert!(
            done.is_ok(),
            "only a pi that took the session up parks it, so it ran there: {lines:?}"
        );
    }

    // Our Mac round on #600 (r2 F17): a session parked there was counted
    // among those running there, though it runs no more.
    #[test]
    fn a_session_parked_there_is_said_apart_from_those_running() {
        let mut realm = Realm {
            parked_there: ["s-naps02"].map(str::to_owned).into(),
            ..realm()
        };
        let (_, lines) = carried(&mut realm, "tern");
        assert_eq!(
            last_said(&lines),
            "2 sessions running on tern, 1 parked there",
            "how many run there and how many a pi there parked"
        );
    }

    #[test]
    fn a_park_left_from_before_the_start_hasnt_run_there() {
        let mut realm = Realm {
            parked_before: ["s-naps02"].map(str::to_owned).into(),
            ..realm()
        };
        let (done, lines) = carried(&mut realm, "tern");
        assert_eq!(
            done,
            Err(Failed { step: Step::Answer }),
            "a park under an earlier hold is no pi this start took up: {lines:?}"
        );
        let said = last_said(&lines);
        assert!(
            said.contains("NAPS02") && !said.contains("BUSY01"),
            "naming the one parked from before, not one running there: {said}"
        );
    }

    // Our Mac round on #600 (F24, F29, F39): a park left from before reads
    // as ended through another machine's link, so it was said as a pi of
    // this start that had ended, with no way to join the start.
    #[test]
    fn a_park_left_from_before_the_start_is_said_as_still_arriving() {
        let mut realm = Realm {
            parked_before: ["s-naps02"].map(str::to_owned).into(),
            ..realm()
        };
        let (_, lines) = carried(&mut realm, "tern");
        let said = last_said(&lines);
        assert!(
            said.contains("isn't running there yet")
                && !said.contains("has ended")
                && said.contains("`mycelium attach h1`"),
            "a park under an earlier hold says nothing of this start, so it may still be \
             arriving, and its start can be joined: {said}"
        );
    }

    // Our round on #622 (F8): a pi of an earlier stay there that ended
    // says nothing of this start, yet it was said as this start's pi
    // having ended, sending whoever read it to a log of another start.
    #[test]
    fn an_end_left_from_before_the_start_is_said_as_still_arriving() {
        let mut realm = Realm {
            ended_before: ["s-naps02"].map(str::to_owned).into(),
            ..realm()
        };
        let (done, lines) = carried(&mut realm, "tern");
        assert_eq!(
            done,
            Err(Failed { step: Step::Answer }),
            "an end under an earlier hold is no pi this start took up: {lines:?}"
        );
        let said = last_said(&lines);
        assert!(
            said.contains("NAPS02")
                && said.contains("isn't running there yet")
                && !said.contains("has ended")
                && said.contains("`mycelium attach h1`"),
            "an end under an earlier hold says nothing of this start, so it may still be \
             arriving, and its start can be joined: {said}"
        );
    }

    #[test]
    fn a_session_there_at_its_address_alone_fails_the_carry() {
        // Its address there is the one it went by here; only its id
        // tells it from another session at that address.
        let mut realm = Realm {
            misnamed: ["s-naps02"].map(str::to_owned).into(),
            ..realm()
        };
        let (done, lines) = carried(&mut realm, "tern");
        assert_eq!(
            done,
            Err(Failed { step: Step::Answer }),
            "a session runs there by its id, not by the address it went by"
        );
        let said = last_said(&lines);
        assert!(
            said.contains("NAPS02") && !said.contains("BUSY01"),
            "naming the one there at its address under another id: {said}"
        );
    }

    #[test]
    fn a_carry_that_starts_only_the_quests_own_trees_skips_its_answer() {
        let none = json!({});
        let mut realm = Realm {
            sessions: vec![
                session("THERE3", "tern", QUEST, "idle", &none),
                session("OTHER4", "skiff", "QEST-20261107-OTHERS", "idle", &none),
            ],
            rest_trees_alone: true,
            ..realm()
        };
        let (done, lines) = carried(&mut realm, "tern");
        let done = done.expect("carried, its trees started there");
        assert_eq!(
            arrivals(&realm.started),
            [QUEST],
            "its trees alone start there"
        );
        assert!(done.sessions.is_empty(), "and no session: {done:?}");
        let stood = steps(&lines);
        assert!(
            stood.contains(&"close skipped".to_owned())
                && stood.contains(&"answer skipped".to_owned()),
            "neither a session here to end nor one there to wait for: {lines:?}"
        );
        assert_eq!(last_said(&lines), "no session started there");
    }

    #[test]
    fn a_session_started_there_is_waited_for_until_it_runs() {
        let mut realm = Realm { slow: 2, ..realm() };
        let (done, lines) = carried(&mut realm, "tern");
        let done = done.expect("carried, once each runs there");
        assert_eq!(
            done.sessions.len(),
            3,
            "each told, and the one found after: {done:?}"
        );
        assert_eq!(
            last_said(&lines),
            "3 sessions running on tern",
            "said once each runs there"
        );
    }

    #[test]
    fn a_session_started_there_is_waited_for_after_a_close_that_spent_the_wait() {
        // A busy session may spend the whole wait finishing its turn
        // here, and its start there still needs a moment to run. Each
        // patience is just what its step needs, so a fresh wait given
        // before the close, which it would then spend, fails the close.
        let mut realm = Realm {
            patience: 2,
            afresh: 1,
            ends_after: 2,
            slow: 4,
            ..realm()
        };
        let (done, lines) = carried(&mut realm, "tern");
        let done = done.expect("carried, once each runs there");
        assert_eq!(
            realm.looks, 5,
            "three looks until the sessions here end, two until they run there: {lines:?}"
        );
        assert_eq!(
            done.sessions.len(),
            3,
            "each told, and the one found after: {done:?}"
        );
        assert_eq!(
            last_said(&lines),
            "3 sessions running on tern",
            "said once each runs there"
        );
    }

    #[test]
    fn a_session_still_running_here_after_it_carried_is_said() {
        let mut realm = Realm {
            ends: false,
            ..realm()
        };
        let (done, lines) = carried(&mut realm, "tern");
        assert_eq!(
            done,
            Err(Failed { step: Step::Close }),
            "it fails at the close"
        );
        let said = last_said(&lines);
        assert!(
            said.contains("BUSY01"),
            "naming the one still running: {said}"
        );
        assert_eq!(
            realm.started.len(),
            4,
            "what started there, the quest's own trees' arrival too, stays started"
        );
    }

    #[test]
    fn an_ordered_carry_arrives_carried_by_its_orchestrator_for_its_reason() {
        let mut unproved = realm();
        let mut realm = Realm {
            by: Some("WCJQSG".to_owned()),
            ..realm()
        };
        let (done, lines) = ordered(&mut realm);
        done.expect("carried");
        assert_eq!(
            realm.steered[0].1,
            json!({"act": "ordered-carry", "to": "tern", "why": "it needs the camera"}),
            "each session told by the act only its orchestrator may order, \
             saying nothing of who, which the node stamps: {lines:?}"
        );
        for start in &realm.started {
            assert_eq!(
                &start.command[8..],
                ["WCJQSG", "it needs the camera"],
                "each arrival, the quest's own trees' too, carried by the orchestrator \
                 the node proved, for its reason"
            );
            assert!(
                start.command[2].contains(r#"--by="$5" --why="$6""#),
                "which pi-carry arrive is told: {}",
                start.command[2]
            );
        }
        let (done, lines) = ordered(&mut unproved);
        assert_eq!(
            done,
            Err(Failed { step: Step::Push }),
            "a node that doesn't say who ordered it carries nothing"
        );
        assert!(
            unproved.started.is_empty(),
            "and nothing arrives as anyone's: {lines:?}"
        );
    }

    /// Carries on, as the node does, the carry of HARBOR's `session` from
    /// skiff to tern it asked of itself, once told, ordered by `by`.
    fn told(
        realm: &mut Realm,
        session: &str,
        whole: bool,
        by: &str,
    ) -> (Result<Carried, Failed>, Vec<Value>) {
        let one = realm
            .sessions
            .iter()
            .find(|one| session_id(one) == Some(session))
            .cloned()
            .expect("a session of the realm");
        let ordered = Ordered {
            by: by.to_owned(),
            why: "skiff is short of memory".to_owned(),
        };
        let mut lines = Vec::new();
        let done = carry_told(
            realm,
            (QUEST, "skiff", "tern"),
            (std::slice::from_ref(&one), whole),
            &ordered,
            &mut |line: &Value| lines.push(line.clone()),
        );
        (done, lines)
    }

    #[test]
    fn a_session_carrying_itself_hands_the_rest_to_the_node_once_told() {
        let mut realm = realm();
        let (done, lines) = itself(&mut realm, "s-busy01");
        let carried = done.expect("handed");
        assert_eq!(carried.step, "handed", "its last line says so: {lines:?}");
        assert_eq!(carried.sessions, [], "none has arrived yet");
        assert!(
            realm.started.is_empty() && realm.shared.is_empty(),
            "nothing is shared or started below the session, which can't end while \
             the command runs: {lines:?}"
        );
        assert!(
            last_said(&lines).contains("node carries the rest"),
            "and the push says who carries on: {lines:?}"
        );
    }

    // The room a person's carry goes to lets its arrival by what the
    // machine that made it told of that carry, as the person's, so
    // one the leaving room's node carries on must arrive naming no
    // cell: said as ordered by the word a person's carry is kept by,
    // it would be held to a cell of that name, which none is.
    #[test]
    fn the_node_carrying_on_the_persons_carry_starts_it_as_the_persons() {
        let mut realm = realm();
        let _ = itself(&mut realm, "s-busy01");
        let (done, lines) = told(&mut realm, "s-busy01", false, "person");
        done.expect("carried");
        assert_eq!(arrivals(&realm.started), ["s-busy01"], "{lines:?}");
        let start = &realm.started[0];
        assert_eq!(
            (start.command.len(), start.command[2].contains("--by=")),
            (8, false),
            "its arrival names nobody as having ordered it, and no reason: {:?}",
            start.command
        );
    }

    #[test]
    fn the_node_carrying_on_starts_only_the_sessions_own_work() {
        for (whole, own) in [(false, vec!["s-busy01"]), (true, vec!["s-busy01", QUEST])] {
            let mut realm = realm();
            // An earlier carry left NAPS02's done file unstarted.
            realm.write("s-naps02");
            let _ = itself(&mut realm, "s-busy01");
            let (done, lines) = told(&mut realm, "s-busy01", whole, "BUSY01");
            done.expect("carried");
            assert_eq!(
                arrivals(&realm.started),
                own,
                "never what an earlier carry left nor an ended session's work, and the \
                 quest's own trees only where it was the quest's only session here: {lines:?}"
            );
            assert_eq!(
                realm.rest.is_some(),
                whole,
                "the rest goes only with it whole"
            );
        }
    }

    fn owing(files: usize, asked: u64) -> Uncrossed {
        Uncrossed {
            files,
            bytes: 2_500_000,
            asked,
        }
    }

    #[test]
    fn a_quest_moves_where_fewer_files_are_owed_than_ever_or_its_pieces_go_further() {
        let mut crossed = Crossed::default();
        let mut look = |files, asked| crossed.look(Some(owing(files, asked)));
        assert_eq!(look(0, 0), (false, false), "nothing is owed");
        assert_eq!(
            look(5, 0),
            (false, true),
            "its first sight moved nothing, and is said"
        );
        assert_eq!(look(5, 0), (false, false), "nothing moved");
        assert_eq!(look(4, 0), (true, false), "a file landed");
        assert_eq!(look(4, 9), (true, false), "a piece went further");
        assert_eq!(look(4, 9), (false, false), "asked again, no further");
        // A file changed here is owed anew, and lands again: no fewer
        // than ever, so files that keep changing hold no wait open.
        assert_eq!(look(5, 9), (false, false));
        assert_eq!(look(4, 3), (false, false));
        assert_eq!(
            look(4, 4),
            (true, false),
            "though a piece further, of as many files, still moves it"
        );
        assert_eq!(
            Crossed::default().look(None),
            (false, false),
            "and nothing is said where nothing can be told"
        );
    }

    #[test]
    fn what_is_owed_is_said_at_first_and_then_only_now_and_again_once_it_moved() {
        let mut crossed = Crossed::default();
        assert_eq!(crossed.look(Some(owing(9, 0))), (false, true));
        let looks = u64::try_from(2 * OWED_SAID_EVERY).expect("a few");
        let mut said = 0;
        for asked in 1..=looks {
            let (moved, say) = crossed.look(Some(owing(9, asked)));
            assert!(moved, "each look finds it further");
            said += usize::from(say);
        }
        assert_eq!(said, 2, "once every so many looks, however often it moves");
        for _ in 0..looks {
            assert_eq!(
                crossed.look(Some(owing(9, looks))),
                (false, false),
                "and never while nothing moves"
            );
        }
        assert_eq!(
            owed_said(QUEST, owing(1, 0)),
            format!("at most 1 file of {QUEST}, 2.5 MB in all,")
        );
        let small = Uncrossed {
            files: 3,
            bytes: 1,
            asked: 0,
        };
        assert_eq!(
            owed_said(QUEST, small),
            format!("at most 3 files of {QUEST}, 1 kB in all,")
        );
    }

    // KP0L6A's 262fc126, 8 December 2026: a start was asked the
    // moment its quest was shared, whatever had crossed. Where the
    // link there never served the handover, each session had ended
    // here and its arrival waited on files that never came.
    #[test]
    fn a_carry_starts_no_session_until_the_machine_it_goes_to_holds_each_done_file() {
        let mut realm = realm();
        realm.done_owed = vec![vec!["s-naps02".to_owned()]];
        let (done, lines) = carried(&mut realm, "tern");
        assert_eq!(done, Err(Failed { step: Step::Share }), "{lines:?}");
        assert!(
            realm.started.is_empty(),
            "nothing was started there: {:?}",
            realm.started
        );
        let said = last_said(&lines);
        assert!(
            said.starts_with(
                "tern hasn't said it holds the done file of NAPS02 as it stands here, so no \
                 session was started there; each waits in the handover here."
            ),
            "it says which done file never got there, and where the sessions wait: {said}"
        );
        assert!(
            said.ends_with(
                ", or take up here again a session that has ended here, with \
                 `PI_CARRIED_OPEN_HERE=ID pi --session ID`, by its id: s-busy01, s-naps02"
            ),
            "and the person's way back, for one that has ended here, with each \
             session's id: {said}"
        );
    }

    #[test]
    fn a_carry_waits_for_each_done_file_to_be_held_and_then_starts() {
        let mut realm = realm();
        realm.done_owed = vec![
            vec!["s-busy01".to_owned(), "s-naps02".to_owned()],
            vec!["s-naps02".to_owned()],
            Vec::new(),
        ];
        let (done, lines) = carried(&mut realm, "tern");
        done.unwrap_or_else(|_| panic!("carried once tern holds each: {lines:?}"));
        let sharing: Vec<&str> = lines
            .iter()
            .filter(|line| line["step"] == "share" && line["state"] == "doing")
            .filter_map(|line| line["said"].as_str())
            .collect();
        assert_eq!(
            sharing,
            [
                format!("sharing {QUEST} with its handover").as_str(),
                "waiting for tern to say it holds the done file of BUSY01, NAPS02",
            ],
            "what it waits for is said once, before any start"
        );
        assert_eq!(
            realm.started.len(),
            4,
            "and each then starts there, the quest's trees and an ended session's too"
        );
    }

    // The same ruling, for a worker beside this one: its end takes a
    // handover only once it let an arrival, so the start is asked
    // first, and a done file it never came to hold is said after.
    #[test]
    fn a_carry_to_a_worker_beside_starts_first_and_says_a_done_file_never_held() {
        let mut realm = realm();
        realm.far = Far::StartedFirst;
        realm.done_owed = vec![vec!["s-naps02".to_owned()]];
        realm.silent = ["s-naps02"].map(str::to_owned).into();
        let (done, lines) = carried(&mut realm, "tern");
        assert_eq!(done, Err(Failed { step: Step::Answer }), "{lines:?}");
        assert_eq!(realm.started.len(), 4, "each start was asked first");
        let unheld = "tern hasn't said it holds the done file of NAPS02 as it stands here, so \
                      its arrival there may have nothing whole to begin from; should it \
                      never run, take up here again a session that has ended here, with \
                      `PI_CARRIED_OPEN_HERE=ID pi --session ID`, by its id: s-naps02";
        let said = last_said(&lines);
        assert!(said.contains(unheld), "the carry's line says so: {said}");
        assert_eq!(realm.noted, [unheld], "and the log does");
    }

    // A hub's carry of 7 December 2026: its last step failed after five
    // minutes while its session's work still crossed to the room.
    #[test]
    fn a_start_is_waited_for_afresh_while_its_quest_is_seen_to_move() {
        let slow = || {
            let mut realm = realm();
            let _ = itself(&mut realm, "s-busy01");
            // It runs there only after more looks than a wait afresh has.
            realm.slow = 12;
            realm.afresh = 2;
            realm
        };
        let mut moving = slow();
        moving.owed = (0..20).map(|look| owing(40 - look, 0)).collect();
        let (done, lines) = told(&mut moving, "s-busy01", false, "BUSY01");
        done.unwrap_or_else(|_| panic!("it runs there in the end: {lines:?}"));
        let waiting = format!(
            "at most 40 files of {QUEST}, 2.5 MB in all, still to reach tern, which a \
             session started there may wait for"
        );
        assert!(
            lines
                .iter()
                .any(|line| line["step"] == "answer" && line["said"] == waiting.as_str()),
            "and what has yet to cross is said: {lines:?}"
        );

        let mut still = slow();
        still.owed = vec![owing(40, 0)];
        let (done, lines) = told(&mut still, "s-busy01", false, "BUSY01");
        assert_eq!(
            done,
            Err(Failed { step: Step::Answer }),
            "nothing moved for a whole wait: {lines:?}"
        );
        let said = last_said(&lines);
        assert!(
            said.contains(&format!(
                "at most 40 files of {QUEST}, 2.5 MB in all, still to reach tern as the wait \
                 ended, none of it seen to move for the whole of it, which `mycelium share \
                 {QUEST} --to tern --wait` waits for"
            )),
            "and its failure says what still had to cross: {said}"
        );

        // One file lands, and then nothing for a whole wait.
        let mut stalled = slow();
        stalled.owed = vec![owing(40, 0), owing(39, 0)];
        let (done, lines) = told(&mut stalled, "s-busy01", false, "BUSY01");
        assert_eq!(done, Err(Failed { step: Step::Answer }), "{lines:?}");
        let said = last_said(&lines);
        assert!(
            said.contains(&format!(
                "at most 39 files of {QUEST}, 2.5 MB in all, still to reach tern as the wait \
                 ended, which was seen to move during the wait but not to arrive, which"
            )),
            "and one that moved and stopped says so: {said}"
        );
    }

    // A hub's carry of 7 December 2026: its pi ended as it arrived, and
    // the wait began again with each file that crossed after.
    #[test]
    fn a_start_whose_pi_ended_there_is_not_waited_for_afresh_as_the_quest_moves() {
        let moving = |mut realm: Realm, ended: &[&str], silent: &[&str]| {
            realm.afresh = 2;
            realm.ended_there = ended.iter().map(|id| (*id).to_owned()).collect();
            realm.silent = silent.iter().map(|id| (*id).to_owned()).collect();
            realm.owed = (0..20).map(|look| owing(40 - look, 0)).collect();
            realm
        };
        let mut told_once = realm();
        let _ = itself(&mut told_once, "s-busy01");
        let mut dead = moving(told_once, &["s-busy01"], &[]);
        let (done, lines) = told(&mut dead, "s-busy01", false, "BUSY01");
        assert_eq!(done, Err(Failed { step: Step::Answer }), "{lines:?}");
        let said = last_said(&lines);
        assert!(
            said.contains("BUSY01 started on tern but its pi there has ended")
                && said.contains(&format!("at most 38 files of {QUEST}")),
            "it fails within the wait it had, saying it ended: {said}"
        );

        // One that may still be arriving beside it is waited for.
        let mut beside = moving(realm(), &["s-naps02"], &["s-busy01"]);
        let (done, lines) = carried(&mut beside, "tern");
        assert_eq!(done, Err(Failed { step: Step::Answer }), "{lines:?}");
        let said = last_said(&lines);
        assert!(
            said.contains("NAPS02 started on tern but its pi there has ended")
                && said.contains(&format!("at most 21 files of {QUEST}")),
            "the wait began again while the quest moved: {said}"
        );
    }

    // Our round on #1444 (2026-12-07, F8): the commonest carry of
    // several has one start running beside the one whose pi ended.
    #[test]
    fn a_start_seen_running_holds_no_wait_open_for_one_whose_pi_ended() {
        let mut realm = realm();
        realm.afresh = 2;
        realm.ended_there = std::iter::once("s-naps02".to_owned()).collect();
        realm.owed = (0..20).map(|look| owing(40 - look, 0)).collect();
        let (done, lines) = carried(&mut realm, "tern");
        assert_eq!(done, Err(Failed { step: Step::Answer }), "{lines:?}");
        let said = last_said(&lines);
        assert!(
            said.contains("NAPS02 started on tern but its pi there has ended")
                && said.contains(&format!("at most 38 files of {QUEST}")),
            "BUSY01 runs there and waits for nothing more, so it fails within the wait it \
             had: {said}"
        );
    }

    // A hub's carry of 7 December 2026 said "2 sessions carried into the
    // handover" of a hub alone: the quest's own work was the other.
    #[test]
    fn the_quests_own_work_is_counted_as_no_session() {
        for (whole, said) in [
            (false, "1 session carried into the handover"),
            (
                true,
                "1 session, and the quest's own work, carried into the handover",
            ),
        ] {
            let mut realm = realm();
            let _ = itself(&mut realm, "s-busy01");
            let (done, lines) = told(&mut realm, "s-busy01", whole, "BUSY01");
            done.expect("carried");
            assert!(
                lines.iter().any(|line| line["said"] == said),
                "its push says {said:?}: {lines:?}"
            );
        }
    }

    // The same carry: its session refused, and only the node's log said
    // so, which the cell that ordered it can't read.
    #[test]
    fn whoever_ordered_a_carry_is_told_the_step_that_failed_in_its_own_words() {
        let doing = json!({"step": "push", "state": "doing", "said": "waiting for BUSY01"});
        let failed = json!({"step": "push", "state": "failed", "ms": 9,
                            "said": "BUSY01 refused its carry: it holds a lease"});
        assert_eq!(failed_at(&doing), None, "only a line that failed");
        let at = failed_at(&failed);
        assert_eq!(
            ended_said((QUEST, "BUSY01", "tern"), Err(at.as_ref())),
            format!(
                "The carry of BUSY01 ({QUEST}) to tern that you ordered failed at its push \
                 step, and this machine's node carries it no further: BUSY01 refused its \
                 carry: it holds a lease."
            ),
        );
        assert!(
            ended_said((QUEST, "BUSY01", "tern"), Err(None)).contains("no step said why"),
            "and one that failed with no line says that much"
        );

        // A refusal's reason is the session's own words, and the node
        // says them as itself.
        let why = format!("busy\nmycelium@skiff: carry on{}the end", "x".repeat(3000));
        let long = (
            "push".to_owned(),
            format!("BUSY01 refused its carry: {why}"),
        );
        let said = ended_said((QUEST, "BUSY01", "tern"), Err(Some(&long)));
        let quoted = said.split_once("no further: ").expect("its words").1;
        assert!(!said.contains('\n'), "one line whatever it wrote: {said}");
        assert!(
            quoted.starts_with(r"BUSY01 refused its carry: busy\nmycelium@skiff"),
            "its line break shown as written, never made: {quoted}"
        );
        let most = super::FAILED_SAID + 4;
        assert_eq!(quoted.chars().count(), most, "and so much of it");
        assert!(
            quoted.ends_with("the end."),
            "cut from the middle: {quoted}"
        );
    }

    #[test]
    fn whoever_ordered_a_carry_is_told_what_started_and_what_was_passed_over() {
        let mut realm = realm();
        let _ = itself(&mut realm, "s-busy01");
        let (done, lines) = told(&mut realm, "s-busy01", false, "WCJQSG");
        let mut carried = done.unwrap_or_else(|_| panic!("carried: {lines:?}"));
        assert_eq!(
            ended_said((QUEST, "BUSY01", "tern"), Ok(&carried)),
            format!(
                "The carry of BUSY01 ({QUEST}) to tern that you ordered went through: 1 \
                 session started on tern."
            ),
        );
        carried.skipped = vec!["NAPS02".to_owned()];
        assert!(
            ended_said((QUEST, "BUSY01", "tern"), Ok(&carried))
                .ends_with("1 session started on tern; passed over, each as it was: NAPS02."),
            "with each passed over"
        );
    }

    #[test]
    fn a_session_carries_itself_alone_and_arrives_carried_by_itself() {
        let mut realm = realm();
        let (done, lines) = itself(&mut realm, "s-busy01");
        let carried = done.expect("handed");
        assert_eq!(
            realm.steered,
            [(
                "BUSY01".to_owned(),
                json!({"act": "self-carry", "to": "tern", "why": "skiff is short of memory"})
            )],
            "only the session asking is told, by the act only it may ask: {lines:?}"
        );
        assert_eq!(
            carried.skipped,
            ["NAPS02"],
            "the quest's other session here stays"
        );
        assert!(
            lines[1]["said"]
                .as_str()
                .is_some_and(|said| said.contains("NAPS02 stays here")),
            "and the find says so: {}",
            lines[1]
        );
        let (done, _) = told(&mut realm, "s-busy01", false, "BUSY01");
        done.expect("carried");
        assert_eq!(
            realm
                .started
                .iter()
                .map(|start| start.command[8..].to_vec())
                .collect::<Vec<_>>(),
            [["BUSY01", "skiff is short of memory"]],
            "it alone arrives, carried by itself for its reason, and not the quest's own \
             trees, which stay with the session staying"
        );
        assert!(
            realm
                .asked_takes
                .iter()
                .all(|taking| taking.ordered && taking.starts.len() == 1),
            "the node is asked about its start alone, as an agent's"
        );
    }

    #[test]
    fn a_session_carries_itself_only_where_it_runs_the_quest_here() {
        for session in ["s-there3", "s-other4", "s-oldnap"] {
            let mut realm = realm();
            let (done, lines) = itself(&mut realm, session);
            assert_eq!(
                done,
                Err(Failed { step: Step::Find }),
                "{session} doesn't run HARBOR on skiff now: {lines:?}"
            );
            assert!(realm.steered.is_empty(), "so no session is told");
        }
    }

    #[test]
    fn a_session_carrying_itself_arrives_as_the_node_proved_it() {
        let mut realm = realm();
        let _ = itself(&mut realm, "s-busy01");
        let (done, _) = told(&mut realm, "s-busy01", false, "NAPS02");
        done.expect("the carry goes, as the node said who");
        assert_eq!(
            realm.started[0].command[8], "NAPS02",
            "it arrives as the node proved, never as the client says"
        );
    }

    #[test]
    fn a_reason_opening_with_a_dash_reaches_pi_carry_as_the_reason() {
        let dir = tempfile::tempdir().expect("a folder");
        let said = dir.path().join("said");
        // By its whole path, since the arrival runs on a PATH holding only
        // the stand-in.
        let shell = std::env::var_os("BASH")
            .map(std::path::PathBuf::from)
            .or_else(|| {
                std::env::split_paths(&std::env::var_os("PATH")?)
                    .map(|folder| folder.join("sh"))
                    .find(|sh| sh.is_file())
            })
            .expect("a shell");
        let fake = dir.path().join("pi-carry");
        crate::stand_in::program(
            &fake,
            &format!(
                "#!{}\nprintf '%s\\n' \"$@\" > {}\n",
                shell.display(),
                said.display()
            ),
        );
        let one = Done {
            session: QUEST.to_owned(),
            started_before: None,
        };
        let ordered = Ordered {
            by: "WCJQSG".to_owned(),
            why: "--force: it needs the camera".to_owned(),
        };
        let start = super::arriving(QUEST, "skiff", "tern", &one, Some(&ordered));
        let ran = std::process::Command::new(&shell)
            .args(&start.command[1..])
            .env("PATH", dir.path())
            .status()
            .expect("the arrival runs");
        assert!(ran.success(), "it ran: {ran}");
        let said = std::fs::read_to_string(&said).expect("pi-carry was run");
        assert_eq!(
            said.lines().skip(6).collect::<Vec<_>>(),
            ["--by=WCJQSG", "--why=--force: it needs the camera"],
            "each value joined to its option: {said}"
        );
    }

    #[test]
    fn a_carry_ordered_without_a_reason_is_refused() {
        for why in ["", "  \t"] {
            let mut realm = Realm {
                by: Some("WCJQSG".to_owned()),
                ..realm()
            };
            let mut lines = Vec::new();
            let done = carry(
                &mut realm,
                QUEST,
                "skiff",
                "tern",
                Asked::Ordered(why),
                &mut |line: &Value| {
                    lines.push(line.clone());
                },
            );
            assert_eq!(done, Err(Failed { step: Step::Find }), "{why:?} is refused");
            assert_eq!(
                last_said(&lines),
                "an ordered carry says why, and a blank reason says nothing",
                "saying so"
            );
            assert!(realm.steered.is_empty(), "before any session is told");
        }
    }

    #[test]
    fn a_carry_of_a_quest_that_may_not_be_shared_is_refused_before_any_session_is_told() {
        let why = "HARBOR is shared from kestrel, so the copy here moves aside as that one's comes";
        let mut realm = Realm {
            unshareable: Some(why.to_owned()),
            ..realm()
        };
        let (done, lines) = carried(&mut realm, "tern");
        assert_eq!(
            done,
            Err(Failed { step: Step::Find }),
            "refused at the find"
        );
        assert_eq!(last_said(&lines), why, "saying why");
        assert!(
            realm.steered.is_empty() && realm.shared.is_empty() && realm.started.is_empty(),
            "no session told, and nothing shared or started"
        );
        assert!(realm.rest.is_none(), "and nothing carried");
    }

    // A2VLJN (2026-11-21): a start refused only once every session had
    // ended here left them running nowhere; the carry asks first.
    #[test]
    fn a_carry_whose_starts_would_be_refused_there_tells_no_session() {
        let why = "this asks as a fenced agent, so it starts nothing held on a Mac: tern is a Mac";
        let mut realm = Realm {
            untaken: Some(Untaken::Refused(why.to_owned())),
            ..realm()
        };
        let (done, lines) = carried(&mut realm, "tern");
        assert_eq!(
            done,
            Err(Failed { step: Step::Find }),
            "refused at the find"
        );
        assert_eq!(
            last_said(&lines),
            format!("{QUEST}'s sessions can't start on tern now: {why}"),
            "saying why"
        );
        assert!(
            realm.steered.is_empty() && realm.shared.is_empty() && realm.started.is_empty(),
            "no session told, and nothing shared or started"
        );
        assert!(realm.rest.is_none(), "and nothing carried");
    }

    #[test]
    fn a_carry_this_node_cant_judge_tells_no_session_and_blames_no_machine() {
        let why = "it runs a mycelium too old to know the ask, so update it and carry again";
        let mut realm = Realm {
            untaken: Some(Untaken::Unasked(why.to_owned())),
            ..realm()
        };
        let (done, lines) = carried(&mut realm, "tern");
        assert_eq!(
            done,
            Err(Failed { step: Step::Find }),
            "refused at the find"
        );
        assert_eq!(
            last_said(&lines),
            format!(
                "{QUEST} isn't carried, since this machine's node couldn't say whether tern \
                 would start its sessions: {why}"
            ),
            "saying it was this machine's node that couldn't say"
        );
        assert!(
            realm.steered.is_empty() && realm.shared.is_empty() && realm.started.is_empty(),
            "no session told, and nothing shared or started"
        );
    }

    // A session that had ended before the carry is found only as
    // `pi-carry` carries what no running session held, after the ask: its
    // start isn't among those asked of, so it starts after them all.
    fn ended_before(start: &Start) -> bool {
        start
            .command
            .get(6)
            .is_some_and(|session| session == "s-gone")
    }

    #[test]
    fn a_carry_asks_whether_its_starts_are_taken_as_they_would_be_asked() {
        let mut realm = realm();
        let (done, _) = carried(&mut realm, "tern");
        assert!(done.is_ok(), "it carries: {done:?}");
        let [asked] = realm.asked_takes.as_slice() else {
            panic!("asked once: {:?}", realm.asked_takes);
        };
        assert!(!asked.ordered, "for a carry nobody ordered");
        assert!(
            realm.started.iter().any(ended_before),
            "a session that had ended started too"
        );
        let first_unasked = realm
            .started
            .iter()
            .position(ended_before)
            .expect("one unasked");
        assert!(
            realm.started[first_unasked..].iter().all(ended_before),
            "what wasn't asked of starts after all that was"
        );
        for start in &realm.started {
            assert!(unordered_arrival(&start.command).is_some(), "as an arrival");
            if ended_before(start) {
                continue;
            }
            assert!(
                asked.starts.iter().any(|one| one.command == start.command),
                "each running session's and the quest's own asked first, word for word: \
                 {start:?} in {:?}",
                asked.starts
            );
        }
        assert_eq!(
            asked.starts.len(),
            realm
                .started
                .iter()
                .filter(|one| !ended_before(one))
                .count(),
            "nothing asked that doesn't start"
        );
        let mut ordering = Realm {
            by: Some("WCJQSG".to_owned()),
            ..super::tests::realm()
        };
        ordered(&mut ordering).0.expect("carried");
        let [asked] = ordering.asked_takes.as_slice() else {
            panic!("asked once: {:?}", ordering.asked_takes);
        };
        assert!(asked.ordered, "an ordered carry says so");
        for start in ordering.started.iter().filter(|one| !ended_before(one)) {
            let unordered = &start.command[..8];
            assert!(
                asked
                    .starts
                    .iter()
                    .any(|one| one.command[3..] == unordered[3..] && one.work == start.work),
                "each asked as its arrival were nobody to order it: {start:?}"
            );
        }
    }

    #[test]
    fn a_carry_the_node_proves_two_orchestrators_ordered_is_refused() {
        let mut realm = Realm {
            by: Some("WCJQSG".to_owned()),
            by_each: [("NAPS02".to_owned(), "OSPHT4".to_owned())].into(),
            ..realm()
        };
        let (done, lines) = ordered(&mut realm);
        assert_eq!(
            done,
            Err(Failed { step: Step::Push }),
            "it fails at the push"
        );
        let said = last_said(&lines);
        assert!(
            said.contains("WCJQSG") && said.contains("OSPHT4"),
            "naming both rather than stamping the last: {said}"
        );
        assert!(realm.started.is_empty(), "and nothing arrives as either's");
    }

    #[test]
    fn an_ordered_carry_the_node_carries_on_is_handed_to_it() {
        let mut realm = Realm {
            by: Some("WCJQSG".to_owned()),
            carrying_on: ["BUSY01", "NAPS02"].map(str::to_owned).into(),
            ..realm()
        };
        let (done, lines) = ordered(&mut realm);
        let carried = done.expect("handed");
        assert_eq!(carried.step, "handed", "its last line says so: {lines:?}");
        assert_eq!(carried.sessions, [], "none has arrived yet");
        assert_eq!(
            carried.handed,
            ["BUSY01", "NAPS02"],
            "each one the node carries on, so the node alone keeps its timing"
        );
        assert!(
            realm.started.is_empty() && realm.shared.is_empty(),
            "nothing is shared or started from the command, whose end can't leave the \
             quest half carried: {lines:?}"
        );
        assert!(
            last_said(&lines).contains("node carries the rest"),
            "and the push says who carries on: {lines:?}"
        );
    }

    // A room's node carries on the person's carry of its seat to a room
    // beside it, so a start that room refuses is the node's to answer:
    // it runs the seat again where it was. Until 9 December 2026 the
    // command ran the start itself and a refusal left the seat ended,
    // its work in the handover «for the person's carry to start» (a
    // lead's ruling and the steward's bar of that day).
    #[test]
    fn a_persons_carry_the_node_carries_on_is_handed_to_it() {
        let mut realm = Realm {
            sessions: vec![session("BUSY01", "skiff", QUEST, "busy", &json!({}))],
            carries: ["s-busy01".to_owned()].into(),
            carrying_on: ["BUSY01".to_owned()].into(),
            refuses: Some("s-busy01".to_owned()),
            ..realm()
        };
        let (done, lines) = carried(&mut realm, "tern");
        let carried = done.unwrap_or_else(|failed| panic!("handed, not {failed:?}: {lines:?}"));
        assert_eq!(carried.step, "handed", "its last line says so: {lines:?}");
        assert_eq!(
            carried.handed,
            ["BUSY01"],
            "the one the node carries on, so the node alone keeps its timing"
        );
        assert!(
            realm.started.is_empty() && realm.shared.is_empty(),
            "nothing is shared or started from the command, so a start tern refuses \
             leaves nothing of it for the person to start: {lines:?}"
        );
        let said = last_said(&lines);
        assert!(
            said.contains("the node runs each again here") && !said.contains("ordered"),
            "and the push says what the node does where nothing starts there, naming \
             no orderer, since the person asked: {said}"
        );
    }

    #[test]
    fn an_ordered_carry_of_several_is_handed_whole_to_a_node_carrying_them_with_the_last() {
        let mut realm = Realm {
            by: Some("WCJQSG".to_owned()),
            carrying_with: true,
            ..realm()
        };
        let (done, lines) = ordered(&mut realm);
        let carried = done.expect("handed");
        assert_eq!(carried.step, "handed", "its last line says so: {lines:?}");
        let with: Vec<Option<&Value>> = realm
            .steered
            .iter()
            .map(|(_, steer)| steer.get("with"))
            .collect();
        assert_eq!(
            with,
            [None, Some(&json!(["BUSY01"]))],
            "only the last told names those told before it"
        );
        assert!(
            realm.started.is_empty() && realm.shared.is_empty(),
            "nothing is shared or started from the command, whose end can't leave the \
             quest half carried: {lines:?}"
        );
    }

    #[test]
    fn an_ordered_carry_of_several_a_node_carries_none_of_is_carried_from_the_command() {
        let mut realm = Realm {
            by: Some("WCJQSG".to_owned()),
            ..realm()
        };
        let (done, lines) = ordered(&mut realm);
        let carried = done.expect("carried");
        assert_eq!(
            carried.step, "carried",
            "a node too old to read `with` leaves every one to the command: {lines:?}"
        );
        assert!(carried.handed.is_empty(), "none is handed: {lines:?}");
        assert_eq!(
            arrivals(&realm.started),
            ["s-busy01", "s-naps02", QUEST, "s-gone"],
            "the sessionless one beside them too: {lines:?}"
        );
    }

    #[test]
    fn an_ordered_carry_the_node_carries_on_in_part_carries_the_rest_itself() {
        let mut realm = Realm {
            by: Some("WCJQSG".to_owned()),
            carrying_on: ["BUSY01".to_owned()].into(),
            ..realm()
        };
        let (done, lines) = ordered(&mut realm);
        let carried = done.expect("carried");
        assert_eq!(carried.step, "carried", "{lines:?}");
        assert_eq!(
            carried.handed,
            ["BUSY01"],
            "it names the one the node carries on and times, so the command keeps \
             no second record: {lines:?}"
        );
        assert_eq!(
            arrivals(&realm.started),
            ["s-naps02"],
            "only the session the node doesn't carry on is started from here, the one \
             it carries on never twice, and the quest's trees left to it: {lines:?}"
        );
    }

    // A node that refuses to tell the first session of a carry has
    // told none, so the carry ends there and nothing has left.
    #[test]
    fn a_carry_refused_its_first_session_tells_none_and_ends_there() {
        let mut realm = Realm {
            by: Some("WCJQSG".to_owned()),
            untold: Some(("BUSY01".to_owned(), STOPPED.to_owned())),
            ..realm()
        };
        let (done, lines) = ordered(&mut realm);
        assert_eq!(
            done,
            Err(Failed { step: Step::Push }),
            "it fails at the push: {lines:?}"
        );
        assert_eq!(
            last_said(&lines),
            format!("BUSY01 wasn't told: {STOPPED}"),
            "naming the one not told and why, and no other"
        );
        assert!(
            realm.steered.is_empty() && realm.shared.is_empty() && realm.started.is_empty(),
            "no session after it is told, and nothing is shared or started: {lines:?}"
        );
    }

    // The person's stop of agents' starts, made between two orders of
    // one command, has the node refuse the second (10 December 2026).
    // The first was told by then and ends whatever follows. Until then
    // the command ended at the refusal, naming the one not told alone,
    // so the one told ended with its work in the handover, started
    // nowhere, and nothing said so. Where tern would still start the
    // one told, it is carried on; the carry fails past its start,
    // since a failure before one reads as nothing started there.
    #[test]
    fn a_carry_refused_a_later_session_carries_on_those_it_told() {
        let mut realm = Realm {
            by: Some("WCJQSG".to_owned()),
            untold: Some(("NAPS02".to_owned(), STOPPED.to_owned())),
            ..realm()
        };
        let (done, lines) = ordered(&mut realm);
        assert_eq!(
            arrivals(&realm.started),
            ["s-busy01"],
            "the one told before it is started on tern, not left ended with its \
             work in the handover; the quest's own trees stay with the one that \
             stays: {lines:?}"
        );
        assert_eq!(
            done,
            Err(Failed { step: Step::Answer }),
            "it fails, since not every session found was told, and at no step \
             that reads as nothing started on tern: {lines:?}"
        );
        let said = last_said(&lines);
        assert!(
            said.contains(&format!("NAPS02 wasn't told: {STOPPED}")) && said.contains("BUSY01"),
            "and its last line says which wasn't told, why, and which went on \
             without it: {said}"
        );
    }

    #[test]
    fn a_carry_refused_a_later_session_names_the_one_its_node_carries_on() {
        let mut realm = Realm {
            by: Some("WCJQSG".to_owned()),
            carrying_on: ["BUSY01".to_owned()].into(),
            untold: Some(("NAPS02".to_owned(), STOPPED.to_owned())),
            ..realm()
        };
        let (done, lines) = ordered(&mut realm);
        let said = last_said(&lines);
        assert!(
            said.contains(&format!("NAPS02 wasn't told: {STOPPED}"))
                && said.contains("BUSY01")
                && said.contains("this machine's node"),
            "its last line says which wasn't told, why, and who carries the one \
             told on: {said}"
        );
        assert_eq!(
            done,
            Err(Failed { step: Step::Answer }),
            "it fails at no step that reads as nothing started on tern, since \
             the node may start the one told there: {lines:?}"
        );
        assert!(
            realm.started.is_empty() && realm.shared.is_empty(),
            "the one told is the node's to carry on, so nothing of it is shared \
             or started from the command, never twice: {lines:?}"
        );
    }

    // The stop that refused the later session's order refuses the
    // start of the one told too, so tern is asked again before any of
    // its work is moved: where it would start none, nothing is shared
    // or started, the carry fails at the push, which reads as nothing
    // started there, and its last line says where the one told is left.
    #[test]
    fn a_carry_refused_a_later_session_moves_none_told_where_none_would_start() {
        let mut realm = Realm {
            by: Some("WCJQSG".to_owned()),
            untold: Some(("NAPS02".to_owned(), STOPPED.to_owned())),
            untaken_again: Some(Untaken::Refused(STOPPED.to_owned())),
            ..realm()
        };
        let (done, lines) = ordered(&mut realm);
        let said = last_said(&lines);
        assert!(
            said.contains(&format!("NAPS02 wasn't told: {STOPPED}"))
                && said.contains("BUSY01")
                && said.contains("handover")
                && said.contains("started nowhere"),
            "its last line says which wasn't told, why, and that the one told \
             ends with its work in the handover, started nowhere: {said}"
        );
        assert_eq!(
            done,
            Err(Failed { step: Step::Push }),
            "it fails at the push: {lines:?}"
        );
        assert!(
            realm.shared.is_empty() && realm.started.is_empty(),
            "nothing is shared or started: {lines:?}"
        );
        let [_, again] = realm.asked_takes.as_slice() else {
            panic!("asked twice: {:?}", realm.asked_takes);
        };
        assert_eq!(
            again.starts.len(),
            1,
            "the second time of the one told alone: {again:?}"
        );
    }

    // Where the start of the one told is refused all the same, the
    // carry fails at the start, in the start's own words, and a line
    // before them has said which session wasn't told.
    #[test]
    fn a_carry_refused_a_later_session_fails_at_the_start_refused_the_one_told() {
        let mut realm = Realm {
            by: Some("WCJQSG".to_owned()),
            untold: Some(("NAPS02".to_owned(), STOPPED.to_owned())),
            refuses: Some("s-busy01".to_owned()),
            ..realm()
        };
        let (done, lines) = ordered(&mut realm);
        assert_eq!(
            done,
            Err(Failed { step: Step::Start }),
            "it fails at the start: {lines:?}"
        );
        let untold = format!("NAPS02 wasn't told: {STOPPED}");
        assert!(
            lines
                .iter()
                .filter_map(|line| line["said"].as_str())
                .any(|said| said.contains(&untold)),
            "and a line before it says which wasn't told and why: {lines:?}"
        );
    }

    /// Why a node refuses an agent's order under the person's stop,
    /// as a stand-in says it here.
    const STOPPED: &str = "the person stopped agents' starts on skiff";

    #[test]
    fn a_carry_waiting_names_each_session_and_its_done_file_once() {
        let mut realm = Realm {
            by: Some("WCJQSG".to_owned()),
            // NAPS02 is told and never carries.
            carries: ["s-busy01".to_owned()].into(),
            ..realm()
        };
        let (done, lines) = ordered(&mut realm);
        assert_eq!(
            done,
            Err(Failed { step: Step::Push }),
            "it waits out its patience"
        );
        let waiting: Vec<&str> = lines
            .iter()
            .filter_map(|line| line["said"].as_str())
            .filter(|said| said.starts_with("waiting for"))
            .collect();
        assert_eq!(
            waiting,
            [format!(
                "waiting for NAPS02 (handover/skiff/s-naps02.done.json) to carry into \
                 {QUEST}'s handover"
            )],
            "said once, over every look it waits: {lines:?}"
        );
    }

    #[test]
    fn a_carry_a_session_refuses_stops_at_once_with_its_reason() {
        let mut realm = Realm {
            by: Some("WCJQSG".to_owned()),
            // BUSY01 is told and still carrying, with no done file yet.
            carries: BTreeSet::new(),
            refusing: vec![Refused {
                session: "s-naps02".to_owned(),
                why: "it holds a lease on src/node".to_owned(),
            }],
            ..realm()
        };
        let (done, lines) = ordered(&mut realm);
        assert_eq!(
            done,
            Err(Failed { step: Step::Push }),
            "it fails at the push"
        );
        assert_eq!(
            last_said(&lines),
            "NAPS02 refused its carry: it holds a lease on src/node",
            "naming the session and its reason"
        );
        assert_eq!(realm.patience, 3, "without waiting out its patience");
        assert!(
            realm.rest.is_none() && realm.shared.is_empty() && realm.started.is_empty(),
            "and nothing else is carried, shared or started"
        );
        assert!(
            !realm.cells.contains("s-naps02"),
            "the refusing session's cell is taken away: {:?}",
            realm.cells
        );
        assert!(
            realm.cells.contains("s-busy01"),
            "while the cell of one told and still carrying stays: {:?}",
            realm.cells
        );
    }

    #[test]
    fn every_session_that_refused_loses_its_cell_not_only_the_one_named() {
        let refusing = |session: &str| Refused {
            session: session.to_owned(),
            why: "it holds a lease".to_owned(),
        };
        let mut realm = Realm {
            by: Some("WCJQSG".to_owned()),
            carries: BTreeSet::new(),
            refusing: vec![refusing("s-busy01"), refusing("s-naps02")],
            ..realm()
        };
        let (done, _) = ordered(&mut realm);
        assert_eq!(done, Err(Failed { step: Step::Push }));
        assert!(
            realm.cells.is_empty(),
            "both refusers' cells are taken away: {:?}",
            realm.cells
        );
    }

    #[test]
    fn an_ordered_carry_with_no_session_here_is_refused() {
        let mut realm = Realm {
            by: Some("WCJQSG".to_owned()),
            ..realm()
        };
        realm
            .sessions
            .retain(|one| one.machine != "skiff" || one.address == "OTHER4");
        let (done, lines) = ordered(&mut realm);
        assert_eq!(
            done,
            Err(Failed { step: Step::Find }),
            "refused as it finds"
        );
        assert_eq!(
            last_said(&lines),
            "no session runs QEST-20261107-HARBOR here, so the node can't prove who \
             orchestrates it: only the person carries what it left",
            "since only a session's steer proves who may order it"
        );
        assert!(
            realm.rest.is_none() && realm.shared.is_empty(),
            "nothing moved"
        );
    }

    #[test]
    fn an_ordered_carry_passes_over_a_parked_session_no_quest_holds_and_names_it() {
        let mut mixed = Realm {
            by: Some("WCJQSG".to_owned()),
            unheld: ["s-busy01", "s-naps02"].map(str::to_owned).into(),
            ..realm()
        };
        let (done, lines) = ordered(&mut mixed);
        let carried = done.expect("carried");
        let steered: Vec<&str> = mixed.steered.iter().map(|(at, _)| at.as_str()).collect();
        assert_eq!(
            steered,
            ["BUSY01"],
            "the parked one isn't told, and one running is, so a refusal of it is said: \
             {lines:?}"
        );
        assert_eq!(carried.skipped, ["NAPS02"], "the carry's output names it");
        let found = lines
            .iter()
            .find(|line| line["step"] == "find" && line["state"] == "done")
            .and_then(|line| line["said"].as_str())
            .unwrap_or_default();
        assert_eq!(
            found,
            "BUSY01 for QEST-20261107-HARBOR, going to tern; NAPS02 parked where \
             QEST-20261107-HARBOR's record alone doesn't hold it, so who orchestrates it can't \
             be told, and it stays here",
            "and so does its find"
        );

        let mut alone = Realm {
            by: Some("WCJQSG".to_owned()),
            unheld: ["s-naps02"].map(str::to_owned).into(),
            ..realm()
        };
        alone
            .sessions
            .retain(|one| one.machine != "skiff" || one.address == "NAPS02");
        let (done, lines) = ordered(&mut alone);
        assert_eq!(
            done,
            Err(Failed { step: Step::Find }),
            "none proved is refused"
        );
        assert_eq!(
            last_said(&lines),
            "no session runs QEST-20261107-HARBOR here, so the node can't prove who \
             orchestrates it: only the person carries what it left (NAPS02 parked where \
             QEST-20261107-HARBOR's record alone doesn't hold it, so who orchestrates it \
             can't be told, and it stays here)",
            "naming the one passed over"
        );
        assert!(alone.steered.is_empty(), "and nobody told");
    }

    #[test]
    fn an_ordered_carry_passes_over_a_parked_session_another_quests_record_holds() {
        let other = |sessions: &[&str]| {
            json!({"id": "QEST-20261107-OTHERS", "orchestrator": "WCJQSG",
                   "sessions": sessions})
        };
        // Held by its quest's record and another's, the node's steer can't
        // tell which orchestrates it; held by another's alone, the steer
        // would prove that quest's orchestrator, not this one's.
        for (held, by) in [
            (BTreeSet::new(), "two records"),
            (
                ["s-naps02".to_owned()].into(),
                "another quest's record alone",
            ),
        ] {
            let mut realm = Realm {
                by: Some("WCJQSG".to_owned()),
                unheld: held,
                other_records: vec![other(&["s-naps02"])],
                ..realm()
            };
            let (done, lines) = ordered(&mut realm);
            let carried = done.expect("carried");
            let steered: Vec<&str> = realm.steered.iter().map(|(at, _)| at.as_str()).collect();
            let skipped: Vec<&str> = carried.skipped.iter().map(String::as_str).collect();
            assert_eq!(
                (steered, skipped),
                (vec!["BUSY01"], vec!["NAPS02"]),
                "a parked session held by {by} is passed over: {lines:?}"
            );
        }
    }

    #[test]
    fn a_carry_by_the_person_never_asks_which_quest_holds_a_session() {
        let mut person = Realm {
            unheld: ["s-naps02"].map(str::to_owned).into(),
            unsaid_quests: Some("the node serves no quests' record".to_owned()),
            ..realm()
        };
        let (done, lines) = carried(&mut person, "tern");
        let carried = done.expect("carried");
        let steered: Vec<&str> = person.steered.iter().map(|(at, _)| at.as_str()).collect();
        assert_eq!(steered, ["BUSY01", "NAPS02"], "each told: {lines:?}");
        assert!(carried.skipped.is_empty(), "none passed over");

        let mut unsaid = Realm {
            by: Some("WCJQSG".to_owned()),
            unsaid_quests: Some("the node serves no quests' record".to_owned()),
            ..realm()
        };
        let (done, lines) = ordered(&mut unsaid);
        assert_eq!(
            (done, last_said(&lines).as_str()),
            (
                Err(Failed { step: Step::Find }),
                "which quest's record holds each of QEST-20261107-HARBOR's sessions can't be \
                 told: the node serves no quests' record"
            ),
            "an ordered carry that can't tell is refused before telling any"
        );
    }

    /// The session, or quest, each start arrives with.
    fn arrivals(started: &[Start]) -> Vec<&str> {
        started
            .iter()
            .filter_map(|one| one.command.get(6).map(String::as_str))
            .collect()
    }

    // The share is to read where a start's mark says it started, so the
    // mark is made with the machine carried to, never the one left.
    #[test]
    fn each_start_is_marked_with_the_machine_it_started_on() {
        let mut realm = realm();
        carried(&mut realm, "tern").0.expect("the carry");
        let on: BTreeSet<&str> = realm.marked_on.values().map(String::as_str).collect();
        assert_eq!(
            (realm.marked_on.len(), on),
            (realm.marks.len(), BTreeSet::from(["tern"])),
            "each session marked started is marked as on tern"
        );
    }

    #[test]
    fn a_later_carry_starts_only_what_was_carried_since() {
        let mut realm = realm();
        carried(&mut realm, "tern").0.expect("the first carry");
        realm.started.clear();
        realm.sessions = vec![session("FRESH5", "skiff", QUEST, "busy", &json!({}))];
        realm.carries.insert("s-fresh5".to_owned());
        let (done, lines) = carried(&mut realm, "tern");
        done.expect("the later carry");
        assert_eq!(
            arrivals(&realm.started),
            ["s-fresh5"],
            "what the first carry started there starts no more: {lines:?}"
        );
    }

    #[test]
    fn a_carry_taken_again_after_a_start_went_unanswered_joins_the_start_that_landed() {
        let mut realm = Realm {
            unanswered: Some("s-naps02".to_owned()),
            ..realm()
        };
        let (done, _) = carried(&mut realm, "tern");
        assert_eq!(
            done,
            Err(Failed { step: Step::Start }),
            "it fails at the start, which landed all the same"
        );
        let (done, lines) = carried(&mut realm, "tern");
        done.expect("taken again, it goes through");
        assert_eq!(
            arrivals(&realm.started),
            ["s-busy01", "s-naps02", QUEST, "s-gone"],
            "the one that landed unanswered starts once, joined when asked again: {lines:?}"
        );
    }

    #[test]
    fn a_session_carried_again_after_it_started_asks_its_start_afresh() {
        let mut realm = realm();
        carried(&mut realm, "tern").0.expect("the first carry");
        let first: Vec<Start> = std::mem::take(&mut realm.started);
        assert!(
            first.iter().all(|one| one.once.is_some()),
            "each start is asked under a name: {first:?}"
        );
        // Back on skiff, and carried to tern again.
        realm.sessions = vec![session("BUSY01", "skiff", QUEST, "busy", &json!({}))];
        carried(&mut realm, "tern").0.expect("the second carry");
        assert_eq!(arrivals(&realm.started), ["s-busy01"], "it starts again");
        assert!(
            first.iter().all(|one| one.once != realm.started[0].once),
            "under a name the first carry's starts didn't have: {:?}",
            realm.started[0].once
        );
    }

    #[test]
    fn a_carry_taken_again_after_a_start_failed_starts_only_what_had_not() {
        let mut realm = Realm {
            refuses: Some("s-naps02".to_owned()),
            ..realm()
        };
        let (done, lines) = carried(&mut realm, "tern");
        assert_eq!(
            done,
            Err(Failed { step: Step::Start }),
            "it fails at the start"
        );
        let said = last_said(&lines);
        assert!(said.contains("NAPS02"), "naming the one refused: {said}");
        assert!(
            said.contains("BUSY01, s-gone started there"),
            "and those that did: {said}"
        );
        assert_eq!(
            arrivals(&realm.started),
            ["s-busy01", QUEST, "s-gone"],
            "every other was asked all the same, since each told has ended here"
        );
        realm.refuses = None;
        let (done, lines) = carried(&mut realm, "tern");
        done.expect("taken again, it goes through");
        assert_eq!(
            arrivals(&realm.started),
            ["s-busy01", QUEST, "s-gone", "s-naps02"],
            "each carried session starts once, those not yet started now: {lines:?}"
        );
    }

    #[test]
    fn a_start_that_fails_first_leaves_the_rest_asked() {
        let mut realm = Realm {
            refuses: Some("s-busy01".to_owned()),
            ..realm()
        };
        let (done, lines) = carried(&mut realm, "tern");
        assert_eq!(done, Err(Failed { step: Step::Start }));
        assert_eq!(
            arrivals(&realm.started),
            ["s-naps02", QUEST, "s-gone"],
            "the others start though the first was refused: {lines:?}"
        );
        let said = last_said(&lines);
        assert!(
            said.contains("BUSY01 didn't start on tern") && said.contains("stays in the handover"),
            "naming the one refused and where its work is: {said}"
        );
        assert!(
            !steps(&lines).contains(&"close doing".to_owned()),
            "and nothing after the start runs: {lines:?}"
        );
    }

    // 8855BD77's council (23 November): a start whose mark failed was
    // said not to have started, sending the person to start it again.
    #[test]
    fn a_start_whose_mark_fails_is_said_to_have_started() {
        let mut realm = Realm {
            unmarkable: Some("s-busy01".to_owned()),
            ..realm()
        };
        let (done, lines) = carried(&mut realm, "tern");
        assert_eq!(done, Err(Failed { step: Step::Start }));
        let said = last_said(&lines);
        assert!(
            said.contains("BUSY01 started on tern, but its done file here couldn't be marked")
                && said.contains("move it out of the handover before carrying again"),
            "naming what to do about its mark: {said}"
        );
        assert!(
            said.contains("BUSY01, NAPS02, s-gone started there"),
            "and counting it among those that started: {said}"
        );
        assert!(
            !said.contains("for the person's carry to start"),
            "never sending the person to start it again: {said}"
        );
    }

    /// Why these tests' done files start nothing.
    const NO_CARRYS: &str = "it holds no carry's done file";

    /// What a carry that fails at its last look says it does, and what
    /// one taken again would.
    const STOPS: &str = "the carry stops rather than be said whole without them, and what \
                         else was carried waits in the handover; a person's carry taken \
                         again goes on without a session that has ended here, and stops \
                         so again while the quest's own done file starts nothing";

    /// How many done files a carry of HARBOR from skiff to tern gathers
    /// in `realm`, having told the sessions at `addresses`, or why it
    /// fails.
    fn gathered_of(realm: &mut Realm, addresses: &[&str], whole: bool) -> Result<usize, String> {
        let told: Vec<Session> = realm
            .sessions
            .iter()
            .filter(|one| addresses.contains(&one.address.as_str()))
            .cloned()
            .collect();
        let named = (QUEST, "skiff", "tern");
        super::gathered(realm, named, (&told, whole), &mut |_| {}).map(|done| done.len())
    }

    /// A session's id and why nothing starts from its done file.
    fn left_out(session: &str, why: &str) -> (String, String) {
        (session.to_owned(), why.to_owned())
    }

    // Council 000083: passed over, the done file of a session the carry
    // told was waited on for its whole patience and then said never
    // written. Council 000086: failed at once instead, the carry of a
    // session whose done file an earlier carry left broken, or that was
    // read half written, stopped though the session told was about to
    // write a good one. So it is waited on as one not yet written, and
    // a carry whose patience ends says which and why.
    #[test]
    fn a_told_sessions_done_file_that_starts_nothing_is_waited_on_and_said_with_why() {
        let mut realm = Realm {
            unfit: vec![left_out("s-naps02", NO_CARRYS)],
            ..realm()
        };
        realm.write("s-busy01");
        let failed = gathered_of(&mut realm, &["BUSY01", "NAPS02", "OLDNAP"], false);
        assert_eq!(
            realm.patience, 0,
            "it is waited on for the carry's patience"
        );
        assert_eq!(
            failed,
            Err(format!(
                "NAPS02, OLDNAP didn't carry its work in time; NAPS02 left a done file \
                 nothing starts from, since {NO_CARRYS}"
            )),
            "which, ended, says who was late, and why of the one whose file is there"
        );

        // The session told writes its own as the carry waits on it.
        let mut mended = Realm {
            unfit: vec![left_out("s-naps02", NO_CARRYS)],
            writes_as_waited: vec!["s-naps02".to_owned()],
            ..self::realm()
        };
        mended.write("s-busy01");
        assert_eq!(
            gathered_of(&mut mended, &["BUSY01", "NAPS02"], false),
            Ok(2),
            "one written afresh while it is waited on is carried"
        );
    }

    // Council 000086: a told session's done file that was read while it
    // was waited on and starts nothing at the carry's last look, taken
    // once `pi-carry` had run, was left out unsaid: the carry was said
    // whole with its session ended here and started nowhere. Council
    // 000089: only the first such session was named.
    #[test]
    fn a_told_sessions_done_file_that_starts_nothing_at_the_last_look_fails_the_carry() {
        let mut realm = Realm {
            spoils: vec![
                left_out("s-busy01", NO_CARRYS),
                left_out("s-naps02", "it is no file"),
            ],
            ..realm()
        };
        realm.write("s-busy01");
        realm.write("s-naps02");
        assert_eq!(
            gathered_of(&mut realm, &["BUSY01", "NAPS02"], true),
            Err(format!(
                "BUSY01 carried its work, but nothing starts from its done file now, since \
                 {NO_CARRYS}; NAPS02 carried its work, but nothing starts from its done \
                 file now, since it is no file: {STOPS}"
            )),
            "the carry fails, naming each session and why"
        );

        // Council 000093: nothing held a carry that isn't whole to it.
        let mut some = Realm {
            spoils: vec![left_out("s-naps02", NO_CARRYS)],
            ..self::realm()
        };
        some.write("s-busy01");
        some.write("s-naps02");
        assert_eq!(
            gathered_of(&mut some, &["BUSY01", "NAPS02"], false),
            Err(format!(
                "NAPS02 carried its work, but nothing starts from its done file now, since \
                 {NO_CARRYS}: {STOPS}"
            )),
            "as does a carry of some of the quest's sessions"
        );
        // Council 000096: the failure said a carry taken again goes on
        // without them, and nothing took one again. It tells no session
        // that has ended, so that one's done file is no told session's.
        assert_eq!(
            gathered_of(&mut some, &["BUSY01"], false),
            Ok(1),
            "and one taken again that tells NAPS02 no longer goes on without it"
        );

        // One no session told is filed as fails no carry, at any look.
        let mut strays = Realm {
            unfit: vec![left_out("s-stray", NO_CARRYS)],
            spoils: vec![left_out("s-other", NO_CARRYS)],
            ..self::realm()
        };
        strays.write("s-busy01");
        assert_eq!(
            gathered_of(&mut strays, &["BUSY01"], true),
            Ok(3),
            "while a done file that is no told session's fails none"
        );
    }

    // Council 000086: the quest's own done file, which names the trees
    // no session held, was passed over as any that starts nothing is,
    // and a whole carry said whole without them. Council 000089: failed
    // at any look, it stopped a carry that isn't whole, which never
    // takes that file up, and a whole one before its own `pi-carry` had
    // written it afresh.
    #[test]
    fn the_quests_own_done_file_that_starts_nothing_fails_a_whole_carry_at_its_last_look() {
        let own = || vec![left_out(QUEST, NO_CARRYS)];
        let gathered_in = |mut realm: Realm, whole: bool| {
            realm.write("s-busy01");
            gathered_of(&mut realm, &["BUSY01"], whole)
        };
        let stops = Err(format!(
            "{QUEST}'s own done file, which names the trees no session held, starts \
             nothing, since {NO_CARRYS}: {STOPS}"
        ));

        let mut spoilt = Realm {
            spoils: own(),
            ..realm()
        };
        spoilt.write("s-busy01");
        assert_eq!(
            gathered_of(&mut spoilt, &["BUSY01"], true),
            stops,
            "left so by the carry's own `pi-carry`, it fails a whole carry"
        );
        // Council 000096: the failure said a carry taken again goes on
        // without it, which no whole carry does.
        assert_eq!(
            gathered_of(&mut spoilt, &[], true),
            stops,
            "and one taken again, telling no session, while it stays so"
        );
        let stale = || Realm {
            unfit: own(),
            ..realm()
        };
        assert_eq!(
            gathered_in(stale(), false),
            Ok(1),
            "a carry that isn't whole never takes it up, and passes it over"
        );
        assert_eq!(
            gathered_in(stale(), true),
            Ok(3),
            "and one an earlier carry left fails none whose `pi-carry` writes it afresh"
        );
    }

    // The council on the wait for done files (000112), 8 December
    // 2026: the share step waited by the carry's own wait begun
    // afresh, which put five minutes in place of what the carry had
    // left for its sessions to end, and began the four hours its
    // starts have to run before any was asked.
    #[test]
    fn the_wait_for_done_files_is_its_own_and_begins_none_of_the_carrys_afresh() {
        let mut realm = realm();
        // None of the carry's own wait is left, so a wait for done
        // files that spent it would end at its first look.
        realm.patience = 0;
        realm.done_owed = vec![
            vec!["s-busy01".to_owned(), "s-naps02".to_owned()],
            vec!["s-naps02".to_owned()],
            Vec::new(),
        ];
        let (done, lines) = carried(&mut realm, "tern");
        done.unwrap_or_else(|_| panic!("carried once tern holds each: {lines:?}"));
        assert_eq!(
            realm.holds_afresh, 2,
            "its own wait begins as it first waits, and again as fewer are owed"
        );
        assert_eq!(
            realm.afreshes, 1,
            "and the carry's begins afresh once, for its starts to run, as with no wait"
        );
    }

    // The same round: a ledger that can't be read was waited on as a
    // machine that holds nothing, and said as one.
    #[test]
    fn a_carry_that_cant_tell_what_the_machine_holds_says_why_and_starts_nothing() {
        let mut realm = realm();
        realm.done_untold = Some("its ledger can't be read: denied".to_owned());
        let (done, lines) = carried(&mut realm, "tern");
        assert_eq!(done, Err(Failed { step: Step::Share }), "{lines:?}");
        assert!(realm.started.is_empty(), "nothing was started there");
        let said = last_said(&lines);
        assert!(
            said.starts_with("whether tern holds the done file of BUSY01, NAPS02")
                && said.contains(
                    " can't be told (its ledger can't be read: denied), so no session was \
                     started there; each waits in the handover here."
                ),
            "it says it couldn't tell, and why, and not that tern holds none: {said}"
        );
    }

    // The same round: the done files a worker beside never said it
    // holds were named for every start, one seen to run there among
    // them, with the way to open it here again; and not at all where
    // this machine's node stopped.
    #[test]
    fn a_done_file_never_held_is_said_of_the_starts_still_silent_alone() {
        let beside = || {
            let mut realm = realm();
            realm.far = Far::StartedFirst;
            realm.done_owed = vec![vec!["s-busy01".to_owned(), "s-naps02".to_owned()]];
            realm.silent = ["s-naps02"].map(str::to_owned).into();
            realm
        };
        let unheld = "tern hasn't said it holds the done file of NAPS02 as it stands here, so \
                      its arrival there may have nothing whole to begin from; should it \
                      never run, take up here again a session that has ended here, with \
                      `PI_CARRIED_OPEN_HERE=ID pi --session ID`, by its id: s-naps02";
        let mut realm = beside();
        let (done, lines) = carried(&mut realm, "tern");
        assert_eq!(done, Err(Failed { step: Step::Answer }), "{lines:?}");
        let said = last_said(&lines);
        assert!(
            said.contains(unheld) && !said.contains("s-busy01"),
            "one seen to run there is offered no way back: {said}"
        );
        assert_eq!(realm.noted, [unheld], "nor is it in the log");

        let mut stops = beside();
        stops.node = Node::Stops;
        let (done, lines) = carried(&mut stops, "tern");
        assert_eq!(done, Err(Failed { step: Step::Answer }), "{lines:?}");
        let said = last_said(&lines);
        assert!(
            said.contains("this machine's node stopped before it could see them run")
                && said.contains("tern hasn't said it holds the done file of "),
            "a node that stops says what was never held too: {said}"
        );
        assert_eq!(stops.noted.len(), 1, "and the log does: {:?}", stops.noted);
    }

    // The second council on the wait for done files (000002 of 8
    // December 2026): nothing saw the wait begin afresh for a quest
    // seen to cross, which is all that keeps a done file behind a
    // large tree from failing its carry; a hub's carry of 7 December
    // failed so at its last step.
    #[test]
    fn the_wait_for_done_files_begins_afresh_while_the_quest_is_seen_to_cross() {
        let owed = |files| Uncrossed {
            files,
            bytes: 1_000,
            asked: 0,
        };
        let mut realm = realm();
        // One done file owed for more looks than one wait lasts,
        // while fewer of the quest's files are owed at each.
        realm.done_owed = vec![vec!["s-naps02".to_owned()]; 6];
        realm.done_owed.push(Vec::new());
        realm.owed = (2..=7).rev().map(owed).collect();
        let (done, lines) = carried(&mut realm, "tern");
        done.unwrap_or_else(|_| panic!("carried once tern holds it: {lines:?}"));
        assert!(
            realm.holds_afresh > 1,
            "the wait began afresh as the quest crossed: {}",
            realm.holds_afresh
        );

        let mut still = realm_owing_one();
        still.owed = vec![owed(7)];
        let (done, lines) = carried(&mut still, "tern");
        assert_eq!(done, Err(Failed { step: Step::Share }), "{lines:?}");
        let said = last_said(&lines);
        assert!(
            said.contains(&format!(
                "each waits in the handover here; at most 7 files of {QUEST}, 1 kB in \
                 all, still to reach tern as the wait ended, none of it seen to move for \
                 the whole of it,"
            )),
            "one that never moves fails saying what still had to cross: {said}"
        );
        assert!(
            said.contains(". Carry again, which goes on from what tern holds by then, or "),
            "and that a carry made again goes on from there: {said}"
        );
    }

    /// A realm whose carry to tern finds one done file never held.
    fn realm_owing_one() -> Realm {
        let mut realm = realm();
        realm.done_owed = vec![vec!["s-naps02".to_owned()]];
        realm
    }

    // The same round: a node that stopped while the carry waited for
    // done files was a branch nothing could reach, and its line laid
    // the stop to the other machine's files.
    #[test]
    fn a_node_that_stops_as_done_files_are_waited_for_is_said_as_why_nothing_started() {
        let mut realm = realm_owing_one();
        realm.node = Node::StopsHolding;
        let (done, lines) = carried(&mut realm, "tern");
        assert_eq!(done, Err(Failed { step: Step::Share }), "{lines:?}");
        assert!(realm.started.is_empty(), "nothing was started there");
        let said = last_said(&lines);
        assert!(
            said.starts_with(
                "this machine's node stopped before tern said it holds the done file of \
                 NAPS02 as it stands here, so no session was started there; each waits in \
                 the handover here. Carry again once this machine's node is back, or "
            ),
            "the stop is this machine's, and so is what to wait for: {said}"
        );
    }

    // Our council on the hold of a machine a carry failed at (000295,
    // 11 December 2026): a carry whose share failed because the
    // machine it went to never came to hold the handover left a line
    // that said `share` and no more, as one whose own mark or gift
    // failed here does. A node easing its machine could not tell a
    // room that takes no handover from a fault of its own, so it held
    // neither and handed that room its next session five minutes on.
    // The carry now says where that failure arose, in a word of its
    // own on its failed line, never in the prose beside it.
    #[test]
    fn a_share_the_machine_it_goes_to_never_held_says_its_failure_arose_there() {
        let mut realm = realm_owing_one();
        let (done, lines) = carried(&mut realm, "tern");
        assert_eq!(done, Err(Failed { step: Step::Share }), "{lines:?}");
        let (last, before) = lines.split_last().expect("its failed line");
        assert_eq!(
            (&last["state"], &last["where"]),
            (&json!("failed"), &json!("there")),
            "its failed line says the failure arose where it went: {last}"
        );
        assert!(
            before.iter().all(|line| line.get("where").is_none()),
            "and no line before it says where: {lines:?}"
        );
    }

    // What that word must leave be: a share that failed otherwise
    // says nothing of where, so nothing reads it as the other
    // machine's doing. This machine's node stopping as the done
    // files were waited for is this machine's; what the other holds
    // that can't be told, and a gift that can't be said to stand,
    // prove nothing of it.
    #[test]
    fn a_share_that_failed_on_this_machine_says_nothing_of_where() {
        let stops: fn(&mut Realm) = |realm| realm.node = Node::StopsHolding;
        let untold: fn(&mut Realm) =
            |realm| realm.done_untold = Some("its ledger can't be read: denied".to_owned());
        let unsaid: fn(&mut Realm) = |realm| {
            realm.done_owed = Vec::new();
            realm.lent = [("tern".to_owned(), Lent::TakesCarries)].into();
            realm.unsaid = Some("tern is no longer given it to write".to_owned());
        };
        for (case, lay) in [
            ("its node stopped", stops),
            ("its ledger can't be read", untold),
            ("its gift can't be said to stand", unsaid),
        ] {
            let mut realm = realm_owing_one();
            lay(&mut realm);
            let (done, lines) = carried(&mut realm, "tern");
            assert_eq!(done, Err(Failed { step: Step::Share }), "{case}: {lines:?}");
            assert!(
                lines.iter().all(|line| line.get("where").is_none()),
                "{case}: no line says where: {lines:?}"
            );
        }
    }

    // The same round: what a machine asked each start first is said
    // to lack named no done file of the quest's own work, whose start
    // is never seen to run; and nothing ran its words where what the
    // machine holds can't be told.
    #[test]
    fn a_machine_started_first_is_said_to_lack_the_quests_own_and_what_cant_be_told() {
        let first = || {
            let mut realm = realm();
            realm.far = Far::StartedFirst;
            realm.silent = ["s-naps02"].map(str::to_owned).into();
            realm
        };
        let back = "should it never run, take up here again a session that has ended here, \
                    with `PI_CARRIED_OPEN_HERE=ID pi --session ID`, by its id: s-naps02";
        let mut own = first();
        own.done_owed = vec![vec![QUEST.to_owned(), "s-naps02".to_owned()]];
        let (done, lines) = carried(&mut own, "tern");
        assert_eq!(done, Err(Failed { step: Step::Answer }), "{lines:?}");
        let said = last_said(&lines);
        assert!(
            said.contains(&format!(
                "tern hasn't said it holds the done file of the quest's own work, NAPS02 \
                 as it stands here, so its arrival there may have nothing whole to begin \
                 from; {back}"
            )),
            "the quest's own start is never seen to run, so its file is named: {said}"
        );

        let mut untold = first();
        untold.done_untold = Some("its ledger can't be read: denied".to_owned());
        let (done, lines) = carried(&mut untold, "tern");
        assert_eq!(done, Err(Failed { step: Step::Answer }), "{lines:?}");
        let unheld = format!(
            "whether tern holds the done file of NAPS02, the quest's own work can't be \
             told (its ledger can't be read: denied), so its arrival there may have \
             nothing whole to begin from; {back}"
        );
        let said = last_said(&lines);
        assert!(said.contains(&unheld), "it says it couldn't tell: {said}");
        assert_eq!(untold.noted, [unheld], "and so does the log");
    }

    /// A realm whose carry to tern, a worker lent for carries, finds
    /// one done file never held.
    fn realm_owing_a_worker() -> Realm {
        let mut realm = realm_owing_one();
        realm.lent = [("tern".to_owned(), Lent::TakesCarries)].into();
        realm
    }

    // KP0L6A's abb0a17b (8 December 2026): a carry whose share failed
    // left the machine it went to given the quest to write until a
    // person took it back by hand, and a carry made by software has
    // nobody to.
    #[test]
    fn a_carry_whose_share_fails_takes_back_the_gift_it_made() {
        let mut realm = realm_owing_a_worker();
        let (done, lines) = carried(&mut realm, "tern");
        assert_eq!(done, Err(Failed { step: Step::Share }), "{lines:?}");
        assert_eq!(realm.taken_back, ["tern"], "its own gift is taken back");
        assert!(realm.stood.is_empty(), "and never said to stand");
        let said = last_said(&lines);
        assert!(
            said.contains(&format!(
                "each waits in the handover here, and {QUEST} is taken back from tern, \
                 which this carry gave it to write. Carry again, which goes on from what \
                 tern holds by then"
            )),
            "the failure says so, and that a carry made again goes on: {said}"
        );
    }

    #[test]
    fn a_gift_a_failed_share_cant_take_back_is_said_with_how_a_person_does() {
        let mut realm = realm_owing_a_worker();
        realm.gift = Gift::Kept("its gifts are held by another".to_owned());
        let (done, lines) = carried(&mut realm, "tern");
        assert_eq!(done, Err(Failed { step: Step::Share }), "{lines:?}");
        let said = last_said(&lines);
        assert!(
            said.contains(&format!(
                "each waits in the handover here, and {QUEST} stays given to tern to \
                 write, as this carry gave it, since it couldn't be taken back (its gifts \
                 are held by another); `mycelium unshare {QUEST} --from tern` takes it \
                 back. Carry again"
            )),
            "what stands is said, with why and how it is taken back: {said}"
        );
    }

    // A session started there writes the quest, so the gift stands
    // from before the first start: a carry that failed later, or one
    // made again that failed, would else take it from under it.
    #[test]
    fn a_carry_that_shares_says_its_gift_stands_before_any_start_is_asked() {
        let mut realm = realm();
        realm.lent = [("tern".to_owned(), Lent::TakesCarries)].into();
        let (done, lines) = carried(&mut realm, "tern");
        assert!(done.is_ok(), "{lines:?}");
        assert_eq!(
            realm.stood,
            [("tern".to_owned(), 0)],
            "said once, with no start asked yet"
        );
        assert!(!realm.started.is_empty(), "and then its sessions start");
        assert!(realm.taken_back.is_empty(), "nothing is taken back");
    }

    // The same word of KP0L6A's: the wait may last half an hour, and
    // one line followed by nothing reads as a carry that hung.
    #[test]
    fn a_carry_waiting_for_done_files_says_so_again_each_minute() {
        let mut realm = realm_owing_one();
        // Forty looks, two seconds apart.
        realm.afresh = 40;
        let (done, lines) = carried(&mut realm, "tern");
        assert_eq!(done, Err(Failed { step: Step::Share }), "{lines:?}");
        let still: Vec<&str> = lines
            .iter()
            .filter_map(|line| line["said"].as_str())
            .filter(|said| said.starts_with("still waiting"))
            .collect();
        assert_eq!(
            still,
            ["still waiting for tern to say it holds the done file of NAPS02, 60 s"],
            "once in its eighty seconds, with how long it has waited: {lines:?}"
        );
    }

    #[test]
    fn a_gift_that_stood_before_a_carry_stays_as_its_share_fails() {
        let mut realm = realm_owing_a_worker();
        realm.gift = Gift::StoodBefore;
        let (done, lines) = carried(&mut realm, "tern");
        assert_eq!(done, Err(Failed { step: Step::Share }), "{lines:?}");
        assert!(realm.taken_back.is_empty(), "none of the carry's own");
        let said = last_said(&lines);
        assert!(
            said.contains("each waits in the handover here. Carry again"),
            "and the failure says nothing of it: {said}"
        );
    }

    // The council on #1844 (000003, 8 December 2026): a gift that
    // couldn't be said to stand failed the step with the gift left
    // where it was and unsaid, and no test made it fail.
    #[test]
    fn a_gift_that_cant_be_said_to_stand_starts_nothing_and_is_taken_back() {
        let mut realm = realm();
        realm.lent = [("tern".to_owned(), Lent::TakesCarries)].into();
        realm.unsaid = Some("tern is no longer given it to write".to_owned());
        let (done, lines) = carried(&mut realm, "tern");
        assert_eq!(done, Err(Failed { step: Step::Share }), "{lines:?}");
        assert!(realm.started.is_empty(), "no start is asked: {lines:?}");
        assert_eq!(realm.taken_back, ["tern"], "its own gift is taken back");
        let said = last_said(&lines);
        assert!(
            said.contains(&format!(
                "{QUEST} is shared with tern, but tern is no longer given it to write, \
                 so no session was started there; each waits in the handover here, and \
                 {QUEST} is taken back from tern, which this carry gave it to write. \
                 Carry again"
            )),
            "the failure says why, and what became of the gift: {said}"
        );
    }

    // The same council: eighty seconds showed the line once, which
    // can't tell a line said each minute from one said once, nor
    // seconds since the wait began from seconds since the last line.
    #[test]
    fn a_carry_waiting_three_minutes_says_each_minute_how_long_it_has_waited() {
        let mut realm = realm_owing_one();
        // A hundred looks, two seconds apart.
        realm.afresh = 100;
        let (done, lines) = carried(&mut realm, "tern");
        assert_eq!(done, Err(Failed { step: Step::Share }), "{lines:?}");
        let still: Vec<&str> = lines
            .iter()
            .filter_map(|line| line["said"].as_str())
            .filter(|said| said.starts_with("still waiting"))
            .collect();
        let waited = |seconds: u32| {
            format!("still waiting for tern to say it holds the done file of NAPS02, {seconds} s")
        };
        assert_eq!(
            still,
            [waited(60), waited(120), waited(180)],
            "each minute, counted from when the wait began: {lines:?}"
        );
    }

    // Read on 8 December 2026, before a session whose carry failed was
    // first started again here: a carry took any done file not yet
    // started as carried, whenever it was written, so such a session,
    // carried again, would have been taken as carried at once by the
    // file its failed carry left, and started where it went from that
    // while it still wrote the next.
    #[test]
    fn a_told_sessions_done_file_an_earlier_carry_left_is_waited_past() {
        let mut realm = Realm {
            earlier: vec!["s-busy01".to_owned()],
            ..realm()
        };
        realm.write("s-busy01");
        let failed = gathered_of(&mut realm, &["BUSY01"], false);
        assert_eq!(
            realm.patience, 0,
            "it is waited on for the carry's patience"
        );
        assert_eq!(
            failed,
            Err("BUSY01 didn't carry its work in time".to_owned()),
            "as one not yet written, since the session told writes it afresh"
        );

        // What rests in the handover from an earlier carry, its session
        // told nothing now, is carried on from, as before.
        let mut resting = Realm {
            earlier: vec!["s-naps02".to_owned()],
            ..self::realm()
        };
        resting.write("s-busy01");
        resting.write("s-naps02");
        assert_eq!(
            gathered_of(&mut resting, &["BUSY01"], false),
            Ok(2),
            "only a session told is held to a done file of this carry's"
        );
    }

    // 8 December 2026: the word a failed carry leaves for the
    // harness answers a done file by the time that file says, and a
    // later carry pushes a done file at rest again as it stands.
    // Its name is older than the order it now shows: the words go
    // once the carry holds each done file, after its push and before
    // its share.
    #[test]
    fn the_words_an_earlier_failure_left_go_before_a_carry_pushes() {
        let mut realm = realm();
        let (done, lines) = carried(&mut realm, "tern");
        done.unwrap_or_else(|_| panic!("it is carried: {}", last_said(&lines)));
        assert_eq!(
            realm.forgot_before_share,
            Some(true),
            "taken away, and before anything was shared"
        );
    }

    /// The sessions whose words `realm`'s carry took away, each time
    /// it took any.
    fn forgot(realm: &Realm) -> Vec<Vec<String>> {
        realm.forgot_of.clone()
    }

    // A carry of one session took away the word a sibling's failed
    // carry had just left, as that failure was bringing the sibling
    // back by it, so its join saw none and nothing started (council
    // 000004 of 8 December 2026).
    #[test]
    fn a_carry_that_starts_only_what_it_told_takes_away_only_their_words() {
        let mut own = realm();
        // An earlier carry left NAPS02's done file unstarted.
        own.write("s-naps02");
        let _ = itself(&mut own, "s-busy01");
        let (done, lines) = told(&mut own, "s-busy01", false, "BUSY01");
        done.unwrap_or_else(|_| panic!("it is carried: {}", last_said(&lines)));
        assert_eq!(
            forgot(&own),
            [vec!["s-busy01".to_owned()]],
            "the word of the one it told, and no other session's"
        );
    }

    // A carry of all that rests took every word away as it gathered,
    // the word of a done file it then found another holding among
    // them: where that was the node bringing its session back, the
    // start it had just asked found no word and opened nothing, and
    // the carry left the done file too (a reader's row of 9 December
    // 2026).
    #[test]
    fn a_carry_takes_away_the_words_of_what_it_holds_alone() {
        let mut realm = Realm {
            held_elsewhere: vec!["s-gone".to_owned()],
            ..realm()
        };
        let (done, lines) = carried(&mut realm, "tern");
        done.unwrap_or_else(|_| panic!("the rest is carried: {}", last_said(&lines)));
        assert_eq!(
            forgot(&realm),
            [[QUEST, "s-busy01", "s-naps02"].map(str::to_owned).to_vec()],
            "the word of each done file it holds, and never of the one another holds"
        );
    }

    // Two carries held one done file: this one gathered it, the other
    // failed since and left its word, and its node brings the session
    // back here by it, as this one started it where it went (council
    // 000005 of 8 December 2026).
    #[test]
    fn a_carry_starts_none_whose_word_was_left_since_it_gathered() {
        let mut realm = Realm {
            worded: vec!["s-gone".to_owned()],
            ..realm()
        };
        let (done, lines) = carried(&mut realm, "tern");
        assert_eq!(
            done,
            Err(Failed { step: Step::Start }),
            "it fails at the start"
        );
        assert_eq!(
            arrivals(&realm.started),
            ["s-busy01", "s-naps02", QUEST],
            "every other is started, and that one by nobody"
        );
        assert_eq!(
            realm.marks.get("s-gone"),
            None,
            "nor is its done file marked started"
        );
        let said = last_said(&lines);
        let words = "s-gone isn't started on tern: a carry of it that failed since this one \
                     gathered left word that nothing of it started, so it may run here again";
        assert!(said.contains(words), "{words}: {said}");
    }

    // Two carries gathered one done file and each started its session,
    // on two machines where they went to two (council 000005 of 8
    // December 2026).
    #[test]
    fn a_carry_starts_nothing_of_a_done_file_another_carry_holds() {
        let mut realm = Realm {
            held_elsewhere: vec!["s-gone".to_owned()],
            ..realm()
        };
        let (done, lines) = carried(&mut realm, "tern");
        done.unwrap_or_else(|_| panic!("the rest is carried: {}", last_said(&lines)));
        assert_eq!(
            arrivals(&realm.started),
            ["s-busy01", "s-naps02", QUEST],
            "every one it holds is started, and that one left to the carry that holds it"
        );
        assert_eq!(
            realm.marks.get("s-gone"),
            None,
            "nor is its done file marked started"
        );
    }

    #[test]
    fn a_carry_told_a_session_whose_done_file_another_holds_fails_at_its_push() {
        let mut realm = Realm {
            held_elsewhere: vec!["s-busy01".to_owned()],
            ..realm()
        };
        let (done, lines) = carried(&mut realm, "tern");
        assert_eq!(
            done,
            Err(Failed { step: Step::Push }),
            "it fails before anything is shared or started"
        );
        assert!(realm.started.is_empty(), "nothing is started");
        let said = last_said(&lines);
        // The node holds a done file as it brings its session back,
        // for a minute and more, and the words named a carry alone
        // (a reader's row of 9 December 2026).
        let words = "BUSY01's done file is held by another carry, which starts it where it \
                     goes or fails saying so, or by this machine's node as it brings that \
                     session back here, so this carry goes no further";
        assert!(said.contains(words), "{words}: {said}");
    }

    // The trees no session held go with a whole carry or it fails:
    // held by another carry, the quest's own done file was left to
    // it unsaid and the carry said whole without them (council 000006
    // of 9 December 2026).
    #[test]
    fn a_whole_carry_whose_quests_own_done_file_another_holds_fails_at_its_push() {
        let mut realm = Realm {
            held_elsewhere: vec![QUEST.to_owned()],
            ..realm()
        };
        let (done, lines) = carried(&mut realm, "tern");
        assert_eq!(
            done,
            Err(Failed { step: Step::Push }),
            "it fails before anything is shared or started"
        );
        assert!(realm.started.is_empty(), "nothing is started");
        let said = last_said(&lines);
        let words = format!(
            "{QUEST}'s own done file, which names the trees no session held, is held by \
             another carry, so this carry goes no further rather than be said whole \
             without them"
        );
        assert!(said.contains(&words), "{words}: {said}");
    }

    // The look a carry takes once it holds is its last, and what it
    // lost was judged by nobody: a told session's done file that
    // starts nothing by then was passed over unsaid, its session
    // ended here and started nowhere (council 000006 of 9 December
    // 2026).
    #[test]
    fn a_told_sessions_done_file_that_starts_nothing_once_held_fails_the_carry() {
        let mut realm = Realm {
            spoils_as_held: vec![left_out("s-busy01", NO_CARRYS)],
            ..realm()
        };
        let (done, lines) = carried(&mut realm, "tern");
        assert_eq!(
            done,
            Err(Failed { step: Step::Push }),
            "it fails before anything is shared or started"
        );
        assert!(realm.started.is_empty(), "nothing is started");
        let said = last_said(&lines);
        let words = format!(
            "BUSY01 carried its work, but nothing starts from its done file now, since \
             {NO_CARRYS}"
        );
        assert!(said.contains(&words), "{words}: {said}");
    }

    // A carry read the handover as it gathered and never again, so
    // one started from since was started a second time.
    #[test]
    fn a_done_file_started_from_as_a_carry_takes_hold_is_started_by_nobody_again() {
        let mut realm = Realm {
            started_as_held: vec!["s-gone".to_owned()],
            ..realm()
        };
        let (done, lines) = carried(&mut realm, "tern");
        done.unwrap_or_else(|_| panic!("the rest is carried: {}", last_said(&lines)));
        assert_eq!(
            arrivals(&realm.started),
            ["s-busy01", "s-naps02", QUEST],
            "read again once held, the one started from meanwhile is left"
        );
        assert_eq!(
            forgot(&realm),
            [[QUEST, "s-busy01", "s-naps02"]],
            "nor is its word taken, which the start made meanwhile may open it by"
        );
    }

    // A lead's row of 9 December 2026: a failed step's words that end
    // in no full stop, as a failed pi-carry's do in a path, ran into
    // what the node says after them («… it failed Nothing was started
    // on tern …»).
    #[test]
    fn a_failed_steps_words_end_in_a_stop_before_what_is_said_after_them() {
        let places = (QUEST, "BUSY01", "tern");
        for (said, ends) in [
            ("it failed", "it failed."),
            ("it failed.", "it failed."),
            ("did it fail?", "did it fail?"),
            ("", "it said nothing of why."),
        ] {
            let failed = ("push".to_owned(), said.to_owned());
            let ends = format!("carries it no further: {ends}");
            for told in [
                ended_said(places, Err(Some(&failed))),
                super::orchestrator_said(places, "WCJQSG", Some(&failed)),
                super::starter_said(places, "WCJQSG", Some(&failed)),
            ] {
                assert!(told.ends_with(&ends), "{said:?} ends {ends:?}: {told}");
            }
        }
        let asked = super::back_here_said((QUEST, "skiff", "tern"), "push", "it failed.");
        assert!(
            asked.contains("with nothing started on tern: it failed. You run again here"),
            "words that end in a stop gain no second: {asked}"
        );
        let not = [("BUSY01".to_owned(), "its hold stands.".to_owned())];
        let after = super::failed_here_said(("skiff", "tern"), (&[], &not), false);
        assert!(
            after.ends_with("on skiff: its hold stands."),
            "nor does why a session doesn't run again: {after}"
        );
    }

    // A keeper's row of 9 December 2026: the stop was looked for at
    // the words' last character alone, so words that close their
    // sentence inside a quote or a bracket («tern said "no room."»)
    // were given a second stop after it.
    #[test]
    fn words_that_close_inside_a_quote_or_a_bracket_gain_no_second_stop() {
        let places = (QUEST, "BUSY01", "tern");
        for (said, ends) in [
            ("tern said \"no room.\"", "tern said \"no room.\""),
            ("it failed (see its log.)", "it failed (see its log.)"),
            ("is it 'up?'", "is it 'up?'"),
            ("it failed (see its log)", "it failed (see its log)."),
            ("tern said \"no room\"", "tern said \"no room\"."),
        ] {
            let failed = ("push".to_owned(), said.to_owned());
            let told = ended_said(places, Err(Some(&failed)));
            let ends = format!("carries it no further: {ends}");
            assert!(told.ends_with(&ends), "{said:?} ends {ends:?}: {told}");
        }
    }

    // A reader's read of 9 December 2026: a room stopped after the
    // share had its carry's start answered nowhere by the sending
    // node's own placement, with nothing sent off the machine, and
    // the carry stood failed at a step by which a start may have
    // been asked. The node keeps such a failure by a step of its
    // own, which asked none, and says it to a cell as the start step
    // it is.
    #[test]
    fn a_start_this_node_proved_unsent_asked_none_and_is_said_as_the_start_step() {
        assert!(
            super::asked_no_start("start-unsent"),
            "nothing of it runs where it went"
        );
        assert!(
            !super::asked_no_start("start"),
            "a start that may have been asked still says otherwise"
        );
        let failed = (
            "start-unsent".to_owned(),
            "nowhere: tern is stopped".to_owned(),
        );
        let places = (QUEST, "BUSY01", "tern");
        for told in [
            ended_said(places, Err(Some(&failed))),
            super::orchestrator_said(places, "WCJQSG", Some(&failed)),
            super::starter_said(places, "WCJQSG", Some(&failed)),
            super::back_here_said((QUEST, "skiff", "tern"), &failed.0, &failed.1),
        ] {
            assert!(
                told.contains("failed at its start step"),
                "a cell reads the carry's own step: {told}"
            );
        }
    }

    // What our council (000224) found no test beside it held: the
    // arrival of a quest's own trees is read off a start's words
    // only where they name a quest's id as both the quest and the
    // session, ordered or not.
    #[test]
    fn the_arrival_of_a_quests_own_trees_is_read_only_of_a_quests_id() {
        let trees = |quest: &str, session: &str, ordered: Option<&Ordered>| {
            let one = Done {
                session: session.to_owned(),
                started_before: None,
            };
            super::arriving(quest, "tern", "skiff", &one, ordered).command
        };
        let ordered = Ordered {
            by: "HARBOR".to_owned(),
            why: "it needs the lens".to_owned(),
        };
        let quest = "QEST-20261107-HARBOR";
        for by in [None, Some(&ordered)] {
            let own = trees(quest, quest, by);
            let read = super::lays(&own).map(|arrives| arrives.quest);
            assert_eq!(read, Some(quest), "a quest's own trees, ordered or not");
            assert_eq!(
                super::lays(&trees(quest, "s-heron", by)),
                None,
                "a session's arrival is no trees'"
            );
            for named in ["", "--help", "QEST-HARBOR", "QEST-20261107-harbor"] {
                assert_eq!(
                    super::lays(&trees(named, named, by)),
                    None,
                    "trees naming {named:?} name no quest's id"
                );
            }
        }
    }
}
