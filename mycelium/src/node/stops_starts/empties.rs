//! How an armed node empties a machine it cordons, so that it may
//! then stop it: it has the program that moves a machine's sessions
//! carry those at rest onto another, and judges the machine left as
//! any it would stop.
//!
//! A look says to empty a machine once one fewer has been held of it
//! for twenty minutes and it holds a session
//! ([`crate::balance::Would`]). An armed node that is the one to
//! empty then cordons it, where the file root laid names the machine
//! ([`super::armed`]) and a second file of root's, at [`EMPTIES_AT`],
//! says the program that empties ([`Emptying`]): no such file, and
//! the node cordons and empties nothing, whatever it may stop. Nor
//! does a node that shares no quests, which has no folder an arrival
//! is read back from. The emptying is begun at a later look, once
//! the machine says no heavy run in hand and names this node as
//! the one that empties it ([`super::emptied_by`]). One
//! emptying is under way at a time, and no machine is emptied again
//! inside twenty minutes of its last emptying's end.
//!
//! The emptying is not the node's own carry. It runs the program
//! with the machine left, one machine to land on ([`landings`]) and
//! every session: the program asks each session's carry of this
//! node, passes over one in a turn or one the person is at, and
//! reads each arrival back. The node cuts no session and judges no
//! carry. Where the program says sessions stayed since their machine
//! sent that landing its most on its own word, it is run again in
//! the same emptying, for those sessions, onto the next ([`again`]).
//!
//! A program that ends well and leaves no such session moved or
//! passed over each, and the machine is then judged at each look as
//! any the node would stop, and stopped once nothing is there
//! ([`Emptied`]): a session passed over, or a path the program says
//! stayed there and may be needed ([`stayed`]), leaves it up, and so
//! does a program that ends any other way, or an emptying that left
//! such sessions. Any doubt leaves the machine up, and none of
//! them lifts its cordon: it is emptied again while the watch holds
//! one fewer, no sooner than twenty minutes on.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::io::{self, Read as _};
use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use jiff::Timestamp;
use serde::Serialize;
use tokio::time::Instant;

use super::super::Shared;
use super::acts::{self, Acting, Ended};
use super::armed::{self, ARMED, May, Outside};
use super::fills::Fills;
use super::starts::{self, Starting};
use super::{Line, keep_as};
use crate::balance::{Reading, moves};
use crate::store::Store;

mod again;
pub(super) use again::Looked;

/// Where the file that says how a node empties a machine lies.
pub(super) const EMPTIES_AT: &str = "/etc/mycelium/empties";

/// The word its first line reads.
pub(super) const EMPTIES: &str = "empties";

/// How many bytes a path it names holds at most.
const PATH_LONGEST: usize = 1024;

/// How long the program has to empty a machine: two hours. It goes
/// round its sessions for thirty minutes at the most and waits an
/// hour for an arrival under way, so this is past its own longest.
pub(super) const EMPTIED_WITHIN: Duration = Duration::from_secs(2 * 60 * 60);

/// How long a machine the program emptied is judged again, look
/// after look, before the node asks its stop no more and empties
/// it anew: an hour and a half, since a carry the node handed on
/// keeps both its machines for an hour.
pub(super) const STOPPED_WITHIN: Duration = Duration::from_secs(90 * 60);

/// How long after its emptying ended a machine is first asked
/// stopped: two minutes, so the record it says itself by each
/// minute is one said since its sessions left, and a record that
/// still counts them doesn't have the machine given work again.
pub(super) const SETTLED_AFTER: Duration = Duration::from_secs(120);

/// How many bytes of the program's last words a kept line holds.
const SAID_MOST: usize = 1000;

/// How many bytes of the file of what stayed are read at most.
const STAYED_HOLDS: u64 = 1 << 22;

/// The file, in the program's state folder, of the paths that stayed
/// on a machine it emptied and may be needed.
const STAYED: &str = "stayed-needed.tsv";

/// The folder, in the folder a node's looks are kept in, that the
/// program keeps its state in: the same at every run, and this
/// node's alone to run it with.
const STATE: &str = "empties";

/// What a path that stayed is named among what keeps a machine up.
pub(super) const STAYED_KEEPS: &str = "stayed";

/// Why the node turns new work from a machine it empties, as the
/// cordon and each carry say it.
pub(super) const WHY: &str = "its maker's node empties it to stop it";

/// How much of its processors a machine may spend and still be
/// landed on: half, past which the program lands nothing there.
const BUSY_MOST: f64 = 0.5;

/// What keeps a machine up for a while and then passes of itself: a
/// carry on its way, one handed on inside the hour, a machine the
/// node doesn't hear, and a record the machine said too long ago.
const PASSES: [&str; 4] = ["carries", "handed", "unheard", "old"];

/// How a node empties a machine: by what root's file says and
/// where the node itself keeps what is shared.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct With {
    /// The program that moves a machine's sessions, as root's file
    /// names it.
    pub(super) program: PathBuf,
    /// The folder each quest's scratch is kept in on this machine,
    /// the node's own, whose arrival files say a session came whole.
    pub(super) arrivals: PathBuf,
}

/// What the file at [`EMPTIES_AT`] says.
#[derive(Debug, PartialEq, Eq)]
pub(super) enum Emptying {
    /// No file: the node empties nothing.
    Off,
    /// A file that isn't taken, and why: the node empties nothing.
    Untaken(String),
    /// The program that empties.
    On(PathBuf),
}

/// What the file at `file` says, taken only as root's.
pub(super) fn emptying(file: &Path) -> Emptying {
    emptying_as(file, armed::ROOT)
}

/// What the file at `file` says, taken only where the user `owner`
/// owns it and its folder, as the file that arms a node is
/// ([`armed::text_of`]).
pub(super) fn emptying_as(file: &Path, owner: u32) -> Emptying {
    match armed::text_of(file, owner) {
        Ok(None) => Emptying::Off,
        Ok(Some(text)) => program_of(&text, EMPTIES).map_or_else(Emptying::Untaken, Emptying::On),
        Err(why) => Emptying::Untaken(why),
    }
}

/// The program `text` names, or why it isn't taken: `word` on its
/// first line, [`EMPTIES`] for this file, then the program on the
/// next, a whole path from the root, and no line more, the last
/// line ended or not.
pub(super) fn program_of(text: &str, word: &str) -> Result<PathBuf, String> {
    let mut lines = text.strip_suffix('\n').unwrap_or(text).split('\n');
    if lines.next() != Some(word) {
        return Err(format!("its first line reads another word than {word}"));
    }
    let (Some(program), None) = (lines.next(), lines.next()) else {
        return Err("it says other than the word and then a program, a line each".to_owned());
    };
    let whole = program.starts_with('/')
        && program.len() <= PATH_LONGEST
        && !program.chars().any(char::is_control);
    if !whole {
        return Err("its program is no whole path from the root".to_owned());
    }
    Ok(PathBuf::from(program))
}

/// The machines of `reading` a session could land on, the best
/// first: each weighed in the pack that a session could go to as
/// its row stands ([`moves::takes_a_session`]), is over nothing,
/// is kept off by no cordon and says it spends half its processors
/// or less. Those the watch would itself
/// let go come last, and among the rest the least loaded first.
pub(super) fn landings(reading: &Reading) -> Vec<String> {
    let Some(pack) = &reading.pack else {
        return Vec::new();
    };
    let going: BTreeSet<&str> = (pack.emptiest_first.iter())
        .take(pack.fewer.unwrap_or(0).max(1))
        .map(String::as_str)
        .collect();
    let mut fit: Vec<(bool, f64, &str)> = (reading.machines.iter())
        .filter(|one| pack.weighed.contains(&one.machine))
        .filter(|one| moves::takes_a_session(one) && !one.over && one.cordoned.is_none())
        .filter_map(|one| {
            let spent = one.processor.filter(|spent| *spent <= BUSY_MOST)?;
            let name = one.machine.as_str();
            Some((going.contains(name), one.load.unwrap_or(spent), name))
        })
        .collect();
    fit.sort_by(|one, other| {
        (one.0.cmp(&other.0))
            .then(one.1.total_cmp(&other.1))
            .then(one.2.cmp(other.2))
    });
    fit.into_iter()
        .map(|(_, _, name)| name.to_owned())
        .collect()
}

/// How many paths the program's file of what stayed, in `folder`'s
/// state, says stayed on `machine` and may be needed, with no later
/// row that ends each: a row of the same machine, session and path
/// whose why opens `laid:` or `not needed:`. No file says none.
///
/// # Errors
///
/// When the file can't be read whole or holds a row that doesn't
/// read, since a row not read may be one that stayed.
pub(super) fn stayed(folder: &Path, machine: &str) -> io::Result<usize> {
    let stands = stayed_on(folder)?;
    Ok(stands.iter().filter(|(from, ..)| from == machine).count())
}

/// Each path the program's file of what stayed, in `folder`'s state,
/// says stayed on a machine and may be needed, with no later row
/// that ends it ([`stayed`]): the machine, the session and the path.
///
/// # Errors
///
/// As [`stayed`] does.
pub(super) fn stayed_on(folder: &Path) -> io::Result<BTreeSet<(String, String, String)>> {
    let file = match fs::File::open(folder.join(STATE).join(STAYED)) {
        Ok(file) => file,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(BTreeSet::new()),
        Err(error) => return Err(error),
    };
    let mut text = String::new();
    file.take(STAYED_HOLDS.saturating_add(1))
        .read_to_string(&mut text)?;
    if text.len() as u64 > STAYED_HOLDS {
        return Err(io::Error::other("it holds more than is read of it"));
    }
    let mut stands = BTreeSet::new();
    for row in text.lines() {
        let parts: Vec<&str> = row.splitn(6, '\t').collect();
        let [_, from, address, _, path, why] = parts[..] else {
            return Err(io::Error::other("a row of it doesn't read"));
        };
        let row = (from.to_owned(), address.to_owned(), path.to_owned());
        if why.starts_with("laid:") || why.starts_with("not needed:") {
            stands.remove(&row);
        } else {
            stands.insert(row);
        }
    }
    Ok(stands)
}

/// The machines the program emptied that the node has yet to stop,
/// each with what the arming file said of it and when it was
/// emptied, in memory alone: a node that starts again has forgotten
/// them with its cordons, and its watch names each anew.
#[derive(Debug, Default, Clone)]
pub(super) struct Emptied(Arc<Mutex<BTreeMap<String, Instant>>>);

impl Emptied {
    /// Keeps `machine` as emptied at `now`.
    pub(super) fn add(&self, machine: &str, now: Instant) {
        (self.0.lock().unwrap_or_else(PoisonError::into_inner)).insert(machine.to_owned(), now);
    }

    /// Whether `machine` is kept: emptied, and waiting for its stop.
    pub(super) fn holds(&self, machine: &str) -> bool {
        (self.0.lock().unwrap_or_else(PoisonError::into_inner)).contains_key(machine)
    }

    /// Whether `machine` has been kept `long` or longer as of
    /// `now`.
    pub(super) fn kept_for(&self, machine: &str, long: Duration, now: Instant) -> bool {
        let kept = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        (kept.get(machine)).is_some_and(|since| now.saturating_duration_since(*since) >= long)
    }

    /// Keeps `machine` no longer, answering whether it did.
    pub(super) fn forget(&self, machine: &str) -> bool {
        (self.0.lock().unwrap_or_else(PoisonError::into_inner))
            .remove(machine)
            .is_some()
    }

    /// The machines kept that the node may stop still, by `may`, and
    /// that were emptied [`SETTLED_AFTER`] before `now` or longer,
    /// in the order of their names.
    pub(super) fn waiting(&self, may: &May, now: Instant) -> Vec<String> {
        let kept = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        (kept.iter())
            .filter(|(one, _)| may.contains_key(*one))
            .filter(|(_, emptied)| now.saturating_duration_since(**emptied) >= SETTLED_AFTER)
            .map(|(one, _)| one.clone())
            .collect()
    }

    /// Lets go, as of `now`, each machine kept that the node may stop
    /// no more, every one where it `may` stop none, and each emptied
    /// [`STOPPED_WITHIN`] ago or longer, answering their names: the
    /// machines it asks to stop no more.
    pub(super) fn lapsed(&self, may: Option<&May>, now: Instant) -> Vec<String> {
        let mut kept = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        let lapses = |machine: &String, emptied: &Instant| {
            !may.is_some_and(|may| may.contains_key(machine))
                || now.saturating_duration_since(*emptied) >= STOPPED_WITHIN
        };
        let gone: Vec<String> = (kept.iter())
            .filter(|(machine, emptied)| lapses(machine, emptied))
            .map(|(machine, _)| machine.clone())
            .collect();
        kept.retain(|machine, _| !gone.contains(machine));
        gone
    }
}

/// How an emptying ended, as its kept line says it.
#[derive(Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub(super) enum Moved {
    /// The program moved or passed over each session and said each:
    /// the machine is judged from here as any the node would stop.
    Emptied,
    /// It is no machine of this node's to stop, and why, so nothing
    /// was moved off it.
    NotOurs(String),
    /// No machine a session could land on was in the look's
    /// reading.
    NoLanding,
    /// The program ended well, and sessions stayed whose carry the
    /// machine's own node refused for how many hyphae it sent the
    /// landing asked on its own word ([`again`]).
    Left {
        /// The landing that took no more, which the kept line says
        /// beside its end.
        #[serde(skip)]
        to: String,
        /// How many sessions stayed so.
        sessions: usize,
        /// The words the first of them was refused in.
        said: String,
        /// The landing asked next, in the same emptying.
        #[serde(skip_serializing_if = "Option::is_none")]
        next: Option<String>,
        /// Why no other landing is asked, where the emptying ends
        /// there.
        #[serde(skip_serializing_if = "Option::is_none")]
        why: Option<String>,
    },
    /// The program ended otherwise, or not at all: the code it ended
    /// with, none where it was ended, and its last words.
    Unemptied {
        /// The code it ended with.
        code: Option<i32>,
        /// Its last words.
        said: String,
    },
}

impl Moved {
    /// What the node's log is told of `machine`'s emptying.
    pub(super) fn said(&self, machine: &str) -> String {
        match self {
            Self::Emptied => format!(
                "emptied {machine} by its look: the program moved or passed over each \
                 session there, and the machine is stopped once nothing is there"
            ),
            Self::NotOurs(why) => format!(
                "left {machine} as it is, which its look would empty: it isn't this node's \
                 to stop, since {why}"
            ),
            Self::NoLanding => format!(
                "left {machine} as it is, which its look would empty: its reading holds no \
                 machine a session could land on"
            ),
            Self::Left {
                to,
                sessions,
                said,
                next,
                why,
            } => {
                let next = next.as_deref().ok_or(why.as_deref().unwrap_or_default());
                again::said_left(machine, (to, *sessions, said), next)
            }
            Self::Unemptied { code, said } => format!(
                "left {machine} up, which its look would empty: the program that empties \
                 ended {}: {}",
                code.map_or_else(|| "at no code".to_owned(), |code| code.to_string()),
                said.escape_debug()
            ),
        }
    }
}

/// The last [`SAID_MOST`] bytes of `said`, from a character's start.
pub(super) fn last_words(said: &str) -> String {
    let said = said.trim_end();
    let mut from = said.len().saturating_sub(SAID_MOST);
    while !said.is_char_boundary(from) {
        from += 1;
    }
    said[from..].to_owned()
}

/// Runs the program of `with` over `from`'s sessions, those `only`
/// names or every one where it names none, each to land on `to`,
/// for the node of `realm`, its state kept under `folder`: the
/// program asks the first `mycelium` on its path, so the folder of
/// this node's own program leads the path it is given.
async fn run(
    with: &With,
    realm: &str,
    (from, to): (&str, &str),
    only: &[String],
    folder: &Path,
) -> Result<(), (Option<i32>, String)> {
    let mut command = tokio::process::Command::new(&with.program);
    command.args(["--from", from, "--to", to]);
    if only.is_empty() {
        command.arg("--all");
    }
    for address in only {
        command.args(["--only", address]);
    }
    command
        .args(["--realm", realm, "--why", WHY])
        .arg("--arrivals")
        .arg(&with.arrivals)
        .arg("--state")
        .arg(folder.join(STATE))
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .kill_on_drop(true);
    let own = std::env::current_exe().ok();
    if let Some(beside) = own.as_deref().and_then(Path::parent) {
        let mut path = std::ffi::OsString::from(beside);
        if let Some(rest) = std::env::var_os("PATH") {
            path.push(":");
            path.push(rest);
        }
        command.env("PATH", path);
    }
    let ran = tokio::time::timeout(EMPTIED_WITHIN, command.output())
        .await
        .map_err(|_| {
            let within = EMPTIED_WITHIN.as_secs();
            (None, format!("it said nothing within {within}s"))
        })?
        .map_err(|error| (None, format!("it couldn't run: {error}")))?;
    if ran.status.success() {
        return Ok(());
    }
    let mut said = String::from_utf8_lossy(&ran.stdout).into_owned();
    said.push_str(&String::from_utf8_lossy(&ran.stderr));
    Err((ran.status.code(), last_words(&said)))
}

/// A line of the day's file in `folder`, said `at`, kept as a look's
/// is, and the node's log told where it isn't.
pub(super) async fn kept(folder: PathBuf, at: String, line: serde_json::Value) {
    let kept = tokio::task::spawn_blocking(move || keep_as(&folder, &at, &line))
        .await
        .map_err(|error| error.to_string())
        .and_then(|kept| kept.map_err(|error| error.to_string()));
    match kept {
        Ok(true) => {}
        Ok(false) => said!("a line of an emptying isn't kept: its day's file is full"),
        Err(error) => said!("a line of an emptying isn't kept: {error}"),
    }
}

/// What an armed node keeps of its acts between its looks, in memory
/// alone.
#[derive(Debug, Default)]
pub(super) struct Hands {
    /// Its askings to stop a machine.
    pub(super) stopping: Acting,
    /// Its emptyings, one at a time as its askings are and beside
    /// them, so a machine nothing is on is stopped while another is
    /// emptied.
    pub(super) emptying: Acting,
    /// The machines emptied that it has yet to stop.
    pub(super) emptied: Emptied,
    /// The machines it cordons to stop where they stand, nothing
    /// being on them, each with when its cordon was laid.
    pub(super) aside: Emptied,
    /// Its starts of the machines it stopped.
    pub(super) starting: Starting,
    /// Its fillings of the machines whose link is let in.
    pub(super) filling: Fills,
    /// What its latest look left for an emptying under way to read.
    looked: Looked,
    /// Why it empties nothing though root's file stands, as its log
    /// was last told, so it is told once as that changes.
    untaken: Option<String>,
    /// How it empties a machine, as root's file said at its last
    /// look: none where it empties nothing.
    pub(super) how: Option<With>,
}

impl Hands {
    /// How a node empties a machine by what `read` says of root's
    /// file and by `scratch`, the folder it keeps each quest's
    /// scratch in, none where it empties nothing, and what its log
    /// is told where it empties nothing for another reason than at
    /// the look before.
    pub(super) fn with(
        &mut self,
        read: Emptying,
        scratch: Option<&Path>,
    ) -> (Option<With>, Option<String>) {
        let (with, why) = match (read, scratch) {
            (Emptying::Off, _) => (None, None),
            (Emptying::Untaken(why), _) => {
                let why = format!("the file at {EMPTIES_AT} isn't taken: {why}");
                (None, Some(why))
            }
            (Emptying::On(_), None) => {
                let why = "it shares no hyphae, so it has no folder an arrival is read back from";
                (None, Some(why.to_owned()))
            }
            (Emptying::On(program), Some(scratch)) => {
                let arrivals = scratch.to_owned();
                (Some(With { program, arrivals }), None)
            }
        };
        let said = why
            .as_ref()
            .filter(|why| self.untaken.as_ref() != Some(*why));
        let said = said.map(|why| format!("empties nothing by its looks: {why}"));
        self.untaken = why;
        (with, said)
    }
}

/// What one emptying is asked of: the machine, how root's file says
/// to empty, and the machine its sessions land on first, none where
/// the look's reading held none.
pub(super) struct Asked {
    pub(super) machine: String,
    pub(super) with: With,
    pub(super) to: Option<String>,
}

impl<S: Store> Shared<S> {
    /// What a node that is armed no more lets go of: each machine it
    /// emptied and has yet to stop, and each it cordons, which takes
    /// work as any machine again and which its machine's record
    /// says no more.
    pub(super) fn acts_no_more(&self, hands: &Hands) {
        self.stops_starts.arm(false);
        self.stops_starts.empty(None);
        hands.looked.none();
        hands.emptied.lapsed(None, Instant::now());
        for machine in self.demand.cordoned() {
            self.demand.uncordon(&machine);
            said!(
                "cordons {machine} no longer, so it takes work as any machine again: this \
                 node is armed no more"
            );
        }
        self.stops_starts.cordon(Vec::new());
    }

    /// Reads root's file of how this node empties a machine, for
    /// the look now made, and keeps what it says in `hands`: read at
    /// every look, whoever acts, since a node says in its machine's
    /// record whether it empties ([`Self::says_it_empties`]).
    pub(super) async fn reads_how_it_empties(&self, hands: &mut Hands) {
        let read = tokio::task::spawn_blocking(|| emptying(Path::new(EMPTIES_AT)))
            .await
            .unwrap_or_else(|error| Emptying::Untaken(error.to_string()));
        let (how, said) = hands.with(read, self.scratch.as_deref());
        if let Some(said) = said {
            said!("{said}");
        }
        hands.how = how;
    }

    /// The acts of one look of an armed node, by its `line`, on the
    /// machines it `may` stop: a machine it emptied is asked stopped
    /// before one its watch would stop, one asking at a time, and
    /// that one only once its cordon has stood
    /// ([`Self::stood_aside`]); and a
    /// machine its watch would empty is cordoned, and emptied at a
    /// later look onto the first of `lands` that is another, where
    /// root's file says how, one emptying at a time
    /// ([`Self::cordons_by`]). Each is begun here and ends by itself,
    /// its line kept in `folder`; an emptying under way reads how
    /// this look would empty and where it lands ([`Looked`]).
    pub(super) async fn acts_by(
        &self,
        line: &Line,
        may: &May,
        lands: &[String],
        hands: &mut Hands,
        folder: &Path,
    ) {
        self.stops_starts.arm(true);
        let how = hands.how.clone().filter(|_| line.to_empty.empties);
        hands.looked.lay(how, lands);
        let now = Instant::now();
        for machine in hands.emptied.lapsed(Some(may), now) {
            said!("asks no more to stop {machine}, which it emptied and didn't come to stop");
        }
        let outside = |machine: &str| may.get(machine).cloned().flatten();
        let waiting = (hands.emptied.waiting(may, now).into_iter())
            .filter(|_| line.acts)
            .find(|one| hands.stopping.begin(one, now));
        if let Some(machine) = waiting {
            let asked = (machine.clone(), outside(&machine));
            let held = (hands.stopping.clone(), hands.emptied.clone());
            tokio::spawn((self.clone()).stops_emptied(asked, held, folder.to_owned()));
        } else if let Some(machine) = acts::due(line, may)
            && (self.stood_aside(machine, outside(machine), hands, (folder, now))).await
            && hands.stopping.begin(machine, now)
        {
            said!("asks to stop {machine}, which its look would stop and root armed it for");
            let asked = (machine.to_owned(), outside(machine));
            let stopping = hands.stopping.clone();
            tokio::spawn((self.clone()).asks_stop(asked, stopping, folder.to_owned()));
        }
        let with = hands.how.clone();
        let asked = (self.cordons_by(line, may, (lands, with), hands, folder)).await;
        if let Some(asked) = asked {
            let held = (hands.emptying.clone(), hands.emptied.clone());
            let looked = hands.looked.clone();
            tokio::spawn((self.clone()).asks_empty(asked, held, looked, folder.to_owned()));
        }
    }

    /// Asks `machine`'s provider to stop it as any machine is
    /// ([`Self::stop_held_nothing`]), but for one the program that
    /// empties says a path stayed on that may be needed, by its file
    /// under `folder`, which is kept by that ([`STAYED_KEEPS`]), as
    /// is one whose file can't be read.
    pub(super) async fn stop_left_nothing(
        &self,
        machine: &str,
        outside: Option<&Outside>,
        folder: &Path,
    ) -> Ended {
        let (within, of) = (folder.to_owned(), machine.to_owned());
        let stays = tokio::task::spawn_blocking(move || stayed(&within, &of)).await;
        if !matches!(stays, Ok(Ok(0))) {
            return Ended::Kept(vec![STAYED_KEEPS.to_owned()]);
        }
        self.stop_held_nothing(machine, outside).await
    }

    /// One emptying, begun by a look: made, onto each landing it
    /// asks by what the latest look left in `looked`
    /// ([`Self::empties_onto_each`]), its end told the node's log
    /// and kept as a line of the day's file in `folder`, the machine
    /// kept in `emptied` where the program ended well and left no
    /// session for another landing, and its end laid in `emptying`
    /// so the next may begin. However it ends, the machine's cordon
    /// stays as it was.
    pub(super) async fn asks_empty(
        self,
        asked: Asked,
        (emptying, emptied): (Acting, Emptied),
        looked: Looked,
        folder: PathBuf,
    ) {
        let (to, ended) = self.empties_onto_each(&asked, &looked, &folder).await;
        emptying.end(&asked.machine, Instant::now());
        if ended == Moved::Emptied {
            emptied.add(&asked.machine, Instant::now());
        }
        self.keeps_end(&asked.machine, to.as_deref(), &ended, &folder)
            .await;
    }

    /// One asking to stop `machine`, which the program emptied:
    /// made as any asking is, its end told and kept as one's is, and
    /// the machine let go of `emptied` unless all that keeps it up
    /// passes of itself ([`PASSES`]), or it is another node's to
    /// stop: a node that empties machines it holds no way to stop
    /// leaves the stop to the one that does, and asks to empty the
    /// machine anew only once that has had its time. Its cordon is
    /// lifted only where it is stopped.
    pub(super) async fn stops_emptied(
        self,
        (machine, outside): (String, Option<Outside>),
        (acting, emptied): (Acting, Emptied),
        folder: PathBuf,
    ) {
        let ended = (self.stop_left_nothing(&machine, outside.as_ref(), &folder)).await;
        acting.end(&machine, Instant::now());
        if ended == Ended::Stopped {
            starts::stopped_now(&folder, &machine).await;
        }
        let waits = matches!(&ended, Ended::NotOurs(_))
            || matches!(&ended, Ended::Kept(keeps)
                if keeps.iter().all(|one| PASSES.contains(&one.as_str())));
        if !waits {
            emptied.forget(&machine);
        }
        if ended == Ended::Stopped {
            self.demand.uncordon(&machine);
        }
        said!("{}", ended.said(&machine));
        let at = Timestamp::now().to_string();
        let line = serde_json::json!({
            "at": at,
            "machine": self.machine,
            "word": ARMED,
            "stop": machine,
            "ended": ended,
        });
        kept(folder, at, line).await;
    }
}
