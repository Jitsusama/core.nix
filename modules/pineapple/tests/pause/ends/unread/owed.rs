//! What a resume leaves owed where its stop's own record can't be
//! read, or reads as standing where it wasn't listed, and how that is
//! finished: no machine the stop reached is asked to resume a record
//! that stands, and the undo is whole once the record reads as resumed.

use std::fs;
use std::path::Path;

use pineapple::pause::{self, Plan, Took};

use super::super::super::standing::tended;
use super::super::super::{asked_with, json, machine, plan, resumed, scratch};
use super::{HOLDS_ON, RECORD, Shut, Swapped, UNREAD_HERE, stopped};

/// What leaves the record of the stop kept under a state folder, given
/// by its path, with no id of its own.
type Spoils = fn(&Path);

/// Takes its id out of the record of the stop kept under `state`, which
/// is then its file's stop, as a listing takes it.
fn nameless(state: &Path) {
    let mut record = json(&state.join(RECORD));
    record
        .as_object_mut()
        .expect("a record's fields")
        .remove("id");
    fs::write(state.join(RECORD), record.to_string()).expect("the record with no id");
}

/// Gives the record of the stop kept under `state` an id that is no
/// string, which names no stop, so it too is its file's.
fn numbered(state: &Path) {
    let mut record = json(&state.join(RECORD));
    record["id"] = serde_json::Value::from(7);
    fs::write(state.join(RECORD), record.to_string()).expect("the record with a number for id");
}

/// What an undo is said to wait on whose stop's record wasn't listed,
/// which is all that is said of this machine's.
const UNTIL_LISTS: &str = ", and no look tries again until the stops' folder lists";

/// What a machine the stop reached is said to wait on beyond that.
const AND_RESUMED: &str = " lists and that record reads as resumed";

/// The stop on everything that stands under `state` once a resume
/// typed there took `took`, and that resume's line.
fn typed_after(state: &Path, took: &[Took]) -> (Option<String>, String) {
    let (stands, beside) = pause::typed::after(state);
    let line = pause::typed::line(&pause::typed::Typed {
        resumed: &[],
        undone: took,
        left: &[],
        unplanned: None,
        refused: &[],
        stands: stands.as_deref(),
        beside: &beside,
        unkept: None,
    });
    (stands, line)
}

/// Whether the Mac among `took` is said to hold on, asked nothing.
fn held_on(took: &[Took]) -> bool {
    took.iter()
        .any(|one| one.machine == "mac" && one.failed == [HOLDS_ON])
}

/// Whether each machine in `took` took its step whole, the Mac among them.
fn whole(took: &[Took]) -> bool {
    took.iter().all(|one| one.failed.is_empty()) && took.iter().any(|one| one.machine == "mac")
}

#[test]
fn a_resume_asks_no_machine_to_resume_a_stop_that_stands_and_each_once_it_is_resumed() {
    let (state, mut here) = stopped("owed-standing");
    let Some(shut) = Shut::of(&state, "stops") else {
        let _ = fs::remove_dir_all(&state);
        return;
    };
    here.asked.clear();
    let took = pause::settle(&plan(), &state, "here", 2, &mut here).expect("settles");
    let unasked = |one: &Took| one.failed == ["its stop's record here reads as standing"];
    assert!(
        took.len() > 1
            && took[0].failed.len() == 1
            && took[0].failed[0].starts_with("its stop's record wasn't listed and reads as")
            && took[1..].iter().all(unasked)
            && asked_with(&here, "machine=mac").is_empty(),
        "a resume that couldn't list the stop, whose record read by its name stands, \
         asks no machine the stop reached to resume it: the Mac would keep the record \
         as it stands and let agents' starts go: {took:?} {:?}",
        here.asked
    );
    let said = pause::said("resuming", &took, None);
    assert!(
        said.matches(UNTIL_LISTS).count() == took.len()
            && said.matches(AND_RESUMED).count() == took.len() - 1
            && !said.contains("taken away"),
        "and each is said to wait on the folder listing, the machines the stop \
         reached on the record reading as resumed too, as one found gone asks them \
         nothing; none on the record taken away, which no look that can't list the \
         folder finds: {said:?}"
    );
    drop(shut);
    let looked = tended(&plan(), &state, 2 + 60_000, &mut here);
    assert!(
        looked.stood == ["stop-all-1"] && looked.took.is_empty(),
        "the look that lists the record finds the stop standing and holds it again: \
         {looked:?}"
    );
    resumed(&state, 3 + 60_000);
    here.asked.clear();
    let took = pause::settle(&plan(), &state, "here", 3 + 60_000, &mut here).expect("settles");
    let paused = json(&state.join("paused/stop-all-1.json"));
    assert!(
        whole(&took)
            && !asked_with(&here, "machine=mac").is_empty()
            && paused["undone"] == 3 + 60_000,
        "and its resume, once the record reads as resumed, finishes the undo: the Mac \
         was kept to be asked, is asked then, and the pause is marked undone: {took:?} \
         {paused} {:?}",
        here.asked
    );
    let after = tended(&plan(), &state, 5 + 120_000, &mut here);
    assert!(
        after.took.is_empty() && after.stood.is_empty() && after.unheld.is_empty(),
        "so a look after, the minute a try would wait gone by, has nothing of it left \
         to take: {after:?}"
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn a_record_standing_under_the_stops_name_that_gives_no_id_is_given_to_no_machine() {
    let (state, mut here) = stopped("owed-no-id");
    nameless(&state);
    let Some(shut) = Shut::of(&state, "stops") else {
        let _ = fs::remove_dir_all(&state);
        return;
    };
    here.asked.clear();
    let took = pause::settle(&plan(), &state, "here", 2, &mut here).expect("settles");
    let paused = json(&state.join("paused/stop-all-1.json"));
    let unasked = |one: &Took| one.failed == ["its stop's record here reads as standing"];
    assert!(
        took.len() > 1
            && took[1..].iter().all(unasked)
            && asked_with(&here, "machine=mac").is_empty()
            && paused["undone"].is_null(),
        "a record that gives no id is its file's stop, as a listing takes it, so one \
         standing unlisted is given to no machine and its pause isn't marked undone: \
         {took:?} {paused} {:?}",
        here.asked
    );
    drop(shut);
    let looked = tended(&plan(), &state, 2 + 60_000, &mut here);
    assert!(
        looked.stood == ["stop-all-1"] && looked.took.is_empty(),
        "and the look that lists it finds the stop standing: {looked:?}"
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn a_record_standing_unlisted_that_gives_no_id_leaves_its_pause_owed_on_this_machine_alone() {
    // A stop that reached no other machine: nothing but its own record
    // is left to fail its undo.
    let alone = Plan {
        machines: Vec::new(),
        mycelium: None,
        ..plan()
    };
    // With no id, and with one that is no string: each is its file's
    // stop to a listing, which finds no resume in it. What is no
    // record's fields at all is no stop's, as one torn is
    // (`a_stops_record_gone_torn_or_anothers_is_undone_here_and_asks_no_machine_it_reached`).
    let ways: [(&str, Spoils); 2] = [
        ("owed-no-id-alone", nameless),
        ("owed-numbered-alone", numbered),
    ];
    for (name, spoil) in ways {
        let (state, mut here) = (scratch(name), machine());
        pause::stop(&alone, &state, "stop-all-1", "here", 1, &mut here).expect("stops");
        spoil(&state);
        let Some(shut) = Shut::of(&state, "stops") else {
            let _ = fs::remove_dir_all(&state);
            return;
        };
        let took = pause::settle(&alone, &state, "here", 2, &mut here).expect("settles");
        let paused = json(&state.join("paused/stop-all-1.json"));
        assert!(
            took.len() == 1
                && took[0].failed.len() == 1
                && took[0].failed[0].starts_with("its stop's record wasn't listed and reads as")
                && paused["undone"].is_null(),
            "{name}: a record that gives no id and stands unlisted is the stop's own, \
             so the undo of what it paused isn't whole, though no other machine is \
             left to fail it: {took:?} {paused}"
        );
        drop(shut);
        let looked = tended(&alone, &state, 2 + 60_000, &mut here);
        assert!(
            looked.stood == ["stop-all-1"]
                && looked.took.is_empty()
                && looked.froze.iter().any(|unit| unit == "work-1-2.scope"),
            "{name}: so its pause wasn't marked undone, and the look that lists the \
             record freezes agents' work again: {looked:?}"
        );
        let _ = fs::remove_dir_all(&state);
    }
}

#[test]
fn a_record_resumed_that_gives_no_id_is_given_to_each_machine_under_the_stops_name() {
    let ways: [(&str, Spoils); 2] = [
        ("owed-no-id-resumed", nameless),
        ("owed-numbered-resumed", numbered),
    ];
    for (name, spoil) in ways {
        let (state, mut here) = stopped(name);
        resumed(&state, 2);
        spoil(&state);
        here.asked.clear();
        let took = pause::settle(&plan(), &state, "here", 3, &mut here).expect("settles");
        let paused = json(&state.join("paused/stop-all-1.json"));
        let mac = asked_with(&here, "machine=mac");
        let named = |asked: &String| {
            asked.contains("act='resume'\n")
                && asked.contains("file='stop-all-1'\n")
                && asked.contains(r#""id":"stop-all-1""#)
        };
        assert!(
            whole(&took) && !mac.is_empty() && mac.iter().all(named) && paused["undone"] == 3,
            "{name}: a resumed record that gives no id, or one that is no string, is \
             its file's stop, so the Mac is asked to resume it under the stop's name, \
             the record given that id, and not under no name, which its script would \
             end on each minute: {took:?} {paused} {mac:?}"
        );
        let _ = fs::remove_dir_all(&state);
    }
}

#[test]
fn a_machine_no_record_could_ask_is_kept_and_asked_once_the_record_is_back_resumed() {
    let (state, mut here) = stopped("owed-no-record");
    let record = fs::read(state.join(RECORD)).expect("the stop's record");
    fs::remove_file(state.join(RECORD)).expect("the record taken away");
    let looked = tended(&plan(), &state, 2, &mut here);
    let first = asked_with(&here, "machine=mac");
    let again = tended(&plan(), &state, 2 + 60_000, &mut here);
    let paused = json(&state.join("paused/stop-all-1.json"));
    let kept = paused["machines"].as_array().map_or(0, Vec::len);
    assert!(
        looked.took.len() == 1
            && held_on(&looked.took[0].1)
            && again.took.len() == 1
            && held_on(&again.took[0].1)
            && first.is_empty()
            && asked_with(&here, "machine=mac").is_empty()
            && kept == 1
            && paused["undone"].is_null(),
        "a Mac nothing here could ask is kept: the look a minute on reads for the \
         record again, asks it nothing still and says it holds on, the pause not \
         marked undone: {looked:?} {again:?} {paused} {first:?} {:?}",
        here.asked
    );
    fs::write(state.join(RECORD), record).expect("the stop's record back");
    resumed(&state, 3 + 60_000);
    let looked = tended(&plan(), &state, 2 + 120_000, &mut here);
    let paused = json(&state.join("paused/stop-all-1.json"));
    let asked = asked_with(&here, "machine=mac");
    assert!(
        looked.took.len() == 1
            && whole(&looked.took[0].1)
            && !asked.is_empty()
            && asked.iter().all(|asked| asked.contains("act='resume'\n"))
            && paused["undone"] == 2 + 120_000,
        "and once the stop's record is back here, resumed, as it was told, the next \
         minute's look asks the Mac to resume and marks the pause undone: {looked:?} \
         {paused} {:?}",
        here.asked
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn a_resume_that_couldnt_read_its_stops_record_is_finished_by_the_look_that_reads_it_resumed() {
    let (state, mut here) = stopped("owed-resumed");
    resumed(&state, 2);
    let swapped = Swapped::of(&state, RECORD);
    here.asked.clear();
    let took = pause::settle(&plan(), &state, "here", 2, &mut here).expect("settles");
    let paused = json(&state.join("paused/stop-all-1.json"));
    assert!(
        took[0].failed.len() == 1
            && took[0].failed[0].starts_with(UNREAD_HERE)
            && asked_with(&here, "machine=mac").is_empty()
            && paused["undone"].is_null(),
        "a stop resumed whose record can't be read at the resume's undo is undone on \
         this machine and not marked so, the Mac not asked without the record: \
         {took:?} {paused} {:?}",
        here.asked
    );
    drop(swapped);
    here.asked.clear();
    let looked = tended(&plan(), &state, 2 + 60_000, &mut here);
    let paused = json(&state.join("paused/stop-all-1.json"));
    assert!(
        looked.took.len() == 1
            && whole(&looked.took[0].1)
            && !asked_with(&here, "machine=mac").is_empty()
            && looked.stood.is_empty()
            && paused["undone"] == 2 + 60_000,
        "the look that reads the record, resumed, finishes the undo: the Mac is asked \
         then and the pause marked undone: {looked:?} {paused} {:?}",
        here.asked
    );
    let after = tended(&plan(), &state, 4 + 120_000, &mut here);
    assert!(
        after.took.is_empty() && after.unheld.is_empty(),
        "so a look after, the minute a try would wait gone by, has nothing of it left \
         to take: {after:?}"
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn an_undo_that_read_neither_its_record_nor_its_folder_is_said_to_wait_on_the_folder() {
    let (state, mut here) = stopped("owed-unlisted-unread");
    // A stops' folder that neither lists nor gives a record by its
    // name: a file in its place.
    fs::remove_dir_all(state.join("stops")).expect("the stops' folder taken away");
    fs::write(state.join("stops"), "").expect("a file in the folder's place");
    let took = pause::settle(&plan(), &state, "here", 2, &mut here).expect("settles");
    let (_, line) = typed_after(&state, &took);
    let waits = "here couldn't read its stop's record, which holds again if it reads as \
                 standing, in a folder that won't list: Not a directory (os error 20), and \
                 no look tries again until the stops' folder lists; ";
    let close = format!(
        "; a stop that couldn't be read here may stand still ({}: Not a directory (os \
         error 20)), so agents may stay stopped\n",
        state.join("stops").display()
    );
    assert!(
        line.contains(waits) && !line.contains("taken away") && line.ends_with(&close),
        "an undo that could read its stop's record neither by name nor through its \
         folder is said, over its own steps, to wait on the folder listing, which is \
         what the line's close names, and not on the record taken away: {line:?}"
    );
    let looked = tended(&plan(), &state, 2 + 60_000, &mut here);
    assert!(
        looked.took.is_empty() && looked.stood.is_empty() && here.asked.is_empty(),
        "as a look that can't list the folder tries no undo, whatever became of the \
         record: {looked:?} {:?}",
        here.asked
    );
    fs::remove_file(state.join("stops")).expect("what was in the folder's place taken away");
    let lists = tended(&plan(), &state, 3 + 120_000, &mut here);
    let tried = lists.took.iter().any(|(id, took)| {
        id == "stop-all-1"
            && took
                .iter()
                .any(|one| one.machine == "here" && one.failed.is_empty())
    });
    assert!(
        tried,
        "and the look that lists it, no folder holding no stop, tries the undo again \
         and takes this machine's step: {lists:?}"
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn a_stop_with_no_record_is_undone_under_a_stop_on_everything_that_paused_nothing_here() {
    let (state, mut here) = stopped("owed-under-heard");
    fs::remove_file(state.join(RECORD)).expect("the record taken away");
    // A stop on everything said elsewhere and given to this machine:
    // its record stands here, and nothing is kept paused for it.
    let heard = serde_json::json!({"id": "stop-all-9", "reaches": ["everything"], "shadow": false});
    fs::write(state.join("stops/stop-all-9.json"), heard.to_string()).expect("a stop heard");
    here.asked.clear();
    let took = pause::settle(&plan(), &state, "here", 2, &mut here).expect("settles");
    let typed = (
        asked_with(&here, "thaw").len(),
        asked_with(&here, "machine=mac").len(),
    );
    let (stands, line) = typed_after(&state, &took);
    assert!(
        typed == (1, 0) && held_on(&took) && stands.as_deref() == Some("stop-all-9"),
        "a resume typed under a stop on everything that paused nothing here tries the \
         undo of the stop whose record is gone: this machine's work is thawed, and \
         the Mac, asked nothing, is said to hold on: {took:?} {stands:?} {:?}",
        here.asked
    );
    assert_eq!(
        line,
        format!(
            "thawing every session on here; mac (for stop-all-1) {HOLDS_ON}; stop-all-9 still \
             stands, so \
             agents stay stopped at least until it is resumed too\n"
        ),
        "and its line says so under the stop that stands, with no minute's try and no \
         agent said to carry on"
    );
    let looked = tended(&plan(), &state, 2 + 60_000, &mut here);
    let paused = json(&state.join("paused/stop-all-1.json"));
    assert!(
        looked.took.len() == 1
            && looked.took[0].0 == "stop-all-1"
            && held_on(&looked.took[0].1)
            && here.asked.is_empty()
            && paused["undone"].is_null(),
        "a look a minute on tries it under that stop too, which holds no undo back as \
         one kept paused here would: with this machine's work thawed already it asks \
         nothing, and says the Mac holds on still, the pause not marked undone: \
         {looked:?} {paused} {:?}",
        here.asked
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn two_stops_whose_records_are_gone_are_each_named_on_the_line_a_typed_resume_says() {
    let (state, mut here) = stopped("owed-two-gone");
    pause::stop(&plan(), &state, "stop-all-2", "here", 3, &mut here).expect("stops again");
    for record in [RECORD, "stops/stop-all-2.json"] {
        fs::remove_file(state.join(record)).expect("the record taken away");
    }
    here.asked.clear();
    let took = pause::settle(&plan(), &state, "here", 4, &mut here).expect("settles");
    let held = took
        .iter()
        .filter(|one| one.machine == "mac" && one.failed == [HOLDS_ON])
        .count();
    let (stands, line) = typed_after(&state, &took);
    let whose = |machine: &str| -> Vec<&str> {
        let of = took.iter().filter(|one| one.machine == machine);
        of.map(|one| one.stop.as_str()).collect()
    };
    assert!(
        held == 2
            && stands.is_none()
            && asked_with(&here, "machine=mac").is_empty()
            && whose("here") == ["stop-all-1", "stop-all-2"]
            && whose("mac") == ["stop-all-1", "stop-all-2"],
        "a resume typed where two stops' records are gone asks the Mac nothing for \
         either, and says for each that it holds on, each machine's taking named \
         for the stop whose undo it was: {took:?} {stands:?} {:?}",
        here.asked
    );
    assert_eq!(
        line,
        format!(
            "resuming every session on here; mac (for stop-all-1, stop-all-2) {HOLDS_ON}; \
             other \
             agents carry on within a minute\n"
        ),
        "and its line names the Mac once, with the two stops whose records are owed \
         back, each by the id the undo itself took it with and not from rows made by hand"
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn a_machine_named_twice_is_asked_once_and_owed_one_stops_record() {
    let state = scratch("owed-named-twice");
    let mut here = machine();
    let twice = Plan {
        machines: vec!["mac".to_owned(), "mac".to_owned()],
        ..plan()
    };
    pause::stop(&twice, &state, "stop-all-1", "here", 1, &mut here).expect("stops");
    let kept = state.join("paused/stop-all-1.json");
    let once = serde_json::json!([
        {"machine": "mac", "realm": null, "asked": true, "holds": true}
    ]);
    assert!(
        asked_with(&here, "machine=mac").len() == 1 && json(&kept)["machines"] == once,
        "a plan that names the Mac twice has its stop ask the Mac once, and keep it \
         once, as holding the stop where it was asked: {:?} {}",
        here.asked,
        json(&kept)
    );
    // A stop kept by a pineapple that told no two namings apart, the
    // first of them not yet asked, which reached the Mac in a realm too.
    let mut older = json(&kept);
    older["machines"] = serde_json::json!([
        {"machine": "mac", "realm": null, "asked": false},
        {"machine": "mac", "realm": null, "asked": true},
        {"machine": "mac", "realm": "work", "asked": true},
    ]);
    fs::write(&kept, older.to_string()).expect("the stop as an older one kept it");
    fs::remove_file(state.join(RECORD)).expect("the record taken away");
    let mut left = pause::left(&state);
    left.retain(|one| one.contains("mac"));
    here.asked.clear();
    let took = pause::settle(&twice, &state, "here", 2, &mut here).expect("settles");
    let (_, line) = typed_after(&state, &took);
    assert_eq!(
        (left, line, json(&kept)["machines"].clone()),
        (
            vec!["mac, mac (in work) not yet resumed".to_owned()],
            format!(
                "resuming every session on here; mac (for stop-all-1) and mac (in work, \
                 for stop-all-1) {HOLDS_ON}; other \
                 agents carry on within a minute\n"
            ),
            serde_json::json!([
                {"machine": "mac", "realm": null, "asked": true},
                {"machine": "mac", "realm": "work", "asked": true},
            ])
        ),
        "and a stop kept naming it twice is said, where nothing is undone yet, to \
         leave the Mac and the Mac in its realm not yet resumed, each once; its undo \
         takes the Mac as one machine, asked if either naming was, and as one more \
         in the realm it was reached in besides: one stop's record is owed back, so \
         its line names that one stop by each, and it is kept once for each to be \
         asked: {took:?}"
    );
    let _ = fs::remove_dir_all(&state);
}

/// How `machine` took the undo of `stop`: whole, or `failed` where
/// that says something.
fn row(machine: &str, failed: String, stop: &str) -> Took {
    Took {
        machine: machine.to_owned(),
        recorded: failed.is_empty(),
        failed: Some(failed)
            .filter(|why| !why.is_empty())
            .into_iter()
            .collect(),
        reached: true,
        realm: None,
        stop: stop.to_owned(),
    }
}

/// The line of a resume whose steps before the machines `owed` a
/// record hold `fill` characters that are no ASCII, so a line counted
/// in bytes is told from one counted in characters.
fn said(fill: usize, owed: &[Took]) -> String {
    let mut took = vec![
        row("here", String::new(), "one"),
        row("far", "\u{e9}".repeat(fill), "one"),
    ];
    took.extend_from_slice(owed);
    pause::said("resuming", &took, None)
}

#[test]
fn the_machines_owed_a_stops_record_stay_ahead_of_what_a_long_line_cuts() {
    let mac = [
        row("m\u{e9}c", HOLDS_ON.to_owned(), "one"),
        row("m\u{e9}c", HOLDS_ON.to_owned(), "two"),
    ];
    let owed = format!("; m\u{e9}c (for one, two) {HOLDS_ON}");
    // What the steps before the machines owed a record may hold whole.
    let room = pause::LINE_MOST - owed.chars().count();
    let fill = room - (said(1, &[]).chars().count() - 1);
    let (whole, cut) = (said(fill, &mac), said(fill + 1, &mac));
    assert!(
        whole.chars().count() == pause::LINE_MOST
            && !whole.contains(" ... ")
            && whole.ends_with(&owed)
            && cut.chars().count() == pause::LINE_MOST
            && cut.contains("\u{e9} ... ")
            && cut.ends_with(&owed),
        "steps that leave room for the machines owed a record are said whole, to \
         the line's last character as characters count; one more is cut out of the \
         steps, the machine and its two stops still said whole after them: {} {}",
        whole.chars().count(),
        cut.chars().count()
    );
    let long = "\u{e9}".repeat(pause::SAID_MOST - 2);
    let many = |machines: std::ops::Range<usize>| -> Vec<Took> {
        machines
            .map(|at| row(&format!("{at}{long}"), HOLDS_ON.to_owned(), "one"))
            .collect()
    };
    let line = said(2 * pause::LINE_MOST, &many(10..40));
    let half = pause::LINE_MOST / 2;
    let kept: String = line.chars().skip(half).take(8).collect();
    assert!(
        line.chars().count() <= pause::LINE_MOST
            && line.starts_with("resuming every session on here; far \u{e9}\u{e9}")
            && line.matches(" ... ").count() == 1
            && kept == "; 10\u{e9}\u{e9}\u{e9}\u{e9}"
            && line.contains(&format!("; 10{long} (for one), 11{long} (for one), 12"))
            && line.ends_with(&format!(
                ", 17{long} (for one) and 22 more machines {HOLDS_ON}"
            )),
        "where the machines owed a record would fill the line themselves, the steps \
         before them are cut to half of it and nothing else is: the first of those \
         machines are named with the stop each is owed, as many as fit, the rest are \
         counted, and what they are owed and what ends the wait is said whole: {} \
         {kept:?}",
        line.chars().count()
    );
    // Nine machines owed a record that, with the words after them, take
    // one character more than half the line: the last one's name is cut
    // to make it so. Each of the eight before it takes its name and
    // " (for one)" on the line.
    let entry = pause::SAID_MOST + 10;
    let last = half + 1 - (3 + HOLDS_ON.chars().count()) - (8 * entry + 7 * 2 + 5 + 10);
    let mut nine = many(10..18);
    nine.push(row(&"z".repeat(last), HOLDS_ON.to_owned(), "one"));
    let before = said(1, &[]).chars().count() - 1;
    let (fits, over) = (said(half - 1 - before, &nine), said(half - before, &nine));
    assert!(
        fits.chars().count() == pause::LINE_MOST
            && fits.ends_with(&format!("z (for one) {HOLDS_ON}"))
            && over.chars().count() < pause::LINE_MOST
            && !over.contains(" ... ")
            && over.contains("\u{e9}, tried again each minute; 10")
            && over.ends_with(&format!(
                ", 17{long} (for one) and 1 more machine {HOLDS_ON}"
            )),
        "steps a character under half the line, beside machines that take the rest, \
         are said whole with every machine; at half the line the steps are still \
         whole, since they give way no further than that, and the last machine is \
         counted where its name would pass the bound: {} {}",
        fits.chars().count(),
        over.chars().count()
    );
}

#[test]
fn a_machine_owed_more_stops_records_than_a_line_names_has_the_rest_counted() {
    let took: Vec<Took> = (0..41)
        .map(|at| Took {
            machine: "mac".to_owned(),
            recorded: false,
            failed: vec![HOLDS_ON.to_owned()],
            reached: true,
            realm: None,
            stop: format!("stop-all-{at}"),
        })
        .collect();
    let line = pause::said("resuming", &took, None);
    let named: Vec<String> = (0..40).map(|at| format!("stop-all-{at}")).collect();
    assert_eq!(
        line,
        format!(
            "resuming nothing fully; mac (for {} and 1 more) {HOLDS_ON}",
            named.join(", ")
        ),
        "a machine owed more stops' records than a line names units has the first \
         forty named and the rest counted, as units are, so one machine's stops \
         can't fill the line"
    );
}

#[test]
fn machines_counted_on_a_long_line_have_the_stops_only_they_are_owed_named() {
    let long = "\u{e9}".repeat(pause::SAID_MOST - 2);
    let owed: Vec<Took> = (10..40)
        .map(|at| {
            let stop = if at < 35 { "one" } else { "two" };
            row(&format!("{at}{long}"), HOLDS_ON.to_owned(), stop)
        })
        .collect();
    let line = said(2 * pause::LINE_MOST, &owed);
    assert!(
        line.chars().count() <= pause::LINE_MOST
            && line.ends_with(&format!(
                ", 17{long} (for one) and 22 more machines (also for two) {HOLDS_ON}"
            )),
        "where a line has no room to name every machine owed a record, a stop only \
         the machines it counts are owed is named by their count, so the record to \
         bring back for them is still on the line: {}",
        line.chars().count()
    );
}

#[test]
fn the_first_machine_owed_gives_way_only_to_stops_the_rest_alone_are_owed() {
    let past = "n".repeat(pause::SAID_MOST + 100);
    // What a line keeps of a name that long: its start and its end.
    let cut = |said: &str| format!("{} ... {}", &said[..300], &said[said.len() - 100..]);
    let ids = |of: &str| -> Vec<String> {
        (10..51)
            .map(|at| format!("{of}{at}{}", "i".repeat(395)))
            .collect()
    };
    let owed = |machine: &str, ids: &[String]| -> Vec<Took> {
        let one = |id: &String| Took {
            realm: Some(past.clone()),
            ..row(&format!("{past}{machine}"), HOLDS_ON.to_owned(), id)
        };
        ids.iter().map(one).collect()
    };
    let (ours, theirs) = (ids("a"), ids("b"));
    let first = format!(
        "{} (in {}, for {} and 36 more)",
        cut(&format!("{past}1")),
        cut(&past),
        ours[..5].join(", ")
    );
    let same = said(
        2 * pause::LINE_MOST,
        &[owed("1", &ours), owed("2", &ours)].concat(),
    );
    let other = said(
        2 * pause::LINE_MOST,
        &[owed("1", &ours), owed("2", &theirs)].concat(),
    );
    assert!(
        same.chars().count() <= pause::LINE_MOST
            && same.ends_with(&format!("; {first} and 1 more machine {HOLDS_ON}"))
            && other.chars().count() <= pause::LINE_MOST
            && other.ends_with(&format!(
                "; 2 machines (for {} and 77 more) {HOLDS_ON}",
                ours[..5].join(", ")
            )),
        "half a line has room for the first machine owed a record however long its \
         name, its realm and its stops' ids are said, beside a bare count of the \
         rest, who are owed the same stops; where the rest are owed other stops \
         that fill what a line names of them it gives way, and then every machine \
         is counted with the stops named as far as a line names them, which half a \
         line always has room for: {} {}",
        same.chars().count(),
        other.chars().count()
    );
}

#[test]
fn the_first_machine_owed_keeps_its_name_beside_stops_of_forty_characters_however_many() {
    let forty = |of: &str| format!("{of}{}", "s".repeat(40 - of.len()));
    let ids =
        |of: &str| -> Vec<String> { (1000..2100).map(|at| forty(&format!("{of}{at}"))).collect() };
    let owed = |machine: &str, ids: &[String]| -> Vec<Took> {
        let one = |id: &String| Took {
            realm: Some(forty("realm")),
            ..row(&forty(machine), HOLDS_ON.to_owned(), id)
        };
        ids.iter().map(one).collect()
    };
    let (ours, theirs, others) = (ids("a"), ids("b"), ids("c"));
    let mut took = [owed("1", &ours), owed("2", &theirs)].concat();
    for (machine, other) in others.iter().enumerate().take(999) {
        took.extend(owed(
            &(machine + 3).to_string(),
            std::slice::from_ref(other),
        ));
    }
    let line = said(2 * pause::LINE_MOST, &took);
    assert!(
        line.chars().count() == pause::LINE_MOST - 16
            && line.ends_with(&format!(
                "; {} (in {}, for {} and 1060 more) and 1000 more machines (also for {} and \
                 2059 more) {HOLDS_ON}",
                forty("1"),
                forty("realm"),
                ours[..40].join(", "),
                theirs[..40].join(", ")
            )),
        "a first machine whose name, realm and stops' ids are forty characters each \
         keeps its name on a line long before it, where no second machine fits \
         beside it and a thousand are counted with stops only they are owed, though \
         it and they are owed more stops than a line names and each count runs to \
         four figures; 16 characters are left of what the line may hold: {}",
        line.chars().count()
    );
}

#[test]
fn a_stop_whose_id_says_nothing_is_said_as_one_beside_its_machine() {
    let took = [
        row("mac", HOLDS_ON.to_owned(), ""),
        row("mac", HOLDS_ON.to_owned(), "\u{200b} "),
        row("mac", HOLDS_ON.to_owned(), "\u{ad}\u{fe0f}"),
        row(
            "mac",
            HOLDS_ON.to_owned(),
            &" ".repeat(pause::SAID_MOST + 1),
        ),
        row("mac", HOLDS_ON.to_owned(), "stop-all-3"),
    ];
    assert_eq!(
        pause::said("resuming", &took, None),
        format!(
            "resuming nothing fully; mac (for a stop with no id, a stop with no id, \
             a stop with no id, a stop with no id, stop-all-3) {HOLDS_ON}"
        ),
        "an id that says nothing once made plain leaves no empty brackets by the \
         machine: each such stop is said as one with no id, beside those that have \
         one"
    );
}
