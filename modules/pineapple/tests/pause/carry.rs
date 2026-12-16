//! A stop a reader keeps here, given to each other machine running agents
//! so their guards hold it too, and what follows it: who is given what,
//! once, its end once it's kept here no longer, and the scripts that
//! write and drop it there. What a machine couldn't take, tried again, is
//! in `again.rs`, which shares this file's helpers.

use std::fs;
use std::path::Path;

use pineapple::pause::Plan;
use pineapple::pause::carry::{AGAIN_MS, Carried, Carrier, Gift, Landed, script, taken_away};
use serde_json::{Value, json};

use super::{DROPPED, FORKS, Machine, asked_with, json, machine, plan, scratch};

/// A live stop from Slack, standing, as a reader keeps it.
pub(super) fn heard(id: &str) -> Value {
    json!({
        "id": id,
        "shadow": false,
        "said_by": "U0SOMEONE1",
        "where": "https://example.slack.com/archives/C1/p1",
        "words": "<@U0JOEL0001> pineapple override on this PR, it's queued",
        "said_at": "1.000000",
        "heard_at": 2000,
        "by_joel": false,
        "reaches": ["pr:owner/name#12"],
        "fell_back": false,
        "resumed": null,
    })
}

pub(super) fn keep(state: &Path, name: &str, record: &Value) {
    let stops = state.join("stops");
    fs::create_dir_all(&stops).expect("a stops folder");
    fs::write(stops.join(format!("{name}.json")), format!("{record:#}\n")).expect("kept");
}

/// A plan naming no machine, so each is found only by its sessions.
fn unnamed() -> Plan {
    Plan {
        machines: Vec::new(),
        ..plan()
    }
}

pub(super) fn carry(
    carrier: &mut Carrier,
    state: &Path,
    at: u64,
    here: &mut Machine,
) -> Vec<Carried> {
    let (gives, listing) = carrier.carry(&unnamed(), state, "here", at, here);
    assert!(listing.is_empty(), "every machine was listed: {listing:?}");
    gives
}

pub(super) fn gave(name: &str, machine: &str, gift: Gift) -> Carried {
    Carried {
        name: name.to_owned(),
        machine: machine.to_owned(),
        realm: None,
        gift,
        failed: None,
        by_hand: None,
        of_note: None,
        landed: Landed::No,
    }
}

/// A give that `machine` took, asked in `realm`.
pub(super) fn gave_in(name: &str, machine: &str, realm: &str, gift: Gift) -> Carried {
    Carried {
        realm: Some(realm.to_owned()),
        ..gave(name, machine, gift)
    }
}

/// How many times mycelium was asked to run something on the Mac.
pub(super) fn runs_on_mac(here: &Machine) -> usize {
    asked_with(here, "mycelium run --need machine=mac -- sh -c").len()
}

/// Has the saying kept under `state` weighed again and waved through
/// as a joke, whose alert offers a Stop, and answers Joel's press of
/// it at `now`.
fn pressed_as_a_joke(state: &Path, now: u64) -> Result<Value, pineapple::acts::Refused> {
    let waved = json!({"key": "slack:C1:1.000000", "thread": "slack:C1:0.500000",
        "verdict": "waved:joke", "heard_at": 12, "by_joel": false, "shadow": false,
        "text": "pineapple override jk", "author": "U0SOMEONE1", "link": "",
        "reaches": [], "would_reach": ["pr:owner/name#12"], "would_fall_back": false});
    pineapple::record::append(&state.join("decisions.jsonl"), &waved).expect("its alert");
    pineapple::acts::press(
        state,
        &json!({"ask": "stop", "key": "pineapple:joke:slack:C1:0.500000"}),
        now,
        &pineapple::vocabulary::Words::default(),
    )
}

fn on_mac(script: &str) -> String {
    format!("mycelium run --need machine=mac -- sh -c {script}")
}

#[test]
fn a_live_stop_heard_here_is_given_once_to_each_machine_running_a_session() {
    let state = scratch("carry-stop");
    let record = heard("slack:C1:1.000000");
    keep(&state, "slack-C1-1.000000", &record);
    let mut here = machine();
    let mut carrier = Carrier::default();

    let gives = carry(&mut carrier, &state, 0, &mut here);

    assert_eq!(
        gives,
        vec![gave("slack-C1-1.000000", "mac", Gift::Stop)],
        "only the Mac runs a session elsewhere, found by its sessions, and it's given the stop"
    );
    let asked = on_mac(&script("slack-C1-1.000000", &record, "here", None));
    assert!(
        here.asked.contains(&asked),
        "the Mac runs the script writing the record: {:?}",
        here.asked
    );
    let noted = json(&state.join("carried/slack-C1-1.000000.json"));
    assert_eq!(
        noted["machines"][0]["holds"], record,
        "what the Mac holds is noted: {noted}"
    );

    let again = carry(&mut carrier, &state, 1, &mut here);
    assert!(again.is_empty(), "nothing is given twice: {again:?}");
    assert_eq!(
        runs_on_mac(&here),
        1,
        "the Mac is asked once: {:?}",
        here.asked
    );
    let fresh = carry(&mut Carrier::default(), &state, 2, &mut here);
    assert!(
        fresh.is_empty(),
        "nor once serve starts again, from what was noted: {fresh:?}"
    );
}

#[test]
fn a_stop_in_shadow_carried_in_or_oddly_named_is_never_given() {
    let state = scratch("carry-shadow");
    let mut shadow = heard("slack:C1:1.000000");
    shadow["shadow"] = json!(true);
    keep(&state, "slack-C1-1.000000", &shadow);
    let mut copy = heard("slack:C2:2.000000");
    copy["carried_from"] = json!("elsewhere");
    keep(&state, "slack-C2-2.000000", &copy);
    keep(&state, "odd name", &heard("slack:C3:3.000000"));
    let mut here = machine();

    let gives = carry(&mut Carrier::default(), &state, 0, &mut here);

    assert!(gives.is_empty(), "none is given: {gives:?}");
    assert!(
        here.asked.is_empty(),
        "and nothing is asked, not even who runs sessions: {:?}",
        here.asked
    );
}

#[test]
fn a_resume_is_given_only_to_the_machines_that_held_the_stop() {
    let state = scratch("carry-resume");
    keep(&state, "slack-C1-1.000000", &heard("slack:C1:1.000000"));
    let mut here = machine();
    let mut carrier = Carrier::default();
    carry(&mut carrier, &state, 0, &mut here);
    let mut never = heard("slack:C2:3.000000");
    never["resumed"] = json!({"at": 1, "by": "joel"});
    keep(&state, "slack-C2-3.000000", &never);
    pineapple::resume::resume(&state.join("stops"), "all", 5, "joel").expect("resumed");
    let listed = asked_with(&here, "sessions").len();

    let gives = carry(&mut carrier, &state, 10, &mut here);

    assert_eq!(
        gives,
        vec![gave("slack-C1-1.000000", "mac", Gift::Resume)],
        "the Mac is given the resume of the stop it held, and nothing of one it never did"
    );
    let resumed = json(&state.join("stops/slack-C1-1.000000.json"));
    let asked = on_mac(&script("slack-C1-1.000000", &resumed, "here", None));
    assert!(
        here.asked.contains(&asked),
        "the Mac is given the record as resumed here: {:?}",
        here.asked
    );
    assert_eq!(
        asked_with(&here, "sessions").len(),
        listed,
        "with nothing standing, nobody is asked who runs sessions"
    );

    keep(&state, "slack-C3-4.000000", &heard("slack:C3:4.000000"));
    let later = carry(&mut carrier, &state, 20, &mut here);
    assert_eq!(
        later,
        vec![gave("slack-C3-4.000000", "mac", Gift::Stop)],
        "once the Mac is listed for a stop standing, it's still given nothing of one it never held"
    );
}

#[test]
fn a_stop_goes_to_every_machine_lacking_it_at_once_so_one_out_of_reach_holds_none_up() {
    let state = scratch("carry-at-once");
    keep(&state, "slack-C1-1.000000", &heard("slack:C1:1.000000"));
    let named = Plan {
        machines: vec!["mac".to_owned(), "builder".to_owned(), "far".to_owned()],
        ..plan()
    };
    // The last is out of reach, so an answer paired with the wrong machine
    // fails another.
    let mut here = Machine {
        unreached: Some("machine=far"),
        ..machine()
    };

    let (gives, _) = Carrier::default().carry(&named, &state, "here", 0, &mut here);

    let failed: Vec<(&str, bool)> = gives
        .iter()
        .map(|one| (one.machine.as_str(), one.failed.is_some()))
        .collect();
    assert_eq!(
        failed,
        vec![("mac", false), ("builder", false), ("far", true)],
        "each is given it, and only the one out of reach fails: {gives:?}"
    );
    assert_eq!(
        here.batches,
        vec![3, 3],
        "all three are asked the act in one batch, run together, and then the run: {:?}",
        here.asked
    );
}

#[test]
fn a_machine_whose_give_may_have_landed_is_given_its_resume() {
    let state = scratch("carry-landed");
    keep(&state, "slack-C1-1.000000", &heard("slack:C1:1.000000"));
    let mut here = Machine {
        dropped: Some("machine=mac"),
        ..machine()
    };
    let mut carrier = Carrier::default();
    let dropped = carry(&mut carrier, &state, 0, &mut here);
    assert_eq!(
        dropped[0].failed.as_deref(),
        Some(DROPPED),
        "the link dropped once the script began, and why is kept without the word that \
         it began or a line that says nothing: {dropped:?}"
    );
    pineapple::resume::resume(&state.join("stops"), "all", 5, "joel").expect("resumed");
    here.dropped = None;

    let gives = carry(&mut carrier, &state, AGAIN_MS, &mut here);

    assert_eq!(
        gives,
        vec![gave("slack-C1-1.000000", "mac", Gift::Resume)],
        "the Mac may hold the stop, so it's given the resume"
    );
}

#[test]
fn a_stop_kept_here_no_longer_is_taken_away_from_each_machine_given_it() {
    let state = scratch("carry-gone");
    let name = "slack-C1-1.000000-unconfirmed-00ff";
    keep(&state, name, &heard("slack:C1:1.000000"));
    let mut here = machine();
    let mut carrier = Carrier::default();
    carry(&mut carrier, &state, 0, &mut here);
    fs::remove_file(state.join(format!("stops/{name}.json"))).expect("forgotten here");

    let gives = carry(&mut carrier, &state, 10, &mut here);

    assert_eq!(
        gives,
        vec![gave(name, "mac", Gift::Removal)],
        "the Mac is given its end"
    );
    assert!(
        here.asked.contains(&on_mac(&taken_away(name))),
        "the Mac runs the script dropping it: {:?}",
        here.asked
    );
    assert!(
        !state.join(format!("carried/{name}.json")).exists(),
        "and nothing is noted as held of it"
    );
    let asked = here.asked.len();
    let again = carry(&mut carrier, &state, 20, &mut here);
    assert!(again.is_empty(), "nothing more is given: {again:?}");
    assert_eq!(here.asked.len(), asked, "nor asked: {:?}", here.asked);
}

#[test]
fn only_a_record_the_machine_says_is_gone_has_its_copies_taken_away() {
    let state = scratch("carry-torn");
    let (torn, unread, gone) = (
        "slack-C1-1.000000",
        "slack-C2-2.000000",
        "slack-C3-3.000000",
    );
    for name in [torn, unread, gone] {
        keep(&state, name, &heard(&format!("slack:{name}")));
    }
    let mut here = machine();
    let mut carrier = Carrier::default();
    carry(&mut carrier, &state, 0, &mut here);
    // Half a record, as a power loss leaves one placed before it was
    // synced; a folder where another was, which nothing reads; and
    // one forgotten.
    let stops = state.join("stops");
    fs::write(stops.join(format!("{torn}.json")), "{\"id\": \"sla").expect("torn");
    fs::remove_file(stops.join(format!("{unread}.json"))).expect("its record goes");
    fs::create_dir(stops.join(format!("{unread}.json"))).expect("a folder in its place");
    fs::remove_file(stops.join(format!("{gone}.json"))).expect("forgotten here");

    let gives = carry(&mut carrier, &state, 10, &mut here);

    assert_eq!(
        gives,
        vec![gave(gone, "mac", Gift::Removal)],
        "only the stop whose record is gone is taken away from the Mac: one torn here \
         was resumed by nobody, and one that can't be read says nothing of whether it \
         stands, so the copies of both are left"
    );
    // A file where the stops' folder was: the machine can't say what
    // is kept, which isn't that nothing is.
    fs::remove_dir_all(&stops).expect("the folder goes");
    fs::write(&stops, "").expect("a file in its place");
    let asked = runs_on_mac(&here);
    let unseen = carry(&mut carrier, &state, 20, &mut here);
    assert!(
        unseen.is_empty() && runs_on_mac(&here) == asked,
        "a look that can't see the stops ends none of them: {unseen:?}"
    );
    assert_eq!(
        [torn, unread, gone].map(|name| state.join(format!("carried/{name}.json")).exists()),
        [true, true, false],
        "and only the gone one's note is forgotten"
    );
    // No stops' folder at all: the machine says of each name that
    // nothing is there.
    fs::remove_file(&stops).expect("the file goes");
    let absent = carry(&mut carrier, &state, 30, &mut here);
    assert_eq!(
        absent,
        vec![
            gave(torn, "mac", Gift::Removal),
            gave(unread, "mac", Gift::Removal)
        ],
        "with no stops' folder at all each record is gone, so each copy still noted is \
         taken away"
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn a_stop_is_taken_away_from_every_machine_at_once_and_kept_noted_where_it_failed() {
    let state = scratch("carry-gone-at-once");
    let name = "slack-C1-1.000000";
    keep(&state, name, &heard("slack:C1:1.000000"));
    let named = Plan {
        machines: vec!["mac".to_owned(), "builder".to_owned(), "far".to_owned()],
        ..plan()
    };
    let mut here = machine();
    let mut carrier = Carrier::default();
    carrier.carry(&named, &state, "here", 0, &mut here);
    fs::remove_file(state.join(format!("stops/{name}.json"))).expect("forgotten here");
    // The last one fails, so answers paired in reverse would show.
    here.unreached = Some("machine=far");

    let (gives, _) = carrier.carry(&named, &state, "here", 10, &mut here);

    let failed: Vec<(&str, bool)> = gives
        .iter()
        .map(|one| (one.machine.as_str(), one.failed.is_some()))
        .collect();
    assert_eq!(
        failed,
        vec![("mac", false), ("builder", false), ("far", true)],
        "each is given its end, and only the one out of reach fails: {gives:?}"
    );
    assert_eq!(
        here.batches.last(),
        Some(&3),
        "in one batch: {:?}",
        here.batches
    );
    let noted = fs::read_to_string(state.join(format!("carried/{name}.json"))).unwrap_or_default();
    assert!(
        noted.contains("\"far\"") && !noted.contains("\"mac\"") && !noted.contains("\"builder\""),
        "only the one still holding it is noted: {noted}"
    );
    let asked = here.asked.len();
    let (early, _) = carrier.carry(&named, &state, "here", 20, &mut here);
    assert!(
        early.is_empty(),
        "none is tried within the minute: {early:?}"
    );
    assert_eq!(here.asked.len(), asked, "nor asked: {:?}", here.asked);
    here.unreached = None;
    let (later, _) = carrier.carry(&named, &state, "here", 10 + AGAIN_MS, &mut here);
    assert_eq!(
        later,
        vec![gave(name, "far", Gift::Removal)],
        "after a minute only the one still holding it is asked again"
    );
    assert!(
        !state.join(format!("carried/{name}.json")).exists(),
        "and nothing is noted as held of it"
    );
}

#[test]
fn a_stop_joel_presses_over_one_resumed_goes_as_a_stop_to_the_machine_given_its_resume() {
    let state = scratch("carry-pressed");
    keep(&state, "slack-C1-1.000000", &heard("slack:C1:1.000000"));
    let mut here = machine();
    let mut carrier = Carrier::default();
    carry(&mut carrier, &state, 0, &mut here);
    pineapple::resume::resume(&state.join("stops"), "all", 5, "joel").expect("resumed");
    let resumed = carry(&mut carrier, &state, 10, &mut here);
    let pressed = pressed_as_a_joke(&state, 20);

    let gives = carry(&mut carrier, &state, 30, &mut here);

    let stands = json(&state.join("stops/slack-C1-1.000000.json"));
    assert!(
        resumed == vec![gave("slack-C1-1.000000", "mac", Gift::Resume)]
            && pressed == Ok(json!({"stopped": "slack:C1:1.000000"}))
            && stands["stopped_by"] == "joel"
            && stands["resumed"].is_null()
            && gives == vec![gave("slack-C1-1.000000", "mac", Gift::Stop)]
            && here
                .asked
                .contains(&on_mac(&script("slack-C1-1.000000", &stands, "here", None))),
        "the Mac, given the stop and then its resume, is given Joel's stop of the same \
         saying as it stands here, over the resumed copy it holds: {resumed:?} \
         {pressed:?} {stands} {gives:?} {:?}",
        here.asked
    );
}

#[test]
fn a_changed_stop_goes_to_each_machine_holding_it_though_none_is_listed() {
    let state = scratch("carry-changed");
    let mut record = heard("slack:C1:1.000000");
    keep(&state, "slack-C1-1.000000", &record);
    let mut here = machine();
    let mut carrier = Carrier::default();
    carry(&mut carrier, &state, 0, &mut here);
    record["reaches"] = json!(["repo:owner/name"]);
    keep(&state, "slack-C1-1.000000", &record);
    here.refusing = Some("sessions");

    let (gives, listing) = carrier.carry(&unnamed(), &state, "here", 10, &mut here);

    assert!(
        !listing.is_empty(),
        "why the machines couldn't be listed is said"
    );
    assert_eq!(
        gives,
        vec![gave("slack-C1-1.000000", "mac", Gift::Stop)],
        "the Mac holds the stop, so it's given it widened"
    );
    assert!(
        here.asked
            .contains(&on_mac(&script("slack-C1-1.000000", &record, "here", None))),
        "as it stands here: {:?}",
        here.asked
    );
}

#[test]
fn a_stop_joel_presses_where_it_stands_is_given_again_to_no_machine_for_its_mark() {
    let state = scratch("carry-marked");
    let unmarked = heard("slack:C1:1.000000");
    keep(&state, "slack-C1-1.000000", &unmarked);
    let mut here = machine();
    let mut carrier = Carrier::default();
    carry(&mut carrier, &state, 0, &mut here);
    let answer = pressed_as_a_joke(&state, 3000);
    let mut record = json(&state.join("stops/slack-C1-1.000000.json"));
    let mut marked = unmarked.clone();
    marked["pressed"] = json!({"at": 3000, "by": "joel"});

    let pressed = carry(&mut carrier, &state, 1, &mut here);

    assert!(
        answer == Ok(json!({"stopped": "slack:C1:1.000000"}))
            && record == marked
            && pressed.is_empty()
            && runs_on_mac(&here) == 1,
        "a stop Joel presses where it stands is marked so and no more, and is as \
         the Mac holds it, the mark being this machine's alone, so nothing is \
         given again: {answer:?} {record} {pressed:?} {:?}",
        here.asked
    );
    record["reaches"] = json!(["everything"]);
    keep(&state, "slack-C1-1.000000", &record);
    let mut widened = unmarked;
    widened["reaches"] = json!(["everything"]);

    let gives = carry(&mut carrier, &state, 2, &mut here);

    let noted = json(&state.join("carried/slack-C1-1.000000.json"));
    assert!(
        gives == vec![gave("slack-C1-1.000000", "mac", Gift::Stop)]
            && here.asked.contains(&on_mac(&script(
                "slack-C1-1.000000",
                &widened,
                "here",
                None
            )))
            && noted["machines"][0]["holds"] == widened,
        "and widened since, it is given as it stands without the mark, which is \
         what the Mac is noted as holding: {gives:?} {noted} {:?}",
        here.asked
    );
}

#[test]
fn the_scripts_write_the_record_whole_under_its_name_there_and_drop_only_a_copy() {
    let home = scratch("carry-script");
    // Kept apart from the stop of the same message, as one read from an
    // answer that couldn't be read is, with a quote in its words.
    let record = heard("slack:C1:1.000000");
    let name = "slack-C1-1.000000-unconfirmed-00ff";
    // A sync that does nothing, so the case syncs no disk of this machine's.
    fs::create_dir_all(home.join("bin")).expect("a bin folder");
    {
        let _held = FORKS
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        crate::shell_written::program(&home.join("bin/sync"), "#!/bin/sh\n");
    }
    let path = std::env::var("PATH").unwrap_or_default();
    let path = format!("{}:{path}", home.join("bin").to_string_lossy());
    let sh = |script: String| {
        let _held = FORKS
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        let ran = std::process::Command::new("sh")
            .arg("-c")
            .arg(script)
            .env("HOME", &home)
            .env("PATH", &path)
            .env_remove("XDG_STATE_HOME")
            .output()
            .expect("sh runs");
        assert_eq!(
            ran.status.code(),
            Some(0),
            "the script runs: {}",
            String::from_utf8_lossy(&ran.stderr)
        );
    };
    let stops = home.join(".local/state/pineapple/stops");
    let left = || -> Vec<String> {
        let mut files: Vec<String> = fs::read_dir(&stops)
            .expect("the stops folder")
            .flatten()
            .map(|entry| entry.file_name().to_string_lossy().into_owned())
            .collect();
        files.sort();
        files
    };

    sh(script(name, &record, "listener", None));

    let mut there = record.clone();
    there["carried_from"] = json!("listener");
    assert_eq!(
        json(&stops.join(format!("{name}.json"))),
        there,
        "the record lands whole under its own name, quote and all, naming where it came from"
    );
    assert_eq!(
        left(),
        vec![format!("{name}.json")],
        "nothing half written is left, and nothing under its id"
    );

    let own = "slack-C2-2.000000";
    fs::write(stops.join(format!("{own}.json")), record.to_string()).expect("its own");
    sh(taken_away(name));
    sh(taken_away(own));
    assert_eq!(
        left(),
        vec![format!("{own}.json")],
        "the copy is dropped, and a stop of the machine's own is left"
    );
}
