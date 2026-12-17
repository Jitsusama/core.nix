//! `pain-points hear`: the listener. Each run reads what's new in pi's
//! session logs, hears each message Joel said that says something hurt
//! (sore.rs), keeps it with his words and what the agent had just done
//! (said.rs), and sends each pain no one has yet as a finding to the cell
//! that was working on it (route.rs), once, ranked by how often he hits
//! the same thing (heard.rs). His misses ledger is read: a pain a line
//! of it carries goes to no one again. Its keeper hears nothing of a
//! pain an owner was sent, as that owner answers it, and is asked only
//! to steer one heard too late for its owner. Each pain sent is written
//! into his misses ledger too (missed.rs), and stays open there and here
//! until a landing a switch carried closes it, or its owner says on its
//! misses line why it was no pain. Nothing is ever sent to the void, and
//! nothing is posted anywhere.
//!
//! Unlike `read`, which keeps kinds and timings alone, `hear` keeps his
//! words, since a finding without them can't be acted on. They stay in
//! its own state (heard.jsonl, a fortnight of it, and each pain sent past
//! that until its fix runs) and in his misses ledger, where the cells
//! that keep his misses read them, and go only over the machine's own
//! mycelium socket to the cell that owns what hurt, or, where no live
//! cell of its own takes it, to one holder of its subject, which the
//! subject's hub names, else the fallback; and, where he says again a
//! pain told mended, once to the cell whose closing didn't hold
//! (closer.rs). For the
//! moment a send runs they are in mycelium's command line too, which any
//! account here can read, since `mycelium send` takes its text no other
//! way.
//!
//! It writes hour.json each run, for cadence's hourly card: the pains
//! heard and routed in the last hour, those still open however old, the
//! one he hit most, the turns that stalled him, how many each cell was
//! sent in the hour, how many each has left unanswered past an hour, and
//! the pains he had to say again in the day and the week, with the
//! latest of them in his words and how many each cell answers for.
//!
//! Long because a run's sends, to owners and to the ledgers' keeper,
//! each keep the heard state before the next, and they share it here.

mod again;
pub mod aside;
mod closer;
mod counted;
pub mod heard;
pub mod landed;
pub mod missed;
mod node;
pub mod route;
pub mod said;
pub mod sore;
pub mod stalled;
pub mod troubles;

use counted::hour_of;
use heard::Heard;
pub use node::Sent;
use node::{Node, SEND_AT_MOST, SENDS_END, Silence, output_within};
use route::{Cell, Routes};
use said::Carried;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::fs::TryLockError;
use std::io::{BufRead, BufReader, Seek, SeekFrom};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{Duration, Instant, UNIX_EPOCH};
use troubles::{
    CELLLESS_AT_MOST_MS, GivenUp, Hubless, Unkept, Unnoted, cellless_since, hubless_since, troubles,
};

/// How far back a first run hears, and how long a pain whose thread was
/// never seen waits before it counts as lost.
pub const DAY_MS: i64 = 86_400_000;
const HOUR_MS: i64 = 3_600_000;

/// A pain first heard longer than this after he said it goes to the
/// ledgers' keeper alone: its cell has moved on, and a first run over a
/// day of logs would otherwise send every cell a day of old pains. One
/// said in a cell kept apart, which has no keeper, has `APART_MS`.
pub const FRESH_MS: i64 = 2 * HOUR_MS;

/// How long after he said it a pain in a cell kept apart from the keeper
/// is still sent to that cell, since no keeper carries it after: longer,
/// it's given up and said so. Bounded, so a first run, or a listener
/// back after hours down, sends no such cell a day of old pains. A stall
/// keeps `FRESH_MS`, as anywhere else, since one heard late has nothing
/// for anyone to carry.
pub const APART_MS: i64 = 6 * HOUR_MS;

/// How long a quick question of the machine, its time zone, may take.
const ASK_AT_MOST: Duration = Duration::from_secs(5);

/// How many times a pain's finding is sent that the node never took, and
/// again its keeper's note, before the run gives up on it and says so: a
/// send that went but read as failed would otherwise ask a cell the same
/// question every five minutes.
pub const SEND_TRIES: u32 = 3;

/// The longest a pain said in a cell kept apart waits after a try that
/// failed or ran late before it's tried again: its tries spread over its
/// `APART_MS`, as no keeper takes it after, so a node stalled for a
/// while spends one of them, not all.
pub const APART_TRY_GAP_MS: i64 = 2 * HOUR_MS;

/// Where a run listens and what it knows of the time.
pub struct Ears {
    pub sessions: PathBuf,
    pub state: PathBuf,
    /// The misses ledger, read for the lines that carry a pain already,
    /// which each pain sent is written into, and when the first it holds
    /// was sent.
    pub misses: PathBuf,
    pub misses_from: i64,
    /// The void's folder: a session begun there is the void.
    pub void: PathBuf,
    /// The mesh's messages, for the threads of the questions it sent.
    pub messages: PathBuf,
    /// Integration's switches, for the core the machine runs, and a git
    /// of core to ask whether a landing's commit is in it.
    pub switches: PathBuf,
    pub core: PathBuf,
    pub git: PathBuf,
    /// When the run stops asking that git, so it writes what it heard
    /// within its unit's time.
    pub asks_end: Instant,
    pub at: i64,
    /// His offset from UTC, in seconds, to say his own times.
    pub offset_s: i64,
    /// The subjects' hubs the node names, which take a pain no live cell
    /// of its own does before the fallback would.
    pub hubs: Vec<subject_hubs::Hub>,
    /// Why the node named no hubs, when it couldn't be asked for them.
    pub hubless: Option<String>,
    /// The harness's folder, whose day files keep each need put to a hub.
    pub mesh: PathBuf,
    /// Why the mycelium named no sessions, when it couldn't be started to
    /// ask: its error, said at once rather than read as a node silent.
    pub unnamed: Option<String>,
    /// The machine this runs on, as the node names it, which says which
    /// windows are the person's own (`route::spare`); empty, or a name no
    /// session's row holds, where unread.
    pub here: String,
}

/// How far into a run its asks of git may go, half a minute after its
/// sends and half a minute short of the four minutes its unit allows.
const ASKS_END: Duration = Duration::from_secs(210);

/// How each session log stands between runs.
#[derive(Debug, Default, Clone, Serialize, Deserialize)]
struct Following {
    offset: u64,
    session: String,
    void: bool,
    lab: bool,
    carried: Carried,
}

/// What hour.json says.
#[derive(Debug, Default, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Hour {
    pub at: i64,
    pub heard: usize,
    pub routed: usize,
    /// Pains nobody has taken up, however old, said where he wasn't in
    /// the void; a lost one isn't among them.
    pub open: usize,
    /// Those past a day nobody took up whose question's thread was never
    /// seen, which only a landing naming its entry closes, or its keeper
    /// setting it aside (aside.rs).
    #[serde(default)]
    pub lost: usize,
    /// Those a peer took up whose fix isn't on the machine yet.
    #[serde(default)]
    pub taken: usize,
    /// Those of the last day a landing a switch carried closed.
    #[serde(default)]
    pub closed: usize,
    pub worst: Option<String>,
    pub worst_hits: usize,
    /// Pains of the last day he had to say again: one saying the same
    /// as a pain told closed before he said it, or one whose own words
    /// say he has said it before (again.rs). A floor, as it says there.
    #[serde(default)]
    pub again: usize,
    /// Those of the last week, the day's among them.
    #[serde(default)]
    pub again_week: usize,
    /// The latest of the week's, in his words.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub again_latest: Option<String>,
    /// How many of the week's each cell answers for, by its address in
    /// capitals: the cell whose closing didn't hold, or with none
    /// closed the cell the pain went to.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub again_of: BTreeMap<String, usize>,
    /// Turns that stalled him in the hour, heard though he said nothing.
    #[serde(default)]
    pub stalled: usize,
    /// What kept the run from routing, so a broken listener doesn't read
    /// as a quiet hour.
    #[serde(default)]
    pub troubles: Vec<String>,
    /// Since when the node has named no sessions while pains waited.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cellless_since: Option<i64>,
    /// Since when the node couldn't be asked for its hubs.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hubless_since: Option<i64>,
    /// Pains a run within the hour sent to the fallback for want of hubs.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hubless: Option<Hubless>,
    /// Why no pain can close, when the core the machine runs or the git
    /// to ask of it can't be read: said, though it fails no run.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unclosed: Option<String>,
    /// Needs put to hubs that a run within the hour couldn't keep.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unkept: Option<Unkept>,
    /// How many pains each cell was sent in the hour, by its address in
    /// capitals, whenever he said them, the void's among them.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub sent_to: BTreeMap<String, usize>,
    /// How many pains each cell was sent over an hour ago and hasn't
    /// taken up, by its address in capitals: none of them closed, taken
    /// or lost, and the void's among them, which are never lost.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub unanswered: BTreeMap<String, usize>,
}

/// Hears what's new since the last run, sends each new pain to its owner
/// through the mycelium, and says the hour in a line for the journal,
/// with whether the run had troubles, so a run that couldn't route exits
/// failed where `systemctl --user --failed` shows it.
///
/// # Errors
///
/// When its state can't be written, or another run is hearing.
pub fn listen(
    home: &Path,
    given: &mut BTreeMap<&'static str, String>,
) -> Result<(String, bool), String> {
    let begun = Instant::now();
    let mut take = |flag: &str| given.remove(flag);
    let state = crate::state_home();
    let own = state.join("pain-points");
    fs::create_dir_all(&own).map_err(|e| format!("{}: {e}", own.display()))?;
    // One run at a time: the timer's and one typed in a terminal would
    // each send the same findings and write over each other's state.
    let lock = fs::OpenOptions::new()
        .create(true)
        .truncate(false)
        .write(true)
        .open(own.join("hear.lock"))
        .map_err(|e| format!("hear.lock: {e}"))?;
    match lock.try_lock() {
        Ok(()) => {}
        // Stepping aside is the lock doing its work, so the unit isn't
        // marked failed for a run typed in a terminal beside it.
        Err(TryLockError::WouldBlock) => {
            return Ok((
                "pain-points: another run is hearing, so this one stepped aside".into(),
                false,
            ));
        }
        Err(TryLockError::Error(e)) => return Err(format!("hear.lock: {e}")),
    }
    let mission = take("--ledgers").map_or_else(|| state.join("mission"), PathBuf::from);
    let mycelium = take("--mycelium").map_or_else(|| "mycelium".into(), PathBuf::from);
    let date = take("--date").map_or_else(|| "date".into(), PathBuf::from);
    let (hubs, hubless) = hubs_named(
        &state,
        std::env::var_os("XDG_RUNTIME_DIR").map(PathBuf::from),
        std::env::var("MYCELIUM_REALM").ok(),
    );
    // A node that never answers would hold every later run behind this
    // one, so an ask that hangs is stopped, and the run's sends after it
    // wait for the next run, their tries kept; one that never names its
    // sessions leaves the run with no cells, said as a trouble, at once
    // when the mycelium couldn't be started.
    let from = Routes::read(&own).from;
    let mut node = Node::new(mycelium, from, begun + SENDS_END, SEND_AT_MOST);
    let cells = node.sessions();
    let unnamed = if let Some(Silence::Unstarted(kind)) = node.silent {
        Some(kind.to_string())
    } else {
        None
    };
    let ears = Ears {
        sessions: take("--sessions").map_or_else(|| home.join(".pi/agent/sessions"), PathBuf::from),
        state: own,
        misses: mission.join("misses.jsonl"),
        misses_from: missed::FROM_MS,
        void: take("--void").map_or_else(|| state.join("void"), PathBuf::from),
        messages: take("--messages").map_or_else(
            || state.join("pi/agentic-harness.pi/mesh-workflow/messages"),
            PathBuf::from,
        ),
        switches: take("--switches")
            .map_or_else(|| state.join("integration/switches.jsonl"), PathBuf::from),
        core: take("--core").map_or_else(|| state.join("cadence/core.git"), PathBuf::from),
        git: take("--git").map_or_else(|| "git".into(), PathBuf::from),
        asks_end: begun + ASKS_END,
        at: take("--at")
            .and_then(|at| at.parse().ok())
            .unwrap_or_else(crate::millis_now),
        offset_s: output_within(Command::new(&date).arg("+%z"), ASK_AT_MOST)
            .as_deref()
            .and_then(crate::offset_of)
            .unwrap_or(0),
        hubs,
        hubless,
        mesh: state.join("pi/agentic-harness.pi"),
        unnamed,
        // The kit's reader, which every tool matching mycelium's machine
        // names shares: the bare name, cut at its first dot. Where nothing
        // names the machine it says so in words no session's row holds,
        // and no window is taken as his own, so each pain goes as before.
        here: terminal_kit::environment::machine(),
    };
    let hour = hear_putting(&ears, &cells, &mut |to, text| node.send(to, text))?;
    drop(lock);
    // Sends held by a node that stopped answering are no trouble of their
    // own, as the ask that found it so failed, nor are those held for a
    // routes.json read as it gained who to send as, which the next run
    // reads whole; but each is said, so a quiet line isn't read as nothing
    // to send. Those held as the run ran out of time, or as the mycelium
    // couldn't be started, are among the hour's troubles, in hour.json
    // too, so cadence's card says why; the journal names the error.
    Ok((
        [said(&hour), waits(&node, ears.unnamed.is_some())].concat(),
        !hour.troubles.is_empty(),
    ))
}

/// The hubs the node of `realm` names, from its socket in the `runtime`
/// folder, and why none were read where it couldn't be asked, naming the
/// socket asked, so the card says which node to look at. A machine in no
/// realm has no node to ask, which is no error: its pains no cell of
/// their own takes go to the fallback, as before hubs.
fn hubs_named(
    state: &Path,
    runtime: Option<PathBuf>,
    realm: Option<String>,
) -> (Vec<subject_hubs::Hub>, Option<String>) {
    let Some(socket) = runtime.and_then(|r| subject_hubs::socket(&r, state, realm)) else {
        return (Vec::new(), None);
    };
    match subject_hubs::listed(&socket) {
        Ok(hubs) => (hubs, None),
        Err(error) => (Vec::new(), Some(format!("{}: {error}", socket.display()))),
    }
}

/// What the journal says of the sends `node` held, each by why; a
/// mycelium that couldn't be started is said here only when it was found
/// so mid-run, since one `unnamed` as the run began is among its troubles.
fn waits(node: &Node, unnamed: bool) -> String {
    use std::fmt::Write;
    let mut said = String::new();
    let (held, fromless) = (node.held, node.fromless);
    if held > 0 {
        let _ = write!(
            said,
            "; {held} sends wait for the next run, as the mycelium stopped answering"
        );
    }
    if let Some(Silence::Unstarted(kind)) = node.silent.filter(|_| !unnamed) {
        let _ = write!(said, "; the mycelium couldn't be started: {kind}");
    }
    if fromless > 0 {
        let _ = write!(
            said,
            "; {fromless} sends wait for the next run, as routes.json named no one to send as \
             when it began"
        );
    }
    said
}

/// The hour in a line for the journal.
fn said(hour: &Hour) -> String {
    format!(
        "pain-points: {} pains heard and {} routed in the hour, {} turns stalled him, {} open\
         {}{}{}{}{}{}",
        hour.heard,
        hour.routed,
        hour.stalled,
        hour.open,
        match hour.lost {
            0 => String::new(),
            lost => format!(", {lost} lost, as no thread of theirs was seen"),
        },
        hour.worst.as_ref().map_or(String::new(), |_| format!(
            "; the most hit, {} times",
            hour.worst_hits
        )),
        hour.troubles
            .iter()
            .map(|t| ["; ", t].concat())
            .collect::<String>(),
        // A node silent for less than the trouble's limit is still said,
        // so the grace isn't a quiet hour either.
        hour.cellless_since
            .filter(|since| hour.at - since < CELLLESS_AT_MOST_MS)
            .map_or(String::new(), |since| format!(
                "; the mycelium has named no sessions for {} minutes, so pains wait",
                (hour.at - since) / 60_000
            )),
        hour.hubless_since
            .filter(|since| hour.at - since < CELLLESS_AT_MOST_MS)
            .map_or(String::new(), |since| format!(
                "; the mycelium has named no hubs for {} minutes, so pains a hub would take wait",
                (hour.at - since) / 60_000
            )),
        hour.unclosed.as_ref().map_or(String::new(), |why| format!(
            "; no pain can close, as {why}"
        ))
    )
}

/// Closes each of `kept` whose owner said at its line of the misses
/// ledger, `ears.misses`, that it was no pain, at `ears.at` when first
/// seen so.
/// Before, only a landing closed a pain, so one heard wrongly stayed open
/// in the hour, and its owner was asked of it again, until it aged out.
/// Its word is read afresh each run, as cadence reads it, so a reason
/// reworded is kept as reworded, and a none taken back, by naming a test
/// in its place, opens the pain again unless a landing closed it. One
/// said mended with nothing to test, through `--fixed`, closes it the
/// same way, with how in place of why, and one said again as the other
/// keeps it closed.
/// A pain no misses line holds is said none by its keeper setting it
/// aside, in the listener's folder (aside.rs), read the same way; which
/// word closed a pain `aside::unledgered` tells, as the ledger never
/// holds a line of one it passes. A word that can't be read, the ledger
/// gone or unread, or the asides unread or torn, closes nothing and
/// reopens nothing it closed, as its silence is no taking back; the
/// other's still closes, and asides unread or torn are said as a trouble,
/// returned (#7704's rounds).
fn close_said_none(ears: &Ears, kept: &mut [Heard]) -> Option<String> {
    let at = ears.at;
    // Gone or unread, the ledger's word reopens none it closed: one gone
    // was moved or deleted, and its unread nones aren't taken back.
    let ledger = fs::read_to_string(&ears.misses).ok();
    let file = ears.state.join(aside::FILE);
    // Not there, no pain is set aside yet; unread or torn, the asides
    // reopen none they closed, and say so.
    let (set_aside, unread) = match fs::read_to_string(&file) {
        Ok(text) => (
            aside::said(&text),
            Some(aside::torn(&text))
                .filter(|torn| *torn > 0)
                .map(|torn| {
                    format!(
                        "{} has {torn} lines that won't read, so no pain set aside reopens until \
                     they're mended",
                        file.display()
                    )
                }),
        ),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => (Vec::new(), None),
        Err(e) => (
            Vec::new(),
            Some(format!(
                "{} couldn't be read, so no pain set aside reopens until it can: {e}",
                file.display()
            )),
        ),
    };
    let said: Vec<(String, String)> = ledger
        .as_deref()
        .map(heard::said_none)
        .unwrap_or_default()
        .into_iter()
        .chain(set_aside)
        .collect();
    let read = |h: &Heard| {
        if aside::unledgered(h) {
            unread.is_none()
        } else {
            ledger.is_some()
        }
    };
    let fixed = ledger.as_deref().map(heard::said_fixed).unwrap_or_default();
    for h in kept.iter_mut() {
        let word = |of: &[(String, String)]| {
            of.iter()
                .find(|(key, _)| *key == h.key)
                .map(|(_, said)| said.clone())
        };
        match (word(&fixed), word(&said)) {
            (Some(how), _) => {
                if !h.closed() {
                    h.closed_at = Some(at);
                }
                h.fixed = Some(how);
                h.none = None;
            }
            (None, Some(why)) => {
                if !h.closed() {
                    h.closed_at = Some(at);
                }
                h.none = Some(why);
                h.fixed = None;
            }
            (None, None) if (h.none.is_some() || h.fixed.is_some()) && read(h) => {
                h.none = None;
                h.fixed = None;
                if h.closed_by.is_none() {
                    h.closed_at = None;
                }
            }
            (None, None) => {}
        }
    }
    unread
}

/// Writes what it heard whole, so what was sent stays marked sent however
/// the run ends.
fn keep(heard_at: &Path, kept: &[Heard]) -> Result<(), String> {
    let lines: String = kept
        .iter()
        .filter_map(|h| serde_json::to_string(h).ok())
        .map(|line| line + "\n")
        .collect();
    crate::write_whole(heard_at, &lines)
}

/// `hear_putting`, for the tests that read every send alike, each going
/// or failing.
#[cfg(test)]
pub fn hear(
    ears: &Ears,
    cells_printed: &str,
    send: &mut dyn FnMut(&str, &str) -> bool,
) -> Result<Hour, String> {
    hear_putting(ears, cells_printed, &mut |to, text| {
        if send(to, text) {
            Sent::Went
        } else {
            Sent::Failed
        }
    })
}

/// The lines of the misses ledger that carry a pain, with each pain in
/// `kept` they carry marked so. The asks list beside it isn't read: no
/// one has written it since 29 November, and a line left open there took
/// a pain alike to it from its own cell, which was never sent it. A pain
/// the ledger has carried since it was heard is closed, though it was
/// open on an earlier run, and one still open is looked for however old,
/// as a line may come to carry it any day. One said in a cell kept
/// `apart` the keeper never hears of, so a ledger line with its words is
/// another's, and its own cell is still sent it.
fn ledgers_carrying(
    ears: &Ears,
    kept: &mut [Heard],
    apart: &dyn Fn(&Heard) -> bool,
) -> Vec<heard::Line> {
    let ledgers = heard::ledger(&fs::read_to_string(&ears.misses).unwrap_or_default());
    for h in kept {
        let looked = h.at >= ears.at - DAY_MS || !h.closed();
        if !h.carried && !stalled::is(h) && looked && !apart(h) {
            h.carried = heard::carried(&h.words, &ledgers);
        }
    }
    ledgers
}

/// Hears what's new, sends what no one has, and says the hour. `send`
/// takes an address and a finding's text, each sent a question, and says
/// how it came out.
///
/// # Errors
///
/// When its state can't be written.
pub fn hear_putting(
    ears: &Ears,
    cells_printed: &str,
    send: &mut dyn FnMut(&str, &str) -> Sent,
) -> Result<Hour, String> {
    fs::create_dir_all(&ears.state).map_err(|e| format!("{}: {e}", ears.state.display()))?;
    let since = ears.at - DAY_MS;
    let routes = Routes::read(&ears.state);
    let following_at = ears.state.join("hear.json");
    let mut following: BTreeMap<String, Following> = fs::read(&following_at)
        .ok()
        .and_then(|text| serde_json::from_slice(&text).ok())
        .unwrap_or_default();
    let heard_at = ears.state.join("heard.jsonl");
    let mut kept = still_kept(&heard_at, ears, &routes);
    // Judged once, by the one look at the routes and what was kept before
    // this run heard or sent anything. Routes that send nothing on a
    // listener that was set up withhold nothing they lost, so the hour
    // under them quotes and names nothing, and a pain first heard under
    // them is no one's to hear of until a run that sends has placed it
    // (rounds 000587 and 20261216T035852).
    let set_up = route::set_up(&ears.state, &routes, &kept);
    let mute = routes.mute(set_up);
    let (mut cells, idless) = (route::cells(cells_printed), route::unnamed(cells_printed));
    route::spare(&mut cells, &ears.here);
    // What is kept apart is judged by each cell's address now, ended or
    // not (`moved`); what is sent, told and counted, by the live ones'
    // alone (`renamed`).
    let (renamed, moved) = route::addresses_now(&cells, &idless, &routes);
    let let_out = mark_apart(&mut kept, (&cells, &moved), &routes, ears.at);
    let apart =
        |h: &Heard| is_apart(h, &cells, &routes) || sent_apart(h, &moved, &routes).is_some();
    let withheld = |h: &Heard| h.unjudged() || apart(h) || unplaced(h, &cells, &routes, ears.at);
    let ledgers = ledgers_carrying(ears, &mut kept, &withheld);
    let asides_unread = close_said_none(ears, &mut kept);
    hear_logs(
        ears,
        &mut following,
        &mut kept,
        (&ledgers, &cells, &routes, mute),
        since,
    );
    keep_stalls(ears, &following, &mut kept, since);

    // What it heard is kept before anything is sent, and again after each
    // send, so a run stopped partway sends nothing twice but the one it
    // was sending.
    keep_following(&heard_at, &kept, &following_at, &following)?;
    // Nothing reaches a cell the routes say never to, whichever way it
    // was found: it waits, its tries kept, as the hour's troubles say of a
    // fallback or keeper that is one. Each send that failed, or waits as
    // the run's time for sends ran out, is counted for the hour.
    let (mut failed, mut out_of_time, mut unstarted) = (0, 0, 0);
    let mut guarded = |to: &str, text: &str| {
        if routes.refuses(to) {
            return Sent::Held;
        }
        let answer = send(to, text);
        failed += usize::from(matches!(answer, Sent::Failed | Sent::Late));
        out_of_time += usize::from(answer == Sent::OutOfTime);
        unstarted += usize::from(answer == Sent::Unstarted);
        answer
    };
    // A node that couldn't be asked for its hubs holds back the pains a
    // hub would take while it blinks, as the next run may name them, and
    // past that sends them to the fallback, said on the card (#6774's
    // round, F13).
    let outage = hubless_since(
        &ears.state,
        ears.at,
        ears.hubless.is_some() && routes.sends(),
    );
    let past_a_blink = outage.is_some_and(|since| ears.at - since >= CELLLESS_AT_MOST_MS);
    let hubs_wait = ears.hubless.is_some() && !past_a_blink;
    let (unkept, hubless_sent) = route_waiting(
        ears,
        &routes,
        (&cells, &voids_of(&following), hubs_wait),
        &mut kept,
        &mut guarded,
        &heard_at,
    );
    let late = note_for_keeper(ears, &routes, &cells, &mut kept, &mut guarded, &heard_at);
    let (placed, heard_of) = ((&routes, &cells, &renamed), &|h: &Heard| !withheld(h));
    let untold = closer::tell(ears, placed, &mut kept, heard_of, &mut guarded, &heard_at);
    let read = landed::last_read(&ears.state);
    let stood = landed::stand(ears, routes.from.as_deref(), &mut kept, read.as_ref());
    // Routes that send nothing keep a mark only from the ledgers; no send
    // could reach its cell, so it's never given up on then (F159).
    let (waiting, given_up) = unsent(&mut kept, ears.at, &|h| routes.sends() && apart(h));
    keep(&heard_at, &kept)?;
    if let Some(read) = &stood.read {
        landed::keep_read(&ears.state, read)?;
    }
    let ledgered = ledger_misses(ears, &routes, &ledgers, &kept, &withheld, &renamed);
    let hour = hour_of(&kept, ears.at, &|h| !withheld(h));
    let hour = if mute { counted::hushed(hour) } else { hour };
    let mut hour = counted::at_addresses_now(hour, &renamed);
    hour.unclosed = stood.unclosed;
    hour.cellless_since = cellless(ears, cells.is_empty() && waiting);
    hour.troubles = troubles(
        set_up,
        &routes,
        (failed, out_of_time, unstarted, given_up, late),
        hour.cellless_since
            .is_some_and(|since| ears.at - since >= CELLLESS_AT_MOST_MS),
    );
    hour.hubless_since = outage;
    hour.hubless = routes
        .sends()
        .then(|| troubles::hubless(&ears.state, ears.at, hubless_sent, ears.hubless.as_deref()))
        .flatten();
    hour.troubles
        .extend(hour.hubless.as_ref().map(Hubless::trouble));
    hour.troubles.extend(
        unnamed(ears, &routes)
            .into_iter()
            .chain(ledgered)
            .chain(let_out.into_iter().chain(asides_unread).chain(untold)),
    );
    hour.unkept = troubles::unkept(&ears.state, ears.at, unkept);
    hour.troubles
        .extend(hour.unkept.as_ref().map(Unkept::trouble));
    crate::write_whole(
        &ears.state.join("hour.json"),
        &serde_json::to_string(&hour).map_err(|e| e.to_string())?,
    )?;
    Ok(hour)
}

/// Keeps `kept` at `heard_at`, and how far each log was read, `following`,
/// at `following_at`.
fn keep_following(
    heard_at: &Path,
    kept: &[Heard],
    following_at: &Path,
    following: &BTreeMap<String, Following>,
) -> Result<(), String> {
    keep(heard_at, kept)?;
    crate::write_whole(
        following_at,
        &serde_json::to_string(following).map_err(|e| e.to_string())?,
    )
}

/// Since when the node has named no cells while pains waited, as
/// `cellless_since` keeps it, `none` saying whether it named none this run
/// with pains waiting. A node silent is counted only when nothing says why
/// it named no sessions; one that couldn't be started is said by its error,
/// as [`unnamed`] says it.
fn cellless(ears: &Ears, none: bool) -> Option<i64> {
    cellless_since(&ears.state, ears.at, none && ears.unnamed.is_none())
}

/// The trouble of a mycelium that couldn't be started: it names no
/// sessions for a reason known now, so it's said at once, by its error,
/// rather than as a node silent a quarter hour, and whether or not pains
/// wait, as a listener that can't reach a cell is broken either way; one
/// nobody set up to send is no listener.
fn unnamed(ears: &Ears, routes: &Routes) -> Option<String> {
    let why = ears.unnamed.as_ref().filter(|_| routes.sends())?;
    Some(format!(
        "the mycelium couldn't be started to name its sessions, so none were routed: {why}"
    ))
}

/// The pains `heard_at` keeps that are still kept as `ears` hear: those heard
/// within [`heard::KEPT_MS`], each miss still open, and each closed within
/// the day. One found said in a cell `routes` still keep apart goes with
/// its age, open or not, as its fix may never be one a landing here
/// closes (#6842's round, F102), unless the misses ledger holds its
/// line, written before its cell was kept apart, which only a landing
/// closing it here can check (F131, F142). Routes judge it, not its
/// mark, so a cell let out of apart while no run came keeps its misses
/// (F132); and a ledger that can't be read lets none go.
fn still_kept(heard_at: &Path, ears: &Ears, routes: &Routes) -> Vec<Heard> {
    let at = ears.at;
    let ledgered = missed::ledgered(&ears.misses);
    let gone_apart = |h: &Heard| {
        h.apart_in
            .as_deref()
            .is_some_and(|cell| routes.keeps_apart(cell))
            && ledgered.as_ref().is_some_and(|keys| !keys.contains(&h.key))
    };
    fs::read_to_string(heard_at)
        .unwrap_or_default()
        .lines()
        .filter_map(|line| serde_json::from_str(line).ok())
        .filter(|h: &Heard| {
            h.at >= at - heard::KEPT_MS
                || (h.is_miss() && !h.closed() && !gone_apart(h))
                || h.closed_at.is_some_and(|closed| closed >= at - DAY_MS)
        })
        .collect()
}

/// Marks each of `kept` that a run over `cells` finds said in a cell the
/// routes keep apart, at `at` when first found so, so a later run whose
/// node names other cells, or carries it on into another, still keeps it
/// from the keeper. One unsent that a ledger line was taken to carry
/// before its cell was found is its own cell's again, as that line is
/// another's (#6842's rounds, F74), and so is one a ledger came to carry
/// while its cell wasn't kept apart, once it is again (F100). The mark
/// goes once the routes keep its cell apart no longer, so its open miss
/// is kept as any other's is (F117), but only by routes that send: ones
/// that can't be read, or aren't there, stop the run's sends and take no
/// mark away, as one carried on into another cell couldn't be marked
/// again (F130, F135, F139). One sent to a cell is marked by the address
/// that cell has now, as `moved` gives it, ended or not: a cell that
/// took a new address and is kept apart by it had its earlier pains
/// named and quoted on the card under the old one (round
/// 20261216T035852, F14). A mark goes with its cell likewise: one whose
/// cell is kept apart by the address it has now, and no more by the one
/// the mark names, takes the new one and is let out of nothing, where
/// it was once said let out, and was, unsent, with its session gone
/// (round 20261216T065003337, F1).
/// One first heard under routes that couldn't say what they keep apart
/// is judged here once routes that send name its session's cell.
fn mark_apart(
    kept: &mut [Heard],
    (cells, moved): (&BTreeMap<String, Cell>, &BTreeMap<String, String>),
    routes: &Routes,
    at: i64,
) -> Option<String> {
    // Each cell's pains let out this run, said once as a trouble, since
    // what's ledgered of them then can't be taken back (F155).
    let mut let_out: BTreeMap<String, usize> = BTreeMap::new();
    for h in kept {
        if routes.sends()
            && let Some(was) = h.apart_in.take()
        {
            let now = route::now_at(&was, moved);
            if routes.keeps_apart(&was) {
                h.apart_in = Some(was);
            } else if routes.keeps_apart(now) {
                h.apart_in = Some(now.to_owned());
            } else {
                h.apart_at = None;
                *let_out.entry(was).or_default() += 1;
            }
        }
        // Marked by its session's cell, else by the cell it was sent to,
        // so one sent before that cell was kept apart, its session since
        // gone from the node, stays apart when routes can't be read (F173).
        if h.apart_at.is_none()
            && let Some(cell) = route::apart_in(&h.session, h.void, cells, routes)
                .or_else(|| sent_apart(h, moved, routes).filter(|_| !h.void))
        {
            h.apart_at = Some(at);
            h.apart_in = Some(cell);
        }
        if routes.sends() && cells.contains_key(&h.session) {
            h.unjudged_at = None;
        }
        // Its own cell's again only while that cell can still be sent it;
        // past that it stays carried, never open with no one to take it
        // (F119).
        if h.routed_at.is_none() && h.at >= at - fresh_for(h, true) && is_apart(h, cells, routes) {
            h.carried = false;
        }
    }
    (!let_out.is_empty()).then(|| {
        let each: Vec<String> = let_out
            .iter()
            .map(|(cell, n)| format!("{n} pains of {cell}"))
            .collect();
        format!(
            "{} are kept apart no more, as the routes no longer name their cell, so the keeper \
             and the misses ledger hear of them from now",
            each.join(", ")
        )
    })
}

/// The address now of the cell `pain` was sent to, where the routes keep
/// that cell apart: the one it was sent to, or the one `moved` says the
/// cell at it goes by since.
fn sent_apart(pain: &Heard, moved: &BTreeMap<String, String>, routes: &Routes) -> Option<String> {
    let now = route::now_at(pain.to.as_deref()?, moved);
    routes.keeps_apart(now).then(|| now.to_owned())
}

/// Whether `pain` is kept apart from the keeper, whatever cells this run's
/// node named: marked so by an earlier run, by its session's cell or the
/// one it went to, while the routes still keep that cell apart; said in a
/// cell `cells` names that the routes keep apart; or sent to one. The last
/// alone decides only for a void pain, which `mark_apart` leaves unmarked;
/// any other sent to such a cell is marked first. A marked one stays so
/// under routes that don't send, which can't say its cell was let out, so
/// no ledger carries it then (#6842's round, F149).
fn is_apart(pain: &Heard, cells: &BTreeMap<String, Cell>, routes: &Routes) -> bool {
    (pain.apart_at.is_some()
        && pain
            .apart_in
            .as_deref()
            .is_some_and(|cell| !routes.sends() || routes.keeps_apart(cell)))
        || route::apart(&pain.session, pain.void, cells, routes)
        || pain.to.as_deref().is_some_and(|to| routes.keeps_apart(to))
}

/// Whether `pain`, unsent and said where the run at `now` can't yet tell,
/// may be a cell's kept apart, so nobody's line carries it and the
/// keeper's ledger doesn't hold it while a blink is waited out.
fn unplaced(pain: &Heard, cells: &BTreeMap<String, Cell>, routes: &Routes, now: i64) -> bool {
    pain.to.is_none() && route::unplaced((&pain.session, pain.void, pain.at), now, cells, routes)
}

/// Writes each of `kept` owed to an owner into the misses ledger, but
/// those `apart` keeps from the keeper, and says why it couldn't, and
/// which of its lines are torn for good, to be mended (#7588's round,
/// F12). A listener nobody set up writes nothing of his. No line moves
/// to an address the routes keep apart, which would name that cell in
/// the keeper's ledger (round 20261216T035852, F21).
fn ledger_misses(
    ears: &Ears,
    routes: &Routes,
    ledgers: &[heard::Line],
    kept: &[Heard],
    apart: &dyn Fn(&Heard) -> bool,
    renamed: &BTreeMap<String, String>,
) -> Vec<String> {
    if !routes.sends() {
        return Vec::new();
    }
    let mut owning = missed::owning(ledgers, routes);
    owning.renamed = renamed
        .iter()
        .filter(|(_, now)| !routes.keeps_apart(now))
        .map(|(was, now)| (was.clone(), now.clone()))
        .collect();
    owning.apart = kept
        .iter()
        .filter(|h| apart(h))
        .map(|h| h.key.clone())
        .collect();
    let unwritten = missed::write(&ears.misses, kept, &owning, ears.offset_s, ears.misses_from);
    unwritten
        .err()
        .into_iter()
        .chain(missed::torn_trouble(&ears.misses))
        .collect()
}

/// Hears what's new in each session log written since `since`, keeping
/// each pain he said, takes up those its session's cell answered him on,
/// and forgets the logs no longer there.
fn hear_logs(
    ears: &Ears,
    following: &mut BTreeMap<String, Following>,
    kept: &mut Vec<Heard>,
    (ledgers, cells, routes, mute): (&[heard::Line], &BTreeMap<String, Cell>, &Routes, bool),
    since: i64,
) {
    let mut present = Vec::new();
    for (name, path) in logs(&ears.sessions, since) {
        present.push(name.clone());
        let log = following.entry(name).or_default();
        let said = follow(&path, &ears.void, log);
        for said in said {
            let key = format!("{}/{}", log.session, said.entry);
            let kinds = sore::kinds(&said.words, said.at, &said.before);
            if log.lab || said.at < since || kinds.is_empty() {
                continue;
            }
            // A session carried on into a new log repeats what was said
            // in the old one, at the same time, so it is heard once, and
            // owned by the later log's session, which carries it on.
            if let Some(h) = kept
                .iter_mut()
                .find(|h| h.key == key || (h.at == said.at && h.words == said.words))
            {
                carry_on(h, &key, log);
                continue;
            }
            let hits = heard::hits(&said.words, kept);
            let apart_in = route::apart_in(&log.session, log.void, cells, routes);
            let apart = apart_in.is_some();
            // The void's pains are never kept apart, so always judged.
            let unjudged = mute && !log.void;
            kept.push(Heard {
                key,
                session: log.session.clone(),
                entry: said.entry,
                at: said.at,
                void: log.void,
                // A pain said in a cell kept apart is that cell's own
                // errand, never the keeper's, whatever a ledger quotes.
                // Nor is one heard where the node didn't name its session
                // carried, as it may be said in such a cell.
                carried: !apart
                    && !unjudged
                    && !route::unplaced((&log.session, log.void, said.at), ears.at, cells, routes)
                    && heard::carried(&said.words, ledgers),
                unjudged_at: unjudged.then_some(ears.at),
                apart_at: apart.then_some(ears.at),
                apart_in,
                given_up_at: None,
                words: said.words,
                kinds: kinds.iter().map(|k| (*k).to_string()).collect(),
                looking_at: said.looking_at,
                tools: said.tools,
                failed: said.failed,
                hits,
                // Sent to no one, taken up by none and closed by nothing yet.
                ..Heard::default()
            });
        }
        // An answer read while the node names no cell for the session
        // waits in its reading for a run that does; one by a cell the
        // routes refuse, as the void begun elsewhere, takes nothing up.
        // Nor does one by a window he opened himself, which answers each
        // prompt he types while its pain goes to another (`route::spare`):
        // taken by it, a pain its holder never answered read as taken up
        // (#9260's round, F10). One the routes keep apart goes to no other,
        // so its answer still takes its pain up (#9267's round, F3).
        // An answer kept before answers held their turn's opening takes,
        // as it did then, the pains from the message it answered, or
        // every pain said before it where none was kept.
        if let Some(cell) = cells.get(&log.session) {
            let asked = log.carried.asked.take().unwrap_or(i64::MIN);
            let older = log.carried.answered.take().map(|at| (asked, at));
            let answers = std::mem::take(&mut log.carried.answers);
            let sent_on = cell.his_own && !routes.keeps_apart(&cell.address);
            if !routes.refuses(&cell.address) && !sent_on {
                for turn in older.into_iter().chain(answers) {
                    answered(kept, &log.session, turn, &cell.address);
                }
            }
        }
    }
    following.retain(|name, _| present.contains(name));
}

/// Takes up each pain said in `session` before its cell, `by`, answered
/// him there `at`. The cell a pain goes to is the session's own, and one
/// that answered him where he said it has taken it up though it never
/// replies to the question, as one did on 20 November after a restart cut
/// its first turn short. A stall is no words of his to answer, the void
/// has no cell to take anything, and a pain a carried-on log moved to
/// another session waits for that one's answer. Only the pains said in
/// the turn it answered, from when he opened it, `from`, are taken, so one
/// a failed turn left open isn't taken by an answer to something else.
fn answered(kept: &mut [Heard], session: &str, (from, at): (i64, i64), by: &str) {
    for h in kept
        .iter_mut()
        .filter(|h| h.session == session && !h.void && !stalled::is(h))
    {
        if (from..at).contains(&h.at) && h.taken_by.is_none() {
            h.taken_by = Some(by.to_owned());
            h.answered_at = Some(at);
        }
    }
}

/// Whether any pain of the day waits to be sent, since a node naming no
/// sessions is a trouble only then, and how many were given up on: their
/// owner's tries spent while they were fresh, or the keeper's after them.
/// One said in a cell kept `apart` from the keeper has no keeper after
/// its owner, so it's given up once its owner's tries are spent or its
/// time to be sent has passed. It's marked given up when first so, and
/// said so for an hour from then, as nothing more can be done for it, so
/// it doesn't fail the unit all day (#6842's round, F75). The given up
/// are counted apart: those whose tries the node refused, which want it
/// looked at, and those kept apart that no live cell could take in time,
/// which want nothing done (F156).
fn unsent(kept: &mut [Heard], at: i64, apart: &dyn Fn(&Heard) -> bool) -> (bool, GivenUp) {
    let unsent = |h: &Heard| h.routed_at.is_none() && h.at >= at - DAY_MS;
    let waiting = kept.iter().any(|h| unsent(h) && !h.carried);
    let mut given_up = GivenUp::default();
    for h in kept.iter_mut().filter(|h| unsent(h)) {
        if apart(h) {
            let aged = !h.carried && !stalled::is(h) && h.at < at - fresh_for(h, true);
            if h.tries >= SEND_TRIES || aged {
                let since = *h.given_up_at.get_or_insert(at);
                let said = usize::from(since > at - HOUR_MS);
                if h.tries >= SEND_TRIES {
                    given_up.refused += said;
                } else {
                    given_up.uncelled += said;
                }
            }
        } else if h.tries >= 2 * SEND_TRIES || (h.tries >= SEND_TRIES && h.at >= at - FRESH_MS) {
            given_up.refused += 1;
        }
    }
    (waiting, given_up)
}

/// Whether a pain kept apart, which has no keeper after its cell, waits
/// at `at` to be tried again after a send that failed or ran late, so its
/// tries are spread over its time rather than spent in a stall (#6842's
/// round, F110): what's left of the time it's sent in, `APART_MS` or a
/// stall's `FRESH_MS` (F116), is cut into one share more than the tries
/// it has left, so the last falls well inside it rather than on the edge
/// a five-minute timer steps past (F115), `APART_TRY_GAP_MS` at most.
fn between_tries(pain: &Heard, at: i64) -> bool {
    let shares = i64::from(SEND_TRIES.saturating_sub(pain.tries)) + 1;
    let ends = pain.at + fresh_for(pain, true);
    pain.tried_at
        .is_some_and(|tried| tried > at - ((ends - tried) / shares).clamp(0, APART_TRY_GAP_MS))
}

/// How long after he said it `pain` is still sent to its own cell: while
/// fresh, or for a pain said in a cell kept `apart`, `APART_MS`, as no
/// keeper carries it after. A stall is sent only while fresh either way.
fn fresh_for(pain: &Heard, apart: bool) -> i64 {
    if apart && !stalled::is(pain) {
        APART_MS
    } else {
        FRESH_MS
    }
}

/// Points a pain heard again in a carried-on log at the session carrying
/// it on, while it hasn't gone, since the old one has ended or moved.
/// One no run that sends has judged stays with the session he said it
/// in, whose cell alone says whether it is kept apart: carried on, it
/// was judged by the cell that carried it, and one said in a cell kept
/// apart went to that other (round 20261216T065003337, F2, F19, F23).
fn carry_on(h: &mut Heard, key: &str, log: &Following) {
    if h.key != key && h.routed_at.is_none() && !h.unjudged() {
        h.session.clone_from(&log.session);
        h.void = log.void;
    }
}

/// Keeps each turn read timed as stalling him in a followed session, so
/// what slowed him goes to the session's cell too, though he said nothing.
fn keep_stalls(
    ears: &Ears,
    following: &BTreeMap<String, Following>,
    kept: &mut Vec<Heard>,
    since: i64,
) {
    let timed = stalled::logs(&ears.state);
    for (name, log) in following {
        let Some(turns) = timed.get(name).filter(|_| !log.lab) else {
            continue;
        };
        for stall in stalled::stalls(turns, &log.session, log.void, since, ears.at) {
            // A stall is the same one when its turn began at the same
            // moment and lost him as long, though a carried-on log names
            // it again; another session's in the same second is its own.
            if let Some(h) = kept.iter_mut().find(|h| {
                h.key == stall.key || (stalled::is(h) && h.at == stall.at && h.words == stall.words)
            }) {
                carry_on(h, &stall.key, log);
            } else {
                kept.push(stall);
            }
        }
    }
}

/// Every session heard in the void, its pains kept or not, so none of
/// them holds another's pain (j176, F6).
fn voids_of(following: &BTreeMap<String, Following>) -> BTreeSet<String> {
    following
        .values()
        .filter(|log| log.void)
        .map(|log| log.session.clone())
        .collect()
}

/// How a pain no live cell of its own takes went to a holder of its
/// subject: the hub's cell, and the subject it holds the pain by.
struct Through {
    hub: String,
    subject: String,
    words: Vec<String>,
}

/// The owner of each pain of the last two hours not yet sent, nor
/// carried, nor out of tries: its own live cell, else the least-held live
/// holder of its subject, else the fallback. A pain said in a session the
/// mycelium doesn't know has none yet, nor, while `hubs_wait`, one only a
/// hub would take. No session of `voids`, heard in the void, holds one.
/// One said in a cell kept apart goes to that cell alone, for `APART_MS`,
/// and to no one once it has ended. Each is tried `SEND_TRIES` times at
/// most, so a send that went but read as failed asks no cell the same
/// question more than that.
fn owners_for(
    ears: &Ears,
    routes: &Routes,
    (cells, voids, hubs_wait): (&BTreeMap<String, Cell>, &BTreeSet<String>, bool),
    kept: &[Heard],
) -> Owners {
    let live: BTreeSet<String> = cells
        .values()
        .filter(|cell| cell.live)
        .map(|cell| cell.address.clone())
        .collect();
    // Nothing goes to the void, so no session known to be the void holds
    // another's pain, even where the routes forgot its address (#6774's
    // round, F10), nor one heard in the void whose pains are all gone
    // from what's kept (j176, F6).
    // Nor does a cell kept apart hold another's pain, which would then be
    // hidden from the keeper as its own (#6842's round, F83).
    // Nor does the person's own window, where another's pain would start
    // a turn at his prompt as surely as its own: `hubs` names none as a
    // holder, though a hub that is one still takes its subject.
    let hubs = route::sparing(&ears.hubs, cells);
    let mut holders: BTreeSet<String> = cells
        .values()
        .filter(|cell| cell.live && !routes.keeps_apart(&cell.address))
        .map(|cell| cell.address.clone())
        .collect();
    let void_sessions = kept
        .iter()
        .filter(|h| h.void)
        .map(|h| &h.session)
        .chain(voids);
    for session in void_sessions {
        if let Some(cell) = cells.get(session) {
            holders.remove(&cell.address);
        }
    }
    // A holder is given the pain while it holds the fewest still open,
    // counting each it is given now.
    let mut held: BTreeMap<String, usize> = BTreeMap::new();
    for to in kept
        .iter()
        .filter(|h| !h.closed())
        .filter_map(|h| h.to.clone())
    {
        *held.entry(to).or_default() += 1;
    }
    let mut by_owner: BTreeMap<String, Vec<usize>> = BTreeMap::new();
    let mut through: BTreeMap<usize, Through> = BTreeMap::new();
    let mut for_want_of_hubs = BTreeSet::new();
    for (n, pain) in kept.iter().enumerate() {
        if pain.carried || pain.routed_at.is_some() {
            continue;
        }
        // One said in a session the mycelium doesn't know waits, as it
        // may yet name it.
        let Some(cell) = cells.get(&pain.session) else {
            continue;
        };
        let apart = is_apart(pain, cells, routes);
        if pain.tries >= SEND_TRIES
            || pain.at < ears.at - fresh_for(pain, apart)
            || (apart && between_tries(pain, ears.at))
        {
            continue;
        }
        // A stall the provider caused goes by its subject, not to the cell
        // it hit, unless that cell is kept apart, whose pains never leave it.
        let own = (apart || !route::the_providers(pain))
            .then(|| route::own(&pain.session, pain.void, cells, routes))
            .flatten();
        let owner = own.or_else(|| {
            // Kept apart, it is its own cell's alone, live or not.
            if apart {
                return None;
            }
            // Never back to its own cell, which the void's or a refused
            // one may be, live as it is. His own window is no hub's holder
            // already, so it stays: a pain he typed in a hub that is his
            // window still goes by that hub (#9267's round, F1).
            let mut takers = holders.clone();
            takers.retain(|taker| cell.his_own || *taker != cell.address);
            let said = route::said(pain, cells, routes);
            // One that names nothing no hub could ever take, so it goes
            // to the fallback at once, never waiting out a blink nor said
            // to have gone for want of hubs (j176, F1).
            if said.is_empty() {
                return routes.fallback.clone();
            }
            let Some((hub, fit, words)) = route::holder(
                &said,
                &hubs,
                &takers,
                &held,
                routes,
                &pain.sends_failed_at,
                pain.sent_late_at.as_deref(),
            ) else {
                if ears.hubless.is_none() {
                    return routes.fallback.clone();
                }
                if hubs_wait {
                    return None;
                }
                for_want_of_hubs.insert(n);
                return routes.fallback.clone();
            };
            through.insert(
                n,
                Through {
                    hub: hub.cell.clone(),
                    subject: hub.subject.clone(),
                    words,
                },
            );
            Some(fit.to_owned())
        });
        if let Some(owner) = owner {
            *held.entry(owner.clone()).or_default() += 1;
            by_owner.entry(owner).or_default().push(n);
        }
    }
    Owners {
        live,
        by_owner,
        through,
        for_want_of_hubs,
    }
}

/// Who each pain waiting to be sent goes to, as `route_waiting` sends it.
struct Owners {
    /// The live cells, by address.
    live: BTreeSet<String>,
    /// Each owner's pains, by their place in what's kept.
    by_owner: BTreeMap<String, Vec<usize>>,
    /// The hub each pain put through one went by, by its place.
    through: BTreeMap<usize, Through>,
    /// Those going to the fallback only as the node named no hubs, by
    /// their place.
    for_want_of_hubs: BTreeSet<usize>,
}

/// Sends each pain of the last two hours not yet sent, nor carried, to its
/// owner, one finding a cell, worst first, and gives why its needs
/// couldn't be kept, where some couldn't.
/// A pain no live cell of its own takes goes to the least-held live
/// holder of its subject that its hub names, kept as a need the way the
/// harness keeps every need put to a hub, and only with no hub to take it
/// to the fallback, or, while `hubs_wait`, waits. It also gives how many
/// went to the fallback only as the node named no hubs, counting only
/// sends that went (j176, F2). No session of `voids` holds a pain.
fn route_waiting(
    ears: &Ears,
    routes: &Routes,
    (cells, voids, hubs_wait): (&BTreeMap<String, Cell>, &BTreeSet<String>, bool),
    kept: &mut [Heard],
    send: &mut dyn FnMut(&str, &str) -> Sent,
    heard_at: &Path,
) -> (Option<String>, usize) {
    // With no one named to send as, or no cell named never to send to,
    // nothing is sent: a listener nobody set up hears and counts alone.
    if !routes.sends() {
        return (None, 0);
    }
    let Owners {
        live,
        by_owner,
        through,
        for_want_of_hubs,
    } = owners_for(ears, routes, (cells, voids, hubs_wait), kept);
    let (mut put, mut unkept, mut hubless_sent) = (0, None, 0);
    for (owner, mut pains) in by_owner {
        pains.sort_by_key(|n| (std::cmp::Reverse(kept[*n].hits), kept[*n].at));
        pains.truncate(route::NAMED_AT_MOST);
        let named: Vec<&Heard> = pains.iter().map(|n| &kept[*n]).collect();
        let held_as: BTreeMap<String, String> = pains
            .iter()
            .filter_map(|n| Some((kept[*n].key.clone(), through.get(n)?.subject.clone())))
            .collect();
        let finding = route::finding_held(&named, cells, ears.offset_s, &held_as);
        match send(&owner, &finding) {
            Sent::Went => {
                let mut needs = Vec::new();
                for n in pains {
                    hubless_sent += usize::from(for_want_of_hubs.contains(&n));
                    kept[n].to = Some(owner.clone());
                    kept[n].routed_at = Some(ears.at);
                    if let Some(went) = through.get(&n) {
                        needs.push(subject_hubs::Need::put(
                            routes.from.as_deref().unwrap_or_default(),
                            put,
                            ears.at,
                            went.words.clone(),
                            (&went.hub, &owner),
                            live.len(),
                        ));
                        put += 1;
                    }
                }
                // Its needs are kept before its pains are kept as sent,
                // so a run stopped after this send loses none of them: a
                // pain read as sent is never put again, and its need with
                // it (#6774's round, F5 and F25). Stopped between the two,
                // the pain goes again as the one being sent does, with a
                // need of its own.
                if let Err(error) = subject_hubs::keep(&ears.mesh, &needs) {
                    unkept.get_or_insert_with(|| error.to_string());
                }
            }
            // A send that ran past its limit may have gone, so its retry
            // is the same cell's, not a second's beside it.
            Sent::Late => {
                for n in pains {
                    kept[n].tries += 1;
                    kept[n].tried_at = Some(ears.at);
                    kept[n].sent_late_at = Some(owner.clone());
                }
            }
            // Only a send made and failed spends a try. A holder its last
            // send failed at no longer keeps it for having run late
            // before, so the retry may go to another (j176, F7).
            Sent::Failed => {
                for n in pains {
                    kept[n].tries += 1;
                    kept[n].tried_at = Some(ears.at);
                    if kept[n].sent_late_at.as_ref() == Some(&owner) {
                        kept[n].sent_late_at = None;
                    }
                    if !kept[n].sends_failed_at.contains(&owner) {
                        kept[n].sends_failed_at.push(owner.clone());
                    }
                }
            }
            // Not tried, so its tries stand for the next run.
            Sent::Held | Sent::OutOfTime | Sent::Unstarted => {}
        }
        let _ = keep(heard_at, kept);
    }
    (unkept, hubless_sent)
}

/// Whether `pain` is the ledgers' keeper's to be asked of once it is too
/// old for its owner, its age aside: one sent to no one, with a try of
/// its keeper's left. A stall is no miss of his, and one a ledger line
/// carries has nothing for the keeper to steer. One said in a cell kept
/// apart the keeper never hears of, and one from a session this realm
/// doesn't know waits, as it would for its owner.
fn keepers(pain: &Heard, cells: &BTreeMap<String, Cell>, routes: &Routes) -> bool {
    !pain.carried
        && !stalled::is(pain)
        && !is_apart(pain, cells, routes)
        && route::owner(&pain.session, pain.void, cells, routes).is_some()
        && pain.routed_at.is_none()
        && pain.tries < 2 * SEND_TRIES
}

/// Asks the ledgers' keeper to steer the pains no owner has, those heard
/// too late for their owners: a note for each fifteen, those said longest
/// ago first, each marking the pains it names as gone to the keeper once
/// it went, since only a note naming a pain joins its thread. A note the
/// keeper isn't sent ends the run's notes and spends a try of the pains
/// it names alone, so a note that fails for what it holds, or a keeper
/// out for a few runs, costs no pain a try it was never sent with. It
/// says how many it left unsaid: those waiting behind a note that failed,
/// and those the keeper is asked of no more, having passed a day old in
/// the last hour with no note of them sent, which would else go to no
/// one with nothing said. Of a pain an owner was sent the keeper hears
/// nothing: that owner answers it, and a note of it cost the keeper a
/// turn for words that were another's to act on. The hour counts those
/// for the card.
fn note_for_keeper(
    ears: &Ears,
    routes: &Routes,
    cells: &BTreeMap<String, Cell>,
    kept: &mut [Heard],
    send: &mut dyn FnMut(&str, &str) -> Sent,
    heard_at: &Path,
) -> Unnoted {
    let Some(keeper) = routes.ledgers.as_ref().filter(|_| routes.sends()) else {
        return Unnoted::default();
    };
    let day = ears.at - DAY_MS;
    let aged = kept
        .iter()
        .filter(|pain| keepers(pain, cells, routes) && !pain.closed())
        .filter(|pain| (day - HOUR_MS..day).contains(&pain.at))
        .count();
    // A late one went to no owner, so the keeper is asked of it, whoever's
    // cell it was heard in, and it waits for the next run until its note
    // goes. It has its keeper's own tries, after any its owner had.
    let mut waiting: Vec<usize> = (0..kept.len())
        .filter(|&n| keepers(&kept[n], cells, routes))
        .filter(|&n| kept[n].at >= day && kept[n].at < ears.at - FRESH_MS)
        .collect();
    let mut behind = 0;
    while !waiting.is_empty() {
        let pains: Vec<&Heard> = waiting.iter().map(|&n| &kept[n]).collect();
        let note = route::ledger_note(&pains, cells, ears.offset_s);
        let named: BTreeSet<String> = route::noted(&pains)
            .iter()
            .map(|pain| pain.key.clone())
            .collect();
        let answer = send(keeper, &note);
        let (noted, rest): (Vec<usize>, Vec<usize>) = waiting
            .into_iter()
            .partition(|&n| named.contains(&kept[n].key));
        for n in noted {
            match answer {
                Sent::Went => {
                    kept[n].to = Some(keeper.clone());
                    kept[n].routed_at = Some(ears.at);
                }
                Sent::Failed | Sent::Late => kept[n].tries = kept[n].tries.max(SEND_TRIES) + 1,
                Sent::Held | Sent::OutOfTime | Sent::Unstarted => {}
            }
        }
        let _ = keep(heard_at, kept);
        match answer {
            Sent::Went => waiting = rest,
            Sent::Failed | Sent::Late => {
                behind = rest.len();
                break;
            }
            // Not tried, which the hour's troubles say of the send.
            Sent::Held | Sent::OutOfTime | Sent::Unstarted => break,
        }
    }
    Unnoted { behind, aged }
}

/// Each session log, by its file's name, written since `since`.
fn logs(sessions: &Path, since: i64) -> Vec<(String, PathBuf)> {
    let mut found = Vec::new();
    for folder in fs::read_dir(sessions).into_iter().flatten().flatten() {
        for entry in fs::read_dir(folder.path()).into_iter().flatten().flatten() {
            let path = entry.path();
            if path.extension().is_none_or(|e| e != "jsonl") {
                continue;
            }
            let written = entry
                .metadata()
                .and_then(|m| m.modified())
                .ok()
                .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
                .map_or(0, |d| i64::try_from(d.as_millis()).unwrap_or(i64::MAX));
            if written < since {
                continue;
            }
            if let Some(name) = path.file_name().and_then(|n| n.to_str()) {
                found.push((name.to_string(), path.clone()));
            }
        }
    }
    found.sort();
    found
}

/// Reads a log on from where it was left, whole lines alone, giving what
/// he said in it; when the agent last answered him is kept in its
/// reading. A log shorter than where it was left is read anew.
fn follow(path: &Path, void: &Path, log: &mut Following) -> Vec<said::Said> {
    let Ok(file) = fs::File::open(path) else {
        return Vec::new();
    };
    let length = file.metadata().map_or(0, |m| m.len());
    if length < log.offset {
        *log = Following::default();
    }
    let mut reader = BufReader::new(file);
    if reader.seek(SeekFrom::Start(log.offset)).is_err() {
        return Vec::new();
    }
    let mut found = Vec::new();
    let mut line = Vec::new();
    loop {
        line.clear();
        match reader.read_until(b'\n', &mut line) {
            Ok(0) | Err(_) => break,
            Ok(n) if line.last() != Some(&b'\n') => {
                // Half a line: it is read whole on the next run.
                let _ = n;
                break;
            }
            Ok(n) => log.offset += n as u64,
        }
        let Ok(text) = std::str::from_utf8(&line) else {
            continue;
        };
        if log.session.is_empty() {
            if let Ok(header) = serde_json::from_str::<Header>(text)
                && header.kind == "session"
            {
                log.session = header.id;
                log.void = header.cwd == void;
                log.lab = crate::a_lab(&header.cwd);
            }
            continue;
        }
        if let Some(said) = said::line(text, &mut log.carried) {
            found.push(said);
        }
    }
    found
}

/// A session log's first line.
#[derive(Deserialize)]
struct Header {
    #[serde(rename = "type")]
    kind: String,
    #[serde(default)]
    id: String,
    #[serde(default)]
    cwd: PathBuf,
}

#[cfg(test)]
mod tests;
