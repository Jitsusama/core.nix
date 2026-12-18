//! A secret an agents' machine's session asks for, run at home.
//!
//! A session on an agents' machine can't reach the person's own login,
//! which holds the secrets, so it says what it wants as a standing want of
//! kind [`KIND`] in its presence's `wanting`, its whole ask as the want's
//! `asked`. A node given a command for these (`--secret-asks-with`) sees
//! that want in the presence its link carries and runs the command once for
//! it: the ask byte for byte on its standard input, the machine, the
//! session and its quest named after the command's own words. The
//! command shows the person the ask and waits for their yes, so this node
//! judges nothing of what is asked. The first line it prints goes back to
//! the session as the answer to its want, from the machine. A want the
//! session lowers first ends the command's process group with SIGTERM,
//! which takes the ask back, and SIGKILL follows what doesn't end.
//!
//! Long because its tests, more than half of it, run a real command and
//! a node's own asks through each way an ask is run, moved and ended.
//!
//! Only a session on another machine is asked for, since a session here
//! asks the person itself, and only one whose machine is in reach, since
//! its answer couldn't be carried to it otherwise. A stub another node
//! relayed is no session to an ask: it says no time, and a presence
//! saying none is listed among no machine's sessions
//! ([`crate::mesh::session`]), so nothing is asked for one, it lowers
//! nothing and it says nothing of where its session is. The node whose
//! link carries the session's own presence is the one to ask. A session
//! of this machine's own is here, whatever its presence says relayed
//! it. A run goes on while its session is
//! out of reach or parked where it asked from, since its want is lowered
//! only by the session's own word: a presence saying it no longer
//! stands, or the session's end. Each want is run once for the node's
//! life under each address and machine its session asks from, however
//! often its presence is said again, but for one taken back with its
//! machine, below: a want is named by when it began, so a session asking
//! again asks with a new one. That record grows by one key a want and
//! empties when the node starts again. An agents' machine names its own
//! sessions and wants, so the asks before the person at once are bounded
//! ([`EACH_SESSION`], [`EACH_MACHINE`]): a want past either isn't put,
//! and its session is answered so ([`Asking::refused`]).
//!
//! A session is known by its id, which it keeps where it is carried,
//! whatever address it lands under, and a node holds one presence of a
//! session, so it sees it on one machine at a time. A run whose
//! session a carry took to another machine, by what this node or the
//! node of the machine it left told of that carry, has been left, and
//! is taken back as a lowered one is ([`Asked::stops`]), though no link reach
//! the machine it asked from to say the session went, as when that machine
//! was let go: its answer goes only where it was asked from, so the
//! want is asked for from where its session is now, and the person is
//! left with one ask for it, not two. While the machine it left is only
//! out of reach, the node still holds its presence there, so nothing of
//! this is seen until that goes.
//!
//! What the sessions say is judged on the node's one thread, from
//! memory, in the order they said it. Whether a session said no more
//! has ended with a machine a link reaches is said by files, so those
//! are read apart from that thread, and only while an ask runs whose
//! session is said no more ([`Asking::unsettled`]); what they say is
//! judged against the newest word of the sessions, and only of a
//! session already said no more when the read began
//! ([`Asking::reached`]). The node's book is read with them: a machine
//! it made, has said left since the run began, and its book shows let
//! go is dialled by this node no more, so a run whose session is said
//! no more is taken back with it, though no link reach it to say so,
//! and forgotten, so a session heard wanting from that name again, as
//! one whose release failed may be, is asked for anew.
//!
//! A run is judged and answered by its session's id and machine, never
//! its address alone. Any machine can say a session of some id, so one
//! said elsewhere has moved there only where the newest carry of it
//! took it there, as this node told of it or the node of the machine
//! it asked from did ([`Asking::told`]); said there by no carry, the
//! ask it made stands until its own machine says it ended. A session is
//! heard by its address on its machine ([`place`]), so one going by
//! that address elsewhere lowers nothing, and an answer is kept from
//! another session come to go by the address where it asked from
//! ([`anothers`]).

use std::collections::{BTreeMap, HashMap, HashSet};
use std::process::Stdio;
use std::sync::{Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use rustix::process::{Pid, Signal};
use serde_json::{Value, json};
use tokio::io::{AsyncBufReadExt, AsyncReadExt, AsyncWriteExt};
use tokio::sync::{oneshot, watch};
use tokio::time::Instant;

use crate::record::{Session, State};

/// The kind of want a secret ask is, as the harness says it.
pub(super) const KIND: &str = "secret-ask";

/// The most an ask, or the line answering it, may hold: the command
/// refuses a longer ask, and its answer carries its output cut to less.
const LONGEST: usize = 64 * 1024;

/// How long a command told to end, or done answering, has before what is
/// left of its process group is killed.
const GRACE: Duration = Duration::from_secs(5);

/// The longest a command may take to answer: past the ask's own bound,
/// ten minutes and what it asks for, after which the session lowers its
/// want and the command's own bound has long ended it.
const LONGEST_WAIT: Duration = Duration::from_secs(60 * 60);

/// How long an answer the machine it is for can't be given is kept, to
/// be steered again as the sessions are judged ([`awaited`]).
pub(super) const ANSWER_KEPT: Duration = Duration::from_secs(60 * 60);

/// The most asks one session, by its address on its machine, has
/// before the person at once.
const EACH_SESSION: usize = 1;

/// The most asks one machine's sessions have before the person at once.
const EACH_MACHINE: usize = 4;

/// How many refusals are said for a machine, in the log and to their
/// sessions, within [`REFUSALS_WITHIN`].
pub(super) const REFUSALS_EACH: usize = 4;

/// The time [`REFUSALS_EACH`] is counted over.
const REFUSALS_WITHIN: Duration = Duration::from_secs(60);

/// One secret a session on another machine asks for.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Ask {
    /// The session's id, which it keeps wherever it is carried.
    pub session: String,
    /// The session's address.
    pub address: String,
    /// The machine it runs on, as this node knows it.
    pub machine: String,
    /// Its want's id, as the harness names it: `secret-ask@<since>`.
    pub want: String,
    /// The ask, as its want's `asked` says it.
    pub asked: String,
    /// The quest it works on and that quest's title, where it says both.
    pub quest: Option<(String, String)>,
}

impl Ask {
    /// What names this ask among every other: its session and its want.
    fn key(&self) -> String {
        let address = self.address.to_ascii_uppercase();
        format!("{address} {} {}", self.machine, self.want)
    }
}

/// What the sessions say of secret asks: each standing, and the sessions
/// whose word on their wants is heard now, so an ask of theirs that no
/// longer stands was lowered.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(super) struct Asked {
    /// Every secret ask standing from a session in reach.
    pub asks: Vec<Ask>,
    /// The sessions whose presence now says every want they hold,
    /// running in reach or ended unparked, each by its address, in
    /// capitals, and its machine ([`place`]).
    pub heard: HashSet<(String, String)>,
    /// Every session said at all by its own machine, each by its
    /// address, in capitals, and that machine.
    pub present: HashSet<(String, String)>,
    /// The machine the one presence held of each session is on, by its
    /// id where it says one, whatever it says of its state: this
    /// machine among them.
    pub on: HashMap<String, String>,
    /// The machines a link reaches now: none in what [`asked`] says,
    /// until they are read for it ([`Asking::reached`]). A link carries
    /// no session of another machine once it has ended, so one of these
    /// no longer saying a session at all says it ended.
    pub linked: HashSet<String>,
    /// The machines this node made and its book shows let go, each by
    /// when the node said it left, read as `linked` is. The node dials
    /// none of them again, so a session there when it left, and said
    /// no more, is taken as ended with it.
    pub gone: HashMap<String, jiff::Timestamp>,
    /// The machine this is seen from.
    pub here: String,
}

/// The newest carry each machine's node told of, of each session: by
/// that machine, then by the session's id.
type Carried = HashMap<String, HashMap<String, Took>>;

/// A carry, as a node told of it.
struct Took {
    /// The machine it took its session from, and the one it took it to.
    between: (String, String),
    /// When it was ordered, by the clock of the machine it left.
    at: Option<jiff::Timestamp>,
    /// Whether its session left on it, refusing nothing.
    left: bool,
}

impl Took {
    /// The session `carry` names, and what it says of taking it.
    fn of(carry: &Value) -> Option<(String, Self)> {
        let said = |name: &str| carry.get(name).and_then(Value::as_str);
        let between = (said("from")?.to_owned(), said("to")?.to_owned());
        let took = Self {
            between,
            at: said("at").and_then(|at| at.parse().ok()),
            left: carry.get("left") == Some(&Value::Bool(true)) && carry.get("refused").is_none(),
        };
        Some((said("session")?.to_owned(), took))
    }

    /// Whether it took `ran`'s session from where it asked to `to`:
    /// one its session left on, ordered no earlier than its want was
    /// raised, since an older one took it there before it came to ask
    /// from that machine. Both times are by that machine's clock.
    fn took(&self, ran: &Ran, to: &str) -> bool {
        let since = ran.since.zip(self.at);
        let (from, onto) = &self.between;
        self.left
            && *from == ran.machine
            && onto == to
            && since.is_some_and(|(since, at)| since <= at)
    }
}

impl Asked {
    /// Why `ran`, standing no more, stops, if it does. `read_since`
    /// says whether the machines were read since its session was said
    /// no more, and only then do they say it ended. One begun after its
    /// machine was said to have left is of an agents' machine alive, as one
    /// whose release failed is, so it isn't stopped for that.
    ///
    /// A session said on another machine has moved there only where
    /// `carried` says the newest carry of it took it there from where
    /// it asked ([`Took::took`]), as this node told of it or the node
    /// of the machine it asked from did: any machine can say a session
    /// of its id, which moves nothing, and tell of a carry to itself.
    fn stops(&self, ran: &Ran, read_since: bool, carried: &Carried) -> Option<Stopped> {
        if let Some(now) = self.left_for(&ran.session, &ran.machine) {
            let took = |teller: &String| {
                let told = carried.get(teller).and_then(|told| told.get(&ran.session));
                told.is_some_and(|carry| carry.took(ran, now))
            };
            if took(&self.here) || took(&ran.machine) {
                return Some(Stopped::Moved(now.clone()));
            }
        }
        if self.heard.contains(&ran.place()) {
            return Some(Stopped::Lowered);
        }
        if !read_since {
            return None;
        }
        if self.linked.contains(&ran.machine) {
            return Some(Stopped::Lowered);
        }
        let left = self.gone.get(&ran.machine)?;
        (ran.began <= *left).then_some(Stopped::LetGo)
    }

    /// Where the session `session` is said to be now, if not on
    /// `machine`, as one carried from there is.
    fn left_for(&self, session: &str, machine: &str) -> Option<&String> {
        self.on.get(session).filter(|on| *on != machine)
    }
}

/// Why a run was told to stop before it answered.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum Stopped {
    /// Its session lowered its want, or ended.
    Lowered,
    /// Its session's presence is on another machine, the one named.
    Moved(String),
    /// The machine it asked from was let go since it began.
    LetGo,
}

/// What a session is heard and said by: its address, in capitals, and
/// its machine, since another may go by the address elsewhere.
fn place(session: &Session) -> (String, String) {
    (
        session.address.to_ascii_uppercase(),
        session.machine.clone(),
    )
}

/// Whether another session than the one that raised `ask` goes by its
/// address on its machine now, as `sessions` say, and the one that
/// asked doesn't: an answer is for the session that asked. One saying
/// no id is taken for no other.
pub(super) fn anothers(sessions: &[Session], ask: &Ask) -> bool {
    let there = |session: &&Session| {
        session.machine == ask.machine && session.address.eq_ignore_ascii_case(&ask.address)
    };
    let known = |session: &Session| !session.id.is_empty() && !ask.session.is_empty();
    let mut there = sessions.iter().filter(there).peekable();
    there.peek().is_some() && there.all(|session| known(session) && session.id != ask.session)
}

/// Whether the session that raised `ask` still stands where it asked
/// from, by what `sessions` say, so an answer its machine couldn't be
/// given is worth keeping for it: out of reach or parked there, when
/// it says nothing of its wants, or running there and wanting it
/// still. One ended, said elsewhere or wanting it no more has no use
/// for the answer.
pub(super) fn awaited(sessions: &[Session], ask: &Ask) -> bool {
    let asker = |session: &&Session| {
        let known = !session.id.is_empty() && !ask.session.is_empty();
        session.machine == ask.machine
            && session.address.eq_ignore_ascii_case(&ask.address)
            && (!known || session.id == ask.session)
    };
    sessions.iter().filter(asker).any(|session| {
        let parked = session.presence["state"].as_str() == Some("parked");
        let wants = session.presence["wanting"].as_array().into_iter().flatten();
        match session.state {
            State::Busy | State::Idle => wants
                .filter(|want| want["kind"].as_str() == Some(KIND))
                .any(|want| want["id"].as_str() == Some(&ask.want)),
            State::Ended => parked,
            State::Unreachable => true,
        }
    })
}

/// Whether the session that raised `ask` runs now, on any machine, as
/// `sessions` say.
pub(super) fn runs_somewhere(sessions: &[Session], ask: &Ask) -> bool {
    let running = |session: &&Session| matches!(session.state, State::Busy | State::Idle);
    let mut running = sessions.iter().filter(running);
    !ask.session.is_empty() && running.any(|session| session.id == ask.session)
}

/// Whether the session that raised `ask` left the machine it asked
/// from on a carry and runs nowhere since, so an answer steered there
/// now would wait in an inbox its session never reads, or find none:
/// a carry takes no inbox along. `told` is the carries this node told
/// of and those the node of that machine did, each the newest first:
/// the two believed of where a session has moved ([`Asked::stops`]).
/// The newest of that session either tells of says so, each by
/// itself, where its session left on it from that machine, refusing
/// nothing, and it was ordered no earlier than the want was raised.
/// The want is timed by its machine's clock and so is a carry that
/// machine's node tells of, but one this node asked for is timed by
/// this node's as its answer came, so a machine whose clock runs
/// ahead of this node's by more than that took is held nothing for.
/// One only ordered says nothing, since its session runs there still
/// and waits on its answer; nor does any once `sessions` say the
/// session runs, there again or where it landed.
pub(super) fn gone_on_a_carry(told: [&[Value]; 2], sessions: &[Session], ask: &Ask) -> bool {
    let since = ask.want.rsplit_once('@');
    let since = since.and_then(|(_, at)| at.parse::<jiff::Timestamp>().ok());
    let left = |told: &[Value]| {
        let carries = told.iter().filter_map(Took::of);
        let mut its = carries.filter(|(session, _)| *session == ask.session);
        its.next().is_some_and(|(_, carry)| {
            let since = since.zip(carry.at);
            carry.left
                && carry.between.0 == ask.machine
                && since.is_some_and(|(since, at)| since <= at)
        })
    };
    !ask.session.is_empty() && !runs_somewhere(sessions, ask) && told.into_iter().any(left)
}

/// Whether a steer that failed saying `error` wrote nothing and may yet
/// be taken, so its answer may be steered again: no link reached its
/// machine, or its inbox there refused the write. One that went to a
/// link and had no answer may be in its inbox already, and one refused
/// in other words would be refused the same again, so neither is; nor
/// is any failure whose words this doesn't know.
pub(super) fn unwritten(error: &str) -> bool {
    let unlinked = error.starts_with("no link reaches ")
        || (error.starts_with("the link to ") && error.ends_with(" has just dropped"));
    unlinked
        || error.contains(" is out of reach, so ")
        || error.starts_with("its inbox refused it: ")
}

/// What `sessions` on machines other than `here` say of secret asks: a
/// standing want of [`KIND`] with its ask, from a session running in
/// reach. Each is a session by its machine's own presence: a stub
/// another node relayed is read as none, so none comes here. A word that
/// could be read as one of the command's own flags is never passed to
/// it: an ask from an agents' machine or address so named is left, and a
/// quest so named isn't said. So is one from a session going by its id
/// alone, as a link keeps one without each name another session holds: no
/// steer takes an id, so its answer would reach nobody.
pub(super) fn asked(sessions: &[Session], here: &str) -> Asked {
    let mut said = Asked {
        here: here.to_owned(),
        ..Asked::default()
    };
    for session in sessions {
        said.present.insert(place(session));
        if !session.id.is_empty() {
            said.on.insert(session.id.clone(), session.machine.clone());
        }
    }
    for session in sessions.iter().filter(|session| session.machine != here) {
        let running = matches!(session.state, State::Busy | State::Idle);
        let parked = session.presence["state"].as_str() == Some("parked");
        if running || (session.state == State::Ended && !parked) {
            said.heard.insert(place(session));
        }
        if !running
            || session.address == session.id
            || [&session.address, &session.machine]
                .iter()
                .any(|word| flag(word))
        {
            continue;
        }
        let title = session.presence["questInfo"]["title"].as_str();
        let quest = session
            .quest
            .clone()
            .zip(title.map(str::to_owned))
            .filter(|(quest, title)| !flag(quest) && !flag(title));
        let wanting = session.presence["wanting"].as_array().into_iter().flatten();
        for want in wanting.filter(|want| want["kind"].as_str() == Some(KIND)) {
            let (Some(id), Some(asked)) = (want["id"].as_str(), want["asked"].as_str()) else {
                continue;
            };
            if asked.is_empty() || !id.starts_with(&format!("{KIND}@")) {
                continue;
            }
            said.asks.push(Ask {
                session: session.id.clone(),
                address: session.address.clone(),
                machine: session.machine.clone(),
                want: id.to_owned(),
                asked: asked.to_owned(),
                quest: quest.clone(),
            });
        }
    }
    said
}

/// Whether `word` would be read as a flag were it passed as a word.
fn flag(word: &str) -> bool {
    word.starts_with('-')
}

/// The answer a session is steered with for its want `want`, from the
/// machine, carrying `line` as the person's own words would be.
pub(super) fn answer(want: &str, line: &str) -> Value {
    json!({"act": "answer", "want": want, "other": line, "from": "machine"})
}

/// The line a session is answered with when the command gave none, as
/// the command's own lines say how it ended.
pub(super) fn unasked(why: &str) -> String {
    json!({"state": "unasked", "why": why}).to_string()
}

/// An ask run, or running.
struct Ran {
    /// Its session's id.
    session: String,
    /// Its session's address, in capitals, as sessions are heard by.
    address: String,
    /// The machine it was asked from.
    machine: String,
    /// What stops it while it runs.
    stop: Option<oneshot::Sender<()>>,
    /// Whether its command may still be before the person: from when
    /// it is run until it has ended or been taken back.
    alive: bool,
    /// When it began.
    began: jiff::Timestamp,
    /// When its want was raised, as the want's id says.
    since: Option<jiff::Timestamp>,
    /// Why it was told to stop, where it was.
    why: Stopped,
    /// The word of the sessions that first said it no more, while they
    /// say it no more still.
    unsaid: Option<u64>,
}

impl Ran {
    /// What its session is heard and said by ([`place`]).
    fn place(&self) -> (String, String) {
        (self.address.clone(), self.machine.clone())
    }

    /// The run of `ask`, stopped by `stop` while it runs.
    fn of(ask: &Ask, stop: Option<oneshot::Sender<()>>) -> Self {
        Self {
            session: ask.session.clone(),
            address: ask.address.to_ascii_uppercase(),
            machine: ask.machine.clone(),
            alive: stop.is_some(),
            stop,
            began: jiff::Timestamp::now(),
            since: ask
                .want
                .rsplit_once('@')
                .and_then(|(_, at)| at.parse().ok()),
            why: Stopped::Lowered,
            unsaid: None,
        }
    }
}

/// The command run for each secret ask, and the asks it runs or ran.
pub(super) struct Asking {
    /// Its words, the program first, before what names each ask.
    command: Vec<String>,
    /// Each ask run, and what the sessions said last.
    runs: Mutex<Runs>,
    /// Whether the machines a link reaches are being read for the runs
    /// ([`Self::unsettled`]), and whether they were asked for again
    /// while they were.
    pub(super) looks: super::Reads,
    /// How many words of the sessions were judged, told to each answer
    /// kept for a machine that couldn't be given it ([`Self::judged`]).
    judged: watch::Sender<u64>,
}

/// Each ask run, by its key, and what the sessions said last, kept
/// together: the machines a link reaches are files, read apart from the
/// node's one thread, and what they say is judged against the newest
/// word of the sessions and the runs that word began, never an older
/// one.
#[derive(Default)]
struct Runs {
    kept: HashMap<String, Ran>,
    /// What the sessions said last, but for their asks, of which only
    /// the keys are kept, as `standing`.
    said: Asked,
    standing: HashSet<String>,
    /// How many words of the sessions were judged.
    word: u64,
    /// The word after which the machines in `said` were read.
    read_for: u64,
    /// The carries last read. One is told of before its start is
    /// asked, so one read before a session was said elsewhere says as
    /// much of it as one read since, and one that has since been told
    /// to have left is read while its session's ask is unsettled.
    carried: Carried,
    /// The asks refused and not yet said so, each with why.
    refused: Vec<(Ask, String)>,
    /// How many answers are kept for each machine that couldn't be
    /// given them.
    keeping: HashMap<String, usize>,
    /// The machines whose refusals first went unsaid, not yet said so.
    paced: Vec<String>,
    /// The refusals said for each machine of late.
    paces: HashMap<String, Pace>,
}

/// The refusals said for a machine within [`REFUSALS_WITHIN`] of the first:
/// when that one was said, how many were since, and whether the rest
/// were told of. An agents' machine names its sessions' wants, and each one
/// refused costs this node a line of its log and a steer, so no more
/// than [`REFUSALS_EACH`] are said for a machine in that time.
struct Pace {
    since: Instant,
    said: usize,
    rest: bool,
}

impl Pace {
    /// Whether one more refusal may be said for its machine at `now`,
    /// which counts it where it may.
    fn says(&mut self, now: Instant) -> bool {
        if now.duration_since(self.since) >= REFUSALS_WITHIN {
            *self = Self::begun(now);
        }
        let may = self.said < REFUSALS_EACH;
        self.said += usize::from(may);
        may
    }

    /// None said yet, the time counted from `now`.
    fn begun(now: Instant) -> Self {
        let (said, rest) = (0, false);
        Self {
            since: now,
            said,
            rest,
        }
    }
}

/// A place among the answers kept for a machine that couldn't be given
/// them ([`Asking::keeping`]), given back as this is dropped.
pub(super) struct Keeping<'a> {
    asking: &'a Asking,
    machine: String,
}

impl Drop for Keeping<'_> {
    fn drop(&mut self) {
        let mut runs = self.asking.runs();
        let kept = runs.keeping.get(&self.machine).copied().unwrap_or(1) - 1;
        if kept == 0 {
            runs.keeping.remove(&self.machine);
        } else {
            runs.keeping.insert(self.machine.clone(), kept);
        }
    }
}

/// What becomes of an ask past what may be before the person at once.
enum Past {
    /// It isn't put, and this says why.
    Refused(String),
    /// It waits for a run told to stop, which alone keeps it out.
    Waits,
}

/// What keeps `ask` from being put while the runs `kept` are before the
/// person, if anything does: its session has as many there as one may,
/// or its machine has. A run counts until its command has gone, since
/// the person has its prompt until then; where only runs told to stop
/// keep an ask out, it waits for them, as a want does that its session
/// raises in the word that lowers its last.
fn past_bound(kept: &HashMap<String, Ran>, ask: &Ask) -> Option<Past> {
    // Those standing, then those told to stop whose command lives yet.
    let counted = |of: &dyn Fn(&Ran) -> bool| {
        let alive = kept.values().filter(|ran| ran.alive && of(ran));
        let (standing, closing): (Vec<_>, Vec<_>) = alive.partition(|ran| ran.stop.is_some());
        (standing.len(), standing.len() + closing.len())
    };
    let place = (ask.address.to_ascii_uppercase(), ask.machine.clone());
    let (its_own, with_closing) = counted(&|ran| ran.place() == place);
    if its_own >= EACH_SESSION {
        let why = "its session has an ask before the person already";
        return Some(Past::Refused(why.to_owned()));
    }
    let (machines, all) = counted(&|ran| ran.machine == ask.machine);
    if machines >= EACH_MACHINE {
        let machine = ask.machine.escape_debug();
        let why = format!("{machine} has {EACH_MACHINE} asks before the person already");
        return Some(Past::Refused(why));
    }
    (with_closing >= EACH_SESSION || all >= EACH_MACHINE).then_some(Past::Waits)
}

impl Runs {
    /// Takes `asked` as what the sessions said last, the machines it
    /// names as reached read for this word, and marks each run whose
    /// session it says no more with the word that first did.
    fn heard(&mut self, asked: &Asked) {
        self.word += 1;
        self.read_for = self.word;
        self.standing = asked.asks.iter().map(Ask::key).collect();
        self.said = Asked {
            asks: Vec::new(),
            heard: asked.heard.clone(),
            present: asked.present.clone(),
            on: asked.on.clone(),
            linked: asked.linked.clone(),
            gone: asked.gone.clone(),
            here: asked.here.clone(),
        };
        let (word, said) = (self.word, &self.said);
        for ran in self.kept.values_mut() {
            let unsaid = !said.present.contains(&ran.place());
            ran.unsaid = unsaid.then(|| ran.unsaid.unwrap_or(word));
        }
    }

    /// Tells each ask still running that no longer stands where it was
    /// asked from, by what the sessions said last, to stop: one a
    /// session heard now no longer holds, one whose session is gone
    /// from a machine a link reaches, one whose session a carry took
    /// to another machine, and one whose machine was let go since it
    /// began.
    /// Only machines read since a session was said no more say it is
    /// gone: one reached before then may be reached no longer.
    fn stop_lowered(&mut self) {
        let (said, standing, read_for) = (&self.said, &self.standing, self.read_for);
        let carried = &self.carried;
        // Only those still running are judged.
        let running = self.kept.iter_mut().filter(|(_, ran)| ran.stop.is_some());
        for (_, ran) in running.filter(|(key, _)| !standing.contains(*key)) {
            let read_since = ran.unsaid.is_some_and(|since| since <= read_for);
            let Some(why) = said.stops(ran, read_since, carried) else {
                continue;
            };
            ran.why = why;
            if let Some(stop) = ran.stop.take() {
                // A run already ending has let go of what it heard.
                let _ = stop.send(());
            }
        }
    }
}

impl Asking {
    /// Runs `command` for each ask; none is run where it names nothing.
    pub(super) fn new(command: Vec<String>) -> Option<Self> {
        (!command.is_empty()).then(|| Self {
            command,
            runs: Mutex::default(),
            looks: super::Reads::default(),
            judged: watch::Sender::new(0),
        })
    }

    /// What tells of each word of the sessions judged after this, as an
    /// answer kept for its machine waits on.
    pub(super) fn judged(&self) -> watch::Receiver<u64> {
        self.judged.subscribe()
    }

    /// A place among the answers kept for `machine`, held until what
    /// is returned is dropped. No more are kept for a machine at once
    /// than it may have asks before the person ([`EACH_MACHINE`]): an
    /// agents' machine's sessions say their own wants, and each answer kept
    /// is steered again at every word of the sessions, so the count can't
    /// be the machine's to choose.
    ///
    /// # Errors
    ///
    /// When as many are kept for it already, saying so.
    pub(super) fn keeping(&self, machine: &str) -> Result<Keeping<'_>, String> {
        let mut runs = self.runs();
        let kept = runs.keeping.entry(machine.to_owned()).or_default();
        if *kept >= EACH_MACHINE {
            let machine = machine.escape_debug();
            return Err(format!(
                "{machine} has {EACH_MACHINE} answers kept for it already"
            ));
        }
        *kept += 1;
        Ok(Keeping {
            asking: self,
            machine: machine.to_owned(),
        })
    }

    /// The asks run and what the sessions said last.
    fn runs(&self) -> MutexGuard<'_, Runs> {
        self.runs.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// The asks in `asked` not run before, each with what tells it to
    /// stop, and the asks still running that no longer stand where they
    /// were asked from told to stop ([`Runs::stop_lowered`]). `asked` is
    /// kept as what the sessions said last ([`Runs::heard`]), the
    /// machines it names as reached with it, so those read for what
    /// was said before are forgotten: the node names none, and a
    /// session said no more is judged only by a read begun since
    /// ([`Self::reached`]).
    ///
    /// One past what its session or its machine may have before the
    /// person at once ([`past_bound`]) is not among them: it is kept
    /// as ended, so it is asked for no more, and waits to be said
    /// refused ([`Self::refused`]); or, kept out only by a run told to
    /// stop, it is left to the next look, which the node makes as that
    /// run goes. One past the refusals said for its machine of late
    /// ([`Pace`]) is left to a later look too, unsaid and not kept,
    /// and its machine named once ([`Self::paced`]).
    pub(super) fn moved(&self, asked: &Asked) -> Vec<(Ask, oneshot::Receiver<()>)> {
        let mut runs = self.runs();
        runs.heard(asked);
        runs.stop_lowered();
        let Runs {
            kept,
            refused,
            paces,
            paced,
            ..
        } = &mut *runs;
        let now = Instant::now();
        let mut put = Vec::new();
        for ask in &asked.asks {
            if kept.contains_key(&ask.key()) {
                continue;
            }
            match past_bound(kept, ask) {
                Some(Past::Refused(why)) => {
                    let pace = paces
                        .entry(ask.machine.clone())
                        .or_insert_with(|| Pace::begun(now));
                    if pace.says(now) {
                        kept.insert(ask.key(), Ran::of(ask, None));
                        refused.push((ask.clone(), why));
                    } else if !pace.rest {
                        pace.rest = true;
                        paced.push(ask.machine.clone());
                    }
                    continue;
                }
                Some(Past::Waits) => continue,
                None => {}
            }
            let (stop, stopped) = oneshot::channel();
            kept.insert(ask.key(), Ran::of(ask, Some(stop)));
            put.push((ask.clone(), stopped));
        }
        self.judged.send_replace(runs.word);
        put
    }

    /// The machines whose refusals first went unsaid since last
    /// asked, a minute's worth said for each already ([`Pace`]), for
    /// the node to say so in one line of its log each.
    pub(super) fn paced(&self) -> Vec<String> {
        std::mem::take(&mut self.runs().paced)
    }

    /// The asks refused since last asked, each with why, for the node
    /// to say so once in its log and to their sessions.
    pub(super) fn refused(&self) -> Vec<(Ask, String)> {
        std::mem::take(&mut self.runs().refused)
    }

    /// Lets go of what stops `ask`, once it has ended, so it is never run
    /// again nor stopped.
    pub(super) fn ended(&self, ask: &Ask) {
        let mut runs = self.runs();
        let ran = runs
            .kept
            .entry(ask.key())
            .or_insert_with(|| Ran::of(ask, None));
        (ran.stop, ran.alive) = (None, false);
    }

    /// Lets go of what stops `ask`, told to stop before it answered,
    /// and says why. One stopped for its machine let go is forgotten, so a
    /// session heard wanting from an agents' machine of that name again, as
    /// one whose release failed is, is asked for anew; any other is kept,
    /// so it is never run again.
    pub(super) fn taken_back(&self, ask: &Ask) -> Stopped {
        let mut runs = self.runs();
        let key = ask.key();
        let ran = runs.kept.get(&key);
        let why = ran.map_or(Stopped::Lowered, |ran| ran.why.clone());
        if why == Stopped::LetGo {
            runs.kept.remove(&key);
        } else {
            let ran = runs.kept.entry(key).or_insert_with(|| Ran::of(ask, None));
            (ran.stop, ran.alive) = (None, false);
        }
        why
    }

    /// Takes `told` as the carries each machine's node told of, the
    /// newest first, read apart as the machines are: where each took
    /// its session is what says a session said on another machine has
    /// moved there ([`Asked::stops`]). It stops nothing itself, which
    /// the judging after it does.
    pub(super) fn told(&self, told: &BTreeMap<String, Vec<Value>>) {
        let mut carried = Carried::new();
        for (teller, carries) in told {
            let took = carried.entry(teller.clone()).or_default();
            for (session, carry) in carries.iter().filter_map(Took::of) {
                // The newest is told first, and says where it went.
                took.entry(session).or_insert(carry);
            }
        }
        self.runs().carried = carried;
    }

    /// Whether an ask runs whose session is said no more in what the
    /// sessions said last. Only the machines a link reaches say whether
    /// it ended, so they are worth reading ([`Self::reached`]); while
    /// every run's session is said, parked or out of reach as it may
    /// be, no file says more than it does.
    pub(super) fn unsettled(&self) -> bool {
        let runs = self.runs();
        let mut running = runs.kept.values().filter(|ran| ran.stop.is_some());
        running.any(|ran| ran.unsaid.is_some())
    }

    /// How many words of the sessions were judged, which a read of the
    /// machines takes before it begins ([`Self::reached`]).
    pub(super) fn word(&self) -> u64 {
        self.runs().word
    }

    /// Takes `linked` as the machines a link reaches and `gone` as
    /// those let go, by when each left, both read since the
    /// sessions' word `begun` ([`Self::word`]), and tells each ask still
    /// running whose session, by what the sessions said last, is gone
    /// from one linked, or was on one gone when it left, to stop. The
    /// sessions may have said more since:
    /// that newer word is the one judged, a session it says is never
    /// ended by what was read, and one it first said no more after
    /// `begun` is left to a read begun since.
    pub(super) fn reached(
        &self,
        linked: HashSet<String>,
        gone: HashMap<String, jiff::Timestamp>,
        begun: u64,
    ) {
        let mut runs = self.runs();
        runs.said.linked = linked;
        runs.said.gone = gone;
        runs.read_for = begun;
        runs.stop_lowered();
    }

    /// The words run for `ask`: the command's own, then the machine, the
    /// session and the quest it works on, where it says one.
    pub(super) fn words(&self, ask: &Ask) -> Vec<String> {
        let mut words = self.command.clone();
        words.extend(["--from".to_owned(), ask.machine.clone()]);
        words.extend(["--session".to_owned(), ask.address.clone()]);
        if let Some((quest, title)) = &ask.quest {
            words.extend(["--quest".to_owned(), quest.clone()]);
            words.extend(["--quest-title".to_owned(), title.clone()]);
        }
        words
    }
}

/// A command's process group, which is killed whole once let go of: on
/// its answer, its stop, or the node dropping the run.
pub(super) struct Group(Option<Pid>);

impl Group {
    /// The group `child` leads, where it was started as the leader of
    /// one of its own and has a process yet.
    pub(super) fn of(child: &tokio::process::Child) -> Self {
        let leader = child.id().and_then(|pid| i32::try_from(pid).ok());
        Self(leader.and_then(Pid::from_raw))
    }

    /// Sends `signal` to every process of the group still there.
    fn signal(&self, signal: Signal) {
        if let Some(group) = self.0 {
            // A group already gone has nothing left to tell.
            let _ = rustix::process::kill_process_group(group, signal);
        }
    }
}

impl Drop for Group {
    fn drop(&mut self) {
        self.signal(Signal::KILL);
    }
}

/// Runs `words` for an ask, `asked` on its standard input, answering the
/// first line it prints, or none once `stop` is told first, when its
/// process group is asked to end. Either way what is left of the group
/// is killed after [`GRACE`].
///
/// # Errors
///
/// When it can't be started, can't be given the ask, or ends having
/// printed no line, or a line past [`LONGEST`], or prints none within
/// [`LONGEST_WAIT`], saying why.
pub(super) async fn run(
    words: &[String],
    asked: &str,
    stop: oneshot::Receiver<()>,
) -> Result<Option<String>, String> {
    let (program, rest) = words
        .split_first()
        .ok_or_else(|| "no command is given for a secret ask".to_owned())?;
    let mut child = tokio::process::Command::new(program)
        .args(rest)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .process_group(0)
        .kill_on_drop(true)
        .spawn()
        .map_err(|error| format!("{program} didn't start: {error}"))?;
    let group = Group::of(&child);
    let mut input = child.stdin.take().ok_or("its input wasn't open")?;
    let output = child.stdout.take().ok_or("its output wasn't open")?;
    let answering = async move {
        let written = input.write_all(asked.as_bytes()).await;
        drop(input);
        written.map_err(|error| format!("the ask wasn't written to it: {error}"))?;
        first_line(output).await
    };
    let answered = tokio::select! {
        line = answering => line.map(Some),
        Ok(()) = stop => {
            group.signal(Signal::TERM);
            Ok(None)
        }
        () = tokio::time::sleep(LONGEST_WAIT) => Err(format!(
            "it answered nothing within {} minutes",
            LONGEST_WAIT.as_secs() / 60
        )),
    };
    // Its leader, unreaped until now, keeps the group's id from being
    // given to another while what is left of it is killed.
    let _ = tokio::time::timeout(GRACE, child.wait()).await;
    drop(group);
    let _ = child.wait().await;
    answered
}

/// The first line of `output`, without its end.
async fn first_line(output: tokio::process::ChildStdout) -> Result<String, String> {
    let mut line = String::new();
    let longest = u64::try_from(LONGEST).unwrap_or(u64::MAX) + 1;
    tokio::io::BufReader::new(output.take(longest))
        .read_line(&mut line)
        .await
        .map_err(|error| format!("its answer wasn't read: {error}"))?;
    if line.len() > LONGEST {
        return Err(format!("its answer ran past {LONGEST} bytes"));
    }
    let line = line.trim_end_matches(['\r', '\n']);
    if line.trim().is_empty() {
        return Err("it ended having answered nothing".to_owned());
    }
    Ok(line.to_owned())
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use super::*;
    use crate::link::membership::{Membership as _, Realm};
    use crate::node::Shared;
    use crate::store::Store as _;
    use crate::store::memory::Memory;

    /// How long a test waits on a node before failing; each wait ends the
    /// moment what it waits for happens, so this only bounds a hang.
    const PATIENCE: Duration = Duration::from_secs(30);

    /// A node on skiff, its steer inboxes and its book in `dir`, running
    /// for each secret ask a command that reads the ask, waits for a line
    /// on the pipe `dir` holds as `gate`, then prints `answer`.
    fn asking_node(dir: &Path, answer: &str) -> Shared<Memory> {
        let book = crate::made::Book::at(dir.join("made.jsonl"));
        asking_node_booking(dir, answer, book)
    }

    /// A node as [`asking_node`] makes, keeping its makes in `book`.
    fn asking_node_booking(dir: &Path, answer: &str, book: crate::made::Book) -> Shared<Memory> {
        let gate = dir.join("gate");
        let made = std::process::Command::new("mkfifo")
            .arg(&gate)
            .status()
            .expect("mkfifo runs");
        assert!(made.success(), "mkfifo made no pipe: {made}");
        let mut given = crate::node::tests::bare(dir.join("steer"), None);
        given.book = book;
        // The command reads the pipe until it is given a line. A read
        // ends with none where a writer held as the command opened the
        // pipe lets go having written nothing, as a process this one
        // starts holds every file open here until it becomes its
        // command, and that is no leave to answer.
        given.secret_asks = shell(&format!(
            "cat > /dev/null; until read -r go < {}; do :; done; echo '{answer}'",
            gate.display()
        ));
        let membership = Realm {
            name: "work".to_owned(),
            machine: "skiff".to_owned(),
        };
        let (to_dial, _) = tokio::sync::mpsc::unbounded_channel();
        let node = (membership.hello(), dir.join("node"));
        Shared::of(Memory::default(), node, given, to_dial).0
    }

    /// Lets the command a node of [`asking_node`] in `dir` runs answer,
    /// for as long as what is returned is held.
    fn let_answer(dir: &Path) -> std::fs::File {
        // Opened to read too, so the write never waits on the command,
        // and held until the line is said, so the pipe keeps the line.
        let mut gate = std::fs::OpenOptions::new()
            .read(true)
            .write(true)
            .open(dir.join("gate"))
            .expect("its pipe opens");
        std::io::Write::write_all(&mut gate, b"go\n").expect("its pipe takes a line");
        gate
    }

    /// Lets the command a node of [`asking_node`] in `dir` runs answer,
    /// then the first line the node says of how steering its answer
    /// went: that it was, can't be yet, or can't be.
    async fn answered_in(dir: &Path) -> String {
        let _gate = let_answer(dir);
        // Nothing tells the test when the node has steered the answer, so
        // it looks again every few milliseconds until its log says so.
        tokio::time::timeout(PATIENCE, async {
            loop {
                let said = crate::lines::said().into_iter().find(|line| {
                    line.contains(" was answered") || line.contains(" can't be answered")
                });
                if let Some(line) = said {
                    return line;
                }
                tokio::time::sleep(Duration::from_millis(10)).await;
            }
        })
        .await
        .expect("the node says how its answer went")
    }

    /// Waits until no read of the machines runs for `node`'s asks.
    async fn read_through(node: &Shared<Memory>) {
        let asking = node.secret_asks.clone().expect("it asks for secrets");
        // Nothing tells the test when a read has been judged, so it
        // looks again every few milliseconds until none runs.
        tokio::time::timeout(PATIENCE, async {
            while asking.looks.asked().running {
                tokio::time::sleep(Duration::from_millis(10)).await;
            }
        })
        .await
        .expect("its read of the machines ends");
    }

    /// Holds the next read of `node`'s machines. What it answers hears
    /// once that read waits, lets it go when sent to, and ends the
    /// holding when joined. A look that waits on the read itself comes
    /// back only once the read is given up on, and can send it nothing
    /// then, so a test fails rather than hangs.
    fn holding_a_read(
        node: &Shared<Memory>,
    ) -> (
        std::sync::mpsc::Receiver<()>,
        std::sync::mpsc::Sender<()>,
        std::thread::JoinHandle<()>,
    ) {
        let (begun, reads) = std::sync::mpsc::channel();
        let held = node.store.hold_machines(begun);
        let (waits, waiting) = std::sync::mpsc::channel();
        let (go, let_go) = std::sync::mpsc::channel::<()>();
        let holding = std::thread::spawn(move || {
            if reads.recv_timeout(PATIENCE).is_ok() {
                let _ = waits.send(());
                let _ = let_go.recv_timeout(PATIENCE);
            }
            drop(let_go);
            drop(held);
        });
        (waiting, go, holding)
    }

    /// Books `machine` as made by `node`, to stand a day.
    fn made_machine(node: &Shared<Memory>, machine: &str) -> crate::made::Made {
        let until = jiff::Timestamp::now() + jiff::SignedDuration::from_hours(24);
        let make = crate::node::tests::made_by("/usr/bin/lend", machine, until);
        node.book.made(&make).expect("its make is booked");
        make
    }

    /// The first line the node says that holds `part`.
    async fn line_saying(part: &str) -> String {
        // Nothing tells the test when the node says a line, so it looks
        // again every few milliseconds until its log holds one.
        tokio::time::timeout(PATIENCE, async {
            loop {
                let said = crate::lines::said();
                if let Some(line) = said.into_iter().find(|line| line.contains(part)) {
                    return line;
                }
                tokio::time::sleep(Duration::from_millis(10)).await;
            }
        })
        .await
        .unwrap_or_else(|_| panic!("the node says a line holding {part:?}"))
    }

    /// A carry of `session` from `from` to `to`, ordered after the want
    /// [`wanting`] gives it was raised, as a node tells of one that left
    /// ([`crate::carry::kept::told`]).
    fn carry(session: &str, from: &str, to: &str) -> Value {
        let at: jiff::Timestamp = "2026-12-02T19:05:00Z".parse().expect("a time");
        let line = json!({"at": at.to_string(), "session": session, "from": from, "to": to});
        let id = format!("{session}-carried");
        crate::carry::kept::told(&crate::carry::kept::Kept { id, at, line }, None, true)
    }

    /// `carry`, but for what it says of `name`.
    fn but(mut carry: Value, name: &str, says: Value) -> Value {
        carry[name] = says;
        carry
    }

    /// The carries told of, each beside the machine whose node told of
    /// it, the newest first.
    fn carries(told: &[(&str, Value)]) -> BTreeMap<String, Vec<Value>> {
        let mut by: BTreeMap<String, Vec<Value>> = BTreeMap::new();
        for (teller, carry) in told {
            let told = by.entry((*teller).to_owned()).or_default();
            told.push(carry.clone());
        }
        by
    }

    /// `session` parked where it ran, as a carry leaves it there.
    fn parked(session: &Session) -> Session {
        let mut parked = session.clone();
        parked.state = State::Ended;
        parked.presence = json!({"state": "parked"}).into();
        parked
    }

    /// `session` as it lands on `machine` once carried there: under the
    /// new address `address`, its id and its want as they were.
    fn carried(session: &Session, address: &str, machine: &str) -> Session {
        let mut landed = session.clone();
        address.clone_into(&mut landed.address);
        machine.clone_into(&mut landed.machine);
        landed
    }

    /// The session `address` on `machine`, wanting `kind` with `asked`.
    fn wanting(address: &str, machine: &str, kind: &str, asked: Option<&str>) -> Session {
        let since = "2026-12-02T18:59:00Z";
        let mut want = json!({
            "id": format!("{kind}@{since}"),
            "kind": kind,
            "since": since,
            "said": "A secret ask sent to Joel's own machine",
            "forPerson": false,
        });
        if let Some(asked) = asked {
            want["asked"] = asked.into();
        }
        serde_json::from_value(json!({
            "id": address.to_ascii_lowercase(),
            "address": address,
            "machine": machine,
            "state": "idle",
            "at": "2026-12-02T19:00:00Z",
            "groups": [],
            "quest": "QEST-20261202-AB12CD",
            "presence": {"questInfo": {"title": "A quest"}, "wanting": [want]},
        }))
        .expect("a session")
    }

    /// `session`, wanting a secret ask more, raised at `since`.
    fn wanting_more(session: &Session, since: &str) -> Session {
        let mut wants = session.presence["wanting"].clone();
        let mut more = wants[0].clone();
        more["id"] = format!("{KIND}@{since}").into();
        more["since"] = since.into();
        wants.as_array_mut().expect("its wants").push(more);
        let mut wanting = session.clone();
        wanting.presence = json!({"questInfo": {"title": "A quest"}, "wanting": wants}).into();
        wanting
    }

    /// `session`, wanting one secret ask alone, raised at `since`.
    fn only_wanting(session: &Session, since: &str) -> Session {
        let mut wanting = wanting_more(session, since);
        let wants = wanting.presence["wanting"].as_array();
        let last = wants.and_then(|wants| wants.last()).cloned();
        wanting.presence = json!({"questInfo": {"title": "A quest"}, "wanting": [last]}).into();
        wanting
    }

    /// The asks `sessions` say stand, seen from skiff.
    fn asks(sessions: &[Session]) -> Vec<Ask> {
        asked(sessions, "skiff").asks
    }

    /// The command a test runs for an ask.
    fn shell(script: &str) -> Vec<String> {
        ["/bin/sh", "-c", script].map(str::to_owned).to_vec()
    }

    #[test]
    fn only_a_secret_ask_from_a_running_session_elsewhere_is_asked_for() {
        let body = r#"{"kind":"secret-ask","item":"op://v/i/f","argv":["gh"]}"#;
        let mut ended = wanting("EEEEEE", "tern", KIND, Some(body));
        ended.state = State::Ended;
        let mut away = wanting("FFFFFF", "tern", KIND, Some(body));
        away.state = State::Unreachable;
        let sessions = [
            wanting("AAAAAA", "tern", KIND, Some(body)),
            wanting("BBBBBB", "skiff", KIND, Some(body)),
            wanting("CCCCCC", "tern", "question", Some(body)),
            wanting("DDDDDD", "tern", KIND, None),
            ended,
            away,
        ];
        assert_eq!(
            asks(&sessions),
            [Ask {
                session: "aaaaaa".to_owned(),
                address: "AAAAAA".to_owned(),
                machine: "tern".to_owned(),
                want: "secret-ask@2026-12-02T18:59:00Z".to_owned(),
                asked: body.to_owned(),
                quest: Some(("QEST-20261202-AB12CD".to_owned(), "A quest".to_owned())),
            }],
            "only tern's open secret ask in reach, its body byte for byte"
        );
    }

    #[test]
    fn no_word_the_command_would_read_as_a_flag_is_passed_to_it() {
        let mut named = wanting("AAAAAA", "--tern", KIND, Some("{}"));
        assert!(
            asks(&[named.clone()]).is_empty(),
            "a room so named isn't asked for"
        );
        named.machine = "tern".to_owned();
        named.quest = Some("--quest-title".to_owned());
        let ask = asks(&[named]).pop().expect("the ask, without its quest");
        assert_eq!(ask.quest, None, "a quest so named isn't said");
    }

    #[test]
    fn nothing_is_asked_for_a_session_that_goes_by_its_id_alone() {
        // Proves a session going by its id alone, as one a link kept
        // without each name another session holds, has no ask run for
        // it: no steer takes an id, so the person would be asked for
        // a secret whose answer reaches nobody. It is still heard as
        // standing there, and one going by a name is asked for.
        let named = wanting("AAAAAA", "tern", KIND, Some("{}"));
        let mut unnamed = named.clone();
        unnamed.id = "019a1d04-d581-7000-8000-0000000001a1".to_owned();
        unnamed.address.clone_from(&unnamed.id);

        let of_named = asked(&[named], "skiff");
        let of_unnamed = asked(&[unnamed.clone()], "skiff");

        assert_eq!(of_named.asks.len(), 1, "a named session's ask stands");
        assert!(
            of_unnamed.asks.is_empty(),
            "an ask no answer can reach is put to the person"
        );
        assert!(
            of_unnamed.heard.contains(&place(&unnamed)),
            "it is still heard as running there"
        );
    }

    #[test]
    fn an_ask_is_run_once_and_stopped_once_its_session_lowers_it() {
        let asking = Asking::new(shell("true")).expect("a command");
        let standing = asked(&[wanting("AAAAAA", "tern", KIND, Some("{}"))], "skiff");
        let mut started = asking.moved(&standing);
        assert_eq!(started.len(), 1, "the ask is run");
        assert!(asking.moved(&standing).is_empty(), "and never run again");
        let (_, mut stopped) = started.pop().expect("one");
        assert!(stopped.try_recv().is_err(), "not stopped while it stands");
        let lowered = asked(
            &[wanting("AAAAAA", "tern", "question", Some("{}"))],
            "skiff",
        );
        assert!(asking.moved(&lowered).is_empty(), "nothing new to run");
        assert_eq!(stopped.try_recv(), Ok(()), "lowered, it is stopped");
    }

    #[test]
    fn an_ask_goes_on_while_its_session_is_unheard_and_stops_at_its_end() {
        let asking = Asking::new(shell("true")).expect("a command");
        let mut session = wanting("AAAAAA", "tern", KIND, Some("{}"));
        let (_, mut stopped) = asking
            .moved(&asked(&[session.clone()], "skiff"))
            .pop()
            .expect("one");
        session.state = State::Unreachable;
        let unheard = [
            Vec::new(),
            vec![session.clone()],
            vec![{
                let mut parked = session.clone();
                parked.state = State::Ended;
                parked.presence = json!({"state": "parked"}).into();
                parked
            }],
        ];
        for sessions in unheard {
            assert!(
                asking.moved(&asked(&sessions, "skiff")).is_empty(),
                "nothing to run"
            );
            assert!(
                stopped.try_recv().is_err(),
                "an unheard session's ask goes on"
            );
        }
        session.state = State::Ended;
        session.presence = json!({}).into();
        assert!(
            asking.moved(&asked(&[session], "skiff")).is_empty(),
            "nothing to run"
        );
        assert_eq!(
            stopped.try_recv(),
            Ok(()),
            "its session ended, it is stopped"
        );
    }

    #[test]
    fn an_ask_stops_once_its_session_is_gone_from_a_machine_a_link_reaches() {
        let asking = Asking::new(shell("true")).expect("a command");
        let (_, mut stopped) = asking
            .moved(&asked(
                &[wanting("AAAAAA", "tern", KIND, Some("{}"))],
                "skiff",
            ))
            .pop()
            .expect("one");
        let mut elsewhere = asked(&[wanting("BBBBBB", "wren", KIND, None)], "skiff");
        elsewhere.linked.insert("wren".to_owned());
        assert!(asking.moved(&elsewhere).is_empty(), "nothing to run");
        assert!(
            stopped.try_recv().is_err(),
            "another room reached says nothing of it"
        );
        let mut gone = asked(&[], "skiff");
        gone.linked.insert("tern".to_owned());
        assert!(asking.moved(&gone).is_empty(), "nothing to run");
        assert_eq!(
            stopped.try_recv(),
            Ok(()),
            "its session is gone from a room reached, it is stopped"
        );
    }

    // The council on #720 (round -000017 B, round -000098 F3 and F14)
    // and on this change: a session carried while its ask stood before
    // the person is asked for again from where it lands, and the ask it
    // left stood on beside that one wherever no link reached the room
    // it left to say it had gone. A node holds one presence of a
    // session, so each look sees it in one place.
    #[test]
    fn a_run_is_taken_back_once_its_session_runs_on_another_machine() {
        let asking = Asking::new(shell("true")).expect("a command");
        let on_tern = wanting("AAAAAA", "tern", KIND, Some("{}"));
        let run = |session: &Session| {
            let sessions = std::slice::from_ref(session);
            asking.moved(&asked(sessions, "skiff"))
        };
        // Tern's node told of each carry made below, but for the last.
        let to_wren = [
            ("tern", carry("aaaaaa", "tern", "wren")),
            ("tern", carry("eeeeee", "tern", "wren")),
        ];
        asking.told(&carries(&to_wren));
        let (_, mut stopped) = run(&on_tern).pop().expect("one");
        assert!(run(&parked(&on_tern)).is_empty(), "parked, it asks nothing");
        assert!(stopped.try_recv().is_err(), "and unheard, its ask goes on");
        // A carry lands it under a new address, its id as it was.
        let landed = carried(&on_tern, "LANDED", "wren");
        let mut runs = run(&landed);
        assert_eq!(stopped.try_recv(), Ok(()), "the ask it left is taken back");
        let (ask, mut stopped) = runs.pop().expect("and it is asked for where it runs");
        assert_eq!((&ask.address[..], &ask.machine[..]), ("LANDED", "wren"));
        // Carried on to this machine, it asks the person itself.
        let mut told = vec![("wren", carry("aaaaaa", "wren", "skiff"))];
        told.extend(to_wren);
        asking.told(&carries(&told));
        let home = carried(&landed, "HOME22", "skiff");
        assert!(run(&home).is_empty(), "none is run for it");
        assert_eq!(stopped.try_recv(), Ok(()), "and the ask it left goes too");

        // Parked where it landed, it has left where it asked from too.
        let on_tern = wanting("EEEEEE", "tern", KIND, Some("{}"));
        let (_, mut stopped) = run(&on_tern).pop().expect("one");
        let resting = parked(&carried(&on_tern, "RESTED", "wren"));
        assert!(run(&resting).is_empty(), "parked, it asks nothing");
        assert_eq!(stopped.try_recv(), Ok(()), "and the ask it left goes too");

        // Sessions saying no id aren't known to be one session.
        let mut nameless = wanting("CCCCCC", "tern", KIND, Some("{}"));
        nameless.id = String::new();
        let (_, mut stopped) = run(&nameless).pop().expect("one");
        let other = carried(&nameless, "DDDDDD", "wren");
        assert_eq!(run(&other).len(), 1, "another is asked for");
        assert!(
            stopped.try_recv().is_err(),
            "and the first one's ask goes on"
        );
    }

    // 259FDF08 (b6842878) on #817: a session was placed by any
    // presence carrying its id, so a worker saying another session's
    // id took back that session's standing prompt.
    #[test]
    fn a_session_said_elsewhere_has_moved_only_where_a_carry_took_it() {
        let asking = Asking::new(shell("true")).expect("a command");
        let on_tern = wanting("AAAAAA", "tern", KIND, Some("{}"));
        let look = |sessions: &[Session]| asking.moved(&asked(sessions, "skiff"));
        let (ask, mut stopped) = look(std::slice::from_ref(&on_tern)).pop().expect("one");
        // Wren says a session of its id, which no carry took there.
        let claimed = carried(&on_tern, "CLAIMS", "wren");
        let claims = std::slice::from_ref(&claimed);
        assert_eq!(look(claims).len(), 1, "wren's want is asked for as wren's");
        assert!(stopped.try_recv().is_err(), "the ask from tern stands");
        // Nor does the carry there say so as wren's own node tells of
        // it, nor one of another session, one to or from elsewhere, one
        // ordered before it asked, one refused or one not yet left on.
        let taken = || carry("aaaaaa", "tern", "wren");
        for (teller, told) in [
            ("wren", taken()),
            ("tern", carry("claims", "tern", "wren")),
            ("tern", carry("aaaaaa", "tern", "osprey")),
            ("tern", carry("aaaaaa", "osprey", "wren")),
            ("tern", but(taken(), "at", json!("2026-12-02T18:58:59Z"))),
            ("tern", but(taken(), "refused", json!("it is busy"))),
            ("tern", but(taken(), "left", json!(false))),
        ] {
            asking.told(&carries(&[(teller, told.clone())]));
            assert!(look(claims).is_empty(), "nothing more is asked for");
            assert!(stopped.try_recv().is_err(), "it stands: {teller}, {told}");
        }
        // The newest carry of it is the one that says where it went.
        let on = ("tern", carry("aaaaaa", "tern", "osprey"));
        asking.told(&carries(&[on, ("tern", taken())]));
        assert!(look(claims).is_empty(), "nothing more is asked for");
        assert!(stopped.try_recv().is_err(), "carried on, it stands");
        // The node of the machine it asked from told of its carry.
        asking.told(&carries(&[("tern", taken())]));
        assert!(look(claims).is_empty(), "nothing more is asked for");
        assert_eq!(stopped.try_recv(), Ok(()), "carried, the ask it left goes");
        let on_wren = "wren".to_owned();
        assert_eq!(asking.taken_back(&ask), Stopped::Moved(on_wren));
    }

    // The council on #817 (round -000009 F94): a run was lowered by
    // any session heard under its address, on whatever machine.
    #[test]
    fn a_session_going_by_an_address_elsewhere_lowers_nothing() {
        let asking = Asking::new(shell("true")).expect("a command");
        let on_tern = wanting("AAAAAA", "tern", KIND, Some("{}"));
        let look = |sessions: &[Session]| asking.moved(&asked(sessions, "skiff"));
        let (_, mut stopped) = look(std::slice::from_ref(&on_tern)).pop().expect("one");
        // Parked on tern, it says nothing of its wants, while another
        // session comes to go by its address on wren, wanting nothing.
        let mut twin = wanting("AAAAAA", "wren", "question", None);
        twin.id = "twin".to_owned();
        assert!(look(&[parked(&on_tern), twin.clone()]).is_empty());
        assert!(
            stopped.try_recv().is_err(),
            "heard on wren, the twin says nothing of tern's session"
        );
        assert!(!asking.unsettled(), "which is said on tern still");
        // Said on tern no more, the twin doesn't stand in for it.
        assert!(look(&[twin]).is_empty());
        assert!(asking.unsettled(), "only tern says whether it ended");
    }

    // The council on this change (round -000051 F2, F8, F9, F13): a
    // session of this machine's own that says `relayedFrom` is no stub,
    // yet an ask read it as living where the field named, so whatever
    // wrote its presence here chose where the session was read to be.
    // And nothing drove a stub, as a link keeps one, from the store to
    // the asks.
    #[tokio::test]
    async fn a_session_here_is_here_whatever_it_says_relayed_it() {
        let asking = Asking::new(shell("true")).expect("a command");
        let look = |session: &Session| {
            let sessions = std::slice::from_ref(session);
            asking.moved(&asked(sessions, "skiff"))
        };
        // Tern's node told of a carry of each here.
        asking.told(&carries(&[
            ("tern", carry("aaaaaa", "tern", "skiff")),
            ("tern", carry("bbbbbb", "tern", "skiff")),
            ("tern", carry("cccccc", "tern", "skiff")),
            ("tern", carry("dddddd", "tern", "skiff")),
        ]));
        let here = |asker: &Session, names: &Value| {
            let mut landed = carried(asker, "HOME22", "skiff");
            let mut presence = (*landed.presence).clone();
            presence["relayedFrom"] = names.clone();
            landed.presence = presence.into();
            landed
        };
        let named = [json!("wren"), json!("skiff"), json!(""), json!(true)];
        for (address, names) in ["AAAAAA", "BBBBBB", "CCCCCC", "DDDDDD"].iter().zip(&named) {
            let asker = wanting(address, "tern", KIND, Some("{}"));
            let (_, mut stopped) = look(&asker).pop().expect("one");
            let landed = here(&asker, names);
            assert!(look(&landed).is_empty(), "here, it asks the person itself");
            assert_eq!(
                stopped.try_recv(),
                Ok(()),
                "carried here, the ask it left goes, whatever it names: {names}"
            );
        }
        // Nor has it gone where the field names, though a carry of it
        // there was told of: a machine has only so many asks at once,
        // so this one is of a look of its own.
        let asking = Asking::new(shell("true")).expect("a command");
        asking.told(&carries(&[("tern", carry("eeeeee", "tern", "wren"))]));
        let look = |session: &Session| {
            let sessions = std::slice::from_ref(session);
            asking.moved(&asked(sessions, "skiff"))
        };
        let asker = wanting("EEEEEE", "tern", KIND, Some("{}"));
        let (_, mut stopped) = look(&asker).pop().expect("one");
        assert!(
            look(&here(&asker, &json!("wren"))).is_empty(),
            "none is run"
        );
        assert!(stopped.try_recv().is_err(), "said here, its ask stands");

        // A stub as a link keeps one says no time, so the node reads
        // it as no session, whatever it says its session wants.
        let dir = tempfile::tempdir().expect("a temporary folder");
        let shared = asking_node(dir.path(), r#"{"state":"ran"}"#);
        let wants = wanting("FFFFFF", "wren", KIND, Some("{}"));
        let mut stub = json!({
            "session": "ffffff",
            "addresses": ["FFFFFF"],
            "groups": [],
            "relayedFrom": "wren",
            "state": "idle",
            "wanting": wants.presence["wanting"],
        });
        let read = |stub: &Value| {
            shared
                .store
                .start_elsewhere("ffffff", "kestrel", stub.clone());
            shared.read_sessions();
            asked(&shared.lock().state.sessions(), "skiff")
        };
        let said = read(&stub);
        assert!(said.asks.is_empty(), "a stub's want isn't asked for");
        assert!(said.present.is_empty(), "it is no session of kestrel's");
        assert!(said.on.is_empty(), "and places its session nowhere");
        // Only the time it lacks keeps it from being one.
        stub["at"] = json!("2026-12-02T19:00:00Z");
        let [ask] = &read(&stub).asks[..] else {
            panic!("kept with a time, it would be asked for as kestrel's");
        };
        assert_eq!((&ask.address[..], &ask.machine[..]), ("FFFFFF", "kestrel"));
    }

    // The council on this change: nothing drove a node's own asks
    // through a carry.
    #[tokio::test]
    async fn a_carried_sessions_ask_is_taken_back_and_asked_for_where_it_runs() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let shared = asking_node(dir.path(), r#"{"state":"ran"}"#);
        let asker = wanting("AAAAAA", "tern", KIND, Some("{}"));
        // Tern's node told of the first carry, this one of the second,
        // and wren's own of one that would take the third there.
        let told = carries(&[
            ("tern", carry("aaaaaa", "tern", "wren")),
            ("skiff", carry("bbbbbb", "tern", "wren")),
            ("wren", carry("cccccc", "tern", "wren")),
        ]);
        for (teller, told) in &told {
            let kept = shared.store.put_told_carries(teller, told);
            kept.expect("the carries are kept");
        }
        shared.lock().state.set_sessions(vec![asker.clone()]);
        shared.ask_secrets();
        line_saying("from AAAAAA on tern (secret-ask@2026-12-02T18:59:00Z) is put").await;
        // Parked to be carried, then landed on wren under a new address,
        // its presence on tern gone: a node holds one of a session.
        let (left, landed) = (parked(&asker), carried(&asker, "LANDED", "wren"));
        shared.lock().state.set_sessions(vec![left]);
        shared.ask_secrets();
        shared.lock().state.set_sessions(vec![landed]);
        shared.ask_secrets();
        assert_eq!(
            line_saying("taken back").await,
            "the secret ask from AAAAAA on tern was taken back, \
             its session said to be on wren now",
            "the log says why one ask went and another came"
        );
        line_saying("from LANDED on wren (secret-ask@2026-12-02T18:59:00Z) is put").await;
        shared.ask_secrets();
        assert_eq!(
            answered_in(dir.path()).await,
            "the secret ask from LANDED on wren can't be answered yet: \
             no link reaches wren now",
            "and the one ask left standing is the one from where it runs"
        );
        let said = crate::lines::said();
        let put = said
            .iter()
            .filter(|line| line.contains(" is put to the person"));
        assert_eq!(put.count(), 2, "each was put once: {said:?}");

        // Carried where only this node told of its carry, the ask it
        // left is taken back too, and parked there it asks nothing.
        let asker = wanting("BBBBBB", "tern", KIND, Some("{}"));
        shared.lock().state.set_sessions(vec![asker.clone()]);
        shared.ask_secrets();
        line_saying("from BBBBBB on tern (secret-ask@2026-12-02T18:59:00Z) is put").await;
        let resting = parked(&carried(&asker, "RESTED", "wren"));
        shared.lock().state.set_sessions(vec![resting]);
        shared.ask_secrets();
        assert_eq!(
            line_saying("from BBBBBB on tern was taken back").await,
            "the secret ask from BBBBBB on tern was taken back, \
             its session said to be on wren now"
        );

        // Said on wren by no carry but the one wren's own node tells
        // of, a session has not moved: the ask it made from tern stands
        // once the carries are read.
        let asker = wanting("CCCCCC", "tern", KIND, Some("{}"));
        shared.lock().state.set_sessions(vec![asker.clone()]);
        shared.ask_secrets();
        line_saying("from CCCCCC on tern (secret-ask@2026-12-02T18:59:00Z) is put").await;
        let claimed = carried(&asker, "CLAIMS", "wren");
        shared.lock().state.set_sessions(vec![claimed]);
        shared.ask_secrets();
        read_through(&shared).await;
        let asking = shared.secret_asks.clone().expect("it asks for secrets");
        assert!(asking.unsettled(), "the ask from tern stands");
    }

    // The machine-security read of #720 (27471493 B) and its round
    // -000098 (F8, F12): a room could stand any number of asks before
    // the person, each a prompt of its own.
    #[test]
    fn an_ask_past_its_sessions_or_its_machines_bound_is_refused() {
        let asking = Asking::new(shell("true")).expect("a command");
        let look = |sessions: &[Session]| asking.moved(&asked(sessions, "skiff"));
        let on_tern = |address: &str| wanting(address, "tern", KIND, Some("{}"));
        // A session stands one ask before the person at a time.
        let twice = wanting_more(&on_tern("AAAAAA"), "2026-12-02T19:01:00Z");
        let mut runs = look(std::slice::from_ref(&twice));
        assert_eq!(runs.len(), 1, "one of its two wants is asked for");
        let (first, _stopped) = runs.pop().expect("one");
        let refused = asking.refused();
        let [(ask, why)] = &refused[..] else {
            panic!("the other is refused: {refused:?}");
        };
        assert_eq!(ask.want, "secret-ask@2026-12-02T19:01:00Z");
        assert_eq!(why, "its session has an ask before the person already");
        assert!(look(std::slice::from_ref(&twice)).is_empty(), "none more");
        assert!(asking.refused().is_empty(), "and it is refused once");
        // A machine stands four: a fifth session's isn't put.
        let mut all = vec![twice.clone()];
        all.extend(["BBBBBB", "CCCCCC", "DDDDDD", "EEEEEE"].map(on_tern));
        let more = look(&all);
        let put: Vec<&str> = more.iter().map(|(ask, _)| &ask.address[..]).collect();
        assert_eq!(put, ["BBBBBB", "CCCCCC", "DDDDDD"], "three more are");
        let refused = asking.refused();
        let [(ask, why)] = &refused[..] else {
            panic!("the fifth is refused: {refused:?}");
        };
        assert_eq!(ask.address, "EEEEEE");
        assert_eq!(why, "tern has 4 asks before the person already");
        // Another machine's asks are counted apart.
        all.push(wanting("FFFFFF", "wren", KIND, Some("{}")));
        assert_eq!(look(&all).len(), 1, "wren's is put");
        assert!(asking.refused().is_empty(), "and none is refused");
        // One refused isn't asked for once there is room, since its
        // session was told so; a want raised since is.
        asking.ended(&first);
        assert!(look(&all).is_empty(), "the want refused stays refused");
        all[0] = wanting_more(&twice, "2026-12-02T19:02:00Z");
        let mut runs = look(&all);
        let (next, _stopped) = runs.pop().expect("its next want is put");
        assert_eq!(next.want, "secret-ask@2026-12-02T19:02:00Z");
        assert!(runs.is_empty() && asking.refused().is_empty());
        // A run told to stop has its place until its command has gone,
        // since the person has its prompt until then, and a want only
        // such a run keeps out waits for it, refused nothing.
        all[1] = wanting("BBBBBB", "tern", "question", None);
        all.push(on_tern("GGGGGG"));
        assert!(look(&all).is_empty(), "told to stop, it has its place yet");
        assert!(asking.refused().is_empty(), "and a fifth waits on it");
        assert_eq!(asking.taken_back(&more[0].0), Stopped::Lowered);
        let waited = look(&all);
        let [(ask, _)] = &waited[..] else {
            panic!("gone, the fifth is put: {waited:?}");
        };
        assert_eq!(ask.address, "GGGGGG");
        // So does a want its session raises as it lowers its last.
        all[0] = only_wanting(&twice, "2026-12-02T19:03:00Z");
        assert!(look(&all).is_empty() && asking.refused().is_empty());
        assert_eq!(asking.taken_back(&next), Stopped::Lowered);
        assert_eq!(look(&all).len(), 1, "its last gone, its next is put");
    }

    // The risk recorded against #867 (259FDF08 dc810d18): a room that
    // names a new want at each look had a log line and a steer for
    // each one refused.
    #[tokio::test(start_paused = true)]
    async fn the_refusals_said_for_a_machine_are_paced() {
        let asking = Asking::new(shell("true")).expect("a command");
        let look = |sessions: &[Session]| {
            let put = asking.moved(&asked(sessions, "skiff"));
            put.into_iter().map(|(ask, _)| ask).collect::<Vec<_>>()
        };
        let refused = || {
            let refused = asking.refused();
            let said = refused.iter().map(|(ask, _)| {
                let at = ask.want.rsplit('T').next().unwrap_or_default();
                format!("{} {}", ask.address, &at[..5])
            });
            said.collect::<Vec<_>>()
        };
        // Two sessions on tern wanting seven each and one on wren
        // wanting two: one of each is put, the rest past its bound.
        let wanting_seven = |address: &str| {
            let mut many = wanting(address, "tern", KIND, Some("{}"));
            for minute in 1..=6 {
                many = wanting_more(&many, &format!("2026-12-02T19:0{minute}:00Z"));
            }
            many
        };
        let two = wanting("BBBBBB", "wren", KIND, Some("{}"));
        let two = wanting_more(&two, "2026-12-02T19:01:00Z");
        let all = [wanting_seven("AAAAAA"), wanting_seven("CCCCCC"), two];
        let put = look(&all);
        assert_eq!(put.len(), 3, "one of each session's is put");
        // Four are said for tern, whichever its session, and wren's.
        let first = ["AAAAAA 19:01", "AAAAAA 19:02", "AAAAAA 19:03"];
        let said = refused();
        assert_eq!(said[..3], first, "tern's first: {said:?}");
        assert_eq!(said[3..], ["AAAAAA 19:04", "BBBBBB 19:01"], "{said:?}");
        assert_eq!(asking.paced(), ["tern"], "and the rest get one line");
        // Looked at again within the minute, nothing more is said; one
        // left unsaid is put once it has room, having not been refused.
        assert!(look(&all).is_empty(), "none more is put");
        assert!(refused().is_empty() && asking.paced().is_empty());
        asking.ended(&put[0]);
        let next = look(&all);
        let [next] = &next[..] else {
            panic!("its next want is put: {next:?}");
        };
        assert_eq!(next.address, "AAAAAA");
        assert!(next.want.ends_with("T19:05:00Z"), "{}", next.want);
        tokio::time::advance(Duration::from_secs(59)).await;
        assert!(look(&all).is_empty(), "nor just before the minute is up");
        assert!(refused().is_empty() && asking.paced().is_empty());
        // A minute from the first, four more are, with a line again
        // for the rest; and the last a minute after those.
        tokio::time::advance(Duration::from_secs(1)).await;
        assert!(look(&all).is_empty(), "none more is put");
        let second = [
            "AAAAAA 19:06",
            "CCCCCC 19:01",
            "CCCCCC 19:02",
            "CCCCCC 19:03",
        ];
        assert_eq!(refused(), second);
        assert_eq!(asking.paced(), ["tern"], "the rest get a line again");
        tokio::time::advance(Duration::from_secs(60)).await;
        assert!(look(&all).is_empty(), "none more is put");
        assert_eq!(refused(), ["CCCCCC 19:04", "CCCCCC 19:05", "CCCCCC 19:06"]);
        assert!(asking.paced().is_empty(), "with no rest left to tell of");
    }

    // The same, in the node's log: each refusal, then the rest.
    #[tokio::test]
    async fn refusals_past_a_machines_pace_get_one_line() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let shared = asking_node(dir.path(), r#"{"state":"ran"}"#);
        let mut many = wanting("AAAAAA", "tern", KIND, Some("{}"));
        for minute in 1..=6 {
            many = wanting_more(&many, &format!("2026-12-02T19:0{minute}:00Z"));
        }
        shared.lock().state.set_sessions(vec![many]);
        shared.ask_secrets();
        // What isn't put is said as the node looks, in order.
        let said = crate::lines::said();
        let unput = said.iter().filter(|line| line.contains(" put: "));
        let unput: Vec<&str> = unput.map(|line| &line[..]).collect();
        let [first, .., fourth, rest] = &unput[..] else {
            panic!("four are said and the rest in one line: {said:?}");
        };
        assert_eq!(unput.len(), 5, "four and the rest: {said:?}");
        assert!(first.contains("19:01:00Z) wasn't put: "), "{first}");
        assert!(fourth.contains("19:04:00Z) wasn't put: "), "{fourth}");
        assert_eq!(
            *rest,
            "more secret asks from tern weren't put: 4 refusals a minute are \
             said for a machine, so the rest wait"
        );
    }

    #[tokio::test]
    async fn an_ask_refused_is_said_once_and_its_session_told() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let shared = asking_node(dir.path(), r#"{"state":"ran"}"#);
        let asker = wanting("AAAAAA", "tern", KIND, Some("{}"));
        let twice = wanting_more(&asker, "2026-12-02T19:01:00Z");
        shared.lock().state.set_sessions(vec![twice.clone()]);
        shared.ask_secrets();
        line_saying("from AAAAAA on tern (secret-ask@2026-12-02T18:59:00Z) is put").await;
        assert_eq!(
            line_saying("wasn't put").await,
            "the secret ask from AAAAAA on tern (secret-ask@2026-12-02T19:01:00Z) \
             wasn't put: its session has an ask before the person already"
        );
        // Its session is sent that, were tern in reach, while the ask
        // before the person waits on.
        assert_eq!(
            line_saying("can't be told").await,
            "the session of the secret ask from AAAAAA on tern \
             (secret-ask@2026-12-02T19:01:00Z) can't be told it wasn't put: \
             no link reaches tern now"
        );
        // Looked at again, and until another's ask is seen put, by
        // when anything that look began has been said.
        shared.ask_secrets();
        let other = wanting("BBBBBB", "tern", KIND, Some("{}"));
        shared.lock().state.set_sessions(vec![twice, other]);
        shared.ask_secrets();
        line_saying("from BBBBBB on tern (").await;
        let said = crate::lines::said();
        let count = |part: &str| said.iter().filter(|line| line.contains(part)).count();
        assert_eq!(count(" is put to the person"), 2, "each put once: {said:?}");
        assert_eq!(count(") wasn't put: "), 1, "one refused once: {said:?}");
        assert_eq!(count("can't be told"), 1, "and told of once: {said:?}");
        // Lowering its ask and raising another in one word, its next is
        // put once the first has gone, with no look more.
        let next = only_wanting(&asker, "2026-12-02T19:03:00Z");
        shared.lock().state.set_sessions(vec![next]);
        shared.ask_secrets();
        line_saying("from AAAAAA on tern (secret-ask@2026-12-02T19:03:00Z) is put").await;
    }

    // #720's fix-after: an answer its room couldn't be given just then
    // was dropped, and its session waited on for nothing.
    #[tokio::test]
    async fn an_answer_its_worker_machine_cant_be_given_is_kept_while_its_session_wants_it() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let shared = asking_node(dir.path(), r#"{"state":"ran"}"#);
        let asker = wanting("AAAAAA", "tern", KIND, Some("{}"));
        let look = |sessions: Vec<Session>| {
            shared.lock().state.set_sessions(sessions);
            shared.ask_secrets();
        };
        look(vec![asker.clone()]);
        assert_eq!(
            answered_in(dir.path()).await,
            "the secret ask from AAAAAA on tern can't be answered yet: \
             no link reaches tern now",
            "no link reaches tern, and its session still wants the answer"
        );
        // Once its session lowers the want, it is let go.
        look(vec![wanting("AAAAAA", "tern", "question", None)]);
        assert_eq!(
            line_saying("AAAAAA on tern can't be answered: ").await,
            "the secret ask from AAAAAA on tern can't be answered: \
             its session no longer stands there to take it",
            "the want lowered, its answer is kept no longer, and why is said"
        );
        // One for a session out of reach is kept too, and is not given
        // to another come to go by its address there since.
        let mut away = wanting("BBBBBB", "tern", KIND, Some("{}"));
        look(vec![away.clone()]);
        line_saying("from BBBBBB on tern (secret-ask@2026-12-02T18:59:00Z) is put").await;
        away.state = State::Unreachable;
        look(vec![away]);
        let _gate = let_answer(dir.path());
        assert_eq!(
            line_saying("BBBBBB on tern can't be answered yet").await,
            "the secret ask from BBBBBB on tern can't be answered yet: \
             tern is out of reach, so BBBBBB can't be told now",
            "out of reach, its session may yet take it"
        );
        let mut other = wanting("BBBBBB", "tern", "question", None);
        other.id = "another".to_owned();
        look(vec![other]);
        assert_eq!(
            line_saying("BBBBBB on tern can't be answered: ").await,
            "the secret ask from BBBBBB on tern can't be answered: \
             another session goes by BBBBBB there now",
            "each time it is steered again, it is for its own session alone"
        );
        let said = crate::lines::said();
        let yet = said.iter().filter(|line| line.contains("answered yet"));
        assert_eq!(yet.count(), 2, "each is said once to be kept: {said:?}");
    }

    #[tokio::test]
    async fn an_answer_kept_is_let_go_after_an_hour() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let shared = asking_node(dir.path(), r#"{"state":"ran"}"#);
        let asker = wanting("AAAAAA", "tern", KIND, Some("{}"));
        shared.lock().state.set_sessions(vec![asker]);
        shared.ask_secrets();
        let kept = answered_in(dir.path()).await;
        assert!(kept.contains(" can't be answered yet: "), "kept: {kept}");
        tokio::time::pause();
        tokio::time::advance(ANSWER_KEPT).await;
        tokio::time::resume();
        assert_eq!(
            line_saying(" can't be answered: ").await,
            "the secret ask from AAAAAA on tern can't be answered: \
             it was kept an hour and its machine couldn't be given it",
            "its session wanting it still, an hour is as long as it is kept"
        );
    }

    // The council on this change: an answer kept was steered again
    // without asking whether its session wanted it still.
    #[tokio::test]
    async fn an_answer_kept_is_not_given_once_its_session_wants_it_no_more() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let shared = asking_node(dir.path(), r#"{"state":"ran"}"#);
        let asking = shared.secret_asks.clone().expect("it asks for secrets");
        // A session here, whose inbox this node writes itself, and a
        // file standing where that inbox would be made.
        let asker = wanting("CCCCCC", "skiff", KIND, Some("{}"));
        let ask = Ask {
            session: asker.id.clone(),
            address: asker.address.clone(),
            machine: asker.machine.clone(),
            want: format!("{KIND}@2026-12-02T18:59:00Z"),
            asked: "{}".to_owned(),
            quest: None,
        };
        let inbox = dir.path().join("steer").join("CCCCCC");
        std::fs::create_dir_all(dir.path().join("steer")).expect("the inboxes are made");
        std::fs::write(&inbox, "").expect("a file in its place");
        shared.lock().state.set_sessions(vec![asker]);
        let said = ["its answer was given", "its answer wasn't given"].map(str::to_owned);
        let node = shared.clone();
        let answering = tokio::spawn(async move {
            let line = r#"{"state":"ran"}"#;
            node.answer_kept(&asking, &ask, line, said).await;
        });
        let yet = line_saying("its answer wasn't given yet: ").await;
        assert!(
            yet.contains(": its inbox refused it: "),
            "kept while its inbox refuses it: {yet}"
        );
        // Its inbox can be made now, but its session has lowered the
        // want, both before the node looks again.
        std::fs::remove_file(&inbox).expect("the file goes");
        let lowered = wanting("CCCCCC", "skiff", "question", None);
        shared.lock().state.set_sessions(vec![lowered]);
        shared.ask_secrets();
        let ended = tokio::time::timeout(PATIENCE, answering).await;
        ended.expect("it is let go").expect("its task ends whole");
        assert!(!inbox.exists(), "nothing is written for a want lowered");
        assert_eq!(
            line_saying("its answer wasn't given: ").await,
            "its answer wasn't given: its session no longer stands there to take it",
            "and the log says why it is let go"
        );
    }

    // The council on this change: a room whose inbox refuses each
    // write, naming a new want at each word, would have as many
    // answers kept for it as it chose.
    #[tokio::test]
    async fn no_more_answers_are_kept_for_a_machine_than_it_may_have_asks() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let shared = asking_node(dir.path(), r#"{"state":"ran"}"#);
        let asking = shared.secret_asks.clone().expect("it asks for secrets");
        let answer = |ask: Ask| {
            let (node, asking) = (shared.clone(), asking.clone());
            let said = [" was given", " wasn't given"].map(|how| format!("{}{how}", ask.address));
            tokio::spawn(async move {
                let line = r#"{"state":"ran"}"#;
                node.answer_kept(&asking, &ask, line, said).await;
            })
        };
        let lowered = || {
            shared.lock().state.set_sessions(Vec::new());
            shared.ask_secrets();
        };
        // Sessions on tern, which no link reaches: one more than a
        // machine may have asks before the person.
        let names = ["AAAAAA", "BBBBBB", "CCCCCC", "DDDDDD", "EEEEEE"];
        let sessions = names.map(|name| wanting(name, "tern", KIND, Some("{}")));
        shared.lock().state.set_sessions(sessions.to_vec());
        let mut standing = asks(&sessions);
        let last = standing.pop().expect("the fifth");
        assert_eq!(standing.len(), EACH_MACHINE, "as many as may be put");
        let mut kept = Vec::new();
        for ask in standing {
            let yet = format!("{} wasn't given yet: ", ask.address);
            kept.push(answer(ask));
            line_saying(&yet).await;
        }
        // The fifth is steered once and not kept.
        let past = format!("{} wasn't given", last.address);
        let ended = tokio::time::timeout(PATIENCE, answer(last)).await;
        ended.expect("it isn't kept").expect("its task ends whole");
        assert_eq!(
            line_saying(&past).await,
            format!("{past}: no link reaches tern now; tern has 4 answers kept for it already"),
        );
        // Those kept are let go as their sessions go, and each gives
        // back its place: one answered after is kept again.
        lowered();
        for task in kept {
            let ended = tokio::time::timeout(PATIENCE, task).await;
            ended.expect("it is let go").expect("its task ends whole");
        }
        let after = wanting("FFFFFF", "tern", KIND, Some("{}"));
        shared.lock().state.set_sessions(vec![after.clone()]);
        let waiting = answer(asks(&[after]).remove(0));
        line_saying("FFFFFF wasn't given yet: ").await;
        lowered();
        let ended = tokio::time::timeout(PATIENCE, waiting).await;
        ended.expect("it is let go").expect("its task ends whole");
    }

    /// The ask `asker` raised, wherever it runs.
    fn ask_of(asker: &Session) -> Ask {
        Ask {
            session: asker.id.clone(),
            address: asker.address.clone(),
            machine: asker.machine.clone(),
            want: format!("{KIND}@2026-12-02T18:59:00Z"),
            asked: "{}".to_owned(),
            quest: None,
        }
    }

    /// Has `shared` answer `ask`, saying how that went after `who`.
    fn answering(shared: &Shared<Memory>, ask: Ask, who: &str) -> tokio::task::JoinHandle<()> {
        let asking = shared.secret_asks.clone().expect("it asks for secrets");
        let said = [" was given", " wasn't given"].map(|how| format!("{who}{how}"));
        let node = shared.clone();
        tokio::spawn(async move {
            let line = r#"{"state":"ran"}"#;
            node.answer_kept(&asking, &ask, line, said).await;
        })
    }

    /// A node answering the ask of CCCCCC, a session here that left on
    /// a carry to wren this node told of and is said nowhere since: the
    /// node, where its inbox would be made, the session, the answering.
    fn answering_one_gone(
        dir: &Path,
    ) -> (
        Shared<Memory>,
        std::path::PathBuf,
        Session,
        tokio::task::JoinHandle<()>,
    ) {
        let shared = asking_node(dir, r#"{"state":"ran"}"#);
        let asker = wanting("CCCCCC", "skiff", KIND, Some("{}"));
        let left = carry("cccccc", "skiff", "wren");
        let told = shared.store.put_told_carries("skiff", &[left]);
        told.expect("the carry is told");
        let answering = answering(&shared, ask_of(&asker), "its answer");
        (shared, dir.join("steer").join("CCCCCC"), asker, answering)
    }

    /// Has `shared` judge `sessions` as the sessions' next word.
    fn word(shared: &Shared<Memory>, sessions: Vec<Session>) {
        shared.lock().state.set_sessions(sessions);
        shared.ask_secrets();
    }

    /// Has `shared` answer the ask of `one`, which is steered at once
    /// and not held: the line saying how that went.
    async fn answered_unheld(shared: &Shared<Memory>, one: &Session) -> String {
        let answering = answering(shared, ask_of(one), &one.address);
        let ended = tokio::time::timeout(PATIENCE, answering).await;
        ended.expect("it isn't held").expect("its task ends whole");
        line_saying(&format!("{} wasn't given", one.address)).await
    }

    /// Holds the answer of CCCCCC for its carry in a node under `dir`,
    /// then has it judge `sessions`, at which it is let go with
    /// nothing written: the line saying why.
    async fn held_then_let_go(dir: &Path, sessions: Vec<Session>) -> String {
        let (shared, inbox, _, answering) = answering_one_gone(dir);
        line_saying(" yet: its session left skiff on a carry").await;
        word(&shared, sessions);
        let ended = tokio::time::timeout(PATIENCE, answering).await;
        ended.expect("it is let go").expect("its task ends whole");
        assert!(!inbox.exists(), "nothing was written for it");
        line_saying("its answer wasn't given: ").await
    }

    /// Has the hour an answer is kept pass at once.
    async fn an_hour_passes() {
        tokio::time::pause();
        tokio::time::advance(ANSWER_KEPT).await;
        tokio::time::resume();
    }

    // Row 21 (259FDF08 c38e5dab): a carry takes no inbox along, so an
    // answer steered where its session left on one was written for a
    // session that never reads it there, or dropped as it found none.
    #[tokio::test]
    async fn an_answer_is_held_while_its_session_has_left_on_a_carry() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let (shared, inbox, asker, answering) = answering_one_gone(dir.path());
        assert_eq!(
            line_saying("its answer w").await,
            "its answer wasn't given yet: its session left skiff on a carry \
             and is said to run nowhere since"
        );
        // Parked where it left, it would take what is steered there,
        // and the carries can't be read at the sessions' next word:
        // unread is not none told, so it is held still.
        shared.store.fail_told_reads(true);
        word(&shared, vec![parked(&asker)]);
        let unread = line_saying(" told of its carries can't be read, so ").await;
        assert!(unread.starts_with("what skiff told of its carries can't be read"));
        // And at the word after, which reads them again.
        let failed = shared.store.told_reads_failed();
        word(&shared, vec![parked(&asker)]);
        let read = tokio::time::timeout(PATIENCE, async {
            while shared.store.told_reads_failed() == failed {
                tokio::time::sleep(Duration::from_millis(10)).await;
            }
        });
        read.await.expect("the carries are read again at that word");
        assert!(!inbox.exists(), "nothing is written while it is held");
        // Landed on wren, it takes nothing here.
        shared.store.fail_told_reads(false);
        let landed = wanting("CCCCCC", "skiff", "question", None);
        word(&shared, vec![carried(&landed, "CCCCCC", "wren")]);
        let ended = tokio::time::timeout(PATIENCE, answering).await;
        ended.expect("it is let go").expect("its task ends whole");
        assert_eq!(
            line_saying("its answer wasn't given: ").await,
            "its answer wasn't given: its session no longer stands there to take it"
        );
        assert!(!inbox.exists(), "and nothing was written at any word");
        // Held through three judgings, and unread at two, the log said
        // each once.
        let said = crate::lines::said();
        let times = |part: &str| said.iter().filter(|line| line.contains(part)).count();
        assert_eq!(times(" yet: its session left skiff "), 1, "{said:?}");
        assert_eq!(times(" told of its carries can't be read"), 1, "{said:?}");
    }

    // The council on the rebuild: only this node and the machine an ask
    // came from are believed of a carry, and the other tests here tell
    // one as this node's own. The cases of one of the two unread beside
    // the other read (-000051) are steps here, not tests of their own:
    // they held before they were pinned.
    #[tokio::test]
    async fn an_answer_is_held_by_what_its_machines_node_told_and_no_bystanders() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let shared = asking_node(dir.path(), r#"{"state":"ran"}"#);
        let [told, bystood, unread, late, ours] =
            ["AAAAAA", "BBBBBB", "DDDDDD", "EEEEEE", "FFFFFF"]
                .map(|name| wanting(name, "tern", KIND, Some("{}")));
        let left = |one: &Session| carry(&one.id, "tern", "wren");
        // Tern's own node tells that three of them left it, this node
        // that one more did, and osprey, a bystander, says so of the
        // last.
        let terns = [left(&told), left(&unread), left(&late)];
        let terns = shared.store.put_told_carries("tern", &terns);
        terns.expect("tern's carries are told");
        let own = shared.store.put_told_carries("skiff", &[left(&ours)]);
        own.expect("this node's carries are told");
        let ospreys = shared.store.put_told_carries("osprey", &[left(&bystood)]);
        ospreys.expect("osprey's carries are told");
        let held = answering(&shared, ask_of(&told), "AAAAAA");
        assert_eq!(
            line_saying("AAAAAA wasn't given").await,
            "AAAAAA wasn't given yet: its session left tern on a carry \
             and is said to run nowhere since"
        );
        let said = answered_unheld(&shared, &bystood).await;
        assert!(!said.contains(" yet: "), "a bystander's holds none: {said}");
        // Tern's unread, no other is held, though tern told that it
        // left: this node's own, read, says nothing of it.
        shared.store.fail_told_reads_of("tern", true);
        let said = answered_unheld(&shared, &unread).await;
        assert!(!said.contains(" yet: "), "unread, no other is held: {said}");
        line_saying("what tern told of its carries can't be read, so ").await;
        one_held_through_a_teller_unread(&shared, &held).await;
        // Tern's unread again, one is held by what this node's own,
        // read, told.
        shared.store.fail_told_reads_of("tern", true);
        let failed = shared.store.told_reads_failed();
        let own = answering(&shared, ask_of(&ours), "FFFFFF");
        assert_eq!(
            line_saying("FFFFFF wasn't given").await,
            "FFFFFF wasn't given yet: its session left tern on a carry \
             and is said to run nowhere since"
        );
        let failed = shared.store.told_reads_failed() - failed;
        assert_eq!(failed, 1, "tern's was unread as it was judged");
        shared.store.fail_told_reads_of("tern", false);
        // This node's own unread, one more is held by what tern, read,
        // told.
        shared.store.fail_told_reads_of("skiff", true);
        let more = answering(&shared, ask_of(&late), "EEEEEE");
        assert_eq!(
            line_saying("EEEEEE wasn't given").await,
            "EEEEEE wasn't given yet: its session left tern on a carry \
             and is said to run nowhere since"
        );
        assert_eq!(unread_said("skiff"), 1, "said of the one unread");
        // And those held stay held through it, at two words more.
        let all = [&held, &own, &more];
        let made = shared.store.told_reads_made();
        word(&shared, Vec::new());
        read_with_held(&shared, made + 6, &all).await;
        word(&shared, Vec::new());
        read_with_held(&shared, made + 12, &all).await;
        assert_eq!(unread_said("skiff"), 1, "said once through its outage");
        // Read again, those held go as their sessions land elsewhere.
        shared.store.fail_told_reads_of("skiff", false);
        let landed = ["AAAAAA", "EEEEEE", "FFFFFF"].map(|name| {
            let landed = wanting(name, "tern", "question", None);
            carried(&landed, name, "wren")
        });
        word(&shared, landed.to_vec());
        for held in [held, more, own] {
            let ended = tokio::time::timeout(PATIENCE, held).await;
            ended.expect("it is let go").expect("its task ends whole");
        }
    }

    // The same council (-000051): an ask naming no session can't be
    // held for a carry, so nothing told is read for it.
    #[tokio::test]
    async fn an_answer_for_an_ask_naming_no_session_reads_no_carries_told() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let shared = asking_node(dir.path(), r#"{"state":"ran"}"#);
        let mut nameless = ask_of(&wanting("GGGGGG", "tern", KIND, Some("{}")));
        nameless.session = String::new();
        shared.store.fail_told_reads(true);
        let answering = answering(&shared, nameless, "GGGGGG");
        let ended = tokio::time::timeout(PATIENCE, answering).await;
        ended.expect("it isn't held").expect("its task ends whole");
        let said = line_saying("GGGGGG wasn't given").await;
        assert!(!said.contains(" yet: "), "it is steered at once: {said}");
        assert_eq!(
            shared.store.told_reads_made(),
            0,
            "and no carries told are read for it"
        );
        assert_eq!(
            unread_said("skiff") + unread_said("tern"),
            0,
            "so neither is said unread for it"
        );
    }

    /// How many times the log said what `teller` told of its carries
    /// can't be read.
    fn unread_said(teller: &str) -> usize {
        let line = format!("what {teller} told of its carries can't be read, so ");
        let said = crate::lines::said().into_iter();
        said.filter(|said| said.starts_with(&line)).count()
    }

    /// Waits until `shared`'s store has made `made` reads of one
    /// machine's told carries, each answer of `held` held meanwhile.
    async fn read_with_held(
        shared: &Shared<Memory>,
        made: usize,
        held: &[&tokio::task::JoinHandle<()>],
    ) {
        let read = tokio::time::timeout(PATIENCE, async {
            while shared.store.told_reads_made() < made {
                let all = held.iter().all(|one| !one.is_finished());
                assert!(all, "one held stays held, a teller unread");
                tokio::time::sleep(Duration::from_millis(10)).await;
            }
        });
        read.await.expect("the carries told are read at that word");
    }

    /// With tern's told carries unread and this node's own saying
    /// nothing of it, has `shared` judge three times more, tern's read
    /// at the second: `held`, held by what tern told, stays so, and
    /// the log says tern's can't be read once for the first outage and
    /// again for the next. It leaves them reading.
    async fn one_held_through_a_teller_unread(
        shared: &Shared<Memory>,
        held: &tokio::task::JoinHandle<()>,
    ) {
        let whole: Vec<String> = shared.store.told_carries().into_keys().collect();
        assert_eq!(
            whole,
            ["osprey", "skiff"],
            "read whole, only tern's is left out"
        );
        let (made, failed) = (
            shared.store.told_reads_made(),
            shared.store.told_reads_failed(),
        );
        word(shared, Vec::new());
        read_with_held(shared, made + 2, &[held]).await;
        let failed = shared.store.told_reads_failed() - failed;
        assert_eq!(failed, 1, "tern's was unread at that word");
        // They read at the next word, by when the first's are read.
        shared.store.fail_told_reads_of("tern", false);
        word(shared, Vec::new());
        read_with_held(shared, made + 4, &[held]).await;
        assert!(!held.is_finished(), "one held stays held, a teller unread");
        assert_eq!(
            (unread_said("tern"), unread_said("skiff")),
            (1, 0),
            "said once through one outage, and of the one unread"
        );
        // And fail again at the word after.
        shared.store.fail_told_reads_of("tern", true);
        word(shared, Vec::new());
        let again = tokio::time::timeout(PATIENCE, async {
            while unread_said("tern") < 2 {
                tokio::time::sleep(Duration::from_millis(10)).await;
            }
        });
        again.await.expect("the next outage is said again");
        shared.store.fail_told_reads_of("tern", false);
        assert!(!held.is_finished(), "and it is held through that too");
    }

    // The same council: one held was let go only as its session landed
    // elsewhere or its hour was up, whatever the sessions said since.
    #[tokio::test]
    async fn an_answer_held_for_a_carry_is_not_given_once_its_session_wants_it_no_more() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        // Its session runs here again, wanting a question answered now.
        let lowered = wanting("CCCCCC", "skiff", "question", None);
        assert_eq!(
            held_then_let_go(dir.path(), vec![lowered]).await,
            "its answer wasn't given: its session no longer stands there to take it"
        );
    }

    #[tokio::test]
    async fn an_answer_held_for_a_carry_is_let_go_once_another_goes_by_its_address() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let mut other = wanting("CCCCCC", "skiff", "question", None);
        other.id = "another".to_owned();
        assert_eq!(
            held_then_let_go(dir.path(), vec![other]).await,
            "its answer wasn't given: another session goes by CCCCCC there now",
            "at that word, not held on to its hour"
        );
    }

    // And the hour of one held from the first, never steered.
    #[tokio::test]
    async fn an_answer_held_to_its_hour_is_steered_once_to_its_session_parked_there() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let (shared, inbox, asker, answering) = answering_one_gone(dir.path());
        line_saying(" yet: its session left skiff on a carry").await;
        // Parked where it left, it stands there to take it, which no
        // word of the sessions says before the hour is up.
        shared.lock().state.set_sessions(vec![parked(&asker)]);
        assert!(!inbox.exists(), "nothing is written while it is held");
        an_hour_passes().await;
        let ended = tokio::time::timeout(PATIENCE, answering).await;
        ended.expect("it is answered").expect("its task ends whole");
        assert_eq!(
            line_saying("answer was given").await,
            "its answer was given"
        );
        assert!(inbox.is_dir(), "steered the once, it is in its inbox");
    }

    #[tokio::test]
    async fn an_answer_held_to_its_hour_is_let_go_where_its_session_is_said_no_more() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let (_shared, inbox, _, answering) = answering_one_gone(dir.path());
        line_saying(" yet: its session left skiff on a carry").await;
        an_hour_passes().await;
        let ended = tokio::time::timeout(PATIENCE, answering).await;
        ended
            .expect("it is held no longer")
            .expect("its task ends whole");
        assert_eq!(
            line_saying("its answer wasn't given: ").await,
            "its answer wasn't given: its session no longer stands there to take it"
        );
        assert!(!inbox.exists(), "and nothing was written");
    }

    #[tokio::test]
    async fn an_answer_held_for_a_carry_is_given_once_its_session_runs_there_again() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let (shared, inbox, asker, answering) = answering_one_gone(dir.path());
        let held = line_saying("its answer w").await;
        assert!(held.contains(" yet: its session left skiff "), "{held}");
        assert!(!inbox.exists(), "nothing is written while it is held");
        // The carry came to nothing, and its session runs here again.
        word(&shared, vec![asker]);
        let ended = tokio::time::timeout(PATIENCE, answering).await;
        ended.expect("it is answered").expect("its task ends whole");
        assert_eq!(
            line_saying("answer was given").await,
            "its answer was given"
        );
        assert!(inbox.is_dir(), "and it is in its inbox");
    }

    // The same ruling, (3): one whose steer had failed and that was then
    // held was let go at the hour with no last steer.
    #[tokio::test]
    async fn an_answer_held_after_its_steer_failed_is_steered_once_more_at_its_hour() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let shared = asking_node(dir.path(), r#"{"state":"ran"}"#);
        let asker = wanting("CCCCCC", "skiff", KIND, Some("{}"));
        // A file stands where its inbox would be made.
        let inbox = dir.path().join("steer").join("CCCCCC");
        std::fs::create_dir_all(dir.path().join("steer")).expect("the inboxes are made");
        std::fs::write(&inbox, "").expect("a file in its place");
        shared.lock().state.set_sessions(vec![asker.clone()]);
        let answering = answering(&shared, ask_of(&asker), "its answer");
        let yet = line_saying("its answer wasn't given yet: ").await;
        assert!(yet.contains(": its inbox refused it: "), "kept: {yet}");
        // Its session leaves on a carry, so it is held, which the log
        // says as what it waits on changes.
        let left = carry("cccccc", "skiff", "wren");
        let told = shared.store.put_told_carries("skiff", &[left]);
        told.expect("the carry is told");
        word(&shared, Vec::new());
        line_saying(" yet: its session left skiff on a carry").await;
        // Its inbox can be made by now and its session runs here again,
        // which no word of the sessions says before the hour is up.
        std::fs::remove_file(&inbox).expect("the file goes");
        shared.lock().state.set_sessions(vec![asker]);
        an_hour_passes().await;
        let ended = tokio::time::timeout(PATIENCE, answering).await;
        ended.expect("it is answered").expect("its task ends whole");
        assert_eq!(
            line_saying("answer was given").await,
            "its answer was given"
        );
        assert!(inbox.is_dir(), "steered a last time, it is in its inbox");
    }

    // The council on the first build: a machine telling of carries
    // could have as many answers held for it as it chose.
    #[tokio::test]
    async fn no_more_answers_are_held_for_carries_than_are_kept_for_a_machine() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let shared = asking_node(dir.path(), r#"{"state":"ran"}"#);
        let names = ["AAAAAA", "BBBBBB", "CCCCCC", "DDDDDD", "EEEEEE"];
        let sessions = names.map(|name| wanting(name, "tern", KIND, Some("{}")));
        // Each left tern on a carry this node asked tern's node to make.
        let left = sessions
            .each_ref()
            .map(|one| carry(&one.id, "tern", "wren"));
        let told = shared.store.put_told_carries("skiff", &left);
        told.expect("the carries are told");
        let [held @ .., last] = sessions;
        let mut kept = Vec::new();
        for one in held {
            kept.push(answering(&shared, ask_of(&one), &one.address));
            let yet = format!("{} wasn't given yet: its session left tern ", one.address);
            line_saying(&yet).await;
        }
        assert_eq!(
            kept.len(),
            EACH_MACHINE,
            "as many as are kept for a machine"
        );
        // The fifth is steered at once, as it was before any was held.
        let fifth = answering(&shared, ask_of(&last), &last.address);
        let ended = tokio::time::timeout(PATIENCE, fifth).await;
        ended.expect("it isn't held").expect("its task ends whole");
        let said = line_saying("EEEEEE wasn't given").await;
        assert!(
            !said.contains(" yet: "),
            "steered once and not held: {said}"
        );
        // Those held go as their sessions land elsewhere.
        let landed = names.map(|name| {
            let landed = wanting(name, "tern", "question", None);
            carried(&landed, name, "wren")
        });
        word(&shared, landed.to_vec());
        for one in kept {
            let ended = tokio::time::timeout(PATIENCE, one).await;
            ended.expect("it is let go").expect("its task ends whole");
        }
    }

    #[test]
    fn an_answer_is_held_only_for_a_carry_its_session_left_on_and_runs_nowhere_since() {
        let asker = wanting("AAAAAA", "tern", KIND, Some("{}"));
        let ask = asks(std::slice::from_ref(&asker)).remove(0);
        let held = |here: &[Value], there: &[Value], sessions: &[Session]| {
            gone_on_a_carry([here, there], sessions, &ask)
        };
        let left = || carry("aaaaaa", "tern", "wren");
        // As this node tells of one it asked tern's node to make, in the
        // line it keeps of it, or as tern's node tells of its own; its
        // session said nowhere, or parked or out of reach where it left.
        let line = json!({
            "at": "2026-12-02T19:05:00Z", "by": "person", "session": "aaaaaa",
            "address": "AAAAAA", "quest": "QEST-20261202-AB12CD", "from": "tern",
            "to": "wren", "left": true,
        });
        assert!(
            held(&[line], &[], &[]),
            "as this node tells of one it asked"
        );
        assert!(
            held(&[], &[left()], &[parked(&asker)]),
            "as its machine's does"
        );
        let mut away = asker.clone();
        away.state = State::Unreachable;
        assert!(held(&[left()], &[], &[away]), "out of reach where it left");
        // Not one only ordered, whose session runs there still and waits
        // on its answer; nor one refused, one of another session, one
        // from elsewhere, one ordered before it asked or at no time.
        for told in [
            but(left(), "left", json!(false)),
            but(left(), "refused", json!("it is busy")),
            carry("bbbbbb", "tern", "wren"),
            carry("aaaaaa", "osprey", "wren"),
            but(left(), "at", json!("2026-12-02T18:58:59Z")),
            but(left(), "at", Value::Null),
        ] {
            let one = std::slice::from_ref(&told);
            assert!(!held(one, &[], &[]) && !held(&[], one, &[]), "{told}");
        }
        // One ordered the second the want was raised is no earlier.
        let at_once = but(left(), "at", json!("2026-12-02T18:59:00Z"));
        assert!(held(&[at_once], &[], &[]), "ordered as it asked");
        // Nor once its session runs, there again or where it landed.
        assert!(!held(&[left()], &[], std::slice::from_ref(&asker)), "back");
        let landed = carried(&asker, "AAAAAA", "wren");
        assert!(!held(&[left()], &[], &[landed]), "landed elsewhere");
        // The newest carry of it either tells of is the one that says,
        // whatever is told of other sessions since, and each teller's
        // by itself: neither takes back what the other tells.
        let ordered = but(left(), "left", json!(false));
        assert!(
            !held(&[ordered.clone(), left()], &[], &[]),
            "ordered again since"
        );
        let others = carry("bbbbbb", "tern", "wren");
        assert!(held(&[others, left()], &[], &[]), "another's since");
        assert!(held(&[left()], &[ordered], &[]), "this node's own says");
        // Nor is one held for an ask that names no session.
        let mut unnamed = ask.clone();
        unnamed.session.clear();
        let nameless = but(left(), "session", json!(""));
        assert!(!gone_on_a_carry([&[nameless], &[]], &[], &unnamed), "no id");
    }

    #[test]
    fn an_answer_is_kept_only_for_a_session_still_there_to_take_it() {
        let asker = wanting("AAAAAA", "tern", KIND, Some("{}"));
        let ask = asks(std::slice::from_ref(&asker)).pop().expect("one");
        let stands = |session: Session| awaited(&[session], &ask);
        assert!(stands(asker.clone()), "running, and wanting it still");
        assert!(stands(parked(&asker)), "parked, it says no wants");
        let mut away = asker.clone();
        away.state = State::Unreachable;
        assert!(stands(away), "out of reach, it may come back");
        let mut ended = asker.clone();
        ended.state = State::Ended;
        assert!(!stands(ended), "ended, it takes nothing");
        let lowered = wanting("AAAAAA", "tern", "question", None);
        assert!(!stands(lowered), "wanting it no more");
        assert!(!stands(carried(&asker, "AAAAAA", "wren")), "said elsewhere");
        let mut other = asker.clone();
        other.id = "another".to_owned();
        assert!(!stands(other), "another goes by its address there");
        assert!(!awaited(&[], &ask), "said no more");
    }

    #[test]
    fn an_answer_that_may_be_in_its_inbox_is_not_steered_again() {
        for why in [
            "no link reaches tern now",
            "the link to tern has just dropped",
            "tern is out of reach, so AAAAAA can't be told now",
            "its inbox refused it: File exists (os error 17)",
        ] {
            assert!(unwritten(why), "nothing was written: {why}");
        }
        // One that went to a link may have been written there, and one
        // refused in other words is refused the same again.
        for why in [
            "tern didn't answer within 10s",
            "the link to tern dropped before it answered",
            "no session goes by AAAAAA now",
            "AAAAAA runs on wren now, not on tern, where it asked from",
            "an agent can't speak as the person",
        ] {
            assert!(!unwritten(why), "it is not steered again: {why}");
        }
    }

    #[test]
    fn an_ask_that_ended_is_neither_stopped_nor_run_again() {
        let asking = Asking::new(shell("true")).expect("a command");
        let standing = asked(&[wanting("AAAAAA", "tern", KIND, Some("{}"))], "skiff");
        let (ask, mut stopped) = asking.moved(&standing).pop().expect("one");
        asking.ended(&ask);
        let heard = wanting("AAAAAA", "tern", "question", None);
        let lowered = asked(&[heard], "skiff");
        assert!(asking.moved(&lowered).is_empty(), "nothing to run");
        assert!(asking.moved(&standing).is_empty(), "nor run again");
        assert!(
            matches!(
                stopped.try_recv(),
                Err(oneshot::error::TryRecvError::Closed)
            ),
            "what stops it was let go of, never told"
        );
    }

    #[test]
    fn a_command_naming_nothing_runs_nothing() {
        assert!(Asking::new(Vec::new()).is_none(), "no command, no asking");
    }

    #[test]
    fn the_command_is_told_the_worker_machine_the_session_and_its_quest() {
        let asking = Asking::new(shell("true")).expect("a command");
        let mut ask = asks(&[wanting("AAAAAA", "tern", KIND, Some("{}"))])
            .pop()
            .expect("one");
        let named: Vec<String> = asking.words(&ask).into_iter().skip(3).collect();
        assert_eq!(
            named,
            [
                "--from",
                "tern",
                "--session",
                "AAAAAA",
                "--quest",
                "QEST-20261202-AB12CD",
                "--quest-title",
                "A quest"
            ],
            "after its own words"
        );
        ask.quest = None;
        assert_eq!(asking.words(&ask).len(), 7, "no quest, none named");
    }

    #[test]
    fn the_answer_goes_to_the_want_from_the_machine() {
        let steered = answer("secret-ask@2026-12-02T18:59:00Z", r#"{"state":"ran"}"#);
        assert_eq!(
            steered,
            json!({
                "act": "answer",
                "want": "secret-ask@2026-12-02T18:59:00Z",
                "other": r#"{"state":"ran"}"#,
                "from": "machine",
            })
        );
        crate::steer::Steer::new("AAAAAA", &steered).expect("a steer the node takes");
        let unasked: Value = serde_json::from_str(&unasked("no line")).expect("JSON");
        assert_eq!(unasked, json!({"state": "unasked", "why": "no line"}));
    }

    // ISXEG8 (27471493) and the council on #720 (F13): the person is shown
    // the machine an ask came from, so its answer is for the session
    // there, never one going by its address on another machine.
    #[tokio::test]
    async fn an_answer_goes_only_to_the_machine_its_ask_came_from() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let shared = asking_node(dir.path(), r#"{"state":"ran"}"#);
        let asker = wanting("AAAAAA", "tern", KIND, Some("{}"));
        shared.lock().state.set_sessions(vec![asker.clone()]);
        shared.ask_secrets();
        // Carried home under its address while the person reads its ask.
        let mut home = asker;
        home.machine = "skiff".to_owned();
        shared.lock().state.set_sessions(vec![home]);
        assert_eq!(
            answered_in(dir.path()).await,
            "the secret ask from AAAAAA on tern can't be answered: \
             AAAAAA runs on skiff now, not on tern, where it asked from",
            "its answer is refused once its session runs elsewhere"
        );
        assert!(
            !dir.path().join("steer").join("AAAAAA").exists(),
            "and nothing is left for the session going by its address here"
        );

        // 259FDF08 (45172d3f): a carry as it lands, under a new address
        // and its presence where it asked from gone, a node holding one
        // of a session, while its answer is on its way.
        let dir = tempfile::tempdir().expect("a temporary folder");
        let shared = asking_node(dir.path(), r#"{"state":"ran"}"#);
        let asker = wanting("BBBBBB", "tern", KIND, Some("{}"));
        shared.lock().state.set_sessions(vec![asker.clone()]);
        shared.ask_secrets();
        let landed = carried(&asker, "LANDED", "skiff");
        shared.lock().state.set_sessions(vec![landed]);
        let _gate = let_answer(dir.path());
        assert_eq!(
            line_saying("from BBBBBB on tern can't be answered").await,
            "the secret ask from BBBBBB on tern can't be answered: \
             no session goes by BBBBBB now",
            "its answer is refused once its session has left"
        );
        assert!(
            !dir.path().join("steer").join("LANDED").exists(),
            "and nothing is left for the address it landed under"
        );
    }

    // The council on this change (its F1 and F8): nothing proved an
    // answer is still sent to the machine it asked from, and a session
    // going by the address on another machine denied the asker its own.
    #[tokio::test]
    async fn an_answer_is_sent_to_its_machine_whoever_goes_by_its_address_elsewhere() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let shared = asking_node(dir.path(), r#"{"state":"ran"}"#);
        let asker = wanting("AAAAAA", "tern", KIND, Some("{}"));
        shared.lock().state.set_sessions(vec![asker.clone()]);
        shared.ask_secrets();
        // Another session comes to go by its address on wren.
        let mut twin = wanting("AAAAAA", "wren", "question", None);
        twin.id = "twin".to_owned();
        shared.lock().state.set_sessions(vec![asker, twin]);
        // No link reaches tern here, so the link saying so is the answer
        // on its way there: it was neither refused nor sent to wren.
        assert_eq!(
            answered_in(dir.path()).await,
            "the secret ask from AAAAAA on tern can't be answered yet: \
             no link reaches tern now",
            "its answer is sent to tern, where it asked from"
        );
        assert!(
            !dir.path().join("steer/AAAAAA").exists(),
            "nothing is written for the address on this machine"
        );
        // The council on #817 (round -000009 F104): an answer was for
        // whoever went by the address there by then. Another session
        // comes to go by it on tern, saying the same want.
        let asker = wanting("BBBBBB", "tern", KIND, Some("{}"));
        shared.lock().state.set_sessions(vec![asker.clone()]);
        shared.ask_secrets();
        line_saying("from BBBBBB on tern (").await;
        let mut other = asker;
        other.id = "other".to_owned();
        shared.lock().state.set_sessions(vec![other]);
        shared.ask_secrets();
        let gate = let_answer(dir.path());
        assert_eq!(
            line_saying("from BBBBBB on tern can't be answered").await,
            "the secret ask from BBBBBB on tern can't be answered: \
             another session goes by BBBBBB there now",
            "the session that asked is the one answered, or none"
        );
        drop(gate);
    }

    // The council on #720 (round -000017 C and E, -000057 F4, -000098
    // F9): the realm's machines were read, from files, on the node's one
    // thread each time the sessions were judged, and no node drove the
    // end of a session gone from a room a link reaches.
    #[tokio::test]
    async fn a_look_for_asks_waits_on_no_read_of_the_machines() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let shared = asking_node(dir.path(), r#"{"state":"ran"}"#);
        let tern = crate::placement::tests::machine("tern", "linux", 32, &[]);
        shared.store.put_machine(&tern).expect("tern is kept");
        let asker = wanting("AAAAAA", "tern", KIND, Some("{}"));
        shared.lock().state.set_sessions(vec![asker.clone()]);
        let asking = shared.secret_asks.clone().expect("it asks for secrets");
        // Told of each read of the machines, none of them held yet.
        let (begun, reads) = std::sync::mpsc::channel();
        drop(shared.store.hold_machines(begun));
        shared.ask_secrets();
        line_saying("is put to the person").await;
        shared.ask_secrets();
        assert!(
            reads.try_recv().is_err(),
            "while each ask's session is heard, no file says more than it does"
        );
        // Parked where it asked from, it is said still, so no file says
        // whether it ended either.
        shared.lock().state.set_sessions(vec![parked(&asker)]);
        shared.ask_secrets();
        assert!(
            reads.try_recv().is_err() && !asking.looks.asked().running,
            "nor while its session is said, though no want of it is heard"
        );
        let (begun, reads) = std::sync::mpsc::channel();
        let held = shared.store.hold_machines(begun);
        // Lets the machines be read only once the looks have come back
        // and a read of them waits; a look that waits on the read itself
        // is given up on, so it fails rather than hangs.
        let (back, came_back) = std::sync::mpsc::channel::<()>();
        let letting_go = std::thread::spawn(move || {
            let came = came_back.recv_timeout(Duration::from_secs(10)).is_ok();
            let read = came && reads.recv_timeout(PATIENCE).is_ok();
            drop(held);
            (read, read && reads.recv_timeout(PATIENCE).is_ok())
        });
        // Its session is said no more, and only the machines a link
        // reaches say whether it ended.
        shared.lock().state.set_sessions(Vec::new());
        shared.ask_secrets();
        // A look while that read waits starts none of its own: it is
        // served by one more after it.
        shared.ask_secrets();
        assert!(asking.looks.asked().again, "one read runs at a time");
        // Given up on, it no longer listens.
        let _ = back.send(());
        let (apart, again) = tokio::task::spawn_blocking(move || letting_go.join())
            .await
            .expect("it is waited on")
            .expect("it lets the read go");
        assert!(
            apart,
            "the look comes back while its read of the machines still waits"
        );
        assert!(
            again,
            "and they are read once more for the look made meanwhile"
        );
        assert_eq!(
            line_saying("taken back").await,
            "the secret ask from AAAAAA on tern was lowered, so it was taken back",
            "and once they are read, tern being reached, its ask ended with it"
        );
        // An ask that ended asks for no read, though its session stays
        // said no more: one begun would wait here, and so be seen.
        read_through(&shared).await;
        let (begun, _reads) = std::sync::mpsc::channel();
        let _held = shared.store.hold_machines(begun);
        shared.ask_secrets();
        assert!(!asking.looks.asked().running, "nothing more is read for it");
    }

    // The council on this change: nothing proved that what the machines
    // say is judged against the newest word of the sessions, nor that
    // only a machine a link reaches says a session gone from it ended.
    #[tokio::test]
    async fn the_machines_read_are_judged_against_the_newest_word() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let shared = asking_node(dir.path(), r#"{"state":"ran"}"#);
        let reached = crate::placement::tests::machine("tern", "linux", 32, &[]);
        let mut unreached = reached.clone();
        unreached.state = crate::facts::Readiness::Unreachable;
        shared.store.put_machine(&unreached).expect("tern is kept");
        let asker = wanting("AAAAAA", "tern", KIND, Some("{}"));
        shared.lock().state.set_sessions(vec![asker.clone()]);
        shared.ask_secrets();
        line_saying("is put to the person").await;
        // Said no more while no link reaches tern, it may yet stand.
        shared.lock().state.set_sessions(Vec::new());
        shared.ask_secrets();
        read_through(&shared).await;
        // A link reaches tern again, and the read saying so waits.
        shared.store.put_machine(&reached).expect("tern is kept");
        let (waiting, go, letting_go) = holding_a_read(&shared);
        shared.ask_secrets();
        assert!(
            waiting.recv_timeout(PATIENCE).is_ok(),
            "the machines are read for it"
        );
        let asking = shared.secret_asks.clone().expect("it asks for secrets");
        assert!(asking.unsettled(), "out of reach, its ask stood");
        // While it waits, its session is heard again, wanting still.
        shared.lock().state.set_sessions(vec![asker]);
        shared.ask_secrets();
        assert!(
            go.send(()).is_ok(),
            "the looks came back while the read still waited"
        );
        let let_go = tokio::task::spawn_blocking(move || letting_go.join()).await;
        let_go
            .expect("it is waited on")
            .expect("it lets the read go");
        read_through(&shared).await;
        // Only a run still standing answers, so this waits on no clock.
        assert_eq!(
            answered_in(dir.path()).await,
            "the secret ask from AAAAAA on tern can't be answered yet: \
             no link reaches tern now",
            "an older word of its session ended no ask: it stands to be answered"
        );
        let said = crate::lines::said();
        let taken = said.iter().any(|line| line.contains("taken back"));
        assert!(!taken, "nor was it taken back: {said:?}");
    }

    // The council on this change (round -000010): a read of the
    // machines begun before a session was said no more was judged
    // against the word that said so, and could end its ask though its
    // machine was reached only before that.
    #[test]
    fn a_session_said_no_more_is_ended_only_by_a_read_begun_since() {
        let asking = Asking::new(shell("true")).expect("a command");
        let asker = wanting("AAAAAA", "tern", KIND, Some("{}"));
        let tern: HashSet<String> = ["tern".to_owned()].into();
        let mut new = asking.moved(&asked(std::slice::from_ref(&asker), "skiff"));
        let (_, mut stopped) = new.pop().expect("it is asked for");
        assert!(!asking.unsettled(), "its session is said");
        // A read begun while its session is said finds tern reached.
        let before = asking.word();
        asking.reached(tern.clone(), HashMap::new(), before);
        assert!(asking.moved(&asked(&[], "skiff")).is_empty());
        assert!(asking.unsettled(), "its session is said no more");
        asking.reached(tern.clone(), HashMap::new(), before);
        assert!(
            stopped.try_recv().is_err(),
            "tern was reached before its session went, which says nothing"
        );
        // Said again, parked, then no more again: a read begun before
        // it went the second time says nothing of that.
        let between = asking.word();
        assert!(asking.moved(&asked(&[parked(&asker)], "skiff")).is_empty());
        assert!(!asking.unsettled(), "its session is said again");
        assert!(asking.moved(&asked(&[], "skiff")).is_empty());
        asking.reached(tern.clone(), HashMap::new(), between);
        assert!(
            stopped.try_recv().is_err(),
            "tern was read before its session went again, which says nothing"
        );
        // A look that says it no more still keeps the word that first
        // did, so a read begun before that look ends it.
        let since = asking.word();
        assert!(asking.moved(&asked(&[], "skiff")).is_empty());
        asking.reached(tern, HashMap::new(), since);
        assert_eq!(
            stopped.try_recv(),
            Ok(()),
            "read since it went, tern is reached still, so its session ended"
        );
        assert!(!asking.unsettled(), "an ask that ended asks for no read");
    }

    // The council on this change (round -000012): nothing proved the
    // node takes the sessions' word before it reads the machines, so a
    // read could end an ask whose session went while it was made.
    #[tokio::test]
    async fn a_read_ends_no_ask_whose_session_went_after_it_began() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let shared = asking_node(dir.path(), r#"{"state":"ran"}"#);
        let tern = crate::placement::tests::machine("tern", "linux", 32, &[]);
        shared.store.put_machine(&tern).expect("tern is kept");
        let asking = shared.secret_asks.clone().expect("it asks for secrets");
        let look = |sessions: Vec<Session>| {
            shared.lock().state.set_sessions(sessions);
            shared.ask_secrets();
        };
        let later = wanting("BBBBBB", "tern", KIND, Some("{}"));
        look(vec![
            wanting("AAAAAA", "tern", KIND, Some("{}")),
            later.clone(),
        ]);
        line_saying("from AAAAAA on tern (").await;
        line_saying("from BBBBBB on tern (").await;
        // One session is said no more, and the read made for it waits.
        let (waiting, go, letting_go) = holding_a_read(&shared);
        look(vec![later]);
        assert!(
            waiting.recv_timeout(PATIENCE).is_ok(),
            "the machines are read for it"
        );
        // While it waits the other is said no more too, and the read
        // made for that look is held in its turn.
        look(Vec::new());
        let (begun, reads) = std::sync::mpsc::channel();
        let held = shared.store.hold_machines(begun);
        assert!(
            go.send(()).is_ok(),
            "the looks came back while the read still waited"
        );
        let let_go = tokio::task::spawn_blocking(move || letting_go.join()).await;
        let_go
            .expect("it is waited on")
            .expect("it lets the read go");
        let read = tokio::task::spawn_blocking(move || reads.recv_timeout(PATIENCE)).await;
        assert!(
            read.expect("it is waited on").is_ok(),
            "the machines are read again for the look made meanwhile"
        );
        line_saying("from AAAAAA on tern was lowered").await;
        assert!(
            asking.unsettled(),
            "a read begun before the other went says nothing of it"
        );
        drop(held);
        line_saying("from BBBBBB on tern was lowered").await;
    }

    // The council on #847: a make's end said no leaving of a room that
    // had said its own, so the book alone showed it let go and its
    // ask stayed before the person an hour.
    #[tokio::test]
    async fn an_ask_from_a_machine_whose_make_ended_is_taken_back_though_it_said_its_leaving() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let book = crate::made::Book::at(dir.path().join("made.jsonl")).of_realm("work");
        let shared = asking_node_booking(dir.path(), r#"{"state":"ran"}"#, book);
        let look = |sessions: Vec<Session>| {
            shared.lock().state.set_sessions(sessions);
            shared.ask_secrets();
        };
        // Wren, made to end an hour ago, said it leaves then, and no
        // link reaches it.
        let ended = jiff::Timestamp::now() - jiff::SignedDuration::from_hours(1);
        let wren = crate::node::tests::made_by("/usr/bin/lend", "wren", ended);
        shared.book.made(&wren).expect("its make is booked");
        look(vec![wanting("BBBBBB", "wren", KIND, Some("{}"))]);
        line_saying("from BBBBBB on wren (").await;
        let declared = crate::declared::Declared {
            leaves_at: Some(ended),
            ..crate::declared::Declared::default()
        };
        let machine = crate::facts::Machine {
            state: crate::facts::Readiness::Unreachable,
            declared: Some(declared),
            ..crate::facts::measure("wren", &crate::facts::Sources::nowhere())
        };
        shared.store.put_machine(&machine).expect("it is listed");
        // Its make's end, as each minute brings it.
        let now = jiff::Timestamp::now();
        let let_go = crate::node::let_go_ended(&shared.book, &shared.store, now, |_| false);
        assert_eq!(let_go, vec![wren], "its make is booked let go");
        look(Vec::new());
        assert_eq!(
            line_saying("BBBBBB on wren was taken back").await,
            "the secret ask from BBBBBB on wren was taken back, its room let go",
        );
    }

    // The council on #720 (round -000017 B, -000098 F4 and F10): a
    // room let go is linked no more, so its session was never heard to
    // end and its ask stayed before the person an hour.
    #[tokio::test]
    async fn an_ask_from_a_machine_let_go_is_taken_back() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let shared = asking_node(dir.path(), r#"{"state":"ran"}"#);
        let asking = shared.secret_asks.clone().expect("it asks for secrets");
        let look = |sessions: Vec<Session>| {
            shared.lock().state.set_sessions(sessions);
            shared.ask_secrets();
        };
        // Wren's make ends as a node ends one: it says the machine left,
        // which lets its sessions go, and books the release after.
        let wren = made_machine(&shared, "wren");
        let one = wanting("BBBBBB", "wren", KIND, Some("{}"));
        look(vec![one.clone()]);
        line_saying("from BBBBBB on wren (").await;
        crate::store::left(&shared.store, "wren", jiff::Timestamp::now());
        look(Vec::new());
        read_through(&shared).await;
        assert!(
            asking.unsettled(),
            "left, not yet booked released, it stands"
        );
        let released = shared.book.released(&wren, "its work was done");
        released.expect("its release is booked");
        look(Vec::new());
        assert_eq!(
            line_saying("BBBBBB on wren was taken back").await,
            "the secret ask from BBBBBB on wren was taken back, its room let go",
        );
        assert!(!asking.unsettled(), "and nothing more is read for it");
        // A session heard on wren after that is of an agents' machine
        // alive, as one whose release failed is: its ask stands, and is
        // answered.
        let later = wanting("DDDDDD", "wren", KIND, Some("{}"));
        look(vec![later]);
        line_saying("from DDDDDD on wren (").await;
        look(Vec::new());
        read_through(&shared).await;
        let gate = let_answer(dir.path());
        line_saying("from DDDDDD on wren can't be answered").await;
        drop(gate);
        // Tern's release is booked, yet this node never said it left,
        // as one started since doesn't: the book alone ends nothing.
        let tern = made_machine(&shared, "tern");
        look(vec![wanting("AAAAAA", "tern", KIND, Some("{}"))]);
        line_saying("from AAAAAA on tern (").await;
        let released = shared.book.released(&tern, "its work was done");
        released.expect("its release is booked");
        look(Vec::new());
        read_through(&shared).await;
        assert!(asking.unsettled(), "never said left, its ask stands");
        // One taken back with its machine is asked for anew once its
        // session is heard wanting again.
        look(vec![one]);
        let put = |line: &String| line.contains("from BBBBBB on wren (");
        // Nothing tells the test when the node has put it, so it looks
        // again every few milliseconds until its log says so twice.
        let again = tokio::time::timeout(PATIENCE, async {
            while crate::lines::said().into_iter().filter(put).count() < 2 {
                tokio::time::sleep(Duration::from_millis(10)).await;
            }
        });
        again.await.expect("it is put to the person a second time");
        // Only one taken back with its machine is: one lowered is never put
        // again, though its want is said again.
        let lowered = wanting("EEEEEE", "kestrel", KIND, Some("{}"));
        look(vec![lowered.clone()]);
        line_saying("from EEEEEE on kestrel (").await;
        look(vec![wanting("EEEEEE", "kestrel", "review", None)]);
        line_saying("from EEEEEE on kestrel was lowered").await;
        let again = asking.moved(&asked(&[lowered], "skiff"));
        assert!(again.is_empty(), "one lowered is never put again");
    }

    #[tokio::test]
    async fn the_first_line_the_command_prints_answers_the_ask() {
        let (_stop, stopped) = oneshot::channel();
        let words = shell(r#"read -r asked; printf '{"heard":%s}\nmore\n' "$asked""#);
        let ran = run(&words, "{\"item\":\"i\"}\n", stopped).await;
        assert_eq!(ran, Ok(Some(r#"{"heard":{"item":"i"}}"#.to_owned())));
    }

    #[tokio::test]
    async fn a_command_that_answers_nothing_is_said_to() {
        let (_stop, stopped) = oneshot::channel();
        let ran = run(&shell("cat >/dev/null"), "{}", stopped).await;
        assert_eq!(ran, Err("it ended having answered nothing".to_owned()));
        let (_stop, stopped) = oneshot::channel();
        let missing = run(&["/nowhere/ask".to_owned()], "{}", stopped).await;
        assert!(
            missing.is_err_and(|why| why.starts_with("/nowhere/ask didn't start")),
            "a missing program says so"
        );
    }

    #[tokio::test]
    async fn a_want_lowered_ends_its_commands_whole_group() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let (ready, heard) = (dir.path().join("ready"), dir.path().join("heard"));
        // The command's leader waits, on its end, for what it started, so
        // it ends at once only where that heard the end too: where only
        // the leader were told, it would wait until killed, and the
        // started one would never say it heard.
        let script = format!(
            "trap 'wait; exit 0' TERM; \
             (trap 'echo > {heard}; exit 0' TERM; echo > {ready}; \
              while :; do sleep 1; done) & wait",
            heard = heard.display(),
            ready = ready.display(),
        );
        let (stop, stopped) = oneshot::channel();
        let running = tokio::spawn(async move { run(&shell(&script), "{}", stopped).await });
        tokio::time::timeout(Duration::from_secs(60), async {
            while !ready.exists() {
                tokio::time::sleep(Duration::from_millis(10)).await;
            }
        })
        .await
        .expect("the command started what it waits on");
        stop.send(()).expect("told");
        let ran = running.await.expect("the run ended");
        assert_eq!(ran, Ok(None), "stopped, it answers nothing");
        assert!(heard.exists(), "what the command started heard the end too");
    }
}
