//! Cases of what a rehearsal asks, from what the node says of its
//! session to what is served and kept: the same road a real ask of
//! the person's takes, ending on no list, count or file of his.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::Instant;

use serde_json::{Value, json};

use super::tests::paths_in;
use super::{Heard, Paths, Still};
use crate::floor::Whose;
use crate::inputs::Inputs;
use crate::served::Served;
use crate::wants;
use crate::wants::kept::{Gave, Kept};
use crate::wants::rehearsed::{FILE, KIND, Rehearsals};

/// Noon on 18 December, as a want says its start and in milliseconds.
const AT: &str = "2026-12-18T12:00:00.000Z";
const NOON: i64 = 1_797_595_200_000;

/// The key SKIFF's ask is served under as a rehearsal's, and as his.
const REHEARSED: &str = "rehearsal-want:agents:SKIFF";
const HIS: &str = "want:agents:SKIFF";

/// An empty folder of the case `name`'s own, and the daemon's paths
/// in it.
fn scratch(name: &str) -> (PathBuf, Paths) {
    let named = format!("agents-rehearsed-{name}-{}", std::process::id());
    let folder = std::env::temp_dir().join(named);
    let _ = fs::remove_dir_all(&folder);
    let paths = paths_in(&folder);
    (folder, paths)
}

/// SKIFF's session as the node lists it, running here: asking which
/// tide where `asks`, its want bearing the word where `wants_say` and
/// its row where `row_says`.
fn skiff(asks: bool, wants_say: bool, row_says: bool) -> Value {
    let mut row = json!({"key": "session:a", "standing": "running", "here": true,
        "presence": {"addresses": ["SKIFF"], "session": "s-a"}});
    if asks {
        row["presence"]["wants"] = json!({"kind": "question", "said": "Which tide?",
            "since": AT, "ask": {"choices": [{"value": "ebb", "label": "Ebb"}]}});
    }
    if asks && wants_say {
        row["presence"]["wants"]["rehearsal"] = json!(true);
    }
    if row_says {
        row["rehearsal"] = json!(true);
    }
    row
}

/// SKIFF's rehearsal, asking.
fn rehearsing() -> Value {
    skiff(true, true, true)
}

/// The node's listing of `rows`, whole.
fn listing(rows: &[Value]) -> Heard {
    Heard::Sessions(json!({"records": rows}))
}

/// One thing a source said, heard at `ms`.
fn heard_at(inputs: &mut Inputs, paths: &Paths, said: Heard, ms: i64) {
    let on = (Instant::now(), ms);
    let _ = inputs.heard_all(vec![said], &mut Still::default(), paths, on);
}

/// Inputs that heard the node list `rows` at noon.
fn hearing(paths: &Paths, rows: &[Value]) -> Inputs {
    let mut inputs = Inputs::default();
    heard_at(&mut inputs, paths, listing(rows), NOON);
    inputs
}

/// Every record served as the rows are made at `ms`, by its key.
fn served(inputs: &Inputs, ms: i64) -> BTreeMap<String, Value> {
    let mut served = Served::default();
    let _ = served.take(inputs.made_as(u128::try_from(ms).unwrap_or(0)));
    let keyed = |one: &Value| (one["key"].as_str().unwrap_or("").to_owned(), one.clone());
    served.all().map(keyed).collect()
}

/// How SKIFF's row stands among what is `served`.
fn state(served: &BTreeMap<String, Value>) -> &Value {
    &served["row:agents:SKIFF"]["row"]["held"]["state"]
}

/// The asks the file at `path` keeps, none where there is no file.
fn asks_in(path: &Path) -> Vec<Value> {
    let Ok(text) = fs::read_to_string(path) else {
        return Vec::new();
    };
    let kept: Value = serde_json::from_str(&text).expect("the file reads");
    kept["asks"].as_array().cloned().unwrap_or_default()
}

/// The files beside the daemon's others that keep his asks and what
/// rehearsals ask.
fn files(paths: &Paths) -> (PathBuf, PathBuf) {
    (
        paths.kept.with_file_name(wants::kept::FILE),
        paths.kept.with_file_name(FILE),
    )
}

/// The one case that fails if anything of a rehearsal reaches what the
/// person reads: served beside the same session asking nothing, a
/// rehearsal's ask adds one record of its own kind, bearing the word,
/// and moves nothing else: its row and its drawer stand as those of
/// one asking nothing do, letter for letter, where its drawer said
/// what it asked under the words that say what a session needs him
/// for. No
/// record of kind `want` is served, so For You lists none and the
/// bell rings for none; no row or count of his reads otherwise; and
/// the file that keeps his asks holds none. The same ask with no word
/// said is his: a want, a row that needs him.
#[test]
fn a_rehearsals_ask_reaches_no_list_count_or_ring_of_the_persons() {
    let (folder, paths) = scratch("his");
    let asking = served(&hearing(&paths, &[rehearsing()]), NOON);
    let (his_file, rehearsed_file) = files(&paths);
    let kept = (asks_in(&his_file).len(), asks_in(&rehearsed_file).len());
    let quiet = served(&hearing(&paths, &[skiff(false, false, true)]), NOON);

    let record = asking.get(REHEARSED).expect("a rehearsal's ask is served");
    assert_eq!(
        (
            &record["kind"],
            &record["rehearsal"],
            &record["wants"],
            &record["address"]
        ),
        (
            &json!(KIND),
            &json!(true),
            &json!("question"),
            &json!("SKIFF")
        ),
        "a rehearsal's ask isn't served as a record of its kind bearing the word"
    );
    let wants: Vec<&String> = (asking.iter())
        .filter(|(_, one)| one["kind"] == "want")
        .map(|(key, _)| key)
        .collect();
    assert_eq!(
        wants,
        Vec::<&String>::new(),
        "a want of his is served of a rehearsal"
    );
    let moved: Vec<&String> = (asking.iter())
        .filter(|(key, one)| quiet.get(*key) != Some(one))
        .map(|(key, _)| key)
        .chain(quiet.keys().filter(|key| !asking.contains_key(*key)))
        .collect();
    assert_eq!(
        moved,
        [REHEARSED],
        "a rehearsal's ask moved more than its own record"
    );
    assert_eq!(
        kept,
        (0, 1),
        "as (asks in the file of his, asks in the rehearsals')"
    );

    let (_, others) = scratch("his-own");
    let own = served(&hearing(&others, &[skiff(true, false, false)]), NOON);
    assert_eq!(
        (
            own.contains_key(HIS),
            own.contains_key(REHEARSED),
            state(&own).clone()
        ),
        (true, false, json!("needs")),
        "the same ask with no word said isn't his"
    );
    let whole = |paths: &Paths, row: Value| {
        use crate::mycelium::{PLACE, SUMMARY};
        let made = crate::contract::made_at(&hearing(paths, &[row]), PLACE, &[SUMMARY], NOON);
        made.get(SUMMARY).map(|one| one["summary"]["waits"].clone())
    };
    assert_eq!(
        (
            whole(&paths, rehearsing()),
            whole(&others, skiff(true, false, false))
        ),
        (Some(json!(false)), Some(json!(true))),
        "as (whether the whole says anything waits on him: a rehearsal asking, he asked)"
    );
    let _ = fs::remove_dir_all(&folder);
}

/// Home and Cells count, sort and head a rehearsal as the same
/// session asking nothing: every record of each place is the same,
/// letter for letter, where the same ask with no word said moves the
/// place, so the case would see a count of his that read one.
#[test]
fn the_myceliums_places_read_a_rehearsal_as_a_session_asking_nothing() {
    let (folder, paths) = scratch("places");
    let (other, others) = scratch("places-his");
    let made = |paths: &Paths, row: Value, place: &str| {
        crate::contract::made_at(&hearing(paths, &[row]), place, &[], NOON)
    };
    for place in [crate::mycelium::PLACE, crate::cells_place::PLACE] {
        let quiet = made(&paths, skiff(false, false, true), place);
        assert_ne!(quiet.len(), 0, "nothing is made of {place}");
        assert_eq!(
            made(&paths, rehearsing(), place),
            quiet,
            "a rehearsal's ask moved {place}"
        );
        assert_ne!(
            made(&others, skiff(true, false, false), place),
            made(&others, skiff(false, false, false), place),
            "the same ask of his moved nothing of {place}, so this case holds nothing"
        );
    }
    let _ = fs::remove_dir_all(&folder);
    let _ = fs::remove_dir_all(&other);
}

/// Where only one of the two words says it, the ask is his whole: a
/// want that bears no word, a row that needs him, kept in his file.
/// A disagreement shows the row and loses no request.
#[test]
fn a_disagreement_over_a_rehearsal_is_served_and_kept_as_his() {
    for (name, row) in [
        ("row-alone", skiff(true, false, true)),
        ("want-alone", skiff(true, true, false)),
    ] {
        let (folder, paths) = scratch(name);
        let served = served(&hearing(&paths, &[row]), NOON);
        let (his_file, rehearsed_file) = files(&paths);
        let want = served.get(HIS).expect("a want of his");
        assert_eq!(
            (want.get("rehearsal"), served.get(REHEARSED)),
            (None, None),
            "{name}: a want served in a disagreement bears the word, or a rehearsal's \
             record stands beside it"
        );
        assert_eq!(state(&served), "needs", "{name}: its row doesn't need him");
        assert_eq!(
            (asks_in(&his_file).len(), asks_in(&rehearsed_file).len()),
            (1, 0),
            "{name}: as (asks in the file of his, asks in the rehearsals')"
        );
        let _ = fs::remove_dir_all(&folder);
    }
}

/// A rehearsal's ask whose session goes unheard stands on, served as a
/// rehearsal's and said unheard, through a start of the daemon: its
/// mark is in what is kept. A daemon that reads only the file of his
/// asks, as one from before this kind does, finds no ask there.
#[test]
fn an_unheard_rehearsals_ask_stays_a_rehearsals_through_a_start() {
    let (folder, paths) = scratch("unheard");
    let mut inputs = hearing(&paths, &[rehearsing()]);
    heard_at(&mut inputs, &paths, listing(&[]), NOON + 1_000);
    let (his_file, rehearsed_file) = files(&paths);
    let read = |served: &BTreeMap<String, Value>| {
        let one = served.get(REHEARSED).cloned().unwrap_or_default();
        let said = ["kind", "rehearsal", "unheard", "rings"].map(|part| one[part].clone());
        (said, served.contains_key(HIS))
    };
    let unheard = ([json!(KIND), json!(true), json!(true), json!(false)], false);
    assert_eq!(
        read(&served(&inputs, NOON + 1_000)),
        unheard,
        "as (its kind, its word, unheard, ringing; whether a want of his is served)"
    );

    let mut started = Inputs {
        kept_wants: Kept::read(&his_file).0,
        rehearsals: Rehearsals::read(&rehearsed_file),
        ..Inputs::default()
    };
    assert_eq!(
        (
            started.kept_wants.records().count(),
            asks_in(&his_file).len()
        ),
        (0, 0),
        "a daemon reading the file of his asks finds a rehearsal's there"
    );
    assert_eq!(
        read(&served(&started, NOON + 2_000)),
        unheard,
        "a daemon started again serves it otherwise"
    );
    heard_at(&mut started, &paths, listing(&[]), NOON + 3_000);
    assert_eq!(
        read(&served(&started, NOON + 3_000)),
        unheard,
        "it left once the node listed no session under its address"
    );
    heard_at(&mut started, &paths, listing(&[rehearsing()]), NOON + 4_000);
    let again = served(&started, NOON + 4_000);
    assert_eq!(
        (&again[REHEARSED]["unheard"], again.contains_key(HIS)),
        (&Value::Null, false),
        "said again by its session, it isn't served as that session makes it"
    );
    let _ = fs::remove_dir_all(&folder);
}

/// A hand's answer to an unheard rehearsal's ask is kept by the
/// rehearsals' keep and never by his: told the loop as a rehearsal's,
/// it answers the ask there, is handed once its session says the ask
/// again, and how the handing went is taken there too. His keep holds
/// nothing of it at any step, and what he saved for later of an ask
/// of his own is not let go by the rehearsals' turn.
#[test]
fn a_hands_answer_is_kept_owed_and_given_by_the_rehearsals_keep_alone() {
    let (folder, paths) = scratch("answered");
    let _ = crate::rehearsal::said();
    let mut inputs = hearing(&paths, &[rehearsing()]);
    heard_at(&mut inputs, &paths, listing(&[]), NOON + 1_000);
    let mut lines = vec![crate::rehearsal::said()];
    let answer = json!({"want": format!("question@{AT}"), "value": "ebb"});
    let kept = Heard::KeptAnswer("SKIFF".to_owned(), answer, NOON + 2_000);
    heard_at(
        &mut inputs,
        &paths,
        Heard::Rehearsed(Box::new(kept)),
        NOON + 2_000,
    );
    lines.push(crate::rehearsal::said());
    let (his_file, rehearsed_file) = files(&paths);
    let his = |inputs: &Inputs| {
        let held = inputs.kept_wants.records().count() + inputs.kept_wants.answered_names().len();
        held + asks_in(&his_file).len()
    };
    assert_eq!(
        (inputs.rehearsals.answered().len(), his(&inputs)),
        (1, 0),
        "as (asks of a rehearsal's a hand answered, what his keep and its file hold)"
    );
    assert!(
        asks_in(&rehearsed_file)[0]["answeredAt"].is_number(),
        "the rehearsals' file doesn't say its ask was answered: {}",
        asks_in(&rehearsed_file)[0]
    );
    assert_eq!(
        served(&inputs, NOON + 2_000).get(REHEARSED),
        None,
        "an ask a hand answered is served on"
    );

    heard_at(&mut inputs, &paths, listing(&[rehearsing()]), NOON + 3_000);
    lines.push(crate::rehearsal::said());
    let give = inputs.rehearsals.to_give(NOON + 3_000);
    assert_eq!(
        (give.len(), inputs.kept_wants.to_give(NOON + 3_000).len()),
        (1, 0),
        "as (answers the rehearsals' keep hands the node, answers his does)"
    );
    let given = Heard::WantGiven("SKIFF".to_owned(), Gave::Took);
    heard_at(
        &mut inputs,
        &paths,
        Heard::Rehearsed(Box::new(given)),
        NOON + 3_001,
    );
    heard_at(
        &mut inputs,
        &paths,
        listing(&[skiff(false, false, true)]),
        NOON + 4_000,
    );
    lines.push(crate::rehearsal::said());
    let left = format!(
        "agents: of a rehearsal's want, the person read as its hand: SKIFF's question at \
         {AT} went: answered by its hand and taken; proved to the daemon's serving; the \
         drawing and the bell by real asks"
    );
    assert_eq!(
        lines,
        [vec![], vec![], vec![], vec![left]],
        "what the keep said of a rehearsal's ask: as it came and went unheard, as a hand \
         answered it, as its session said it again, and as that session took the answer"
    );
    assert_eq!(
        (inputs.rehearsals.answered().len(), his(&inputs)),
        (0, 0),
        "an answer its session took is owed on, or his keep holds something of it"
    );
    assert_eq!(
        asks_in(&rehearsed_file).len(),
        0,
        "the rehearsals' file keeps it on"
    );
    let _ = fs::remove_dir_all(&folder);
}

/// A rehearsal's ask that leaves as its session comes back without it
/// is said in a rehearsal's words and is no pain: the same leaving of
/// an ask of his is a row of his lost, said as one and counted.
#[test]
fn a_rehearsals_ask_that_leaves_unanswered_is_no_pain_of_the_persons() {
    let left = |name: &str, asking: Value, back: Value| {
        let (folder, paths) = scratch(name);
        let mut inputs = hearing(&paths, &[asking]);
        heard_at(&mut inputs, &paths, listing(&[]), NOON + 1_000);
        let _ = (crate::rehearsal::said(), crate::pained::said());
        let later = NOON + 2_000 + 10 * wants::kept::BACK_FOR_MS;
        for at in [NOON + 2_000, later] {
            heard_at(
                &mut inputs,
                &paths,
                listing(std::slice::from_ref(&back)),
                at,
            );
        }
        let _ = fs::remove_dir_all(&folder);
        (crate::rehearsal::said(), crate::pained::said())
    };
    let theirs = left("left", rehearsing(), skiff(false, false, true));
    let his = left(
        "left-his",
        skiff(true, false, false),
        skiff(false, false, false),
    );
    let reworded = format!(
        "agents: of a rehearsal's want, the person read as its hand: SKIFF's question at \
         {AT} went: its session returned without it; proved to the daemon's serving; the \
         drawing and the bell by real asks"
    );
    let line = format!("agents: SKIFF's question at {AT} left: its session came back without it");
    let pain = (line, crate::pained::Pain::CameBack);
    assert_eq!(
        (theirs, his),
        ((vec![reworded], vec![]), (vec![], vec![pain])),
        "as (lines said in a rehearsal's words, pains said), of a rehearsal's ask and of his"
    );
}

/// What is served is held as his asks and as rehearsals' apart, the
/// journal told of each in its own words: a rehearsal's ask as it
/// comes, and, once its session asks the same with no word, an ask of
/// his reaching here and the rehearsal's served no more.
#[test]
fn the_journal_is_told_what_is_served_of_his_asks_and_of_rehearsals_apart() {
    let (folder, paths) = scratch("held");
    let mut inputs = hearing(&paths, &[rehearsing()]);
    let (his, theirs) = (wants::Wants::default(), wants::Wants::default());
    let held = |inputs: &Inputs, ms: i64| {
        let mut served = Served::default();
        let _ = served.take(inputs.made_as(u128::try_from(ms).unwrap_or(0)));
        inputs.rehearsals.held((&his, &theirs), &served, ms)
    };
    let came = held(&inputs, NOON);
    heard_at(
        &mut inputs,
        &paths,
        listing(&[skiff(true, false, false)]),
        NOON + 2_000,
    );
    let went = held(&inputs, NOON + 2_000);
    let _ = fs::remove_dir_all(&folder);
    let served = format!(
        "(question) since {AT}, offering 1 answer, its session heard, not put off; the bell: \
         rings; proved to the daemon's serving; the drawing and the bell by real asks"
    );
    assert_eq!(
        (came, went),
        (
            vec![format!(
                "agents: a rehearsal's want of SKIFF arrived: it would serve as {served}"
            )],
            vec![
                "agents: a want of SKIFF (question) reached here 2000 ms after it began".to_owned(),
                format!(
                    "agents: a rehearsal's want of SKIFF is served no more, no answer to it \
                     held: it served as {served}"
                ),
            ]
        ),
        "as (the journal's lines of a rehearsal's ask served, those once its session asks \
         him the same)"
    );
}

/// What he saved for later of an ask of his own stands through the
/// rehearsals' turn of the keeping: read against a rehearsal's
/// records, none of which is his, every ask he saved was let go as
/// asked no more.
#[test]
fn an_ask_he_saved_for_later_stands_through_the_rehearsals_turn() {
    let (folder, paths) = scratch("saved");
    let mut dory = skiff(true, false, false);
    dory["key"] = json!("session:d");
    dory["presence"]["addresses"] = json!(["DORY"]);
    let rows = [dory, rehearsing()];
    let mut inputs = hearing(&paths, &rows);
    let stood = served(&inputs, NOON)["want:agents:DORY"].clone();
    let known = stood["known"].as_str().unwrap_or_default().to_owned();
    let sum = stood["sum"].as_str().unwrap_or_default().to_owned();
    let at = u128::try_from(NOON + 1_000).unwrap_or(0);
    let later = Heard::PutOffWant(known, sum, at, wants::NotNow::Later);
    heard_at(&mut inputs, &paths, later, NOON + 1_000);
    heard_at(&mut inputs, &paths, listing(&rows), NOON + 2_000);
    assert!(
        inputs.put_off.saves(),
        "an ask of his saved for later was let go beside a rehearsal"
    );
    let _ = fs::remove_dir_all(&folder);
}

/// What a rehearsal asks is told at once and let go at once, by the
/// making every move makes and no whole one: a hand that watches for
/// it waits on no pace, as the bell waits on none for an ask of his.
#[test]
fn a_light_making_tells_a_rehearsals_ask_and_lets_it_go() {
    let (folder, paths) = scratch("light");
    let now = u128::try_from(NOON).unwrap_or(0);
    let quiet = skiff(false, false, true);
    let mut inputs = hearing(&paths, std::slice::from_ref(&quiet));
    let mut served = Served::default();
    let _ = served.take(inputs.made_as(now));
    let mut light = |inputs: &Inputs| {
        let made = inputs.made_light(now, &served).expect("no row to come");
        let moved = served.take(made);
        let keys: Vec<Value> = moved.changed.iter().map(|one| one["key"].clone()).collect();
        (keys, moved.gone)
    };
    heard_at(&mut inputs, &paths, listing(&[rehearsing()]), NOON + 1_000);
    let came = light(&inputs);
    heard_at(&mut inputs, &paths, listing(&[quiet]), NOON + 2_000);
    let went = light(&inputs);
    let _ = fs::remove_dir_all(&folder);
    assert_eq!(
        (came, went),
        (
            (vec![json!(REHEARSED)], Vec::new()),
            (Vec::new(), vec![REHEARSED.to_owned()])
        ),
        "as what a light making told and let go: as a rehearsal's ask came, then as its \
         session took it back"
    );
    assert_eq!(
        (
            crate::served::LIGHT.contains(&KIND),
            crate::kinds::KNOWN.contains(&KIND)
        ),
        (true, true),
        "as (the kind is made light, the kind is one the daemon knows)"
    );
}

/// The rows are due the moment a hand's answer kept for a rehearsal
/// is due the node, as they are for an answer of his: the loop wakes
/// to hand it on, though nothing else moved.
#[test]
fn the_rows_come_due_as_a_hands_answer_is_due_the_node() {
    let made = NOON + 2_000;
    let mut inputs = Inputs::default();
    (inputs.made_on, inputs.made_at) = (crate::clock::date_of(made), made);
    assert!(!inputs.came_due(made), "nothing due");
    inputs.rehearsals = wants::rehearsed::tests::answered_parked();
    assert!(
        inputs.came_due(made),
        "a hand's answer due the node wakes nothing"
    );
}

/// What is told the loop of a rehearsal is the fleet's, by a name of
/// its own, and is one only while a rehearsal is weighed.
#[test]
fn what_the_loop_is_told_of_a_rehearsal_is_the_fleets() {
    let asked = || Heard::KeptAnswer("SKIFF".to_owned(), json!({}), NOON);
    assert!(
        matches!(asked().as_weighed(), Heard::KeptAnswer(..)),
        "his is a rehearsal's"
    );
    let weighed = crate::rehearsal::during(|| asked().as_weighed());
    assert!(
        matches!(&weighed, Heard::Rehearsed(inner) if matches!(**inner, Heard::KeptAnswer(..))),
        "a hand's answer isn't told as a rehearsal's"
    );
    assert_eq!(
        (weighed.name(), weighed.whose(), asked().whose()),
        ("rehearsed", Whose::Fleets, Whose::His),
        "as (its name, whose it is, whose his own answer is)"
    );
}
