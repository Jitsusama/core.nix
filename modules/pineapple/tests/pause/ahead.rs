//! What a stop does ahead of all it asks of mycelium: agents' timers
//! and work here are written down, then stopped and frozen, before any
//! node is asked a thing, so one that never answers holds none of that
//! up by its wait. And what a stop does once that is done and its record
//! can't be written again: it holds here, asks only what it could keep,
//! and says what that leaves.

use std::fs;
use std::path::{Path, PathBuf};

use pineapple::pause::{self, Plan, Runs, Took};
use serde_json::{Value, json};

use super::reach::joining;
use super::standing::tended;
use super::{FROZEN, Machine, asked_with, machine, plan, resumed, scratch};

/// The fake machine, keeping beside each thing asked of it what the
/// stop's record held as it was asked, or nothing where none was yet.
/// As it is asked what holds `blocked_at`, a folder is put in the way
/// of the record, so nothing written after that ask lands, until it is
/// asked what holds `cleared_at`, where a case names that.
struct Peeking {
    machine: Machine,
    record: PathBuf,
    held: Vec<Value>,
    blocked_at: Option<&'static str>,
    cleared_at: Option<&'static str>,
}

impl Runs for Peeking {
    fn run(&mut self, program: &Path, args: &[String]) -> Result<String, String> {
        let asked = format!("{} {}", program.to_string_lossy(), args.join(" "));
        // Only what stands ahead of a script sent to another machine is
        // weighed, so the script's own words block and clear nothing.
        let asked = asked.split(" -- sh -c ").next().unwrap_or_default();
        let way = self.record.with_extension("new");
        if self.blocked_at.is_some_and(|at| asked.contains(at)) {
            fs::create_dir_all(&way).expect("a folder in the record's way");
        }
        if self.cleared_at.is_some_and(|at| asked.contains(at)) {
            // Asked twice, it finds the way clear the second time.
            let _ = fs::remove_dir(&way);
        }
        let held = fs::read_to_string(&self.record).ok();
        let held = held.and_then(|held| serde_json::from_str(&held).ok());
        self.held.push(held.unwrap_or_default());
        self.machine.run(program, args)
    }
}

/// A stop of `realms` said under `state` on `machine`, its record
/// blocked from and until the asks `blocked` names: the machine after
/// it, with the record as each thing was asked, and how the stop was
/// taken, here first.
fn stopped(
    realms: &Plan,
    state: &Path,
    machine: Machine,
    blocked: (Option<&'static str>, Option<&'static str>),
) -> (Peeking, Vec<Took>) {
    let mut here = Peeking {
        machine,
        record: state.join("paused/stop-all-1.json"),
        held: Vec::new(),
        blocked_at: blocked.0,
        cleared_at: blocked.1,
    };
    let took = pause::stop(realms, state, "stop-all-1", "here", 1, &mut here)
        .expect("a stop that wrote down what it pauses here stops");
    (here, took)
}

/// The machine whose mycelium refuses each thing asked of it.
fn refusing() -> Machine {
    Machine {
        refusing: Some("mycelium"),
        ..machine()
    }
}

/// The machine whose mycelium never runs what is asked of the Mac.
fn unreaching() -> Machine {
    Machine {
        unreached: Some("machine=mac"),
        ..machine()
    }
}

/// How a stop's last line ends where it left something undone.
const LEFT: &str =
    "what it couldn't do is said above, and the rest holds until pineapple resume all";

#[test]
fn a_stop_stops_and_freezes_what_runs_here_ahead_of_all_it_asks_of_mycelium() {
    let rows = [
        (
            "ahead",
            machine as fn() -> Machine,
            true,
            "nothing starts until pineapple resume all",
        ),
        ("ahead-refused", refusing, false, LEFT),
        // All is done here, and only the Mac's stop is left undone.
        ("ahead-unreached", unreaching, true, LEFT),
    ];
    for (name, machine, whole, ends) in rows {
        let state = scratch(name);
        let (here, took) = stopped(&plan(), &state, machine(), (None, None));
        let (asked, held) = (&here.machine.asked, &here.held);
        let first = |words: &str| asked.iter().position(|asked| asked.starts_with(words));
        let (timers, freeze, node) = (
            first("systemctl --user stop "),
            first("systemctl --user freeze "),
            first("mycelium "),
        );
        assert!(
            timers.is_some() && freeze.is_some() && timers < node && freeze < node,
            "{name}: agents' timers are stopped and their work frozen before \
             anything is asked of mycelium, which may never answer: {asked:?}"
        );
        let at = timers.min(freeze).unwrap_or_default();
        let froze: Vec<&str> = FROZEN.split(' ').collect();
        assert_eq!(
            (
                &held[at]["timers"],
                &held[at]["froze"],
                &held[at]["unlisted"]
            ),
            (
                &json!(["cadence.timer", "cadence-day.timer"]),
                &json!(froze),
                &Value::Null
            ),
            "{name}: and both are written down as listed before either is done, so \
             a stop cut off there is still undone whole: {}",
            held[at]
        );
        assert_eq!(
            asked_with(&here.machine, " freeze ").len(),
            1,
            "{name}: the work is asked frozen once, not again after the asks: {asked:?}"
        );
        assert_eq!(
            (took[0].failed.is_empty(), pause::ends(&took)),
            (whole, ends),
            "{name}: and the last line Joel reads says nothing starts only where the \
             stop left nothing undone, here or on another machine: {took:?}"
        );
        let _ = fs::remove_dir_all(&state);
    }
}

#[test]
fn what_a_stop_couldnt_do_here_is_told_ahead_of_what_mycelium_refused() {
    let state = scratch("ahead-told");
    let (_, took) = stopped(
        &plan(),
        &state,
        Machine {
            refusing: Some("mycelium"),
            stuck: vec!["work-1-2.scope"],
            ..machine()
        },
        (None, None),
    );
    let opens: Vec<&str> = took[0]
        .failed
        .iter()
        .map(|why| why.split(':').next().unwrap_or_default())
        .collect();
    assert_eq!(
        opens,
        [
            "couldn't freeze work-1-2.scope",
            "couldn't list the sessions",
            "couldn't refuse agents' starts"
        ],
        "work systemd wouldn't freeze is told first, as it is done first: {:?}",
        took[0].failed
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn a_stop_that_cant_write_down_what_it_pauses_here_fails_with_none_of_it_done() {
    let state = scratch("ahead-unwritten");
    let mut here = Peeking {
        machine: machine(),
        record: state.join("paused/stop-all-1.json"),
        held: Vec::new(),
        blocked_at: Some("list-units"),
        cleared_at: None,
    };
    assert_eq!(
        pause::unwritten(&state, "stop-all-1"),
        "couldn't write the stop",
        "a stop with no record of its own is told as one that couldn't be written"
    );
    let stop = pause::stop(&plan(), &state, "stop-all-1", "here", 1, &mut here);
    let done = |words: &str| asked_with(&here.machine, words);
    assert_eq!(
        (
            stop.is_err(),
            done("--user stop "),
            done(" freeze "),
            done("mycelium ")
        ),
        (true, Vec::new(), Vec::new(), Vec::new()),
        "a stop whose record can't name what it pauses here fails before it stops, \
         freezes or asks a thing: {stop:?}, {:?}",
        here.machine.asked
    );
    let why = stop.expect_err("the stop fails").to_string();
    assert!(
        why.contains(
            "the stop itself is written and stands with nothing stopped or frozen, so \
             sessions park, and each look freezes agents' work once it can write that \
             down, but no other machine was asked to stop, and none is until pineapple \
             resume all ends it and a stop is said again"
        ),
        "the failure says what it leaves standing: {why}"
    );
    assert_eq!(
        (
            pause::stands(&state).as_deref(),
            pause::unwritten(&state, "stop-all-1")
        ),
        (
            Some("stop-all-1"),
            "the stop stands, but not all of it was written"
        ),
        "the stop it failed to write what it pauses for stands, as it said, so a stop \
         said again is answered as standing already, and its failure is told as one \
         that stands"
    );
    fs::remove_dir(state.join("paused/stop-all-1.new")).expect("the record's way is cleared");
    let look = tended(&plan(), &state, 2, &mut here.machine);
    assert_eq!(
        asked_with(&here.machine, " freeze ").len(),
        1,
        "a look that can write freezes agents' work, as it said: {look:?}"
    );
    resumed(&state, 3);
    tended(&plan(), &state, 4, &mut here.machine);
    assert_eq!(
        (
            pause::stands(&state),
            asked_with(&here.machine, " thaw "),
            asked_with(&here.machine, "machine=mac")
        ),
        (
            None,
            vec![format!("systemctl --user thaw -- {FROZEN}")],
            Vec::new()
        ),
        "and a resume ends it: the work the look froze is let go, and no other \
         machine was asked a thing from first to last"
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn a_stop_that_never_wrote_what_it_pauses_says_it_stands_and_that_no_look_freezes() {
    let state = scratch("ahead-unnoted");
    let way = state.join("paused/stop-all-1.new");
    fs::create_dir_all(&way).expect("a folder in the record's way");
    let mut here = machine();
    let stop = pause::stop(&plan(), &state, "stop-all-1", "here", 1, &mut here);
    let why = stop.expect_err("the stop fails").to_string();
    assert!(
        why.contains(
            "the stop itself is written and stands with nothing stopped or frozen, so \
             sessions park, and no look freezes agents' work for it and no other machine \
             was asked to stop: a stop said again does both once that can be written, and \
             pineapple resume all ends each"
        ),
        "the failure says what it leaves standing: {why}"
    );
    let standing = || {
        let stops = pineapple::resume::standing(&state.join("stops"));
        stops.into_iter().map(|stop| stop.id).collect::<Vec<_>>()
    };
    assert_eq!(
        (
            standing(),
            pause::stands(&state),
            pause::unwritten(&state, "stop-all-1"),
            here.asked.len()
        ),
        (
            vec!["stop-all-1".to_owned()],
            None,
            "the stop stands, but not all of it was written",
            0
        ),
        "its own record stands and its failure is told so, nothing says a stop on \
         everything does, and nothing was asked: {:?}",
        here.asked
    );
    fs::remove_dir(&way).expect("the record's way is cleared");
    let look = tended(&plan(), &state, 2, &mut here);
    assert_eq!(
        asked_with(&here, " freeze "),
        Vec::<String>::new(),
        "no look freezes for a stop that never wrote what it pauses, though it could \
         write now: {look:?}"
    );
    pause::stop(&plan(), &state, "stop-all-2", "here", 3, &mut here).expect("it stops");
    assert_eq!(
        (
            asked_with(&here, " freeze ").len(),
            !asked_with(&here, "machine=mac").is_empty(),
            standing().len()
        ),
        (1, true, 2),
        "a stop said again freezes and asks the other machine, and both stand: {:?}",
        here.asked
    );
    resumed(&state, 4);
    tended(&plan(), &state, 5, &mut here);
    assert_eq!(
        (standing(), asked_with(&here, " thaw ")),
        (
            Vec::<String>::new(),
            vec![format!("systemctl --user thaw -- {FROZEN}")]
        ),
        "a resume ends each: the work the second froze is let go, and the first, with \
         no record of what it paused, holds none of that back"
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn a_stops_last_line_ends_as_the_stop_was_taken_with_a_session_mid_turn_or_none() {
    let took = |machine: &str, recorded: bool, failed: &[&str]| Took {
        machine: machine.to_owned(),
        failed: failed.iter().map(|why| (*why).to_owned()).collect(),
        recorded,
        reached: true,
        realm: None,
    };
    let whole = [took("here", true, &[]), took("mac", true, &[])];
    let part = [took("here", true, &["couldn't freeze jobs.service"])];
    let unkept = [
        took("here", true, &[]),
        took("mac", false, &["couldn't stop there"]),
    ];
    let there = ", the other machines' sessions park there and start no more";
    let mid = "still mid-turn after a minute, its writes refused";
    let held = "nothing starts until pineapple resume all";
    for (name, parked, left, took, line) in [
        (
            "parked",
            2,
            0,
            &whole[..],
            format!("2 parked here{there}; {held}\n"),
        ),
        (
            "mid-turn",
            1,
            2,
            &whole[..],
            format!("1 parked here, 2 {mid}{there}; {held}\n"),
        ),
        (
            "parked-left",
            3,
            0,
            &part[..],
            format!("3 parked here; {LEFT}\n"),
        ),
        (
            "mid-turn-left",
            0,
            1,
            &part[..],
            format!("0 parked here, 1 {mid}; {LEFT}\n"),
        ),
        (
            "unkept-there",
            2,
            0,
            &unkept[..],
            format!("2 parked here; {LEFT}\n"),
        ),
    ] {
        assert_eq!(
            pause::last(parked, left, "here", took),
            line,
            "{name}: the line ends on what the stop left whether or not a session is \
             still mid-turn, and names the other machines only where one keeps the stop"
        );
    }
}

/// What Joel is told where the record couldn't name the machines a
/// stop asks, up to why.
const UNASKED: &str = "couldn't note which machines it asks, so no other machine was asked to \
                       stop, and none is until a resume and a new stop";

/// What he is told where it couldn't name the realms whose starts the
/// stop refuses.
const OPEN: &str = "couldn't note whose starts it refuses, so agents' starts weren't refused, \
                    and a look asks to refuse those mycelium lists open in about a minute \
                    at most, once it can note them";

/// What he is told where it couldn't name the realms that took it.
const WIDE: &str = "couldn't note which starts it refused, so a resume lets each realm it \
                    asked start, those it said it leaves too";

/// What he is told where it couldn't name the machines the stop reached.
const UNREACHED: &str =
    "couldn't note which machines it reached, so each is resumed until it can be";

/// What a stop whose record couldn't be written from one ask of
/// mycelium to another, or on, is held to: what it says of that, whether
/// agents' starts were asked refused and the Mac asked to stop, the
/// machines the record named as agents' starts were first listed, which
/// is none where the machines' first note failed, the machines and
/// starts the record names after, and when a look while
/// it stands refuses the starts it left open, where it left them: the
/// next where a note of the stop's landed after, and else the first a
/// minute on, none inside the minute asking.
struct Unkept {
    name: &'static str,
    plan: fn() -> Plan,
    machine: fn() -> Machine,
    blocked: (&'static str, Option<&'static str>),
    said: &'static [&'static str],
    refused: bool,
    reached: bool,
    noted: usize,
    machines: usize,
    starts: &'static [&'static str],
    look: Option<u64>,
}

/// The plan, joining two realms: one whose node takes a hold of its
/// starts, and one whose node refuses it.
fn late() -> Plan {
    Plan {
        realms: vec!["work".to_owned(), "late".to_owned()],
        ..plan()
    }
}

/// The plan with no other machine named.
fn lone() -> Plan {
    joining(&[])
}

/// The machine with agents' starts refused before the stop.
fn held() -> Machine {
    Machine {
        starts_stopped: true,
        ..machine()
    }
}

/// The machine with agents' starts refused before the stop, whose
/// mycelium lists no sessions, so that it names no other machine.
fn alone() -> Machine {
    Machine {
        refusing: Some("mycelium sessions"),
        ..held()
    }
}

/// The machine whose mycelium lists no sessions, so that it names no
/// other machine, with agents' starts standing open.
fn solo() -> Machine {
    Machine {
        refusing: Some("mycelium sessions"),
        ..machine()
    }
}

const UNKEPT: [Unkept; 11] = [
    // The machines' note fails and the starts' lands, carrying it.
    Unkept {
        name: "unkept-machines-once",
        plan,
        machine,
        blocked: ("mycelium sessions", Some("mycelium starts list")),
        said: &[],
        refused: true,
        reached: true,
        noted: 0,
        machines: 1,
        starts: &[""],
        look: None,
    },
    // It fails where no starts stand open, so only its second try lands.
    Unkept {
        name: "unkept-machines-again",
        plan,
        machine: held,
        blocked: ("mycelium sessions", Some("mycelium starts list")),
        said: &[],
        refused: false,
        reached: true,
        noted: 0,
        machines: 1,
        starts: &[],
        look: None,
    },
    // The machines' note fails, the starts' lands and carries it, and
    // none lands after, so the Mac is asked on the starts' note alone.
    // The words cut short block at the sessions' ask, clear at the
    // starts' list, and block again at the starts' hold.
    Unkept {
        name: "unkept-machines-carried",
        plan,
        machine,
        blocked: ("mycelium s", Some("mycelium starts list")),
        said: &[WIDE, UNREACHED],
        refused: true,
        reached: true,
        noted: 0,
        machines: 1,
        starts: &[""],
        look: None,
    },
    // Both its tries fail where no starts stand open, so none is asked.
    Unkept {
        name: "unkept-machines-alone",
        plan,
        machine: held,
        blocked: ("mycelium sessions", None),
        said: &[UNASKED],
        refused: false,
        reached: false,
        noted: 0,
        machines: 0,
        starts: &[],
        look: None,
    },
    Unkept {
        name: "unkept-starts-once",
        plan,
        machine,
        blocked: ("mycelium starts list", Some("machine=mac")),
        said: &[OPEN],
        refused: false,
        reached: true,
        noted: 1,
        machines: 1,
        starts: &[],
        look: Some(2),
    },
    Unkept {
        name: "unkept-machines",
        plan,
        machine,
        blocked: ("mycelium sessions", None),
        said: &[OPEN, UNASKED],
        refused: false,
        reached: false,
        noted: 0,
        machines: 0,
        starts: &[],
        look: Some(60_002),
    },
    Unkept {
        name: "unkept-starts",
        plan,
        machine,
        blocked: ("mycelium starts list", None),
        said: &[OPEN, UNREACHED],
        refused: false,
        reached: true,
        noted: 1,
        machines: 1,
        starts: &[],
        look: Some(60_002),
    },
    Unkept {
        name: "unkept-refused",
        plan,
        machine,
        blocked: ("mycelium starts stop", None),
        said: &[WIDE, UNREACHED],
        refused: true,
        reached: true,
        noted: 1,
        machines: 1,
        starts: &[""],
        look: None,
    },
    // The note of which took it fails and the machines' last one lands,
    // where one realm's node refused the hold and would be forgotten.
    Unkept {
        name: "unkept-refused-once",
        plan: late,
        machine,
        blocked: ("mycelium starts stop", Some("machine=mac")),
        said: &["couldn't refuse agents' starts in late", WIDE],
        refused: true,
        reached: true,
        noted: 1,
        machines: 1,
        starts: &["work", "late"],
        look: None,
    },
    // The starts' note fails where no other machine is named, so no
    // note of the stop's comes after it.
    Unkept {
        name: "unkept-starts-alone",
        plan: lone,
        machine: solo,
        blocked: ("mycelium starts list", None),
        said: &["couldn't list the sessions", OPEN],
        refused: false,
        reached: false,
        noted: 0,
        machines: 0,
        starts: &[],
        look: Some(60_002),
    },
    // Nothing to note: no other machine, and no starts standing open.
    Unkept {
        name: "unkept-nothing",
        plan: lone,
        machine: alone,
        blocked: ("mycelium sessions", None),
        said: &["couldn't list the sessions"],
        refused: false,
        reached: false,
        noted: 0,
        machines: 0,
        starts: &[],
        look: None,
    },
];

/// A look at `row`'s stop of `realms` while it stands, at the time the
/// row names, held to refusing the starts the stop left open: when it
/// was, or the stop's own time where the row names no look.
fn looked(row: &Unkept, realms: &Plan, state: &Path, here: &mut Machine) -> u64 {
    let Some(at) = row.look else {
        return 1;
    };
    if at > 60_000 {
        tended(realms, state, 2, here);
        assert_eq!(
            asked_with(here, "mycelium starts stop"),
            Vec::<String>::new(),
            "{}: a look inside the minute asks nothing of agents' starts, the record \
             in place saying they were asked at the stop",
            row.name
        );
    }
    tended(realms, state, at, here);
    let kept = super::json(&state.join("paused/stop-all-1.json"));
    assert_eq!(
        (
            asked_with(here, "mycelium starts stop").len(),
            asked_with(here, "machine=mac"),
            &kept["starts"],
        ),
        (1, Vec::new(), &json!([""])),
        "{}: a look at {at} refuses the starts the stop left open and notes them, and \
         asks no other machine: {:?}",
        row.name,
        here.asked
    );
    at
}

/// Holds the record in place at each of `row`'s stop's asks on `here`
/// to what the row says of it. An ask is weighed by what stands ahead
/// of a script sent to another machine, as [`Peeking`] weighs it.
fn named_as_asked(row: &Unkept, here: &Peeking) {
    let first = |words: &str| {
        let ahead = |asked: &String| {
            asked
                .split(" -- sh -c ")
                .next()
                .is_some_and(|ask| ask.contains(words))
        };
        here.machine.asked.iter().position(ahead)
    };
    let machines = |held: &Value| held["machines"].as_array().map_or(0, Vec::len);
    assert_eq!(
        (
            first("machine=mac").map(|at| &here.held[at]["machines"][0]["asked"]),
            first("mycelium starts stop").map(|at| &here.held[at]["starts"]),
            first("mycelium starts list").map(|at| machines(&here.held[at])),
        ),
        (
            row.reached.then_some(&json!(true)),
            row.refused.then_some(&json!(row.starts)),
            Some(row.noted)
        ),
        "{}: the record in place as the Mac and as agents' starts were first asked \
         named each as asked, and as the starts were first listed it named the \
         machines only where their first note landed: {:?}",
        row.name,
        here.held
    );
}

#[test]
fn a_stop_whose_record_cant_be_written_once_it_froze_holds_here_and_says_what_it_left() {
    for row in UNKEPT {
        let name = row.name;
        let state = scratch(name);
        let realms = (row.plan)();
        let (mut here, took) = stopped(
            &realms,
            &state,
            Machine {
                stuck: vec!["work-1-2.scope"],
                ..(row.machine)()
            },
            (Some(row.blocked.0), row.blocked.1),
        );
        let opens: Vec<&str> = took[0]
            .failed
            .iter()
            .map(|why| why.split(':').next().unwrap_or_default())
            .collect();
        let mut said = vec!["couldn't freeze work-1-2.scope"];
        said.extend(row.said);
        assert_eq!(
            (opens, pause::ends(&took)),
            (said, LEFT),
            "{name}: the stop isn't failed, and says after what it couldn't freeze only \
             what it left unasked for want of a record, its last line ending on what \
             this machine couldn't do whatever another took whole: {:?}",
            took[0].failed
        );
        named_as_asked(&row, &here);
        assert_eq!(
            (
                !asked_with(&here.machine, "mycelium starts stop").is_empty(),
                !asked_with(&here.machine, "machine=mac").is_empty(),
                asked_with(&here.machine, " freeze ").len(),
            ),
            (row.refused, row.reached, 1),
            "{name}: only what the record names is asked, and the work is asked frozen \
             all the same: {:?}",
            here.machine.asked
        );
        let kept = super::json(&here.record);
        let froze: Vec<&str> = FROZEN.split(' ').collect();
        assert_eq!(
            (
                &kept["froze"],
                kept["machines"].as_array().map(Vec::len),
                &kept["starts"],
                pause::stands(&state).as_deref(),
            ),
            (
                &json!(froze),
                Some(row.machines),
                &json!(row.starts),
                Some("stop-all-1")
            ),
            "{name}: the record in place names the work frozen and each machine and \
             realm asked, and the stop stands: {kept}"
        );
        let _ = fs::remove_dir(here.record.with_extension("new"));
        here.blocked_at = None;
        here.machine.stuck.clear();
        let at = looked(&row, &realms, &state, &mut here.machine);
        resumed(&state, at + 1);
        tended(&realms, &state, at + 2, &mut here.machine);
        assert_eq!(
            (
                asked_with(&here.machine, " thaw "),
                asked_with(&here.machine, "--user start ").len(),
                asked_with(&here.machine, "mycelium starts resume").len(),
                !asked_with(&here.machine, "machine=mac").is_empty(),
            ),
            (
                vec![format!("systemctl --user thaw -- {FROZEN}")],
                1,
                row.starts.len().max(usize::from(row.look.is_some())),
                row.reached
            ),
            "{name}: and a resume undoes all that was done and nothing that wasn't: {:?}",
            here.machine.asked
        );
        let _ = fs::remove_dir_all(&state);
    }
}
