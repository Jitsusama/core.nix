//! The cases of an answer that reached nobody: each let-go that
//! leaves no ask makes a record of its own, and what that record
//! says.

use std::fs;
use std::path::PathBuf;

use serde_json::{Value, json};

use super::super::tests::{AT, NOON, asks, served};
use super::super::{AT_MOST, GIVEN_AGAIN_MS, Gave, Heard, Kept, WORDS_AGAIN_MS, YES_STANDS_MS};
use super::*;

mod bound;
mod seen;
mod sent;

/// SKIFF's ask of `kind`, as wants.rs makes it of a session named
/// and saying a line.
fn asked(kind: &str) -> Value {
    let mut asked = asks("SKIFF", AT, "aa");
    asked["wants"] = json!(kind);
    asked["title"] = json!("Mend the Keel");
    asked["asked"] = json!("Run the deploy?");
    asked
}

/// SKIFF's ask `record` kept, its session gone unheard and `answer`
/// to it kept two milliseconds past noon.
fn answered(record: &Value, answer: Value) -> Kept {
    let mut kept = Kept::default();
    answer_in(&mut kept, record, answer);
    kept
}

/// As `answered`, in the keep `kept`.
fn answer_in(kept: &mut Kept, record: &Value, answer: Value) {
    answer_among(kept, std::slice::from_ref(record), record, answer);
}

/// As `answer_in`, SKIFF's ask heard as one of `made`.
fn answer_among(kept: &mut Kept, made: &[Value], record: &Value, mut answer: Value) {
    let kind = record["wants"].as_str().unwrap_or("");
    answer["want"] = json!(format!("{kind}@{AT}"));
    let _ = served(kept, made, Heard::Unheard, NOON);
    let _ = served(kept, &[], Heard::Unheard, NOON + 1);
    assert!(
        kept.answered("SKIFF", &answer, NOON + 2),
        "his answer wasn't kept"
    );
}

/// SKIFF's question that takes his own words, «the blue key» kept
/// to it and handed five times once its session is heard without
/// it, the first `refused` of those handings refused as reaching no
/// session: the ask, its keep and when the last handing's wait ends.
fn words_handed(refused: i64) -> (Value, Kept, i64) {
    let mut line = asked("question");
    line["answers"] = Value::Null;
    let mut kept = answered(&line, json!({"other": "the blue key"}));
    let _ = served(&mut kept, &[], Heard::Without, NOON + 1_000);
    let missed = Gave::Unhanded("no session goes by SKIFF".to_owned());
    for handing in 0..5 {
        let at = NOON + 31_000 + handing * WORDS_AGAIN_MS;
        let _ = served(&mut kept, &[], Heard::Without, at);
        assert_eq!(kept.to_give(at).len(), 1, "handing {handing} wasn't made");
        if handing < refused {
            let _ = kept.given("SKIFF", &missed);
        }
    }
    (line, kept, NOON + 31_000 + 5 * WORDS_AGAIN_MS)
}

/// The record served of his answer to SKIFF's `ask`, given two
/// milliseconds past noon and let go at `let_go` for `why`, saying
/// under `said` what he answered, and of his own words that they
/// are not cut.
fn record(ask: &Value, why: &str, let_go: i64, said: (&str, &str)) -> Value {
    let mut ask = ask.clone();
    // Nothing of such a record rings, the ask it bears least of all.
    let _ = ask.as_object_mut().map(|fields| fields.remove("rings"));
    let want = format!("{}@{AT}", ask["wants"].as_str().unwrap_or(""));
    let mut record = json!({
        "kind": "answer-ungiven",
        "key": format!("answer-ungiven:agents:SKIFF:{want}:{}", NOON + 2),
        "address": "SKIFF",
        "ask": ask,
        "answeredAt": NOON + 2,
        "answerRefused": why,
        "letGoAt": let_go,
    });
    record[said.0] = json!(said.1);
    if said.0 == "answerWords" {
        record["answerWordsCut"] = json!(false);
    }
    record
}

/// A yes half a day old, its session raising the gate no more: no
/// ask is left to say he answered, so a record of its own says who
/// asked, what, when he answered, why it reached nobody and what he
/// chose, by its label. It is no want and bears no row and no bell.
#[test]
fn an_old_yes_let_go_with_no_gate_left_stands_as_a_record_of_its_own() {
    let gate = asked("approval");
    let mut kept = answered(&gate, json!({"value": "yes"}));
    let let_go = NOON + YES_STANDS_MS + 2;
    let _ = kept.heard(&[], |_| Heard::Without, let_go);
    let stand = kept.ungiven().records();
    assert_eq!(
        stand,
        [record(&gate, OLD_YES, let_go, ("answerLabel", "Yes"))],
        "an old yes let go with no gate left stands as no record of its own"
    );
    let bare = |field: &str| stand.iter().all(|one| one.get(field).is_none());
    assert!(
        bare("row") && bare("rings"),
        "a record that asks nothing bears a row or a bell: {stand:?}"
    );
}

/// His own words, handed five times and never taken: the record says
/// them, as he typed them, and the journal still says none.
#[test]
fn words_of_his_never_taken_stand_as_a_record_saying_them() {
    let (line, mut kept, last) = words_handed(5);
    let lines = kept.heard(&[], |_| Heard::Without, last);
    assert_eq!(
        kept.ungiven().records(),
        [record(
            &line,
            NEVER_TAKEN,
            last,
            ("answerWords", "the blue key")
        )],
        "words never taken stand as no record of their own"
    );
    assert!(
        lines.iter().all(|line| !line.contains("blue")),
        "the journal says what he typed: {lines:?}"
    );
}

/// What he typed stands whole in the record, which says it is not
/// cut: his own words are dropped for no count (`let_words.rs`),
/// and this record is the one place left that says them.
#[test]
fn words_of_his_stand_whole_and_say_they_are_not_cut() {
    let mut line = asked("question");
    line["answers"] = Value::Null;
    let long = "é".repeat(2_000);
    let mut kept = answered(&line, json!({"other": long}));
    let _ = served(&mut kept, &[], Heard::Without, NOON + 1_000);
    let _ = served(&mut kept, &[], Heard::Without, NOON + 31_000);
    assert_eq!(kept.to_give(NOON + 31_000).len(), 1, "no words were handed");
    let _ = kept.given("SKIFF", &Gave::Refused("SKIFF takes no talk".to_owned()));
    let stand = kept.ungiven().records();
    assert_eq!(
        stand
            .first()
            .map(|one| (&one["answerWords"], &one["answerWordsCut"])),
        Some((&json!(long), &json!(false))),
        "what he typed is cut, or the record doesn't say it is whole"
    );
}

/// Words the node refuses as no talk it takes are let go at once:
/// the record says the node's why, on one line, from when they were
/// handed.
#[test]
fn an_answer_refused_as_words_stands_as_a_record_saying_the_nodes_why() {
    let question = asked("question");
    let mut kept = answered(&question, json!({"value": "yes"}));
    let _ = served(&mut kept, &[], Heard::Without, NOON + 1_000);
    let _ = served(&mut kept, &[], Heard::Without, NOON + 31_000);
    assert_eq!(kept.to_give(NOON + 31_000).len(), 1, "no words were handed");
    let _ = kept.given(
        "SKIFF",
        &Gave::Refused("SKIFF takes\nno \"talk\"".to_owned()),
    );
    assert_eq!(
        kept.ungiven().records(),
        [record(
            &question,
            "SKIFF takes no 'talk'",
            NOON + 31_000,
            ("answerLabel", "Yes")
        )],
        "an answer refused as words stands as no record of its own"
    );
}

/// A refusal that says nothing still leaves a why on the record.
#[test]
fn a_refusal_with_no_words_leaves_a_why_that_is_never_empty() {
    let mut kept = answered(&asked("question"), json!({"value": "yes"}));
    let _ = served(&mut kept, &[], Heard::Without, NOON + 1_000);
    let _ = served(&mut kept, &[], Heard::Without, NOON + 31_000);
    assert_eq!(kept.to_give(NOON + 31_000).len(), 1, "no words were handed");
    let _ = kept.given("SKIFF", &Gave::Refused(" \n".to_owned()));
    let stand = kept.ungiven().records();
    assert_eq!(
        stand.first().map(|one| &one["answerRefused"]),
        Some(&json!("no reason was given")),
        "a refusal with no words leaves an empty why"
    );
}

/// A yes kept for reach, let go as its session is heard without the
/// gate or asking something else, stands as a record that says
/// which.
#[test]
fn a_yes_kept_for_reach_let_go_with_no_gate_left_stands_as_a_record_of_its_own() {
    let gate = asked("approval");
    let yes = json!({"want": format!("approval@{AT}"), "value": "yes", "unreached": "out"});
    let other = asks("SKIFF", "2026-12-15T12:30:00.000Z", "bb");
    for (said, why) in [(vec![], BACK_WITHOUT), (vec![other], BACK_ASKING_ELSE)] {
        let mut kept = Kept::default();
        let _ = served(&mut kept, std::slice::from_ref(&gate), Heard::Held, NOON);
        assert!(kept.laid("SKIFF", &yes, NOON + 2).0, "his yes wasn't kept");
        let _ = kept.heard(&said, |_| Heard::Without, NOON + 61_000);
        assert_eq!(
            kept.ungiven().records(),
            [record(&gate, why, NOON + 61_000, ("answerLabel", "Yes"))],
            "a yes kept for reach let go with no gate left stands as no record of its own"
        );
    }
}

/// A yes kept for reach that the node holds, how it went not heard
/// yet, may have gone: let go there, its record says so and never
/// that it reached nobody for sure (DM2UB0 and VV0WMB, 2026-12-17).
/// A shell reads that from a mark, never from the sentence, and the
/// mark stands past a start as the sentence does. While the node may
/// yet say how the handing went the yes is let go by nothing its
/// session says (MAJWMS's core#14264), so no record is made until
/// the time given the node's word has passed.
#[test]
fn a_yes_on_its_way_as_it_is_let_go_stands_as_a_record_that_says_it_may_have_gone() {
    let gate = asked("approval");
    let yes = json!({"want": format!("approval@{AT}"), "value": "yes", "unreached": "out"});
    let other = asks("SKIFF", "2026-12-15T12:30:00.000Z", "bb");
    let holds = Heard::Holding { parked: true };
    for (name, said) in [("may", vec![]), ("may-else", vec![other])] {
        let beside = !said.is_empty();
        let path = scratch(name);
        let (mut kept, _) = Kept::read_with(&path, None);
        let _ = served(&mut kept, std::slice::from_ref(&gate), Heard::Held, NOON);
        assert!(kept.laid("SKIFF", &yes, NOON + 2).0, "his yes wasn't kept");
        let _ = kept.heard(&[], |_| holds, NOON + 2_000);
        assert_eq!(
            kept.to_give(NOON + 2_000).len(),
            1,
            "his yes wasn't handed the node for a session that holds"
        );
        let _ = kept.heard(&said, |_| Heard::Without, NOON + 3_000);
        assert_eq!(
            kept.ungiven().records(),
            Vec::<Value>::new(),
            "a yes with the node was let go before the node could say how it went"
        );
        let let_go = NOON + 2_000 + GIVEN_AGAIN_MS;
        let _ = kept.heard(&said, |_| Heard::Without, let_go);
        let why = "it was on its way, and nothing says it arrived";
        let mut marked = record(&gate, why, let_go, ("answerLabel", "Yes"));
        marked["answerRefusedBy"] = json!("sent");
        if beside {
            // It stood beside what its session asks now while the node
            // held it, and its record bears the ask as it stood then.
            marked["ask"]["beside"] = json!(true);
            let _ = marked["ask"].as_object_mut().map(|ask| ask.remove("also"));
        }
        assert_eq!(
            kept.ungiven().records(),
            [marked],
            "a yes the node held as it was let go stands as a record that says it reached \
             nobody for sure, or bears no mark that it may have gone"
        );
        let again = Kept::read_with(&path, None).0.ungiven().records();
        assert_eq!(
            again.first().map(|one| &one["answerRefusedBy"]),
            Some(&json!("sent")),
            "a daemon started again serves the record with no mark that it may have gone"
        );
    }
}

/// The node's word that it missed the handing is heard first: the
/// yes is known not to have gone, and its record says why it was
/// let go as it did before.
#[test]
fn a_yes_the_node_said_it_missed_stands_as_a_record_that_says_why_it_was_let_go() {
    let gate = asked("approval");
    let yes = json!({"want": format!("approval@{AT}"), "value": "yes", "unreached": "out"});
    let mut kept = Kept::default();
    let _ = served(&mut kept, std::slice::from_ref(&gate), Heard::Held, NOON);
    assert!(kept.laid("SKIFF", &yes, NOON + 2).0, "his yes wasn't kept");
    let _ = kept.heard(&[], |_| Heard::Holding { parked: true }, NOON + 2_000);
    assert_eq!(kept.to_give(NOON + 2_000).len(), 1, "no yes was handed");
    let _ = kept.given("SKIFF", &Gave::Missed("the node is not there".to_owned()));
    let _ = kept.heard(&[], |_| Heard::Without, NOON + 3_000);
    assert_eq!(
        kept.ungiven().records(),
        [record(
            &gate,
            BACK_WITHOUT,
            NOON + 3_000,
            ("answerLabel", "Yes")
        )],
        "a yes the node said it missed stands as a record that says it may have gone"
    );
}

/// An answered ask let go as the oldest past the most kept stands as
/// a record: his answer went with it.
#[test]
fn an_answered_ask_let_go_past_the_most_kept_stands_as_a_record_of_its_own() {
    let since = |at: usize| format!("2026-12-15T12:00:01.{at:03}Z");
    let mut most: Vec<Value> = (1..AT_MOST)
        .map(|at| asks(&format!("S{at}"), &since(at), "aa"))
        .collect();
    let question = asked("question");
    most.push(question.clone());
    let mut kept = Kept::default();
    answer_among(&mut kept, &most, &question, json!({"value": "yes"}));
    let one_more = [asks("BUOY", "2026-12-15T11:00:00.000Z", "aa")];
    let _ = kept.heard(&one_more, |_| Heard::Unheard, NOON + 3);
    assert_eq!(
        kept.ungiven().records(),
        [record(
            &question,
            PAST_THE_MOST,
            NOON + 3,
            ("answerLabel", "Yes")
        )],
        "an answered ask let go for the count stands as no record of its own"
    );
}

/// An answer let go while its ask stands again is said by that ask
/// (`let_go.rs`), and by no record beside it.
#[test]
fn an_answer_let_go_while_its_ask_stands_makes_no_record() {
    let mut kept = answered(&asked("question"), json!({"value": "yes"}));
    let said = [asked("question")];
    let _ = served(&mut kept, &said, Heard::Held, NOON + 1_000);
    assert_eq!(kept.to_give(NOON + 1_000).len(), 1, "no answer was handed");
    let line = kept.given("SKIFF", &Gave::Refused("it asks that no more".to_owned()));
    assert!(line.is_some(), "the refusal let nothing go");
    assert_eq!(
        kept.ungiven().records(),
        Vec::<Value>::new(),
        "an answer its ask stands again to say made a record beside it"
    );
}

/// The records are served after the wants, in the one listing, and
/// are no part of what stands as asked.
#[test]
fn the_records_are_served_beside_the_wants_and_stand_as_no_ask() {
    let gate = asked("approval");
    let mut kept = answered(&gate, json!({"value": "yes"}));
    let let_go = NOON + YES_STANDS_MS + 2;
    let _ = kept.heard(&[], |_| Heard::Without, let_go);
    let buoy = asks("BUOY", "2026-12-15T11:00:00.000Z", "aa");
    assert_eq!(
        kept.standing(vec![buoy.clone()]),
        std::slice::from_ref(&buoy),
        "a record that asks nothing stands among the asks"
    );
    assert_eq!(
        kept.served(vec![buoy.clone()]),
        [buoy, record(&gate, OLD_YES, let_go, ("answerLabel", "Yes"))],
        "a record that asks nothing isn't served beside the wants"
    );
}

/// An empty folder of the case `name`'s own, and the keep's file in
/// it, which the answers that reached nobody are kept beside.
pub(super) fn scratch(name: &str) -> PathBuf {
    let folder = std::env::temp_dir().join(format!("agents-ungiven-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&folder);
    fs::create_dir_all(&folder).expect("a folder for the case");
    folder.join(super::super::FILE)
}

/// One answer that reached nobody, SKIFF's, answered `at` past noon
/// in words he typed.
pub(super) fn one(at: i64) -> One {
    One {
        address: "SKIFF".to_owned(),
        ask: asked("question"),
        answered_at: NOON + at,
        why: NEVER_TAKEN.to_owned(),
        let_go_at: NOON + at + 1,
        said: Some(Said::Words("the blue key".to_owned())),
        served: false,
    }
}

/// Only his clearing takes a record away: a key cleared is served no
/// more, and the count is of the keys that clearing took, one
/// unknown or cleared before counting nothing.
#[test]
fn a_cleared_key_is_served_no_more_and_counts_only_what_it_cleared() {
    let gate = asked("approval");
    let mut kept = answered(&gate, json!({"value": "yes"}));
    let _ = kept.heard(&[], |_| Heard::Without, NOON + YES_STANDS_MS + 2);
    // A day on and unread, it stands: no age lets it go.
    let _ = kept.heard(&[], |_| Heard::Without, NOON + 3 * YES_STANDS_MS);
    let stand = kept.ungiven().records();
    assert_eq!(stand.len(), 1, "a record unread a day went: {stand:?}");
    let key = stand[0]["key"].as_str().unwrap_or("").to_owned();
    let other = "answer-ungiven:agents:BUOY:question@x:1".to_owned();
    assert_eq!(
        kept.ungiven().cleared(&[other.clone(), key.clone()]).ok(),
        Some(1),
        "a clearing doesn't count the keys it took"
    );
    assert_eq!(
        kept.served(Vec::new()),
        Vec::<Value>::new(),
        "a cleared key is served still"
    );
    assert_eq!(
        kept.ungiven().cleared(&[other, key]).ok(),
        Some(0),
        "a key cleared before counts again"
    );
}

/// The file says when he answered, why it reached nobody and what
/// was asked, never what he answered: a daemon started with no
/// hand-over serves the record without it.
#[test]
fn the_file_keeps_a_record_past_a_start_and_never_what_he_answered() {
    let path = scratch("file");
    let (mut kept, lines) = Kept::read_with(&path, None);
    assert_eq!(lines, Vec::<String>::new());
    let mut line = asked("question");
    line["answers"] = Value::Null;
    answer_in(&mut kept, &line, json!({"other": "the blue key"}));
    let _ = served(&mut kept, &[], Heard::Without, NOON + 1_000);
    let _ = served(&mut kept, &[], Heard::Without, NOON + 31_000);
    assert_eq!(kept.to_give(NOON + 31_000).len(), 1, "no words were handed");
    let _ = kept.given("SKIFF", &Gave::Refused("SKIFF takes no talk".to_owned()));
    let file = fs::read_to_string(path.with_file_name(FILE)).unwrap_or_default();
    assert!(
        file.contains("SKIFF takes no talk") && !file.contains("blue"),
        "the file doesn't keep the record, or keeps what he answered: {file}"
    );
    let (again, lines) = Kept::read_with(&path, None);
    let mut bare = record(
        &line,
        "SKIFF takes no talk",
        NOON + 31_000,
        ("answerWords", ""),
    );
    for said in ["answerWords", "answerWordsCut"] {
        let _ = bare.as_object_mut().map(|fields| fields.remove(said));
    }
    assert_eq!(
        (again.ungiven().records(), lines),
        (vec![bare], Vec::new()),
        "a record isn't read back as it was written, bar what he answered"
    );
    let key = again.ungiven().records()[0]["key"]
        .as_str()
        .map(str::to_owned);
    assert_eq!(
        again
            .ungiven()
            .cleared(&key.into_iter().collect::<Vec<_>>())
            .ok(),
        Some(1)
    );
    assert_eq!(
        Kept::read_with(&path, None).0.ungiven().records(),
        Vec::<Value>::new(),
        "a daemon started after a clearing serves what he cleared"
    );
}

/// A file another hand wrote serves only what this daemon writes:
/// an entry with no address, ask or times is left out and said, a
/// why is read on one line, and an answer laid there is not served.
#[test]
fn a_file_serves_no_more_than_this_daemon_writes() {
    let path = scratch("by-hand");
    let whole = json!({"address": "SKIFF", "ask": asked("question"), "answeredAt": NOON,
        "answerRefused": "one\ntwo", "letGoAt": NOON + 1, "answerWords": "laid by hand"});
    let file = json!({"v": 1, "answers": [whole, {"address": "BUOY"},
        {"address": "", "ask": {}, "answeredAt": 1, "letGoAt": 2}, 7]});
    fs::write(path.with_file_name(FILE), file.to_string()).expect("the file written");
    let (read, lines) = Ungiven::kept_at(&path.with_file_name(FILE));
    let stand = read.records();
    assert_eq!(stand.len(), 1, "{stand:?}");
    assert_eq!(stand[0]["answerRefused"], "one two");
    assert_eq!(
        stand[0].get("answerWords"),
        None,
        "an answer was read from the file"
    );
    assert!(
        lines.len() == 1 && lines[0].contains("left out 3 of the 4"),
        "what was left out isn't said: {lines:?}"
    );
}

/// A clearing whose file can't be written clears nothing and says
/// why, so no start of the daemon serves again what he cleared.
#[test]
fn a_clearing_that_cant_be_kept_clears_nothing() {
    let path = scratch("unkept");
    let (read, _) = Ungiven::kept_at(&path.with_file_name(FILE));
    read.held().all.push(one(0));
    let key = read.records()[0]["key"].as_str().unwrap_or("").to_owned();
    // A folder where the file goes: nothing can be renamed onto it.
    fs::create_dir_all(path.with_file_name(FILE)).expect("a folder in the file's way");
    assert!(
        read.cleared(&[key]).is_err(),
        "a clearing that can't be kept was taken"
    );
    assert_eq!(
        read.records().len(),
        1,
        "a clearing that can't be kept cleared"
    );
}

/// What a clearing `said` is answered where `shell` says who asked,
/// with how many times the loop was told and the journal's lines.
fn cleared_by(
    all: &Ungiven,
    said: &Value,
    shell: Result<(), String>,
) -> (Value, usize, Vec<String>) {
    let (mut told, mut lines) = (0, Vec::new());
    let journal = |line: String, _: &str| lines.push(line);
    let answer = all.answer(said, || shell, || told += 1, journal);
    (answer, told, lines)
}

/// The keys of the records standing.
fn keys(all: &Ungiven) -> Vec<String> {
    let key = |one: &Value| one["key"].as_str().unwrap_or("").to_owned();
    all.records().iter().map(key).collect()
}

/// The launcher's clearing, he having read them, takes the records
/// it names away and is answered how many it took, the loop told
/// once so the rows are made anew. One that takes none tells the
/// loop nothing, and one naming no key is no ask.
#[test]
fn the_launchers_clearing_is_answered_what_it_took() {
    let all = Ungiven::default();
    for at in [0, 10, 20] {
        let _ = all.held().made(one(at));
    }
    let stood = keys(&all);
    let said = json!({"ask": READ, "keys": [stood[0], "answer-ungiven:agents:BUOY:x:1", stood[2]]});
    let first = cleared_by(&all, &said, Ok(()));
    let again = cleared_by(&all, &said, Ok(()));
    assert_eq!(
        (first, again, keys(&all)),
        (
            (json!({"read": 2}), 1, vec![]),
            (json!({"read": 0}), 0, vec![]),
            vec![stood[1].clone()]
        ),
        "the launcher's clearing of two records and a key unknown, as (its answer, the \
         loop told and the journal's lines; the same of it sent again; the keys left)"
    );
    for said in [json!({"ask": READ}), json!({"ask": READ, "keys": []})] {
        let (answer, told, _) = cleared_by(&all, &said, Ok(()));
        assert_eq!(
            (&answer["error"]["code"], told),
            (&json!("not-an-ask"), 0),
            "a clearing naming no key, {said}, was taken: {answer}"
        );
    }
}

/// Only he clears a record, so a clearing is taken from the launcher
/// alone (DM2UB0, 2026-12-17): from any other program it is refused,
/// and where who asked can't be told it is refused as unproved and
/// said in the journal, since it may be his own. Neither clears.
#[test]
fn a_clearing_is_taken_from_the_launcher_alone() {
    let all = Ungiven::default();
    for at in [0, 10] {
        let _ = all.held().made(one(at));
    }
    let stood = keys(&all);
    let said = json!({"ask": READ, "keys": stood});
    let other = cleared_by(&all, &said, Err(crate::asker::REFUSED.to_owned()));
    let unproved = cleared_by(&all, &said, Err("no unit could be read".to_owned()));
    let code = |answer: &Value| answer["error"]["code"].clone();
    assert_eq!(
        (
            (code(&other.0), other.1, other.2),
            (code(&unproved.0), unproved.1, unproved.2),
            keys(&all)
        ),
        (
            (json!("refused"), 0, vec![]),
            (
                json!("unproved"),
                0,
                vec![format!(
                    "agents: a clearing of an answer of the person's that reached nobody is \
                     refused, its caller not proved the launcher (no unit could be read): \
                     {:?} and 1 more",
                    stood[0]
                )]
            ),
            stood.clone()
        ),
        "a clearing from another program and one whose asker can't be told, each as \
         (its code, the loop told, the journal's lines), and the keys left"
    );
}

/// A clearing whose file can't be written is answered so, by a code
/// of its own the launcher shows him didn't take, and said in the
/// journal: nothing is cleared and the loop is told nothing.
#[test]
fn a_clearing_that_cant_be_kept_is_answered_unkept() {
    let path = scratch("answered-unkept");
    let (all, _) = Ungiven::kept_at(&path.with_file_name(FILE));
    all.held().all.push(one(0));
    fs::create_dir_all(path.with_file_name(FILE)).expect("a folder in the file's way");
    let said = json!({"ask": READ, "keys": keys(&all)});
    let (answer, told, lines) = cleared_by(&all, &said, Ok(()));
    let opens = format!(
        "agents: can't keep {}: ",
        path.with_file_name(FILE).display()
    );
    assert_eq!(
        (
            &answer["error"]["code"],
            told,
            lines.len(),
            lines.first().is_some_and(|line| line.starts_with(&opens)),
            keys(&all).len()
        ),
        (&json!("unkept"), 0, 1, true, 1),
        "a clearing that can't be kept, as (its code, the loop told, how many lines \
         the journal says, whether the first names the file, how many stand): \
         {answer} {lines:?}"
    );
}

/// What he answered is in no file, so it outlasts a start of the
/// daemon only by the sealed hand-over his answers owed go by
/// (owed.rs): handed back, the record says it again, and with
/// nothing handed back, as past a log-out, it says all but that. One
/// handed back for a record he cleared since is served by nothing.
#[test]
fn what_he_answered_outlasts_a_start_by_the_sealed_hand_over_alone() {
    let path = scratch("handed");
    let (mut kept, _) = Kept::read_with(&path, None);
    let mut line = asked("question");
    line["answers"] = Value::Null;
    answer_in(&mut kept, &line, json!({"other": "the blue key"}));
    let _ = served(&mut kept, &[], Heard::Without, NOON + 1_000);
    let _ = served(&mut kept, &[], Heard::Without, NOON + 31_000);
    assert_eq!(kept.to_give(NOON + 31_000).len(), 1, "no words were handed");
    let _ = kept.given("SKIFF", &Gave::Refused("SKIFF takes no talk".to_owned()));
    let whole = record(
        &line,
        "SKIFF takes no talk",
        NOON + 31_000,
        ("answerWords", "the blue key"),
    );
    let said = kept.answers_said();
    assert_eq!(
        said["ungiven"],
        json!([{"key": whole["key"], "words": "the blue key"}]),
        "what he answered isn't among what the manager is handed"
    );
    let after = |answers: Option<&Value>| {
        let (read, lines) = Kept::read_with(&path, answers);
        let said = |one: &Value| json!([one["answerWords"], one["answerWordsCut"]]);
        (lines, read.ungiven().records().iter().map(said).collect())
    };
    assert_eq!(
        (after(Some(&said)), after(None)),
        (
            (Vec::new(), vec![json!(["the blue key", false])]),
            (Vec::new(), vec![json!([null, null])])
        ),
        "a daemon started again, handed what he answered back and handed nothing, each \
         as (the journal's lines, what each record says he typed and of its cut)"
    );
    let key = whole["key"].as_str().unwrap_or("").to_owned();
    assert_eq!(kept.ungiven().cleared(&[key]).ok(), Some(1));
    assert_eq!(
        after(Some(&said)),
        (Vec::new(), Vec::new()),
        "what he answered, handed back for a record he cleared, is served"
    );
}

pub(super) const HOUR: i64 = 3_600_000;

/// The journal's line of an hour: how many answers reached nobody in
/// it, `by_why`, and then how many were `served` first, `cleared`
/// by him, `stand` unread and were let go for the count (`gone`).
pub(super) fn hour(by_why: &str, (served, cleared, stand, gone): (u32, u32, u32, u32)) -> String {
    format!(
        "agents: answers of the person's that reached nobody, in 60 min: {by_why}; served \
         as a row: {served}; cleared by the person: {cleared}; standing unread: {stand}; \
         let go unread for the count: {gone}"
    )
}

/// Each hour in which an answer reached nobody, he cleared one or
/// one was let go for the count, the journal says how many, by why,
/// and how they stand; and each hour on while any stands unread,
/// though nothing moved. With none standing and nothing moved it
/// says nothing.
#[test]
fn the_journal_counts_each_hour_what_reached_nobody_and_what_stands() {
    let all = Ungiven::default();
    let other = One {
        why: "SKIFF takes no talk".to_owned(),
        ..one(20)
    };
    for made in [one(0), one(10), other] {
        let _ = all.held().made(made);
    }
    assert_eq!(all.said(NOON), None, "the hour was said as it began");
    let keys: Vec<String> = all
        .records()
        .iter()
        .map(|one| one["key"].as_str().unwrap_or("").to_owned())
        .collect();
    assert_eq!(all.cleared(&keys[..1]).ok(), Some(1));
    assert_eq!(all.said(NOON + HOUR - 1), None, "the hour was said short");
    let by_why = format!("3, by why: 2 \"{NEVER_TAKEN}\", 1 \"SKIFF takes no talk\"");
    assert_eq!(all.said(NOON + HOUR), Some(hour(&by_why, (3, 1, 2, 0))));
    // Nothing moves, and two stand: each hour says so.
    let _ = all.records();
    assert_eq!(all.said(NOON + 2 * HOUR - 1), None);
    assert_eq!(
        all.said(NOON + 2 * HOUR),
        Some(hour("0, by why: none", (0, 0, 2, 0))),
        "an hour with answers standing unread says nothing"
    );
    assert_eq!(all.cleared(&keys).ok(), Some(2));
    assert_eq!(
        all.said(NOON + 3 * HOUR),
        Some(hour("0, by why: none", (0, 2, 0, 0)))
    );
    assert_eq!(
        all.said(NOON + 4 * HOUR),
        None,
        "an hour with none standing and nothing moved is said"
    );
}

/// The keep says that line among its own as the rows are made.
#[test]
fn the_keep_says_the_hours_line_as_the_rows_are_made() {
    let mut kept = answered(&asked("approval"), json!({"value": "yes"}));
    let let_go = NOON + YES_STANDS_MS + 2;
    let _ = kept.heard(&[], |_| Heard::Without, let_go);
    let lines = kept.heard(&[], |_| Heard::Without, let_go + HOUR);
    let by_why = format!("1, by why: 1 \"{OLD_YES}\"");
    assert_eq!(
        lines.last().cloned(),
        Some(hour(&by_why, (0, 0, 1, 0))),
        "the keep doesn't say the hour's line: {lines:?}"
    );
}

/// What he chose goes the same way, by its label.
#[test]
fn what_he_chose_outlasts_a_start_by_its_label() {
    let path = scratch("handed-label");
    let (mut kept, _) = Kept::read_with(&path, None);
    let gate = asked("approval");
    answer_in(&mut kept, &gate, json!({"value": "yes"}));
    let let_go = NOON + YES_STANDS_MS + 2;
    let _ = kept.heard(&[], |_| Heard::Without, let_go);
    let said = kept.answers_said();
    let (read, _) = Kept::read_with(&path, Some(&said));
    assert_eq!(
        read.ungiven().records(),
        [record(&gate, OLD_YES, let_go, ("answerLabel", "Yes"))],
        "what he chose isn't said again past a start of the daemon"
    );
}
