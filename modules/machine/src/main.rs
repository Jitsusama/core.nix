//! machine SOCKET [ROOT] [--words FILE] [--numbers FILE]
//!
//! How this machine is doing, held ready for the shell and anything else
//! that asks, over SOCKET in the shell's daemon interface (docs/daemons.md):
//! the processor, the memory, each disk, this boot, the programs using
//! the machine most, its sensors, thermal zones and cooling, each power
//! supply, how it sleeps, its firmware, the screen's backlight and the
//! room's light, the brightness and warmth the backlight program
//! steers the built-in screen to, who has each camera open, Keep Awake's
//! locks and the power profile (kept.rs), and the keyboards connected,
//! caps lock, a board's layer and what key-counts has tallied of each
//! keyboard, each a record whose figures are
//! the kernel's own or its services'
//! (lib.rs says how they're named). The kernel's files are read under
//! ROOT, `/` unless a test says otherwise.
//!
//! Nothing is read while nobody watches, so an idle machine wakes it for
//! nothing. While someone does, what they watch is read once a second,
//! and once more a fifth of a second after a read whose rates aren't of
//! now (a first read's are since boot, and one after a gap since then),
//! so a figure stands for now as soon as it can. Each read tells every
//! watch the records it changed, all in one line. The programs are read
//! only while someone watches `using`, or a process's tree by its key,
//! since reading every process costs the most. What the system bus's
//! services say is asked each on a thread of its own, so a slow bus never
//! holds a read back, and only while its kind is watched: each disk's
//! health of `UDisks` once a minute, the battery's times of `UPower` every
//! five seconds, idling and what holds sleep off of logind every two, and
//! the firmware of fwupd once a minute and whenever it says it changed.
//! Its signals are listened for only while firmware is watched, but
//! logind's `PrepareForSleep` always, since a sleep happens while nothing
//! watches, and a signal wakes nothing until it comes. The backlight
//! program's files are heard as it writes them while their kinds are
//! watched, so a switch turned in the launcher reads turned within a
//! frame, not at the next second's read, and so are the cameras' holders,
//! so a program opening a camera is said as it does, and the keyboards'
//! watchers' files, so caps lock is lit on the screen as it is on the
//! board. Keep Awake's files and the
//! machine's chosen profile are heard as they're written, and
//! power-profiles-daemon as it says it changed, from the daemon's start,
//! since the shell watches them while the launcher's shut: neither is
//! read on a clock, so watching them wakes nothing until they change.
//! The network links and their addresses (links.rs) are dumped from the
//! kernel's route socket as their watch begins, and again only as the
//! kernel says one changed, so Network reads them without spawning ip.
//!
//! Heat's, Power's and Firmware's rows and headlines are made here too,
//! ready for the launcher (`heat_rows.rs`, `power_rows.rs`,
//! `firmware_rows.rs`), in the launcher's words
//! (`--words`, its `words.json`) and number settings (`--numbers`,
//! `{ group, point }`): a watch of kind `row` or `head` with `place`
//! `heat` has the sensors, zones, cooling and processor read as their
//! own watch would, one with `place` `power` the supplies, and one with
//! `place` `firmware` fwupd, and one with `place` `machine` the processor,
//! the memory and the boot (`machine_rows.rs`, `processor_rows.rs`),
//! and one with `place` `disk` the disks, whose rows are Machine's Disk
//! (`disk_rows.rs`), a place of its own since each read asks an NVMe
//! disk its temperature, and each read makes that place's rows again and tells only those that
//! changed. Machine's are made again as the programs using them are read
//! too, though watching its rows doesn't read them, since that reads
//! every process's files: the shell watches `using` while it's looked at.
//! The processor's own telemetry is asked only while Heat's rows are
//! watched, or `telemetry` is, as the shell watches it while a Processor
//! answer can be seen; Machine's rows are made again with each of its
//! seconds then, for what held the processor back and kept it from
//! resting (`telemetry_rows.rs`).
//! Handed no words, it makes no rows.
//!
//! It acts as well as answers, so the shell spawns and writes nothing of
//! its own: `charge-limit` moves a battery's charge limit, and the supply
//! is read again before the act is answered, so each watch is told the
//! new limit first. The firmware's acts (acts.rs) can wait minutes on
//! fwupd or a polkit prompt, so each goes on a thread of its own, one at
//! a time, and is answered once it's done, the connection answering
//! everything else meanwhile; fwupd is asked again as each ends.
//!
//! It speaks through daemon-serve, as every daemon does: each read that
//! moves a record hands it every record held, and it tells each watch
//! what moved. What a get, a list or a watch beginning names is read
//! first where it isn't fresh (`read_for`), and a watch beginning or
//! ending wakes what reads for it (`heard_watches`).

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet, VecDeque};
use std::os::unix::net::UnixListener;
use std::path::PathBuf;
use std::process::ExitCode;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::{Arc, Condvar, Mutex, MutexGuard, Weak};
use std::time::{Duration, Instant};

use daemon_serve::serve::{Shared as Served, Wanted, accept, listen};
use machine::firmware::answers::Answers;
use machine::interface::{APART, DOMAIN, KINDS, MADE, act_of, error, kind_of, place_of, refused};
use machine::words::Words;
use machine::{
    Root, acts, boot, camera, clock_ms, counts, disk, disk_rows, firmware, firmware_rows, guard,
    heat, heat_rows, kept, keyboards, light, links, machine_rows, memory, now_ms, power_rows,
    processor, rounded, rows, screen_acts, sleep, spent::Spent, status, steered, supply, telemetry,
    tree, units, using, written::Written,
};
use ready_rows::kept::Kept;
use serde_json::{Value, json};
use terminal_kit::{Exit, Failure, Help, flags};

/// How often what's watched is read.
const EVERY: Duration = Duration::from_secs(1);
/// How soon after a read whose rates aren't of now it's read again.
const SOON: Duration = Duration::from_millis(200);
/// How long a firmware act that says no patience of its own is waited
/// for: a polkit prompt left unanswered, not a change still going in.
const ACT_PATIENCE: Duration = Duration::from_secs(120);
/// How often each disk's health is asked while disks are watched.
const HEALTH_EVERY: Duration = Duration::from_secs(60);
/// The longest a call to a bus service may take, so one that hangs can't
/// hold its thread.
const BUS_WAIT: Duration = Duration::from_secs(10);
/// How often `UPower` is asked while supplies are watched; it works its
/// times out afresh no more often than this.
const UPOWER_EVERY: Duration = Duration::from_secs(5);
/// How often fwupd is asked while firmware is watched, unless it says
/// something changed first.
const FIRMWARE_EVERY: Duration = Duration::from_secs(60);
/// How often logind is asked while `awake` is watched.
const LOGIND_EVERY: Duration = Duration::from_secs(2);
/// What a get answers from what's held, rather than reading again.
const FRESH: Duration = Duration::from_millis(1500);
/// How near its time a kind is read with others due now.
const LEEWAY: Duration = Duration::from_millis(50);
/// The kinds read as their files are written (`heard_loop`), never on
/// the second.
const STEERED: [&str; 2] = ["brightness", "warmth"];
const KEYBOARDS: [&str; 2] = ["keyboards", "capslock"];
const HEARD: [&str; 9] = [
    "link",
    "brightness",
    "warmth",
    "camera",
    "keyboards",
    "capslock",
    "layer",
    "counts",
    "status",
];
/// How often a watch on files heard looks to see whether it's still
/// wanted, once every folder is watched.
const RESTING: Duration = Duration::from_secs(60);
/// The kinds read as their files are written, their bus says they
/// changed or their reader tells a second (`kept_loop`, `profile_loop`,
/// `telemetry_loop`).
const KEPT: [&str; 3] = ["kept", "profile", "telemetry"];
/// How long `kept_loop` waits on its files before looking again for a
/// folder that isn't there, as `/run/power-profile` isn't while its
/// service starts again.
const KEPT_LOOKS_AGAIN: Duration = Duration::from_secs(10);
/// A place whose rows and headline are made here, and the kinds they're
/// made of, read together while they're watched.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Place {
    name: &'static str,
    sources: &'static [&'static str],
    /// Kinds whose reads make its rows again, though watching them
    /// doesn't read them.
    heard: &'static [&'static str],
}

impl Place {
    /// Its headline's key.
    fn head(self) -> String {
        format!("head:{}", self.name)
    }

    fn holds(self, key: &str) -> bool {
        place_of(key) == Some(self.name)
    }
}

const HEAT: Place = Place {
    name: "heat",
    sources: &["sensor", "zone", "cooling", "processor"],
    heard: &[],
};
const POWER: Place = Place {
    name: "power",
    sources: &["supply"],
    heard: &[],
};
const FIRMWARE: Place = Place {
    name: "firmware",
    sources: &["firmware"],
    heard: &[],
};
const MACHINE: Place = Place {
    name: "machine",
    sources: &["processor", "memory", "boot"],
    heard: &["using", "telemetry"],
};
const DISK: Place = Place {
    name: "disk",
    sources: &["disk"],
    heard: &[],
};
const PLACES: [Place; 5] = [HEAT, POWER, FIRMWARE, MACHINE, DISK];
/// How lately the programs must have been read for Machine's rows to say
/// them: two reads' time, so one read a little late doesn't lose them.
const USING_FRESH: Duration = Duration::from_secs(2);
/// How long to wait before asking the processor's telemetry again once
/// it couldn't be reached, as on a machine with none or while its reader
/// restarts. A refused connection costs one call, so a few seconds keeps
/// Heat's own parts from going missing for long after a switch.
const TELEMETRY_AGAIN: Duration = Duration::from_secs(5);
/// How many of the last reads' times health says.
const TIMES: usize = 32;

/// The counters each kind's rates are measured from, and what's fixed.
struct Reader {
    root: Root,
    fixed: processor::Fixed,
    page_b: u64,
    processor: Option<processor::Counters>,
    /// The processor's last record, said again while a read comes too
    /// soon to measure, since a kind read that says nothing of a key is
    /// taken to have let it go.
    processor_said: Option<Value>,
    memory: Option<memory::Counters>,
    disks: Option<disk::Counters>,
    disk_sensors: disk::Kept,
    programs: Option<using::Counters>,
    /// The sensors' labels and limits, read once.
    sensors: heat::Kept,
    /// Where the backlight program says what it steers the screen to, or
    /// none for a session with no runtime folder.
    steered: Option<steered::Files>,
    /// The session's runtime folder, where Keep Awake leaves its files.
    runtime: Option<String>,
    /// Where a board's watcher says its layer, or none for a session with
    /// no runtime folder.
    layer: Option<String>,
    /// The watchers whose status files are read, and the heartbeat each
    /// was last heard at.
    watchers: Vec<status::Watcher>,
    statuses: status::Kept,
    /// The program behind lag-watch's last wait.
    behind: using::Behind,
    /// What each battery's charging is set to, read once a minute.
    charging: supply::Settings,
    /// Where who reads a camera through `PipeWire` is found, as `Shared`
    /// holds it too.
    pipewire: Arc<camera::PipeWire>,
}

impl Reader {
    /// The processor's record at `at`, or the one read just now, said
    /// again: one measured over less than a few of the kernel's ticks
    /// would say no busy share at all, and one left unsaid would be let
    /// go of.
    fn processor_record(&mut self, at: u64) -> Option<Value> {
        if processor::too_soon(self.processor.as_ref(), at) {
            return self.processor_said.clone();
        }
        let now = processor::counters(&self.root, at);
        let record = processor::record(&self.root, &self.fixed, &now, self.processor.as_ref());
        self.processor_said = Some(record.clone());
        self.processor = Some(now);
        Some(record)
    }

    /// Reads the kinds of these that are heard as their files are
    /// written (`HEARD`).
    fn heard(&mut self, kinds: &HashSet<String>, spent: &mut Spent) -> Vec<Value> {
        let wants = |kind: &str| kinds.contains(kind);
        let mut records = Vec::new();
        if let Some(files) = self.steered.as_ref() {
            if wants("brightness") {
                records.extend(steered::brightness(&self.root, files));
                spent.ended("brightness", Instant::now());
            }
            if wants("warmth") {
                records.extend(steered::warmth(&self.root, files));
                spent.ended("warmth", Instant::now());
            }
        }
        if wants("camera") {
            records.extend(camera::cameras(&self.root, &self.pipewire));
            spent.ended("camera", Instant::now());
        }
        if wants("link") {
            records.extend(links::links(&self.root));
            spent.ended("link", Instant::now());
        }
        if wants("keyboards") {
            records.push(keyboards::connected(&self.root));
            spent.ended("keyboards", Instant::now());
        }
        if wants("capslock") {
            records.push(keyboards::capslock(&self.root));
            spent.ended("capslock", Instant::now());
        }
        if wants("layer") {
            records.extend(keyboards::layer(&self.root, self.layer.as_deref()));
            spent.ended("layer", Instant::now());
        }
        if wants("counts") {
            records.extend(counts::boards(&self.root));
            spent.ended("counts", Instant::now());
        }
        if wants("status") {
            let mut told = self.statuses.records(
                &self.root,
                &self.watchers,
                Instant::now(),
                status::since_epoch(),
            );
            for record in &mut told {
                self.behind
                    .told(&self.root, record, clock_ms(), self.page_b);
            }
            records.extend(told);
            spent.ended("status", Instant::now());
        }
        records
    }

    /// Reads these kinds, as rates from their last read, the trees of
    /// these pids among them, with what the buses last said; and what
    /// each kind read took, in microseconds.
    fn read(
        &mut self,
        kinds: &HashSet<String>,
        trees: &BTreeSet<u32>,
        buses: &Buses,
    ) -> (Vec<Value>, BTreeMap<&'static str, u64>) {
        let health = &buses.health;
        let at = clock_ms();
        let mut records = Vec::new();
        let mut spent = Spent::from(Instant::now());
        let wants = |kind: &str| kinds.contains(kind);
        if wants("processor") {
            records.extend(self.processor_record(at));
            spent.ended("processor", Instant::now());
        }
        if wants("memory") {
            let now = memory::counters(&self.root, at);
            records.push(memory::record(
                &self.root,
                &now,
                self.memory.as_ref(),
                self.page_b,
            ));
            self.memory = Some(now);
            spent.ended("memory", Instant::now());
        }
        if wants("disk") {
            let names = disk::disks(&self.root);
            let now = disk::counters(&self.root, at, &names);
            for name in names.iter().filter(|name| now.disks.contains_key(*name)) {
                let said = health.get(name).cloned().unwrap_or(Value::Null);
                records.push(disk::record(
                    &self.root,
                    name,
                    &now,
                    self.disks.as_ref(),
                    &said,
                    &mut self.disk_sensors,
                ));
            }
            self.disks = Some(now);
            spent.ended("disk", Instant::now());
        }
        if wants("boot") {
            records.push(boot::record(&self.root, boot::asleep_s()));
            spent.ended("boot", Instant::now());
        }
        if wants("sensor") {
            records.extend(heat::sensors(&self.root, &mut self.sensors, Instant::now()));
            spent.ended("sensor", Instant::now());
        }
        if wants("zone") {
            records.extend(heat::zones(&self.root, &mut self.sensors, Instant::now()));
            spent.ended("zone", Instant::now());
        }
        if wants("cooling") {
            records.extend(heat::cooling(&self.root, &mut self.sensors, Instant::now()));
            spent.ended("cooling", Instant::now());
        }
        if wants("firmware") {
            records.extend(buses.firmware.iter().cloned());
            spent.ended("firmware", Instant::now());
        }
        if wants("sleep") {
            records.push(sleep::record(&self.root));
            spent.ended("sleep", Instant::now());
        }
        if wants("backlight") {
            records.extend(light::backlights(&self.root));
            spent.ended("backlight", Instant::now());
        }
        if wants("light") {
            records.extend(buses.light.iter().cloned());
            spent.ended("light", Instant::now());
        }
        records.extend(self.heard(kinds, &mut spent));
        if wants("awake") {
            records.push(sleep::awake(&buses.logind));
            spent.ended("awake", Instant::now());
        }
        if wants("kept") {
            records.extend(kept::locks(&self.root, self.runtime.as_deref()));
            spent.ended("kept", Instant::now());
        }
        if wants("profile") {
            records.push(kept::profile(&self.root, &buses.profile));
            spent.ended("profile", Instant::now());
        }
        if wants("telemetry") {
            records.push(telemetry::record(buses.telemetry));
            spent.ended("telemetry", Instant::now());
        }
        if wants("supply") {
            records.extend(self.supplies(&buses.upower));
            spent.ended("supply", Instant::now());
        }
        if wants("using") || (wants("tree") && !trees.is_empty()) {
            records.extend(self.programs_and_trees(wants("using"), wants("tree"), trees, at));
            spent.ended("using", Instant::now());
        }
        (records, spent.by_kind())
    }

    /// Each power supply's record, with what `UPower` last said of it.
    fn supplies(&mut self, upower: &BTreeMap<String, Value>) -> Vec<Value> {
        supply::supplies(&self.root)
            .into_iter()
            .map(|name| {
                let said = upower.get(&name).cloned().unwrap_or(Value::Null);
                supply::record(&self.root, &name, &said, &mut self.charging, Instant::now())
            })
            .collect()
    }

    /// The programs' records where `using` asks them, and these pids'
    /// trees where `trees_too` says. They share one read of every process, and each measures its
    /// rates from whichever read came last, so their time is one kind's,
    /// `using`.
    fn programs_and_trees(
        &mut self,
        using: bool,
        trees_too: bool,
        trees: &BTreeSet<u32>,
        at: u64,
    ) -> Vec<Value> {
        let mut records = Vec::new();
        let now = using::counters(&self.root, at);
        if using {
            records.extend(using::records(&now, self.programs.as_ref(), self.page_b));
        }
        if trees_too && !trees.is_empty() {
            records.extend(tree::records(
                trees,
                &now,
                self.programs.as_ref(),
                self.page_b,
            ));
        }
        self.programs = Some(now);
        records
    }
}

/// What the system bus's services last said, for a read to put in its
/// records.
struct Buses {
    health: BTreeMap<String, Value>,
    upower: BTreeMap<String, Value>,
    logind: Value,
    firmware: Vec<Value>,
    light: Vec<Value>,
    profile: Value,
    /// How the processor's telemetry stands, as `telemetry:processor`
    /// says it: asking, heard, refused or missing.
    telemetry: &'static str,
}

/// Everything the threads share.
struct Daemon {
    held: BTreeMap<String, Value>,
    /// When each kind was last read.
    read_at: HashMap<String, Instant>,
    /// What serves the records, and holds the watches.
    served: Arc<Served>,
    /// Each disk's health as `UDisks` last said it.
    health: BTreeMap<String, Value>,
    /// How asking `UDisks` stands: "answering", or "refused" and why.
    udisks: Value,
    /// What `UPower` last worked out of each supply, by its name.
    upower: BTreeMap<String, Value>,
    /// What logind last said of idling and sleep.
    logind: Value,
    /// fwupd's records, as it last said them.
    firmware: Vec<Value>,
    /// The light sensors' records, as `light_loop` last read them.
    light: Vec<Value>,
    /// What power-profiles-daemon last said, as `profile_loop` heard it.
    profile: Value,
    /// The launcher's words, which rows are said in, or none to make none.
    words: Option<Words>,
    /// The reads Heat's sparks keep while its rows are watched.
    heat: heat_rows::Heat,
    /// The reads Power's sparks keep while its rows are watched.
    power: power_rows::Power,
    /// The reads the Disk's sparks keep while its rows are watched.
    disk: disk_rows::Disk,
    /// How Firmware's acts stand: the one going, so another waits its
    /// turn, and how each ended while its rows are watched.
    acting: firmware_rows::Acting,
    /// Each place's rows and headline as last told, by the place's name,
    /// so each row keeps its order and one coming or going sends itself
    /// alone, where ordering siblings by where they stood sent every one
    /// after it again (FEH1HE, 2026-11-10).
    kept: BTreeMap<&'static str, Kept>,
    /// The places a watch beginning was read for and doesn't hold yet
    /// (`read_for`, `arrived`). A watch is read for before it's held,
    /// outside the lock that holds the watches, and a watch of another place
    /// beginning or ending between the two let the rows just made go as
    /// no watch's, so the watch was answered without them, or told they'd
    /// gone, until the read a second on. A step into Machine begins five
    /// watches at once: under load the shell heard all seven of Power's
    /// records gone 13 ms after its watch was answered, and where Machine
    /// was left within that second they stayed gone, so Battery's Health
    /// was unfound from the root in 4 of 28 lab runs of the launcher's
    /// goes-places test (2026-12-09).
    arriving: BTreeSet<&'static str>,
    /// What the processor's telemetry last told, while it's asked.
    telemetry: telemetry::Heard,
    /// The kinds whose source said they changed, to be asked again now.
    hurried: HashSet<String>,
    /// When the last sleep began and ended, as logind's signal said.
    slept: Arc<Mutex<Value>>,
    /// How long each of the last reads took, in microseconds.
    took: VecDeque<u64>,
    /// What each kind of those reads took, in the same order.
    kinds_took: VecDeque<BTreeMap<&'static str, u64>>,
}

struct Shared {
    daemon: Mutex<Daemon>,
    reader: Mutex<Reader>,
    woken: Condvar,
    /// `PipeWire`'s registry, listed before the reader's lock is taken, so
    /// a `PipeWire` slow to answer holds up no other read.
    pipewire: Arc<camera::PipeWire>,
}

/// What `machine --help` says, as its unit runs it.
fn help() -> Help {
    Help::new(
        "machine",
        "holds how this machine is doing ready for the shell",
    )
    .example(
        "machine SOCKET --words FILE --numbers FILE",
        "as its unit runs it, reading the kernel under /",
    )
    .example(
        "machine SOCKET ROOT",
        "reading the kernel's files under ROOT, as a test does",
    )
    .option(
        "--words FILE",
        "the launcher's words, without which it makes no rows",
    )
    .option("--numbers FILE", "how numbers group and point")
    .exit(
        Exit::Usage,
        "it was given no socket, or a flag or word it doesn't take",
    )
    .exit(Exit::Failed, "it couldn't listen on its socket")
}

/// The flags its unit may hand it, each with a file.
const FLAGS: [&str; 2] = ["--words", "--numbers"];

/// Where it serves, what it reads under, and the words its rows say.
struct Args {
    socket: PathBuf,
    root: Root,
    words: Option<String>,
    numbers: Option<String>,
}

/// What it was started with.
///
/// # Errors
///
/// Asked wrongly, 64, when it's given no socket.
fn args(given: &[String]) -> Result<Args, Failure> {
    let wrongly = |what: String| Failure::new(Exit::Usage, what).try_this("machine --help");
    let mut given = given.iter();
    let mut named = Vec::new();
    let (mut words, mut numbers) = (None, None);
    while let Some(arg) = given.next() {
        let held = match arg.as_str() {
            "--words" => &mut words,
            "--numbers" => &mut numbers,
            flag if flag.starts_with('-') => {
                return Err(flags::unknown("option", flag, &FLAGS).try_this("machine --help"));
            }
            word => {
                named.push(word.to_owned());
                continue;
            }
        };
        let value = given
            .next()
            .ok_or_else(|| wrongly(format!("{arg} needs a file")))?;
        *held = Some(value.clone());
    }
    let mut named = named.into_iter();
    let socket = named
        .next()
        .ok_or_else(|| wrongly("machine needs the socket it serves on".to_owned()))?;
    let root = named.next().unwrap_or_else(|| "/".to_owned());
    if let Some(extra) = named.next() {
        return Err(wrongly(format!("machine takes no word like {extra}")));
    }
    Ok(Args {
        socket: PathBuf::from(socket),
        root: Root::new(root),
        words,
        numbers,
    })
}

fn main() -> ExitCode {
    terminal_kit::main(&help(), env!("CARGO_PKG_VERSION"), |context| {
        serve(args(&context.args)?)
    })
}

/// Reads and serves until it's stopped.
///
/// # Errors
///
/// 1 when it can't listen on its socket.
fn serve(args: Args) -> Result<(), Failure> {
    let Args {
        socket,
        root,
        words,
        numbers,
    } = args;
    let words = worded(words.as_deref(), numbers.as_deref());
    let listener = listen(&socket).map_err(|why| {
        Failure::new(
            Exit::Failed,
            format!("machine can't listen on {}", socket.display()),
        )
        .because(why.to_string())
    })?;
    let (heard, watches) = mpsc::channel();
    let shared = started(&root, words, heard);
    {
        let shared = Arc::clone(&shared);
        std::thread::spawn(move || heard_watches(&shared, &watches));
    }
    {
        let shared = Arc::clone(&shared);
        let path = root.path(telemetry::PATH);
        std::thread::spawn(move || telemetry_loop(&shared, &path));
    }
    {
        let shared = Arc::clone(&shared);
        std::thread::spawn(move || watch_loop(&shared));
    }
    {
        let shared = Arc::clone(&shared);
        std::thread::spawn(move || health_loop(&shared));
    }
    {
        let shared = Arc::clone(&shared);
        std::thread::spawn(move || upower_loop(&shared));
    }
    {
        let shared = Arc::clone(&shared);
        std::thread::spawn(move || logind_loop(&shared));
    }
    {
        let slept = Arc::clone(&lock(&shared.daemon).slept);
        std::thread::spawn(move || sleeps_loop(&slept));
    }
    {
        let shared = Arc::clone(&shared);
        std::thread::spawn(move || firmware_loop(&shared));
    }
    if let Some(files) = steered::Files::of_session() {
        let shared = Arc::clone(&shared);
        let folders = files
            .folders()
            .iter()
            .map(|folder| root.path(folder))
            .collect::<Vec<_>>();
        std::thread::spawn(move || {
            heard_loop(&shared, &STEERED, &folders, |name| files.names(name));
        });
    }
    {
        let shared = Arc::clone(&shared);
        let folders = vec![root.path(camera::FOLDER)];
        // Read again on a clock too while `PipeWire` holds a camera, since
        // who reads it there changes with no file written.
        let due = |shared: &Shared| shared.pipewire.due();
        std::thread::spawn(move || {
            heard_until(&shared, &["camera"], &folders, camera::names, due);
        });
    }
    {
        let shared = Arc::clone(&shared);
        let root = root.clone();
        std::thread::spawn(move || kept_loop(&shared, &root));
    }
    {
        let shared = Arc::clone(&shared);
        std::thread::spawn(move || profile_loop(&shared));
    }
    hear_keyboards_and_watchers(&shared, &root);
    {
        let shared = Arc::clone(&shared);
        std::thread::spawn(move || links_loop(&shared));
    }
    {
        let shared = Arc::clone(&shared);
        std::thread::spawn(move || light_loop(&shared, &root));
    }
    answered(&shared, listener);
}

/// Every record held handed over, so how the sources stand is said from
/// the first hello, then each connection to `listener` answered, for
/// good, while the threads read.
fn answered(shared: &Shared, listener: UnixListener) -> ! {
    let served = {
        let daemon = lock(&shared.daemon);
        hand_over(&daemon);
        Arc::clone(&daemon.served)
    };
    accept(served, listener);
    loop {
        std::thread::park();
    }
}

/// What every thread shares, reading under `root`, saying rows in
/// `words` and telling `heard` as each watch begins or ends.
fn started(root: &Root, words: Option<Words>, heard: Sender<()>) -> Arc<Shared> {
    Arc::new_cyclic(|this| shared(root, words, serving(this, heard)))
}

/// What serves `shared`'s records: its acts answered each on a thread of
/// its own, since a firmware act waits on fwupd; what an ask names read
/// first; and health saying how long reads took. A watch beginning or
/// ending is told to `heard`, since it's told under the lock that holds
/// the watches, which the daemon's lock is never taken under. A watch
/// held, or kept on, is said so its places are no longer arriving.
fn serving(shared: &Weak<Shared>, heard: Sender<()>) -> Arc<Served> {
    let this = Weak::clone(shared);
    let answer = move |said: &Value| {
        let shared = this.upgrade()?;
        own(&shared, said)
    };
    let served = Served::new(DOMAIN, Box::new(answer));
    served.slow(&["act"]);
    let this = Weak::clone(shared);
    served.fresh(Box::new(move |wanted| {
        if let Some(shared) = this.upgrade() {
            read_for(&shared, wanted);
        }
    }));
    let this = Weak::clone(shared);
    served.begun(Box::new(move |wanted| {
        if let Some(shared) = this.upgrade() {
            arrived(&shared, wanted);
        }
    }));
    let this = Weak::clone(shared);
    served.health_too(Box::new(move || {
        this.upgrade().map_or(Value::Null, |shared| health(&shared))
    }));
    served.on_watches(Box::new(move || {
        let _ = heard.send(());
    }));
    served
}

/// As each watch begins or ends: lets go what no watch holds now, and
/// wakes every loop to look at what's watched again. The daemon's lock is
/// taken before the loops are woken, so one that just found nothing
/// watched is already waiting.
fn heard_watches(shared: &Shared, watches: &Receiver<()>) {
    for () in watches {
        let mut daemon = lock(&shared.daemon);
        let_go(&mut daemon);
        drop(daemon);
        shared.woken.notify_all();
    }
}

/// The launcher's words, from its words.json at `words` and its number
/// settings at `numbers`, or none, said in the journal, where it was
/// handed none or they can't be read.
fn worded(words: Option<&str>, numbers: Option<&str>) -> Option<Words> {
    let read = |path: &str| {
        std::fs::read_to_string(path)
            .ok()
            .and_then(|text| serde_json::from_str::<Value>(&text).ok())
    };
    let Some(vocabulary) = words.and_then(read) else {
        eprintln!("<5>handed no words it can read, so it makes no rows");
        return None;
    };
    let numbers = numbers.and_then(read).unwrap_or(Value::Null);
    let mark = |name: &str| numbers[name].as_str().unwrap_or("").to_owned();
    Some(Words::new(&vocabulary, &mark("group"), &mark("point")))
}

/// Hears the keyboards' lights, the layer and the key counts, and the
/// watchers' status, each as its files are written.
fn hear_keyboards_and_watchers(shared: &Arc<Shared>, root: &Root) {
    {
        let shared = Arc::clone(shared);
        let folders = vec![root.path(keyboards::LIGHTS)];
        std::thread::spawn(move || heard_loop(&shared, &KEYBOARDS, &folders, keyboards::names));
    }
    {
        let shared = Arc::clone(shared);
        let folders = vec![root.path(counts::FOLDER)];
        std::thread::spawn(move || heard_loop(&shared, &["counts"], &folders, counts::names));
    }
    if let Some(folder) = keyboards::layer_file()
        .as_deref()
        .and_then(|file| std::path::Path::new(file).parent())
        .map(|folder| root.path(&folder.to_string_lossy()))
    {
        let shared = Arc::clone(shared);
        let folders = vec![folder];
        std::thread::spawn(move || {
            heard_loop(&shared, &["layer"], &folders, keyboards::names_the_layer);
        });
    }
    let shared = Arc::clone(shared);
    let folders = lock(&shared.reader)
        .watchers
        .iter()
        .map(|watcher| root.path(&watcher.folder))
        .collect::<Vec<_>>();
    std::thread::spawn(move || {
        let due = |shared: &Shared| {
            let reader = lock(&shared.reader);
            reader.statuses.due(&reader.watchers)
        };
        heard_until(&shared, &["status"], &folders, status::names, due);
    });
}

/// What every thread shares, holding nothing yet, reading under `root`,
/// saying rows in `words` and serving through `served`.
fn shared(root: &Root, words: Option<Words>, served: Arc<Served>) -> Shared {
    // SAFETY: sysconf only reads a constant of the running system.
    let page = unsafe { libc::sysconf(libc::_SC_PAGESIZE) };
    let pipewire = Arc::new(camera::PipeWire::from_environment(root));
    Shared {
        daemon: Mutex::new(Daemon {
            held: BTreeMap::new(),
            read_at: HashMap::new(),
            served,
            health: BTreeMap::new(),
            udisks: json!({"state": "starting"}),
            upower: BTreeMap::new(),
            logind: Value::Null,
            firmware: Vec::new(),
            light: Vec::new(),
            profile: Value::Null,
            words,
            heat: heat_rows::Heat::default(),
            power: power_rows::Power::default(),
            disk: disk_rows::Disk::default(),
            acting: firmware_rows::Acting::default(),
            kept: BTreeMap::new(),
            arriving: BTreeSet::new(),
            telemetry: telemetry::Heard::default(),
            hurried: HashSet::new(),
            slept: Arc::new(Mutex::new(Value::Null)),
            took: VecDeque::new(),
            kinds_took: VecDeque::new(),
        }),
        reader: Mutex::new(Reader {
            fixed: processor::fixed(root),
            root: root.clone(),
            page_b: u64::try_from(page).unwrap_or(4096),
            processor: None,
            processor_said: None,
            memory: None,
            disks: None,
            disk_sensors: disk::Kept::default(),
            programs: None,
            sensors: heat::Kept::default(),
            steered: steered::Files::of_session(),
            runtime: std::env::var("XDG_RUNTIME_DIR")
                .ok()
                .filter(|folder| !folder.is_empty()),
            layer: keyboards::layer_file(),
            watchers: status::of_session(),
            statuses: status::Kept::asking(units::standing),
            behind: using::Behind::default(),
            charging: supply::Settings::default(),
            pipewire: Arc::clone(&pipewire),
        }),
        woken: Condvar::new(),
        pipewire,
    }
}

fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
}

/// The kinds some watch holds, of every place or by a key, as the rows
/// of a place watched are said by `makes`.
fn watched(daemon: &Daemon) -> HashSet<String> {
    let served = &daemon.served;
    let mut kinds: HashSet<String> = served
        .keys_watched()
        .iter()
        .filter_map(|key| kind_of(key))
        .map(str::to_owned)
        .collect();
    let whole = KINDS.iter().filter(|kind| served.watches(kind, ""));
    kinds.extend(whole.map(|kind| (*kind).to_owned()));
    kinds
}

/// The pids whose trees some watch names by key.
fn watched_trees(daemon: &Daemon) -> BTreeSet<u32> {
    let keys = daemon.served.keys_watched();
    keys.iter().filter_map(|key| tree::pid_of(key)).collect()
}

/// Whether some watch holds a place's rows or its headline.
fn makes(daemon: &Daemon, place: Place) -> bool {
    let served = &daemon.served;
    daemon.words.is_some()
        && (served.watches("row", place.name)
            || served.watches("head", place.name)
            || served.keys_watched().iter().any(|key| place.holds(key)))
}

/// The places whose rows some watch holds.
fn making(daemon: &Daemon) -> Vec<Place> {
    PLACES
        .into_iter()
        .filter(|place| makes(daemon, *place))
        .collect()
}

/// The kinds read for these: each as it is, but a made kind, which is
/// read as what these places' rows are made of.
fn sources_of(kinds: &HashSet<String>, places: &[Place]) -> HashSet<String> {
    let mut read: HashSet<String> = kinds
        .iter()
        .filter(|kind| !MADE.contains(&kind.as_str()))
        .cloned()
        .collect();
    for place in places {
        read.extend(place.sources.iter().map(|kind| (*kind).to_owned()));
    }
    read
}

/// The kinds read while what's watched is: those watched, and what the
/// places watched are made of, as fwupd is asked for Firmware's rows.
fn reads(daemon: &Daemon) -> HashSet<String> {
    sources_of(&watched(daemon), &making(daemon))
}

/// Lets a place's reads go once nothing watches its rows, so a shut
/// launcher keeps none, and the next watch starts afresh. A place a
/// watch beginning was read for is kept until that watch is held
/// (`arriving`), and let go as any other once it ends; one whose watch
/// is lost before it's said held, its connection hung up on as it was
/// answered, is kept until a watch of it next is held.
fn let_go(daemon: &mut Daemon) {
    let held = daemon.held.len();
    for place in PLACES {
        if makes(daemon, place) || daemon.arriving.contains(place.name) {
            continue;
        }
        if place == HEAT {
            daemon.heat.forget();
        } else if place == POWER {
            daemon.power.forget();
        } else if place == DISK {
            daemon.disk.forget();
        } else if place == FIRMWARE {
            // How an act ended is said until the launcher shuts, as
            // Firmware kept it; one still going is kept, and so is an
            // install stopped waiting for that fwupd goes on with, or
            // hasn't been asked of since (`firmware_said`).
            // Firmware's alone to let go: done for Machine's rows too,
            // as it was, an act's end went while Firmware was watched
            // whenever Machine wasn't.
            daemon.acting.let_go();
        }
        daemon.kept.remove(place.name);
        daemon.held.retain(|key, _| !place.holds(key));
    }
    if !telemetry_asked(daemon) {
        daemon.telemetry.dropped();
    }
    if daemon.held.len() != held {
        hand_over(daemon);
    }
}

/// Hands every record held, and how the sources stand, to what serves
/// them, which tells each watch what moved of what it wants.
fn hand_over(daemon: &Daemon) {
    let records = daemon.held.values().cloned().collect();
    daemon.served.change(records, sources(daemon));
}

/// Whether the processor's telemetry is asked: while Heat's rows are
/// watched, for its temperatures, or `telemetry` is, for what held the
/// processor back and kept it from resting.
fn telemetry_asked(daemon: &Daemon) -> bool {
    makes(daemon, HEAT) || watched(daemon).contains("telemetry")
}

/// The records of one kind held.
fn held_of(held: &BTreeMap<String, Value>, kind: &str) -> Vec<Value> {
    held.iter()
        .filter(|(key, _)| kind_of(key) == Some(kind))
        .map(|(_, record)| record.clone())
        .collect()
}

/// A place's rows and headline as they read now, from what's held.
fn ready(daemon: &mut Daemon, place: Place) -> rows::Ready {
    let asked = telemetry_asked(daemon);
    let Daemon {
        held,
        heat,
        power,
        disk,
        acting,
        words,
        telemetry,
        read_at,
        ..
    } = daemon;
    let Some(words) = words.as_ref() else {
        return rows::Ready::default();
    };
    if place == POWER {
        return power.read(&held_of(held, "supply"), clock_ms(), words);
    }
    if place == FIRMWARE {
        return firmware_rows::read(&held_of(held, "firmware"), acting, words);
    }
    if place == DISK {
        let read = read_at.get("disk").copied();
        return disk.read(&held_of(held, "disk"), read, words);
    }
    if place == MACHINE {
        let using = held_of(held, "using");
        let fresh = read_at
            .get("using")
            .is_some_and(|at| at.elapsed() < USING_FRESH);
        let memory = held.get("memory:main");
        let boot = held_of(held, "boot").into_iter().next();
        let said = machine_rows::Held {
            processor: held.get("processor:0"),
            memory,
            boot: boot.as_ref(),
            using: fresh.then_some(using.as_slice()),
            telemetry: asked.then_some(&*telemetry),
        };
        return machine_rows::read(said, clock_ms(), words);
    }
    let (sensors, zones, cooling) = (
        held_of(held, "sensor"),
        held_of(held, "zone"),
        held_of(held, "cooling"),
    );
    let processor = held_of(held, "processor").into_iter().next();
    let temperatures = telemetry.temperatures();
    let said = heat_rows::Held {
        sensors: &sensors,
        zones: &zones,
        cooling: &cooling,
        processor: processor.as_ref(),
        telemetry: &temperatures,
    };
    heat.read(said, clock_ms(), words)
}

/// Makes a place's rows and headline again from what's held, keeps them,
/// and says those that changed and the keys of those gone.
fn made(daemon: &mut Daemon, place: Place) -> (Vec<Value>, Vec<String>) {
    let mut ready = ready(daemon, place);
    let head = ready
        .head
        .map(|head| json!({"key": place.head(), "kind": "head", "head": head}));
    let mut beside: Vec<Value> = head.into_iter().collect();
    beside.extend(ready.rows.iter_mut().filter_map(drawn_apart));
    let moved = daemon
        .kept
        .entry(place.name)
        .or_default()
        .take(ready.rows, beside);
    for key in &moved.gone {
        daemon.held.remove(key);
    }
    for record in &moved.changed {
        if let Some(key) = record["key"].as_str() {
            daemon.held.insert(key.to_owned(), record.clone());
        }
    }
    (moved.changed, moved.gone)
}

/// A row's drawer as a record of its own, `drawer:<place>:<id>`, the row
/// left naming it by that key (ReadyRows.js's drawerServed), so a read
/// that moves only a drawer's counts changes no row and is told only to
/// a watch naming the drawer (`APART`); none where the row has no drawer.
fn drawn_apart(row: &mut Value) -> Option<Value> {
    let id = row["key"].as_str()?.strip_prefix("row:")?;
    let key = format!("{APART}:{id}");
    let fields = row.as_object_mut()?;
    if !fields.get("drawer").is_some_and(Value::is_object) {
        return None;
    }
    let drawer = fields.insert("drawer".to_owned(), json!(key))?;
    Some(json!({"key": key, "kind": APART, "drawer": drawer}))
}

/// Asks the processor's telemetry at `path` while it's asked
/// (`telemetry_asked`), and nothing otherwise, since the reader reads the
/// processor's counters only while asked; asked again a second after it
/// goes, or later where it was never reached, unless a watch begins or
/// ends meanwhile, so a reader that came since is heard as it's next
/// shown rather than half a minute on. Each second it tells is
/// read as `telemetry`, so its standing is told as it changes and
/// Machine's rows are made again where they're watched.
fn telemetry_loop(shared: &Shared, path: &std::path::Path) {
    let kinds = HashSet::from(["telemetry".to_owned()]);
    loop {
        {
            let mut daemon = lock(&shared.daemon);
            while !telemetry_asked(&daemon) {
                daemon = shared
                    .woken
                    .wait(daemon)
                    .unwrap_or_else(std::sync::PoisonError::into_inner);
            }
        }
        let stop = AtomicBool::new(false);
        let reached = telemetry::watch(path, &stop, |said| {
            {
                let mut daemon = lock(&shared.daemon);
                // Once nothing asks, what it said was let go, and its
                // last word, the connection ending, is no refusal.
                if !telemetry_asked(&daemon) {
                    stop.store(true, Ordering::Relaxed);
                    return;
                }
                daemon.telemetry.heard(said);
            }
            read(shared, &kinds, &[]);
        });
        let again = if reached { EVERY } else { TELEMETRY_AGAIN };
        drop(
            shared
                .woken
                .wait_timeout(lock(&shared.daemon), again)
                .unwrap_or_else(std::sync::PoisonError::into_inner),
        );
    }
}

/// Reads these kinds now, the trees watched and those `asked` names among
/// them, keeps what changed, and tells each watch of it. A place some
/// watch holds the rows of has them made again where what they're made
/// of was read.
fn read(shared: &Shared, kinds: &HashSet<String>, asked: &[String]) {
    read_making(shared, kinds, asked, &[]);
}

/// Reads as `read` does, and makes these places' rows too, though no
/// watch holds them yet, as a watch of them is answered before it's held.
fn read_making(shared: &Shared, kinds: &HashSet<String>, asked: &[String], places: &[Place]) {
    let kinds = &sources_of(kinds, places);
    let (buses, trees) = {
        let daemon = lock(&shared.daemon);
        let mut trees = watched_trees(&daemon);
        trees.extend(asked.iter().filter_map(|key| tree::pid_of(key)));
        let buses = Buses {
            health: daemon.health.clone(),
            upower: daemon.upower.clone(),
            logind: daemon.logind.clone(),
            firmware: daemon.firmware.clone(),
            light: daemon.light.clone(),
            profile: daemon.profile.clone(),
            telemetry: daemon.telemetry.standing().name(),
        };
        (buses, trees)
    };
    // The registry's listing counts in the read's whole time, though in
    // none of its kinds', so a slow PipeWire still shows as a slow read.
    let started = Instant::now();
    if kinds.contains("camera") {
        shared.pipewire.refresh();
    }
    let (records, kinds_took) = lock(&shared.reader).read(kinds, &trees, &buses);
    let took = u64::try_from(started.elapsed().as_micros()).unwrap_or(u64::MAX);
    let mut daemon = lock(&shared.daemon);
    daemon.took.push_back(took);
    daemon.kinds_took.push_back(kinds_took);
    while daemon.took.len() > TIMES {
        daemon.took.pop_front();
        daemon.kinds_took.pop_front();
    }
    let now = Instant::now();
    for kind in kinds {
        daemon.read_at.insert(kind.clone(), now);
    }
    // A key of a kind read that it no longer says is gone, as a disk
    // taken out is, or a rank no program fills.
    let said: HashSet<String> = records
        .iter()
        .filter_map(|record| record["key"].as_str().map(str::to_owned))
        .collect();
    let gone: Vec<String> = daemon
        .held
        .keys()
        .filter(|key| kind_of(key).is_some_and(|kind| kinds.contains(kind)) && !said.contains(*key))
        .cloned()
        .collect();
    let mut gone = gone;
    for key in &gone {
        daemon.held.remove(key);
    }
    let mut changed = Vec::new();
    for record in records {
        let Some(key) = record["key"].as_str().map(str::to_owned) else {
            continue;
        };
        if daemon.held.get(&key) != Some(&record) {
            daemon.held.insert(key, record.clone());
            changed.push(record);
        }
    }
    for place in PLACES {
        let read = place
            .sources
            .iter()
            .chain(place.heard)
            .any(|kind| kinds.contains(*kind));
        let wanted = places.contains(&place) || makes(&daemon, place);
        if read && wanted && daemon.words.is_some() {
            let (remade, unmade) = made(&mut daemon, place);
            changed.extend(remade);
            gone.extend(unmade);
        }
    }
    if !changed.is_empty() || !gone.is_empty() {
        hand_over(&daemon);
    }
}

/// Whether any record of these kinds says its rates aren't of now.
fn unsettled(daemon: &Daemon, kinds: &HashSet<String>) -> bool {
    daemon.held.iter().any(|(key, record)| {
        kind_of(key).is_some_and(|kind| kinds.contains(kind))
            && record["since"].as_str().is_some_and(|since| since != "now")
    })
}

/// Reads what's watched while anything is, each kind once its time since
/// its last read comes round, and sleeps while nothing is watched. A
/// watch reads what it wants as it's asked, so this reads it next a
/// fifth of a second or a second after that, never at once again.
fn watch_loop(shared: &Shared) {
    loop {
        let daemon = lock(&shared.daemon);
        let mut kinds = watched(&daemon);
        kinds.retain(|kind| !HEARD.contains(&kind.as_str()) && !KEPT.contains(&kind.as_str()));
        // A place's rows are read for only where some watch holds them,
        // as rows of another place are made by another daemon.
        let places = making(&daemon);
        let kinds = sources_of(&kinds, &places);
        // Only kinds heard as they're written are watched, as the bar's
        // camera and Keep Awake always are, so nothing is due on the
        // second until a watch of another kind wakes this.
        if kinds.is_empty() {
            drop(
                shared
                    .woken
                    .wait(daemon)
                    .unwrap_or_else(std::sync::PoisonError::into_inner),
            );
            continue;
        }
        let mut due = HashSet::new();
        let mut next = EVERY;
        for kind in &kinds {
            let one = HashSet::from([kind.clone()]);
            let every = if unsettled(&daemon, &one) {
                SOON
            } else {
                EVERY
            };
            let age = daemon
                .read_at
                .get(kind)
                .map_or(Duration::MAX, Instant::elapsed);
            // A kind nearly due is read with the rest, so reads keep together.
            if age + LEEWAY >= every {
                due.insert(kind.clone());
            } else {
                next = next.min(every.saturating_sub(age));
            }
        }
        if due.is_empty() {
            drop(
                shared
                    .woken
                    .wait_timeout(daemon, next)
                    .unwrap_or_else(std::sync::PoisonError::into_inner),
            );
            continue;
        }
        // What a place's rows are made of is read together, so each read
        // makes them once.
        for place in &places {
            if place.sources.iter().any(|kind| due.contains(*kind)) {
                due.extend(place.sources.iter().map(|kind| (*kind).to_owned()));
            }
        }
        drop(daemon);
        read(shared, &due, &[]);
    }
}

/// Waits until a kind is watched and `every` has passed since `last`, or
/// its source says it changed, and says when that was. A watch starting
/// within `every` of the last ask doesn't ask again, so a launcher opened
/// and closed doesn't ask each time; what was said then is still held.
/// A change said while nothing watches is kept for the next watch.
fn due(shared: &Shared, kind: &str, every: Duration, last: &mut Option<Instant>) {
    let mut daemon = lock(&shared.daemon);
    loop {
        let watching = reads(&daemon).contains(kind);
        let hurried = watching && daemon.hurried.remove(kind);
        if watching && (hurried || last.is_none_or(|at| at.elapsed() >= every)) {
            break;
        }
        let wait = if watching {
            every.saturating_sub(last.map_or(Duration::ZERO, |at| at.elapsed()))
        } else {
            Duration::from_secs(3600)
        };
        daemon = shared
            .woken
            .wait_timeout(daemon, wait)
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .0;
    }
    *last = Some(Instant::now());
}

/// As `due`, but false as soon as nothing watches `kind`, rather than
/// waiting for a watch, so a loop listening for its source's signals can
/// stop listening with the last watch. The next watch reads at once.
fn due_while_watched(
    shared: &Shared,
    kind: &str,
    every: Duration,
    last: &mut Option<Instant>,
) -> bool {
    let mut daemon = lock(&shared.daemon);
    loop {
        if !reads(&daemon).contains(kind) {
            *last = None;
            return false;
        }
        if daemon.hurried.remove(kind) || last.is_none_or(|at| at.elapsed() >= every) {
            break;
        }
        let wait = every.saturating_sub(last.map_or(Duration::ZERO, |at| at.elapsed()));
        daemon = shared
            .woken
            .wait_timeout(daemon, wait)
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .0;
    }
    *last = Some(Instant::now());
    true
}

/// A proxy to one interface of a bus service that keeps none of its
/// properties, since each is asked afresh on every read: one that kept
/// them would ask for all of them and add a match rule each time it's
/// made.
fn proxy<'a>(
    connection: &zbus::blocking::Connection,
    service: &'a str,
    path: impl TryInto<zbus::zvariant::ObjectPath<'a>, Error: Into<zbus::Error>>,
    interface: &'a str,
) -> zbus::Result<zbus::blocking::Proxy<'a>> {
    zbus::blocking::proxy::Builder::new(connection)
        .destination(service)?
        .path(path)?
        .interface(interface)?
        .cache_properties(zbus::proxy::CacheProperties::No)
        .build()
}

/// A connection to the system bus whose calls give up after `BUS_WAIT`,
/// so a service that hangs can't hold its loop.
fn system_bus() -> zbus::Result<zbus::blocking::Connection> {
    zbus::blocking::connection::Builder::system()
        .and_then(|builder| builder.method_timeout(BUS_WAIT).build())
}

/// Reads the light sensors each second while they're watched, on a
/// thread of their own: a sensor's raw count takes about a tenth of a
/// second to read, and read with the rest it would hold every other kind
/// back, a step's first answer among them. What it reads is told at once.
/// With the last watch its readings are let go, so the next watch's first
/// answer says the sensor unread rather than an old count as now.
fn light_loop(shared: &Shared, root: &Root) {
    let mut last = None;
    let kinds = HashSet::from(["light".to_owned()]);
    loop {
        if !due_while_watched(shared, "light", EVERY, &mut last) {
            unheard(&mut lock(&shared.daemon));
            due(shared, "light", EVERY, &mut last);
        }
        let said = light::sensors(root);
        lock(&shared.daemon).light = said;
        read(shared, &kinds, &[]);
    }
}

/// Hears the files of these kinds in these folders as they're written
/// while the kinds are watched, and tells what changed at once: the
/// backlight program's, the cameras' holders', and the keyboards'
/// watchers'. They're read at no
/// other time but a watch's first answer and a get. They're read once more
/// as the watch on them begins, so one written since the first answer is
/// said all the same. With the last watch the files are let be, so an
/// idle machine is woken by none of their writes.
fn heard_loop(shared: &Shared, kinds: &[&str], folders: &[PathBuf], ours: impl Fn(&str) -> bool) {
    heard_until(shared, kinds, folders, ours, |_| None);
}

/// As `heard_loop`, and read again too when `due` says, as a watcher's
/// status is when its heartbeat is late, though nothing was written.
fn heard_until(
    shared: &Shared,
    kinds: &[&str],
    folders: &[PathBuf],
    ours: impl Fn(&str) -> bool,
    due: impl Fn(&Shared) -> Option<Instant>,
) {
    let kinds: HashSet<String> = kinds.iter().map(|kind| (*kind).to_owned()).collect();
    let watching = |daemon: &Daemon| watched(daemon).iter().any(|kind| kinds.contains(kind));
    loop {
        {
            let mut daemon = lock(&shared.daemon);
            while !watching(&daemon) {
                daemon = shared
                    .woken
                    .wait(daemon)
                    .unwrap_or_else(std::sync::PoisonError::into_inner);
            }
        }
        let Some(mut written) = Written::on(folders.iter().cloned()) else {
            // With no watch the kernel will give, they're read on the
            // second instead, as every other kind is.
            while watching(&lock(&shared.daemon)) {
                read(shared, &kinds, &[]);
                std::thread::sleep(EVERY);
            }
            continue;
        };
        read(shared, &kinds, &[]);
        while watching(&lock(&shared.daemon)) {
            // A folder not there yet is looked for each second; with all
            // of them watched, only to see whether the watch has ended,
            // which can wait, since a file heard while nothing watches
            // tells nobody.
            let resting = if written.looking() { EVERY } else { RESTING };
            let wait = due(shared).map_or(resting, |at| {
                resting.min(at.saturating_duration_since(Instant::now()))
            });
            let heard = written.wait(wait);
            let late = due(shared).is_some_and(|at| at <= Instant::now());
            if late || heard.iter().any(|name| name.is_empty() || ours(name)) {
                read(shared, &kinds, &[]);
            }
        }
    }
}

/// Hears the kernel say a link or an address came, changed or went while
/// `link` is watched, and tells what changed at once: the links are
/// dumped as the watch begins and again only as the kernel speaks, a
/// burst of its messages read once, so nothing polls. Within a minute of
/// the last watch ending the socket is let go, so an idle machine hears
/// none of it.
fn links_loop(shared: &Shared) {
    let kinds = HashSet::from(["link".to_owned()]);
    let watching = |daemon: &Daemon| watched(daemon).contains("link");
    loop {
        {
            let mut daemon = lock(&shared.daemon);
            while !watching(&daemon) {
                daemon = shared
                    .woken
                    .wait(daemon)
                    .unwrap_or_else(std::sync::PoisonError::into_inner);
            }
        }
        let Some(mut heard) = links::Heard::on() else {
            // With no socket the kernel will give, they're read on the
            // second instead, as every other kind is.
            while watching(&lock(&shared.daemon)) {
                read(shared, &kinds, &[]);
                std::thread::sleep(EVERY);
            }
            continue;
        };
        read(shared, &kinds, &[]);
        while watching(&lock(&shared.daemon)) {
            // Only whether the watch has ended waits on the clock, which
            // can, since a change heard while nothing watches tells nobody.
            if heard.wait(RESTING) {
                read(shared, &kinds, &[]);
            }
        }
    }
}

/// Reads these of the kinds heard by a thread of their own, those of them
/// watched, and tells what changed; unwatched, they're read afresh by the
/// next watch's first answer.
fn heard(shared: &Shared, kinds: &[&str]) {
    let watching = watched(&lock(&shared.daemon));
    let kinds: HashSet<String> = kinds
        .iter()
        .map(|kind| (*kind).to_owned())
        .filter(|kind| watching.contains(kind))
        .collect();
    if !kinds.is_empty() {
        read(shared, &kinds, &[]);
    }
}

/// Hears Keep Awake's files come and go in the runtime folder, and the
/// machine's chosen profile written, from the daemon's start, and tells
/// what changed at once. The shell watches both while the launcher's
/// shut, so they're never read on a clock: only a write wakes it, and a
/// folder not there, or taken away as systemd does a service's runtime
/// folder, is looked for again every few seconds.
fn kept_loop(shared: &Shared, root: &Root) {
    let runtime = lock(&shared.reader).runtime.clone();
    let runtime = runtime.map(|folder| root.path(&folder));
    let folders = runtime.into_iter().chain([root.path(kept::CHOSEN)]);
    let Some(mut written) = Written::on(folders) else {
        // With no watch the kernel will give, they're read by each watch's
        // first answer and each get alone.
        return;
    };
    // A file written after a watch was answered but before the kernel's
    // watch began would be heard by neither, so what's there is read once
    // now, telling only the kinds watched: a test that keeps itself awake
    // just after watching waited the whole of its patience for it.
    heard(shared, &KEPT);
    loop {
        let names = written.wait(KEPT_LOOKS_AGAIN);
        let locks = names
            .iter()
            .any(|name| name.is_empty() || kept::names_a_lock(name));
        let choice = names
            .iter()
            .any(|name| name.is_empty() || kept::names_the_choice(name));
        match (locks, choice) {
            (true, true) => heard(shared, &KEPT),
            (true, false) => heard(shared, &["kept"]),
            (false, true) => heard(shared, &["profile"]),
            (false, false) => {}
        }
    }
}

const PROFILES: &str = "org.freedesktop.UPower.PowerProfiles";
const PROFILES_PATH: &str = "/org/freedesktop/UPower/PowerProfiles";

/// Hears power-profiles-daemon from the daemon's start, as long as it
/// runs: what it's on, offers and is held to, asked again each time it
/// says one changed or it starts again, and told at once. It waits on the
/// bus alone, so it wakes for nothing else.
fn profile_loop(shared: &Shared) {
    loop {
        if let Ok(connection) = system_bus() {
            profiles_heard(&connection, shared);
        }
        std::thread::sleep(SLEEPS_AGAIN);
    }
}

/// Asks power-profiles-daemon what it's on now and each time it says
/// something changed, or a new one takes its name, until the connection
/// ends.
fn profiles_heard(connection: &zbus::blocking::Connection, shared: &Shared) {
    let Ok(daemon) = proxy(connection, PROFILES, PROFILES_PATH, PROFILES) else {
        return;
    };
    let Ok(properties) = zbus::blocking::fdo::PropertiesProxy::builder(connection)
        .destination(PROFILES)
        .and_then(|builder| builder.path(PROFILES_PATH))
        .and_then(zbus::blocking::proxy::Builder::build)
    else {
        return;
    };
    let (Ok(changes), Ok(owners)) = (
        properties.receive_properties_changed(),
        daemon.receive_owner_changed(),
    ) else {
        return;
    };
    let ask = || {
        let said = power_profiles(&daemon);
        lock(&shared.daemon).profile = said;
        heard(shared, &["profile"]);
    };
    ask();
    std::thread::scope(|scope| {
        scope.spawn(|| owners.for_each(|_| ask()));
        changes.for_each(|_| ask());
    });
}

/// What power-profiles-daemon says: the profile it's on, those it
/// offers, each hold a program has on one, with why, and why the
/// performance profile's slowed, if it is; null while it doesn't answer.
fn power_profiles(daemon: &zbus::blocking::Proxy<'_>) -> Value {
    type Dicts = Vec<HashMap<String, zbus::zvariant::OwnedValue>>;
    let Ok(active) = daemon.get_property::<String>("ActiveProfile") else {
        return Value::Null;
    };
    let field = |dict: &HashMap<String, zbus::zvariant::OwnedValue>, name: &str| {
        dict.get(name).map_or(Value::Null, |value| plain(value))
    };
    let profiles = daemon.get_property::<Dicts>("Profiles").ok().map(|all| {
        all.iter()
            .map(|profile| field(profile, "Profile"))
            .collect::<Vec<_>>()
    });
    let holds = daemon
        .get_property::<Dicts>("ActiveProfileHolds")
        .ok()
        .map(|all| {
            all.iter()
                .map(|hold| {
                    json!({
                        "profile": field(hold, "Profile"),
                        "app": field(hold, "ApplicationId"),
                        "why": field(hold, "Reason"),
                    })
                })
                .collect::<Vec<_>>()
        });
    // Empty while it isn't slowed.
    let degraded = daemon
        .get_property::<String>("PerformanceDegraded")
        .ok()
        .filter(|why| !why.is_empty());
    json!({"active": active, "profiles": profiles, "holds": holds, "degraded": degraded})
}

/// Lets go of what each light sensor last heard, keeping the sensor and
/// its scale, which don't change.
fn unheard(daemon: &mut Daemon) {
    let forget = |record: &mut Value| {
        record["raw"] = Value::Null;
        record["lux"] = Value::Null;
    };
    daemon.light.iter_mut().for_each(forget);
    daemon
        .held
        .iter_mut()
        .filter(|(key, _)| kind_of(key) == Some("light"))
        .for_each(|(_, record)| forget(record));
}

/// Asks `UPower` what it works out of each supply every few seconds while
/// supplies are watched: its state, and the battery's time to empty or
/// full and the rate it's changing at, by the supply's name.
fn upower_loop(shared: &Shared) {
    let mut bus: Option<zbus::blocking::Connection> = None;
    let mut last = None;
    loop {
        due(shared, "supply", UPOWER_EVERY, &mut last);
        if bus.is_none() {
            bus = system_bus().ok();
        }
        let said = bus.as_ref().map(upower).unwrap_or_default();
        let mut daemon = lock(&shared.daemon);
        daemon.upower = said;
    }
}

/// Asks logind every two seconds while `awake` is watched whether the
/// session is idle and what holds sleep off, with when the last sleep
/// began and ended as its signal said.
fn logind_loop(shared: &Shared) {
    let mut bus: Option<zbus::blocking::Connection> = None;
    let mut last = None;
    loop {
        due(shared, "awake", LOGIND_EVERY, &mut last);
        if bus.is_none() {
            bus = system_bus().ok();
        }
        let slept = lock(&lock(&shared.daemon).slept).clone();
        let said = bus
            .as_ref()
            .map_or(Value::Null, |connection| logind(connection, &slept));
        lock(&shared.daemon).logind = said;
    }
}

fn login1(connection: &zbus::blocking::Connection) -> zbus::Result<zbus::blocking::Proxy<'_>> {
    proxy(
        connection,
        "org.freedesktop.login1",
        "/org/freedesktop/login1",
        "org.freedesktop.login1.Manager",
    )
}

/// How long the sleep listener waits to try the bus again after it
/// couldn't reach it, or its connection ended.
const SLEEPS_AGAIN: Duration = Duration::from_secs(60);

/// Listens for logind's `PrepareForSleep` from the daemon's start, as long
/// as it runs, so the last sleep is known however soon after a wake it's
/// asked (Keep Awake's Last Slept): a sleep happens while nothing watches.
fn sleeps_loop(slept: &Mutex<Value>) {
    loop {
        if let Ok(connection) = system_bus() {
            sleeps(&connection, slept);
        }
        std::thread::sleep(SLEEPS_AGAIN);
    }
}

/// Keeps when each sleep began and ended, as logind's `PrepareForSleep`
/// says: true as it begins, false once it's woken. It waits on the bus
/// alone, so it wakes for nothing else.
fn sleeps(connection: &zbus::blocking::Connection, slept: &Mutex<Value>) {
    let Ok(manager) = login1(connection) else {
        return;
    };
    let Ok(signals) = manager.receive_signal("PrepareForSleep") else {
        return;
    };
    for signal in signals {
        let Ok(beginning) = signal.body().deserialize::<bool>() else {
            continue;
        };
        let mut slept = lock(slept);
        if beginning {
            *slept = json!({"began_at_ms": now_ms(), "ended_at_ms": null});
        } else {
            slept["ended_at_ms"] = json!(now_ms());
        }
    }
}

/// What logind says of idling and sleep: whether the session's idle and
/// since when, whether it's about to sleep, what's held off, and every
/// inhibitor, with the last sleep this daemon saw.
fn logind(connection: &zbus::blocking::Connection, slept: &Value) -> Value {
    let Ok(manager) = login1(connection) else {
        return Value::Null;
    };
    let inhibitors = manager
        .call::<_, _, Vec<(String, String, String, String, u32, u32)>>("ListInhibitors", &())
        .map(|all| {
            all.into_iter()
                .map(|(what, who, why, mode, uid, pid)| {
                    json!({
                        "what": what.split(':').collect::<Vec<_>>(),
                        "who": who, "why": why, "mode": mode, "uid": uid, "pid": pid,
                    })
                })
                .collect::<Vec<_>>()
        })
        .ok();
    let idle_since_ms = manager
        .get_property::<u64>("IdleSinceHint")
        .ok()
        .filter(|us| *us > 0)
        .map(|us| us / 1000);
    let listed = |property: &str| {
        manager.get_property::<String>(property).ok().map(|what| {
            what.split(':')
                .filter(|w| !w.is_empty())
                .map(str::to_owned)
                .collect::<Vec<_>>()
        })
    };
    json!({
        "idle": manager.get_property::<bool>("IdleHint").ok(),
        "idle_since_ms": idle_since_ms,
        "preparing": manager.get_property::<bool>("PreparingForSleep").ok(),
        // Read each time, since the machine's idle sleep reloads logind
        // with other settings on battery.
        "idle_action": manager.get_property::<String>("IdleAction").ok(),
        "idle_action_ms": manager.get_property::<u64>("IdleActionUSec").ok().map(|us| us / 1000),
        "blocked": listed("BlockInhibited"),
        "delayed": listed("DelayInhibited"),
        "inhibitors": inhibitors,
        "last_sleep": slept,
    })
}

/// Asks fwupd once a minute while firmware is watched, and at once when
/// it says something changed, what it knows of each device and what it
/// offers each. Its connection is closed with the last watch, which ends
/// the thread listening for its signals.
fn firmware_loop(shared: &Arc<Shared>) {
    let mut bus: Option<zbus::blocking::Connection> = None;
    let mut last = None;
    let mut answers = Answers::default();
    loop {
        if !due_while_watched(shared, "firmware", FIRMWARE_EVERY, &mut last) {
            if let Some(connection) = bus.take() {
                let _ = connection.close();
            }
            due(shared, "firmware", FIRMWARE_EVERY, &mut last);
        }
        if bus.is_none() {
            bus = system_bus().ok();
            if let Some(connection) = bus.clone() {
                let shared = Arc::clone(shared);
                std::thread::spawn(move || changes(&connection, &shared));
            }
        }
        firmware_asked(shared, || bus.as_ref().map(|bus| fwupd(bus, &mut answers)));
    }
}

/// What fwupd said to one ask: the records its answers make, and
/// whether it `listed` its devices. An ask it failed to list them for
/// makes the host's record alone, which is some answer and not an
/// empty one, yet speaks of no device.
struct Said {
    records: Vec<Value>,
    listed: bool,
}

/// Asks fwupd by `ask` and keeps what it said, noting first which
/// installs stood stopped and unread: the answer speaks of those, and
/// of none stopped while the ask went. The three are one step so no
/// caller asks first and notes after, by which an install stopped
/// mid-ask is read by an answer from before it (a council, 2026-12-11).
fn firmware_asked(shared: &Shared, ask: impl FnOnce() -> Option<Said>) {
    let stopped = lock(&shared.daemon).acting.unread.clone();
    let said = ask().filter(|said| !said.records.is_empty());
    firmware_said(&mut lock(&shared.daemon), said, &stopped);
}

/// Keeps what fwupd `said` to an ask begun with these installs
/// `stopped` and unread, which an answer that listed its devices
/// speaks of now (`Acting::read`). An fwupd that can't be reached
/// answers a bare host, so the shell is told Firmware has nothing
/// rather than left waiting. That speaks of no install, and nor does
/// an answer fwupd listed no devices for: none is judged by either,
/// where one failed ask let go of an install fwupd went on with.
fn firmware_said(daemon: &mut Daemon, said: Option<Said>, stopped: &BTreeMap<String, u64>) {
    let unreached = || Said {
        records: vec![firmware::host(None, &[], None, None)],
        listed: false,
    };
    let said = said.unwrap_or_else(unreached);
    if said.listed {
        daemon.acting.read(stopped, &said.records);
    }
    daemon.firmware = said.records;
}

fn fwupd_proxy(connection: &zbus::blocking::Connection) -> zbus::Result<zbus::blocking::Proxy<'_>> {
    proxy(
        connection,
        "org.freedesktop.fwupd",
        "/",
        "org.freedesktop.fwupd",
    )
}

/// Says firmware changed each time fwupd says anything, until its
/// connection closes, waiting on the bus alone: `Changed` as its metadata does, and `DeviceAdded`,
/// `DeviceRemoved` and `DeviceChanged` as a device comes, goes, takes an
/// update or gains a problem, as one needing the charger does when it's
/// unplugged.
fn changes(connection: &zbus::blocking::Connection, shared: &Arc<Shared>) {
    let Ok(proxy) = fwupd_proxy(connection) else {
        return;
    };
    let Ok(signals) = proxy.receive_all_signals() else {
        return;
    };
    for _ in signals {
        lock(&shared.daemon).hurried.insert("firmware".to_owned());
        shared.woken.notify_all();
    }
}

/// One of fwupd's answers on the bus, a dictionary.
type Dict = HashMap<String, zbus::zvariant::OwnedValue>;

/// One of fwupd's answers as plain JSON.
fn as_json(dict: &Dict) -> Value {
    Value::Object(dict.iter().map(|(k, v)| (k.clone(), plain(v))).collect())
}

/// The problem bits fwupd has named that the daemon's table doesn't
/// know, kept so the journal says each once and not at every ask.
static UNKNOWN_SAID: AtomicU64 = AtomicU64::new(0);

/// What fwupd offers each device that takes updates, by its id, asked
/// one by one; `told` is whether fwupd took that its asker shows a
/// held device, without which what it answers of a hidden one is no
/// answer (`firmware::answers::offered`). A problem the daemon's table doesn't
/// know is said in the journal on the way, once, and so is an ask
/// that went unanswered, once an error's name (`answers`).
fn offered_by(
    proxy: &zbus::blocking::Proxy<'_>,
    devices: &[Value],
    told: bool,
    answers: &mut Answers,
) -> BTreeMap<String, firmware::Offered> {
    let mut offered = BTreeMap::new();
    for device in devices {
        let Some(id) = device["DeviceId"].as_str() else {
            continue;
        };
        for bit in firmware::unknown_first(device["Problems"].as_u64(), &UNKNOWN_SAID) {
            eprintln!(
                "<4>fwupd names a problem this daemon's table doesn't know, bit {bit}, of \
                 device {id:?}: said as problem-{bit} where its device is listed, and a \
                 hidden device fwupd knows no firmware for is left off the list for it; \
                 PROBLEMS in firmware.rs wants the bit's name from this fwupd's \
                 FwupdDeviceProblem"
            );
        }
        let flags = device["Flags"].as_u64();
        // fwupd offers only a device that takes updates anything.
        if !firmware::takes_updates(flags) {
            continue;
        }
        let heard = match proxy.call::<_, _, Vec<Dict>>("GetUpgrades", &(id,)) {
            Ok(releases) => Ok(releases.first().map(as_json)),
            Err(zbus::Error::MethodError(name, why, _)) => {
                let why = why.unwrap_or_else(|| name.to_string());
                Err((Some(name.to_string()), why))
            }
            Err(why) => Err((None, why.to_string())),
        };
        if let Some(line) = answers.unanswered_first(id, &heard) {
            eprintln!("<4>{line}");
        }
        let said = firmware::answers::offered(told, flags, heard);
        offered.insert(id.to_owned(), said);
    }
    offered
}

/// Every record fwupd's answers make, the host's first, a device whose
/// ask went unanswered carrying its last real answer (`answers`); and
/// whether fwupd listed its devices, without which the records speak
/// of none.
fn fwupd(connection: &zbus::blocking::Connection, answers: &mut Answers) -> Said {
    type Dicts = Vec<Dict>;
    let unlisted = |records| Said {
        records,
        listed: false,
    };
    let Ok(proxy) = fwupd_proxy(connection) else {
        return unlisted(vec![]);
    };
    let text = |property: &str| proxy.get_property::<String>(property).ok();
    // What the level is made of; an fwupd that can't say has none, and
    // the journal says why.
    let attributes: Vec<Value> = match proxy.call::<_, _, Dicts>("GetHostSecurityAttrs", &()) {
        Ok(all) => all.iter().map(as_json).collect(),
        Err(why) => {
            eprintln!("<4>fwupd couldn't say its security attributes: {why}");
            vec![]
        }
    };
    let mut records = vec![firmware::host(
        text("HostSecurityId").as_deref(),
        &attributes,
        text("HostProduct").as_deref(),
        text("DaemonVersion").as_deref(),
    )];
    // Said on each ask, since fwupd keeps it by the connection's name and
    // forgets it when fwupd starts again. One that won't take it answers
    // that a device it holds back has nothing, which is then no answer,
    // and the journal says so.
    let told = proxy.call::<_, _, ()>("SetFeatureFlags", &(firmware::SHOWS_PROBLEMS,));
    if let Err(why) = &told {
        eprintln!("<4>fwupd wasn't told a held update is shown, so none is known of one: {why}");
    }
    // An fwupd that won't list its devices speaks of none: the host's
    // record goes back alone and unlisted, so no install is judged by
    // it. No answer kept is forgotten by it either: `carry` isn't
    // reached, which over the host alone would forget every device's.
    // It left no word in the journal, where each call beside it says
    // why it failed (a council, 2026-12-11); its words are another
    // program's, so they are said escaped and can break no line.
    let devices = match proxy.call::<_, _, Dicts>("GetDevices", &()) {
        Ok(devices) => devices,
        Err(why) => {
            let why = why.to_string();
            let why = why.escape_debug();
            eprintln!("<4>fwupd didn't list its devices, so Firmware lists none: {why}");
            return unlisted(records);
        }
    };
    let devices: Vec<Value> = devices.iter().map(as_json).collect();
    let offered = offered_by(&proxy, &devices, told.is_ok(), answers);
    // fwupd answers an empty history with an error of its own, which is
    // no history. Any other is a history unread: read as none in silence,
    // an update waiting for the restart went from the list with no word
    // why (a council, 2026-12-11), so the journal says it.
    let history = match proxy.call::<_, _, Dicts>("GetHistory", &()) {
        Ok(entries) => entries.iter().map(as_json).collect::<Vec<_>>(),
        Err(zbus::Error::MethodError(name, _, _)) if firmware::is_no_history(name.as_str()) => {
            Vec::new()
        }
        Err(why) => {
            eprintln!("<4>fwupd's history wasn't read, so no update waiting is known: {why}");
            Vec::new()
        }
    };
    records.extend(firmware::records(
        &devices,
        &offered,
        &firmware::history(&history),
    ));
    answers.carry(&mut records);
    Said {
        records,
        listed: true,
    }
}

/// What `UPower` says of each device it keeps, by its supply's name.
fn upower(connection: &zbus::blocking::Connection) -> BTreeMap<String, Value> {
    let service = "org.freedesktop.UPower";
    let Ok(manager) = proxy(
        connection,
        service,
        "/org/freedesktop/UPower",
        "org.freedesktop.UPower",
    ) else {
        return BTreeMap::new();
    };
    let Ok(paths) =
        manager.call::<_, _, Vec<zbus::zvariant::OwnedObjectPath>>("EnumerateDevices", &())
    else {
        return BTreeMap::new();
    };
    let mut said = BTreeMap::new();
    for path in paths {
        let Ok(device) = proxy(
            connection,
            service,
            path.as_str().to_owned(),
            "org.freedesktop.UPower.Device",
        ) else {
            continue;
        };
        let Ok(name) = device.get_property::<String>("NativePath") else {
            continue;
        };
        let seconds = |property: &str| device.get_property::<i64>(property).ok().filter(|s| *s > 0);
        // UPower's states, as its Device interface numbers them.
        let state = device.get_property::<u32>("State").ok().map(|s| match s {
            1 => "charging",
            2 => "discharging",
            3 => "empty",
            4 => "full",
            5 => "pending charge",
            6 => "pending discharge",
            _ => "unknown",
        });
        let warning = device
            .get_property::<u32>("WarningLevel")
            .ok()
            .map(|w| match w {
                2 => "discharging",
                3 => "low",
                4 => "critical",
                5 => "action",
                _ => "none",
            });
        said.insert(
            name.rsplit('/').next().unwrap_or(&name).to_owned(),
            json!({
                "state": state,
                "warning": warning,
                "time_to_empty_s": seconds("TimeToEmpty"),
                "time_to_full_s": seconds("TimeToFull"),
                "rate_w": device.get_property::<f64>("EnergyRate").ok().map(|w| rounded(w, 3)),
            }),
        );
    }
    said
}

/// Asks `UDisks` for each disk's health once a minute while disks are
/// watched, and when they start to be if it last asked a minute or more
/// ago, so a launcher opened and closed doesn't ask each time.
fn health_loop(shared: &Shared) {
    let mut bus: Option<zbus::blocking::Connection> = None;
    let mut last: Option<Instant> = None;
    loop {
        due(shared, "disk", HEALTH_EVERY, &mut last);
        let names = disk::disks(&lock(&shared.reader).root);
        if bus.is_none() {
            match system_bus() {
                Ok(connection) => bus = Some(connection),
                Err(why) => {
                    let mut daemon = lock(&shared.daemon);
                    let reason = format!("the system bus isn't there: {why}");
                    daemon.udisks = json!({"state": "refused", "reason": reason});
                    hand_over(&daemon);
                    continue;
                }
            }
        }
        let Some(connection) = bus.as_ref() else {
            continue;
        };
        let mut said = BTreeMap::new();
        let mut refused = None;
        for name in names {
            match smart(connection, &name) {
                Ok(health) => {
                    said.insert(name, health);
                }
                Err(why) => refused = Some(why.to_string()),
            }
        }
        // Asked again next time on a new connection, so a bus or a
        // `UDisks` that restarted is reached again.
        if refused.is_some() {
            bus = None;
        }
        let mut daemon = lock(&shared.daemon);
        daemon.health = said;
        daemon.udisks = match refused {
            Some(why) => json!({"state": "refused", "reason": why}),
            None => json!({"state": "answering"}),
        };
        hand_over(&daemon);
        shared.woken.notify_all();
    }
}

/// Whether a bus error says only that what was asked isn't there, as a
/// disk that isn't NVMe has no controller's figures, rather than that
/// `UDisks` is missing, refused or broken.
fn absent(why: &zbus::Error) -> bool {
    const ABSENT: [&str; 5] = [
        "org.freedesktop.DBus.Error.UnknownInterface",
        "org.freedesktop.DBus.Error.UnknownMethod",
        "org.freedesktop.DBus.Error.UnknownObject",
        "org.freedesktop.DBus.Error.UnknownProperty",
        "org.freedesktop.DBus.Error.InvalidArgs",
    ];
    match why {
        zbus::Error::MethodError(name, _, _) => ABSENT.contains(&name.as_str()),
        zbus::Error::FDO(fdo) => matches!(
            **fdo,
            zbus::fdo::Error::UnknownInterface(_)
                | zbus::fdo::Error::UnknownMethod(_)
                | zbus::fdo::Error::UnknownObject(_)
                | zbus::fdo::Error::UnknownProperty(_)
                | zbus::fdo::Error::InvalidArgs(_)
        ),
        _ => false,
    }
}

/// A disk's health as its controller tells `UDisks`, with no prompt: every
/// attribute of its SMART log, and its controller's own figures, or null
/// for a disk `UDisks` keeps none for, as one that isn't NVMe. Any other
/// error, `UDisks` missing or a refusal, is said as one.
fn smart(connection: &zbus::blocking::Connection, name: &str) -> zbus::Result<Value> {
    let udisks = "org.freedesktop.UDisks2";
    let block = proxy(
        connection,
        udisks,
        format!("/org/freedesktop/UDisks2/block_devices/{name}"),
        "org.freedesktop.UDisks2.Block",
    )?;
    let drive = match block.get_property::<zbus::zvariant::OwnedObjectPath>("Drive") {
        Ok(drive) => drive,
        Err(why) if absent(&why) => return Ok(Value::Null),
        Err(why) => return Err(why),
    };
    if drive.as_str() == "/" {
        return Ok(Value::Null);
    }
    let controller = proxy(
        connection,
        udisks,
        drive.as_str().to_owned(),
        "org.freedesktop.UDisks2.NVMe.Controller",
    )?;
    let mut options: HashMap<&str, zbus::zvariant::Value> = HashMap::new();
    options.insert(
        "auth.no_user_interaction",
        zbus::zvariant::Value::from(true),
    );
    let attributes = match controller.call::<_, _, HashMap<String, zbus::zvariant::OwnedValue>>(
        "SmartGetAttributes",
        &(options,),
    ) {
        Ok(attributes) => attributes,
        Err(why) if absent(&why) => return Ok(Value::Null),
        Err(why) => return Err(why),
    };
    let mut health: serde_json::Map<String, Value> = attributes
        .iter()
        .map(|(name, value)| (name.clone(), plain(value)))
        .collect();
    for (property, field) in [
        ("SmartCriticalWarning", "critical_warning"),
        ("SmartPowerOnHours", "power_on_hours"),
        ("SmartTemperature", "temperature_k"),
        ("SmartUpdated", "updated_s"),
        ("NVMeRevision", "nvme_revision"),
        ("UnallocatedCapacity", "unallocated_b"),
        ("State", "state"),
    ] {
        if let Ok(value) = controller.get_property::<zbus::zvariant::OwnedValue>(property) {
            health.insert(field.to_owned(), plain(&value));
        }
    }
    Ok(Value::Object(health))
}

/// A D-Bus value as plain JSON.
fn plain(value: &zbus::zvariant::Value) -> Value {
    use zbus::zvariant::Value as D;
    match value {
        D::U8(n) => json!(n),
        D::Bool(b) => json!(b),
        D::I16(n) => json!(n),
        D::U16(n) => json!(n),
        D::I32(n) => json!(n),
        D::U32(n) => json!(n),
        D::I64(n) => json!(n),
        D::U64(n) => json!(n),
        D::F64(n) => json!(n),
        D::Str(s) => json!(s.as_str()),
        D::ObjectPath(p) => json!(p.as_str()),
        D::Array(items) => Value::Array(items.iter().map(plain).collect()),
        D::Value(inner) => plain(inner),
        D::Dict(dict) => {
            let mut object = serde_json::Map::new();
            for (key, value) in dict.iter() {
                let key = match plain(key) {
                    Value::String(s) => s,
                    other => other.to_string(),
                };
                object.insert(key, plain(value));
            }
            Value::Object(object)
        }
        _ => Value::Null,
    }
}

/// What a get, a list or a watch beginning names, read first where it
/// isn't fresh or a key isn't held, and a place's rows made where they're
/// asked for and not yet made, so the answer holds them.
fn read_for(shared: &Shared, wanted: &Wanted<'_>) {
    // Said before the rows are made, so nothing lets them go between
    // their making and the watch being held (`let_go`).
    if wanted.watching {
        let places = asked_places(wanted.kinds, wanted.keys, wanted.places);
        let mut daemon = lock(&shared.daemon);
        daemon
            .arriving
            .extend(places.iter().map(|place| place.name));
    }
    refresh(shared, wanted.kinds, wanted.keys, wanted.places);
}

/// A watch read for is held now, begun or kept on as it was asked
/// again, so its places' rows are a watch's to keep and go once it ends.
/// Said for a watch kept on too, which begins and ends nothing, so no
/// pass over the watches would take its places' note off.
fn arrived(shared: &Shared, wanted: &Wanted<'_>) {
    let places = asked_places(wanted.kinds, wanted.keys, wanted.places);
    let mut daemon = lock(&shared.daemon);
    for place in places {
        daemon.arriving.remove(place.name);
    }
}

/// The kinds these kinds or keys are of.
fn wanted_kinds(kinds: &[String], keys: Option<&[String]>) -> HashSet<String> {
    match keys {
        Some(keys) => keys
            .iter()
            .filter_map(|key| kind_of(key))
            .map(str::to_owned)
            .collect(),
        None => kinds.iter().cloned().collect(),
    }
}

/// The places whose rows these kinds or keys ask for, of these places or
/// every place's.
fn asked_places(
    kinds: &[String],
    keys: Option<&[String]>,
    places: Option<&[String]>,
) -> Vec<Place> {
    if !wanted_kinds(kinds, keys)
        .iter()
        .any(|kind| MADE.contains(&kind.as_str()))
    {
        return Vec::new();
    }
    PLACES
        .into_iter()
        .filter(|place| match keys {
            Some(keys) => keys.iter().any(|key| place.holds(key)),
            None => places.is_none_or(|places| places.iter().any(|p| p == place.name)),
        })
        .collect()
}

/// Reads the kinds of these kinds or keys that weren't read lately, and
/// what a place's rows are made of where they're asked for and not yet
/// made.
fn refresh(shared: &Shared, kinds: &[String], keys: Option<&[String]>, places: Option<&[String]>) {
    let asked = wanted_kinds(kinds, keys);
    let mut made = asked_places(kinds, keys, places);
    let stale: HashSet<String> = {
        let daemon = lock(&shared.daemon);
        if daemon.words.is_none() {
            made.clear();
        }
        let wanted = sources_of(&asked, &made);
        // A place whose headline isn't held has never been made.
        let unmade: Vec<&str> = made
            .iter()
            .filter(|place| !daemon.held.contains_key(&place.head()))
            .flat_map(|place| place.sources.iter().copied())
            .collect();
        wanted
            .iter()
            .filter(|kind| {
                // A key not yet held is read for, as a tree first asked is.
                let unheld = keys.is_some_and(|keys| {
                    keys.iter().any(|key| {
                        kind_of(key) == Some(kind.as_str()) && !daemon.held.contains_key(key)
                    })
                });
                unheld
                    || unmade.contains(&kind.as_str())
                    || daemon
                        .read_at
                        .get(*kind)
                        .is_none_or(|at| at.elapsed() > FRESH)
            })
            .cloned()
            .collect()
    };
    // Read for rows not yet watched, they're made though no watch holds
    // them yet.
    if !stale.is_empty() {
        read_making(shared, &stale, keys.unwrap_or_default(), &made);
    }
}

fn sources(daemon: &Daemon) -> Value {
    json!({"kernel": {"state": "answering"}, "udisks": daemon.udisks})
}

/// What health says beside what every daemon's says: how long the last
/// reads took, and what each kind of each took, so a slow read says
/// what held it.
fn health(shared: &Shared) -> Value {
    let daemon = lock(&shared.daemon);
    json!({
        "took_us": daemon.took.iter().collect::<Vec<_>>(),
        "kinds_took_us": daemon.kinds_took.iter().collect::<Vec<_>>(),
    })
}

/// The answer to an act, the daemon's own ask, on a thread of its own;
/// none for an ask it doesn't know.
fn own(shared: &Shared, said: &Value) -> Option<Value> {
    let act = act_of(said)?;
    let id = said.get("id").cloned().unwrap_or(Value::Null);
    Some(if act.starts_with("firmware-") {
        firmware_act(shared, &id, act, said)
    } else {
        acted(shared, &id, act, said)
    })
}

/// Does what an act asks and says it's done, or why not; the kinds it
/// moved are read again first, so a watch hears of it before the answer.
fn acted(shared: &Shared, id: &Value, act: &str, said: &Value) -> Value {
    match act {
        "charge-limit" => {
            let name = said["supply"].as_str().unwrap_or("");
            let Some(wanted) = said["stop_pct"]
                .as_u64()
                .and_then(|n| u32::try_from(n).ok())
            else {
                return error(id, "bad-act", "a charge limit needs its stop_pct");
            };
            let set = {
                let mut reader = lock(&shared.reader);
                // Whatever came of it, the limit is read again at once.
                reader.charging.forget(name);
                supply::set_limit(&reader.root, name, wanted)
            };
            if let Err(unset) = set {
                return error(id, unset.code, &unset.message);
            }
            read(shared, &HashSet::from(["supply".to_owned()]), &[]);
            json!({"id": id, "done": true})
        }
        "brightness" => {
            let aimed = screen_acts::aimed(&lock(&shared.reader).root, said);
            let set = aimed.and_then(|(device, steps)| {
                // Naming none, it's the panel, which the backlight program
                // writes where it runs.
                let share = said["share"].as_u64().unwrap_or_default();
                if said["device"].as_str().is_none() && screen_acts::pick(share)? {
                    return Ok(());
                }
                screen_acts::brighten(&device, steps)
            });
            if let Err(unlit) = set {
                return error(id, unlit.code, &unlit.message);
            }
            read(shared, &HashSet::from(["backlight".to_owned()]), &[]);
            json!({"id": id, "done": true})
        }
        // The backlight program writes its warmth, or steers the screen
        // again, as a switch moves, which is heard as its files are.
        "night-light" | "follow-the-room" => match screen_acts::switched(act, said)
            .and_then(|(property, on)| screen_acts::switch(property, on))
        {
            Ok(()) => json!({"id": id, "done": true}),
            Err(unswitched) => error(id, unswitched.code, &unswitched.message),
        },
        "restart-unit" => match units::restart(said["unit"].as_str().unwrap_or("")) {
            Ok(()) => json!({"id": id, "done": true}),
            Err(unrestarted) => error(id, unrestarted.code, &unrestarted.message),
        },
        // The guard rewrites its status as it ends, which is heard as any
        // write of it is.
        "disk-keep" | "disk-unkeep" | "disk-clear" | "disk-thaw" => match guard::told(act, said) {
            Ok(told) => json!({"id": id, "done": true, "said": told}),
            Err(untold) => refused(id, untold.code, &untold.message, &untold.said),
        },
        _ => error(id, "unknown-act", &format!("no act {act:?} here")),
    }
}

/// How a firmware act ended, as Firmware's rows say it: done, stopped
/// waiting for after the minutes of its `patience`, or refused in the
/// words it was refused with.
fn ended_as(done: &Result<(), acts::Refused>, patience: Duration) -> firmware_rows::Ended {
    match done {
        Ok(()) => firmware_rows::Ended::Done,
        Err(refused) if refused.code == "stopped" => {
            firmware_rows::Ended::Stopped(patience.as_secs().div_ceil(60))
        }
        Err(refused) => firmware_rows::Ended::Refused(refused.message.clone()),
    }
}

/// Ends the firmware act `key` as it was `done`: how it ended is kept
/// as `Acting::end` keeps it, by whether Firmware's rows are watched
/// and what fwupd last listed, and fwupd is asked again, whatever it
/// said.
fn firmware_ended(
    shared: &Shared,
    key: String,
    done: &Result<(), acts::Refused>,
    patience: Duration,
) {
    {
        let mut daemon = lock(&shared.daemon);
        let watched = makes(&daemon, FIRMWARE);
        let how = ended_as(done, patience);
        daemon.acting.end(key, how, watched);
        daemon.hurried.insert("firmware".to_owned());
    }
    shared.woken.notify_all();
    read(shared, &HashSet::from(["firmware".to_owned()]), &[]);
}

/// Does a firmware act, on the thread daemon-serve answers it on, and
/// says how it went once it's done, waiting at most the `patience_s` it's
/// given; another asked while one goes is refused as `busy`, since fwupd
/// puts in one thing at a time. fwupd is asked again as it ends, whatever
/// it said.
fn firmware_act(shared: &Shared, id: &Value, act: &str, said: &Value) -> Value {
    let text = |name: &str| said[name].as_str().unwrap_or("").to_owned();
    let key = match act {
        "firmware-install" => format!("install:{}", text("device")),
        "firmware-fix" => format!("fix:{}", text("attribute")),
        "firmware-undo" => format!("undo:{}", text("attribute")),
        _ => "setup".to_owned(),
    };
    if !lock(&shared.daemon).acting.begin(&key) {
        return error(id, "busy", "another firmware act is going");
    }
    // Firmware's rows say it's going before anything else is said.
    let firmware = HashSet::from(["firmware".to_owned()]);
    read(shared, &firmware, &[]);
    let patience = said["patience_s"]
        .as_u64()
        .map_or(ACT_PATIENCE, Duration::from_secs);
    let text = |name: &str| said[name].as_str().unwrap_or("");
    let done = match act {
        "firmware-install" => {
            let fwupdmgr = std::env::var(acts::FWUPDMGR).unwrap_or_default();
            acts::install(&fwupdmgr, text("device"), patience)
        }
        "firmware-fix" => acts::change(text("attribute"), false, patience),
        "firmware-undo" => acts::change(text("attribute"), true, patience),
        "firmware-setup" => acts::setup(patience),
        _ => Err(acts::refused("unknown-act", format!("no act {act:?} here"))),
    };
    firmware_ended(shared, key, &done, patience);
    match done {
        Ok(()) => json!({"id": id, "done": true}),
        Err(refused) => error(id, refused.code, &refused.message),
    }
}

#[cfg(test)]
mod tests {
    use std::io::{BufRead, BufReader, Lines, Write};
    use std::os::unix::net::{UnixListener, UnixStream};

    use super::*;

    /// The daemon's threads' shared state alone, reading under `root`,
    /// with no loop reading for it.
    fn alone(root: &Root, words: Option<Words>) -> Arc<Shared> {
        started(root, words, mpsc::channel().0)
    }

    /// A connection to what serves `shared`, on a socket of its own, and
    /// its lines as they're said.
    fn connected(shared: &Shared, name: &str) -> (UnixStream, Lines<BufReader<UnixStream>>) {
        let folder = std::env::temp_dir().join(format!("machine-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&folder);
        std::fs::create_dir_all(&folder).unwrap();
        let socket = folder.join("machine.sock");
        let listener = UnixListener::bind(&socket).unwrap();
        accept(Arc::clone(&lock(&shared.daemon).served), listener);
        let stream = UnixStream::connect(&socket).unwrap();
        stream
            .set_read_timeout(Some(Duration::from_secs(10)))
            .unwrap();
        let lines = BufReader::new(stream.try_clone().unwrap()).lines();
        (stream, lines)
    }

    // A read that comes too soon after the last to measure the processor,
    // as a watch's first read and the loop it wakes do, keeps its record
    // held as it was, rather than letting it go: Processor's row went
    // for a second as a cold ask ended reading (the nested-niri check,
    // 2026-11-11).
    #[test]
    fn a_processor_read_too_soon_keeps_its_record() {
        let folder = std::env::temp_dir().join(format!("machine-soon-{}", std::process::id()));
        std::fs::create_dir_all(folder.join("proc")).unwrap();
        std::fs::write(
            folder.join("proc/stat"),
            "cpu  100 0 100 800 0 0 0 0 0 0\ncpu0 100 0 100 800 0 0 0 0 0 0\n",
        )
        .unwrap();
        let shared = alone(&Root::new(&folder), None);
        let kinds = HashSet::from(["processor".to_owned()]);
        read(&shared, &kinds, &[]);
        let first = lock(&shared.daemon).held.get("processor:0").cloned();
        read(&shared, &kinds, &[]);
        let again = lock(&shared.daemon).held.get("processor:0").cloned();
        std::fs::remove_dir_all(&folder).unwrap();
        let first = first.expect("the first read holds the processor");
        assert_eq!(first["busy_ratio"], json!(0.2), "{first}");
        assert_eq!(again, Some(first), "the second read let the record go");
    }

    // Firmware's rows say an act is going while it goes, and how it
    // ended once it has, before the act is answered: here an install on a
    // machine with no fwupdmgr, which is refused at once.
    #[test]
    fn firmwares_rows_say_an_act_going_then_how_it_ended() {
        // The launcher's own words (tests/words.json), which the words
        // check holds to words.json.
        let vocabulary: Value = serde_json::from_str(include_str!("../tests/words.json"))
            .expect("the launcher's words parse");
        let words = Words::new(&vocabulary, ",", ".");
        let root = Root::new(std::env::temp_dir());
        let shared = alone(&root, Some(words));
        lock(&shared.daemon).firmware = vec![json!({ "key": "firmware:b10",
            "kind": "firmware", "id": "b10", "name": "System Firmware",
            "version": "1.12.0", "update": { "version": "1.13.0" } })];
        let (mut stream, mut lines) = connected(&shared, "firmware");
        writeln!(
            stream,
            r#"{{"id":"f","ask":"watch","kind":["row"],"place":"firmware"}}"#
        )
        .unwrap();
        let first = lines.next().expect("the watch is answered").unwrap();
        let first: Value = serde_json::from_str(&first).unwrap();
        let records = first["records"].as_array().into_iter().flatten();
        let keys: Vec<&Value> = records.map(|record| &record["key"]).collect();
        assert!(
            keys.contains(&&json!("row:firmware:b10:install")),
            "Install is offered: {first}"
        );
        let said = json!({ "id": 1, "ask": "act", "act": "firmware-install",
            "device": "b10", "patience_s": 60 });
        writeln!(stream, "{said}").unwrap();
        let mut notes = Vec::new();
        loop {
            let line = lines.next().expect("the act is answered").unwrap();
            let line: Value = serde_json::from_str(&line).unwrap();
            if line["id"] == 1 {
                assert_eq!(line["error"]["code"], "bad-act", "{line}");
                break;
            }
            let changed = line["changed"].as_array().into_iter().flatten();
            notes.extend(
                changed
                    .filter(|record| record["key"] == "row:firmware:b10:install")
                    .map(|record| record["row"]["note"].clone()),
            );
        }
        assert_eq!(
            notes,
            [
                "installing",
                "didn't install \u{b7} no fwupdmgr on this machine"
            ],
            "going, then how it ended, before the answer"
        );
        assert!(
            lock(&shared.daemon).acting.going.is_none(),
            "nothing is going"
        );
    }

    /// Whether Firmware's Install row is held.
    fn install_held(shared: &Shared) -> bool {
        lock(&shared.daemon)
            .held
            .contains_key("row:firmware:b10:install")
    }

    // A watch is read for before it's held, and a watch of another place
    // beginning or ending between the two lets go what no watch holds:
    // the rows just made for the one arriving are kept through it, and
    // let go once its own watch has been held and has ended, asked again
    // meanwhile or not.
    #[test]
    fn rows_made_for_a_watch_arriving_are_kept_until_it_is_held_and_ends() {
        let vocabulary: Value = serde_json::from_str(include_str!("../tests/words.json"))
            .expect("the launcher's words parse");
        let root = Root::new(std::env::temp_dir());
        let shared = alone(&root, Some(Words::new(&vocabulary, ",", ".")));
        lock(&shared.daemon).firmware = vec![json!({ "key": "firmware:b10",
            "kind": "firmware", "id": "b10", "name": "System Firmware",
            "version": "1.12.0", "update": { "version": "1.13.0" } })];
        let kinds = ["row".to_owned()];
        let places = ["firmware".to_owned()];
        let arriving = Wanted {
            kinds: &kinds,
            keys: None,
            places: Some(&places),
            watching: true,
        };
        read_for(&shared, &arriving);
        assert!(install_held(&shared), "read for, its rows are made");
        // As another place's watch beginning or ending does.
        let_go(&mut lock(&shared.daemon));
        assert!(
            install_held(&shared),
            "its rows went before its watch was held"
        );
        let (mut stream, mut lines) = connected(&shared, "arriving");
        writeln!(
            stream,
            r#"{{"id":"f","ask":"watch","kind":["row"],"place":"firmware"}}"#
        )
        .unwrap();
        let first = lines.next().expect("the watch is answered").unwrap();
        assert!(
            first.contains("row:firmware:b10:install"),
            "the watch is answered with them: {first}"
        );
        let_go(&mut lock(&shared.daemon));
        assert!(install_held(&shared), "held while its watch is");
        // Asked again as it's held, as the launcher does at each new pace,
        // it's kept on: read for once more, with no watch beginning.
        writeln!(
            stream,
            r#"{{"id":"f","ask":"watch","kind":["row"],"place":"firmware"}}"#
        )
        .unwrap();
        writeln!(stream, r#"{{"id":"f","ask":"unwatch"}}"#).unwrap();
        let ended = lines
            .by_ref()
            .map(|line| line.expect("the unwatch is answered"))
            .find(|line| line.contains("unwatched"));
        assert!(ended.is_some(), "the unwatch is answered");
        let_go(&mut lock(&shared.daemon));
        assert!(
            !install_held(&shared),
            "its rows stayed once its watch had ended"
        );
        // Read for by a list, no watch follows, so nothing keeps them.
        let listing = Wanted {
            watching: false,
            ..arriving
        };
        read_for(&shared, &listing);
        assert!(install_held(&shared), "read for a list, its rows are made");
        let_go(&mut lock(&shared.daemon));
        assert!(!install_held(&shared), "a list's rows stayed as a watch's");
    }

    // How an act ended is Firmware's to let go, as its own watch ends.
    /// A device's record as fwupd's answers make it, with what holds it
    /// back.
    fn fwupd_record(id: &str, problems: &[&str]) -> Value {
        json!({ "key": format!("firmware:{id}"), "kind": "firmware", "id": id,
            "name": "System Firmware", "version": "1.12.0", "problems": problems })
    }

    /// An answer of fwupd's that listed its devices, as these records.
    fn fwupd_listed(records: Vec<Value>) -> Said {
        Said {
            records,
            listed: true,
        }
    }

    /// An answer of an fwupd reached that listed no devices: the
    /// host's record alone, as `fwupd` makes of a failed `GetDevices`.
    fn fwupd_unlisted() -> Said {
        Said {
            records: vec![firmware::host(None, &[], None, None)],
            listed: false,
        }
    }

    // Let go for Machine's rows too it went while Firmware was watched
    // whenever Machine wasn't, at the next watch of anything beginning
    // or ending; and an install stopped waiting for outlasts the watch
    // while fwupd names it going still.
    #[test]
    fn how_an_act_ended_is_let_go_as_firmwares_watch_ends_alone() {
        let vocabulary: Value = serde_json::from_str(include_str!("../tests/words.json"))
            .expect("the launcher's words parse");
        let root = Root::new(std::env::temp_dir());
        let shared = alone(&root, Some(Words::new(&vocabulary, ",", ".")));
        let ends = |shared: &Shared| {
            let daemon = lock(&shared.daemon);
            daemon.acting.ended.keys().cloned().collect::<Vec<_>>()
        };
        {
            let mut daemon = lock(&shared.daemon);
            let said = fwupd_listed(vec![
                fwupd_record("b10", &["update-in-progress"]),
                fwupd_record("d1", &[]),
            ]);
            firmware_said(&mut daemon, Some(said), &BTreeMap::new());
            let ended = &mut daemon.acting.ended;
            ended.insert("install:b10".to_owned(), firmware_rows::Ended::Stopped(30));
            ended.insert("install:d1".to_owned(), firmware_rows::Ended::Done);
            // As a watch of Firmware read for and not yet held.
            daemon.arriving.insert(FIRMWARE.name);
            let_go(&mut daemon);
        }
        assert_eq!(
            ends(&shared),
            ["install:b10", "install:d1"],
            "how an act ended went while Firmware was watched, Machine unwatched"
        );
        {
            let mut daemon = lock(&shared.daemon);
            daemon.arriving.remove(FIRMWARE.name);
            let_go(&mut daemon);
        }
        assert_eq!(
            ends(&shared),
            ["install:b10"],
            "as Firmware's watch ended: one done is let go, one fwupd goes on with kept"
        );
    }

    #[test]
    fn how_an_act_ended_is_said_by_how_it_was_done() {
        use firmware_rows::Ended;
        let patience = Duration::from_secs(1741);
        assert_eq!(
            [
                ended_as(&Ok(()), patience),
                ended_as(&Err(acts::refused("stopped", "stopped waiting")), patience),
                ended_as(&Err(acts::refused("failed", "no")), patience),
            ],
            [
                Ended::Done,
                Ended::Stopped(30),
                Ended::Refused("no".to_owned())
            ],
            "how an act done, one stopped waiting for after 29 min 1 s, and one refused end"
        );
    }

    // The usual end of a long install: asked, the launcher shut, and
    // the daemon's wait run out with nothing watched. It is kept, alone
    // of the acts that end so, and judged only by what fwupd says once
    // asked again: by the records from before it, which are all there
    // is until Firmware is next watched, it went at the next watch of
    // anything and read as another's (a council, 2026-12-11). An fwupd
    // that can't be reached, or is reached and fails to list its
    // devices, speaks of no install: read as an answer, one failed ask
    // let go of an install fwupd went on with (a later council that
    // day).
    #[test]
    fn an_install_stopped_unwatched_is_kept_until_fwupd_answers_of_it() {
        use firmware_rows::Ended;
        let vocabulary: Value = serde_json::from_str(include_str!("../tests/words.json"))
            .expect("the launcher's words parse");
        let root = Root::new(std::env::temp_dir());
        let shared = alone(&root, Some(Words::new(&vocabulary, ",", ".")));
        let b10 = |problems: &[&str]| Some(fwupd_listed(vec![fwupd_record("b10", problems)]));
        let unlisted = || Some(fwupd_unlisted());
        firmware_said(&mut lock(&shared.daemon), b10(&[]), &BTreeMap::new());
        let stopped = Err(acts::refused("stopped", ""));
        for (key, done) in [
            ("install:b10", &stopped),
            ("install:d1", &stopped),
            ("fix:a", &stopped),
            ("setup", &Ok(())),
            ("undo:a", &Err(acts::refused("refused", "no"))),
        ] {
            assert!(lock(&shared.daemon).acting.begin(key), "an act goes");
            firmware_ended(&shared, key.to_owned(), done, Duration::from_secs(1741));
        }
        let install = BTreeMap::from([("install:b10".to_owned(), Ended::Stopped(30))]);
        assert_eq!(
            lock(&shared.daemon).acting.ended,
            install,
            "what is kept of five acts as each ended unwatched, before any is let go"
        );
        // What is kept once every place unwatched is let go, as at a
        // watch of anything beginning or ending.
        let kept = |shared: &Shared| {
            let mut daemon = lock(&shared.daemon);
            let_go(&mut daemon);
            daemon.acting.ended.clone()
        };
        assert_eq!(
            kept(&shared),
            install,
            "what is kept of five acts ended unwatched, by records from before them"
        );
        let unread = lock(&shared.daemon).acting.unread.clone();
        let none = BTreeMap::new();
        firmware_said(&mut lock(&shared.daemon), None, &unread);
        let unreached = kept(&shared);
        firmware_said(&mut lock(&shared.daemon), unlisted(), &unread);
        let listless = kept(&shared);
        let still_unread = lock(&shared.daemon).acting.unread.len();
        let going = b10(&["update-in-progress"]);
        firmware_said(&mut lock(&shared.daemon), going, &unread);
        let named = kept(&shared);
        // Read now, it is judged by what fwupd last listed, which an
        // ask it lists nothing for leaves as it was.
        firmware_said(&mut lock(&shared.daemon), unlisted(), &none);
        let failed = kept(&shared);
        firmware_said(&mut lock(&shared.daemon), None, &none);
        let lost = kept(&shared);
        firmware_said(&mut lock(&shared.daemon), b10(&[]), &none);
        assert_eq!(
            (
                [unreached, listless, named, failed, lost, kept(&shared)],
                still_unread
            ),
            (
                [
                    install.clone(),
                    install.clone(),
                    install.clone(),
                    install.clone(),
                    install,
                    BTreeMap::new()
                ],
                1
            ),
            "what is kept after an fwupd that can't be reached, one that lists no \
             devices, an answer naming the update going, an fwupd that lists none and \
             one unreached after that, and an answer naming none; and how many are \
             unread after the first that lists none"
        );
    }

    // An install stopped while fwupd is being asked is unread by that
    // answer, which may be from before it. Noting what stood unread is
    // one step with the ask, so none notes it after: noted so, the
    // install read as answered of and went at the next watch of
    // anything (a council, 2026-12-11).
    #[test]
    fn an_install_stopped_while_fwupd_is_asked_is_unread_by_that_answer() {
        let vocabulary: Value = serde_json::from_str(include_str!("../tests/words.json"))
            .expect("the launcher's words parse");
        let root = Root::new(std::env::temp_dir());
        let shared = alone(&root, Some(Words::new(&vocabulary, ",", ".")));
        let idle = || Some(fwupd_listed(vec![fwupd_record("b10", &[])]));
        let kept = |shared: &Shared| {
            let mut daemon = lock(&shared.daemon);
            let_go(&mut daemon);
            (daemon.acting.ended.len(), daemon.acting.unread.len())
        };
        firmware_asked(&shared, idle);
        firmware_asked(&shared, || {
            let key = "install:b10";
            assert!(lock(&shared.daemon).acting.begin(key), "an install goes");
            let stopped = Err(acts::refused("stopped", ""));
            firmware_ended(&shared, key.to_owned(), &stopped, Duration::from_secs(1741));
            idle()
        });
        let during = kept(&shared);
        firmware_asked(&shared, idle);
        assert_eq!(
            [during, kept(&shared)],
            [(1, 1), (0, 0)],
            "how many ends are kept and unread: after an answer to an ask an install \
             stopped during, and after one to an ask begun since"
        );
        // An ask that makes no records is an fwupd unreached.
        firmware_asked(&shared, || {
            Some(Said {
                records: vec![],
                listed: true,
            })
        });
        assert_eq!(
            lock(&shared.daemon).firmware,
            vec![firmware::host(None, &[], None, None)],
            "what is held of an ask that made no records"
        );
    }

    fn given(line: &str) -> Vec<String> {
        line.split_whitespace().map(str::to_owned).collect()
    }

    /// What `args` refuses `line` with, as its exit's code and its words.
    fn refused(line: &str) -> (u8, String) {
        let failure = args(&given(line)).err().expect("it's refused");
        let code = failure.code();
        let words = format!("{} {}", failure.what, failure.why.unwrap_or_default());
        (code, words)
    }

    #[test]
    fn a_flag_it_doesnt_know_is_refused_as_asked_wrongly_naming_the_nearest() {
        let (code, words) = refused("--word words.json machine.sock");
        assert_eq!(code, 64, "a mistyped flag: {words}");
        assert!(words.contains("--word"), "names the flag: {words}");
        assert!(words.contains("--words"), "names the nearest: {words}");
    }

    #[test]
    fn a_flag_without_its_value_is_refused_as_asked_wrongly() {
        let (code, words) = refused("machine.sock --numbers");
        assert_eq!(code, 64, "a flag with no value: {words}");
        assert!(words.contains("--numbers"), "names the flag: {words}");
    }

    #[test]
    fn a_third_word_is_refused_as_asked_wrongly() {
        let (code, words) = refused("machine.sock / extra");
        assert_eq!(code, 64, "a word past the root: {words}");
        assert!(words.contains("extra"), "names the word: {words}");
    }

    #[test]
    fn its_units_line_is_taken_as_it_was() {
        let taken = args(&given("machine.sock --words w.json --numbers n.json")).unwrap();
        assert_eq!(taken.socket, PathBuf::from("machine.sock"));
        assert_eq!(
            (taken.words.as_deref(), taken.numbers.as_deref()),
            (Some("w.json"), Some("n.json"))
        );
    }
}
