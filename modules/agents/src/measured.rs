//! What the daemon holds of the realm's machines and of what the agents
//! take of this one, for the places of Machines, Health and Footprint:
//! the node's `machine` records, how its watch of them stands, what
//! each held session uses as its node says it (uses.rs), the agents'
//! slice of this machine (holds.rs) and the busy share of
//! the whole's processors over its last readings. The node's receptors,
//! cadence's two headlines (heads.rs) and open work's count
//! (`open_work.rs`) are held beside them, for Health's checks (signs.rs).
//!
//! The node's machines are followed by daemon-serve, asking only for the
//! fields a row shows, so a measure that moves none of them is not told.
//! Of all this the old rows read only what each machine is called
//! (called.rs), so an answer makes a row of theirs again only where it
//! moved a name: it is counted, and the places' keeper
//! (watching.rs) asks of the count whether what is watched is owed a
//! making, which machines' measures owe only ten seconds apart while no
//! place is on screen.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::mpsc::{Sender, channel};
use std::thread;
use std::time::{Duration, Instant};

use daemon_serve::watch::{Held, Stood, follow_standing};
use serde_json::{Value, json};

use crate::called::Called;
use crate::clock;
use crate::heads;
use crate::holds::{self, Reading, Wanted};
use crate::machine_uses;
use crate::sources::Heard;
use crate::survey::{self, Hold};
use crate::uses;

/// The fields of a machine's record a place shows or Health judges: the
/// node's watch tells of these alone. It matches a change by a field's
/// own name, so each is one whole; a telling carries all that moved.
pub(crate) const SHOWN: [&str; 26] = [
    "state",
    "booted",
    "here",
    "cpu",
    "memory",
    "disk",
    "disk_free",
    "disk_band",
    "room",
    "links",
    "link",
    "node",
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
    "agents_slice",
    "disk_uses",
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
    /// What a node said its sessions use.
    Uses(uses::Answer),
    /// Which sessions each other machine's node is asked of from this
    /// moment on, and how often (`uses_far.rs`).
    UsesAsked(crate::uses_far::Shown, Instant, Duration),
    /// What the readers of both wait on, said once as they start, so
    /// a maker that shows a hold keeps them reading.
    Reads(Arc<Wanted>),
    /// What cadence's headlines' follower waits on, said once as it
    /// starts, so a maker that shows Health keeps them watched, and
    /// whether cadence's socket was there then: systemd holds it from
    /// login where cadence is on this machine.
    Shows(Arc<Wanted>, bool),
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
    /// When the node was first heard to say a machine stopped or
    /// released, in the wall's milliseconds, by the machine's name, for
    /// as long as it says so: its record carries no moment its state
    /// changed, so this is the daemon's own first hearing, which rent's
    /// last sample is weighed against (rent.rs's `node_runs`). Kept in
    /// memory only: a daemon started since the stop knows it from its
    /// own start.
    pub stopped: HashMap<String, i64>,
    /// What the nodes last said their sessions use.
    pub uses: uses::Told,
    /// What the agents' slice takes of a machine, by its name, as a
    /// case says it whole: empty but in the cases.
    pub told_slices: HashMap<String, Hold>,
    /// What each machine's own node says its agents' slice takes, the
    /// last reading and the one before it (`machine_uses.rs`).
    pub far_slices: machine_uses::Slices,
    /// The node's `receptor` records, none until its watch of them
    /// answers and from its going away until it answers again: what was
    /// held as it went is no reading of now.
    pub receptors: Option<Held>,
    /// Cadence's headline of Spec and of Asked For, each as last served
    /// while its watch is held, with how long it stands as a reading of
    /// now, and none otherwise.
    pub spec: Option<heads::Headline>,
    pub asked: Option<heads::Headline>,
    /// The second Spec's reading and Asked For's each last stood until,
    /// where the follower found it run out and told it again with no
    /// span (heads.rs): kept until the place has a reading that stands,
    /// for the drawer that says since when it has had none.
    pub lapsed: [Option<u64>; 2],
    /// Open work's count, as its file holds it, none while it has none.
    pub open_work: Option<Value>,
    shown: Arc<Wanted>,
    /// Whether cadence's socket was there as its follower began or it
    /// has served a headline since, and whether open work's count was
    /// ever heard: a source never here leaves Health nothing to wait
    /// for, and counts for nothing in Asked For.
    cadence_seen: bool,
    open_work_heard: bool,
    shared_at: Option<Instant>,
    heard: Tellings,
    /// How many tellings moved what a machine is called.
    renamed: u64,
    read: Option<Reading>,
    slice: Option<holds::Held>,
    wanted: Arc<Wanted>,
}

impl Measured {
    /// Keeps when each machine the node says is stopped or released was
    /// first heard so, `now_ms` for one newly so or heard at a moment
    /// the clock has gone back behind, and forgets one no more said so.
    pub fn stops(&mut self, now_ms: i64) {
        let stopped = |(_, machine): (_, &Value)| {
            let name = machine["name"].as_str()?;
            (survey::runs(machine) == Some(false)).then(|| name.to_owned())
        };
        let stopped: Vec<String> = self.machines.records().filter_map(stopped).collect();
        self.stopped.retain(|name, _| stopped.contains(name));
        for name in stopped {
            let heard = self.stopped.entry(name).or_insert(now_ms);
            *heard = now_ms.min(*heard);
        }
    }

    /// What each machine the node lists is said as (called.rs).
    pub fn called(&self) -> Called {
        let machines = self.machines.records();
        let machines: Vec<&Value> = machines.map(|(_, machine)| machine).collect();
        Called::among(&machines)
    }

    /// Takes what was told at `now`, and says whether the old rows are
    /// owed a making: only where a machine is called otherwise by it.
    pub fn hear(&mut self, told: Told, now: Instant) -> bool {
        let was = matches!(told, Told::Machines(_)).then(|| self.called());
        self.take(told, now);
        let renamed = was.is_some_and(|was| was != self.called());
        self.renamed += u64::from(renamed);
        renamed
    }
    /// The count Landed's records are kept by (inputs.rs).
    pub fn renamed(&self) -> u64 {
        self.renamed
    }

    fn take(&mut self, told: Told, now: Instant) {
        if matches!(told, Told::Machines(_)) {
            self.heard.machines += 1;
        } else {
            self.heard.others += 1;
        }
        match told {
            Told::Machines(answer) => {
                self.machines.took(&answer);
                let machines = self.machines.records().map(|(_, machine)| machine);
                self.far_slices.hear(machines);
                self.stops(i64::try_from(clock::now_ms()).unwrap_or(i64::MAX));
                self.share(now);
            }
            // Said once as the watch goes, however often it is tried
            // again (daemon-serve's standing), so this is since when.
            Told::Stands(Stood::Away(_), at) => self.away = Some(at),
            Told::Stands(Stood::Answers, _) => self.away = None,
            // Held to the interface as the node's other lists are
            // (sources.rs's `reads`): records that don't each say a key
            // leave no reading, and what moved since is taken only into
            // a list that read.
            Told::Receptors(answer) => match crate::sources::reads("receptors", &answer) {
                Some(false) => self.receptors = None,
                Some(true) => {
                    self.receptors.get_or_insert_default().took(&answer);
                }
                None => {
                    self.receptors.as_mut().map(|held| held.took(&answer));
                }
            },
            // A watch asked again is answered with every record first,
            // so the next answer is the whole of them.
            Told::ReceptorsStand(Stood::Away(_)) => self.receptors = None,
            Told::Holds(reading) => self.read(reading),
            Told::Uses(answer) => self.uses.hear(answer),
            Told::UsesAsked(shown, at, pace) => self.uses.asked(&shown, at, pace),
            Told::Reads(wanted) => self.wanted = wanted,
            Told::Shows(shown, there) => {
                self.shown = shown;
                self.cadence_seen |= there;
            }
            Told::Cadence(heads::Said::Head(place, head)) => {
                self.cadence_seen |= head.is_some();
                let (kept, lapsed) = if place == "spec" {
                    (&mut self.spec, &mut self.lapsed[0])
                } else {
                    (&mut self.asked, &mut self.lapsed[1])
                };
                let stood = kept.as_ref().map(|held| held.stands);
                match (stood, head.as_ref().map(|told| told.stands)) {
                    (Some(heads::Stands::Span { until, .. }), Some(heads::Stands::Never)) => {
                        *lapsed = Some(until);
                    }
                    // No watch, or one more with no span, says nothing
                    // of when a reading last stood.
                    (_, Some(heads::Stands::Never) | None) => {}
                    (_, Some(_)) => *lapsed = None,
                }
                *kept = head.or_else(|| kept.take().filter(heads::Headline::spanned));
            }
            // A watch that answers again holds nothing until its answer
            // comes. One that still stands is counted above, which is
            // all it is told for: the places are made again, and one
            // that shows Health says so.
            Told::ReceptorsStand(Stood::Answers) | Told::Cadence(heads::Said::Still) => {}
            Told::OpenWork(count) => {
                self.open_work_heard |= count.is_some();
                self.open_work = count;
            }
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

    /// Takes a reading of the slice, with the processors it kept
    /// busy since the reading before it. A reading before a rest of the
    /// reader's is no reading before: over it, processors busy now would
    /// be said as their average since.
    fn read(&mut self, reading: Reading) {
        let recent = |before: &&Reading| {
            reading.at.saturating_duration_since(before.at) <= holds::WANTED_FOR
        };
        let before = self.read.as_ref().filter(recent);
        let between = before.map(|before| reading.at.saturating_duration_since(before.at));
        let was = before.and_then(|before| before.slice.as_ref());
        self.slice = reading.slice.as_ref().map(|counted| holds::Held {
            cores: was.zip(between).and_then(|(was, between)| {
                holds::cores(was.usage_usec, counted.usage_usec, between)
            }),
            counted: *counted,
        });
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

    /// Whether cadence is on this machine and its two headlines aren't
    /// both `read` for no fault of cadence's: nothing shows Health, so
    /// their watch isn't held, or it was asked less than the paces a
    /// watch may go unanswered before `now`. Health then knows no ill
    /// of them, and can't say all is well. A headline cadence serves
    /// unread ends no wait, nor does one taken back: cadence answers a
    /// new watch at once with what it holds, stale too, and reads after.
    #[must_use]
    pub fn awaits_cadence(&self, read: bool, now: Instant) -> bool {
        let within =
            |since: Instant| now.saturating_duration_since(since) < holds::PACE * heads::UNANSWERED;
        self.cadence_here() && !read && self.shown.wanted_since(now).is_none_or(within)
    }

    /// Whether cadence is on this machine: its socket was there as its
    /// follower began, or a headline of it is or was in hand.
    #[must_use]
    pub fn cadence_here(&self) -> bool {
        self.cadence_seen || self.spec.is_some() || self.asked.is_some()
    }

    /// Whether open work's count is kept on this machine: one is in
    /// hand, or was heard and has gone or stopped reading whole.
    #[must_use]
    pub fn open_work_here(&self) -> bool {
        self.open_work_heard || self.open_work.is_some()
    }

    /// What the agents' slice takes of each machine but this one, by its
    /// name: as its node's record says it, and over that as a reader
    /// told this daemon of says it.
    #[must_use]
    pub fn slices(&self) -> HashMap<String, survey::Slice> {
        let mut slices: HashMap<String, survey::Slice> = self.far_slices.said().collect();
        let told = self.told_slices.iter();
        slices.extend(told.map(|(name, hold)| (name.clone(), survey::Slice::from(*hold))));
        slices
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

/// Follows the node at `node` for its machines, and while a place shows
/// a hold asks it what its sessions use and reads the agents' slice,
/// handing each to the loop that hears `to`.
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
    crate::beside::follow(&told);
    // A file not there holds nothing: a machine without control groups
    // has no slice to read, and its holds stay unread.
    let slice = std::fs::read_to_string(OWN_CGROUP)
        .ok()
        .and_then(|own| holds::slice_under(Path::new(CGROUPS), &own));
    let wanted = Arc::new(Wanted::default());
    if told.send(Told::Reads(Arc::clone(&wanted))).is_ok() {
        read_uses(node.to_owned(), Arc::clone(&wanted), told.clone());
        if let Some(slice) = slice {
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

/// Asks the node what its sessions use, on a thread of its own, while a
/// place shows a hold.
fn read_uses(node: PathBuf, wanted: Arc<Wanted>, told: Sender<Told>) {
    thread::spawn(move || {
        uses::read_while_wanted(&node, &wanted, |answer| {
            told.send(Told::Uses(answer)).is_ok()
        });
    });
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
        for read in ["cpu", "room", "state", "health", "firmware", "link"] {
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
    fn a_machine_the_node_says_stopped_is_kept_from_when_it_was_first_heard_so() {
        let mut measured = Measured::default();
        let mut told = |states: [&str; 3], now_ms: i64| {
            let [shag, tern, gull] = states;
            let records = json!([
                machine("shag", shag, 8, 0.0),
                machine("tern", tern, 8, 0.0),
                machine("gull", gull, 8, 0.0),
            ]);
            measured.machines.took(&json!({ "records": records }));
            measured.stops(now_ms);
            let said = |(name, at): (&String, &i64)| format!("{name} {at}");
            let mut kept: Vec<String> = measured.stopped.iter().map(said).collect();
            kept.sort();
            kept.join(", ")
        };
        let table = [
            (["stopped", "ready", "unreachable"], 5, "shag 5"),
            (["stopped", "released", "unreachable"], 9, "shag 5, tern 9"),
            (["ready", "released", "stopped"], 12, "gull 12, tern 9"),
            (["stopped", "ready", "ready"], 20, "shag 20"),
            (["stopped", "ready", "ready"], 15, "shag 15"),
            (["unreachable", "ready", "ready"], 30, ""),
        ];
        for (states, now_ms, kept) in table {
            assert_eq!(
                told(states, now_ms),
                kept,
                "one stopped or released is kept from its first hearing, through each \
                 telling that says so still; one out of reach is not stopped; one that \
                 runs again is forgotten, a later stop counted from its own hearing; a \
                 clock gone back lowers a hearing; and one gone out of reach is forgotten"
            );
        }
        let before = i64::try_from(clock::now_ms()).unwrap_or(i64::MAX);
        let stopped = json!([machine("tern", "stopped", 8, 0.0)]);
        measured.hear(machines(&stopped), Instant::now());
        let at = measured.stopped.get("tern").copied();
        assert!(
            at.is_some_and(|at| (before..before + 60_000).contains(&at)),
            "what the node tells is weighed as it is heard, by the wall's clock in ms: {at:?}"
        );
    }

    #[test]
    fn the_second_a_headlines_reading_ran_out_is_kept_until_one_stands_again() {
        let mut measured = Measured::default();
        let mut hear = |place: &'static str, stands: Option<heads::Stands>| {
            let head = json!({"unread": false});
            let head = stands.map(|stands| heads::Headline { head, stands });
            let told = Told::Cadence(heads::Said::Head(place, head));
            measured.hear(told, Instant::now());
            measured.lapsed
        };
        let span = heads::Stands::Span { made: 5, until: 9 };
        let never = heads::Stands::Never;
        assert_eq!(
            [
                hear("spec", Some(span)),
                hear("spec", Some(never)),
                hear("spec", Some(never)),
                hear("spec", None),
                hear("asked", Some(never)),
                hear("spec", Some(heads::Stands::Watched)),
                hear("spec", Some(span)),
                hear("spec", Some(never)),
                hear("spec", Some(span)),
            ],
            [
                [None, None],
                [Some(9), None],
                [Some(9), None],
                [Some(9), None],
                [Some(9), None],
                [None, None],
                [None, None],
                [Some(9), None],
                [None, None]
            ],
            "told again with no span, a reading's last second is kept, through one more \
             with none and the watch going, each place its own; a headline that came \
             with no span from the first says no second; and one that stands ends it, \
             by a watch's word or by a span of its own"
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
    fn the_slice_says_its_cores_once_two_readings_are_five_seconds_apart() {
        let mut measured = Measured::default();
        let at = Instant::now();
        let reading = |at: Instant, usage_usec: u64| Reading {
            at,
            slice: Some(holds::Counted {
                usage_usec,
                memory: 1_500_000_000,
                ..holds::Counted::default()
            }),
        };
        measured.hear(Told::Holds(reading(at, 1_000_000)), at);
        assert_eq!(measured.slice(), None, "one reading says no cores");
        let later = at + Duration::from_secs(5);
        measured.hear(Told::Holds(reading(later, 11_000_000)), later);
        let slice = measured.slice().expect("two readings say its cores");
        assert_eq!((slice.cores, slice.memory), (2.0, 1_500_000_000));
        let stale = later + Duration::from_secs(60);
        assert_eq!(
            measured.slice_at(stale),
            None,
            "what was last read a minute ago is not what is held now"
        );
        let rested = later + Duration::from_secs(3600);
        measured.hear(Told::Holds(reading(rested, 20_000_000)), rested);
        assert_eq!(
            measured.slice(),
            None,
            "the first reading after the reader rested says no cores, never an hour's average"
        );
    }
}
