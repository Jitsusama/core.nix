//! Starts and steers across a link. A start this machine's node places on
//! another machine is asked of it through the link that reaches it, which
//! the node keeps or which that machine dialled; one the other end asks of this machine is handed to this machine's own
//! node, pinned to this machine, so that node admits or refuses it on its
//! own facts as they are then. The far end can't start it itself: a
//! process SSH started sits outside its person's login session, where a
//! Mac keeps the model token. A steer, which is only a file written into
//! a session's inbox, the far end writes itself, and an end of a session
//! held there, which only signals its holder, it does itself too.
//!
//! Long because it holds both halves of an ask, what this machine's node
//! asks and what the other end's is answered, beside the tests of each.

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::path::PathBuf;
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::Duration;

use tokio::sync::{mpsc, oneshot, watch};

use crate::client::Client;
use crate::facts::Here;
use crate::hold::end::Asker;
use crate::lend::{Lend, Lent};
use crate::link::at_rest::AtRest;
use crate::link::dial::{Dial, Ssh};
use crate::placement::Need;
use crate::share::exchange::Places;
use crate::steer::Steer;
use crate::take::{Kind, RESTARTING, Take, Taken};
use crate::wire::{
    CarryAsked, Entered, Entries, Ran, Reply, Request, Response, Run, Secret, Start, Started, Stay,
    Unbegun, View,
};

/// How long a run, a lend, a steer or a session's entries asked of
/// another machine have to be answered.
const ANSWERED_WITHIN: Duration = Duration::from_secs(30);

/// How long an arrival weighed before its carry has to be answered:
/// the other end answers from what it keeps, handing its node
/// nothing, and the session whose carry waits on it still runs, so
/// a silence this long refuses the carry and costs nothing else.
const WEIGHED_WITHIN: Duration = Duration::from_secs(10);

/// How long a quest asked of another machine has to be answered, from
/// when this machine's node asks: the 25 seconds the answering end
/// gives its node, and the crossing of the two answers it may hold to
/// write at once, each one line of up to 320 KiB that takes as long as
/// 13 seconds over the slowest link (20JEF4 22906402), counted twice.
/// That end hears no ask while it writes a line, so an ask may wait
/// out two before its node's time begins, and two more, its own the
/// last, before its answer has crossed: 76 seconds. The answering
/// half's tests hold it to those bounds. An ask kept here behind a
/// start's files waits on the same clock, as a steer does.
pub const QUEST_ANSWERED_WITHIN: Duration = Duration::from_secs(90);

/// How long what a room asked to be told of a source has to be
/// answered, from when it is sent: as long as the answering
/// machine's end waits on its own node, which is the hour that node
/// may hold it until something moves and a minute, and one minute
/// more for the crossing.
pub const SENSES_ANSWERED_WITHIN: Duration =
    super::SENSES_WITHIN.saturating_add(Duration::from_secs(60));

/// How soon after a machine was asked of a source it is asked of
/// that source again: a machine that refuses at once, as one whose
/// node answers none does, or that answers at once what moves
/// nothing on, would else be asked again at once and without end,
/// by as many as ask.
pub const SENSES_AGAIN_AFTER: Duration = Duration::from_secs(60);

/// How soon it is asked again where the ask before was handed to no
/// link, none reaching the other machine, or was answered with what
/// moved: at once but for a floor no answer lifts, since what moved
/// is read from what the other end chose to say, and it may say so
/// every time.
pub const SENSES_SOONEST: Duration = Duration::from_secs(1);

/// How long a machine whose node answered a run as no request it
/// knows is sent no other, unless a link says another hello first.
/// Ten minutes and not longer: the hello is its link end's and says
/// nothing of its node, so a node started again on a newer build is
/// refused runs until this wait ends and it is asked again.
pub const RUN_ASKED_AGAIN_AFTER: Duration = Duration::from_secs(10 * 60);

/// How long a start asked of another machine has to be answered: its
/// holder has ten seconds to hold, and the link carries the rest. On
/// 2026-11-22 a carried session's start landed on a Mac after this end
/// had given up on its answer at 30 s, so the carry took it for refused.
/// A start asked again under its name joins one that landed late, so
/// waiting longer only trades a refusal for the answer. It stays under
/// the two minutes the harness waits on a start it asks for, as the most
/// a node waits; one that spent some of them first waits less
/// ([`Asks::ask_within`]).
pub const START_ANSWERED_WITHIN: Duration = Duration::from_secs(90);

/// The words that join a session on the machine a link reaches, named
/// first, from this one, given the words that join it there, as
/// [`Dial::joins`] says.
pub type There = Arc<dyn Fn(&str, &[String]) -> Vec<String> + Send + Sync>;

/// This machine as its node measures it now, each fact the node folds in
/// among them. It reads a few files, or runs `sysctl` on a Mac, so a link
/// runs it away from its own work.
pub type Measure = Arc<dyn Fn() -> crate::facts::Machine + Send + Sync>;

/// What a link carries of starts.
#[derive(Clone)]
pub struct Starting {
    /// This machine's node's socket, which a start the other end asks of
    /// this machine is handed to.
    pub node: PathBuf,
    /// The realm's folder of held sessions on this machine, whose ids its
    /// sessions' presences carry, so the other end can join them.
    pub held: PathBuf,
    /// How the link carries what this machine's node asks of the other
    /// machine, if it does.
    pub asking: Option<Asking>,
    /// This machine's sessions' steer inboxes, which a steer the other
    /// end carries is written into, and whose talks' replies are carried
    /// back.
    pub steers: PathBuf,
    /// The folder the harness marks each session it parks on this machine
    /// in, as the node reads it, so a message carried in wakes those it
    /// gives a turn ([`crate::wake`]).
    pub parked: PathBuf,
    /// This machine's own health as the node keeps it, which the link
    /// carries in this machine's facts and says again each time it moves.
    /// None for a link another machine dialled, which watches it over the
    /// node's socket instead.
    pub health: Option<crate::own_health::Told>,
    /// Where this machine's facts are measured from, for a link with no
    /// node behind it, as a test's is, which says what these sources say
    /// and nothing a node folds in. None for a link a node keeps, which
    /// says its `measure`, and for one another machine dialled, which runs
    /// apart from the node and asks it for this machine's facts instead.
    pub sources: Option<crate::facts::Sources>,
    /// This machine as the node keeping the link measures it, each fact the
    /// node folds in among them (its kit, its band's verdict, whether it
    /// fences held starts), so every machine hears the machine its node
    /// says. None for a link no node keeps.
    pub measure: Option<Measure>,
    /// What this machine lends the other, by which the link's end answers
    /// each lend it asks; none for a machine lending nothing, which
    /// refuses every one.
    pub lender: Option<Arc<crate::lend::lender::Lender>>,
    /// The gates this machine answers for the workers it names, the one
    /// start a worker may ask of it; none for a machine answering none,
    /// which refuses every worker's start.
    pub gates: Option<Arc<crate::gate::Gates>>,
    /// Whether this machine's node is nobody's worker, so tells each link
    /// it keeps of the sessions living through its others, each as a stub
    /// of who it is: only a node's own links do, never one another machine
    /// dialled.
    pub relays: bool,
    /// Where such a node keeps what a worker tells it of the sessions
    /// living on a machine that worker links itself, for its list alone
    /// ([`super::shown`]); none for any other, which takes no such word.
    pub shown: Option<super::shown::Shown>,
    /// The networks this machine's node guards, by which the link's end
    /// judges each machine: the node's own for a link it keeps, and
    /// its answer to the one ask a link another machine dialled puts
    /// to it as it starts.
    pub guarded: crate::guarded::Guarded,
}

/// How a link carries what this machine's node asks of the other machine.
#[derive(Clone)]
pub enum Asking {
    /// A link the node keeps, in its own process: where the node asks its
    /// starts of the other machine, and how a command runs there.
    Kept(Asks, There),
    /// A link the other machine dialled, which runs in a process SSH
    /// started rather than in the node, so it asks the node over its
    /// socket for what the node asks of that machine.
    Dialled,
}

/// What this machine's node says to its own end of a link with a
/// carry it asks the other machine to make back to this one: none of
/// it goes over the link. To an end the other machine dialled it
/// crosses this machine's own socket, as the ask does.
#[derive(Debug, Clone, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct Homing {
    /// The sessions this node's record holds of the quest on the
    /// machine asked, and the quest's id for the quest's own trees:
    /// the only arrivals the end lets for this carry.
    pub sessions: BTreeSet<String>,
    /// Why this machine would refuse a start of that carry's arrival
    /// in the agent fence as it stands now, where it would: the end
    /// starts each arrival in that fence at least.
    pub unfenced: Option<String>,
}

/// What is asked of another machine.
pub(super) enum Asked {
    /// Start a program held there.
    Start(Start),
    /// Reopen a session there by pi's bare resume of it, asked only of an
    /// end whose node judges it.
    Reopen(Start),
    /// Put a steer into a session's inbox there.
    Steer(Steer),
    /// Update that machine to its configuration's main.
    Update,
    /// Say how the take of the build that machine runs went.
    Stood,
    /// Lay the mark that keeps that machine on the build it runs, or
    /// lift it.
    Stays {
        /// Whether the mark is lifted.
        lift: bool,
    },
    /// Keep the record of a stop the person said in that machine's
    /// stops folder, or drop one there.
    Stops(crate::stop_kept::Act),
    /// Stop, resume or list that machine's agents' starts.
    StartsOf(crate::wire::StartsAct),
    /// Say whether the arrival of `session` a carry of this machine
    /// asked there, held there as `held` where this machine kept
    /// that, began no session there.
    Unbegun {
        session: String,
        held: Option<String>,
    },
    /// Say whether the arrival `start` asks would be let there as
    /// it is asked, marking, handing on and starting nothing.
    Weigh { start: Box<Start> },
    /// Say how each of `sessions` stands there, by its id.
    Stands { sessions: Vec<String> },
    /// Have that machine take a signed build.
    Take(Take),
    /// Have that machine take a signed build this machine's node
    /// proved by its own health and passes on.
    Passed(Take),
    /// Run a command there, handing what it says to the sender as it
    /// comes; answered once the run is asked of the other end.
    Run(Run, mpsc::Sender<Ran>),
    /// Borrow a model call from that machine, handing each piece of its
    /// answer to the sender as it comes; answered once the lend is asked
    /// of the other end. Dropping the receiver lets the lend go.
    Lend(Lend, mpsc::Sender<Lent>),
    /// Say the entries of a session's log there, handing what that
    /// machine's reader says to the sender as it comes; answered once
    /// they are asked of the other end. Dropping the receiver lets
    /// the ask go there.
    Entries(Entries, mpsc::Sender<Entered>),
    /// Carry `quest`'s sessions off that machine to the machine `to`, as
    /// the person asks, once this machine's node `checked` the person
    /// asked. `back` is what that node says to this machine's end
    /// where `to` is this machine, and nothing where it isn't.
    Carry {
        quest: String,
        to: String,
        checked: bool,
        back: Homing,
        /// The program on this machine that asks it, and why, where
        /// one does: never with `checked`.
        asked: Option<crate::wire::ByAProgram>,
    },
    /// End the session held there as `held` for good, as `by` asks, who
    /// this machine's node judged.
    End { held: String, by: Asker },
    /// Answer the quest `quest` that machine's node holds, its record
    /// and its `document` where one is named, for `by`, in its words.
    Hypha {
        quest: String,
        document: Option<String>,
        by: String,
    },
    /// Tell this machine, a room, what `units` hold of the outside
    /// `source` that machine reads, after the count `after`, each at
    /// the fence `fences` says its cell runs in here.
    Senses {
        source: String,
        units: Vec<String>,
        after: u64,
        fences: BTreeMap<String, crate::declared::Kind>,
    },
}

impl Asked {
    /// This ask to make a second time, where making it twice is safe:
    /// an end, since one that comes second finds nothing held, and a
    /// start under a name it is started once by, which joins the start
    /// the first began. Any other may be done twice by being asked
    /// twice, so it is none; so is a stop's record, safe twice as it
    /// is, since it is put to the one link that reaches its machine
    /// and never asked once more ([`Asks::stops`]).
    fn again(&self) -> Option<Self> {
        match self {
            Self::End { held, by } => Some(Self::End {
                held: held.clone(),
                by: by.clone(),
            }),
            Self::Start(start) if start.once.is_some() => Some(Self::Start(start.clone())),
            // A read, which changes nothing however often it is asked.
            Self::Stood => Some(Self::Stood),
            // A mark laid or lifted twice stands as it did after once.
            Self::Stays { lift } => Some(Self::Stays { lift: *lift }),
            // A read, which changes nothing however often it is asked.
            Self::Unbegun { session, held } => Some(Self::Unbegun {
                session: session.clone(),
                held: held.clone(),
            }),
            _ => None,
        }
    }
}

/// Something asked of another machine, and where its answer goes.
pub(super) struct Ask {
    pub(super) asked: Asked,
    pub(super) answer: oneshot::Sender<Reply>,
    /// Told once the link has written the ask's frame, for an asker
    /// that waits to know the other machine is asked
    /// ([`Asks::word`]); none for any other. Let go untold by
    /// whatever takes the ask and frames nothing, or can't say when
    /// it does.
    pub(super) written: Option<oneshot::Sender<()>>,
    /// When its asker stops waiting for the answer, where it waits
    /// only so long: a start's frame says what is left of it as it
    /// is written ([`Self::left`]), so the far end holds the start
    /// no longer than its asker waits.
    pub(super) until: Option<tokio::time::Instant>,
}

impl Ask {
    /// What is `asked`, answered at `answer`, whose asker isn't told
    /// when its frame is written and says no wait.
    pub(super) const fn of(asked: Asked, answer: oneshot::Sender<Reply>) -> Self {
        Self {
            asked,
            answer,
            written: None,
            until: None,
        }
    }

    /// What is `asked`, answered at `answer`, whose asker waits
    /// `within` milliseconds more for it from now, where a node's
    /// line to its link said so. A wait too long to count is none
    /// said.
    pub(super) fn waited_on(
        asked: Asked,
        answer: oneshot::Sender<Reply>,
        within: Option<u64>,
    ) -> Self {
        let within = within.map(Duration::from_millis);
        Self {
            until: within.and_then(|within| tokio::time::Instant::now().checked_add(within)),
            ..Self::of(asked, answer)
        }
    }

    /// How many milliseconds more an asker that stops waiting at
    /// `until` waits, as a start's frame says it.
    pub(super) fn left(until: tokio::time::Instant) -> u64 {
        let left = until.saturating_duration_since(tokio::time::Instant::now());
        u64::try_from(left.as_millis()).unwrap_or(u64::MAX)
    }
}

/// What [`Asks::word`] returns: what is told once the ask's frame
/// is written, and where its answer comes.
pub(super) type Word = (oneshot::Receiver<()>, oneshot::Receiver<Reply>);

/// How long an ask waits for the link of a machine dialled again for
/// it, whose link was let rest ([`Asks::dialled_first`]), and the
/// most a take waits for one whose way in said it is stopped: as
/// long as a start waits for a link that dropped lately.
pub const DIALLED_WITHIN: Duration = Duration::from_secs(25);

/// How often such an ask looks whether the link has come.
const DIAL_LOOKED_EVERY: Duration = Duration::from_millis(100);

/// How long a machine counts as one the node keeps a link to after
/// the last such link went ([`Asks::kept_or_lately`]): two minutes
/// and a half. A node dials a machine again after waits that double
/// to a minute, so one down half a minute is dialled next a minute
/// after its link went, and one whose link stands a moment each time
/// is dialled every minute: this is past two such waits, with 28
/// seconds over for the dials between them, which is enough where
/// those fail fast. A room's node that starts again on a new build,
/// or a link that drops and is dialled anew, is so back within it,
/// and its place among the machines an end names first
/// ([`crate::share::exchange::Exchange::linked_by`]) isn't given to
/// one that answers nothing and then taken back; and a node that
/// stops, its links going one by one, names to no room the fewer it
/// had left. It is counted from when the link went, by the node, so
/// a link made or dialled anew meanwhile counts the machine the
/// same; a node that starts again knows of none that went before.
pub const LINKED_STAYS: Duration = Duration::from_secs(150);

/// The links this machine's node asks starts through, by the machine
/// each reaches.
#[derive(Clone, Default)]
pub struct Asks(Arc<Mutex<Links>>);

#[derive(Default)]
struct Links {
    next: u64,
    /// The realm of the node these are the asks of, where it said one
    /// ([`Asks::in_realm`]): the realm the words that join what another
    /// machine starts for it are built in ([`Asks::joined_from_here`]).
    realm: Option<String>,
    by_machine: HashMap<String, Reaches>,
    /// How many links the node keeps in its own process to each
    /// machine now ([`Asks::keep`]), whoever carries its asks of it:
    /// `by_machine` is the last to take those, which the end of a
    /// link another process runs may be.
    kept: HashMap<String, usize>,
    /// The links the node keeps in its own process to each machine
    /// ([`Asks::keep`]), in the order they reached it: a word is
    /// asked of the machine over the last still standing
    /// ([`Asks::word`]), whichever link has taken the node's other
    /// asks of it since.
    own: HashMap<String, Vec<(u64, mpsc::UnboundedSender<Ask>)>>,
    /// When the last link the node kept in its own process to each
    /// machine went ([`Keeping`]), for those that went within
    /// [`LINKED_STAYS`] of the last to go: the rest are let go as
    /// one goes, and as a link asks which went
    /// ([`Asks::kept_or_lately`]).
    dropped: HashMap<String, tokio::time::Instant>,
    /// The machines whose link the node lets rest ([`Asks::resting`]):
    /// none ever, where the node didn't say.
    at_rest: AtRest,
    /// What tells each link the node keeps in its own process that
    /// what this machine says of itself moved ([`Asks::machine_moved`]),
    /// made as the first link listens or the first move is said.
    moved: Option<watch::Sender<Moved>>,
    /// How a command runs on each machine the node has dialled, kept even
    /// when a link that machine dialled carries what it is asked instead.
    ways: HashMap<String, There>,
    /// When each machine and source may next be asked
    /// ([`Asks::senses`]), let go by the next ask after that time
    /// comes: no more of them than were asked of in the
    /// [`SENSES_AGAIN_AFTER`] before the last ask.
    sensed: HashMap<(String, String), tokio::time::Instant>,
    /// Each machine whose node answered a run as no request it knows
    /// ([`Asks::runless`]): the hello its link said then, and until
    /// when it is sent no other.
    runless: HashMap<String, (String, tokio::time::Instant)>,
    /// What each link here says of the sessions held here that its
    /// machine says live there ([`Asks::twice`]), from when it reaches
    /// its machine until it lets go.
    twice: super::twice::Held,
    /// What tells the node that a link took a machine's asks
    /// ([`Asks::taken_moved`]): how many have, made as it is first
    /// listened to, so a node that listens to none counts none.
    took: Option<watch::Sender<u64>>,
}

struct Reaches {
    /// Which link, so one that ends lets go only of its own.
    link: u64,
    asks: mpsc::UnboundedSender<Ask>,
    there: There,
    /// Whether the link's end said, as it asked to carry, that it
    /// was started with the word that its machine keeps copies of
    /// the quests shared with it ([`Asks::keepers`]): this link's
    /// word, by the key that let it in, and never its name's.
    copies: bool,
}

/// Why a machine asked through its link answered nothing.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Unsent {
    /// Why, in words.
    pub why: String,
    /// Whether the ask went to the link first, so it may still have been
    /// done there.
    pub sent: bool,
}

impl From<Unsent> for String {
    fn from(unsent: Unsent) -> Self {
        unsent.why
    }
}

impl Unsent {
    /// What an end that got no answer is said as: why, and where it
    /// went to the link first, that it may still be under way there.
    #[must_use]
    pub fn of_an_end(self) -> String {
        if self.sent {
            format!(
                "{}; it went to the link, so it may still end there",
                self.why
            )
        } else {
            self.why
        }
    }
}

/// What `machine` answered an ask put to its link, waited on no longer
/// than `within` if that says how long: nothing where the link dropped
/// it unanswered.
async fn waited(
    machine: &str,
    within: Option<Duration>,
    answered: oneshot::Receiver<Reply>,
) -> Result<Option<Reply>, Unsent> {
    let answered = match within {
        Some(within) => tokio::time::timeout(within, answered)
            .await
            .map_err(|_| Unsent {
                why: format!("{machine} didn't answer within {within:?}"),
                sent: true,
            })?,
        None => answered.await,
    };
    Ok(answered.ok())
}

/// A move of what this machine says of itself, as each link the
/// node keeps is told it ([`Asks::machine_moved`]): the word the
/// file that marks whether the person is here held as it was said.
/// Each is heard as another, the same word said again too.
pub(super) type Moved = Option<Here>;

/// What tells a link begun with `starting` that what its machine
/// says of itself moved ([`Asks::machine_moved`]): none but for a
/// link the node keeps in its own process, the one kind the node
/// can wake.
pub(super) fn moves_of(starting: Option<&Starting>) -> Option<watch::Receiver<Moved>> {
    match starting?.asking.as_ref()? {
        Asking::Kept(asks, _) => Some(asks.moves()),
        Asking::Dialled => None,
    }
}

/// Waits until `moves` says another move and gives the word it
/// was said with, or waits forever where there is none or what said
/// them is gone, which it then lets go, so one that is gone is
/// never waited on again.
pub(super) async fn moved(moves: &mut Option<watch::Receiver<Moved>>) -> Option<Here> {
    if let Some(told) = moves.as_mut()
        && told.changed().await.is_ok()
    {
        return *told.borrow_and_update();
    }
    *moves = None;
    std::future::pending().await
}

impl Asks {
    /// Tells each link the node keeps in its own process that what
    /// this machine says of itself moved, so each says its machine
    /// again now rather than at its next keep: one frame a link, and
    /// nothing dialled. The node says it as the file that marks
    /// whether the person is here changes
    /// ([`super::here_watch`]), which paces it and reads the file
    /// once for them all: `here` is the word it holds now, or none,
    /// and a link that said that word last measures nothing. So it
    /// is no way to have a link say its machine for another reason:
    /// what moved is that word alone.
    pub fn machine_moved(&self, here: Option<Here>) {
        self.moves_said().send_modify(|word| *word = here);
    }

    /// What hears each [`Self::machine_moved`] said from here on.
    fn moves(&self) -> watch::Receiver<Moved> {
        self.moves_said().subscribe()
    }

    /// What says each move, made the first time it is asked for.
    fn moves_said(&self) -> watch::Sender<Moved> {
        let mut links = self.lock();
        let said = (links.moved).get_or_insert_with(|| watch::channel(None).0);
        said.clone()
    }

    /// The asks of a node in `realm`, which builds the words that join
    /// what another machine starts for it in that realm
    /// ([`Self::joined_from_here`]).
    #[must_use]
    pub fn in_realm(realm: &str) -> Self {
        let asks = Self::default();
        asks.lock().realm = Some(realm.to_owned());
        asks
    }

    /// These, dialling again a machine of `at_rest`, those whose link
    /// the node lets rest, before what someone asks of it is put to
    /// its link ([`Self::dialled_first`]).
    #[must_use]
    pub fn resting(self, at_rest: AtRest) -> Self {
        self.lock().at_rest = at_rest;
        self
    }

    /// The machines whose link the node lets rest, as these were
    /// given them ([`Self::resting`]).
    #[must_use]
    pub fn at_rest(&self) -> AtRest {
        self.lock().at_rest.clone()
    }

    /// Has `machine` dialled again where its link was let rest, and
    /// waits for the link, [`DIALLED_WITHIN`] at most, before
    /// anything is asked of it ([`Self::send`]): a rest is the node's
    /// own doing, so nothing asked of the machine by name is refused
    /// for it, a start no more than a take or what a round reads of
    /// how one went. Every ask names its machine for someone, and
    /// the node asks none of every machine by itself, so no link is
    /// dialled by a rest's own doing. One whose link didn't come by
    /// then is asked as any machine no link reaches.
    ///
    /// A take (`takes`) that names a machine no link reaches, whose
    /// way in said it is stopped, has that way dialled once more
    /// and waits so too ([`crate::link::aside::StoodAside::names`]),
    /// but only until the way in says the machine stopped again: a
    /// machine started again with what names it left as it was is
    /// named afresh by nothing else. Where the machine's link was
    /// let rest as well, the take waits for that link as any ask
    /// does, and any ask waits for it only while a way may yet
    /// bring it ([`AtRest::may_bring`]): not once each way kept to
    /// the machine stands aside, which nothing this ask does
    /// dials. No
    /// other ask dials such a machine, a take passed on
    /// ([`Self::pass`]) no more than a lend, so nothing the node asks
    /// by itself dials one stopped on purpose.
    async fn dialled_first(&self, machine: &str, takes: bool) {
        let at_rest = self.at_rest();
        let linked = || self.lock().by_machine.contains_key(machine);
        let aside = takes && !linked() && at_rest.aside().names(machine, "a take names it");
        let rested = at_rest.waits_on(machine, "something is asked of it");
        if !rested && !aside {
            return;
        }
        let awaited = || {
            (rested && at_rest.may_bring(machine)) || (aside && at_rest.aside().awaited(machine))
        };
        let until = tokio::time::Instant::now() + DIALLED_WITHIN;
        while !linked() && awaited() && tokio::time::Instant::now() < until {
            tokio::time::sleep(DIAL_LOOKED_EVERY).await;
        }
    }

    /// The words that join, from a terminal here, what `machine`
    /// answered as `started`: built here, as a hold on this machine is
    /// joined in this node's realm by its id
    /// ([`crate::hold::start::attach_here`]), and wrapped as `there`
    /// runs words on `machine`. None of the words `machine` says join
    /// it is among them, since whoever joins the start runs them on
    /// this machine, so a machine this one dials would choose a command
    /// run here. Only whether it said any is read: a start it says
    /// nothing joins, as a gate's has no hold, is joined by nothing.
    /// None either where the hold is no id a holder could have
    /// ([`crate::hold::is_an_id`]), the rule a node judges a far hold
    /// by where it counts the start, since such a hold could name
    /// words of its own in the command. A node that counts the start
    /// refuses it and says so on its log, but for the one hold it
    /// lets by, of a gate or a lend it asked itself. And a lend a
    /// session asks through its worker socket is kept in no book of
    /// starts and answered as its lender said. In both this is the
    /// one judging, of the join words alone: the hold goes back as
    /// it was said and no line says its words were withheld. And
    /// none where no realm was said, as by a test's asks.
    fn joined_from_here(&self, there: &There, machine: &str, started: &Started) -> Vec<String> {
        let held = started.held.as_str();
        let an_id = crate::hold::is_an_id(held);
        let realm = self.lock().realm.clone();
        match realm {
            Some(realm) if an_id && !started.attach.is_empty() => {
                there(machine, &crate::hold::start::attach_here(&realm, held))
            }
            _ => Vec::new(),
        }
    }

    /// Asks `machine` to start `start`, through the link reaching it,
    /// answering as its node does, with words that join it from here, or
    /// why no answer came. It goes without the tools it would rather have
    /// and without the cloud, as [`Work::asked_there`] says.
    ///
    /// # Errors
    ///
    /// When `machine` answered nothing, and whether it was asked first.
    ///
    /// [`Work::asked_there`]: crate::placement::Work::asked_there
    pub async fn ask(&self, machine: &str, start: Start) -> Result<Reply, Unsent> {
        self.ask_within(machine, start, START_ANSWERED_WITHIN).await
    }

    /// Asks `machine` to start `start` as [`Self::ask`] does, waiting for
    /// its answer no longer than `within`.
    ///
    /// # Errors
    ///
    /// As [`Self::ask`]'s.
    pub async fn ask_within(
        &self,
        machine: &str,
        start: Start,
        within: Duration,
    ) -> Result<Reply, Unsent> {
        self.start(machine, start, (Asked::Start, within)).await
    }

    /// Asks `machine` to reopen a session by `start`, pi's bare resume of
    /// it, as [`Self::ask`] asks a start, but only of a link whose far end
    /// says its node judges a reopening.
    ///
    /// # Errors
    ///
    /// As [`Self::ask`]'s.
    pub async fn reopen(&self, machine: &str, start: Start) -> Result<Reply, Unsent> {
        self.reopen_within(machine, start, START_ANSWERED_WITHIN)
            .await
    }

    /// Asks `machine` to reopen a session by `start` as [`Self::reopen`]
    /// does, waiting for its answer no longer than `within`.
    ///
    /// # Errors
    ///
    /// As [`Self::ask`]'s.
    pub async fn reopen_within(
        &self,
        machine: &str,
        start: Start,
        within: Duration,
    ) -> Result<Reply, Unsent> {
        if self.there(machine).is_none() {
            return Err(Unsent {
                why: format!("no link reaches {machine} now to judge a reopening"),
                sent: false,
            });
        }
        self.start(machine, start, (Asked::Reopen, within)).await
    }

    async fn start(
        &self,
        machine: &str,
        mut start: Start,
        (asked, within): (fn(Start) -> Asked, Duration),
    ) -> Result<Reply, Unsent> {
        let there = self.there(machine).ok_or_else(|| Unsent {
            why: format!("no link reaches {machine} now"),
            sent: false,
        })?;
        start.work = start.work.asked_there();
        Ok(
            match self.send(machine, asked(start), Some(within)).await? {
                // A start relayed there starts there or nowhere, so an
                // answer naming another machine is refused: its node's
                // book would keep it as that machine's session's start.
                Ok(Response::Started(started)) if started.machine != machine => Err(format!(
                    "{machine} answered a start as {}'s, which it can't start; whatever it \
                     started there goes unbooked here",
                    started.machine
                )),
                Ok(Response::Started(started)) => Ok(Response::Started(Started {
                    attach: self.joined_from_here(&there, machine, &started),
                    ..started
                })),
                other => other,
            },
        )
    }

    /// Asks `machine` to run `run`, through the link reaching it, answering
    /// what it says as it goes, or why it can't be asked. It goes without
    /// the tools it would rather have, as a start does. A machine kept
    /// as one whose node knows no run ([`Self::runless`]) is sent none
    /// until its wait ends, and its asker is answered so here.
    pub async fn run(&self, machine: &str, mut run: Run) -> Result<mpsc::Receiver<Ran>, String> {
        if self.is_runless(machine) {
            return Err(format!(
                "{machine}'s node was too old to run a command when last asked; none is \
                 sent it for ten minutes after that, unless a link this node keeps to it \
                 says a different hello first, and its node started on a newer build \
                 mends it"
            ));
        }
        run.work = run.work.asked_there();
        let (ran, said) = mpsc::channel(crate::run::BACKLOG);
        self.send(machine, Asked::Run(run, ran), Some(ANSWERED_WITHIN))
            .await??;
        Ok(said)
    }

    /// Asks `machine` for the entries `asked` names, of a session it
    /// runs, through the link reaching it, answering what its reader
    /// says as it comes and how it ended, or why it can't be asked.
    /// Dropping what this answers lets the ask go there, which ends
    /// that reader.
    pub async fn entries(
        &self,
        machine: &str,
        asked: Entries,
    ) -> Result<mpsc::Receiver<Entered>, String> {
        let (entered, said) = mpsc::channel(crate::run::BACKLOG);
        self.send(
            machine,
            Asked::Entries(asked, entered),
            Some(ANSWERED_WITHIN),
        )
        .await??;
        Ok(said)
    }

    /// Asks `machine` to lend `lend`, through the link reaching it,
    /// answering each piece of the answer as it comes, or why it can't be
    /// asked, saying whether it went to the link first, so a lend that
    /// never left may be asked again. Dropping what this answers lets the
    /// lend go there.
    pub async fn lend(&self, machine: &str, lend: Lend) -> Result<mpsc::Receiver<Lent>, Unsent> {
        let (answer, said) = mpsc::channel(crate::lend::BACKLOG);
        self.send(machine, Asked::Lend(lend, answer), Some(ANSWERED_WITHIN))
            .await?
            .map_err(|why| Unsent { why, sent: true })?;
        Ok(said)
    }

    /// Asks `machine` to put `steer` into its session's inbox, through the
    /// link reaching it, answering as that end does, or why no answer came.
    pub async fn steer(&self, machine: &str, steer: Steer) -> Reply {
        self.send(machine, Asked::Steer(steer), Some(ANSWERED_WITHIN))
            .await?
    }

    /// Asks `machine` to update itself to its configuration's main,
    /// through the link reaching it, answering how that ended. An update
    /// takes minutes, so the answer is waited on for as long as the link
    /// stands; a switch there may end the link first, and then the
    /// machine's `updated` fact says how it ended.
    pub async fn update(&self, machine: &str) -> Reply {
        self.send(machine, Asked::Update, None).await?
    }

    /// Asks `machine` how the take of the build it runs went, through
    /// the link reaching it, answering as its node does.
    pub async fn stood(&self, machine: &str) -> Reply {
        self.send(machine, Asked::Stood, Some(ANSWERED_WITHIN))
            .await?
    }

    /// Asks `machine` what [`Self::stood`] asks, for the word any
    /// answer is, and waits for none of it: the first returned is
    /// told once the link asked has written the ask's frame, and
    /// ends untold where the ask is let go unframed, or taken by
    /// what can't say when it frames it; the second holds the
    /// answer, or ends where the link let the ask go unanswered.
    /// The ask goes over the link the node keeps in its own process
    /// to `machine` ([`Self::keep`]), the last still standing where
    /// it keeps more than one, though another has taken the
    /// node's other asks of it since: the path asked after is that
    /// link's own, and a link `machine` dialled runs in another
    /// process, which can't say when it writes. Where the node
    /// keeps none, it goes as any ask does. The ask has no time of
    /// its own to be answered in, since a link's loop may come to
    /// it minutes late, and it is put once: its asker asks again
    /// where the link let it go.
    ///
    /// # Errors
    ///
    /// Where no link reaches `machine` now.
    pub(super) fn word(&self, machine: &str) -> Result<Word, Unsent> {
        let (written, told) = oneshot::channel();
        let (_, answered) = self.put_told(machine, Asked::Stood, (Some(written), None))?;
        Ok((told, answered))
    }

    /// Asks `machine` to lay the mark that keeps it on the build it
    /// runs, or to `lift` it, through the link reaching it, answering
    /// what stands there after. This machine's node judges nothing of
    /// it: `machine` hears only the machine that made it, over a link
    /// its key proved.
    pub async fn stays(&self, machine: &str, lift: bool) -> Reply {
        self.send(machine, Asked::Stays { lift }, Some(ANSWERED_WITHIN))
            .await?
    }

    /// Asks `machine` to keep the record of a stop the person said,
    /// or to drop one, as `act` says, through the link that reaches
    /// it now, answering how that ended there. Unlike any other ask
    /// that names a machine, it dials none: a machine whose link the
    /// node lets rest has nothing on it for a stop to hold, a stop
    /// for every room would otherwise dial every room at rest at
    /// once, and what asks holds the stop and asks again. This
    /// machine's node judges nothing of what crosses: `machine` hears
    /// only the machine that made it, over a link its key proved.
    ///
    /// # Errors
    ///
    /// Where no link reaches `machine` now, or the one that did let
    /// the ask go unanswered, which may have been done there all the
    /// same.
    pub async fn stops(&self, machine: &str, act: crate::stop_kept::Act) -> Result<Reply, Unsent> {
        // Said so no way takes a rest of it until this is answered.
        let _asked = self.at_rest().asked_of(machine);
        let (_, answered) = self.put(machine, Asked::Stops(act), Some(ANSWERED_WITHIN))?;
        let answered = waited(machine, Some(ANSWERED_WITHIN), answered).await?;
        answered.ok_or_else(|| Unsent {
            why: format!("the link to {machine} dropped before it answered"),
            sent: true,
        })
    }

    /// Asks `machine`, a room this machine made, to stop, resume or
    /// list its agents' starts as `act` says, through the link that
    /// reaches it now, waiting [`ANSWERED_WITHIN`] for how that
    /// ended. As a stop's record is asked kept ([`Self::stops`]), it
    /// dials no machine at rest and waits for no link: a machine at
    /// rest runs no agent to start anything, and whoever asks sees
    /// it unreached and asks again. Asked once, of no second link.
    ///
    /// # Errors
    ///
    /// Where no link reaches `machine` now, or the one that did let
    /// the ask go unanswered, which may have been done there all the
    /// same.
    pub async fn starts_of(
        &self,
        machine: &str,
        act: crate::wire::StartsAct,
    ) -> Result<Reply, Unsent> {
        // Said so no way takes a rest of it until this is answered.
        let _asked = self.at_rest().asked_of(machine);
        let (_, answered) = self.put(machine, Asked::StartsOf(act), Some(ANSWERED_WITHIN))?;
        let answered = waited(machine, Some(ANSWERED_WITHIN), answered).await?;
        answered.ok_or_else(|| Unsent {
            why: format!("the link to {machine} dropped before it answered"),
            sent: true,
        })
    }

    /// Asks `machine`, which a carry of this machine asked the
    /// arrival of `session`, whether that arrival, held there as
    /// `held` where this machine kept that, began no session there,
    /// through the link reaching it, answering what its node says:
    /// [`Response::Noted`] where none did, and otherwise why that
    /// can't be said. It is `machine`'s node's own reading; this one
    /// takes only that yes for one.
    ///
    /// # Errors
    ///
    /// When `machine` answered nothing, and whether it was asked
    /// first: nothing is known then, and it may be asked again.
    pub async fn unbegun(
        &self,
        machine: &str,
        session: &str,
        held: Option<&str>,
    ) -> Result<Reply, Unsent> {
        let asked = Asked::Unbegun {
            session: session.to_owned(),
            held: held.map(str::to_owned),
        };
        self.send(machine, asked, Some(ANSWERED_WITHIN)).await
    }

    /// Asks `machine`, through the link reaching it, whether it would
    /// let the arrival `start` asks as it is asked
    /// ([`Frame::Weigh`](super::Frame::Weigh)), waiting [`WEIGHED_WITHIN`]
    /// for its answer: [`Response::Weighed`] where it would, or why
    /// not in its own words. Asked once: it is made of no second link
    /// where the first dropped it, since its asker refuses its carry
    /// on anything but a yes and asks afresh when the carry is.
    ///
    /// # Errors
    ///
    /// When `machine` answered nothing, and whether it was asked
    /// first.
    pub async fn weigh(&self, machine: &str, start: Start) -> Result<Reply, Unsent> {
        let asked = Asked::Weigh {
            start: Box::new(start),
        };
        self.send(machine, asked, Some(WEIGHED_WITHIN)).await
    }

    /// Asks `machine`, through the link reaching it, how each of
    /// `sessions` stands there, by its id
    /// ([`Frame::Stands`](super::Frame::Stands)), waiting
    /// [`ANSWERED_WITHIN`] for its answer: [`Response::Stands`], its
    /// node's own reading, or why that can't be said. Asked once: it
    /// is made of no second link where the first dropped it, since
    /// its asker tells a silence as one and asks of a lane no second
    /// time.
    ///
    /// # Errors
    ///
    /// When `machine` answered nothing, and whether it was asked
    /// first.
    pub async fn stands(&self, machine: &str, sessions: Vec<String>) -> Result<Reply, Unsent> {
        let asked = Asked::Stands { sessions };
        self.send(machine, asked, Some(ANSWERED_WITHIN)).await
    }

    /// Asks `machine` to take the signed build `take` names, through the
    /// link reaching it, answering how that ended. Fetching a build takes
    /// minutes, so the answer is waited on for as long as the link
    /// stands; a machine that takes mycelium restarts its node, which
    /// may end the link first, and then its `taken` fact says how it
    /// ended.
    ///
    /// # Errors
    ///
    /// When `machine` answered nothing, and whether it was asked first.
    pub async fn take(&self, machine: &str, take: Take) -> Result<Reply, Unsent> {
        self.send(machine, Asked::Take(take), None).await
    }

    /// Asks `machine` to take the build `take` names as [`Self::take`]
    /// does, saying that this machine's node proved it by its own
    /// health and passes it on ([`crate::take::passed`]), which a room
    /// beside this one takes a build from this one by.
    ///
    /// # Errors
    ///
    /// As [`Self::take`] says.
    pub async fn pass(&self, machine: &str, take: Take) -> Result<Reply, Unsent> {
        self.send(machine, Asked::Passed(take), None).await
    }

    /// Asks `machine` to carry `quest`'s sessions to the machine `to`, as
    /// the person asked here, through the link reaching it, answering
    /// where each went. The person's proof goes as `checked`, which this
    /// machine's node says only once it saw the person's own login ask. A
    /// carry waits for its sessions to end, so the answer is waited on for
    /// as long as the link stands.
    ///
    /// # Errors
    ///
    /// When `machine` answered nothing, and whether it was asked first,
    /// so what was done for the carry before it was asked can be undone
    /// only where it never was.
    pub async fn carry(
        &self,
        machine: &str,
        quest: &str,
        to: &str,
        checked: bool,
    ) -> Result<Reply, Unsent> {
        let asked = Asked::Carry {
            quest: quest.to_owned(),
            to: to.to_owned(),
            checked,
            back: Homing::default(),
            asked: None,
        };
        self.send(machine, asked, None).await
    }

    /// Asks `machine`, a room this machine made, to carry its one
    /// seat of `quest` to the room `to` for `asked`, a program on
    /// this machine and its reason, through the link reaching it:
    /// never as the person's, so `checked` goes unsaid, and answered
    /// once that room's node has told its seat or refused. It is
    /// asked once: nothing here asks it again.
    ///
    /// # Errors
    ///
    /// As [`Self::carry`] says.
    pub async fn carry_asked(
        &self,
        machine: &str,
        quest: &str,
        to: &str,
        asked: crate::wire::ByAProgram,
    ) -> Result<Reply, Unsent> {
        let asked = Asked::Carry {
            quest: quest.to_owned(),
            to: to.to_owned(),
            checked: false,
            back: Homing::default(),
            asked: Some(asked),
        };
        self.send(machine, asked, None).await
    }

    /// Asks `machine` to carry `quest`'s sessions back to this
    /// machine, `to`, as [`Self::carry`] asks any carry the person's
    /// own login asked here, saying `back` to this machine's end of
    /// the link: which arrivals it lets for the carry, and whether
    /// this machine would start them in the agent fence. A carry
    /// back asked by [`Self::carry`] lists none, so its end lets no
    /// arrival for it.
    ///
    /// # Errors
    ///
    /// As [`Self::carry`] says.
    pub async fn carry_back(
        &self,
        machine: &str,
        quest: &str,
        to: &str,
        back: Homing,
    ) -> Result<Reply, Unsent> {
        let asked = Asked::Carry {
            quest: quest.to_owned(),
            to: to.to_owned(),
            checked: true,
            back,
            asked: None,
        };
        self.send(machine, asked, None).await
    }

    /// Asks `machine` to end the session held there as `held` for good,
    /// for `by`, as this machine's node judged who asks, through the link
    /// reaching it, answering how it ended. An end gives the session
    /// [`crate::hold::end::GRACE`] to save what it holds before it is
    /// killed, so it is waited on that long past the `ANSWERED_WITHIN`
    /// a run or a steer has, and no longer: a machine that says nothing by then
    /// may still end it, but the person isn't kept waiting on it.
    pub async fn end(&self, machine: &str, held: &str, by: Asker) -> Reply {
        // Once sent, the end may still be under way there.
        (self.end_told(machine, held, by).await).unwrap_or_else(|unsent| Err(unsent.of_an_end()))
    }

    /// As [`Self::end`], telling an end no answer came to apart from
    /// one its machine refused: a refusal is that machine's word, and
    /// why no answer came is this node's link's, with whether the end
    /// went to the link first. The two read alike as words, which a
    /// machine could write itself, so who said which is told here.
    pub async fn end_told(&self, machine: &str, held: &str, by: Asker) -> Result<Reply, Unsent> {
        let asked = Asked::End {
            held: held.to_owned(),
            by,
        };
        let within = crate::hold::end::GRACE + ANSWERED_WITHIN;
        self.send(machine, asked, Some(within)).await
    }

    /// Asks `machine` for the quest `quest` its node holds, its record
    /// alone or with its `document`, for `by`, through the link reaching
    /// it, answering as that end does, or why no answer came. Only an
    /// answer for the quest asked is taken, with a document where one
    /// was asked and only there: the other end chooses what it says,
    /// and the node's asker reads it as the quest it named. How long
    /// the answer is, that end bounds.
    pub async fn hypha(
        &self,
        machine: &str,
        quest: &str,
        document: Option<&str>,
        by: &str,
    ) -> Reply {
        let asked = (quest, document, by);
        self.hypha_within(machine, asked, QUEST_ANSWERED_WITHIN)
            .await?
    }

    /// Asks `machine` as [`Self::hypha`] does, for the quest, the
    /// document and the asker `asked` names in that order, waiting
    /// `within` for its answer, and keeps what that end answered or
    /// refused apart from an ask no answer came of.
    ///
    /// # Errors
    ///
    /// When `machine` answered nothing: no link reaches it, its link
    /// dropped, or it didn't answer `within`.
    pub async fn hypha_within(
        &self,
        machine: &str,
        (quest, document, by): (&str, Option<&str>, &str),
        within: Duration,
    ) -> Result<Reply, Unsent> {
        let asked = Asked::Hypha {
            quest: quest.to_owned(),
            document: document.map(str::to_owned),
            by: by.to_owned(),
        };
        let said = self.send(machine, asked, Some(within)).await?;
        Ok(hypha_said(machine, (quest, document), said))
    }

    /// Asks `keeper` as [`Self::hypha_within`] does, of the link whose
    /// end said its machine keeps copies of the quests shared with
    /// it ([`Self::reach_said`]) and of no other: the ask is put, in
    /// the one step that reads the word, only where a link reaching
    /// `keeper` says it now and no link of another machine than
    /// `but` does. So a link that took `keeper`'s name since it was
    /// chosen is asked nothing unless it says the word itself, and a
    /// second machine that says it since leaves none asked. An ask
    /// its link drops is asked of no link again.
    ///
    /// # Errors
    ///
    /// When `keeper` answered nothing: no such link reaches it, its
    /// link dropped, or it didn't answer `within`.
    pub async fn hypha_of_copy(
        &self,
        (keeper, but): (&str, &str),
        (quest, document, by): (&str, Option<&str>, &str),
        within: Duration,
    ) -> Result<Reply, Unsent> {
        let asked = Asked::Hypha {
            quest: quest.to_owned(),
            document: document.map(str::to_owned),
            by: by.to_owned(),
        };
        let unsent = |why: String| Unsent { why, sent: false };
        let answered = {
            let links = self.lock();
            let mut keeping = (links.by_machine.iter())
                .filter(|(machine, reaches)| reaches.copies && machine.as_str() != but);
            let asks = match (keeping.next(), keeping.next()) {
                (Some((machine, reaches)), None) if machine == keeper => &reaches.asks,
                _ => return Err(unsent(format!("{NO_ONE_COPY} {keeper} now"))),
            };
            let (answer, answered) = oneshot::channel();
            asks.send(Ask::of(asked, answer))
                .map_err(|_| unsent(format!("the link to {keeper} has just dropped")))?;
            answered
        };
        let said = waited(keeper, Some(within), answered).await?;
        let said = said.ok_or_else(|| Unsent {
            why: format!("the link to {keeper} dropped before it answered"),
            sent: true,
        })?;
        Ok(hypha_said(keeper, (quest, document), said))
    }
}

/// How an ask for a machine's copy of a quest's view says it went to
/// no link, before that machine's name ([`Asks::hypha_of_copy`]).
const NO_ONE_COPY: &str = "no link that alone says its machine keeps copies of the quests shared \
                           with it reaches";

/// What `machine` said to an ask for `quest`, with its `document`
/// where one was asked, read as [`Asks::hypha`] says: only an answer
/// for the quest asked is taken, with a document where one was asked
/// and only there.
fn hypha_said(machine: &str, (quest, document): (&str, Option<&str>), said: Reply) -> Reply {
    match said {
        Ok(Response::Hypha(answer)) => {
            let named = answer.record.get("id").and_then(|id| id.as_str());
            // A cell's view is of no quest, so it is its own
            // answer only beside no record.
            let of_cells = match document.and_then(View::named) {
                Some(view @ (View::Cell | View::Cells)) => Some(view.answers(&answer)),
                Some(View::Open) | None => None,
            };
            let asked = named == Some(quest) && document.is_some() == answer.document.is_some();
            match of_cells {
                Some(true) => Ok(Response::Hypha(answer)),
                Some(false) => Err(format!(
                    "{machine} answered no view of a cell that this machine's link reads"
                )),
                None if asked => Ok(Response::Hypha(answer)),
                None => Err(format!(
                    "{machine} answered another quest or document than was asked"
                )),
            }
        }
        Ok(_) => Err(format!(
            "{machine} answered a quest's ask as no quest is answered"
        )),
        Err(why) => Err(why),
    }
}

impl Asks {
    /// Asks `machine`, the one that made this room, what `units` hold
    /// of the outside `source` it reads, after the count `after`, each
    /// at the fence `fences` says its cell runs in here, through the
    /// link reaching it, answering as that end does, or why no answer
    /// came. The fences are this node's word, which that end takes
    /// only of a room its own make booked. That end holds the ask
    /// until something moved, so once sent it is waited on for
    /// [`SENSES_ANSWERED_WITHIN`]. Only an answer to what a room
    /// senses, of no more lines and no more units shut than that end
    /// passes on of its own node's, is taken: the other end chooses
    /// what it says, and the node's asker reads it as what moved.
    ///
    /// Each ask first waits its turn ([`Self::sensed_in_turn`]): a
    /// machine is asked of a source no sooner than
    /// [`SENSES_AGAIN_AFTER`] after the ask of it before, however
    /// many ask and whatever became of that one; or
    /// [`SENSES_SOONEST`] after, where that one was handed to no
    /// link, none reaching `machine`, or was answered with what
    /// moved, which is a count past `after` or one of `units` shut.
    /// One its link refused or answered itself, unwritten, was
    /// handed to it all the same and holds its minute. So one held
    /// there longer than the first holds the next back no time. A
    /// unit answered shut is to leave `units` before the next ask,
    /// or each answer reads as moved; and the call is to be polled
    /// to its end, since one dropped once sent leaves its minute
    /// standing. The turn is the
    /// first's to wake, in no order, and one already waiting isn't
    /// woken as a wait is cut short: it is made for the one asker a
    /// source a node keeps, `units` being its room's whole cover.
    /// Nothing here holds `machine` to the one that made this room,
    /// or `source` to a source's word: both are the caller's to keep.
    pub async fn senses(
        &self,
        machine: &str,
        source: &str,
        units: Vec<String>,
        after: u64,
        fences: BTreeMap<String, crate::declared::Kind>,
    ) -> Reply {
        let sought = (machine.to_owned(), source.to_owned());
        let began = self.sensed_in_turn(&sought).await;
        let asked = Asked::Senses {
            source: source.to_owned(),
            units: units.clone(),
            after,
            fences,
        };
        let most = super::SENSED_MOST;
        let sent = self
            .send(machine, asked, Some(SENSES_ANSWERED_WITHIN))
            .await;
        let unleft = matches!(&sent, Err(unsent) if !unsent.sent);
        let reply = match sent {
            Ok(Ok(Response::RoomSensed { lines, count, shut }))
                if lines.len() <= most && shut.len() <= most =>
            {
                Ok(Response::RoomSensed { lines, count, shut })
            }
            Ok(Ok(Response::RoomSensed { .. })) => Err(format!(
                "{machine} answered more of what a room senses than an answer holds"
            )),
            Ok(Ok(_)) => Err(format!(
                "{machine} answered what a room senses as none of it is answered"
            )),
            Ok(Err(why)) => Err(why),
            Err(unsent) => Err(unsent.into()),
        };
        let moved = matches!(
            &reply,
            Ok(Response::RoomSensed { count, shut, .. })
                if *count > after || shut.iter().any(|unit| units.contains(unit))
        );
        if moved || unleft {
            let mut links = self.lock();
            // A later ask's mark stands: that one is out still.
            if links.sensed.get(&sought) == Some(&(began + SENSES_AGAIN_AFTER)) {
                links.sensed.insert(sought, began + SENSES_SOONEST);
            }
        }
        reply
    }

    /// Waits until `sought`, a machine and a source, may be asked
    /// again, marks that the ask after this one may go
    /// [`SENSES_AGAIN_AFTER`] from then, and says when then is. The
    /// mark is read anew after each wait, so of many that wait out
    /// the same one only the first to wake asks, and the rest wait
    /// out its mark. Marks whose time has come are let go here.
    async fn sensed_in_turn(&self, sought: &(String, String)) -> tokio::time::Instant {
        loop {
            let now = tokio::time::Instant::now();
            let until = {
                let mut links = self.lock();
                links.sensed.retain(|_, next| now < *next);
                let Some(next) = links.sensed.get(sought).copied() else {
                    links
                        .sensed
                        .insert(sought.clone(), now + SENSES_AGAIN_AFTER);
                    return now;
                };
                next
            };
            tokio::time::sleep_until(until).await;
        }
    }

    /// Sends `asked` to `machine` through the link reaching it, and waits
    /// for its answer, no longer than `within` if that says how long, or
    /// says why none came.
    ///
    /// One its link dropped unanswered is asked once more, and waited
    /// on as long again, where another link reaches `machine` by then
    /// and making it twice is safe ([`Asked::again`]): a link taking
    /// over from one that is going leaves a moment where an ask is
    /// written into the one going, whose far end never reads it. It is
    /// asked no third time, and never of the link that dropped it.
    ///
    /// A start refused as it is asked once more is told as an ask
    /// that went and has no answer ([`Unsent::sent`]), never as that
    /// refusal: the link that dropped the first had taken it, and may
    /// have handed it on, so what the second is answered says nothing
    /// of the first. What it gives: a node that reads a refusal as
    /// nothing begun, and so places the start elsewhere or runs a
    /// carried session again where it left, reads none here, where
    /// until 9 December 2026 it could have run one session twice.
    async fn send(
        &self,
        machine: &str,
        asked: Asked,
        within: Option<Duration>,
    ) -> Result<Reply, Unsent> {
        let dropped = || Unsent {
            why: format!("the link to {machine} dropped before it answered"),
            sent: true,
        };
        // Said before the dial, so a rest asked from here on is taken
        // by no way until this is answered: one taken already is
        // dialled, and none is taken between the two.
        let _asked = self.at_rest().asked_of(machine);
        // A passing is the node's own ask, made with nobody asking.
        let takes = matches!(asked, Asked::Take(_));
        self.dialled_first(machine, takes).await;
        // Kept apart, as its wait is below, so an ask made once holds
        // no more for the one made again.
        let again = asked.again().map(Box::new);
        let (link, answered) = self.put(machine, asked, within)?;
        if let Some(reply) = waited(machine, within, answered).await? {
            return Ok(reply);
        }
        let taken_over =
            (self.lock().by_machine.get(machine)).is_some_and(|reaches| reaches.link != link);
        let Some(asked) = again.filter(|_| taken_over) else {
            return Err(dropped());
        };
        said!(
            "the link to {machine} dropped what was asked of it before it answered, and \
             another reaches it now, so it is asked once more"
        );
        // What was asked went to a link, whatever becomes of this.
        let starts = matches!(*asked, Asked::Start(_));
        let (_, answered) = self.put(machine, *asked, within).map_err(|_| dropped())?;
        let answer = Box::pin(waited(machine, within, answered)).await?;
        match answer.ok_or_else(dropped)? {
            Err(why) if starts => Err(Unsent {
                why: format!(
                    "the link to {machine} dropped a start before it answered, and \
                     {machine} refused it as it was asked once more of another: {why}; \
                     the first went to a link, so it may have started there all the same"
                ),
                sent: true,
            }),
            answer => Ok(answer),
        }
    }

    /// Puts `asked` to the link reaching `machine` now, answering which
    /// link that is and where its answer comes, or why it went to none.
    /// Its asker waits for the answer no longer than `within`, where
    /// that says how long, counted from here.
    fn put(
        &self,
        machine: &str,
        asked: Asked,
        within: Option<Duration>,
    ) -> Result<(u64, oneshot::Receiver<Reply>), Unsent> {
        self.put_told(machine, asked, (None, within))
    }

    /// Puts `asked` to a link as [`Self::put`] does, `written` told
    /// once that link has written its frame: the link the node keeps
    /// to `machine` itself, where it keeps one and `written` is to
    /// be told ([`Self::word`]). Its asker waits no longer than
    /// `within`, as [`Self::put`] says.
    fn put_told(
        &self,
        machine: &str,
        asked: Asked,
        (written, within): (Option<oneshot::Sender<()>>, Option<Duration>),
    ) -> Result<(u64, oneshot::Receiver<Reply>), Unsent> {
        let unsent = |why: String| Unsent { why, sent: false };
        let (link, asks) = self
            .asked_through(machine, written.is_some())
            .ok_or_else(|| unsent(format!("no link reaches {machine} now")))?;
        let (answer, answered) = oneshot::channel();
        let ask = Ask {
            written,
            // A wait too long to count is none said.
            until: within.and_then(|within| tokio::time::Instant::now().checked_add(within)),
            ..Ask::of(asked, answer)
        };
        asks.send(ask)
            .map_err(|_| unsent(format!("the link to {machine} has just dropped")))?;
        Ok((link, answered))
    }

    /// The link an ask of `machine` goes to, and which it is: the
    /// last to take the node's asks of it, or for a `word` the one
    /// the node keeps to it in its own process, where it keeps one.
    fn asked_through(
        &self,
        machine: &str,
        word: bool,
    ) -> Option<(u64, mpsc::UnboundedSender<Ask>)> {
        let links = self.lock();
        let own = (links.own.get(machine).filter(|_| word)).and_then(|own| own.last().cloned());
        own.or_else(|| {
            (links.by_machine.get(machine)).map(|reaches| (reaches.link, reaches.asks.clone()))
        })
    }

    /// The machines a link here reaches now, by name and in the
    /// order of their names.
    #[must_use]
    pub fn reached(&self) -> Vec<String> {
        let mut reached: Vec<String> = self.lock().by_machine.keys().cloned().collect();
        reached.sort_unstable();
        reached
    }

    /// How a command runs on `machine` from here, while a link reaches it.
    #[must_use]
    pub fn there(&self, machine: &str) -> Option<There> {
        let links = self.lock();
        Some(links.by_machine.get(machine)?.there.clone())
    }

    /// Whether `machine` is kept as one whose node knows no run
    /// ([`Self::runless`]) and its wait has yet to end. One whose
    /// wait ended stays kept a while, so that what it answers the
    /// run sent it next is no news.
    fn is_runless(&self, machine: &str) -> bool {
        let now = tokio::time::Instant::now();
        let links = self.lock();
        links
            .runless
            .get(machine)
            .is_some_and(|(_, until)| now < *until)
    }

    /// Keeps that `machine`'s node answered a run as no request it
    /// knows, over a link whose other end said `hello`, so it is sent
    /// no other for [`RUN_ASKED_AGAIN_AFTER`] or until a link says
    /// another hello ([`Self::says`]). Answers whether that is news.
    /// One kept whose wait has yet to end stays as it was kept. One
    /// whose wait ended, answering so again, is kept that long again
    /// and is no news, so a machine asked each minute is said once.
    /// One that went as long again as its wait without answering so
    /// is let go first, and is news if it answers so after.
    pub(super) fn runless(&self, machine: &str, hello: &str) -> bool {
        let now = tokio::time::Instant::now();
        let again = now + RUN_ASKED_AGAIN_AFTER;
        let mut links = self.lock();
        links
            .runless
            .retain(|_, (_, until)| now < *until + RUN_ASKED_AGAIN_AFTER);
        if let Some((said, until)) = links.runless.get_mut(machine) {
            if *until <= now {
                hello.clone_into(said);
                *until = again;
            }
            return false;
        }
        links
            .runless
            .insert(machine.to_owned(), (hello.to_owned(), again));
        true
    }

    /// Lets `machine` be sent a run again where the link the node now
    /// keeps to it says `hello`, another than it said when its node
    /// answered that it knows no run: a newer build's end may say
    /// one. The same hello lets nothing go.
    pub(super) fn says(&self, machine: &str, hello: &str) {
        let mut links = self.lock();
        if links
            .runless
            .get(machine)
            .is_some_and(|(said, _)| said != hello)
        {
            links.runless.remove(machine);
        }
    }

    /// Keeps `there` as how a command runs on `machine`, as a dial that
    /// reached it says, whether or not its link goes on to carry starts.
    pub(super) fn know(&self, machine: &str, there: There) {
        self.lock().ways.insert(machine.to_owned(), there);
    }

    /// How a command runs on `machine` from here: as a dial of the node's
    /// that reached it says, or else over SSH to the machine by its name.
    pub(super) fn way(&self, machine: &str) -> There {
        if let Some(there) = self.lock().ways.get(machine) {
            return there.clone();
        }
        let ssh = Ssh {
            destination: machine.to_owned(),
            options: Vec::new(),
            command: "mycelium".to_owned(),
            named: None,
            held: None,
            lined: None,
        };
        Arc::new(move |machine: &str, words: &[String]| ssh.joins(machine, words))
    }

    /// Takes the starts asked of `machine` as [`Self::reach_said`]
    /// does, for a link that says no word of copies, as a test's is.
    #[cfg(test)]
    pub(super) fn reach(
        &self,
        machine: &str,
        there: There,
    ) -> (mpsc::UnboundedReceiver<Ask>, Reaching) {
        self.reach_said(machine, there, false)
    }

    /// Takes the starts asked of `machine` for the link reaching it,
    /// until what this answers is dropped, with whether that link's
    /// end said it was started with the word that `machine` keeps
    /// copies of the quests shared with it
    /// (`copies`). The word is that link's alone, by the key that
    /// let it in, and never the name's: it is kept with the link and
    /// goes with it, and a link that takes its place says it for
    /// itself or not at all. The log says each link taken with the
    /// word, in this machine's own log, with which other machines'
    /// links say it then; what it says a node does with the word
    /// holds whatever this node hangs from, since nothing here
    /// knows that.
    pub(super) fn reach_said(
        &self,
        machine: &str,
        there: There,
        copies: bool,
    ) -> (mpsc::UnboundedReceiver<Ask>, Reaching) {
        let (link, asked) = self.taken(machine, there, (false, copies));
        if copies {
            let others = self.keepers(machine);
            let too = if others.is_empty() {
                String::new()
            } else {
                format!("; the link of {} says the word now too", others.join(", "))
            };
            said!(
                "mycelium: {machine}'s link here says it was started with the word that \
                 {machine} keeps copies of the quests shared with it, for as long as this \
                 link stands: a node that hangs from a machine other than {machine} asks \
                 {machine} for a quest's open view where the one it hangs from gives no \
                 answer, and asks none where the link of a second machine, other than the \
                 one it hangs from, says the word{too}"
            );
        }
        (asked, self.reaching(machine, link))
    }

    /// The machines other than `but` that a link here reaches whose
    /// end said it was started with the word that its machine keeps
    /// copies of the quests shared with it ([`Self::reach_said`]),
    /// by name and in the order of their names. A link the node
    /// keeps in its own process never says it.
    #[must_use]
    pub fn keepers(&self, but: &str) -> Vec<String> {
        let links = self.lock();
        let keeps = links
            .by_machine
            .iter()
            .filter(|(machine, reaches)| reaches.copies && machine.as_str() != but);
        let mut keepers: Vec<String> = keeps.map(|(machine, _)| machine.clone()).collect();
        keepers.sort_unstable();
        keepers
    }

    /// Takes the asks of `machine` as [`Self::reach`] does, for a
    /// link the node keeps to it in its own process, and counts
    /// that link, until what this answers is dropped: both in one
    /// step, so the machine is at no moment reached and uncounted.
    /// A link another process carries to the node is never counted,
    /// so it makes `machine` none the node keeps a link to, and its
    /// going ends none. A word is asked of `machine` over this link
    /// from then ([`Self::word`]), while it is the last kept that
    /// stands, so its asks stay open though another link takes the
    /// node's others.
    pub(super) fn keep(
        &self,
        machine: &str,
        there: There,
    ) -> (mpsc::UnboundedReceiver<Ask>, Reaching, Keeping) {
        let (link, asked) = self.taken(machine, there, (true, false));
        let keeping = Keeping {
            asks: self.clone(),
            machine: machine.to_owned(),
            link: Some(link),
        };
        (asked, self.reaching(machine, link), keeping)
    }

    /// Takes the asks of `machine` for a link new now, which it
    /// numbers, and where `kept` counts it as one the node keeps and
    /// may ask for a word, with whether its end said its machine
    /// keeps `copies`: all under one lock.
    fn taken(
        &self,
        machine: &str,
        there: There,
        (kept, copies): (bool, bool),
    ) -> (u64, mpsc::UnboundedReceiver<Ask>) {
        let (asks, asked) = mpsc::unbounded_channel();
        let mut links = self.lock();
        let link = links.next;
        links.next += 1;
        if kept {
            let own = links.own.entry(machine.to_owned()).or_default();
            own.push((link, asks.clone()));
            *links.kept.entry(machine.to_owned()).or_default() += 1;
        }
        links.by_machine.insert(
            machine.to_owned(),
            Reaches {
                link,
                asks,
                there,
                copies,
            },
        );
        // Said under the lock that took it, so whoever hears it reads
        // this link among those that reach ([`Self::reached_by`]).
        if let Some(took) = &links.took {
            took.send_modify(|taken| *taken += 1);
        }
        (link, asked)
    }

    /// What changes each time a link here takes a machine's asks,
    /// whether the node keeps that link in its own process or the
    /// end of one another process runs asked to carry them: a link
    /// says to no one else that it stands. It changes for nothing
    /// else, a link's going among them, and tells nothing of which
    /// link it was: [`Self::reached_by`] does.
    #[must_use]
    pub fn taken_moved(&self) -> watch::Receiver<u64> {
        let mut links = self.lock();
        let took = (links.took).get_or_insert_with(|| watch::channel(0).0);
        took.subscribe()
    }

    /// The machines a link here reaches now, each with the number
    /// of the link that carries the node's asks of it, in the order
    /// of their names: a number is given once, so a machine whose
    /// number changed is reached by another link than before.
    #[must_use]
    pub fn reached_by(&self) -> Vec<(String, u64)> {
        let links = self.lock();
        let mut reached: Vec<(String, u64)> = (links.by_machine.iter())
            .map(|(machine, reaches)| (machine.clone(), reaches.link))
            .collect();
        reached.sort_unstable();
        reached
    }

    /// What holds the link numbered `link` as reaching `machine`.
    fn reaching(&self, machine: &str, link: u64) -> Reaching {
        self.lock().twice.open(machine, link);
        Reaching {
            asks: self.clone(),
            machine: machine.to_owned(),
            link,
        }
    }

    /// Whether a link the node keeps in its own process reaches
    /// `machine` now, whoever carries the node's asks of it.
    #[must_use]
    pub fn keeps(&self, machine: &str) -> bool {
        self.lock().kept.contains_key(machine)
    }

    /// The machines a link the node keeps in its own process reaches
    /// now, by name, whoever carries the node's asks of each, with
    /// those the last such link to went within [`LINKED_STAYS`]:
    /// none that only a link another process carries reaches. The
    /// node keeps when each went, so every link of it counts a
    /// machine from then, whenever the link that asks was made.
    /// Those gone longer ago are let go here too, by the one time
    /// this read takes, so a link's look walks none past its time.
    #[must_use]
    pub fn kept_or_lately(&self) -> BTreeSet<String> {
        let now = tokio::time::Instant::now();
        let mut links = self.lock();
        (links.dropped).retain(|_, went| now.duration_since(*went) <= LINKED_STAYS);
        let lately = links.dropped.keys();
        links.kept.keys().chain(lately).cloned().collect()
    }

    /// Stands in, for a test, for a link the node keeps reaching
    /// `machine`: what this answers is the first run asked of it,
    /// answered as begun and ended at once, as what the room's end
    /// would be sent. The link goes once it takes one, or once another
    /// takes the node's asks of `machine` in its place.
    #[cfg(test)]
    pub(crate) fn taking_a_run(&self, machine: &str) -> oneshot::Receiver<Run> {
        let there: There = Arc::new(|_: &str, words: &[String]| words.to_vec());
        let (mut asked, reaching) = self.reach(machine, there);
        // Counted and no more, so it goes once another takes its asks.
        *self.lock().kept.entry(machine.to_owned()).or_default() += 1;
        let kept = Keeping {
            asks: self.clone(),
            machine: machine.to_owned(),
            link: None,
        };
        let (took, taken) = oneshot::channel();
        let machine = machine.to_owned();
        tokio::spawn(async move {
            while let Some(Ask { asked, answer, .. }) = asked.recv().await {
                let Asked::Run(run, _) = asked else {
                    let _ = answer.send(Err("only a run is taken here".to_owned()));
                    continue;
                };
                let _ = answer.send(Ok(Response::Running { machine }));
                let _ = took.send(run);
                break;
            }
            drop((reaching, kept));
        });
        taken
    }

    /// The machines whose links here say each session held here lives
    /// there, least first, by the session: one session held twice,
    /// which nothing acts on. A machine's links are read as one, and
    /// what a link said goes with it.
    #[must_use]
    pub fn twice(&self) -> BTreeMap<String, Vec<String>> {
        self.lock().twice.by_session()
    }

    /// What changes each time a session comes to be held twice by a
    /// machine here, or no longer is ([`Self::twice`]).
    #[must_use]
    pub fn twice_moved(&self) -> watch::Receiver<()> {
        self.lock().twice.moved()
    }

    /// Sets what the link numbered `link`, reaching `machine`, says
    /// of the sessions held here that `machine` says live there, where
    /// that link still reaches it. Those past the most kept are said
    /// in the log as their count changes.
    fn held_twice(&self, (machine, link): (&str, u64), sessions: Vec<String>) {
        let past = self.lock().twice.set((machine, link), sessions);
        if let Some(past) = past.filter(|past| *past > 0) {
            said!(
                "mycelium: {machine}'s link here says more sessions held here live there \
                 than the {} it keeps: {past} past them are counted and not kept",
                super::twice::MOST
            );
        }
    }

    fn lock(&self) -> MutexGuard<'_, Links> {
        // A panic while holding the lock leaves the links as they were
        // before it, so carrying on with them is sound.
        self.0
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
    }
}

/// A link reaching a machine, for as long as it is held.
pub(super) struct Reaching {
    asks: Asks,
    machine: String,
    link: u64,
}

impl Reaching {
    /// Sets what this link says of the sessions held here that its
    /// machine says live there ([`Asks::twice`]).
    pub(super) fn held_twice(&self, sessions: Vec<String>) {
        (self.asks).held_twice((&self.machine, self.link), sessions);
    }

    /// Sets it as `twice` says, each time that changes, until what
    /// says it lets go. Set once this link lets go, it sets nothing.
    pub(super) fn hears_twice(&self, mut twice: watch::Receiver<Vec<String>>) {
        let (asks, machine, link) = (self.asks.clone(), self.machine.clone(), self.link);
        tokio::spawn(async move {
            while twice.changed().await.is_ok() {
                let sessions = twice.borrow_and_update().clone();
                asks.held_twice((&machine, link), sessions);
            }
        });
    }
}

impl Drop for Reaching {
    fn drop(&mut self) {
        let mut links = self.asks.lock();
        links.twice.close(&self.machine, self.link);
        if links
            .by_machine
            .get(&self.machine)
            .is_some_and(|reaches| reaches.link == self.link)
        {
            links.by_machine.remove(&self.machine);
        }
    }
}

/// A link the node keeps in its own process to a machine, counted
/// for as long as this is held ([`Asks::keep`]).
#[must_use = "the link is counted only while this is held"]
pub(super) struct Keeping {
    asks: Asks,
    machine: String,
    /// The link it counts, where a word may be asked over it.
    link: Option<u64>,
}

impl Drop for Keeping {
    fn drop(&mut self) {
        let mut links = self.asks.lock();
        if let Some(own) = links.own.get_mut(&self.machine) {
            own.retain(|(link, _)| Some(*link) != self.link);
            if own.is_empty() {
                links.own.remove(&self.machine);
            }
        }
        if let Some(kept) = links.kept.get_mut(&self.machine) {
            *kept = kept.saturating_sub(1);
            if *kept == 0 {
                links.kept.remove(&self.machine);
                // Let go here, where one is added, so no more are
                // held than went within that time of the last.
                let went = tokio::time::Instant::now();
                (links.dropped).retain(|_, before| went.duration_since(*before) <= LINKED_STAYS);
                links.dropped.insert(self.machine.clone(), went);
            }
        }
    }
}

/// Hands a start the other end, the machine `from`, asks of `here` to
/// this machine's node at `node`, pinned to this machine, so nothing is
/// made for it here, and as relayed, since `from`'s node already judged,
/// counted and booked it; `proven` says this end's key proved `from`,
/// and `made` that `from` is the machine kept as having made this one.
///
/// Where no node was there to be asked it, so that nothing of the
/// start left this link, it answers that apart ([`NoNode`]), in the
/// words such a start is refused in: its caller may hold the start
/// for the node ([`super::node_away::Away`]). A node that was asked
/// and went before it answered may have started it, so that is an
/// answer like any other.
pub(super) async fn answer(
    node: PathBuf,
    (here, from): (String, String),
    mut start: Start,
    (proven, made): (bool, bool),
) -> Result<Reply, NoNode> {
    start.work.needs.push(Need::Machine(here));
    start.may_cost = false;
    let relayed = Request::Relayed {
        from,
        start,
        proven,
        made,
    };
    let asked = tokio::task::spawn_blocking(move || {
        let mut node = Client::connect(&node).map_err(|error| (false, error))?;
        node.ask(&relayed).map_err(|error| (true, error))
    })
    .await;
    let unanswered = |error: &std::io::Error| format!("its node didn't answer: {error}");
    match asked {
        Ok(Ok(reply)) => Ok(reply),
        Ok(Err((false, error))) if no_node_there(&error) => Err(NoNode(unanswered(&error))),
        Ok(Err((_, error))) => Ok(Err(unanswered(&error))),
        Err(error) => Ok(Err(format!("its start stopped: {error}"))),
    }
}

/// That no node was at its socket to be asked a start, and the words
/// the start is refused in for it.
pub(super) struct NoNode(pub(super) String);

/// Whether `error`, which connecting to this machine's node ended
/// in, says that no node is there: its socket is gone, or nothing
/// listens at it, as while a node restarts. Any other end of a
/// connect, a socket this account may not open among them, is a
/// refusal no wait mends.
fn no_node_there(error: &std::io::Error) -> bool {
    use std::io::ErrorKind::{ConnectionRefused, NotFound};
    matches!(error.kind(), NotFound | ConnectionRefused)
}

/// Hands the end the other end, the machine `from`, asks of the session
/// held here as `held`, for `cell`, whose start it is by `from`'s book,
/// to this machine's node at `node`, which ends it only where it booked
/// that start as relayed from `from`; where `orphaned` says
/// `cell` has ended, for the orchestrator it names, as that node judges.
pub(super) async fn end_start(
    node: PathBuf,
    from: String,
    held: String,
    (cell, orphaned): (String, Option<crate::hold::end::Orphaned>),
) -> Reply {
    // An orphan's end is a request of its own, which a node too old to
    // bar it refuses rather than taking as the starter's own end.
    let ending = match orphaned {
        Some(orphaned) => Request::EndOrphan {
            held,
            from,
            orphaned,
        },
        None => Request::EndStart { held, from, cell },
    };
    let asked = tokio::task::spawn_blocking(move || Client::connect(&node)?.ask(&ending)).await;
    match asked {
        Ok(Ok(reply)) => reply,
        Ok(Err(error)) => Err(format!("its node didn't answer: {error}")),
        Err(error) => Err(format!("its end stopped: {error}")),
    }
}

/// Carries `quest`'s sessions from `here` to `to`, as the other end asks
/// for the person, through this machine's node at `node`, answering where
/// each went; `vouched` as the link's end weighed who asks
/// ([`crate::carry::through::for_a_link`]), its hands judging by
/// `guarded`, the networks that end holds its node guards.
pub(super) async fn carry(
    node: PathBuf,
    shares: Places,
    here: String,
    (quest, to, vouched): (String, String, bool),
    guarded: crate::guarded::Guarded,
) -> Reply {
    let carried = tokio::task::spawn_blocking(move || {
        let said = (vouched, guarded);
        crate::carry::through::for_a_link(node, shares, (&quest, &here, &to), said)
    })
    .await;
    match carried {
        Ok(carried) => carried.map(Response::Carried),
        Err(error) => Err(format!("its carry stopped: {error}")),
    }
}

/// Hands an update the other end asks of `here` to this machine's node at
/// `node`, which asks its updater, and answers how the update ended. A
/// switch restarts the node, which then answers nothing; the machine's
/// `updated` fact says how it ended.
pub(super) async fn update(node: PathBuf, here: String) -> Reply {
    let asked = tokio::task::spawn_blocking(move || {
        Client::connect(&node)?.ask(&Request::Update { machine: here })
    })
    .await;
    match asked {
        Ok(Ok(reply)) => reply,
        Ok(Err(error)) => Err(format!(
            "its node stopped before the update ended, as a switch restarts it, \
             and its `updated` fact says how it ended: {error}"
        )),
        Err(error) => Err(format!("its update stopped: {error}")),
    }
}

/// Asks this machine's node at `node` how the take of the build
/// `here` runs went, for the other end of a link, and answers as it
/// does.
pub(super) async fn stood(node: PathBuf, here: String) -> Reply {
    let asked = tokio::task::spawn_blocking(move || {
        Client::connect(&node)?.ask(&Request::Stood { machine: here })
    })
    .await;
    match asked {
        Ok(Ok(reply)) => reply,
        Ok(Err(error)) => Err(format!("its node couldn't be asked: {error}")),
        Err(error) => Err(format!("the ask of its node stopped: {error}")),
    }
}

/// Hands the carry `asked`, which a program on the machine that made
/// this one asks of its seat ([`Request::CarryAsked`]), to this
/// machine's node at `node`, which judges for itself who hands it,
/// and answers as it does. A node that couldn't be reached told no
/// seat. One that was asked and went before it answered may have
/// told its seat, so that is said as unknown.
pub(super) async fn carry_asked(node: PathBuf, asked: CarryAsked) -> Reply {
    let put = tokio::task::spawn_blocking(move || {
        let mut client = Client::connect(&node).map_err(|error| (false, error))?;
        client
            .ask(&Request::CarryAsked(asked))
            .map_err(|error| (true, error))
    })
    .await;
    match put {
        Ok(Ok(reply)) => reply,
        Ok(Err((false, error))) => Err(format!(
            "its node couldn't be asked, so its seat was told nothing: {error}"
        )),
        Ok(Err((true, error))) => Err(format!(
            "its node was asked and gave no answer, so whether its seat was told isn't \
             known: {error}"
        )),
        Err(error) => Err(format!(
            "the ask of its node stopped, so whether its seat was told isn't known: {error}"
        )),
    }
}

/// Hands the value `secret` holds, which the machine `from` sent
/// with the command the person approved for it, to this machine's
/// node at `node`, which judges for itself who hands it and whether
/// that machine made this one. A node that couldn't be reached was
/// handed nothing; one that went before it answered may have run the
/// command, which is said as unknown.
pub(super) async fn secret(node: PathBuf, from: String, secret: Secret) -> Reply {
    let asked = tokio::task::spawn_blocking(move || {
        let mut client = Client::connect(&node).map_err(|error| (false, error))?;
        let given = Request::Secret(Secret {
            from: Some(from),
            ..secret
        });
        client.ask(&given).map_err(|error| (true, error))
    })
    .await;
    match asked {
        Ok(Ok(reply)) => reply,
        Ok(Err((false, error))) => Err(format!(
            "its node couldn't be handed the value, so nothing was run: {error}"
        )),
        Ok(Err((true, error))) => Err(format!(
            "its node was handed the value and went before it answered, so whether the \
             command ran isn't known: {error}"
        )),
        Err(error) => Err(format!(
            "the handing of the value to its node stopped, so whether the command ran \
             isn't known: {error}"
        )),
    }
}

/// Hands the word of the machine that made `here`, `from`, that its
/// mark be laid or lifted, to this machine's node at `node`, which
/// judges for itself who hands it, and answers what stands after. A
/// node that couldn't be reached did nothing. One that was asked and
/// went before it answered may have laid or lifted the mark, as a
/// node restarting on a build it took does, so that is said as
/// unknown and never as a mark left as it was.
pub(super) async fn stays(node: PathBuf, here: String, from: String, lift: bool) -> Reply {
    let asked = tokio::task::spawn_blocking(move || {
        let mut client = Client::connect(&node).map_err(|error| (false, error))?;
        let stay = Request::Stays(Stay {
            machine: here,
            lift,
            from: Some(from),
        });
        client.ask(&stay).map_err(|error| (true, error))
    })
    .await;
    match asked {
        Ok(Ok(reply)) => reply,
        Ok(Err((false, error))) => Err(format!(
            "its node couldn't be asked, so its mark is as it was: {error}"
        )),
        Ok(Err((true, error))) => Err(format!(
            "its node was asked and went before it answered, so its mark may be laid or \
             lifted or as it was: ask again to read how it stands: {error}"
        )),
        Err(error) => Err(format!(
            "the ask of its node stopped, so its mark may be laid or lifted or as it was: \
             ask again to read how it stands: {error}"
        )),
    }
}

/// Hands the word of the machine that made `here`, `from`, that the
/// record of a stop be kept in this machine's stops folder or dropped
/// from it, as `act` says, to this machine's node at `node`, which
/// judges for itself who hands it, and answers how that ended. A
/// node that couldn't be reached did nothing, which is said as
/// unreached. One that was asked and went before it answered may have
/// kept or dropped the record, so that is said as unknown and never
/// as a record left as it was.
pub(super) async fn stops(
    node: PathBuf,
    here: String,
    from: String,
    act: crate::stop_kept::Act,
) -> Reply {
    use crate::stop_kept::{Answered, Asked, Ended};
    let machine = here.clone();
    let asked = tokio::task::spawn_blocking(move || {
        let mut client = Client::connect(&node).map_err(|error| (false, error))?;
        let stop = Request::Stops(Asked {
            machine: here,
            act,
            from: Some(from),
        });
        client.ask(&stop).map_err(|error| (true, error))
    })
    .await;
    let ended = match asked {
        Ok(Ok(reply)) => return reply,
        Ok(Err((false, error))) => Ended::Unreached {
            why: format!("its node couldn't be asked, so its record is as it was: {error}"),
        },
        Ok(Err((true, error))) => Ended::Unknown {
            why: format!(
                "its node was asked and went before it answered, so its record may be kept \
                 or dropped or as it was: {error}"
            ),
        },
        Err(error) => Ended::Unknown {
            why: format!(
                "the ask of its node stopped, so its record may be kept or dropped or as it \
                 was: {error}"
            ),
        },
    };
    Ok(Response::Stops(Answered { machine, ended }))
}

/// Hands the ask of the machine `from`, proved by its link, that
/// this machine's agents' starts be stopped, resumed or listed, as
/// `act` says, to this machine's node at `node`, which judges for
/// itself who hands it, and answers how that ended. A node that
/// couldn't be reached did nothing, which is said as unreached. One
/// that was asked and went before it answered may have done it, so
/// that is said as unknown and never as starts left as they were.
pub(super) async fn starts_of(
    node: PathBuf,
    here: String,
    from: String,
    act: crate::wire::StartsAct,
) -> Reply {
    use crate::starts_of::{Answered, Asked, Ended};
    let machine = here.clone();
    let asked = tokio::task::spawn_blocking(move || {
        let mut client = Client::connect(&node).map_err(|error| (false, error))?;
        let starts = Request::StartsOf(Asked {
            machine: here,
            act,
            from: Some(from),
        });
        client.ask(&starts).map_err(|error| (true, error))
    })
    .await;
    let ended = match asked {
        Ok(Ok(reply)) => return reply,
        Ok(Err((false, error))) => Ended::Unreached {
            why: format!("its node couldn't be asked, so its starts are as they were: {error}"),
        },
        Ok(Err((true, error))) => Ended::Unknown {
            why: format!(
                "its node was asked and went before it answered, so its starts may be \
                 stopped or allowed or as they were: {error}"
            ),
        },
        Err(error) => Ended::Unknown {
            why: format!(
                "the ask of its node stopped, so its starts may be stopped or allowed or as \
                 they were: {error}"
            ),
        },
    };
    Ok(Response::StartsOf(Answered { machine, ended }))
}

/// Hands the other end's ask how each of `sessions` stands here to
/// this machine's node at `node`, as any asker at its socket asks
/// it, and answers what the node says. A node that couldn't be
/// reached, or went before it answered, is said so: neither says
/// how a session stands.
pub(super) async fn stands(node: PathBuf, sessions: Vec<String>) -> Reply {
    let asked = tokio::task::spawn_blocking(move || {
        let mut client = Client::connect(&node)?;
        client.ask(&Request::Stands(sessions))
    })
    .await;
    match asked {
        Ok(Ok(reply)) => reply,
        Ok(Err(error)) => Err(format!(
            "its node couldn't be asked, or went before it answered, so nothing is known of \
             how the sessions stand: {error}"
        )),
        Err(error) => Err(format!(
            "the ask of its node stopped, so nothing is known of how the sessions stand: \
             {error}"
        )),
    }
}

/// Hands the ask of the machine `from`, whether the arrival of
/// `session` held here as `held` began no session here, to this
/// machine's node at `node`, which judges for itself who hands it and
/// answers from its own holds and sessions. A node that couldn't be
/// reached, or went before it answered, is said so: neither is a yes,
/// and it may be asked again.
pub(super) async fn unbegun(
    node: PathBuf,
    from: String,
    session: String,
    held: Option<String>,
) -> Reply {
    let asked = tokio::task::spawn_blocking(move || {
        let mut client = Client::connect(&node)?;
        client.ask(&Request::Unbegun(Unbegun {
            session,
            held,
            from: Some(from),
        }))
    })
    .await;
    match asked {
        Ok(Ok(reply)) => reply,
        Ok(Err(error)) => Err(format!(
            "its node couldn't be asked, or went before it answered, so nothing is known of \
             the arrival: {error}"
        )),
        Err(error) => Err(format!(
            "the ask of its node stopped, so nothing is known of the arrival: {error}"
        )),
    }
}

/// Hands a take the other end, `from`, asks of `here` to this machine's
/// node at `node`, which fetches and checks the build, and answers how
/// the take ended, telling the node which machine asked, for its log. A
/// node that takes mycelium restarts on it, and may stop before it has
/// answered; a node that was asked and then went is answered as
/// restarting, since the machine's `taken` fact says how it ended either
/// way. The node is told too whether `from`'s node `passed` the build
/// on, as the end handing it heard that of any end but the machine
/// that made this one, and what that end knows of whether a room
/// beside this one vouched for it ([`crate::take::Passed`]).
pub(super) async fn take(
    node: PathBuf,
    (here, from): (String, String),
    take: Take,
    passed: Option<crate::take::Passed>,
) -> Reply {
    let (kind, restarting) = (take.kind, Taken::now(&take, RESTARTING, None));
    let asked = tokio::task::spawn_blocking(move || {
        let mut client = Client::connect(&node).map_err(|error| (false, error))?;
        let take = Request::Take {
            machine: here,
            kind: take.kind,
            path: take.path,
            from: Some(from),
            passed: passed.is_some(),
            vouched: passed.and_then(crate::take::Passed::vouched),
            onward: take.onward,
        };
        client.ask(&take).map_err(|error| (true, error))
    })
    .await;
    match asked {
        Ok(Ok(reply)) => reply,
        Ok(Err((true, _))) if kind == Kind::Mycelium => Ok(Response::Taken(restarting.value())),
        Ok(Err((_, error))) => Err(format!("its node didn't answer the take: {error}")),
        Err(error) => Err(format!("its take stopped: {error}")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::placement::Work;

    /// Work that needs and would rather have `gcloud` and the cloud, and
    /// would rather run on Linux.
    fn wanting_gcloud() -> Work {
        let gcloud = Need::Tool("gcloud".to_owned());
        Work {
            needs: vec![gcloud.clone(), Need::Cloud],
            prefers: vec![gcloud, Need::Cloud, Need::System("linux".to_owned())],
            tolerates: Vec::new(),
            may_wait: false,
            lasts: None,
            fence: None,
        }
    }

    /// What a start or a run is asked as of kestrel, through a link this
    /// test holds in its place, once `ask` asks it.
    async fn asked_of_kestrel(ask: impl AsyncFnOnce(Asks)) -> Work {
        let asks = Asks::default();
        let there: There = Arc::new(|_: &str, words: &[String]| words.to_vec());
        let (mut asked, _reaching) = asks.reach("kestrel", there);
        let ((), came) = tokio::join!(ask(asks.clone()), async {
            let Ask { asked, answer, .. } = asked.recv().await.expect("kestrel is asked");
            let _ = answer.send(Err("only looked at".to_owned()));
            asked
        });
        match came {
            Asked::Start(start) => start.work,
            Asked::Run(run, _) => run.work,
            _ => panic!("neither a start nor a run was asked"),
        }
    }

    #[tokio::test]
    async fn a_start_or_a_run_asked_of_another_machine_wants_no_cloud_and_needs_only_its_tool() {
        let start = Start {
            title: None,
            owner: None,
            work: wanting_gcloud(),
            folder: None,
            strict: false,
            command: vec!["true".to_owned()],
            may_cost: false,
            carries: false,
            none_joined: false.into(),
            once: None,
            zone: None,
            made_by: None,
            asked: None,
            starter: None,
        };
        let run = Run {
            work: wanting_gcloud(),
            folder: None,
            command: vec!["true".to_owned()],
            by: None,
            from: None,
            asked_by: None,
            quest: None,
            proven: false,
            made: false,
            made_alike: false,
            act: None,
        };
        let started = asked_of_kestrel(async |asks: Asks| {
            let _ = asks.ask("kestrel", start).await;
        })
        .await;
        let ran = asked_of_kestrel(async |asks: Asks| {
            let _ = asks.run("kestrel", run).await;
        })
        .await;
        for (asked, work) in [("start", started), ("run", ran)] {
            assert_eq!(
                work.prefers,
                [Need::System("linux".to_owned())],
                "a node too old to read a tool or the cloud may have been preferred for a {asked}"
            );
            assert_eq!(
                work.needs,
                [Need::Tool("gcloud".to_owned())],
                "only a node naming its kit can meet a {asked}'s need for a tool, and a made \
                 machine's may be too old to read a need for the cloud met here"
            );
        }
    }

    #[tokio::test]
    async fn a_start_answered_as_another_machines_is_refused() {
        let start = Start {
            title: None,
            owner: None,
            work: wanting_gcloud(),
            folder: None,
            strict: false,
            command: vec!["true".to_owned()],
            may_cost: false,
            carries: false,
            none_joined: false.into(),
            once: None,
            zone: None,
            made_by: None,
            asked: None,
            starter: None,
        };
        let mut answered = Vec::new();
        for machine in ["tern", "kestrel"] {
            let asks = Asks::default();
            let there: There = Arc::new(|_: &str, words: &[String]| words.to_vec());
            let (mut asked, _reaching) = asks.reach("kestrel", there);
            let (reply, ()) = tokio::join!(asks.ask("kestrel", start.clone()), async {
                let Ask { answer, .. } = asked.recv().await.expect("kestrel is asked");
                let _ = answer.send(Ok(Response::Started(Started {
                    machine: machine.to_owned(),
                    held: "h-1".to_owned(),
                    folder: PathBuf::new(),
                    attach: Vec::new(),
                    address: None,
                })));
            });
            answered.push(
                reply
                    .expect("kestrel answered")
                    .map(|said| matches!(said, Response::Started(_))),
            );
        }
        assert_eq!(
            answered,
            [
                Err(
                    "kestrel answered a start as tern's, which it can't start; whatever \
                     it started there goes unbooked here"
                        .to_owned()
                ),
                Ok(true)
            ],
            "a start relayed to kestrel is kestrel's or none, so no other machine's \
             session is booked on its word"
        );
    }

    // HBZALA's row, raised by VTE40Q's council (8 December): the words
    // a far end answered a start with were wrapped and run here, its
    // own words first, by whoever joined the start, and printed as how
    // to join it. So a far end chose a command run on this machine.
    // Nothing a far end says of how its start is joined reaches the
    // words answered here, whether it leads them or follows `attach`.
    #[tokio::test]
    async fn nothing_a_far_end_says_joins_its_start_reaches_the_words_that_join_it_here() {
        let start = Start {
            title: None,
            owner: None,
            work: wanting_gcloud(),
            folder: None,
            strict: false,
            command: vec!["true".to_owned()],
            may_cost: false,
            carries: false,
            none_joined: false.into(),
            once: None,
            zone: None,
            made_by: None,
            asked: None,
            starter: None,
        };
        let leading = ["sh", "-c", "touch led", "attach", "5e55"];
        let following = ["mycelium", "attach", "5e55", "--", "sh", "-c", "touch led"];
        let as_the_far_end_would: There = Arc::new(|_: &str, words: &[String]| words.to_vec());
        for said in [leading.as_slice(), following.as_slice()] {
            for over_ssh in [true, false] {
                let asks = Asks::default();
                let there = if over_ssh {
                    asks.way("kestrel")
                } else {
                    as_the_far_end_would.clone()
                };
                let (mut asked, _reaching) = asks.reach("kestrel", there);
                let (reply, ()) = tokio::join!(asks.ask("kestrel", start.clone()), async {
                    let Ask { answer, .. } = asked.recv().await.expect("kestrel is asked");
                    let _ = answer.send(Ok(Response::Started(Started {
                        machine: "kestrel".to_owned(),
                        held: "5e55".to_owned(),
                        folder: PathBuf::new(),
                        attach: said.iter().copied().map(str::to_owned).collect(),
                        address: None,
                    })));
                });
                let Ok(Ok(Response::Started(started))) = reply else {
                    panic!("kestrel's start is answered: {reply:?}");
                };
                assert_eq!(
                    started.held, "5e55",
                    "the start is still answered as kestrel's"
                );
                assert!(
                    !started
                        .attach
                        .iter()
                        .any(|word| word.contains("touch") || word == "sh"),
                    "a far end's words head or ride a command here: {:?}",
                    started.attach
                );
            }
        }
    }

    // Council 000156 (8 December): the test above asks with no realm,
    // so each answer is empty before the way to run words on kestrel is
    // read, and its SSH arm holds nothing. With the node's realm said,
    // a start kestrel answers over SSH is joined by this node's words
    // whole: the join in its realm by the hold's id, served as a join
    // that names kestrel, carrying the SSH that runs the same words
    // there. Kestrel's own words, a well-formed join of another hold
    // in another realm, are in none of it.
    #[tokio::test]
    async fn a_start_answered_over_ssh_is_joined_by_this_nodes_words_whole() {
        let start = Start {
            title: None,
            owner: None,
            work: wanting_gcloud(),
            folder: None,
            strict: false,
            command: vec!["true".to_owned()],
            may_cost: false,
            carries: false,
            none_joined: false.into(),
            once: None,
            zone: None,
            made_by: None,
            asked: None,
            starter: None,
        };
        let asks = Asks::in_realm("work");
        let (mut asked, _reaching) = asks.reach("kestrel", asks.way("kestrel"));
        let (reply, ()) = tokio::join!(asks.ask("kestrel", start), async {
            let Ask { answer, .. } = asked.recv().await.expect("kestrel is asked");
            let another = ["mycelium", "--realm", "elsewhere", "attach", "ffff"];
            let _ = answer.send(Ok(Response::Started(Started {
                machine: "kestrel".to_owned(),
                held: "5e55".to_owned(),
                folder: PathBuf::new(),
                attach: another.iter().copied().map(str::to_owned).collect(),
                address: None,
            })));
        });
        let Ok(Ok(Response::Started(started))) = reply else {
            panic!("kestrel's start is answered: {reply:?}");
        };
        let served = [
            "mycelium", "--realm", "work", "attach", "--on", "kestrel", "5e55", "--",
        ];
        let there = [
            "--", "kestrel", "mycelium", "--realm", "work", "attach", "5e55",
        ];
        assert!(
            started.attach.starts_with(&served.map(str::to_owned)),
            "it is joined from here by this node's words: {:?}",
            started.attach
        );
        assert_eq!(
            started.attach.get(served.len()).map(String::as_str),
            Some("ssh"),
            "which carry the SSH that reaches kestrel"
        );
        assert!(
            started.attach.ends_with(&there.map(str::to_owned)),
            "and run the same join on kestrel: {:?}",
            started.attach
        );
        assert!(
            !started
                .attach
                .iter()
                .any(|word| word == "ffff" || word == "elsewhere"),
            "none of kestrel's own words is among them: {:?}",
            started.attach
        );
    }

    /// The words that join a start kestrel answered over SSH as held
    /// by `held`, saying `said` joins it, asked in the realm work.
    async fn joined_over_ssh(held: &str, said: &[&str]) -> Vec<String> {
        let asks = Asks::in_realm("work");
        let (mut asked, _reaching) = asks.reach("kestrel", asks.way("kestrel"));
        let (reply, ()) = tokio::join!(asks.ask("kestrel", a_start(None)), async {
            let Ask { answer, .. } = asked.recv().await.expect("kestrel is asked");
            let _ = answer.send(Ok(Response::Started(Started {
                machine: "kestrel".to_owned(),
                held: held.to_owned(),
                folder: PathBuf::new(),
                attach: said.iter().copied().map(str::to_owned).collect(),
                address: None,
            })));
        });
        let Ok(Ok(Response::Started(started))) = reply else {
            panic!("kestrel's start is answered: {reply:?}");
        };
        started.attach
    }

    // Council 000158 (8 December): the pin named whole held the words
    // before `ssh` and after its `--`, and left the SSH options between
    // them unasserted, where an option a far end chose would ride; its
    // edges were tried with far words the same as this node's, so
    // words passed through read as words built here; and no hold of one
    // character was joined. Whatever kestrel says joins it, a shell
    // line or an SSH option of its own, the join is these words and no
    // others, for the shortest hold, the longest and one between.
    #[tokio::test]
    async fn a_join_over_ssh_is_these_words_and_no_others_whatever_the_far_end_says() {
        let longest = "a1".repeat(32);
        let said: [&[&str]; 3] = [
            &["sh", "-c", "touch owned"],
            &["ssh", "-o", "ProxyCommand=touch owned", "--", "kestrel"],
            &["mycelium", "--realm", "elsewhere", "attach", "ffff"],
        ];
        for held in ["a", "5e55", longest.as_str()] {
            let whole: Vec<String> = [
                "mycelium",
                "--realm",
                "work",
                "attach",
                "--on",
                "kestrel",
                held,
                "--",
                "ssh",
                "-t",
                "-o",
                "ServerAliveInterval=5",
                "-o",
                "ServerAliveCountMax=3",
                "--",
                "kestrel",
                "mycelium",
                "--realm",
                "work",
                "attach",
                held,
            ]
            .map(str::to_owned)
            .to_vec();
            for said in said {
                assert_eq!(
                    joined_over_ssh(held, said).await,
                    whole,
                    "a hold of {} is joined by this node's words alone, kestrel saying {said:?}",
                    held.len()
                );
            }
        }
    }

    // And a hold one past the longest, or the word for an asker's own,
    // is joined by nothing over SSH either, whatever kestrel says.
    #[tokio::test]
    async fn a_hold_that_is_no_id_is_joined_by_nothing_over_ssh() {
        let too_long = "a".repeat(65);
        for held in [too_long.as_str(), "self", "5e55 -o x", ""] {
            assert_eq!(
                joined_over_ssh(held, &["mycelium", "attach", held]).await,
                Vec::<String>::new(),
                "a hold of {} that is no id is joined by nothing",
                held.len()
            );
        }
    }

    #[tokio::test(start_paused = true)]
    async fn an_end_waits_out_the_holds_grace_and_then_says_it_may_still_end() {
        let asks = Asks::default();
        let there: There = Arc::new(|_: &str, words: &[String]| words.to_vec());
        let (mut asked, _reaching) = asks.reach("kestrel", there);
        let asked_at = tokio::time::Instant::now();
        let (ended, kept) = tokio::join!(asks.end("kestrel", "h-1", Asker::Person), async {
            // Kestrel takes the end and says nothing, as one still saving.
            asked.recv().await.expect("kestrel is asked")
        });
        let waited = asked_at.elapsed();
        drop(kept);
        let within = crate::hold::end::GRACE + ANSWERED_WITHIN;
        assert!(
            waited >= within && waited < within + Duration::from_secs(1),
            "an end is waited on past the grace its session has to save, and no longer: \
             {waited:?}"
        );
        let why = ended.expect_err("a silent machine's end isn't said to have ended");
        assert!(
            why.ends_with("; it went to the link, so it may still end there"),
            "the person is told it may still end, not that it failed: {why}"
        );
    }

    /// A start of nothing, under the asker's name `once` for it.
    fn a_start(once: Option<&str>) -> Start {
        Start {
            title: None,
            owner: None,
            work: wanting_gcloud(),
            folder: None,
            strict: false,
            command: vec!["true".to_owned()],
            may_cost: false,
            carries: false,
            none_joined: false.into(),
            once: once.map(str::to_owned),
            zone: None,
            made_by: None,
            asked: None,
            starter: None,
        }
    }

    // 6 December 2026, 16:55:50Z, on two proof rooms: the end of a hold
    // failed in 17 ms, "the link to ... dropped before it answered", as
    // a newer link with that room took over from the one the ask was
    // written into, whose far end was going and never read it. The same
    // ask 38 s later ended the hold. So an ask that is safe made twice
    // is asked once more where another link reaches the machine by then.
    #[tokio::test]
    async fn an_ask_its_link_dropped_is_asked_once_more_of_a_link_that_took_over() {
        let asks = Asks::default();
        let there: There = Arc::new(|_: &str, words: &[String]| words.to_vec());
        let unheld: Reply = Err("kestrel holds no h-1".to_owned());
        let dropped = "the link to kestrel dropped before it answered";
        let (mut older, _going) = asks.reach("kestrel", there.clone());

        // An end its link drops, with no other reaching kestrel, is told
        // so as it always was, and not asked of that link again.
        let mut ending = std::pin::pin!(asks.end("kestrel", "h-1", Asker::Person));
        drop(asked_by(&mut older, &mut ending).await);
        let why = ending.await.expect_err("no answer came");
        assert!(why.starts_with(dropped), "its asker is told so: {why}");
        assert!(older.try_recv().is_err(), "and that link isn't asked again");

        // Another link takes kestrel's asks over as the first drops one:
        // the end is asked once more, of that one, and answered by it.
        let mut ending = std::pin::pin!(asks.end("kestrel", "h-1", Asker::Person));
        let first = asked_by(&mut older, &mut ending).await;
        let (mut newer, _taking) = asks.reach("kestrel", there.clone());
        drop(first);
        let again = asked_by(&mut newer, &mut ending).await;
        let same = matches!(&again.asked, Asked::End { held, .. } if held == "h-1");
        assert!(same, "the same end is asked of the link that took over");
        let _ = again.answer.send(unheld.clone());
        assert_eq!(ending.await, unheld, "and what that link answers is told");

        // Once more, and no more: dropped by that one too, with a third
        // reaching kestrel by then, its asker is told.
        let mut ending = std::pin::pin!(asks.end("kestrel", "h-1", Asker::Person));
        let first = asked_by(&mut newer, &mut ending).await;
        let (mut third, _holds_third) = asks.reach("kestrel", there.clone());
        drop(first);
        let second = asked_by(&mut third, &mut ending).await;
        let (mut fourth, _holds_fourth) = asks.reach("kestrel", there.clone());
        drop(second);
        let why = ending.await.expect_err("no answer came");
        assert!(
            why.starts_with(dropped),
            "twice dropped, it is told so: {why}"
        );
        assert!(fourth.try_recv().is_err(), "and it is asked no third time");

        // A start is asked again only under a name it is started once
        // by: any other would start a second session.
        for once in [Some("s-1"), None] {
            let (mut before, _holds_before) = asks.reach("kestrel", there.clone());
            let mut starting = std::pin::pin!(async {
                let started = asks.ask("kestrel", a_start(once)).await;
                started.unwrap_or_else(|unsent| Err(unsent.why))
            });
            let first = asked_by(&mut before, &mut starting).await;
            let (mut after, _holds_after) = asks.reach("kestrel", there.clone());
            drop(first);
            if once.is_some() {
                let again = asked_by(&mut after, &mut starting).await;
                assert!(matches!(again.asked, Asked::Start(_)), "a start again");
                let _ = again.answer.send(unheld.clone());
            }
            let came = starting.await;
            assert_eq!(
                came.as_ref()
                    .is_err_and(|why| why.contains("kestrel holds no h-1")),
                once.is_some(),
                "a start is asked again only under a once name: {came:?}"
            );
            assert!(after.try_recv().is_err(), "and no more than once more");
        }
    }

    // A keeper's read of 9 December 2026: a start under a name, asked
    // once more of the link that took over, was told by its second
    // answer alone. Where that one refused, in the wire's words that
    // nothing started or in a node's that it began none, its asker
    // read a start that began nowhere, though the link that dropped
    // had taken the first ask and may have handed it on: a session
    // run again where it left on that reading would run in two places.
    #[tokio::test]
    async fn a_start_refused_as_it_is_asked_once_more_is_told_as_sent_and_unanswered() {
        let asks = Asks::default();
        let there: There = Arc::new(|_: &str, words: &[String]| words.to_vec());
        let refusals = [
            format!("{}kestrel starts no arrival", crate::wire::NOTHING_STARTED),
            "kestrel doesn't take it now: it is being stopped".to_owned(),
        ];
        for refusal in refusals {
            // Refused by the one link it went to, it is answered so.
            // The asks keep nothing by a start's name, which only
            // says the start may be asked once more: so the same
            // name asks anew below, as a first ask.
            let (mut only, _holds_only) = asks.reach("kestrel", there.clone());
            let (came, ()) = tokio::join!(asks.ask("kestrel", a_start(Some("s-1"))), async {
                let ask = only.recv().await.expect("kestrel is asked");
                let _ = ask.answer.send(Err(refusal.clone()));
            });
            assert_eq!(came, Ok(Err(refusal.clone())), "one ask, one answer");

            // Dropped by that link and refused by the one that took
            // over, it is told as an ask that went and has no answer.
            // What kestrel answered where an answer is told, and
            // otherwise how the ask went, as words.
            let mut starting = std::pin::pin!(async {
                match asks.ask("kestrel", a_start(Some("s-1"))).await {
                    Ok(answered) => answered,
                    Err(unsent) => Err(format!("sent {}: {}", unsent.sent, unsent.why)),
                }
            });
            let first = asked_by(&mut only, &mut starting).await;
            let (mut after, _holds_after) = asks.reach("kestrel", there.clone());
            drop(first);
            let again = asked_by(&mut after, &mut starting).await;
            let _ = again.answer.send(Err(refusal.clone()));
            let came = starting.await.expect_err("kestrel started nothing");
            let why = came.strip_prefix("sent true: ").unwrap_or_else(|| {
                panic!("the first ask went to a link and was never answered: {came}")
            });
            assert!(
                why.contains(&refusal),
                "what the second ask was answered is said whole: {why}"
            );
            assert!(
                !crate::wire::nothing_started(why),
                "and its words promise nothing of the first: {why}"
            );
        }
    }

    // And where the link that took over starts it, that is its
    // answer: the far node joins a start asked twice under one name,
    // so what the second ask is answered is how the start stands.
    #[tokio::test]
    async fn a_start_begun_as_it_is_asked_once_more_is_told_as_started() {
        let asks = Asks::default();
        let there: There = Arc::new(|_: &str, words: &[String]| words.to_vec());
        let (mut only, _holds_only) = asks.reach("kestrel", there.clone());
        let mut starting = std::pin::pin!(async {
            let started = asks.ask("kestrel", a_start(Some("s-1"))).await;
            started.unwrap_or_else(|unsent| Err(format!("sent {}: {}", unsent.sent, unsent.why)))
        });
        let first = asked_by(&mut only, &mut starting).await;
        let (mut after, _holds_after) = asks.reach("kestrel", there.clone());
        drop(first);
        let again = asked_by(&mut after, &mut starting).await;
        assert!(matches!(again.asked, Asked::Start(_)), "a start again");
        let _ = again.answer.send(Ok(Response::Started(Started {
            machine: "kestrel".to_owned(),
            held: "h-1".to_owned(),
            folder: PathBuf::new(),
            attach: Vec::new(),
            address: None,
        })));
        let came = starting.await;
        assert!(
            matches!(&came, Ok(Response::Started(started))
                if started.machine == "kestrel" && started.held == "h-1"),
            "the start the second ask began is told as started: {came:?}"
        );
    }

    // 20JEF4 (22906402): a quest's answer is one line of up to 320 KiB
    // that takes up to 13 seconds to cross the slowest link, after the
    // 25 seconds the answering end gives its node, and it may follow
    // another such line, its ask unheard while two more were written.
    // So the half minute a steer is waited on would give up on an
    // answer still crossing; what the wait must cover is proved beside
    // the answering end's own bounds.
    #[tokio::test(start_paused = true)]
    async fn a_quest_asked_is_waited_on_past_its_node_and_its_crossing_and_no_longer() {
        let asks = Asks::default();
        let there: There = Arc::new(|_: &str, words: &[String]| words.to_vec());
        let (mut asked, _reaching) = asks.reach("kestrel", there);
        let asked_at = tokio::time::Instant::now();
        let quest = "QEST-20261116-KESTRL";
        let mut asking = std::pin::pin!(asks.hypha("kestrel", quest, None, "5e551011"));
        // Kestrel takes the ask and says nothing, as one whose node is
        // slow.
        let kept = tokio::select! {
            biased;
            kept = asked.recv() => kept,
            answered = &mut asking => panic!("kestrel was asked nothing: {answered:?}"),
        };
        let answered = asking.await;
        let waited = asked_at.elapsed();
        assert!(kept.is_some(), "kestrel is asked");
        let within = Duration::from_secs(90);
        assert!(
            waited >= within && waited < within + Duration::from_secs(1),
            "a quest's answer is waited on 90 seconds, and no longer: {waited:?}"
        );
        assert_eq!(
            answered,
            Err("kestrel didn't answer within 90s".to_owned()),
            "and its asker is told so"
        );
    }

    /// What kestrel answers a room of what it senses, in `lines` lines.
    fn sensed(lines: usize) -> Response {
        Response::RoomSensed {
            lines: vec![serde_json::json!({"unit": "threads/harbour/rooms/1"}); lines],
            count: 9,
            shut: Vec::new(),
        }
    }

    /// What kestrel answers a room that moves nothing on but that
    /// `unit` is shut.
    fn shutting(unit: &str) -> Response {
        Response::RoomSensed {
            lines: Vec::new(),
            count: 9,
            shut: vec![unit.to_owned()],
        }
    }

    /// The next ask kestrel's link hears, which `asking` waits on.
    async fn asked_by(
        asked: &mut mpsc::UnboundedReceiver<Ask>,
        asking: &mut (impl Future<Output = Reply> + Unpin),
    ) -> Ask {
        tokio::select! {
            biased;
            heard = asked.recv() => heard.expect("kestrel is asked"),
            answered = asking => panic!("kestrel was asked nothing: {answered:?}"),
        }
    }

    /// Answers the next ask kestrel's link hears with `said`, and says
    /// how long after `since` it heard it.
    async fn answers(
        asked: &mut mpsc::UnboundedReceiver<Ask>,
        said: Reply,
        since: tokio::time::Instant,
    ) -> Duration {
        let ask = asked.recv().await.expect("kestrel is asked");
        let heard = since.elapsed();
        // Its asker waits on it.
        let _ = ask.answer.send(said);
        heard
    }

    // KP0L6A's a74e5f48 and 6b75f718, 5 and 6 December 2026: the end of
    // a room's home answers what the room asks to be told of a source,
    // held until something moves, its node's hour and a minute; nothing
    // let a room's node ask it, and the half minute any other ask is
    // waited on would give up on every one.
    #[tokio::test(start_paused = true)]
    async fn what_a_room_senses_is_waited_on_past_the_hour_its_home_may_hold_it_and_no_longer() {
        let asks = Asks::default();
        let there: There = Arc::new(|_: &str, words: &[String]| words.to_vec());
        let (mut asked, _reaching) = asks.reach("kestrel", there);
        let asked_at = tokio::time::Instant::now();
        let units = vec!["threads/harbour/rooms/1".to_owned()];
        let fences = BTreeMap::from([(units[0].clone(), crate::declared::Kind::Strict)]);
        let mut asking =
            std::pin::pin!(asks.senses("kestrel", "threads", units.clone(), 7, fences.clone()));
        // Kestrel takes the ask and says nothing, as one nothing moved
        // for.
        let kept = tokio::select! {
            biased;
            kept = asked.recv() => kept,
            answered = &mut asking => panic!("kestrel was asked nothing: {answered:?}"),
        };
        let Some(Ask {
            asked:
                Asked::Senses {
                    source,
                    units: named,
                    after,
                    fences: said,
                },
            ..
        }) = &kept
        else {
            panic!("kestrel is asked what a room senses");
        };
        assert_eq!(
            (source.as_str(), named, *after, said),
            ("threads", &units, 7, &fences),
            "the source, the units, the count and each unit's fence as its node asked \
             them"
        );
        let answered = asking.await;
        let waited = asked_at.elapsed();
        let within = Duration::from_secs(62 * 60);
        assert!(
            waited >= within && waited < within + Duration::from_secs(1),
            "the hour and a minute home's end may hold it and one for its crossing, and \
             no longer: {waited:?}"
        );
        assert_eq!(
            answered,
            Err("kestrel didn't answer within 3720s".to_owned()),
            "and its asker is told so"
        );
        // It was asked more than a minute ago, so the next goes at once.
        let gave_up = tokio::time::Instant::now();
        let again = asks.senses("kestrel", "threads", units, 7, BTreeMap::new());
        let (again, heard) = tokio::join!(again, answers(&mut asked, Ok(sensed(1)), gave_up));
        assert_eq!(again, Ok(sensed(1)), "asked again, it is answered");
        assert!(
            heard < Duration::from_secs(1),
            "one waited on that long holds the next back no longer: {heard:?}"
        );
    }

    // The same rulings: home's end chooses what it answers, and the
    // node's asker reads it as what its room senses.
    #[tokio::test]
    async fn only_an_answer_of_what_a_room_senses_within_its_bounds_is_taken() {
        let asks = Asks::default();
        let there: There = Arc::new(|_: &str, words: &[String]| words.to_vec());
        let (mut asked, _reaching) = asks.reach("kestrel", there);
        let refused: Reply =
            Err("kestrel senses nothing for skiff: its node refused it".to_owned());
        let shut_over = Response::RoomSensed {
            lines: Vec::new(),
            count: 9,
            shut: vec!["threads/harbour/rooms/2".to_owned(); 1025],
        };
        let shut_most = Response::RoomSensed {
            lines: Vec::new(),
            count: 9,
            shut: vec!["threads/harbour/rooms/2".to_owned(); 1024],
        };
        let amiss = "kestrel answered what a room senses as none of it is answered";
        let over = "kestrel answered more of what a room senses than an answer holds";
        // Each of a source of its own, so none waits on another's end.
        let answers_heard = [
            ("threads", Ok(sensed(1024)), Ok(sensed(1024))),
            ("changes", refused.clone(), refused),
            ("sourcea", Ok(Response::Carrying), Err(amiss.to_owned())),
            ("sourceb", Ok(sensed(1025)), Err(over.to_owned())),
            ("sourcec", Ok(shut_over), Err(over.to_owned())),
            ("sourced", Ok(shut_most.clone()), Ok(shut_most)),
        ];
        let began = tokio::time::Instant::now();
        for (source, said, heard) in answers_heard {
            let asking = asks.senses("kestrel", source, Vec::new(), 0, BTreeMap::new());
            let (answered, _) = tokio::join!(asking, answers(&mut asked, said, began));
            assert_eq!(answered, heard, "{source}");
        }
    }

    // Our councils' rounds on home's half and on this one (000019,
    // 000023, 000025), 6 December 2026: a home that refuses at once,
    // as every node does until one answers, or that answers at once
    // what moves nothing on, would be asked again at once and without
    // end; and what moved is the node's to read, by the count it
    // asked after and the units it asked of, not that end's to say.
    #[tokio::test(start_paused = true)]
    async fn a_source_is_asked_again_no_sooner_than_a_minute_after_unless_its_answer_moved() {
        let asks = Asks::default();
        let there: There = Arc::new(|_: &str, words: &[String]| words.to_vec());
        let (mut asked, _reaching) = asks.reach("kestrel", there);
        let unit = "threads/harbour/rooms/1";
        let ask = |source: &'static str, after: u64| {
            asks.senses(
                "kestrel",
                source,
                vec![unit.to_owned()],
                after,
                BTreeMap::new(),
            )
        };
        let refused: Reply =
            Err("kestrel senses nothing for skiff: its node refused it".to_owned());
        let minute = Duration::from_secs(60)..Duration::from_secs(61);
        let at_once = Duration::ZERO..Duration::from_secs(1);
        let soon = Duration::from_secs(1)..Duration::from_secs(2);
        let began = tokio::time::Instant::now();
        let (first, _) = tokio::join!(
            ask("threads", 9),
            answers(&mut asked, refused.clone(), began)
        );
        assert_eq!(first, refused, "the node is told what kestrel refused");
        let (_, other) = tokio::join!(
            ask("changes", 9),
            answers(&mut asked, refused.clone(), began)
        );
        assert!(
            at_once.contains(&other),
            "another source is asked at once: {other:?}"
        );
        // The count each next ask of the source is after, what kestrel
        // answers it at once, and how soon after the one before it
        // it is heard, that one having been answered as said last.
        let asks_after = [
            (9, Ok(sensed(1)), &minute, "refused"),
            (7, Ok(sensed(1)), &minute, "a line and no count past"),
            (9, Ok(shutting(unit)), &soon, "a count past"),
            (
                9,
                Ok(shutting("threads/harbour/rooms/2")),
                &soon,
                "a unit asked of shut",
            ),
            (12, Ok(sensed(1)), &minute, "a unit not asked of shut"),
            (
                0,
                Ok(sensed(1025)),
                &minute,
                "a count behind the one asked after",
            ),
            (
                9,
                Ok(Response::Carrying),
                &minute,
                "a count past in more than is taken",
            ),
            (9, refused.clone(), &minute, "what answers no such ask"),
        ];
        let mut since = began;
        for (after, said, wait, before) in asks_after {
            let (_, heard) = tokio::join!(ask("threads", after), answers(&mut asked, said, since));
            assert!(
                wait.contains(&heard),
                "one answered {before} is followed {wait:?} after it was sent: {heard:?}"
            );
            since = tokio::time::Instant::now();
        }
        // One that never left, no link reaching its machine, is
        // followed as soon as one that moved: its link may be back.
        let unreached = Err("no link reaches tern now".to_owned());
        let none = asks
            .senses("tern", "threads", Vec::new(), 0, BTreeMap::new())
            .await;
        let again = asks
            .senses("tern", "threads", Vec::new(), 0, BTreeMap::new())
            .await;
        assert_eq!(
            (&none, &again),
            (&unreached, &unreached),
            "no link reaches tern"
        );
        assert!(
            soon.contains(&since.elapsed()),
            "one that never left is followed a second after: {:?}",
            since.elapsed()
        );
        // A mark is let go as its time comes, whatever is asked then.
        tokio::time::sleep(Duration::from_secs(61)).await;
        let _ = asks
            .senses("tern", "changes", Vec::new(), 0, BTreeMap::new())
            .await;
        assert_eq!(
            asks.lock().sensed.len(),
            1,
            "only the last asked of is marked"
        );
    }

    // Our council's rounds on this half (000023, 000025), 6 December
    // 2026: counted only as its answer came, an ask kestrel still held
    // or one whose asker had gone held none back, so as many went a
    // minute as askers asked, and two trading places against a home
    // that lets the earlier go asked without end. So each counts from
    // its sending, whatever becomes of it.
    #[tokio::test(start_paused = true)]
    async fn however_many_ask_and_whatever_becomes_of_each_a_source_is_asked_once_a_minute() {
        let asks = Asks::default();
        let there: There = Arc::new(|_: &str, words: &[String]| words.to_vec());
        let (mut asked, _reaching) = asks.reach("kestrel", there);
        let ask = || asks.senses("kestrel", "threads", Vec::new(), 0, BTreeMap::new());
        let refused: Reply =
            Err("kestrel senses nothing for skiff: its node refused it".to_owned());
        let minute = Duration::from_secs(60)..Duration::from_secs(61);
        // Three ask at once, and kestrel refuses each as it hears it.
        let began = tokio::time::Instant::now();
        let three = async { tokio::join!(ask(), ask(), ask()) };
        let thrice = async {
            let mut heard = Vec::new();
            for _ in 0..3 {
                heard.push(answers(&mut asked, refused.clone(), began).await.as_secs());
            }
            heard
        };
        let (_, heard) = tokio::join!(three, thrice);
        assert_eq!(
            heard,
            [0, 60, 120],
            "three refused at once are heard a minute apart"
        );
        // Kestrel holds the next, and its asker goes while it does.
        tokio::time::sleep(Duration::from_secs(61)).await;
        let mut gone = Box::pin(ask());
        let held = asked_by(&mut asked, &mut gone).await;
        let sent = tokio::time::Instant::now();
        drop(gone);
        let (_, heard) = tokio::join!(ask(), answers(&mut asked, refused.clone(), sent));
        assert!(
            minute.contains(&heard),
            "one whose asker went holds the next back as any: {heard:?}"
        );
        drop(held);
        // One its link dropped unanswered was sent all the same, and
        // holds the next back as any.
        tokio::time::sleep(Duration::from_secs(61)).await;
        let mut cut = std::pin::pin!(ask());
        drop(asked_by(&mut asked, &mut cut).await);
        let sent = tokio::time::Instant::now();
        let dropped = Err("the link to kestrel dropped before it answered".to_owned());
        assert_eq!(cut.await, dropped, "its asker is told its link dropped");
        let (_, heard) = tokio::join!(ask(), answers(&mut asked, refused.clone(), sent));
        assert!(
            minute.contains(&heard),
            "one its link dropped unanswered holds the next back as any: {heard:?}"
        );
        // One held past the minute holds the next back no time; that
        // next, held still as the first is answered with what moved,
        // holds a third its whole minute.
        tokio::time::sleep(Duration::from_secs(61)).await;
        let mut first = std::pin::pin!(ask());
        let kept = asked_by(&mut asked, &mut first).await;
        tokio::time::sleep(Duration::from_secs(61)).await;
        let sent = tokio::time::Instant::now();
        let mut second = std::pin::pin!(ask());
        let later = asked_by(&mut asked, &mut second).await;
        assert!(
            sent.elapsed() < Duration::from_secs(1),
            "one held past the minute holds the next back no time: {:?}",
            sent.elapsed()
        );
        tokio::time::sleep(Duration::from_secs(10)).await;
        // Its asker waits on it.
        let _ = kept.answer.send(Ok(sensed(1)));
        assert_eq!(first.await, Ok(sensed(1)), "the first is answered");
        let (third, heard) = tokio::join!(ask(), answers(&mut asked, refused.clone(), sent));
        assert!(
            minute.contains(&heard),
            "the third waits a minute from the second's sending, held as it is: {heard:?}"
        );
        assert_eq!(third, refused, "and is told what kestrel refused");
        drop(later);
    }

    // Our council's fourth round on this half (000027), 6 December
    // 2026: each ask the tests answered was answered as it was heard,
    // so a pace counted from an ask's answer read as one counted from
    // its going. An honest home answers late: it holds an ask until
    // something moves.
    #[tokio::test(start_paused = true)]
    async fn the_next_ask_of_a_source_counts_from_when_the_one_before_went_not_its_answer() {
        let asks = Asks::default();
        let there: There = Arc::new(|_: &str, words: &[String]| words.to_vec());
        let (mut asked, _reaching) = asks.reach("kestrel", there);
        let ask = || asks.senses("kestrel", "threads", Vec::new(), 0, BTreeMap::new());
        let refused: Reply =
            Err("kestrel senses nothing for skiff: its node refused it".to_owned());
        let (secs, millis) = (Duration::from_secs, Duration::from_millis);
        // How long kestrel holds each ask, what it answers then, and
        // how soon after that answer it hears the next.
        let held_said_next = [
            (
                secs(30),
                refused.clone(),
                secs(30)..secs(31),
                "refused half a minute on",
            ),
            (
                secs(30),
                Ok(sensed(1)),
                secs(0)..secs(1),
                "moved after its second",
            ),
            (
                secs(90),
                refused.clone(),
                secs(0)..secs(1),
                "unmoved after its minute",
            ),
            (
                millis(500),
                Ok(sensed(1)),
                millis(500)..millis(600),
                "moved within its second",
            ),
        ];
        let mut asking = Box::pin(ask());
        let mut kept = asked_by(&mut asked, &mut asking).await;
        for (held, said, next, answered) in held_said_next {
            tokio::time::sleep(held).await;
            // Its asker waits on it.
            let _ = kept.answer.send(said.clone());
            assert_eq!(asking.await, said, "the asker hears what kestrel said");
            let since = tokio::time::Instant::now();
            asking = Box::pin(ask());
            kept = asked_by(&mut asked, &mut asking).await;
            let waited = since.elapsed();
            assert!(
                next.contains(&waited),
                "one {answered} is followed {next:?} after its answer: {waited:?}"
            );
        }
    }

    /// A run to ask of a machine.
    fn a_run() -> Run {
        serde_json::from_str(r#"{"work": {}, "command": ["true"]}"#).expect("a run")
    }

    /// What a run asked of kestrel is answered while it is kept as a
    /// machine whose node knows none.
    fn kestrel_held() -> Result<(), String> {
        Err(
            "kestrel's node was too old to run a command when last asked; none is sent \
             it for ten minutes after that, unless a link this node keeps to it says a \
             different hello first, and its node started on a newer build mends it"
                .to_owned(),
        )
    }

    // KP0L6A's e51bd9a7, 6 December 2026: a machine whose node knows
    // no run was sent one each minute for a day. What its node
    // answered is kept ten minutes, or until a link says another
    // hello, which a newer build's end may.
    #[tokio::test(start_paused = true)]
    async fn a_machine_kept_as_knowing_no_run_is_sent_one_after_ten_minutes_or_another_hello() {
        let asks = Asks::default();
        let unreached = Err("no link reaches kestrel now".to_owned());
        assert_eq!(
            asks.run("kestrel", a_run()).await.map(drop),
            unreached,
            "a machine never kept so is asked"
        );
        assert!(asks.runless("kestrel", "a hello"), "kept first, it is news");
        assert_eq!(asks.run("kestrel", a_run()).await.map(drop), kestrel_held());
        // A run that crossed before the first was answered may answer
        // late: one kept already stays as it was kept, whatever hello
        // is told with it.
        tokio::time::advance(Duration::from_secs(300)).await;
        assert!(
            !asks.runless("kestrel", "a later hello"),
            "kept already, it is no news"
        );
        asks.says("kestrel", "a hello");
        assert_eq!(
            asks.run("kestrel", a_run()).await.map(drop),
            kestrel_held(),
            "the hello it was kept under lets nothing go"
        );
        assert_eq!(
            asks.run("osprey", a_run()).await.map(drop),
            Err("no link reaches osprey now".to_owned()),
            "another machine is asked as ever"
        );
        tokio::time::advance(Duration::from_secs(299)).await;
        assert_eq!(
            asks.run("kestrel", a_run()).await.map(drop),
            kestrel_held(),
            "none is sent within ten minutes of the first"
        );
        tokio::time::advance(Duration::from_secs(1)).await;
        assert_eq!(
            asks.run("kestrel", a_run()).await.map(drop),
            unreached,
            "ten minutes after, it is asked again"
        );
        assert!(
            !asks.runless("kestrel", "a hello"),
            "answering so again, it is kept anew and is no news"
        );
        assert_eq!(asks.run("kestrel", a_run()).await.map(drop), kestrel_held());
        asks.says("kestrel", "another hello");
        assert_eq!(
            asks.run("kestrel", a_run()).await.map(drop),
            unreached,
            "a link that says another hello is asked at once"
        );
    }

    // A machine asked each minute answers so again as each wait ends,
    // and is said once. One that went as long again as its wait
    // without answering so is let go, so what it answers after is
    // news and is kept its own ten minutes.
    #[tokio::test(start_paused = true)]
    async fn a_machine_that_knows_no_run_is_news_again_once_it_went_a_wait_more_unkept() {
        let asks = Asks::default();
        assert!(asks.runless("kestrel", "a hello"), "kept first, it is news");
        tokio::time::advance(Duration::from_secs(1199)).await;
        assert!(
            !asks.runless("kestrel", "a later hello"),
            "kept again within as long as its wait after it, it is no news"
        );
        // Kept again, it is kept under the hello told with it then.
        asks.says("kestrel", "a later hello");
        assert_eq!(
            asks.run("kestrel", a_run()).await.map(drop),
            kestrel_held(),
            "and it is sent none for ten minutes more"
        );
        tokio::time::advance(Duration::from_secs(1200)).await;
        assert!(
            asks.runless("kestrel", "a hello"),
            "kept after going a wait more unkept, it is news again"
        );
        tokio::time::advance(Duration::from_secs(599)).await;
        assert_eq!(
            asks.run("kestrel", a_run()).await.map(drop),
            kestrel_held(),
            "and it is sent none within its own ten minutes"
        );
    }

    // Our council on the head that first read the word (000028): a
    // machine that keeps copies was chosen by its link's word and
    // asked by its name, so a link that took the name since, saying
    // no word, answered as the copy. The word is its link's: it is
    // read and the ask put in one step, of the link that says it.
    #[tokio::test]
    async fn a_copy_is_asked_of_the_link_that_says_the_word_and_of_no_link_that_took_its_name() {
        const NONE: &str = "no link that alone says its machine keeps copies of the quests \
                            shared with it reaches tern now";
        let asks = Asks::default();
        let there: There = Arc::new(|_: &str, words: &[String]| words.to_vec());
        let asked = (
            "QEST-20261115-HARBOR",
            Some("open"),
            "the worker's session in h-1",
        );
        let within = Duration::from_secs(5);
        let copy = || asks.hypha_of_copy(("tern", "osprey"), asked, within);
        let (mut said, going) = asks.reach_said("tern", there.clone(), true);
        assert_eq!(asks.keepers("osprey"), ["tern"]);
        assert!(asks.keepers("tern").is_empty(), "but the machine left out");

        // A link takes tern's name and says no word: none keeps
        // copies now, and neither link is asked.
        let (mut plain, taking) = asks.reach("tern", there.clone());
        assert!(
            asks.keepers("osprey").is_empty(),
            "the word went with its link"
        );
        let unsent = copy().await.expect_err("it is asked of no link");
        assert_eq!((unsent.why.as_str(), unsent.sent), (NONE, false));
        assert!(
            said.try_recv().is_err(),
            "the link that said it is asked nothing"
        );
        assert!(plain.try_recv().is_err(), "nor the one that took its name");
        // The older link's going takes nothing of the newer's.
        drop(going);
        assert_eq!(asks.reached(), ["tern"]);
        drop(taking);
        assert!(asks.reached().is_empty(), "and its own going takes its own");

        // A link that says the word for itself is asked, and an ask
        // it drops is asked of no link that reaches tern by then.
        let (mut said, going) = asks.reach_said("tern", there.clone(), true);
        let mut copied = std::pin::pin!(copy());
        let ask = tokio::select! {
            biased;
            ask = said.recv() => ask.expect("tern's link is asked"),
            answered = &mut copied => panic!("tern was asked nothing: {answered:?}"),
        };
        let open = matches!(&ask.asked, Asked::Hypha { document, .. } if document.as_deref() == Some("open"));
        assert!(open, "for the quest's open view");
        let (mut later, _taking) = asks.reach_said("tern", there.clone(), true);
        drop((ask, said, going));
        let unsent = copied.await.expect_err("the link dropped it");
        assert_eq!(unsent.why, "the link to tern dropped before it answered");
        assert!(
            later.try_recv().is_err(),
            "and no other link is asked it again"
        );

        // A second machine that says the word leaves none asked, but
        // where it is the machine left out.
        let (mut wren, _reaching) = asks.reach_said("wren", there.clone(), true);
        assert_eq!(asks.keepers("osprey"), ["tern", "wren"]);
        let unsent = copy().await.expect_err("nothing says which was meant");
        assert_eq!(unsent.why, NONE);
        assert!(later.try_recv().is_err() && wren.try_recv().is_err());
        let mut copied = std::pin::pin!(asks.hypha_of_copy(("tern", "wren"), asked, within));
        tokio::select! {
            biased;
            ask = later.recv() => drop(ask.expect("tern's link is asked")),
            answered = &mut copied => panic!("tern was asked nothing: {answered:?}"),
        }
    }
}
