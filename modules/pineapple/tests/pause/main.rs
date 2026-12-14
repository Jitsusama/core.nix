//! Joel's stop on everything, as before a demo: what it pauses on this
//! machine and asks of the others, and that a resume undoes exactly that.
//! The machine is a fake one here, answering systemctl and mycelium as
//! the real ones would, and writing down everything asked of it. What it
//! says of a machine that refuses it or is never reached is in reach.rs,
//! the script another machine runs for it in script.rs, how a stop a
//! reader keeps here is given to the other machines in carry.rs, and how
//! a machine that couldn't take one is tried again in again.rs, how
//! one that went no further than here is held in held.rs, and what each
//! look of the carrier journals and keeps in look.rs, and how a machine
//! whose own node keeps its stops is given one in node.rs. What the
//! machine's mycelium answers in each realm, and each machine's node of
//! an act on its stops, is in realms.rs, and how agents' starts
//! are held while a stop stands in standing.rs; what its systemctl says
//! of a name it doesn't know is in systemd.rs, and what is told of work
//! it shows as other than running or says nothing of in frozen.rs. What
//! a stop does here ahead of all it asks of mycelium is in ahead.rs, and
//! what one leaves that fails once its own record is kept in stood.rs.

mod again;
mod ahead;
mod beside;
mod carry;
mod ends;
mod frozen;
mod held;
mod locked;
mod look;
mod missed;
mod named;
mod node;
mod parted;
mod parts;
mod reach;
mod realms;
mod script;
mod shell;
#[path = "../shell_written/mod.rs"]
mod shell_written;
mod since;
mod standing;
mod started;
mod stood;
mod synced;
mod systemd;
mod told;
mod unnoted;

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, PoisonError};

use pineapple::pause::{self, Plan, Runs, Tended, Took};
use serde_json::Value;

/// A unit on the fake machine: its name, its slice, whether it's frozen,
/// and whether systemd says so, as it goes on doing of one the jobs
/// sorter thawed by its cgroup.
struct Unit {
    id: &'static str,
    slice: &'static str,
    frozen: bool,
    says_frozen: bool,
}

/// A machine whose agents' timers, work and sessions are as given, which
/// writes down each program it's asked to run, stops, starts, freezes and
/// thaws what it's asked to, refuses whatever `refusing` names, saying
/// `refusal` or "refused here", and answers as mycelium does a command it
/// never ran for what `unreached` names, or with the room's link down where it
/// names that (realms.rs), and one whose link dropped once it began for what
/// `dropped` names. Its clock reads `clock`, moved on by `tick` at each run,
/// or the caller's time where none is set. When `peek` names a file, what it
/// holds as the Mac is asked is kept in `peeked`, and when `block` names one,
/// a folder is made there as the Mac is asked, so no file can be written in
/// its place. How many programs each batch run together held is kept in
/// `batches`. The realms whose starts its mycelium holds refused are kept in
/// `held`, its own realm as the empty name, whether the realm `late` takes a
/// stop of its starts yet in `late_takes`, and what the realm `reads` answers
/// each act on its starts, or any realm, or one named, who runs sessions, in `says`.
#[derive(Default)]
struct Machine {
    asked: Vec<String>,
    batches: Vec<usize>,
    timers: Vec<String>,
    units: Vec<Unit>,
    /// Timers systemd no longer knows, as ones a switch took away.
    gone: Vec<&'static str>,
    /// Timers systemd knows and hasn't loaded, each with how it says so.
    unloaded: Vec<(&'static str, &'static str)>,
    /// Units systemd says nothing of when asked to show them.
    unshown: Vec<&'static str>,
    /// Units systemd can't freeze or thaw, though they run.
    stuck: Vec<&'static str>,
    /// Units systemd shows as other than active or inactive, with how.
    shown_as: Vec<(&'static str, &'static str)>,
    refusing: Option<&'static str>,
    unreached: Option<&'static str>,
    dropped: Option<&'static str>,
    refusal: Option<&'static str>,
    clock: Option<u64>,
    tick: u64,
    peek: Option<PathBuf>,
    peeked: Option<String>,
    block: Option<PathBuf>,
    starts_stopped: bool,
    held: BTreeSet<String>,
    late_takes: bool,
    says: BTreeMap<&'static str, Vec<String>>,
    /// The copies of stops the nodes of other machines keep, by machine and id.
    kept: BTreeMap<(String, String), Value>,
}

/// What a run says when mycelium couldn't run the command there at all.
const NEVER_RAN: &str = "mycelium: mac's mycelium is too old to run commands (exit status: 255)";

/// What `mycelium run` says when it can't reach this machine's own node:
/// its client ends 1 on an error, as mycelium's `main` ends any error of
/// `run`, where a run its node never began ends 255.
const NODE_DOWN: &str = "mycelium: No such file or directory (os error 2) (exit status: 1)";

/// Why a run failed when the node hung up on it, once it began.
const DROPPED: &str = "mycelium: the node hung up before the run ended (exit status: 255)";

impl Machine {
    fn unit(&mut self, id: &str) -> Option<&mut Unit> {
        self.units.iter_mut().find(|unit| unit.id == id)
    }
}

impl Runs for Machine {
    fn run_all(&mut self, runs: &[(&Path, &[String])]) -> Vec<Result<String, String>> {
        self.batches.push(runs.len());
        runs.iter()
            .map(|(program, args)| self.run(program, args))
            .collect()
    }

    fn now_ms(&self) -> Option<u64> {
        self.clock
    }

    fn run(&mut self, program: &Path, args: &[String]) -> Result<String, String> {
        let asked = format!("{} {}", program.to_string_lossy(), args.join(" "));
        self.clock = self.clock.map(|clock| clock + self.tick);
        self.asked.push(asked.clone());
        if let Some(peek) = self.peek.as_ref().filter(|_| asked.contains("machine=mac")) {
            self.peeked = fs::read_to_string(peek).ok();
        }
        if let Some(block) = self
            .block
            .as_ref()
            .filter(|_| asked.contains("machine=mac"))
        {
            fs::create_dir_all(block).expect("a folder in the note's way");
        }
        if self.refusing.is_some_and(|refused| asked.contains(refused)) {
            return Err(self.refusal.unwrap_or("refused here").to_owned());
        }
        if self.unreached.is_some_and(|never| asked.contains(never)) {
            return Err(NEVER_RAN.to_owned());
        }
        if self.dropped.is_some_and(|dropped| asked.contains(dropped)) {
            // A colour's end, set ahead as the runner sets one that came
            // last, then what the script says first and mycelium's word.
            return Err(format!("\u{1b}[0m\npineapple: begun there\n{DROPPED}"));
        }
        let words: Vec<&str> = args.iter().map(String::as_str).collect();
        let answer = match words.as_slice() {
            [
                "--user",
                "list-units",
                "--type=timer",
                "--state=active",
                rest @ ..,
            ] => self
                .timers
                .iter()
                .filter(|timer| systemd::asked_of(rest, timer))
                .map(|timer| format!("{timer} loaded active waiting"))
                .collect::<Vec<_>>()
                .join("\n"),
            [
                "--user",
                "list-units",
                "--type=service,scope",
                "--state=running",
                ..,
            ] => self
                .units
                .iter()
                .map(|unit| format!("{} loaded active running", unit.id))
                .collect::<Vec<_>>()
                .join("\n"),
            ["--user", "show", asked, "--", names @ ..] => systemd::show(self, asked, names),
            ["--user", "stop", names @ ..] => systemd::stop(self, names)?,
            ["--user", "start", "--", names @ ..] => systemd::start(self, names)?,
            ["--user", verb @ ("freeze" | "thaw"), "--", names @ ..] => {
                systemd::settle(self, verb, names)?
            }
            ["stops", act, asked @ ..] => realms::stops(self, act, asked)?,
            words => realms::answers(self, words),
        };
        Ok(answer)
    }
}

fn plan() -> Plan {
    Plan {
        systemctl: PathBuf::from("systemctl"),
        mycelium: Some(PathBuf::from("mycelium")),
        timers: vec!["cadence*.timer".to_owned(), "pain-hear.timer".to_owned()],
        machines: vec!["mac".to_owned()],
        realms: vec![],
        keep: vec![
            "sccache.service".to_owned(),
            "merge-net.service".to_owned(),
            "*demo*".to_owned(),
        ],
    }
}

fn running(id: &'static str, slice: &'static str) -> Unit {
    Unit {
        id,
        slice,
        frozen: false,
        says_frozen: false,
    }
}

fn machine() -> Machine {
    Machine {
        timers: vec!["cadence.timer".to_owned(), "cadence-day.timer".to_owned()],
        units: vec![
            running("ox4wfv-gate.service", "jobs.slice"),
            running("jobs.service", "jobs.slice"),
            running("sccache.service", "jobs.slice"),
            running("reader-demo-1.service", "jobs.slice"),
            running("timed.service", "jobs-timed.slice"),
            running("merge-net.service", "jobs-timed.slice"),
            running("work-1-2.scope", "jobs-work-unranked.slice"),
            running("show-demo-3.service", "jobs-work-unranked.slice"),
            running("awaited.service", "jobs-awaited.slice"),
            running("work-3-4.scope", "jobs-awaited.slice"),
            running("kitty-5-6.scope", "app.slice"),
            running("pineapple-slack.service", "background.slice"),
            running("run-7-8.scope", "shared.slice"),
        ],
        ..Machine::default()
    }
}

/// What a stop freezes on [`machine`]: agents' work and the push waiting
/// on its walk slot, never Joel's own terminal's, the cache, the merge
/// checks or the demo's.
const FROZEN: &str = "ox4wfv-gate.service jobs.service timed.service work-1-2.scope run-7-8.scope";

/// Each name [`scratch`] has handed out in this run.
static SCRATCHED: Mutex<BTreeSet<String>> = Mutex::new(BTreeSet::new());

/// A fresh state folder for one case, named `name`. The cases share a
/// process and run on threads, so two given one name would clear and
/// fill each other's folder and fail by turns; a name handed out twice
/// fails at once instead.
fn scratch(name: &str) -> PathBuf {
    let fresh = SCRATCHED
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .insert(name.to_owned());
    assert!(fresh, "another case already has the scratch folder {name}");
    let dir = std::env::temp_dir().join(format!("pineapple-pause-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).expect("a scratch state folder");
    dir
}

#[test]
#[should_panic(expected = "another case already has the scratch folder scratch-twice")]
fn a_scratch_name_handed_out_twice_fails_at_once() {
    let first = scratch("scratch-twice");
    let _ = fs::remove_dir_all(&first);
    scratch("scratch-twice");
}

fn json(path: &Path) -> Value {
    serde_json::from_str(&fs::read_to_string(path).expect("written")).expect("json")
}

fn asked_with(machine: &Machine, words: &str) -> Vec<String> {
    machine
        .asked
        .iter()
        .filter(|asked| asked.contains(words))
        .cloned()
        .collect()
}

/// Held while a case starts a program, and while one tends: a child holds
/// a copy of every file this process has open until it runs its program,
/// the pause folder's lock among them, and a tend finding it held skips
/// its turn, as it should on a machine but not in a case.
static FORKS: Mutex<()> = Mutex::new(());

fn tend(state: &Path, at: u64, machine: &mut Machine) -> Tended {
    let _held = FORKS
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    pause::tend(&plan(), state, "here", at, machine).expect("tends")
}

fn resumed(state: &Path, at: u64) {
    pineapple::resume::resume(&state.join("stops"), "all", at, "joel").expect("resumed");
}

#[test]
fn a_stop_says_everything_stops_and_pauses_only_agents_work() {
    let state = scratch("stop");
    let mut here = machine();
    let took = pause::stop(&plan(), &state, "stop-all-1", "here", 1, &mut here).expect("stops");

    let record = json(&state.join("stops/stop-all-1.json"));
    assert_eq!(
        record["reaches"][0], "everything",
        "the stop reaches everything: {record}"
    );
    assert_eq!(record["shadow"], false, "Joel's own stop is live: {record}");
    assert_eq!(record["by_joel"], true, "Joel said it: {record}");
    assert!(
        record["resumed"].is_null(),
        "it stands until he resumes: {record}"
    );

    assert!(
        here.asked
            .iter()
            .any(|asked| asked == "mycelium starts stop"),
        "agents' starts are refused: {:?}",
        here.asked
    );
    assert_eq!(
        asked_with(&here, "systemctl --user stop "),
        vec!["systemctl --user stop -- cadence.timer cadence-day.timer".to_owned()],
        "only the agents' timers running are stopped: {:?}",
        here.asked
    );
    assert_eq!(
        asked_with(&here, "--user freeze"),
        vec![format!("systemctl --user freeze -- {FROZEN}")],
        "agents' work is frozen, never Joel's own, the cache, the merge checks or the \
         demo's: {:?}",
        here.asked
    );
    let mac = asked_with(&here, "mycelium run --need machine=mac -- sh -c");
    assert_eq!(mac.len(), 1, "the Mac is asked to stop: {:?}", here.asked);
    assert!(
        mac[0].contains("act='stop'\n") && mac[0].contains("file='stop-all-1'\n"),
        "the Mac is sent the script for a stop, of the same stop: {}",
        mac[0]
    );
    let whole = |machine: &str| Took {
        machine: machine.to_owned(),
        failed: vec![],
        recorded: true,
        reached: true,
        realm: None,
        stop: "stop-all-1".to_owned(),
    };
    assert_eq!(
        took,
        vec![whole("here"), whole("mac")],
        "both machines took it, each the stop by its id"
    );
    let sessions = pause::sessions(&plan(), &pause::recorded(&took), &mut here);
    assert_eq!(
        pause::said("stopping", &took, sessions),
        "stopping 3 sessions on here and mac",
        "Joel is told in one line"
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn a_resume_undoes_exactly_what_its_stop_paused_and_only_once() {
    let state = scratch("undo");
    let mut here = machine();
    pause::stop(&plan(), &state, "stop-all-1", "here", 1, &mut here).expect("stops");
    here.asked.clear();
    assert!(
        pause::settle(&plan(), &state, "here", 2, &mut here)
            .expect("settles")
            .is_empty(),
        "nothing is undone while the stop stands: {:?}",
        here.asked
    );
    assert_eq!(
        pause::stands(&state).as_deref(),
        Some("stop-all-1"),
        "the pause stands"
    );

    resumed(&state, 3);
    let took = pause::settle(&plan(), &state, "here", 3, &mut here).expect("settles");
    assert_eq!(
        here.asked[..3],
        [
            format!("systemctl --user thaw -- {FROZEN}"),
            "systemctl --user start -- cadence.timer cadence-day.timer".to_owned(),
            "mycelium starts resume".to_owned(),
        ],
        "what was paused is undone in reverse, and nothing more"
    );
    let mac = asked_with(&here, "mycelium run --need machine=mac");
    assert!(
        mac.len() == 1 && mac[0].contains("act='resume'\n") && mac[0].contains("\"by\":\"joel\""),
        "the Mac is given the resumed record, in the script for a resume: {mac:?}"
    );
    assert_eq!(took.len(), 2, "both machines are said: {took:?}");
    assert!(
        pause::stands(&state).is_none(),
        "the pause no longer stands"
    );

    let mut again = Machine::default();
    let took = pause::settle(&plan(), &state, "here", 4, &mut again).expect("settles");
    assert!(
        took.is_empty() && again.asked.is_empty(),
        "an undone pause isn't undone again: {:?}",
        again.asked
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn starts_joel_refused_before_the_stop_stay_refused_after_it() {
    let state = scratch("starts");
    let mut here = Machine {
        starts_stopped: true,
        ..machine()
    };
    pause::stop(&plan(), &state, "stop-all-1", "here", 1, &mut here).expect("stops");
    resumed(&state, 2);
    pause::settle(&plan(), &state, "here", 2, &mut here).expect("settles");
    assert!(
        asked_with(&here, "mycelium starts ")
            .iter()
            .all(|asked| asked == "mycelium starts list"),
        "starts already refused are neither refused again nor let go: {:?}",
        here.asked
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn work_started_or_thawed_while_it_stands_is_frozen_and_thawed_with_the_rest() {
    let state = scratch("hold");
    let mut here = machine();
    pause::stop(&plan(), &state, "stop-all-1", "here", 1, &mut here).expect("stops");
    here.asked.clear();
    here.units
        .push(running("1dzylj-probe.service", "jobs.slice"));
    // The jobs sorter thaws a scope by writing its cgroup, and systemd
    // goes on saying it's frozen, so what it says can't be what's frozen.
    let tended = tend(&state, 2, &mut here);
    assert_eq!(
        tended.froze,
        vec!["1dzylj-probe.service".to_owned()],
        "only what's new is added: {tended:?}"
    );
    assert_eq!(
        asked_with(&here, "--user freeze"),
        vec![format!(
            "systemctl --user freeze -- {FROZEN} 1dzylj-probe.service"
        )],
        "all of it is frozen again, systemd's frozen or not: {:?}",
        here.asked
    );
    resumed(&state, 3);
    here.asked.clear();
    tend(&state, 3, &mut here);
    assert_eq!(
        here.asked.first().map(String::as_str),
        Some(format!("systemctl --user thaw -- {FROZEN} 1dzylj-probe.service").as_str()),
        "it's thawed with the rest, once the stop is resumed: {:?}",
        here.asked
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn work_the_sorter_thaws_is_frozen_again_though_nothing_is_new() {
    let state = scratch("sorter");
    let mut here = machine();
    pause::stop(&plan(), &state, "stop-all-1", "here", 1, &mut here).expect("stops");
    here.asked.clear();
    // Every unit still reads frozen, as systemd says of a scope the sorter
    // thawed through its cgroup, and systemd 262 writes the cgroup again on
    // a second freeze.
    let tended = tend(&state, 2, &mut here);
    assert!(tended.froze.is_empty(), "nothing new is added: {tended:?}");
    assert_eq!(
        asked_with(&here, "--user freeze"),
        vec![format!("systemctl --user freeze -- {FROZEN}")],
        "what the stop froze is frozen again with nothing new: {:?}",
        here.asked
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn a_step_a_resume_cannot_take_is_tried_again_after_a_minute() {
    let state = scratch("retry");
    let mut here = machine();
    pause::stop(&plan(), &state, "stop-all-1", "here", 1, &mut here).expect("stops");
    resumed(&state, 2);
    here.refusing = Some("start -- cadence");
    let took = pause::settle(&plan(), &state, "here", 2, &mut here).expect("settles");
    assert_eq!(
        pause::said("resuming", &took, None),
        "resuming every session on here and mac; here couldn't start agents' timers \
         cadence.timer, cadence-day.timer: refused here, tried again each minute",
        "Joel is told what's left and that it's tried again"
    );
    assert_eq!(
        pause::left(&state),
        vec!["cadence.timer, cadence-day.timer stopped".to_owned()],
        "and it's read back, whoever did the undo"
    );
    here.asked.clear();
    here.refusing = None;
    tend(&state, 3, &mut here);
    assert!(
        here.asked.is_empty(),
        "it isn't tried again within the minute: {:?}",
        here.asked
    );
    // One the stop froze ends, and systemd can't thaw another.
    let other = scratch("retry-thaw");
    let mut there = machine();
    pause::stop(&plan(), &other, "stop-all-1", "here", 1, &mut there).expect("stops");
    resumed(&other, 2);
    there.units.retain(|unit| unit.id != "timed.service");
    there.stuck.push("work-1-2.scope");
    let took = pause::settle(&plan(), &other, "here", 2, &mut there).expect("settles");
    assert_eq!(
        pause::said("resuming", &took, None),
        "resuming every session on here and mac; here couldn't thaw work-1-2.scope: Failed \
         to thaw unit work-1-2.scope: Device or resource busy (exit status: 1), tried \
         again each minute",
        "work systemd can't thaw is told by name with what systemd said of it, and not \
         what it thawed beside it or what ended, which is as good as thawed, nor what \
         systemd said first, of the one that ended"
    );
    let _ = fs::remove_dir_all(&other);
    tend(&state, 2 + 60_000, &mut here);
    assert_eq!(
        here.asked,
        vec!["systemctl --user start -- cadence.timer cadence-day.timer".to_owned()],
        "only what was left is tried again"
    );
    assert!(
        pause::left(&state).is_empty(),
        "nothing's left once it's done"
    );
    here.asked.clear();
    tend(&state, 3 + 120_000, &mut here);
    assert!(
        here.asked.is_empty(),
        "and then it's done: {:?}",
        here.asked
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn a_resume_left_to_retry_lets_nothing_go_while_a_newer_stop_stands() {
    let state = scratch("retry-held");
    let mut here = machine();
    pause::stop(&plan(), &state, "stop-all-1", "here", 1, &mut here).expect("stops");
    resumed(&state, 2);
    here.refusing = Some("mycelium starts resume");
    pause::settle(&plan(), &state, "here", 2, &mut here).expect("settles");
    // The first stop's refusal still stands, so the second leaves it be.
    here.refusing = None;
    here.starts_stopped = true;
    pause::stop(&plan(), &state, "stop-all-2", "here", 3, &mut here).expect("stops again");
    here.asked.clear();
    tend(&state, 2 + 60_000, &mut here);
    assert!(
        asked_with(&here, "mycelium starts resume").is_empty()
            && asked_with(&here, "act='resume'").is_empty(),
        "agents start again mid-stop, here or on a machine the resume is sent to: {:?}",
        here.asked
    );
    let mut resuming = Machine::default();
    assert!(
        pause::settle(&plan(), &state, "here", 4, &mut resuming)
            .expect("settles")
            .is_empty(),
        "nor does a resume of the older stop: {:?}",
        resuming.asked
    );
    resumed(&state, 5);
    here.asked.clear();
    pause::settle(&plan(), &state, "here", 5, &mut here).expect("settles");
    assert_eq!(
        asked_with(&here, "mycelium starts resume"),
        vec!["mycelium starts resume".to_owned()],
        "once the newer is resumed, the older lets them go: {:?}",
        here.asked
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn a_stop_that_cannot_list_agents_work_says_so() {
    let state = scratch("unlisted");
    let mut here = Machine {
        refusing: Some("list-units"),
        ..machine()
    };
    let took = pause::stop(&plan(), &state, "stop-all-1", "here", 1, &mut here).expect("stops");
    assert_eq!(
        pause::said("stopping", &took, Some(3)),
        "stopping 3 sessions on here and mac; here couldn't list agents' timers: refused \
         here, so none is stopped until a look lists them, couldn't list agents' work: \
         refused here, so none is frozen until a look lists it",
        "Joel is told what wasn't paused, and that none of it is"
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn a_machine_running_sessions_stops_though_no_plan_names_it() {
    let state = scratch("unnamed");
    let mut here = machine();
    let unnamed = Plan {
        machines: vec![],
        ..plan()
    };
    let took = pause::stop(&unnamed, &state, "stop-all-1", "here", 1, &mut here).expect("stops");
    let reached: Vec<&str> = took.iter().map(|one| one.machine.as_str()).collect();
    assert_eq!(
        reached,
        ["here", "mac"],
        "the Mac runs a session, so it stops too"
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn a_stop_reaches_every_realm_this_machine_joins() {
    let state = scratch("realms");
    let mut here = machine();
    let realms = Plan {
        machines: vec![],
        realms: vec!["work".to_owned(), "personal".to_owned()],
        ..plan()
    };
    let took = pause::stop(&realms, &state, "stop-all-1", "here", 1, &mut here).expect("stops");
    assert_eq!(
        asked_with(&here, "mycelium starts stop"),
        vec![
            "mycelium starts stop --realm work".to_owned(),
            "mycelium starts stop --realm personal".to_owned()
        ],
        "each realm's starts are refused: {:?}",
        here.asked
    );
    let builder = asked_with(
        &here,
        "mycelium run --realm personal --need machine=builder",
    );
    assert!(
        builder.len() == 1
            && builder[0].contains("act='stop'\n")
            && builder[0].contains("realm='personal'\n"),
        "a machine running a session in the other realm is asked there: {:?}",
        here.asked
    );
    let sessions = pause::sessions(&realms, &pause::recorded(&took), &mut here);
    assert_eq!(
        pause::said("stopping", &took, sessions),
        "stopping 4 sessions on here, mac and builder",
        "sessions are counted in each realm, once, and never ended ones"
    );
    resumed(&state, 2);
    here.asked.clear();
    pause::settle(&realms, &state, "here", 2, &mut here).expect("settles");
    assert_eq!(
        asked_with(&here, "mycelium starts resume"),
        vec![
            "mycelium starts resume --realm work".to_owned(),
            "mycelium starts resume --realm personal".to_owned()
        ],
        "and let go in each: {:?}",
        here.asked
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn a_machine_a_realm_never_reached_is_named_with_that_realm() {
    let state = scratch("realm-unreached");
    let mut here = Machine {
        unreached: Some("run --realm personal --need machine=builder"),
        ..machine()
    };
    let realms = Plan {
        machines: vec![],
        realms: vec!["work".to_owned(), "personal".to_owned()],
        ..plan()
    };
    let took = pause::stop(&realms, &state, "stop-all-1", "here", 1, &mut here).expect("stops");
    let line = pause::said("stopping", &took, None);
    assert!(
        line.contains(&format!(
            "builder (in personal) couldn't stop there: {NEVER_RAN}, so its agents run on"
        )),
        "Joel is told which realm's link never reached the builder: {line}"
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn a_realm_that_cannot_list_its_sessions_hides_only_its_own_machines() {
    let state = scratch("realm-down");
    let mut here = Machine {
        refusing: Some("sessions --realm personal"),
        ..machine()
    };
    let realms = Plan {
        machines: vec![],
        realms: vec!["work".to_owned(), "personal".to_owned()],
        ..plan()
    };
    let took = pause::stop(&realms, &state, "stop-all-1", "here", 1, &mut here).expect("stops");
    let sessions = pause::sessions(&realms, &pause::recorded(&took), &mut here);
    assert_eq!(
        pause::said("stopping", &took, sessions),
        "stopping every session on here and mac; here couldn't list the sessions in \
         personal: refused here, so the machines running only those may run on",
        "the Mac, found in the realm that answers, stops, and Joel is told which didn't"
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn only_agents_places_refuse_the_stop() {
    let manager = "0::/user.slice/user-1000.slice/user@1000.service/";
    for (place, agents) in [
        ("app.slice/kitty-5-0.scope", false),
        ("app.slice/run-p1-i2.scope", false),
        ("jobs.slice/jobs-awaited.slice/work-3-4.scope", false),
        ("agents.slice/mycelium-pi-work.scope", true),
        ("jobs.slice/jobs.service", true),
        (
            "jobs.slice/jobs-work.slice/jobs-work-here.slice/work-1-2.scope",
            true,
        ),
        ("offload.slice/offload-1.scope", true),
        ("app.slice/run-u7.service", true),
        ("background.slice/pineapple.service", true),
    ] {
        assert_eq!(
            pause::agents_cgroup(&format!("{manager}{place}\n")).is_some(),
            agents,
            "{place} is taken for {}",
            if agents { "Joel's" } else { "agents'" }
        );
    }
    for outside in ["0::/\n", "0::/system.slice/sshd.service\n", ""] {
        assert_eq!(
            pause::agents_cgroup(outside),
            None,
            "{outside:?} is outside the user's manager, so it says nothing"
        );
    }
}

#[test]
fn only_a_stop_whose_record_stands_is_standing() {
    let state = scratch("stray");
    let mut here = machine();
    pause::stop(&plan(), &state, "stop-all-1", "here", 1, &mut here).expect("stops");
    fs::write(state.join("paused/stop-all-1.new"), "{\"id\":\"half").expect("a stray");
    fs::write(state.join("paused/notes.txt"), "{\"id\":\"other\"}").expect("a stray");
    assert_eq!(
        pause::stands(&state).as_deref(),
        Some("stop-all-1"),
        "stray files are passed over"
    );
    resumed(&state, 2);
    assert!(
        pause::stands(&state).is_none(),
        "a stop resumed doesn't stand, though its pause isn't undone yet"
    );
    let _ = fs::remove_dir_all(&state);
}
