//! A name two realms list: one machine with a node in each or two
//! machines, and nothing here tells which. So a stop, its resume and
//! its end are each asked of the name in each realm, and what it
//! holds is noted realm by realm: a give that failed in one is tried
//! again there alone, what it lacks for certain in one says nothing
//! of its other, and Joel's row reads the note for the realm it
//! names.

use std::fs;
use std::path::Path;

use pineapple::pause::carry::{AGAIN_MS, Carried, Carrier, Gift, unreached};
use pineapple::pause::{self, Plan};
use serde_json::{Value, json};

use super::super::carry::{gave, gave_in, heard, keep};
use super::super::{asked_with, json as read, machine, scratch};
use super::all::UNSTARTED;
use super::each_realm::{acts_in, in_two_realms, runs_in};
use super::every::ALL;
use super::later::pressed_alone;
use super::sent::{noted_at_first_put, peeking};
use super::{LATER, NAME, look, naming};

/// What mycelium says of an act no link carried to the builder's node.
const NO_LINK: &str = "mycelium: unreached: no link reaches builder now (exit status: 69)";

/// What the note under `state` of the stop says the builder holds in
/// `realm`; none where it doesn't name it there.
fn noted_in(state: &Path, realm: &str) -> Option<Value> {
    let note = read(&state.join(format!("carried/{NAME}.json")));
    let machines = note["machines"].as_array()?;
    let there = |one: &&Value| one["machine"] == "builder" && one["realm"] == realm;
    Some(machines.iter().find(there)?["holds"].clone())
}

/// Those of `gives` that went to the builder, which the plan names,
/// so it is asked in the first realm, and which runs a session of
/// its own in the other.
fn to_builder(gives: Vec<Carried>) -> Vec<Carried> {
    let builder = |one: &Carried| one.machine == "builder";
    gives.into_iter().filter(builder).collect()
}

#[test]
fn a_name_two_realms_list_is_given_a_stop_in_each_and_again_only_where_it_failed() {
    let state = scratch("node-twice");
    keep(&state, NAME, &heard("slack:C1:1.000000"));
    let named = in_two_realms();
    let mut here = machine();
    let mut carrier = Carrier::default();
    here.refusing = Some("run --realm personal --need machine=builder");

    let first = to_builder(look(&mut carrier, &named, &state, 0, &mut here));
    here.refusing = None;
    let lacking = unreached(&state, NAME);
    let early = to_builder(look(&mut carrier, &named, &state, 5_000, &mut here));
    let again = to_builder(look(&mut carrier, &named, &state, AGAIN_MS, &mut here));
    let after = to_builder(look(&mut carrier, &named, &state, 2 * AGAIN_MS, &mut here));

    assert!(
        first.len() == 2
            && first[0] == gave_in(NAME, "builder", "work", Gift::Stop)
            && first[1].realm.as_deref() == Some("personal")
            && first[1].failed.is_some()
            && lacking == ["builder"],
        "the name is asked in each realm that lists it, and Joel's row names it \
         while it lacks the stop in one: {first:#?} {lacking:?}"
    );
    assert_eq!(
        (early, again, after),
        (
            Vec::new(),
            vec![gave_in(NAME, "builder", "personal", Gift::Stop)],
            Vec::new()
        ),
        "what it holds is noted realm by realm: the realm that took the stop is \
         asked no more, and the one that failed is given it again once its \
         minute is out, though the name holds the stop in the other"
    );
    assert_eq!(
        (
            runs_in(&here, "work"),
            runs_in(&here, "personal"),
            unreached(&state, NAME)
        ),
        (1, 2, Vec::<String>::new()),
        "each realm was asked as often as its own gives, and the row names the \
         machine no longer"
    );
    let temps = ["work", "personal"].map(|realm| {
        let run = format!("run --realm {realm} --need machine=builder");
        let own = format!("\nname='{NAME}'\nplace='.{realm}'\n");
        asked_with(&here, &run).iter().all(|run| run.contains(&own))
    });
    assert_eq!(
        temps,
        [true, true],
        "and each run is told its realm, which its script puts in the name it \
         writes its copy under, as the script's own cases hold of two run at \
         once: {:?}",
        here.asked
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn a_name_two_realms_list_is_asked_a_stops_resume_and_its_end_in_each() {
    let state = scratch("node-twice-ends");
    let record = heard("slack:C1:1.000000");
    keep(&state, NAME, &record);
    let named = in_two_realms();
    let mut here = machine();
    let mut carrier = Carrier::default();
    look(&mut carrier, &named, &state, 0, &mut here);
    let mut lifted = record.clone();
    lifted["resumed"] = json!({"at": 7, "by": "joel"});
    keep(&state, NAME, &lifted);

    let resumes = to_builder(look(&mut carrier, &named, &state, 5_000, &mut here));
    fs::remove_file(state.join(format!("stops/{NAME}.json"))).expect("kept here no longer");
    let ends = to_builder(look(&mut carrier, &named, &state, 10_000, &mut here));

    let each = |gift: Gift| {
        vec![
            gave_in(NAME, "builder", "work", gift),
            gave_in(NAME, "builder", "personal", gift),
        ]
    };
    assert_eq!(
        (resumes, ends),
        (each(Gift::Resume), each(Gift::Removal)),
        "the stop's resume, and then its end, goes to the name in each realm \
         noted as holding it"
    );
    assert_eq!(
        (
            runs_in(&here, "work"),
            runs_in(&here, "personal"),
            state.join(format!("carried/{NAME}.json")).exists()
        ),
        (3, 3, false),
        "each realm was asked the stop, its resume and its end, and what each \
         held is forgotten once both took the end"
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn a_name_lacking_a_stop_in_one_realm_is_still_owed_its_resume_where_a_copy_was_put() {
    let state = scratch("node-twice-lacking");
    let named = in_two_realms();
    let mut here = machine();
    let mut carrier = Carrier::default();
    // The daemon's first look reads which stops are kept, so it sees
    // the stop heard after it begin.
    look(&mut carrier, &named, &state, 0, &mut here);
    let record = heard("slack:C1:1.000000");
    keep(&state, NAME, &record);
    here.refusing = Some("stops keep --realm work -- builder ");
    here.refusal = Some(NO_LINK);
    look(&mut carrier, &named, &state, 0, &mut here);
    let lacks = noted_in(&state, "work");
    // The stop comes to reach more, and the copy for the realm that
    // took the first can't start here, which leaves nothing there.
    let mut wider = record.clone();
    wider["reaches"] = json!(["pr:owner/name#12", "pr:owner/name#13"]);
    keep(&state, NAME, &wider);
    here.refusing = Some("run --realm personal --need machine=builder");
    here.refusal = Some(UNSTARTED);
    look(&mut carrier, &named, &state, AGAIN_MS, &mut here);
    let held = noted_in(&state, "personal");
    (here.refusing, here.refusal) = (None, None);
    let mut lifted = wider.clone();
    lifted["resumed"] = json!({"at": 7, "by": "joel"});
    keep(&state, NAME, &lifted);

    let resumes = to_builder(look(&mut carrier, &named, &state, 2 * AGAIN_MS, &mut here));

    assert_eq!(
        (lacks, held),
        (Some(json!("lacking")), Some(json!({}))),
        "the name lacks the stop for certain in the realm no link carried it in, \
         and that says nothing of its other realm: a later copy that fails \
         there, leaving nothing, leaves the copy it took before"
    );
    assert_eq!(
        resumes,
        vec![
            gave_in(NAME, "builder", "work", Gift::Resume),
            gave_in(NAME, "builder", "personal", Gift::Resume),
        ],
        "so the realm that holds a copy is asked the resume, and not let go \
         unasked as one nothing was ever put to"
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn a_name_left_out_of_a_stop_on_everything_in_one_realm_stays_noted_in_its_other() {
    let state = scratch("node-twice-left-out");
    // Pressed on another machine, so no press's road here asks it.
    keep(&state, ALL, &pause::record(ALL, "mac", 1));
    let mut here = machine();
    here.refusing = Some("stops keep --realm work -- builder ");
    here.refusal = Some(NO_LINK);
    let mut carrier = Carrier::default();

    let gives = to_builder(look(
        &mut carrier,
        &in_two_realms(),
        &state,
        1_000,
        &mut here,
    ));

    let left = carrier.take_left_out().into_iter();
    let left: Vec<Option<String>> = left
        .filter(|one| one.machine == "builder")
        .map(|one| one.realm)
        .collect();
    assert!(
        gives.len() == 1
            && gives[0].realm.as_deref() == Some("work")
            && gives[0].failed.is_some()
            && left == [Some("personal".to_owned())]
            && unreached(&state, ALL) == ["builder"],
        "the name's node says the act isn't for it in one realm, and it is left \
         out there alone: the give that failed in its other realm stays noted, \
         and Joel's row names the machine: {gives:#?} {left:?}"
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn the_row_of_a_stop_on_everything_reads_the_note_for_the_realm_the_press_names() {
    let state = scratch("node-twice-row");
    let (mut here, mut carrier) = pressed_alone(&state, 1);
    here.refusing = Some("run --realm personal --need machine=builder");
    look(&mut carrier, &in_two_realms(), &state, 1_000, &mut here);
    let pressed = unreached(&state, ALL);
    fs::create_dir_all(state.join("carried")).expect("a folder for the note");
    let noted = |realm: &str, holds: Value| {
        let builder = json!({"machine": "builder", "realm": realm, "asked": false});
        let mut note = json!({"machines": [builder], "sent": 5});
        note["machines"][0]["holds"] = holds;
        fs::write(state.join(format!("carried/{ALL}.json")), note.to_string())
            .expect("a note of the stop");
        unreached(&state, ALL)
    };

    let elsewhere = noted("work", json!({"id": ALL}));
    let there = noted("personal", Value::Null);

    let lacks = vec!["builder (in personal)".to_owned()];
    assert_eq!(
        (pressed, elsewhere, there),
        (lacks.clone(), lacks, vec!["builder".to_owned()]),
        "the press says the machine lacks the stop in one realm, and the row \
         says so while the carrier's note names the machine in its other realm \
         alone; once the note names it in that realm, the note's word of it is \
         the row's"
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn a_name_left_out_in_one_realm_is_asked_in_another_that_lists_it_within_the_hour() {
    let state = scratch("node-twice-unasked");
    // Pressed on another machine, so no press's road here asks it.
    keep(&state, ALL, &pause::record(ALL, "mac", 1));
    let mut here = machine();
    let mut carrier = Carrier::default();
    let personal = Plan {
        realms: vec!["personal".to_owned()],
        ..naming(&[])
    };
    look(&mut carrier, &personal, &state, 1_000, &mut here);
    let first = (acts_in(&here, "work"), acts_in(&here, "personal"));

    look(&mut carrier, &in_two_realms(), &state, 2_000, &mut here);

    assert_eq!(
        (first, (acts_in(&here, "work"), acts_in(&here, "personal"))),
        ((0, 1), (1, 1)),
        "a name whose node says the act isn't for it in one realm is asked \
         nothing more there for the hour, and that says nothing of a realm \
         that lists the name after: its node there is asked the stop"
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn a_give_that_fails_in_a_realm_listed_later_is_noted_by_what_that_realm_held() {
    let state = scratch("node-twice-later-realm");
    keep(&state, NAME, &heard("slack:C1:1.000000"));
    let in_work = Plan {
        realms: vec!["work".to_owned()],
        ..in_two_realms()
    };
    let mut here = machine();
    let mut carrier = Carrier::default();
    look(&mut carrier, &in_work, &state, 0, &mut here);
    here.refusing = Some("run --realm personal --need machine=builder");

    let gives = to_builder(look(
        &mut carrier,
        &in_two_realms(),
        &state,
        5_000,
        &mut here,
    ));

    let noted = (noted_in(&state, "work"), noted_in(&state, "personal"));
    assert!(
        gives.len() == 1
            && gives[0].realm.as_deref() == Some("personal")
            && gives[0].failed.is_some()
            && noted
                .0
                .as_ref()
                .is_some_and(|held| held["words"].is_string())
            && noted.1 == Some(Value::Null),
        "a name that holds the stop in one realm and fails it in a realm that \
         lists it after is noted there by what that realm held, nothing, and \
         not as holding a copy for its other realm's: {gives:#?} {noted:?}"
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn a_name_left_out_in_a_realm_listed_later_isnt_told_as_holding_its_other_realms_copy() {
    let state = scratch("node-twice-left-out-later");
    // Pressed on another machine, so no press's road here asks it.
    keep(&state, ALL, &pause::record(ALL, "mac", 1));
    let record = read(&state.join(format!("stops/{ALL}.json")));
    fs::create_dir_all(state.join("carried")).expect("a folder for the note");
    let held = json!({"machine": "builder", "realm": "work", "asked": false, "holds": record});
    let note = json!({"machines": [held], "sent": 5});
    fs::write(state.join(format!("carried/{ALL}.json")), note.to_string())
        .expect("a note of the stop");
    let mut here = machine();
    let mut carrier = Carrier::default();

    look(&mut carrier, &in_two_realms(), &state, 1_000, &mut here);

    let left = carrier.take_left_out().into_iter();
    let left: Vec<(Option<String>, bool)> = left
        .filter(|one| one.machine == "builder")
        .map(|one| (one.realm, one.held))
        .collect();
    assert_eq!(
        (left, acts_in(&here, "work")),
        (vec![(Some("personal".to_owned()), false)], 0),
        "a name noted as holding the stop in one realm, whose node in a realm \
         that lists it after says the act isn't for it, is left out there as \
         holding no copy from here: the copy its other realm holds is that \
         realm's, which is asked nothing more"
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn a_note_kept_before_realms_were_named_reads_as_of_no_realm_beside_the_one_asked_now() {
    let state = scratch("node-twice-before-realms");
    let record = heard("slack:C1:1.000000");
    keep(&state, NAME, &record);
    let kept = read(&state.join(format!("stops/{NAME}.json")));
    fs::create_dir_all(state.join("carried")).expect("a folder for the note");
    // A note as it was kept before a machine was noted with its realm.
    let before = json!({"machines": [{"machine": "builder", "holds": kept}], "sent": 5});
    fs::write(
        state.join(format!("carried/{NAME}.json")),
        before.to_string(),
    )
    .expect("a note of the stop");
    let in_work = Plan {
        realms: vec!["work".to_owned()],
        ..in_two_realms()
    };
    let mut here = machine();
    let mut carrier = Carrier::default();

    let first = to_builder(look(&mut carrier, &in_work, &state, 0, &mut here));
    let next = to_builder(look(&mut carrier, &in_work, &state, 5_000, &mut here));
    let mut lifted = record.clone();
    lifted["resumed"] = json!({"at": 7, "by": "joel"});
    keep(&state, NAME, &lifted);
    let resumes = to_builder(look(&mut carrier, &in_work, &state, 10_000, &mut here));

    assert_eq!(
        (first, next, resumes),
        (
            vec![gave_in(NAME, "builder", "work", Gift::Stop)],
            Vec::new(),
            vec![
                gave(NAME, "builder", Gift::Resume),
                gave_in(NAME, "builder", "work", Gift::Resume)
            ]
        ),
        "a machine noted before realms were named reads as one of no realm, so \
         a stop that stands is given it once more in the realm it is listed in \
         now, and its resume goes to both"
    );
    assert_eq!(
        (
            asked_with(&here, "mycelium run --need machine=builder --").len(),
            runs_in(&here, "work")
        ),
        (1, 2),
        "which costs the stop's run again in the realm, and the resume's in \
         mycelium's own realm beside it"
    );
    let _ = fs::remove_dir_all(&state);
}

/// The realms `noted` names the builder in, each with whether it is
/// noted there as asked, of which no more is known.
fn asking_in(noted: &Value) -> Vec<(String, bool)> {
    let machines = noted["machines"].as_array().cloned().unwrap_or_default();
    let builder = machines.iter().filter(|one| one["machine"] == "builder");
    builder
        .map(|one| {
            let realm = one["realm"].as_str().unwrap_or_default().to_owned();
            (realm, one["holds"] == "asking")
        })
        .collect()
}

#[test]
fn a_name_two_realms_list_is_noted_as_asked_in_each_before_anything_is_put() {
    let state = scratch("node-twice-noted-first");
    keep(&state, NAME, &heard("slack:C1:1.000000"));
    let mut here = peeking(&state);

    Carrier::default().carry(&in_two_realms(), &state, "here", 0, &mut here);

    let first = noted_at_first_put(&here, 0);
    assert_eq!(
        asking_in(&first),
        [("work".to_owned(), true), ("personal".to_owned(), true)],
        "as the stop is first put anywhere, its note names the builder as asked \
         in each realm that lists it, so a daemon cut off there finds it owed \
         the stop in both: {first}"
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn an_end_put_in_one_realm_leaves_the_name_noted_as_it_was_in_a_realm_that_waits() {
    let state = scratch("node-twice-end-waits");
    keep(&state, NAME, &heard("slack:C1:1.000000"));
    let named = in_two_realms();
    let mut here = peeking(&state);
    let mut carrier = Carrier::default();
    carrier.carry(&named, &state, "here", 0, &mut here);
    // Another stop fails in one realm, which then waits a minute.
    keep(&state, LATER, &heard("slack:C2:2.000000"));
    here.machine.refusing = Some("run --realm personal --need machine=builder");
    carrier.carry(&named, &state, "here", 1_000, &mut here);
    here.machine.refusing = None;
    fs::remove_file(state.join(format!("stops/{NAME}.json"))).expect("kept here no longer");
    let asked = here.machine.asked.len();

    carrier.carry(&named, &state, "here", 2_000, &mut here);

    let ending = noted_at_first_put(&here, asked);
    assert_eq!(
        asking_in(&ending),
        [("work".to_owned(), true), ("personal".to_owned(), false)],
        "as the stop's end is first put, its note names the builder as asked in \
         the realm the end goes to, and as it was in the realm that waits, which \
         is put nothing yet: {ending}"
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn a_realm_that_waits_is_noted_as_lacking_a_stop_its_name_holds_in_another() {
    let state = scratch("node-twice-waits");
    keep(&state, LATER, &heard("slack:C2:2.000000"));
    let in_work = Plan {
        realms: vec!["work".to_owned()],
        ..in_two_realms()
    };
    let mut here = machine();
    let mut carrier = Carrier::default();
    look(&mut carrier, &in_work, &state, 0, &mut here);
    // A stop heard since fails in the other realm, which then waits.
    keep(&state, NAME, &heard("slack:C1:1.000000"));
    here.refusing = Some("run --realm personal --need machine=builder");

    look(&mut carrier, &in_two_realms(), &state, 1_000, &mut here);

    assert_eq!(
        (unreached(&state, LATER), runs_in(&here, "personal")),
        (vec!["builder".to_owned()], 1),
        "a stop the name holds in one realm is put nothing in another that \
         waits after a stop that failed there, and its note names the name \
         as lacking it in that realm, so Joel's row does: {:?}",
        here.asked
    );
    let _ = fs::remove_dir_all(&state);
}
