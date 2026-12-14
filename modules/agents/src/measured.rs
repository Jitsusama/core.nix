//! What the daemon holds of the realm's machines and of what the agents
//! take of this one, for the places of Machines, Health and Footprint:
//! the node's `machine` records, how its watch of them stands, each
//! held session's hold of this machine (holds.rs) and the busy share of
//! the whole's processors over its last readings. The node's receptors,
//! cadence's two headlines (heads.rs) and open work's count
//! (`open_work.rs`) are held beside them, for Health's checks of them
//! (signs.rs).
//!
//! The node's machines are followed by daemon-serve, asking only for
//! the fields a row shows, so a measure that moves none of them is not
//! told. Nothing the old rows read moves by any of this, so an answer
//! makes no row of theirs again: it is counted, and the places' keeper
//! (watching.rs) asks of the count whether what is watched is owed a
//! making, which machines' measures owe only ten seconds apart while no
//! place is on screen.

use std::collections::HashMap;
use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::mpsc::{Sender, channel};
use std::thread;
use std::time::{Duration, Instant};

use daemon_serve::watch::{Held, Stood, follow_standing};
use serde_json::{Value, json};

use crate::clock;
use crate::heads;
use crate::holds::{self, Reading, Wanted};
use crate::open_work;
use crate::sources::Heard;
use crate::survey::{self, Hold};

/// The fields of a machine's record a place shows or Health judges,
/// which the node's watch is told to tell of and no other. The node
/// matches a change by the names of the record's own fields, so each is
/// one of those whole and never a path into one; a telling then carries
/// all that moved since the last, when it was measured among it.
pub(crate) const SHOWN: [&str; 21] = [
    "state",
    "here",
    "cpu",
    "memory",
    "disk",
    "disk_free",
    "disk_band",
    "room",
    "links",
    "health",
    "firmware",
    "model_name",
    "model",
    "system",
    "os",
    "arch",
    "worker",
    "declared",
    "power",
    "updated",
    "unreachable_since",
];

/// How many of the whole's busy shares are kept, and how far apart: a
/// hundred seconds of them draw Footprint's line.
const SHARES_KEPT: usize = 20;
const SHARES_APART: Duration = Duration::from_secs(5);

/// How far apart the node's machines have the places made again while
/// none is on screen. A node says its machines as often as once a
/// second, since how busy each is never rests, and the launcher's
/// summary, the one record made while it is shut, reads them: made at
/// each telling, the daemon would never rest either.
const RESTS_APART: Duration = Duration::from_secs(10);

/// How far apart the places are made from the machines' measures while
/// one is on screen: the second the old rows keep between makings of
/// what the fleet says of itself, since a hundred machines' measures
/// come many to the second.
const SHOWN_APART: Duration = Duration::from_secs(1);

/// Where the kernel mounts the control groups, and where it says which
/// this daemon is in.
const CGROUPS: &str = "/sys/fs/cgroup";
const OWN_CGROUP: &str = "/proc/self/cgroup";

/// Something heard of the machines or of the agents' holds.
#[derive(Debug)]
pub enum Told {
    /// An answer to the node's watch of its machines.
    Machines(Value),
    /// How that watch stands, and the wall's milliseconds it was
    /// said at.
    Stands(Stood, i64),
    /// An answer to the node's watch of its receptors.
    Receptors(Value),
    /// How that watch stands.
    ReceptorsStand(Stood),
    /// A reading of the agents' slice of this machine.
    Holds(Reading),
    /// What the slice's reader waits on, said once as it starts, so a
    /// maker that shows a hold keeps it reading.
    Reads(Arc<Wanted>),
    /// What cadence's headlines' follower waits on, said once as it
    /// starts, so a maker that shows Health keeps them watched.
    Shows(Arc<Wanted>),
    /// What that follower says: a headline, or that its watch still
    /// stands, which is told so the places are made again.
    Cadence(heads::Said),
    /// Open work's count, as its file holds it.
    OpenWork(Option<Value>),
}

/// How many tellings were heard: of the node's machines, and of all
/// else (how its watch stands, and each reading of the slice).
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct Tellings {
    machines: u64,
    others: u64,
}

/// What the places were last made from, and when, so the loop knows
/// whether what was told since owes them a making. The loop's own: a
/// flag raised from the thread that hears the node could be spent on a
/// making begun before its word was taken.
#[derive(Debug, Default)]
pub struct Paced {
    made: Tellings,
    at: Option<Instant>,
}

impl Paced {
    /// Whether what was `heard` by `now` has the places made again:
    /// anything but machines always, and the node's machines once they
    /// are [`Paced::due`]. What is told is held all the same, so the
    /// next making reads it.
    #[must_use]
    pub fn owes(&self, heard: Tellings, shown: bool, now: Instant) -> bool {
        let machines = self.due(heard, shown, now) == Some(Duration::ZERO);
        heard.others != self.made.others || machines
    }

    /// How long from `now` until the node's machines `heard` since the
    /// last making owe one, and none where none were: [`SHOWN_APART`]
    /// after that making while a place is `shown`, else [`RESTS_APART`]
    /// after it. The loop waits no longer than this, so a telling held
    /// back is made when its rest ends though nothing more is heard.
    #[must_use]
    pub fn due(&self, heard: Tellings, shown: bool, now: Instant) -> Option<Duration> {
        if heard.machines == self.made.machines {
            return None;
        }
        let apart = if shown { SHOWN_APART } else { RESTS_APART };
        let since = |last: Instant| now.saturating_duration_since(last);
        Some(
            self.at
                .map_or(Duration::ZERO, |last| apart.saturating_sub(since(last))),
        )
    }

    /// The places were made at `now` from all that was `heard`.
    pub fn made(&mut self, heard: Tellings, now: Instant) {
        self.made = heard;
        self.at = Some(now);
    }
}

/// What is held of the machines and of the agents' holds.
#[derive(Debug, Default)]
pub struct Measured {
    /// The node's `machine` records.
    pub machines: Held,
    /// Since when the node's watch of them has been away, in the wall's
    /// milliseconds, while it is: what a head says beside figures that
    /// last stood (page.rs).
    pub away: Option<i64>,
    /// The busy share of the reached machines' processors at each of the
    /// last readings, the newest last.
    pub busy_shares: Vec<f64>,
    /// What another machine's node says its sessions hold, by pi's id
    /// for each, and what the agents' slice takes of it, by its name.
    /// No node carries either yet, so both stay empty but in the cases.
    pub told_holds: HashMap<String, Hold>,
    pub told_slices: HashMap<String, Hold>,
    /// The node's `receptor` records, none until its watch of them
    /// answers and from its going away until it answers again: what was
    /// held as it went is no reading of now.
    pub receptors: Option<Held>,
    /// Cadence's headline of Spec and of Asked For, each as last served
    /// while its watch is held, with how long it stands as a reading of
    /// now, and none otherwise.
    pub spec: Option<heads::Headline>,
    pub asked: Option<heads::Headline>,
    /// Open work's count, as its file holds it, none while it has none.
    pub open_work: Option<Value>,
    shown: Arc<Wanted>,
    /// Whether cadence's headlines are followed on this machine at
    /// all, and when their follower last told one, or took one back.
    follows: bool,
    answered: Option<Instant>,
    shared_at: Option<Instant>,
    heard: Tellings,
    read: Option<Reading>,
    held: HashMap<String, holds::Held>,
    slice: Option<holds::Held>,
    wanted: Arc<Wanted>,
}

impl Measured {
    /// Takes what was told at `now`. Nothing the old rows read moves by
    /// it, so it says nothing of whether they are made again.
    pub fn hear(&mut self, told: Told, now: Instant) {
        if matches!(told, Told::Machines(_)) {
            self.heard.machines += 1;
        } else {
            self.heard.others += 1;
        }
        match told {
            Told::Machines(answer) => {
                self.machines.took(&answer);
                self.share(now);
            }
            // Said once as the watch goes, however often it is tried
            // again (daemon-serve's standing), so this is since when.
            Told::Stands(Stood::Away(_), at) => self.away = Some(at),
            Told::Stands(Stood::Answers, _) => self.away = None,
            Told::Receptors(answer) => {
                self.receptors.get_or_insert_default().took(&answer);
            }
            // A watch asked again is answered with every record first,
            // so the next answer is the whole of them.
            Told::ReceptorsStand(Stood::Away(_)) => self.receptors = None,
            Told::Holds(reading) => self.read(reading),
            Told::Reads(wanted) => self.wanted = wanted,
            Told::Shows(shown) => (self.shown, self.follows) = (shown, true),
            Told::Cadence(heads::Said::Head(place, head)) => {
                self.answered = Some(now);
                let kept = if place == "spec" {
                    &mut self.spec
                } else {
                    &mut self.asked
                };
                *kept = head;
            }
            // A watch that answers again holds nothing until its answer
            // comes. One that still stands is counted above, which is
            // all it is told for: the places are made again, and one
            // that shows Health says so.
            Told::ReceptorsStand(Stood::Answers) | Told::Cadence(heads::Said::Still) => {}
            Told::OpenWork(count) => self.open_work = count,
        }
    }

    /// Keeps the whole's busy share now, where the last kept is old
    /// enough.
    fn share(&mut self, now: Instant) {
        let since = |last: Instant| now.saturating_duration_since(last);
        if self
            .shared_at
            .is_some_and(|last| since(last) < SHARES_APART)
        {
            return;
        }
        let machines = self.machines.records().map(|(_, machine)| machine);
        if let Some((_, share)) = survey::busy_among(machines) {
            self.busy_shares.push(share);
            let over = self.busy_shares.len().saturating_sub(SHARES_KEPT);
            self.busy_shares.drain(..over);
            self.shared_at = Some(now);
        }
    }

    /// Takes a reading of the slice, with the processors each scope kept
    /// busy since the reading before it. A reading before a rest of the
    /// reader's is no reading before: over it, processors busy now would
    /// be said as their average since.
    fn read(&mut self, reading: Reading) {
        let recent = |before: &&Reading| {
            reading.at.saturating_duration_since(before.at) <= holds::WANTED_FOR
        };
        let before = self.read.as_ref().filter(recent);
        let between = before.map(|before| reading.at.saturating_duration_since(before.at));
        let held = |counted: &holds::Counted, was: Option<&holds::Counted>| holds::Held {
            cores: was.zip(between).and_then(|(was, between)| {
                holds::cores(was.usage_usec, counted.usage_usec, between)
            }),
            counted: *counted,
        };
        self.held = reading
            .scopes
            .iter()
            .map(|(id, counted)| {
                let was = before.and_then(|before| before.scopes.get(id));
                (id.clone(), held(counted, was))
            })
            .collect();
        let was = before.and_then(|before| before.slice.as_ref());
        self.slice = reading.slice.as_ref().map(|counted| held(counted, was));
        self.read = Some(reading);
    }

    /// Whether the slice was read since the reader last rested: what it
    /// read before is not what is held now.
    fn read_lately(&self, now: Instant) -> bool {
        let since = |reading: &Reading| now.saturating_duration_since(reading.at);
        let read = self.read.as_ref();
        read.is_some_and(|reading| since(reading) <= holds::WANTED_FOR + holds::PACE)
    }

    /// How many tellings it has heard, which the places are paced by.
    #[must_use]
    pub fn tellings(&self) -> Tellings {
        self.heard
    }

    /// A maker shows a hold, so the slice is read on for a while.
    pub fn wants_holds(&self) {
        self.wanted.want(Instant::now());
    }

    /// A maker shows Health, so cadence's headlines are watched on for
    /// a while.
    pub fn shows_health(&self) {
        self.shown.want(Instant::now());
    }

    /// Whether cadence's headlines are followed here and neither is in
    /// hand for no fault of cadence's: nothing shows Health, so their
    /// watch isn't held, or it was asked less than the paces a watch
    /// may go unanswered before `now` and has said nothing since.
    /// Health then knows no ill of them, and can't say all is well.
    #[must_use]
    pub fn awaits_cadence(&self, now: Instant) -> bool {
        let unanswered = |since: Instant| {
            let within = holds::PACE * heads::UNANSWERED;
            self.answered.is_none_or(|at| at < since)
                && now.saturating_duration_since(since) < within
        };
        let none_held = self.spec.is_none() && self.asked.is_none();
        self.follows && none_held && self.shown.wanted_since(now).is_none_or(unanswered)
    }

    /// What the session mycelium holds under `held` takes of this
    /// machine, where its scope was read.
    #[must_use]
    pub fn held(&self, held: &str) -> Option<holds::Held> {
        self.held.get(held).copied()
    }

    /// What a session's record says it holds of this machine, as the
    /// places sum it, once two readings say how busy it keeps processors.
    #[must_use]
    pub fn hold(&self, session: &Value) -> Option<Hold> {
        self.hold_at(session, Instant::now())
    }

    /// The same, as it stands at `now`.
    fn hold_at(&self, session: &Value, now: Instant) -> Option<Hold> {
        // A hold on another machine may go by a name one here goes by.
        if session["here"] == false || !self.read_lately(now) {
            return None;
        }
        let held = self.held(session["held"].as_str()?)?;
        Some(Hold {
            cores: held.cores?,
            memory: held.counted.memory,
        })
    }

    /// What the agents' slice takes of this machine, once two readings
    /// say how busy it keeps processors.
    #[must_use]
    pub fn slice(&self) -> Option<Hold> {
        self.slice_at(Instant::now())
    }

    /// The same, as it stands at `now`.
    fn slice_at(&self, now: Instant) -> Option<Hold> {
        let slice = self.slice.filter(|_| self.read_lately(now))?;
        Some(Hold {
            cores: slice.cores?,
            memory: slice.counted.memory,
        })
    }

    /// The machine the node says this one is.
    #[must_use]
    pub fn here(&self) -> Option<&Value> {
        let mut machines = self.machines.records().map(|(_, machine)| machine);
        machines.find(|machine| machine["here"] == true)
    }
}

/// Follows the node at `node` for its machines and reads the agents'
/// slice while a place shows a hold, handing each to the loop that
/// hears `to`.
pub fn follow(node: &Path, to: &Sender<Heard>) {
    let (told, heard) = channel();
    let asked = json!({"kind": "machine", "when": SHOWN});
    follow_standing(
        node.to_owned(),
        asked,
        Told::Machines,
        |stood| Told::Stands(stood, i64::try_from(clock::now_ms()).unwrap_or(i64::MAX)),
        told.clone(),
    );
    // Told a receptor that comes, goes or stands another way, and none
    // of what it took in, which moves at every reading: a few tellings a
    // day, so it is followed whether or not Health is on screen.
    let receptors = json!({"kind": "receptor", "when": ["state"]});
    follow_standing(
        node.to_owned(),
        receptors,
        Told::Receptors,
        Told::ReceptorsStand,
        told.clone(),
    );
    follow_beside(&told);
    // A file not there holds nothing: a machine without control groups
    // has no slice to read, and its holds stay unread.
    let slice = std::fs::read_to_string(OWN_CGROUP)
        .ok()
        .and_then(|own| holds::slice_under(Path::new(CGROUPS), &own));
    if let Some(slice) = slice {
        let wanted = Arc::new(Wanted::default());
        if told.send(Told::Reads(Arc::clone(&wanted))).is_ok() {
            read_holds(slice, wanted, told);
        }
    }
    let to = to.clone();
    thread::spawn(move || {
        for told in heard {
            if to.send(Heard::Measured(told)).is_err() {
                return;
            }
        }
    });
}

/// Follows what other programs of this machine say for Health's Spec
/// and Asked For: cadence's headlines, on its socket among the
/// daemons', while a place shows Health, and open work's count, in the
/// state folder, each where systemd's own `%t` and `%S` put it for the
/// units that write them. A machine with no runtime folder has no
/// headlines and one with no home no count, each of which the journal
/// is told as the daemon starts. Both checks are unread too where the
/// daemon follows no node, as this is begun beside the node's watches:
/// a machine in no realm has no agents for Health to be of.
fn follow_beside(told: &Sender<Told>) {
    let (socket, count) = beside(|named| std::env::var_os(named));
    for line in unfound(socket.is_some(), count.is_some()) {
        eprintln!("{line}");
    }
    if let Some(socket) = socket {
        let shown = Arc::new(Wanted::default());
        if told.send(Told::Shows(Arc::clone(&shown))).is_ok() {
            let told = told.clone();
            thread::spawn(move || {
                heads::follow(&socket, &shown, |said| {
                    told.send(Told::Cadence(said)).is_ok()
                });
            });
        }
    }
    if let Some(count) = count {
        let told = told.clone();
        let followed =
            open_work::follow(count, move |count| told.send(Told::OpenWork(count)).is_ok());
        if let Err(why) = followed {
            eprintln!("agents: can't hear open work's count, so Asked For says none of it: {why}");
        }
    }
}

/// What the journal is told as the daemon starts of a source it can't
/// look for, given whether cadence's socket and open work's count have
/// a place: which folder the environment doesn't name and what Health
/// reads less for it, since the check says the same "…" as for a
/// source that is only quiet.
fn unfound(socket: bool, count: bool) -> Vec<&'static str> {
    let lines = [
        (
            socket,
            "agents: XDG_RUNTIME_DIR names no whole path of a runtime folder, so cadence's \
             headlines aren't followed: Health's Spec is unread, and its Asked For says only \
             what open work counts",
        ),
        (
            count,
            "agents: neither XDG_STATE_HOME nor HOME names a whole path, so open work's count \
             isn't followed: Health's Asked For says only what cadence counts",
        ),
    ];
    let lacking = lines.into_iter().filter(|(found, _)| !found);
    lacking.map(|(_, line)| line).collect()
}

/// Where cadence's socket and open work's count are, by the folders an
/// environment names, `named` giving what it says of one: the runtime
/// folder's, and the state folder's or else the home's. A folder named
/// by no whole path, an empty one among them, is no folder, so nothing
/// is read from wherever the daemon happens to run.
fn beside(named: impl Fn(&str) -> Option<OsString>) -> (Option<PathBuf>, Option<PathBuf>) {
    let folder = |of: &str| {
        let folder = named(of).map(PathBuf::from);
        folder.filter(|folder| folder.is_absolute())
    };
    let socket = folder("XDG_RUNTIME_DIR");
    let socket = socket.map(|runtime| runtime.join("daemons").join("cadence-spec.sock"));
    let state =
        folder("XDG_STATE_HOME").or_else(|| Some(folder("HOME")?.join(".local").join("state")));
    (socket, state.map(|state| open_work::kept_in(&state)))
}

/// Reads the slice on a thread of its own while a place shows a hold.
fn read_holds(slice: PathBuf, wanted: Arc<Wanted>, told: Sender<Told>) {
    thread::spawn(move || {
        holds::read_while_wanted(&slice, &wanted, |reading| {
            told.send(Told::Holds(reading)).is_ok()
        });
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    fn machines(records: &Value) -> Told {
        Told::Machines(json!({ "records": records }))
    }

    fn machine(name: &str, state: &str, cores: u64, busy: f64) -> Value {
        json!({
            "key": format!("machine:{name}"), "name": name, "state": state,
            "here": name == "harbour", "cpu": {"cores": cores, "busy": busy},
        })
    }

    #[test]
    fn machines_told_with_no_place_on_screen_move_the_places_ten_seconds_apart() {
        let told = || machines(&json!([machine("heron", "ready", 96, 1.0)]));
        let now = Instant::now();
        let after = |seconds: u64| now + Duration::from_secs(seconds);
        let (mut measured, mut paced) = (Measured::default(), Paced::default());
        assert!(
            !paced.owes(measured.tellings(), true, now),
            "nothing told owes nothing"
        );
        measured.hear(told(), now);
        assert!(
            paced.owes(measured.tellings(), false, now),
            "the first telling is made at once"
        );
        paced.made(measured.tellings(), now);
        assert!(
            !paced.owes(measured.tellings(), true, after(60)),
            "and once made owes nothing more"
        );
        measured.hear(told(), after(1));
        assert!(
            !paced.owes(measured.tellings(), false, after(9)),
            "nine seconds on, with the launcher shut, nothing is made again"
        );
        assert!(
            paced.owes(measured.tellings(), false, after(10)),
            "ten seconds on it is"
        );
        assert!(
            !paced.owes(measured.tellings(), true, now + Duration::from_millis(900)),
            "while a place is on screen it is held to the second the old rows keep"
        );
        assert!(
            paced.owes(measured.tellings(), true, after(1)),
            "and made a second after the last making"
        );
        assert_eq!(
            paced.due(measured.tellings(), false, after(4)),
            Some(Duration::from_secs(6)),
            "the loop is told how long a telling held back still rests"
        );
        paced.made(measured.tellings(), after(10));
        let away = Told::Stands(Stood::Away("the node is away".to_owned()), 0);
        measured.hear(away, after(11));
        assert!(
            paced.owes(measured.tellings(), false, after(11)),
            "how the watch stands is said as it changes"
        );
    }

    #[test]
    fn the_watch_names_whole_fields_since_the_node_matches_no_path() {
        let paths: Vec<&str> = SHOWN
            .iter()
            .copied()
            .filter(|name| name.contains('.'))
            .collect();
        assert_eq!(
            paths,
            Vec::<&str>::new(),
            "a path into a field matches no change, so its moving is never told"
        );
        for read in ["cpu", "room", "state", "health", "firmware"] {
            assert!(SHOWN.contains(&read), "{read} moves what a place says");
        }
    }

    #[test]
    fn the_nodes_machines_are_held_and_this_one_is_the_one_it_says_is_here() {
        let mut measured = Measured::default();
        let told = machines(&json!([
            machine("heron", "ready", 96, 1.0),
            machine("harbour", "ready", 16, 0.25),
        ]));
        measured.hear(told, Instant::now());
        assert_eq!(measured.machines.records().count(), 2);
        let here = measured.here().expect("the node says which this is");
        assert_eq!(here["name"], "harbour");
    }

    #[test]
    fn the_wholes_busy_share_is_kept_five_seconds_apart_twenty_at_the_most() {
        let mut measured = Measured::default();
        let told = |busy: f64| {
            machines(&json!([
                machine("heron", "ready", 96, busy),
                machine("skiff", "unreachable", 96, 1.0),
            ]))
        };
        let began = Instant::now();
        measured.hear(told(0.5), began);
        measured.hear(told(0.9), began + Duration::from_secs(2));
        assert_eq!(
            measured.busy_shares,
            [0.5],
            "one too soon after the last isn't kept"
        );
        for step in 1..=30 {
            measured.hear(told(0.25), began + SHARES_APART * step);
        }
        assert_eq!(measured.busy_shares.len(), 20, "the last twenty are kept");
        assert_eq!(
            measured.busy_shares[19], 0.25,
            "a machine out of reach is in no share"
        );
    }

    #[test]
    fn cadence_and_open_work_are_found_only_under_folders_named_by_whole_paths() {
        let found = |said: &[(&str, &str)]| {
            let said: HashMap<&str, &str> = said.iter().copied().collect();
            let (socket, count) = beside(|named| said.get(named).map(OsString::from));
            let text = |path: Option<PathBuf>| path.map(|path| path.display().to_string());
            (text(socket), text(count))
        };
        let own = |path: &str| Some(path.to_owned());
        assert_eq!(
            found(&[
                ("XDG_RUNTIME_DIR", "/run/user/1000"),
                ("HOME", "/home/joel")
            ]),
            (
                own("/run/user/1000/daemons/cadence-spec.sock"),
                own("/home/joel/.local/state/open-work-page/count.json")
            ),
            "where systemd puts each for the unit that writes it"
        );
        assert_eq!(
            found(&[("XDG_STATE_HOME", "/var/state"), ("HOME", "/home/joel")]),
            (None, own("/var/state/open-work-page/count.json")),
            "a state folder named is the one, and no runtime folder is no socket"
        );
        assert_eq!(
            found(&[
                ("XDG_RUNTIME_DIR", "run"),
                ("XDG_STATE_HOME", ""),
                ("HOME", "/home/joel")
            ]),
            (
                None,
                own("/home/joel/.local/state/open-work-page/count.json")
            ),
            "a folder named by no whole path is none, so the home's is read in its place"
        );
        assert_eq!(
            found(&[("XDG_RUNTIME_DIR", ""), ("HOME", "state")]),
            (None, None),
            "and nothing is read from wherever the daemon runs"
        );
    }

    #[test]
    fn a_source_with_no_folder_named_is_said_by_its_folder_and_what_health_loses() {
        assert_eq!(
            unfound(true, true),
            Vec::<&str>::new(),
            "nothing is said where both have a place"
        );
        let [socket] = unfound(false, true)[..] else {
            panic!("one line where only cadence's socket has no place");
        };
        assert!(
            socket.contains("XDG_RUNTIME_DIR") && socket.contains("Spec is unread"),
            "which names the runtime folder and the check it leaves unread: {socket}"
        );
        let [count] = unfound(true, false)[..] else {
            panic!("one line where only open work's count has no place");
        };
        assert!(
            count.contains("HOME") && count.contains("only what cadence counts"),
            "which names the home and what Asked For still says: {count}"
        );
        assert_eq!(
            unfound(false, false),
            [socket, count],
            "and each is said where neither has"
        );
    }

    #[test]
    fn a_node_away_is_said_since_it_first_went_until_it_answers_again() {
        let mut measured = Measured::default();
        let now = Instant::now();
        let away = |at| Told::Stands(Stood::Away("ended: the daemon hung up".to_owned()), at);
        measured.hear(away(1000), now);
        assert_eq!(measured.away, Some(1000), "since its watch went");
        measured.hear(Told::Stands(Stood::Answers, 5000), now);
        assert_eq!(measured.away, None, "an answer ends it");
        measured.hear(away(9000), now);
        assert_eq!(measured.away, Some(9000), "and the next begins anew");
    }

    #[test]
    fn a_hold_says_its_cores_once_two_readings_are_five_seconds_apart() {
        let mut measured = Measured::default();
        let at = Instant::now();
        let counted = |usage_usec: u64| holds::Counted {
            usage_usec,
            memory: 1_500_000_000,
            ..holds::Counted::default()
        };
        let reading = |at: Instant, usage: u64| Reading {
            at,
            slice: Some(counted(usage * 2)),
            scopes: HashMap::from([("e97304ff".to_owned(), counted(usage))]),
        };
        let session = json!({"held": "e97304ff"});
        measured.hear(Told::Holds(reading(at, 1_000_000)), at);
        assert_eq!(measured.hold(&session), None, "one reading says no cores");
        assert_eq!(
            measured.held("e97304ff").map(|held| held.counted.memory),
            Some(1_500_000_000),
            "its memory is said from the first"
        );
        let later = at + Duration::from_secs(5);
        measured.hear(Told::Holds(reading(later, 11_000_000)), later);
        let hold = measured.hold(&session).expect("two readings say its cores");
        assert_eq!((hold.cores, hold.memory), (2.0, 1_500_000_000));
        assert_eq!(measured.slice().map(|slice| slice.cores), Some(4.0));
        assert_eq!(
            measured.hold(&json!({"held": "other"})),
            None,
            "a scope not read"
        );
        assert_eq!(
            measured.hold(&json!({})),
            None,
            "a session mycelium doesn't hold"
        );
        assert_eq!(
            measured.hold(&json!({"held": "e97304ff", "here": false})),
            None,
            "a hold of that name on another machine is not this one's"
        );
        let stale = later + Duration::from_secs(60);
        assert_eq!(
            (measured.hold_at(&session, stale), measured.slice_at(stale)),
            (None, None),
            "what was last read a minute ago is not what is held now"
        );
        let rested = later + Duration::from_secs(3600);
        measured.hear(Told::Holds(reading(rested, 20_000_000)), rested);
        assert_eq!(
            measured.hold(&session),
            None,
            "the first reading after the reader rested says no cores, never an hour's average"
        );
        assert_eq!(measured.slice(), None, "nor does the slice's");
    }
}
