//! What holds a stop on everything while it stands: agents' starts its
//! node refused to hold, or that were let go since, asked again each
//! minute, and each kept with what the stop paused before it is asked.

use std::fs;
use std::path::{Path, PathBuf};

use pineapple::pause::{self, Plan, Runs, Tended, Tending, Unheld};
use serde_json::Value;

use super::reach::joining;
use super::{FORKS, Machine, asked_with, json, machine, plan, resumed, scratch};

/// Tends `realms`' stop at `at`, as `pineapple serve` does each look.
pub(super) fn tended(realms: &Plan, state: &Path, at: u64, here: &mut Machine) -> Tended {
    let _held = FORKS
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    here.asked.clear();
    pause::tend(realms, state, "here", at, here).expect("tends")
}

/// What Joel is told of each thing a tend couldn't hold.
pub(super) fn whys(tended: &Tended) -> Vec<&str> {
    tended.unheld.iter().map(|one| one.why.as_str()).collect()
}

#[test]
fn a_hold_on_starts_refused_at_the_stop_is_asked_again_each_minute_while_it_stands() {
    let state = scratch("starts-asked-again");
    let mut here = machine();
    let realms = joining(&["work", "late"]);
    pause::stop(&realms, &state, "stop-all-1", "here", 1, &mut here).expect("stops");
    let paused = json(&state.join("paused/stop-all-1.json"));
    assert_eq!(
        paused["starts"],
        serde_json::json!(["work"]),
        "the stop couldn't refuse the realm's starts: {paused}"
    );
    let soon = tended(&realms, &state, 60_000, &mut here);
    assert!(
        asked_with(&here, "mycelium starts").is_empty()
            && soon.unheld.is_empty()
            && !soon.asked_starts,
        "within the minute nothing is asked of the starts again, and the tend says so: {:?}",
        here.asked
    );
    assert_eq!(
        soon.stood,
        ["stop-all-1"],
        "a look between two asks still names the stop standing, or each would start \
         what the journal is told afresh"
    );
    let refused = tended(&realms, &state, 60_001, &mut here);
    assert_eq!(
        asked_with(&here, "mycelium starts"),
        [
            "mycelium starts list --realm work",
            "mycelium starts list --realm late",
            "mycelium starts stop --realm late",
            "mycelium starts list --realm late",
        ],
        "a minute after the stop each realm's starts are looked at, and those open asked \
         refused again"
    );
    assert_eq!(
        (refused.refused.len(), refused.unheld),
        (
            0,
            vec![Unheld {
                what: "starts in late".to_owned(),
                why: "couldn't refuse agents' starts in late: the starts' stop couldn't be \
                      changed: read-only; agents may start there through the stop, and they \
                      are asked again each minute"
                    .to_owned()
            }]
        ),
        "a node that still refuses is told, with what that leaves open"
    );
    assert!(
        refused.asked_starts,
        "and the tend says it asked, so a later one with none failing reads as refused"
    );
    assert_eq!(
        json(&state.join("paused/stop-all-1.json"))["starts"],
        serde_json::json!(["work"]),
        "and its realm forgotten again, as at the stop, so its resume has nothing to ask"
    );
    here.late_takes = true;
    let waits = tended(&realms, &state, 120_000, &mut here);
    assert!(
        waits.refused.is_empty() && asked_with(&here, "mycelium starts").is_empty(),
        "the next ask waits its minute from the last: {:?}",
        here.asked
    );
    let took = tended(&realms, &state, 120_001, &mut here);
    assert_eq!(
        (took.refused, took.unheld.len()),
        (vec!["late".to_owned()], 0),
        "once its node takes the hold the realm is refused, and said to be"
    );
    let paused = json(&state.join("paused/stop-all-1.json"));
    assert_eq!(
        paused["starts"],
        serde_json::json!(["work", "late"]),
        "and kept with what the stop paused: {paused}"
    );
    resumed(&state, 200_000);
    here.asked.clear();
    pause::settle(&realms, &state, "here", 200_000, &mut here).expect("settles");
    assert!(
        asked_with(&here, "mycelium starts resume --realm late").len() == 1
            && here.held.is_empty()
            && pause::left(&state).is_empty(),
        "so its resume lets it go with the rest: {:?}",
        here.asked
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn starts_let_go_while_a_stop_stands_are_refused_again_and_let_go_by_its_resume() {
    let state = scratch("starts-reopened");
    let mut here = Machine {
        starts_stopped: true,
        ..machine()
    };
    pause::stop(&plan(), &state, "stop-all-1", "here", 1, &mut here).expect("stops");
    let kept = tended(&plan(), &state, 60_001, &mut here);
    assert!(
        kept.refused.is_empty() && asked_with(&here, "mycelium starts stop").is_empty(),
        "starts Joel refused before the stop are left as they stand: {:?}",
        here.asked
    );
    // Joel lets them go by hand, though his stop on everything stands.
    here.starts_stopped = false;
    let again = tended(&plan(), &state, 120_001, &mut here);
    assert_eq!(
        (
            again.refused,
            asked_with(&here, "mycelium starts stop").len()
        ),
        (vec![String::new()], 1),
        "starts open while the stop stands are refused, whoever let them go"
    );
    let paused = json(&state.join("paused/stop-all-1.json"));
    assert_eq!(
        paused["starts"],
        serde_json::json!([""]),
        "and are now the stop's to let go: {paused}"
    );
    resumed(&state, 200_000);
    pause::settle(&plan(), &state, "here", 200_000, &mut here).expect("settles");
    assert!(
        here.held.is_empty(),
        "as its resume does, since Joel last let them go"
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn a_stop_kept_before_stops_noted_when_starts_were_asked_is_asked_at_once() {
    let state = scratch("starts-asked-older");
    let mut here = machine();
    let realms = joining(&["late"]);
    pause::stop(&realms, &state, "stop-all-1", "here", 1_000_000, &mut here).expect("stops");
    let path = state.join("paused/stop-all-1.json");
    let ahead = tended(&realms, &state, 5, &mut here);
    assert_eq!(
        ahead.unheld.len(),
        1,
        "a stop that noted its ask ahead of a clock since stepped back is asked now, not \
         once the clock catches up"
    );
    let mut paused = json(&path);
    assert_eq!(paused["starts_asked"], 5, "and notes when: {paused}");
    paused
        .as_object_mut()
        .expect("what the stop paused")
        .remove("starts_asked");
    fs::write(&path, paused.to_string()).expect("rewritten");
    let older = tended(&realms, &state, 6, &mut here);
    assert_eq!(
        older.unheld.len(),
        1,
        "and one kept before stops noted it is asked at once too"
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn starts_a_tend_couldnt_be_told_of_are_kept_to_let_go_and_not_said_refused() {
    let state = scratch("starts-untold-again");
    let mut here = machine();
    let refusal = r#"{"Err":"the starts' stop couldn't be changed: read-only"}"#;
    here.says
        .insert("stop", vec![refusal.to_owned(), String::new()]);
    let realms = joining(&["reads"]);
    pause::stop(&realms, &state, "stop-all-1", "here", 1, &mut here).expect("stops");
    let path = state.join("paused/stop-all-1.json");
    assert_eq!(
        json(&path)["starts"],
        serde_json::json!([]),
        "the stop kept nothing of a realm whose node refused"
    );
    let untold = tended(&realms, &state, 60_001, &mut here);
    assert_eq!(
        (untold.refused, untold.unheld.len()),
        (Vec::<String>::new(), 1),
        "a hold mycelium answers nothing to is told as one that couldn't be placed, never as \
         starts refused"
    );
    assert_eq!(
        json(&path)["starts"],
        serde_json::json!(["reads"]),
        "and the tend keeps its realm, since the hold may have landed"
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn starts_found_refused_each_minute_are_noted_as_asked_and_left() {
    let state = scratch("starts-steady");
    let mut here = machine();
    pause::stop(&plan(), &state, "stop-all-1", "here", 1, &mut here).expect("stops");
    let path = state.join("paused/stop-all-1.json");
    let steady = tended(&plan(), &state, 60_001, &mut here);
    assert_eq!(
        asked_with(&here, "mycelium starts"),
        ["mycelium starts list"],
        "starts the stop refused are only listed a minute on"
    );
    assert!(
        steady.asked_starts && steady.refused.is_empty() && steady.unheld.is_empty(),
        "and the tend says it asked and found none open, so a failure told before reads \
         as over: {steady:?}"
    );
    assert_eq!(
        steady.stood,
        ["stop-all-1"],
        "it names the stop standing, so another's failures are told for themselves"
    );
    let nth = |what: &str| here.asked.iter().position(|asked| asked.contains(what));
    assert!(
        matches!(
            (nth("systemctl --user freeze"), nth("mycelium starts list")),
            (Some(froze), Some(listed)) if froze < listed
        ),
        "agents' work is frozen again before anything is asked of mycelium: {:?}",
        here.asked
    );
    let paused = json(&path);
    assert_eq!(
        (&paused["starts_asked"], &paused["starts"]),
        (&serde_json::json!(60_001), &serde_json::json!([""])),
        "when is noted, and what the stop refused left as it was: {paused}"
    );
    let soon = tended(&plan(), &state, 120_000, &mut here);
    assert!(
        asked_with(&here, "mycelium starts").is_empty()
            && !soon.asked_starts
            && soon.stood == ["stop-all-1"],
        "so the next list waits a minute from this one, the stop named meanwhile: {:?}",
        here.asked
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn starts_whose_list_doesnt_say_while_a_stop_stands_are_told_and_left_as_they_are() {
    let state = scratch("starts-unsaid-again");
    let mut here = Machine {
        starts_stopped: true,
        ..machine()
    };
    pause::stop(&plan(), &state, "stop-all-1", "here", 1, &mut here).expect("stops");
    here.refusing = Some("mycelium starts list");
    let unsaid = tended(&plan(), &state, 60_001, &mut here);
    assert_eq!(
        (
            unsaid.refused,
            unsaid.unheld,
            asked_with(&here, "mycelium starts stop").len()
        ),
        (
            Vec::<String>::new(),
            vec![Unheld {
                what: "starts".to_owned(),
                why: "couldn't list agents' starts: refused here; unlisted they aren't \
                      asked refused, so where they stand open agents may start through the \
                      stop, and they are listed again each minute"
                    .to_owned()
            }],
            0
        ),
        "a list that fails once while the stop stands is told, with why it failed, and its \
         starts aren't asked refused"
    );
    here.refusing = None;
    resumed(&state, 200_000);
    pause::settle(&plan(), &state, "here", 200_000, &mut here).expect("settles");
    assert!(
        asked_with(&here, "mycelium starts resume").is_empty(),
        "so starts Joel refused before the stop aren't made the stop's to let go: {:?}",
        here.asked
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn a_list_its_node_refuses_while_a_stop_stands_is_told_in_the_nodes_words() {
    let state = scratch("starts-list-refused");
    let mut here = machine();
    here.says.insert(
        "list",
        vec![
            r#"{"Ok":{"Starts":{"stopped":true}}}"#.to_owned(),
            r#"{"Err":"who asks couldn't be told: gone"}"#.to_owned(),
        ],
    );
    let realms = joining(&["reads"]);
    pause::stop(&realms, &state, "stop-all-1", "here", 1, &mut here).expect("stops");
    let refused = tended(&realms, &state, 60_001, &mut here);
    assert_eq!(
        (
            whys(&refused),
            asked_with(&here, "mycelium starts stop").len()
        ),
        (
            vec![
                "couldn't list agents' starts in reads: who asks couldn't be told: gone; \
                 unlisted they aren't asked refused, so where they stand open agents may \
                 start through the stop, and they are listed again each minute"
            ],
            0
        ),
        "a list the node refuses says so in the node's words, so it reads apart from a \
         node that is down"
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn a_record_that_cant_be_written_still_has_agents_work_frozen_and_asks_nothing_of_starts() {
    let state = scratch("starts-unwritable");
    let mut here = machine();
    let realms = joining(&["late"]);
    pause::stop(&realms, &state, "stop-all-1", "here", 1, &mut here).expect("stops");
    fs::create_dir_all(state.join("paused/stop-all-1.new")).expect("a folder in the way");
    for at in [60_001, 60_003] {
        // A switch starts a timer the stop stopped.
        here.timers.push("cadence.timer".to_owned());
        let unwritten = tended(&realms, &state, at, &mut here);
        assert!(
            !asked_with(&here, "systemctl --user freeze").is_empty()
                && asked_with(&here, "systemctl --user stop")
                    == ["systemctl --user stop -- cadence.timer"],
            "agents' work is frozen again and a timer the stop wrote down stopped again, \
             whatever becomes of the starts, as neither needs anything written: {:?}",
            here.asked
        );
        let told = whys(&unwritten);
        assert!(
            asked_with(&here, "mycelium starts").is_empty()
                && told.len() == 1
                && told[0].starts_with(
                    "couldn't note that agents' starts are asked refused again, so they \
                     aren't asked: "
                )
                && told[0].ends_with(
                    "; where they stand open agents may start through the stop, and the \
                     note is tried again at each look"
                )
                && !unwritten.asked_starts,
            "and starts that couldn't be kept aren't asked, at {at} as at each look, but \
             told, the tend not saying it listed them: {:?} {told:?}",
            here.asked
        );
    }
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn a_look_that_lists_starts_for_one_stop_says_so_though_another_cant_note_its_ask() {
    let state = scratch("starts-one-unwritable");
    let mut here = machine();
    let realms = joining(&["work"]);
    for (id, at) in [("stop-all-1", 1), ("stop-all-2", 2)] {
        pause::stop(&realms, &state, id, "here", at, &mut here).expect("stops");
    }
    fs::create_dir_all(state.join("paused/stop-all-2.new")).expect("a folder in the way");
    let look = tended(&realms, &state, 60_002, &mut here);
    assert_eq!(
        (look.asked_starts, whys(&look).len()),
        (true, 1),
        "both stops' asks fall due: the first lists the starts, which the look says \
         though the second, after it, couldn't note its ask and tells that: {:?}",
        here.asked
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn a_record_in_place_whose_folder_cant_be_synced_is_a_record_written() {
    use std::os::unix::fs::PermissionsExt;
    let state = scratch("folder-unsynced");
    let mut here = machine();
    let folder = state.join("paused");
    fs::create_dir_all(&folder).expect("the pause folder");
    // Written into and searched, but not opened to be read, as its sync
    // needs.
    fs::set_permissions(&folder, fs::Permissions::from_mode(0o300)).expect("unreadable");
    // Root opens it all the same, so there the case has nothing to show,
    // and says so as the carrier's shut folder does (held.rs).
    if fs::File::open(&folder).is_ok() {
        eprintln!("an unreadable folder opens here, as for root, so this case shows nothing");
        let _ = fs::remove_dir_all(&state);
        return;
    }
    let stopped = pause::stop(&plan(), &state, "stop-all-1", "here", 1, &mut here);
    fs::set_permissions(&folder, fs::Permissions::from_mode(0o700)).expect("readable");
    let record = json(&folder.join("stop-all-1.json"));
    assert!(
        stopped.is_ok()
            && record["froze"]
                .as_array()
                .is_some_and(|all| !all.is_empty()),
        "the record took its place, so the stop isn't said to have failed for a sync \
         that only keeps it through a power loss: {:?} {record}",
        stopped.err()
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn a_look_passed_over_while_the_pause_folder_is_held_says_so_and_asks_nothing() {
    let state = scratch("tend-passed-over");
    let mut here = machine();
    pause::stop(&plan(), &state, "stop-all-1", "here", 1, &mut here).expect("stops");
    let lock = fs::File::options()
        .write(true)
        .open(state.join("paused/.lock"))
        .expect("the pause folder's lock");
    lock.lock().expect("held, as by a resume under way");
    let passed = tended(&plan(), &state, 60_001, &mut here);
    assert!(
        passed.skipped && passed.stood.is_empty() && here.asked.is_empty(),
        "a look that found the folder held says it was passed over, so naming no stop \
         isn't read as none standing: {passed:?}"
    );
    let mut tending = Tending::default();
    let mut told = |at: u64, here: &mut Machine| tending.tend(&plan(), &state, "here", at, here);
    let early: Vec<String> = (0..10)
        .flat_map(|look| told(60_002 + look * 30_000, &mut here))
        .collect();
    let late = told(360_002, &mut here);
    assert!(
        early.is_empty()
            && late.len() == 1
            && late[0].starts_with("<4>what a stop paused has gone unlooked at for five minutes")
            && late[0].contains("a new stop-all, where none stands, waits on the same lock;"),
        "looks passed over for five minutes on end are journalled: {early:?} {late:?}"
    );
    lock.unlock().expect("let go");
    let over = told(360_003, &mut here);
    let looked = tended(&plan(), &state, 360_004, &mut here);
    assert!(
        over.first().map(String::as_str) == Some("what a stop paused is no longer passed over")
            && !looked.skipped
            && looked.stood == ["stop-all-1"],
        "and the next look says so and names the stop: {over:?} {looked:?}"
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn a_tend_that_cant_open_the_pause_folder_is_journalled_once_through_many_looks() {
    let state = scratch("tend-unopened");
    fs::write(state.join("paused"), "").expect("a file in the pause folder's way");
    let mut here = machine();
    let mut tending = Tending::default();
    let lines: Vec<String> = (0..60)
        .flat_map(|look| {
            let at = look * 1000;
            tending.tend(&plan(), &state, "here", at, &mut here)
        })
        .collect();
    assert!(
        lines.len() == 1
            && lines[0].starts_with("<4>couldn't tend what a stop paused: ")
            && lines[0].ends_with("line 1 of at most 4 in the last hour"),
        "a minute of looks that each fail the same way cost the journal one line, \
         where each cost one: {lines:?}"
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn starts_a_node_keeps_refusing_are_journalled_once_through_the_looks_of_two_minutes() {
    let state = scratch("starts-journalled");
    let mut here = machine();
    let realms = joining(&["late"]);
    pause::stop(&realms, &state, "stop-all-1", "here", 1, &mut here).expect("stops");
    let mut tending = Tending::default();
    let lines: Vec<String> = [60_001, 90_000, 120_001, 150_000]
        .into_iter()
        .flat_map(|at| tending.lines(&tended(&realms, &state, at, &mut here), at))
        .collect();
    assert_eq!(
        lines,
        [
            "<4>couldn't refuse agents' starts in late: the starts' stop couldn't be changed: \
             read-only; agents may start there through the stop, and they are asked again \
             each minute; told again hourly while it fails the same way, line 1 of at most \
             4 in the last hour"
        ],
        "two asks and the looks between them cost the journal one warning, which says \
         what stands open and when it is tried again"
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn starts_let_go_between_two_stops_asks_are_journalled_as_a_warning() {
    let state = scratch("starts-two-stops");
    let mut here = machine();
    let realms = joining(&["work"]);
    pause::stop(&realms, &state, "stop-all-1", "here", 1, &mut here).expect("stops");
    pause::stop(&realms, &state, "stop-all-2", "here", 30_000, &mut here).expect("stops again");
    let mut tending = Tending::default();
    let mut looks = Vec::new();
    let asks = [
        (60_001, true),
        (90_000, false),
        (120_001, true),
        (150_000, false),
        (180_001, true),
    ];
    for (at, let_go) in asks {
        // Something lets the realm's starts go once a minute, before the
        // first stop's ask, so the second's finds them refused.
        if let_go {
            here.held.clear();
        }
        let look = tended(&realms, &state, at, &mut here);
        assert_eq!(
            (&look.stood, look.asked_starts, look.refused.len()),
            (
                &["stop-all-1", "stop-all-2"].map(str::to_owned).to_vec(),
                true,
                usize::from(let_go)
            ),
            "at {at} one of the two stops standing lists the starts, in its own minute, \
             and refuses them again where they were let go"
        );
        looks.extend(tending.lines(&look, at));
    }
    let record = json(&state.join("paused/stop-all-1.json"));
    assert_eq!(
        record["starts"],
        serde_json::json!(["work"]),
        "a realm the stop already keeps is kept once, however often it is refused again, \
         so its resume asks its node once: {record}"
    );
    let plain = "refused agents' starts again in work, open while a stop stands";
    assert_eq!(
        looks,
        [
            plain.to_owned(),
            format!(
                "<4>{plain}, as minutes before: something keeps letting them go, so agents \
                 may start in between; told again hourly while it fails the same way, line \
                 1 of at most 4 in the last hour"
            )
        ],
        "starts let go each minute are told as they are with one stop standing, plainly \
         once and then as a warning the hour rations, though the other stop's ask finds \
         them refused in between"
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn starts_open_in_two_realms_are_asked_refused_together_and_then_listed_together() {
    let state = scratch("starts-together");
    let mut here = machine();
    let realms = joining(&["work", "late", "refuses"]);
    pause::stop(&realms, &state, "stop-all-1", "here", 1, &mut here).expect("stops");
    // Joel lets the one realm the stop refused go by hand.
    here.held.clear();
    here.batches.clear();
    let together = tended(&realms, &state, 60_001, &mut here);
    assert_eq!(
        (asked_with(&here, "mycelium starts"), &here.batches),
        (
            [
                "list --realm work",
                "list --realm late",
                "list --realm refuses",
                "stop --realm work",
                "stop --realm late",
                "stop --realm refuses",
                "list --realm late",
                "list --realm refuses",
            ]
            .map(|ask| format!("mycelium starts {ask}"))
            .to_vec(),
            &vec![3, 3, 2]
        ),
        "the lists go together, then every hold, then the second list of each realm \
         that refused, so a node that doesn't answer costs a look three asks' wait and \
         not two for each realm"
    );
    assert_eq!(
        (together.refused, together.unheld.len()),
        (vec!["work".to_owned()], 2),
        "and each realm is read as it would be asked alone"
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn a_hold_that_lands_behind_a_refusal_while_a_stop_stands_is_said_refused_again() {
    let state = scratch("starts-landed-again");
    let mut here = machine();
    let realms = joining(&["lands"]);
    pause::stop(&realms, &state, "stop-all-1", "here", 1, &mut here).expect("stops");
    // Joel lets them go by hand, though his stop on everything stands.
    here.held.clear();
    let landed = tended(&realms, &state, 60_001, &mut here);
    assert_eq!(
        (landed.refused, landed.unheld),
        (vec!["lands".to_owned()], Vec::new()),
        "starts the list says stand refused after a refusal are refused again, and said so"
    );
    let _ = fs::remove_dir_all(&state);
}

/// The fake machine, with a folder put in the way of the stop's record
/// as mycelium is asked `at`, so nothing written after that ask lands.
pub(super) struct Blocked {
    pub machine: Machine,
    pub way: PathBuf,
    pub at: &'static str,
}

impl Runs for Blocked {
    fn run(&mut self, program: &Path, args: &[String]) -> Result<String, String> {
        if args.join(" ").starts_with(self.at) {
            fs::create_dir_all(&self.way).expect("a folder in the record's way");
        }
        self.machine.run(program, args)
    }
}

#[test]
fn starts_are_asked_refused_only_once_they_are_kept_and_a_keeping_lost_after_is_told() {
    let state = scratch("starts-unkept");
    let realms = joining(&["late"]);
    let mut here = Blocked {
        machine: machine(),
        way: state.join("paused/stop-all-1.new"),
        at: "starts list",
    };
    pause::stop(&realms, &state, "stop-all-1", "here", 1, &mut here.machine).expect("stops");
    here.machine.late_takes = true;
    here.machine.asked.clear();
    let tend = |here: &mut Blocked, at: u64| {
        let _held = FORKS
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        pause::tend(&realms, &state, "here", at, here).expect("tends")
    };
    let unkept = tend(&mut here, 60_001);
    assert!(
        asked_with(&here.machine, "mycelium starts stop").is_empty()
            && unkept.refused.is_empty()
            && unkept.unheld.len() == 1
            && unkept.unheld[0]
                .why
                .starts_with("couldn't note that agents' starts are asked refused again")
            && unkept.unheld[0]
                .why
                .ends_with("and they are listed again in a minute"),
        "a realm found open that can't be written down first isn't asked refused, or a \
         hold that lands would be one no resume lets go: {:?} {:?}",
        here.machine.asked,
        unkept.unheld
    );
    fs::remove_dir(&here.way).expect("the way cleared");
    here.at = "starts stop";
    let kept = tend(&mut here, 120_002);
    assert!(
        kept.refused == ["late"]
            && kept.unheld.len() == 1
            && kept.unheld[0].why.starts_with(
                "couldn't note which agents' starts the stop refused, so its resume lets go \
                 each it asked: "
            )
            && !kept.unheld[0].why.contains("may start"),
        "a record that can't be written once the hold is placed is told, and not as \
         starts left open: {:?}",
        kept.unheld
    );
    fs::remove_dir(&here.way).expect("the way cleared again");
    assert_eq!(
        json(&state.join("paused/stop-all-1.json"))["starts"],
        serde_json::json!(["late"]),
        "and the realm, written down before it was asked, is the stop's to let go"
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn a_realm_a_tend_cut_off_had_kept_is_forgotten_once_its_node_says_it_refused_nothing() {
    let state = scratch("starts-cut-off");
    let mut here = machine();
    let realms = joining(&["work", "late"]);
    pause::stop(&realms, &state, "stop-all-1", "here", 1, &mut here).expect("stops");
    let path = state.join("paused/stop-all-1.json");
    // As a stop or a tend leaves it when cut off between writing a realm
    // down and hearing its node refuse.
    let mut paused = json(&path);
    paused["starts"] = serde_json::json!(["work", "late"]);
    fs::write(&path, paused.to_string()).expect("rewritten");
    here.batches.clear();
    tended(&realms, &state, 60_001, &mut here);
    assert_eq!(
        here.batches,
        [2, 1, 1],
        "the tend lists each realm's starts together, so a node that doesn't answer holds \
         up no other's, then asks the one open and lists it once more"
    );
    assert_eq!(
        json(&path)["starts"],
        serde_json::json!(["work"]),
        "the next ask finds the realm open and its node refusing, and takes it out, so a \
         resume isn't left asking that node without end"
    );
    let _ = fs::remove_dir_all(&state);
}

/// The fake machine, noting what the stop has kept of agents' starts as
/// each realm's are asked refused.
struct Noting {
    machine: Machine,
    paused: PathBuf,
    kept: Vec<Value>,
}

impl Runs for Noting {
    fn run(&mut self, program: &Path, args: &[String]) -> Result<String, String> {
        if args.starts_with(&["starts".to_owned(), "stop".to_owned()]) {
            self.kept.push(json(&self.paused)["starts"].clone());
        }
        self.machine.run(program, args)
    }
}

#[test]
fn each_realm_is_kept_as_refused_before_its_starts_are() {
    let state = scratch("starts-kept-first");
    let mut here = Noting {
        machine: machine(),
        paused: state.join("paused/stop-all-1.json"),
        kept: Vec::new(),
    };
    let realms = joining(&["work", "late"]);
    pause::stop(&realms, &state, "stop-all-1", "here", 1, &mut here).expect("stops");
    assert_eq!(
        here.kept,
        vec![serde_json::json!(["work", "late"]); 2],
        "a stop cut off as it refuses a realm's starts still has them to let go"
    );
    assert_eq!(
        json(&here.paused)["starts"],
        serde_json::json!(["work"]),
        "and forgets after those whose node said it refused nothing"
    );
    here.machine.late_takes = true;
    here.kept.clear();
    {
        let _held = FORKS
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        pause::tend(&realms, &state, "here", 60_001, &mut here).expect("tends");
    }
    assert_eq!(
        here.kept,
        [serde_json::json!(["work", "late"])],
        "as a tend cut off has those it finds open a minute on"
    );
    let _ = fs::remove_dir_all(&state);
}
