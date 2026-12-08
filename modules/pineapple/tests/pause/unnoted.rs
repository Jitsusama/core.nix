//! What a standing stop asks of agents' starts where its record can't
//! be written: the realms the record names already are asked refused
//! all the same, each minute by what the daemon holds from look to
//! look, and no other realm is.

use std::fs;
use std::path::Path;

use pineapple::pause::{self, Plan, Runs, Tending};

use super::reach::joining;
use super::standing::{Blocked, whys};
use super::{FORKS, Machine, asked_with, json, machine, resumed, scratch};

/// The journal's lines for a look at `at` by the one `tending`, after
/// something let the starts of each realm of `let_go` go.
fn looked(
    tending: &mut Tending,
    realms: &Plan,
    state: &Path,
    at: u64,
    let_go: &[&str],
    here: &mut Machine,
) -> Vec<String> {
    let _held = FORKS
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    here.asked.clear();
    for realm in let_go {
        here.held.remove(*realm);
    }
    tending.tend(realms, state, "here", at, here)
}

const UNNOTED: &str = "<4>couldn't note that agents' starts are asked refused again, so only \
                       those the stop's record names already are asked: ";
const WRITTEN: &str = "what a stop notes of agents' starts can be written again";
const OTHERS: &str = "; where others stand open agents may start through the stop, and the \
                      note is tried again at each look; told again hourly while it fails the \
                      same way, line 1 of at most 4 in the last hour";

#[test]
fn a_record_that_cant_be_written_has_the_starts_it_names_refused_again_each_minute() {
    let state = scratch("unnoted-named");
    let mut here = machine();
    // The stop refuses the one realm's starts, and the other's node
    // refuses its hold, so the record names the one.
    let realms = joining(&["work", "late"]);
    pause::stop(&realms, &state, "stop-all-1", "here", 1, &mut here).expect("stops");
    let record = state.join("paused/stop-all-1.json");
    assert_eq!(
        json(&record)["starts"],
        serde_json::json!(["work"]),
        "the stop keeps the realm whose starts it refused"
    );
    fs::create_dir_all(state.join("paused/stop-all-1.new")).expect("a folder in the way");
    let mut tending = Tending::default();
    let asks = |here: &Machine| asked_with(here, "mycelium starts");
    let again = [
        "mycelium starts list --realm work",
        "mycelium starts list --realm late",
        "mycelium starts stop --realm work",
    ];
    let first = looked(&mut tending, &realms, &state, 60_001, &["work"], &mut here);
    assert!(
        asks(&here) == again
            && first.len() == 2
            && first[0] == "refused agents' starts again in work, open while a stop stands"
            && first[1].starts_with(UNNOTED)
            && first[1].ends_with(OTHERS),
        "a realm the record names is asked refused though nothing can be noted, as its \
         resume lets it go already, and one it doesn't name is left unasked and told \
         as that: {:?} {first:?}",
        asks(&here)
    );
    for at in [60_003, 120_000] {
        let waiting = looked(&mut tending, &realms, &state, at, &["work"], &mut here);
        assert!(
            asks(&here).is_empty() && waiting.is_empty(),
            "a look at {at}, within the minute, asks nothing of starts though the record \
             holds no time of the ask, and tells nothing again: {:?} {waiting:?}",
            asks(&here)
        );
    }
    // A minute on, and then at once after a clock stepped back.
    for at in [120_001, 90_000] {
        let minute = looked(&mut tending, &realms, &state, at, &["work"], &mut here);
        assert!(
            asks(&here) == again && minute.iter().all(|line| !line.starts_with(UNNOTED)),
            "a look at {at} asks them again, the note's failure told already: {:?} {minute:?}",
            asks(&here)
        );
    }
    assert!(
        json(&record)["starts"] == serde_json::json!(["work"])
            && json(&record)["starts_asked"] == 1,
        "the folder in the way held, so the record is as the stop wrote it and paced \
         none of those looks: {}",
        json(&record)
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn a_look_that_keeps_nothing_between_looks_asks_named_starts_at_each() {
    let state = scratch("unnoted-unminded");
    let mut here = machine();
    let realms = joining(&["work"]);
    pause::stop(&realms, &state, "stop-all-1", "here", 1, &mut here).expect("stops");
    fs::create_dir_all(state.join("paused/stop-all-1.new")).expect("a folder in the way");
    for at in [60_001, 60_003] {
        here.held.remove("work");
        let tended = super::standing::tended(&realms, &state, at, &mut here);
        assert!(
            tended.refused == ["work"] && tended.asked_starts,
            "a tend alone holds no time of the ask, so at {at} it asks: {:?}",
            here.asked
        );
    }
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn a_realm_found_open_that_cant_be_kept_leaves_those_the_record_names_asked() {
    let state = scratch("unnoted-unkept");
    let realms = joining(&["work", "late"]);
    let mut here = Blocked {
        machine: machine(),
        way: state.join("paused/stop-all-1.new"),
        at: "starts list",
    };
    pause::stop(&realms, &state, "stop-all-1", "here", 1, &mut here.machine).expect("stops");
    here.machine.late_takes = true;
    here.machine.held.remove("work");
    here.machine.asked.clear();
    let unkept = {
        let _held = FORKS
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        pause::tend(&realms, &state, "here", 60_001, &mut here).expect("tends")
    };
    let told = whys(&unkept);
    assert!(
        asked_with(&here.machine, "mycelium starts stop") == ["mycelium starts stop --realm work"]
            && unkept.refused == ["work"]
            && told.len() == 1
            && told[0].starts_with(
                "couldn't note that agents' starts are asked refused again, so only those \
                 the stop's record names already are asked: "
            )
            && told[0].ends_with(
                "; where others stand open agents may start through the stop, and they are \
                 listed again in a minute"
            ),
        "the realm the record names is asked refused, and the one it couldn't keep isn't, \
         though its node would take the hold: {:?} {told:?}",
        here.machine.asked
    );
    let record = json(&state.join("paused/stop-all-1.json"));
    assert!(
        record["starts"] == serde_json::json!(["work"]) && record["starts_asked"] == 60_001,
        "the record holds when it was asked, and with the folder in its way since, \
         nothing more: {record}"
    );
    let _ = fs::remove_dir_all(&state);
}

/// The stand-in machine, where something lets the realm `work`'s
/// starts go ahead of each list of them.
struct LetGo(Machine);

impl Runs for LetGo {
    fn run(&mut self, program: &Path, args: &[String]) -> Result<String, String> {
        if args.join(" ") == "starts list --realm work" {
            self.0.held.remove("work");
        }
        self.0.run(program, args)
    }
}

#[test]
fn a_realm_left_unasked_beside_one_asked_isnt_told_as_refused_by_a_stop_before() {
    const OPEN: &str = r#"{"Ok":{"Starts":{"stopped":false,"newest":[]}}}"#;
    const HELD: &str = r#"{"Ok":{"Starts":{"stopped":true,"newest":[]}}}"#;
    let state = scratch("unnoted-beside");
    let realms = joining(&["reads", "work"]);
    let mut here = LetGo(machine());
    pause::stop(&realms, &state, "stop-all-1", "here", 1, &mut here.0).expect("stops");
    pause::stop(&realms, &state, "stop-all-2", "here", 2, &mut here.0).expect("stops again");
    // The second stop's record names the one realm and takes nothing
    // more; each realm's starts are let go ahead of each stop's list.
    let record = state.join("paused/stop-all-2.json");
    let mut names_one = json(&record);
    names_one["starts"] = serde_json::json!(["work"]);
    fs::write(&record, names_one.to_string()).expect("a record naming one realm");
    fs::create_dir_all(state.join("paused/stop-all-2.new")).expect("a folder in the way");
    here.0.says.insert("list", vec![OPEN.to_owned()]);
    here.0.says.insert("stop", vec![HELD.to_owned()]);
    here.0.asked.clear();
    let look = {
        let _held = FORKS
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        pause::tend(&realms, &state, "here", 60_003, &mut here).expect("tends")
    };
    let stops = asked_with(&here.0, "mycelium starts stop");
    assert!(
        stops
            == [
                "mycelium starts stop --realm reads",
                "mycelium starts stop --realm work",
                "mycelium starts stop --realm work",
            ]
            && look.refused == ["work"]
            && whys(&look).len() == 1,
        "the first stop's ask refuses both, and the second's, which can't be noted, lists \
         both open again and asks only the one its record names: the other stands open \
         with no ask after, so it isn't told as refused: {stops:?} {:?} {:?}",
        look.refused,
        whys(&look)
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn two_stops_whose_records_cant_be_written_are_each_asked_by_a_minute_of_their_own() {
    let state = scratch("unnoted-two");
    let mut here = machine();
    here.late_takes = true;
    let realms = joining(&["work", "late"]);
    // Each stop's record names one realm, and neither can be written.
    let named = [("stop-all-1", 1, "work"), ("stop-all-2", 2, "late")];
    for (id, at, _) in named {
        pause::stop(&realms, &state, id, "here", at, &mut here).expect("stops");
    }
    for (id, _, realm) in named {
        let record = state.join(format!("paused/{id}.json"));
        let mut names_one = json(&record);
        names_one["starts"] = serde_json::json!([realm]);
        fs::write(&record, names_one.to_string()).expect("a record naming one realm");
        fs::create_dir_all(state.join(format!("paused/{id}.new"))).expect("a folder in the way");
    }
    let mut tending = Tending::default();
    let each = [
        "mycelium starts stop --realm work",
        "mycelium starts stop --realm late",
    ];
    for (at, asks) in [
        (60_003, true),
        (60_005, false),
        (120_002, false),
        (120_004, true),
    ] {
        looked(&mut tending, &realms, &state, at, &each_realm(), &mut here);
        let want: &[&str] = if asks { &each } else { &[] };
        assert!(
            asked_with(&here, "mycelium starts stop") == want,
            "at {at} each stop's own realm is asked refused in one look, and neither \
             within the minute after, the one stop's ask not counted as the other's: {:?}",
            here.asked
        );
    }
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn a_stop_whose_note_takes_leaves_the_minute_of_one_beside_it_that_cant_be_written() {
    let state = scratch("unnoted-beside-written");
    let mut here = machine();
    here.late_takes = true;
    let realms = joining(&each_realm());
    pause::stop(&realms, &state, "stop-all-1", "here", 1, &mut here).expect("stops");
    pause::stop(&realms, &state, "stop-all-2", "here", 30_000, &mut here).expect("stops again");
    // The second stop's record names the one realm and can't be written.
    let record = state.join("paused/stop-all-2.json");
    let mut names_one = json(&record);
    names_one["starts"] = serde_json::json!(["late"]);
    fs::write(&record, names_one.to_string()).expect("a record naming one realm");
    fs::create_dir_all(state.join("paused/stop-all-2.new")).expect("a folder in the way");
    let mut tending = Tending::default();
    let asks = |here: &Machine| asked_with(here, "mycelium starts");
    let lists = [
        "mycelium starts list --realm work",
        "mycelium starts list --realm late",
    ];
    let written = [lists[0], lists[1], STOP_WORK, STOP_LATE];
    let unwritten = [lists[0], lists[1], STOP_LATE];
    looked(
        &mut tending,
        &realms,
        &state,
        60_001,
        &each_realm(),
        &mut here,
    );
    assert!(
        asks(&here) == written,
        "the first stop, whose note takes, asks each realm, and the second waits out the \
         minute its record holds: {:?}",
        asks(&here)
    );
    let told = looked(
        &mut tending,
        &realms,
        &state,
        90_000,
        &each_realm(),
        &mut here,
    );
    assert!(
        asks(&here) == unwritten && told.iter().any(|line| line.starts_with(UNNOTED)),
        "the second, whose note fails, asks the realm it names, and is told: {:?} {told:?}",
        asks(&here)
    );
    let beside = looked(
        &mut tending,
        &realms,
        &state,
        120_001,
        &each_realm(),
        &mut here,
    );
    assert!(
        asks(&here) == written && !beside.contains(&WRITTEN.to_owned()),
        "the first's note takes again and it asks each realm; the second, half way \
         through its own minute, lists nothing, its time not forgotten with the first's, \
         and its record's failure is still answered, so a look that lists for the first \
         doesn't say such notes can be written again: {:?} {beside:?}",
        asks(&here)
    );
    looked(
        &mut tending,
        &realms,
        &state,
        150_000,
        &each_realm(),
        &mut here,
    );
    assert!(
        asks(&here) == unwritten,
        "and the second asks again as its own minute ends: {:?}",
        asks(&here)
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn a_resume_straight_after_an_unnoted_ask_leaves_no_hold_behind() {
    let state = scratch("unnoted-resumed");
    let mut here = machine();
    let realms = joining(&each_realm());
    pause::stop(&realms, &state, "stop-all-1", "here", 1, &mut here).expect("stops");
    // The other realm's node refused the stop's hold, so the record
    // names the one, and takes a hold from here on.
    here.late_takes = true;
    let way = state.join("paused/stop-all-1.new");
    fs::create_dir_all(&way).expect("a folder in the way");
    let mut tending = Tending::default();
    looked(&mut tending, &realms, &state, 60_001, &["work"], &mut here);
    assert!(
        asked_with(&here, "mycelium starts")
            == [
                "mycelium starts list --realm work",
                "mycelium starts list --realm late",
                STOP_WORK
            ]
            && here.held.iter().eq(["work"]),
        "the unnoted look lists both realms, each standing open, and asks the one the \
         record names, which holds again: {:?} {:?}",
        here.asked,
        here.held
    );
    fs::remove_dir(&way).expect("the way cleared");
    resumed(&state, 61_000);
    here.asked.clear();
    pause::settle(&realms, &state, "here", 61_000, &mut here).expect("settles");
    assert!(
        asked_with(&here, "mycelium starts resume") == ["mycelium starts resume --realm work"]
            && here.held.is_empty(),
        "the resume lets go the one realm the record names, and the unnoted ask held no \
         other, though one stood open whose node would take a hold: one held there \
         would be left held, no record naming it: {:?} {:?}",
        here.asked,
        here.held
    );
    let _ = fs::remove_dir_all(&state);
}

const STOP_WORK: &str = "mycelium starts stop --realm work";
const STOP_LATE: &str = "mycelium starts stop --realm late";

/// Both realms of the cases here.
fn each_realm() -> [&'static str; 2] {
    ["work", "late"]
}

#[test]
fn an_unwritten_look_that_finds_nothing_open_waits_its_minute_all_the_same() {
    let state = scratch("unnoted-shut");
    let mut here = machine();
    let realms = joining(&["work"]);
    pause::stop(&realms, &state, "stop-all-1", "here", 1, &mut here).expect("stops");
    fs::create_dir_all(state.join("paused/stop-all-1.new")).expect("a folder in the way");
    let mut tending = Tending::default();
    let asks = |here: &Machine| asked_with(here, "mycelium starts");
    looked(&mut tending, &realms, &state, 60_001, &[], &mut here);
    assert!(
        asks(&here) == ["mycelium starts list --realm work"],
        "the realm the record names is listed, and stands refused: {:?}",
        asks(&here)
    );
    looked(&mut tending, &realms, &state, 60_003, &["work"], &mut here);
    assert!(
        asks(&here).is_empty(),
        "a look that listed and found nothing open is minded as one that asked, so \
         nothing is listed again within its minute: {:?}",
        asks(&here)
    );
    looked(&mut tending, &realms, &state, 120_001, &["work"], &mut here);
    assert!(
        asks(&here)
            == [
                "mycelium starts list --realm work",
                "mycelium starts stop --realm work"
            ],
        "and a minute on the realm, let go since, is asked refused: {:?}",
        asks(&here)
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn a_record_that_takes_again_is_asked_at_once_and_its_resume_lets_go_what_it_names() {
    let state = scratch("unnoted-taken");
    let mut here = machine();
    let realms = joining(&each_realm());
    pause::stop(&realms, &state, "stop-all-1", "here", 1, &mut here).expect("stops");
    // The other realm's node, which refused the stop's hold, takes one
    // from here on, so a look that can keep it does.
    here.late_takes = true;
    let way = state.join("paused/stop-all-1.new");
    let record = state.join("paused/stop-all-1.json");
    let mut tending = Tending::default();
    let stops = |here: &Machine| asked_with(here, "mycelium starts stop");
    fs::create_dir_all(&way).expect("a folder in the way");
    looked(&mut tending, &realms, &state, 60_001, &["work"], &mut here);
    assert!(
        stops(&here) == ["mycelium starts stop --realm work"],
        "unwritten, only the realm the record names is asked: {:?}",
        here.asked
    );
    fs::remove_dir(&way).expect("the way cleared");
    let taken = looked(&mut tending, &realms, &state, 60_003, &["work"], &mut here);
    assert!(
        stops(&here)
            == [
                "mycelium starts stop --realm work",
                "mycelium starts stop --realm late"
            ]
            && taken.contains(&WRITTEN.to_owned())
            && json(&record)["starts_asked"] == 60_003
            && json(&record)["starts"] == serde_json::json!(["work", "late"]),
        "a look whose note takes asks at once, under a minute after the unnoted ask, \
         each realm open, keeps the one the unnoted ask left open, and says the note's \
         failing ended: {:?} {taken:?} {}",
        here.asked,
        json(&record)
    );
    // The clock steps back a moment and the record can't be written
    // again: the time it holds is ahead, so it doesn't wait, and the
    // unnoted ask before it is forgotten, so that doesn't either.
    fs::create_dir_all(&way).expect("a folder in the way again");
    looked(
        &mut tending,
        &realms,
        &state,
        60_002,
        &each_realm(),
        &mut here,
    );
    assert!(
        stops(&here) == [STOP_WORK, STOP_LATE],
        "an unnoted ask from before a note took holds back no ask after it, and both \
         realms the record names by now are asked: {:?}",
        here.asked
    );
    fs::remove_dir(&way).expect("the way cleared again");
    resumed(&state, 200_000);
    here.asked.clear();
    pause::settle(&realms, &state, "here", 200_000, &mut here).expect("settles");
    assert!(
        asked_with(&here, "mycelium starts resume")
            == [
                "mycelium starts resume --realm work",
                "mycelium starts resume --realm late"
            ]
            && here.held.is_empty(),
        "the resume lets go each realm the record names, which is all an unwritten ask \
         refused, so no hold is left: {:?} {:?}",
        here.asked,
        here.held
    );
    let _ = fs::remove_dir_all(&state);
}
