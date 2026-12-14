//! What the list of stops says, after them, of stops that may stand
//! on other machines with none standing here for them.

use std::fs;
use std::path::Path;

use serde_json::{Value, json};

use super::super::{elsewhere, unfinished};
use super::state;
use crate::pause::SAID_MOST;

/// What a line of a machine owed says last: where the notes are.
fn under(state: &Path) -> String {
    let carried = state.join("carried");
    format!(
        "; the daemon's notes of what it gave are under {}",
        carried.display()
    )
}

/// Notes under `state` what each of `machines` holds of the stop kept
/// under `name`, as the daemon notes what it gave.
fn noted(state: &Path, name: &str, machines: &[(&str, Value)]) {
    let carried = state.join("carried");
    fs::create_dir_all(&carried).expect("a folder for the notes");
    let machines: Vec<Value> = machines
        .iter()
        .map(|(machine, holds)| json!({"machine": machine, "realm": null, "holds": holds}))
        .collect();
    let note = json!({"machines": machines, "sent": 5});
    fs::write(carried.join(format!("{name}.json")), note.to_string()).expect("a note is written");
}

/// A stop's record under `name`, resumed at `resumed` or standing.
fn record(name: &str, resumed: Option<u64>) -> Value {
    json!({"id": name, "shadow": false, "reaches": ["all"], "resumed": resumed})
}

/// Keeps `record` among the stops of `state`.
fn kept(state: &Path, record: &Value) {
    let name = record["id"].as_str().expect("a record names its stop");
    fs::write(state.join(format!("stops/{name}.json")), record.to_string())
        .expect("a record is written");
}

#[test]
fn the_list_says_each_machine_owed_a_resume_or_an_end_and_what_went_unread() {
    let state = state("elsewhere");
    kept(&state, &record("resumed", Some(7)));
    let lacks = json!("lacking");
    noted(
        &state,
        "resumed",
        &[("far", record("resumed", None)), ("spare", lacks.clone())],
    );
    // Two stops kept here no longer, one machine noted under both.
    let ended = record("gone", Some(9));
    noted(
        &state,
        "gone",
        &[
            ("room", record("gone", None)),
            ("near", Value::Null),
            ("maybe", json!({})),
            ("done", ended),
            ("spare", lacks),
        ],
    );
    let asking = [("near", Value::Null), ("asked", json!("asking"))];
    noted(&state, "gone-too", &asking);
    let torn = state.join("carried/torn.json");
    fs::write(&torn, "{").expect("a note torn");
    assert_eq!(
        elsewhere(&state),
        [
            format!(
                "far is still owed the resume of a stop resumed here, which the daemon \
                 gives, trying until it takes it{}",
                under(&state)
            ),
            format!(
                "asked, maybe, near and room are still owed the end of a stop kept here \
                 no longer, which the daemon gives, trying until each takes it{}",
                under(&state)
            ),
            format!(
                "a stop given to other machines, or what is noted of one, couldn't be read \
                 here ({}), so agents on one may stay stopped",
                torn.display()
            ),
        ],
        "a line each, in this order: the machines that may hold a copy standing of a \
         stop resumed here; those that may hold one of a stop kept here no longer, \
         each named once and in name order however many such stops name it, one \
         asked the end and one left unknown by an end that failed among them, and none \
         noted as holding its copy resumed or as lacking the stop; and what went \
         unread, by its path; each line of a machine owed says where the notes are"
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn a_machine_owed_is_named_with_the_realm_it_is_noted_in_and_in_order() {
    let state = state("elsewhere-realms");
    kept(&state, &record("resumed", Some(7)));
    let note = |name: &str, noted: &[(&str, Option<&str>)]| {
        let holds = record(name, None);
        let machines: Vec<Value> = noted
            .iter()
            .map(|(machine, realm)| json!({"machine": machine, "realm": realm, "holds": holds}))
            .collect();
        let note = json!({"machines": machines, "sent": 5});
        let carried = state.join("carried");
        fs::create_dir_all(&carried).expect("a folder for the notes");
        fs::write(carried.join(format!("{name}.json")), note.to_string()).expect("a note");
    };
    let room = |realm| ("room", realm);
    note(
        "resumed",
        &[
            room(Some("work")),
            room(None),
            ("attic", Some("work")),
            room(Some("home")),
            ("", Some("work")),
            (" ", Some("work")),
        ],
    );
    note(
        "gone",
        &[
            room(Some("wo\nrk")),
            ("attic", Some("work")),
            room(Some("home")),
            room(None),
        ],
    );
    let owed = |named: &str, what: &str| {
        format!(
            "{named} are still owed {what}, which the daemon gives, trying until each \
             takes it{}",
            under(&state)
        )
    };
    assert_eq!(
        elsewhere(&state),
        [
            owed(
                "2 machines with no usable name (in work), attic (in work), room, room (in \
                 home) and room (in work)",
                "the resume of a stop resumed here"
            ),
            owed(
                "attic (in work), room, room (in home) and room (in (not to the letter) \
                 'wo rk')",
                "the end of a stop kept here no longer"
            ),
        ],
        "a machine noted in a realm is said with it, on one line, so one name noted \
         in two realms is said as two, which it may be; each line is in order of \
         name and then of realm, so a name in a realm comes before a later name in \
         none, and of one name the one in no realm is first, however the note has \
         them; two of no name noted in one realm are said by their number, the \
         realm after it"
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn a_machine_owed_is_named_once_as_it_is_said_and_past_eight_the_rest_are_counted() {
    let state = state("elsewhere-names");
    let stands = record("gone", None);
    let wide = " ".repeat(401);
    let padded = format!("room{}", " ".repeat(400));
    let fits = "b".repeat(SAID_MOST);
    let middle = "c".repeat(SAID_MOST - 1);
    let long = format!("a{middle}z");
    let cut = format!("'a{} ... {}z'", &middle[..SAID_MOST - 101], &middle[..99]);
    let odd = [
        "",
        " ",
        "\u{ad}",
        &wide,
        &long,
        &fits,
        "room",
        "room\u{200b}",
        &padded,
        "far took its end, so no machine",
        "far  took its end, so no machine",
    ];
    let held = |names: &[&str]| -> Vec<(String, Value)> {
        let one = |name: &&str| ((*name).to_owned(), stands.clone());
        names.iter().map(one).collect()
    };
    let note = |name: &str, machines: &[(String, Value)]| {
        let machines: Vec<(&str, Value)> = machines
            .iter()
            .map(|(machine, holds)| (machine.as_str(), holds.clone()))
            .collect();
        noted(&state, name, &machines);
    };
    note("gone", &held(&["room", "room\u{200b}"]));
    let one = elsewhere(&state);
    note("gone", &held(&["room ", "room\u{200b}"]));
    let alike = elsewhere(&state);
    note("gone", &held(&odd));
    let few = elsewhere(&state);
    let many: Vec<String> = (0..10).map(|n| format!("m{n}")).collect();
    let many: Vec<&str> = many.iter().map(String::as_str).collect();
    note("gone-too", &held(&many));
    let most = elsewhere(&state);
    let owed = "still owed the end of a stop kept here no longer, which the daemon gives, \
                trying until each takes it";
    let (not, far) = ("(not to the letter)", "'far took its end, so no machine'");
    assert_eq!(
        alike,
        vec![format!(
            "{not} 'room' (2 named so) are {owed}{}",
            under(&state)
        )],
        "two machines said alike, neither shown to the letter, are named once with \
         how many are named so and told as the two they are, each owed its own"
    );
    assert_eq!(
        (one, few, most),
        (
            vec![format!("room and {not} 'room' are {owed}{}", under(&state))],
            vec![format!(
                "4 machines with no usable name, {not} {cut}, {fits}, {not} \
                 {far}, {far}, room and {not} 'room' (2 named so) are {owed}{}",
                under(&state)
            )],
            vec![format!(
                "4 machines with no usable name, {not} {cut}, {fits}, {not} \
                 {far}, {far}, m0, m1, m2 and 10 more are {owed}{}",
                under(&state)
            )]
        ),
        "a name nothing of which is drawn, empty, of blanks, however many, or of a \
         character never drawn, is said as nameless, never as the mark of a cut, \
         since a run of blanks counts as nothing at either end of a name, so one \
         padded past what is kept is said by its word; one of more characters than \
         are kept is cut to its start and its end, and one of as many is said whole; \
         one of more than a word, as one cut is, is said in quotes, so \
         it can't pass for the line's own words, and one shown other than as it \
         is, cut, closed or without what is never drawn, is marked, so it reads as \
         no machine whose name is what is shown; those said alike, a run of blanks \
         apart or a character never drawn, are named once with how many are \
         named so, and those of nothing drawn by their number, as machines \
         with no usable name; past eight names the rest are counted, each of \
         them, the two named alike as two"
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn the_list_says_what_a_stop_on_everything_that_stands_no_longer_holds_still() {
    let state = state("unfinished");
    let none = unfinished(&state);
    let paused = state.join("paused");
    fs::create_dir_all(&paused).expect("a folder for what stops paused");
    let reached = json!({"machine": "mac\n1", "realm": null, "asked": true});
    let mut pause = json!({"id": "stop-all-1", "undone": null, "froze": ["jobs\n1.service"],
        "machines": [reached]});
    let write = |pause: &Value| {
        fs::write(paused.join("stop-all-1.json"), pause.to_string()).expect("a pause is written");
    };
    write(&pause);
    let lost = unfinished(&state);
    kept(&state, &record("stop-all-1", None));
    let stands = unfinished(&state);
    kept(&state, &record("stop-all-1", Some(7)));
    let resumed = unfinished(&state);
    // A pause torn beside it is said after it, and whatever stands.
    let torn = paused.join("torn.json");
    fs::write(&torn, "{").expect("a pause torn");
    let both = unfinished(&state);
    kept(&state, &record("stop-all-1", None));
    let beside = unfinished(&state);
    kept(&state, &record("stop-all-1", Some(7)));
    pause["undone"] = json!(9);
    write(&pause);
    let unread = unfinished(&state);
    fs::remove_file(&torn).expect("the torn pause goes");
    let undone = unfinished(&state);
    let line = "a stop on everything that doesn't read as standing here isn't all undone, \
                as what is kept of it reads: still jobs 1.service frozen, (not to the \
                letter) 'mac 1' not yet resumed";
    let line = vec![line.to_owned()];
    assert_eq!(
        (none, lost, stands, resumed, undone),
        (
            Vec::new(),
            line.clone(),
            Vec::new(),
            line.clone(),
            Vec::new()
        ),
        "what a stop on everything paused that isn't undone yet is said where its \
         record is gone or resumed, as what is kept of it reads, with each machine \
         its press asked that isn't resumed, as its record keeps them, \
         in quotes and marked where its name isn't shown as it is, and what it froze \
         by a name closed as a path unread is; nothing is said of \
         one that stands, which the list names, of one all undone, or where none \
         paused anything"
    );
    let opens = format!(
        "what a stop paused here couldn't be read ({}: ",
        torn.display()
    );
    let is_unread = |said: &String| {
        said.starts_with(&opens)
            && said.ends_with(
                "), so what it froze, stopped or refused here may stay so until it reads",
            )
    };
    assert!(
        both.len() == 2
            && both[0] == line[0]
            && is_unread(&both[1])
            && [&beside, &unread]
                .iter()
                .all(|said| said.len() == 1 && is_unread(&said[0])),
        "what a stop paused here that can't be read is said by its path: after what \
         a stop that stands no longer holds still, where both are, and alone beside \
         a stop that stands and beside one undone, since nothing undoes it, so the \
         list doesn't pass it over: {both:?} {beside:?} {unread:?}"
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn the_list_says_nothing_of_a_machine_whose_copy_has_a_stop_standing_here_or_stands_no_longer() {
    let state = state("elsewhere-none");
    let unnoted = elsewhere(&state);
    kept(&state, &record("stands", None));
    noted(&state, "stands", &[("far", record("stands", None))]);
    noted(
        &state,
        "gone",
        &[
            ("done", record("gone", Some(9))),
            ("spare", json!("lacking")),
        ],
    );
    assert_eq!(
        (unnoted, elsewhere(&state)),
        (Vec::new(), Vec::new()),
        "with no note kept nothing is said, and nothing of a copy whose stop stands \
         here, which the list names, or of a stop kept here no longer that each \
         machine noted holds as resumed or lacks"
    );
    let _ = fs::remove_dir_all(&state);
}
