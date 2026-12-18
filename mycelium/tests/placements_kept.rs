//! `mycelium placements` asked of the placements a node's log keeps,
//! by the command itself. Only the command reads a state folder's day
//! files back for hindsight and for a replay, so only this shows that
//! both say of the placements a log kept what they say of the same
//! ones each written whole, as a node from before wrote every line.
//!
//! Each placement is made among machines that say every key a
//! realm's machines say, each about as long as there, under made-up
//! names, and is decided over them by the crate itself.
//!
//! A day of such placements is weighed here too, by the bytes its
//! file runs to: a line says something of every machine, so only a
//! whole day kept at a realm's pace shows what the log costs the
//! disk it is kept on.

use std::fs;
use std::io::Write as _;
use std::path::Path;
use std::process::Command;

use mycelium::facts::Machine;
use mycelium::guarded::Guarded;
use mycelium::placement::{Load, Loads, Need, Placement, Weights, Work, decide_as};
use mycelium::placements::{Log, Record};
use serde_json::{Value, json};

/// How long a machine goes between two measures of itself, in
/// seconds.
const MEASURED_EVERY: i64 = 60;

/// How long the machines a machine links stand as they are, in
/// seconds: one in twenty-five machines' links move between two
/// placements
/// a quarter of a minute apart.
const LINKS_STAND: i64 = 400;

/// The name of the `nth` machine, as long as a made machine's is.
fn name(nth: usize) -> String {
    format!("tern-made-for-the-realm-{nth:010}")
}

/// A path in a store, as long as one is, that says `what`.
fn stored(what: &str) -> String {
    format!("/nix/store/0123456789abcdfghijklmnpqrsvwxyz-{what}")
}

/// How the `nth` machine starts what runs in one fence.
fn fenced(kind: &str) -> Value {
    json!({
        "builders": [], "forges": [], "secrets": [],
        "runs": [stored(&format!("run-as-worker-{kind}")), "--"],
        "runs_beside": [stored("run-as-worker-beside"), "--beside", "--"],
    })
}

/// What the `nth` machine's configuration says of it, which no
/// measure moves. Two in three are not yet taken into the realm and
/// say so by a taint, as machines newly made do.
fn declared(nth: usize) -> Value {
    let taints = if nth.is_multiple_of(3) {
        json!([])
    } else {
        json!([{"key": "stepping", "effect": "never", "why": "not yet keyed and at main"}])
    };
    json!({
        "reach": ["internet", "work-services", "home", "forge"],
        "outlives": [],
        "costs_money": true,
        "taints": taints,
        "agents": {"work": "pi"},
        "fence": {"none": fenced("none"), "fence": fenced("fence"), "strict": fenced("strict")},
        "takes_carries": true,
        "arrives_fenced": true,
        "kept": true,
        "trees": {"cut": stored("tree-cutter/bin/tree-cutter")},
        "carry_takes": "{\"takes\":1,\"workerTrees\":true}",
    })
}

/// The tools the realm's kit holds.
const TOOLS: [&str; 30] = [
    "curl",
    "fd",
    "git",
    "git-credential-netrc",
    "git-cvsserver",
    "git-http-backend",
    "git-jump",
    "git-receive-pack",
    "git-shell",
    "git-upload-archive",
    "git-upload-pack",
    "jq",
    "mycelium",
    "nix",
    "nix-build",
    "nix-channel",
    "nix-collect-garbage",
    "nix-copy-closure",
    "nix-daemon",
    "nix-env",
    "nix-hash",
    "nix-instantiate",
    "nix-prefetch-url",
    "nix-shell",
    "nix-store",
    "pi",
    "rg",
    "scalar",
    "wcurl",
    "websocat",
];

/// How many seconds after the first machine the `nth` measures
/// itself, so no two placements find every machine measured anew.
fn behind(nth: usize) -> i64 {
    i64::try_from(nth).expect("few machines") * 7 % MEASURED_EVERY
}

/// Which of its measures of itself the `nth` machine last took,
/// `seconds` after the first measure of all.
fn measure_of(nth: usize, seconds: i64) -> i64 {
    (seconds - behind(nth)).div_euclid(MEASURED_EVERY)
}

/// A small `count` as so many hundredths, the way a machine says a
/// share of itself.
fn hundredths(count: u64) -> f64 {
    f64::from(u32::try_from(count).expect("a small count")) / 100.0
}

/// What the `nth` machine has free for more work at its `measure`th
/// measure, each figure moved since the one before.
fn free(nth: usize, measure: i64, at: &str) -> Value {
    let moved = u64::try_from(measure).expect("a count") * 7919 + nth as u64 * 104_729;
    let share = hundredths(moved % 97);
    json!({
        "said_at": at,
        "memory_available": 366_926_102_528_u64 - moved % 1_000_003 * 4096,
        "pressure": {"cpu": share, "memory": 0.0, "io": share / 4.0},
        "takes": {"builds": 86, "vm_tests": 0},
        "over": [],
        "saturated": false,
        "cpu_minute": share / 2.0,
        "memory_full_minute": 0.0,
        "io_full_minute": share * 10.0,
        "in_hand": {
            "running": moved % 5, "waiting": 0,
            "cores": {"said": moved % 16, "unsaid": 0},
            "waiting_cores": {"said": 0, "unsaid": 0},
            "memory": {"said": moved % 32, "unsaid": 0},
            "waiting_memory": {"said": 0, "unsaid": 0},
        },
        "store_main_age": 100 + moved % 600,
        "lacks": [],
    })
}

/// What the `nth` machine's own node takes of it at its `measure`th
/// measure.
fn own_node(nth: usize, measure: i64) -> Value {
    let moved = u64::try_from(measure).expect("a count") * 6007 + nth as u64 * 15_485_863;
    let processor = hundredths(moved % 400);
    json!({
        "since": 1_797_215_767_u64 + nth as u64,
        "seconds": 3_600 + moved % 86_400,
        "processor": processor,
        "read": 1_000_000 + moved * 4096,
        "written": 2_000_000 + moved * 512,
        "read_calls": 50_000 + moved,
        "read_calls_bytes": 9_000_000 + moved * 8192,
        "memory": 180_000_000 + moved % 1_000_000 * 64,
        "sent": 700_000 + moved * 256,
        "received": 800_000 + moved * 128,
        "disk": 40_000_000 + moved % 4096,
        "busy_sessions": moved % 4,
        "bar": {"processor": 0.5, "read": 1_048_576, "written": 1_048_576},
    })
}

/// What the `nth` machine refused sessions for running on a worker
/// machine, the day it is asked and the day before.
fn unlike() -> Value {
    let kind = |count: u64| {
        json!({
            "count": count, "first": 1_797_500_000_u64, "last": 1_797_580_000_u64,
            "about": ["link", "quest", "read", "record", "document"],
        })
    };
    json!({
        "day": "2026-11-16", "since": 1_797_465_600_u64, "bar": 40,
        "kinds": {"link:quest-read": kind(12)},
        "before": {"day": "2026-11-15", "kinds": {"link:quest-read": kind(31)}},
    })
}

/// The facts of the `nth` of `among` machines as it says them at
/// `measured`, its `measure`th measure of itself: what it is and
/// declares as it stood at its first, and what it measures of itself
/// moved since.
fn facts(nth: usize, among: usize, measure: i64, measured: jiff::Timestamp) -> Value {
    let at = measured.to_string();
    let moved = u64::try_from(measure).expect("a count") * 31 + nth as u64;
    let stand = measure * MEASURED_EVERY / LINKS_STAND;
    let linked = |from: usize| -> Vec<String> {
        let first = usize::try_from(stand).expect("a time") + nth;
        (0..from).map(|link| name((first + link) % among)).collect()
    };
    let busy = hundredths(moved % 100);
    json!({
        "name": name(nth),
        "measured_at": at,
        "state": "ready",
        "os": "NixOS 26.11 (Zokor)",
        "system": "linux",
        "arch": "x86_64",
        "model": "Cloud Compute Machine",
        "model_name": "Compute Machine",
        "cpu": {"model": "A Processor Of 2.70GHz, 8481C", "cores": 88, "busy": busy},
        "memory": 371_888_717_824_u64,
        "disk": 528_074_166_272_u64,
        "disk_free": 181_644_320_768_u64 - moved * 4096,
        "work_disk": {"size": 1_055_743_614_976_u64, "free": 481_293_357_056_u64 - moved * 8192},
        "accelerators": [],
        "power": {"on_battery": false, "charge": null},
        "room": free(nth, measure, &at),
        "declared": declared(nth),
        "links": linked(among.min(8)),
        "stands": linked(among.min(32)),
        "taken": {
            "at": "2026-11-15T18:55:15Z", "ended": "took", "kind": "harness",
            "path": stored("agentic-harness-pi-0.1.0-0a1b2c3d"),
        },
        "revision": 1_797_215_767_u64,
        "kit": {"path": stored("mycelium-kit-work"), "tools": TOOLS, "made": 1_797_000_000_u64},
        "heard_this_run": true,
        "arrives_as_declared": true,
        "attended": false,
        "keeps_unattended": true,
        "holds": moved % 3,
        "made_by": "kestrel",
        "booted": {
            "at": "2026-11-14T09:00:00Z",
            "received": 90_000_000 + moved * 2048,
            "sent": 70_000_000 + moved * 1024,
        },
        "unlike": unlike(),
        "built_from": {
            "commit": "0123456789abcdef0123456789abcdef01234567", "since": 1_797_100_000,
        },
        "starts_under": {
            "commit": "89abcdef0123456789abcdef0123456789abcdef", "since": 1_797_200_000,
        },
        "node": own_node(nth, measure),
        "takes_hyph": true,
    })
}

/// A realm of `machines` machines, the first of which first measured
/// itself at `first`, and each once a minute since.
#[derive(Debug, Clone, Copy)]
struct Realm {
    /// When its first machine first measured itself.
    first: jiff::Timestamp,
    /// How many machines it holds.
    machines: usize,
}

impl Realm {
    /// The time `seconds` after its first measure.
    fn at(&self, seconds: i64) -> jiff::Timestamp {
        self.first + jiff::SignedDuration::from_secs(seconds)
    }

    /// The `nth` machine as a node holds it `seconds` after the
    /// first measure of all: by its last measure of itself then.
    fn machine(&self, nth: usize, seconds: i64) -> Machine {
        let measure = measure_of(nth, seconds);
        let measured = self.at(measure * MEASURED_EVERY + behind(nth));
        let machine: Machine =
            serde_json::from_value(facts(nth, self.machines, measure.max(0), measured))
                .expect("a machine's facts");
        assert!(
            machine.misread.is_empty(),
            "a made machine says each key as its reader takes it, but not {:?}",
            machine.misread
        );
        machine
    }

    /// Every machine, as [`Realm::machine`] says each.
    fn all(&self, seconds: i64) -> Vec<Machine> {
        (0..self.machines)
            .map(|nth| self.machine(nth, seconds))
            .collect()
    }
}

/// A reading of the balance at `at`, of each machine in `carried`
/// by the load it carries, all ready and with space for more work.
fn reading(at: jiff::Timestamp, carried: &[(String, f64)]) -> Value {
    let machines: Vec<Value> = (carried.iter())
        .map(|(machine, load)| {
            json!({
                "machine": machine, "ready": true, "memory": load, "stall": 0.0,
                "processor": 0.0, "load": load, "over": false, "room": true,
                "busy": 0, "idle": 0, "age": 0,
            })
        })
        .collect();
    json!({"measures": "balance/2", "at": at.to_string(), "machines": machines, "flags": []})
}

/// Work that needs nothing of a machine but that it reaches the
/// forge, and tolerates no taint.
fn open() -> Work {
    Work {
        needs: vec![Need::Reach("forge".to_owned())],
        prefers: Vec::new(),
        tolerates: Vec::new(),
        may_wait: false,
        lasts: None,
        fence: None,
    }
}

/// The placement of `work` at `at` among `machines`, each carrying
/// the sessions it says it holds, as the starting weights decide it:
/// a start where `start`.
fn placed(work: Work, at: jiff::Timestamp, start: bool, machines: Vec<Machine>) -> Record {
    let loads: Loads = (machines.iter())
        .map(|machine| {
            let carried = Load {
                sessions: machine.holds.unwrap_or(0),
                ..Load::default()
            };
            (machine.name.clone(), carried)
        })
        .collect();
    let decision = decide_as(
        &work,
        &machines,
        &loads,
        &[],
        at,
        &Weights::STARTING,
        &Guarded::of_no_node(),
    );
    Record {
        at: at.to_string(),
        start,
        work,
        machines,
        loads,
        refused: Vec::new(),
        decision,
    }
}

/// How many machines the command's placements are made among.
const MACHINES: usize = 12;

/// How many of them are kept, one each quarter minute.
const PLACEMENTS: usize = 40;

/// A realm whose machines first measured themselves half an hour
/// ago, so every placement made of it lies within the last hour.
fn realm() -> Realm {
    let now = jiff::Timestamp::now().as_second();
    Realm {
        first: jiff::Timestamp::from_second(now - 1_800).expect("a time"),
        machines: MACHINES,
    }
}

/// The placements a node made over ten minutes of `realm`, from ten
/// minutes after its first measure: each fourth a start, each fifth
/// work that needs its machine by name, the rest asks of where work
/// that names none would go.
fn made_of(realm: &Realm) -> Vec<Record> {
    (0..PLACEMENTS)
        .map(|nth| {
            let seconds = 600 + 15 * i64::try_from(nth).expect("few placements");
            let mut work = open();
            if nth % 5 == 4 {
                work.needs.push(Need::Machine(name(nth % 3 * 3)));
            }
            let start = nth.is_multiple_of(4);
            placed(work, realm.at(seconds), start, realm.all(seconds))
        })
        .collect()
}

/// The day a node files `record` under: its own calendar's.
fn day_of(record: &Record) -> jiff::civil::Date {
    let at: jiff::Timestamp = record.at.parse().expect("a time");
    at.to_zoned(jiff::tz::TimeZone::system()).date()
}

/// Keeps each of `records` under `state` whole, a line each of its
/// day's file, as a node from before kept every placement.
fn keep_whole(state: &Path, records: &[Record]) {
    let folder = state.join("placements");
    fs::create_dir_all(&folder).expect("the placements folder");
    for record in records {
        let mut file = fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(folder.join(format!("{}.jsonl", day_of(record))))
            .expect("a day's file");
        let line = serde_json::to_string(record).expect("a record says itself");
        writeln!(file, "{line}").expect("a line kept");
    }
}

/// Keeps each of `records` under `state` through a node's log, begun
/// anew, as a node's is when it starts.
fn keep_by_a_log(state: &Path, records: &[Record]) {
    let log = Log::at(state.join("placements"));
    for record in records {
        log.keep_each(record, day_of(record))
            .expect("the placement is kept");
    }
}

/// Keeps under `state` a reading of the balance seventy seconds after
/// each start of `records` that went somewhere: the machine it went
/// to carrying nine tenths and every other a tenth, so hindsight
/// judges each and regrets those another machine could have taken.
fn keep_readings(state: &Path, realm: &Realm, records: &[Record]) {
    let folder = state.join("balance");
    fs::create_dir_all(&folder).expect("the balance folder");
    for record in records.iter().filter(|record| record.start) {
        let Placement::Placed { machine, .. } = &record.decision.placement else {
            continue;
        };
        let at: jiff::Timestamp = record.at.parse().expect("a time");
        let at = at + jiff::SignedDuration::from_secs(70);
        let carried: Vec<(String, f64)> = (0..realm.machines)
            .map(|nth| (name(nth), if name(nth) == *machine { 0.9 } else { 0.1 }))
            .collect();
        let day = at.to_zoned(jiff::tz::TimeZone::system()).date();
        let mut file = fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(folder.join(format!("{day}.jsonl")))
            .expect("a day's file");
        writeln!(file, "{}", reading(at, &carried)).expect("a reading kept");
    }
}

/// What `mycelium placements` says of the last hour kept under
/// `state`, asked with `words` besides: its one line, as JSON.
fn asked(state: &Path, words: &[&str]) -> Value {
    let said = Command::new(env!("CARGO_BIN_EXE_mycelium"))
        .args(["--realm", "work", "placements", "--hours", "1"])
        .args(words)
        .arg("--state")
        .arg(state)
        .env("XDG_RUNTIME_DIR", state)
        .env("XDG_STATE_HOME", state)
        .output()
        .expect("mycelium runs");
    assert!(
        said.status.success(),
        "the command ends well: {}",
        String::from_utf8_lossy(&said.stderr)
    );
    serde_json::from_slice(&said.stdout).expect("one JSON line")
}

/// A state folder holding `realm`'s readings, its placements kept as
/// `keep` keeps them.
fn kept_as(realm: &Realm, records: &[Record], keep: impl Fn(&Path)) -> tempfile::TempDir {
    let state = tempfile::tempdir().expect("a temporary folder");
    keep(state.path());
    keep_readings(state.path(), realm, records);
    state
}

/// The weights a replay is asked to answer again by.
const WEIGHTS: &str = r#"{"session": 4.0, "cpu": 0.25, "near_best": 0.0}"#;

/// The path of a file of weights written under `state`, as a replay
/// is asked with it.
fn weights_under(state: &Path) -> String {
    let weights = state.join("weights.json");
    fs::write(&weights, WEIGHTS).expect("weights");
    weights.to_str().expect("a path of text").to_owned()
}

/// How many of `records` are starts that went somewhere.
fn starts_placed(records: &[Record]) -> usize {
    let placed = |record: &&Record| {
        record.start && matches!(record.decision.placement, Placement::Placed { .. })
    };
    records.iter().filter(placed).count()
}

#[test]
fn hindsight_says_of_placements_a_log_kept_what_it_says_of_them_written_whole() {
    let realm = realm();
    let records = made_of(&realm);
    let whole = kept_as(&realm, &records, |state| keep_whole(state, &records));
    let logged = kept_as(&realm, &records, |state| keep_by_a_log(state, &records));
    let of_whole = asked(whole.path(), &[]);
    assert_eq!(
        (&of_whole["placed"], &of_whole["judged"]),
        (
            &Value::from(starts_placed(&records)),
            &Value::from(starts_placed(&records))
        ),
        "every start that went somewhere is read from whole lines and judged: {of_whole}"
    );
    assert!(
        of_whole["regrets"]
            .as_array()
            .is_some_and(|regrets| !regrets.is_empty()),
        "some starts are regretted, so what is compared says something: {of_whole}"
    );
    assert_eq!(
        asked(logged.path(), &[]),
        of_whole,
        "hindsight says of the placements a log kept what it says of the same written whole"
    );
}

#[test]
fn a_replay_says_of_placements_a_log_kept_what_it_says_of_them_written_whole() {
    let realm = realm();
    let records = made_of(&realm);
    let whole = kept_as(&realm, &records, |state| keep_whole(state, &records));
    let logged = kept_as(&realm, &records, |state| keep_by_a_log(state, &records));
    let weights = weights_under(whole.path());
    let weights = weights.as_str();
    let of_whole = asked(whole.path(), &["--replay", weights]);
    let placed = |record: &&Record| matches!(record.decision.placement, Placement::Placed { .. });
    let answered = records.iter().filter(placed).count();
    let again = |said: &Value| {
        let count = |key: &str| said[key].as_u64().unwrap_or(0);
        count("starts") + count("asks") + count("stale")
    };
    assert_eq!(
        again(&of_whole),
        u64::try_from(answered).expect("few placements"),
        "every answer that named a machine is read from whole lines and counted: {of_whole}"
    );
    assert!(
        of_whole["starts"].as_u64() > Some(0) && of_whole["asks"].as_u64() > Some(0),
        "starts and asks are both answered again, so what is compared says something: {of_whole}"
    );
    assert_eq!(
        asked(logged.path(), &["--replay", weights]),
        of_whole,
        "a replay says of the placements a log kept what it says of the same written whole"
    );
}

#[test]
fn placements_a_log_keeps_behind_whole_lines_of_a_node_from_before_are_judged_with_them() {
    let realm = realm();
    let records = made_of(&realm);
    let (before, after) = records.split_at(PLACEMENTS / 2);
    let whole = kept_as(&realm, &records, |state| keep_whole(state, &records));
    let taken_over = kept_as(&realm, &records, |state| {
        keep_whole(state, before);
        keep_by_a_log(state, after);
    });
    let weights = weights_under(whole.path());
    let weights = weights.as_str();
    assert_eq!(
        asked(taken_over.path(), &[]),
        asked(whole.path(), &[]),
        "hindsight reads a day's file a newer node took over as it reads the lines whole"
    );
    assert_eq!(
        asked(taken_over.path(), &["--replay", weights]),
        asked(whole.path(), &["--replay", weights]),
        "a replay reads a day's file a newer node took over as it reads the lines whole"
    );
}

#[test]
fn placements_kept_by_a_node_begun_again_in_the_day_are_judged_with_those_before_it() {
    let realm = realm();
    let records = made_of(&realm);
    let (before, after) = records.split_at(PLACEMENTS / 2);
    let whole = kept_as(&realm, &records, |state| keep_whole(state, &records));
    let begun_again = kept_as(&realm, &records, |state| {
        keep_by_a_log(state, before);
        keep_by_a_log(state, after);
    });
    let weights = weights_under(whole.path());
    let weights = weights.as_str();
    assert_eq!(
        asked(begun_again.path(), &[]),
        asked(whole.path(), &[]),
        "hindsight reads a day's file two runs of a node kept as it reads the lines whole"
    );
    assert_eq!(
        asked(begun_again.path(), &["--replay", weights]),
        asked(whole.path(), &["--replay", weights]),
        "a replay reads a day's file two runs of a node kept as it reads the lines whole"
    );
}

/// How many placements a node keeps in a day: about one each half
/// minute, as the asks kept once a minute and the starts and runs
/// kept each time came to on a working day.
const A_DAYS_PLACEMENTS: usize = 3_000;

/// How many machines each is placed among.
const A_DAYS_MACHINES: usize = 25;

/// The most bytes such a day's file may run to: half again what it
/// runs to with each machine's facts said once, and under half what
/// it would with every line saying every machine whole.
const AT_MOST: u64 = 150_000_000;

/// How many seconds a day holds.
const A_DAY: usize = 86_400;

/// What a day's file past its bar says: the bytes it ran to after
/// `kept` placements, and what makes a file so long.
fn past_the_bar(bytes: u64, kept: usize) -> String {
    format!(
        "a day's file weighs {bytes} bytes after {kept} of {A_DAYS_PLACEMENTS} placements \
         among {A_DAYS_MACHINES} machines, past the {AT_MOST} a whole day may weigh: a line \
         says every machine whole again, or what a machine says of itself grew by over half"
    )
}

// A line says something of every machine, and a node keeps one about
// each half minute, on a drive whose wear is counted. Each placement
// here is made among machines that say all a realm's machines say,
// each measured anew once a minute, so about half of them moved
// between two placements.
#[test]
fn a_days_file_at_a_realms_pace_is_under_150_megabytes() {
    let folder = tempfile::tempdir().expect("a temporary folder");
    let day = jiff::civil::date(2026, 11, 16);
    let realm = Realm {
        first: "2026-11-16T00:00:00Z".parse().expect("a time"),
        machines: A_DAYS_MACHINES,
    };
    let log = Log::at(folder.path().to_owned());
    let file = folder.path().join(format!("{day}.jsonl"));
    // Each machine as it last measured itself, made again only once
    // it has measured itself anew.
    let mut held: Vec<Option<(i64, Machine)>> = vec![None; A_DAYS_MACHINES];
    for nth in 0..A_DAYS_PLACEMENTS {
        let seconds = i64::try_from(nth * A_DAY / A_DAYS_PLACEMENTS).expect("a day's seconds");
        let machines: Vec<Machine> = (held.iter_mut().enumerate())
            .map(|(which, held)| {
                let measure = measure_of(which, seconds);
                match held {
                    Some((last, machine)) if *last == measure => machine.clone(),
                    _ => {
                        let machine = realm.machine(which, seconds);
                        *held = Some((measure, machine.clone()));
                        machine
                    }
                }
            })
            .collect();
        let start = nth.is_multiple_of(60);
        let made = placed(open(), realm.at(seconds), start, machines);
        log.keep_each(&made, day).expect("the placement is kept");
        // Read as it grows, so a log past the bar stops there.
        if nth % 100 == 99 {
            let bytes = fs::metadata(&file).expect("the day's file").len();
            assert!(bytes <= AT_MOST, "{}", past_the_bar(bytes, nth + 1));
        }
    }
    let bytes = fs::metadata(&file).expect("the day's file").len();
    assert!(
        bytes <= AT_MOST,
        "{}",
        past_the_bar(bytes, A_DAYS_PLACEMENTS)
    );
}
