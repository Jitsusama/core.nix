//! Hands Joel's done on a to-do a session on another machine said to
//! that session, through the realm's node, and sends again what the
//! node couldn't hand over (owed.rs keeps what is owed and when). His
//! done on a to-do of this machine's folder goes to its session the
//! same way (acts/home.rs).
//!
//! The node is asked to steer the session by the address it goes by:
//! an answer of `done` to the to-do, under the to-do's own key and the
//! count of the saying he answered, as the harness takes an answer to
//! what waits on its person. The node puts it in that session's inbox,
//! through the link to its machine, or refuses; it keeps none it
//! couldn't put. A thread of its own asks, one done at a time, since
//! the node may take half a minute to say a machine can't be reached
//! ([`PATIENCE`]) and no act's answer waits on that.
//!
//! The harness takes such an answer only for a to-do its own session
//! owns, of that saying: a session that says another's address has his
//! done put in that other's inbox, where it changes nothing unless that
//! other owns a to-do of the key at that count.
//!
//! Each send names a talk by an id minted for it ([`minted`]), as the
//! launcher names one for an answer to an ask, and the session says on
//! that talk's record whether it took the done or why not, which the
//! node carries home. So one the node put is handed, not taken: it
//! awaits its session's word under that id (owed.rs), and acts/turned.rs
//! reads that word.

use std::io::{self, Read, Write};
use std::os::unix::net::UnixStream;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Condvar, Mutex, MutexGuard, PoisonError};
use std::thread;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use daemon_serve::watch::spoken;
use serde_json::{Value, json};
use terminal_kit::layout::blanked;

use crate::acts::Wake;
use crate::looked::iso;
use crate::owed::{BACK, Book, Done, FIRST, MOST, SLOWEST};

/// What is said of a node that gave no answer in the time it had.
const SILENT: &str = "the node gave no answer in time";

/// How long the node is given to answer, in all: past the 30 s it gives a far
/// machine to take a steer (mycelium's `link/starts.rs`), so a slow
/// link's answer is heard and not taken for none: else the same done
/// is sent again while the first is still on its way.
pub const PATIENCE: Duration = Duration::from_secs(35);

/// The most characters of the node's own words said on to the journal.
const WORDS: usize = 200;

/// The most bytes of the node's taken with no line's end among them
/// before it is given up on, well past any answer it gives.
const LINE_MOST: usize = 1 << 20;

/// Why the node didn't steer a session: the code its refusal bore,
/// none where it gave no answer or one with no code, and why, as
/// [`asked`] words it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Unsteered {
    pub code: Option<String>,
    pub why: String,
}

/// One the node never answered by a refusal, for `why`.
fn unheard(why: String) -> Unsteered {
    Unsteered { code: None, why }
}

/// One the node couldn't be asked or heard for.
fn failed(why: &io::Error) -> Unsteered {
    unheard(match why.kind() {
        io::ErrorKind::WouldBlock | io::ErrorKind::TimedOut => SILENT.to_owned(),
        _ => format!("the node couldn't be asked or heard: {why}"),
    })
}

/// What hands a done to its session under the id its send bears, or
/// says why it couldn't.
pub type Hand = Box<dyn Fn(&Done, &str) -> Result<(), String> + Send + Sync>;

/// Where the count in this daemon's ids begins, so one of its own is
/// told in a journal from one the launcher minted in the same
/// millisecond for an answer to that session's ask, which counts from
/// nought, and the two never name one talk.
const MINTED_FROM: u64 = 1_000_000;

/// The id of the talk the `nth` send of this run names, made at `ms`
/// of the epoch: `answer-<ms>-<n>`, each a whole number written as
/// itself, the shape the launcher mints for an answer to an ask
/// (launcher/AnswerIds.js) and the only one the agents daemon passes
/// over as no talk of his (modules/agents' receipts.rs), so a done's
/// record is never listed as words he typed.
pub fn minted(ms: u64, nth: u64) -> String {
    format!("answer-{ms}-{}", MINTED_FROM.saturating_add(nth))
}

/// What tells the journal a line.
pub type Say = Box<dyn Fn(&str) + Send + Sync>;

/// What reads the time.
pub type Clock = Box<dyn Fn() -> Instant + Send + Sync>;

/// What a sending thread's lock holds, as far as its sleep reads it.
pub trait Stirs {
    /// The mark that something moved since the thread last looked.
    fn stirred(&mut self) -> &mut bool;
}

/// Turns for as long as the daemon runs: `turn` answers when the next
/// is due, and the thread sleeps on `stir` until then by `clock`, or
/// for good where nothing is due, ending early as something stirs,
/// which is read of what `held` locks and put down before the turn
/// after. The one loop each of the daemon's sending threads turns in,
/// so none sleeps by rules of its own.
pub fn turns<'a, H: Stirs + 'a>(
    stir: &Condvar,
    clock: &Clock,
    turn: impl Fn() -> Option<Instant>,
    held: impl Fn() -> MutexGuard<'a, H>,
) -> ! {
    loop {
        let next = turn();
        let mut held = held();
        while !*held.stirred() {
            let Some(next) = next else {
                held = stir.wait(held).unwrap_or_else(PoisonError::into_inner);
                continue;
            };
            let wait = next.saturating_duration_since(clock());
            if wait.is_zero() {
                break;
            }
            let waited = stir.wait_timeout(held, wait);
            held = waited.unwrap_or_else(PoisonError::into_inner).0;
        }
        *held.stirred() = false;
    }
}

/// What is owed; `late`, which of it stood unreached as the loop was
/// last woken for it, by key and by who says the to-do; and whether
/// something moved since the thread last looked.
#[derive(Default)]
struct Held {
    book: Book,
    late: Vec<(String, String)>,
    stirred: bool,
    /// How many sends this run has named.
    named: u64,
}

impl Stirs for Held {
    fn stirred(&mut self) -> &mut bool {
        &mut self.stirred
    }
}

/// What sends his done on to its session, and again while it is owed.
pub struct Sends {
    held: Mutex<Held>,
    stir: Condvar,
    hand: Hand,
    wake: Wake,
    clock: Clock,
    say: Say,
}

/// The node's ask that hands `done` to its session: a steer by the
/// address the session goes by, bearing the answer and `id`, the name
/// of the talk its session says how it went on. The count of the
/// saying is left out where the session gives none, as the harness
/// reads none as its first.
pub fn steer_of(done: &Done, id: &str) -> Value {
    let mut answer = json!({"act": "answer", "want": format!("to-do:{}", done.key),
        "from": "joel", "value": "done", "id": id});
    let at = iso(i64::try_from(done.at).unwrap_or(i64::MAX));
    if !at.is_empty() {
        answer["at"] = json!(at);
    }
    if done.raised > 0 {
        answer["raised"] = json!(done.raised);
    }
    json!({"id": 2, "ask": "steer", "address": done.address, "steer": answer})
}

/// The node's next line, read by `until` however its bytes come, the
/// first of what `heard` holds of it so far; none where it hung up. A
/// line whose end hasn't come by then, or within [`LINE_MOST`], is an
/// error.
fn line_by(
    node: &mut UnixStream,
    heard: &mut Vec<u8>,
    until: Instant,
) -> io::Result<Option<String>> {
    loop {
        if let Some(end) = heard.iter().position(|byte| *byte == b'\n') {
            let line: Vec<u8> = heard.drain(..=end).collect();
            return Ok(Some(String::from_utf8_lossy(&line).into_owned()));
        }
        if heard.len() > LINE_MOST {
            return Err(io::Error::other("its answer ran on with no line's end"));
        }
        let left = until.saturating_duration_since(Instant::now());
        if left.is_zero() {
            return Err(io::ErrorKind::TimedOut.into());
        }
        node.set_read_timeout(Some(left))?;
        let mut some = [0; 4096];
        match node.read(&mut some) {
            Ok(0) => return Ok(None),
            Ok(read) => heard.extend_from_slice(&some[..read]),
            Err(why) if why.kind() == io::ErrorKind::Interrupted => {}
            Err(why) => return Err(why),
        }
    }
}

/// Asks the node at `node` what `ask` says, after the hello every
/// client of the interface opens with, giving it `patience` from the
/// moment it is reached for the ask to be written and the whole answer
/// to come, however many lines come before it and however their bytes
/// come, and says whether it steered. Why not is said as it happened:
/// what the node said, in its own words cut and then blanked, or that it
/// gave no answer in time, hung up, or couldn't be asked or heard. A
/// node that takes no asker is waited on with no end: the connecting
/// itself has no bound. A refusal's code is given beside its words, so
/// what asks can tell a steer refused for what it says from one the
/// node couldn't hand over (laid.rs).
///
/// # Errors
///
/// When the node didn't steer, with why.
pub fn asked(node: &Path, ask: &Value, patience: Duration) -> Result<(), Unsteered> {
    let failed = |why: io::Error| failed(&why);
    let mut stream = UnixStream::connect(node).map_err(failed)?;
    let until = Instant::now() + patience;
    stream.set_write_timeout(Some(patience)).map_err(failed)?;
    writeln!(stream, "{}\n{ask}", json!({"id": 1, "ask": "hello"})).map_err(failed)?;
    let mut heard = Vec::new();
    loop {
        let Some(line) = line_by(&mut stream, &mut heard, until).map_err(failed)? else {
            return Err(unheard("the node hung up before answering".to_owned()));
        };
        let Some(answer) = spoken(&line).map_err(failed)? else {
            continue;
        };
        if answer["id"] != 2 {
            continue;
        }
        if answer.get("steered").is_some() {
            return Ok(());
        }
        let error = &answer["error"];
        let code = error["code"].as_str().map(str::to_owned);
        let why = match error["message"].as_str().or_else(|| error.as_str()) {
            Some(why) => {
                let cut: String = why.chars().take(WORDS).collect();
                format!("the node said {:?}", blanked(&cut))
            }
            None => "the node refused and gave no reason".to_owned(),
        };
        return Err(Unsteered { code, why });
    }
}

/// Whether the node at `node` steered as `ask` says, and why not in
/// words alone, as [`asked`] gives them.
fn steered(node: &Path, ask: &Value, patience: Duration) -> Result<(), String> {
    asked(node, ask, patience).map_err(|unsteered| unsteered.why)
}

/// What the journal is told of the first send of `done` that wasn't
/// handed over, `why` as [`steered`] says it, blanked whole, since
/// part of it may be an error's own words.
fn missed(done: &Done, why: &str) -> String {
    let why = blanked(why);
    format!(
        "<4>a done given on {:?} hasn't reached the session {}, which says that to-do: \
         {why}. It is sent again by itself, at once when the node says that session \
         again and else after {} s, then twice as long each time up to {} s; its record \
         says it is owed after {} s while it stays unsent, its row away",
        done.key,
        done.address,
        FIRST.as_secs(),
        SLOWEST.as_secs(),
        BACK.as_secs()
    )
}

/// What the journal is told of `done` handed over after `misses` sends
/// the node refused.
fn reached(done: &Done, misses: u32) -> String {
    format!(
        "<6>the done given on {:?} reached the inbox of the session {} on send {}",
        done.key,
        done.address,
        misses.saturating_add(1)
    )
}

/// What the journal is told of `done` let go before it was known to
/// reach its session, as that session says its to-do no longer, or
/// words it otherwise.
pub fn unsent(done: &Done) -> String {
    format!(
        "<6>the done given on {:?} ended before it was known to reach the session {}, \
         which says that to-do no longer, or words it otherwise: it is his word no longer, \
         and where that session says the to-do again its row waits on him",
        done.key, done.address
    )
}

/// What the journal is told of `done`, which rested for a session that
/// has ended, as it is owed the session going by `heir` instead, which
/// says that saying of its to-do as its own.
pub fn inherited(done: &Done, heir: &str) -> String {
    format!(
        "<6>the done given on {:?} rested for the session {}, which has ended, and is owed \
         the session {heir} now, which says that to-do as its own",
        done.key, done.address
    )
}

/// What the journal is told of `done`, given for a session that has
/// ended, as it is owed the session going by `holder` instead, which
/// has that to-do's hypha loaded and says no such to-do.
pub fn passed_on(done: &Done, holder: &str) -> String {
    format!(
        "<6>the done given on {:?} for the session {}, which has ended, is owed the session \
         {holder} now, which has that to-do's hypha loaded",
        done.key,
        done.of.split('/').next().unwrap_or_default()
    )
}

/// What the journal is told of `done` let go to keep to [`MOST`].
pub fn let_go(done: &Done) -> String {
    format!(
        "<4>more than {MOST} dones wait to reach their sessions, so the one given longest \
         ago, on {:?} for the session {}, was let go and its to-do waits again: its row is \
         back, and a done there sends it anew",
        done.key, done.address
    )
}

/// Those of `book` owed so long at `now` that their rows are back.
fn late_of(book: &Book, now: Instant) -> Vec<(String, String)> {
    let late = book.unreached(now).into_iter();
    late.map(|(done, _)| (done.key, done.of)).collect()
}

impl Sends {
    /// What sends through `hand`, reads the time by `clock`, calls
    /// `wake` as a done turns late, stops being so or is handed over,
    /// and tells the journal by `say`.
    pub fn new(hand: Hand, (wake, say): (Wake, Say), clock: Clock) -> Arc<Self> {
        Arc::new(Sends {
            held: Mutex::default(),
            stir: Condvar::new(),
            hand,
            wake,
            clock,
            say,
        })
    }

    /// What sends through the node at `node`, on a thread of its own.
    pub fn through(node: PathBuf, wake: Wake) -> Arc<Self> {
        let hand: Hand = Box::new(move |done, id| steered(&node, &steer_of(done, id), PATIENCE));
        let say: Say = Box::new(|line| eprintln!("{line}"));
        let sends = Self::new(hand, (wake, say), Box::new(Instant::now));
        let turning = Arc::clone(&sends);
        thread::spawn(move || turning.run());
        sends
    }

    fn held(&self) -> MutexGuard<'_, Held> {
        self.held.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Stirs the thread, which sleeps until the next is due.
    fn stirred(&self, mut held: MutexGuard<'_, Held>) {
        held.stirred = true;
        drop(held);
        self.stir.notify_all();
    }

    /// Owes `done` from now, sent at once, or resting where its session
    /// has `ended`; gives back one let go to keep to the most owed.
    pub fn owe(&self, done: Done, ended: bool) -> Option<Done> {
        let mut held = self.held();
        let rests = ended.then(|| done.clone());
        let let_go = held.book.owe(done, (self.clock)());
        if let Some(done) = rests {
            held.book.rested(&done);
        }
        self.stirred(held);
        let_go
    }

    /// Tells the journal `line`, as the lines of a send are told.
    pub fn say(&self, line: &str) {
        (self.say)(line);
    }

    /// Takes that the node said the session going by `address` again:
    /// what is owed it is sent sooner.
    pub fn reached(&self, address: &str) {
        let mut held = self.held();
        if held.book.reached(address, (self.clock)()) {
            self.stirred(held);
        }
    }

    /// Each done still owed its session, and whether it rests, its
    /// session having ended.
    pub fn owed(&self) -> Vec<(Done, bool)> {
        self.held().book.owed()
    }

    /// Each done handed to its session that awaits that session's word,
    /// with the id its send bore.
    pub fn awaited(&self) -> Vec<(Done, String)> {
        self.held().book.awaited()
    }

    /// Has `done` await its session's word under `id` again, as one
    /// kept from before the daemon started.
    pub fn awaits(&self, done: Done, id: String) {
        self.held().book.awaits(done, id);
    }

    /// Takes that the session going by `address` said how the send
    /// named `id` went, and gives the done that awaited that word, none
    /// where none did.
    pub fn answered(&self, address: &str, id: &str) -> Option<Done> {
        let mut held = self.held();
        let done = held.book.answered(address, id)?;
        self.stirred(held);
        Some(done)
    }

    /// The id the next send bears.
    fn named(&self) -> String {
        let ms = SystemTime::now().duration_since(UNIX_EPOCH);
        let ms = ms.map_or(0, |since| {
            u64::try_from(since.as_millis()).unwrap_or(u64::MAX)
        });
        let mut held = self.held();
        held.named = held.named.saturating_add(1);
        minted(ms, held.named)
    }

    /// Keeps only what `told` says is still owed, and gives those let
    /// go, none of which is known to have reached its session.
    pub fn keep(&self, told: impl Fn(&Done) -> bool) -> Vec<Done> {
        let mut held = self.held();
        let before = late_of(&held.book, (self.clock)());
        let let_go = held.book.keep(told);
        self.settled(held, &before, !let_go.is_empty());
        let_go
    }

    /// Takes which sessions have `ended` as they are told now: what is
    /// owed one that has rests, and what rested for one that runs again
    /// is sent as before (owed.rs).
    pub fn rest(&self, ended: impl Fn(&Done) -> bool) {
        let mut held = self.held();
        let now = (self.clock)();
        let before = late_of(&held.book, now);
        let moved = held.book.rest(ended, now);
        self.settled(held, &before, moved);
    }

    /// Ends a change to the book made as the to-dos are told: the thread
    /// is stirred where what it sleeps on `moved`, and the loop is woken
    /// where which are late reads otherwise than `before`, as the telling
    /// under way read it, so the rows it told by that are told again.
    fn settled(&self, mut held: MutexGuard<'_, Held>, before: &[(String, String)], moved: bool) {
        let late = late_of(&held.book, (self.clock)());
        let told_otherwise = late != before;
        held.late = late;
        held.stirred |= moved;
        drop(held);
        if moved {
            self.stir.notify_all();
        }
        if told_otherwise {
            (self.wake)();
        }
    }

    /// Those owed so long that their rows are back, by key and by who
    /// says the to-do, as the book stands now: a done given anew on such
    /// a row is late no longer the moment it is given, whatever send is
    /// under way.
    pub fn late(&self) -> Vec<(String, String)> {
        late_of(&self.held().book, (self.clock)())
    }

    /// One turn: sends each that is due, one at a time and each once,
    /// telling the journal as each returns. The book is read anew before
    /// each send, since a send may take the node's whole patience: one
    /// let go meanwhile, as by his put-off, is sent no more, one given
    /// meanwhile goes next, and one refused whose wait ran out behind a
    /// slow send waits for the next turn. Gives when to turn next, none
    /// while nothing waits.
    pub fn turn(&self) -> Option<Instant> {
        let mut tried: Vec<Done> = Vec::new();
        while let Some(done) = self.next_due(&tried) {
            // Awaited from before it is sent, so its session's word is
            // taken however soon it comes.
            let id = self.named();
            self.held().book.awaits(done.clone(), id.clone());
            let handed = (self.hand)(&done, &id);
            let mut held = self.held();
            if handed.is_err() {
                held.book.unawaited(&id);
            }
            let misses = held.book.sent(&done, (self.clock)(), handed.is_ok());
            drop(held);
            match (misses, &handed) {
                (Some(1), Err(why)) => (self.say)(&missed(&done, why)),
                (Some(misses @ 1..), Ok(())) => (self.say)(&reached(&done, misses)),
                _ => {}
            }
            self.weighed(handed.is_ok());
            tried.push(done);
        }
        self.weighed(false)
    }

    /// The first due now, as the book stands, that this turn hasn't
    /// `tried`.
    fn next_due(&self, tried: &[Done]) -> Option<Done> {
        let due = self.held().book.due((self.clock)());
        due.into_iter().find(|done| !tried.contains(done))
    }

    /// Takes anew which are owed so long that their rows are back, and
    /// wakes the loop where one turned late or stopped being so, or was
    /// `handed` over: a telling made while its send was under way may
    /// have said it late, whatever was weighed last. Gives when to turn
    /// next, none while nothing waits.
    fn weighed(&self, handed: bool) -> Option<Instant> {
        let now = (self.clock)();
        let mut held = self.held();
        let late = late_of(&held.book, now);
        let moved = late != held.late;
        held.late = late;
        let next = held.book.next(now);
        drop(held);
        if moved || handed {
            (self.wake)();
        }
        next
    }

    /// Turns for as long as the daemon runs, sleeping until the next is
    /// due or something stirs.
    fn run(&self) {
        turns(&self.stir, &self.clock, || self.turn(), || self.held());
    }
}

#[cfg(test)]
pub(crate) mod tests;
