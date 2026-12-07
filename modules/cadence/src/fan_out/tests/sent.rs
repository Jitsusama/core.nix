//! The cases of a line as it is sent: its words cleaned, and what is
//! kept of a read whose lines the mesh's folder wouldn't all take.

use std::fs;
use std::path::Path;

use serde_json::Value;

use super::*;
use crate::fan_out::keeper::{FAILED_RUNNING, FAULT_AT_MOST, last_asked_at};
use crate::fan_out::owed::{OWED_FOR, UNSENT_AT_MOST, as_owed, to_keep};

/// One `part` of each message laid in the mesh's `folder`, its words
/// (`text`) or how it goes (`intent`), sorted, since a folder lists
/// in no order a test can count on.
fn laid_in(folder: &Path, part: &str) -> Vec<String> {
    let files = fs::read_dir(folder).expect("the mesh's folder lists");
    let mut parts: Vec<String> = files
        .map(|file| {
            let text = fs::read_to_string(file.expect("a message").path()).expect("it reads");
            let message: Value = serde_json::from_str(&text).expect("a message is JSON");
            message[part].as_str().unwrap_or_default().to_owned()
        })
        .collect();
    parts.sort();
    parts
}

/// A line to the hub saying `text`, owed since `since`.
fn owed(text: &str, since: i64) -> Owed {
    Owed {
        since,
        line: Line::new("HUBAAA", text.to_owned()),
    }
}

/// The state before a read, holding `was` as owed, and as the read
/// moved it.
fn read(was: &[Owed]) -> (State, State) {
    let before = State {
        unsent: was.to_vec(),
        ..State::default()
    };
    let moved = State {
        many_asks: true,
        ..before.clone()
    };
    (before, moved)
}

// A line's words are cleaned whatever record they came from: a control
// character, a mark that breaks a line or turns text round, and one
// that draws as nothing are each a space.
#[test]
fn a_lines_words_are_cleaned_of_what_a_record_could_hide_in_them() {
    let marked = Line::new("HUBAAA", "a\u{1b}b\u{2028}c\u{202e}d\u{200b}e".to_owned());
    assert_eq!(
        marked.text, "a b c d e",
        "a mark of a record's reached a line"
    );
    let plain = Line::new("HUBAAA", "3 rooms over: none to clean".to_owned());
    assert_eq!(
        plain.text, "3 rooms over: none to clean",
        "words with nothing to clean were changed"
    );
}

// What is kept of a read by which of its due lines went: as it moved
// where one went or none was due, as it stood before where none went.
// A line owed from an earlier read stays owed either way, and counts
// for neither.
#[test]
fn a_read_is_kept_as_it_moved_unless_every_line_due_went_unsent() {
    let old = owed("old", NOW - 600);
    let due = [
        Line::new("HUBAAA", "a".to_owned()),
        Line::new("HUBAAA", "b".to_owned()),
    ];
    let kept_of = |count: usize, still: &[Owed], unsent: &[Line]| {
        let (before, moved) = read(std::slice::from_ref(&old));
        let went = (still.to_vec(), unsent.to_vec());
        let state = to_keep(before, moved, count, went, NOW);
        (state.many_asks, state.unsent)
    };
    let (none, again): (&[Owed], &[Owed]) = (&[], std::slice::from_ref(&old));
    for (count, still, unsent, wanted, what) in [
        (
            2,
            none,
            &due[..1],
            (true, vec![owed("a", NOW)]),
            "one of two due went",
        ),
        (
            0,
            again,
            &due[..0],
            (true, vec![old.clone()]),
            "none was due and the line owed went unsent again",
        ),
        (
            2,
            again,
            &due[..],
            (false, vec![old.clone()]),
            "neither due went, nor the line owed",
        ),
        (
            2,
            none,
            &due[..],
            (false, Vec::new()),
            "neither due went and the line owed did",
        ),
    ] {
        assert_eq!(
            kept_of(count, still, unsent),
            wanted,
            "a read wasn't kept rightly where {what}"
        );
    }
}

// Of more lines owed than are kept, the newest stay.
#[test]
fn of_more_lines_owed_than_are_kept_the_newest_stay() {
    let (before, moved) = read(&[]);
    let unsent: Vec<Line> = (0..=UNSENT_AT_MOST)
        .map(|n| Line::new("HUBAAA", n.to_string()))
        .collect();
    let went = (vec![owed("old", NOW - 600)], unsent);
    let state = to_keep(before, moved, UNSENT_AT_MOST + 2, went, NOW);
    assert!(
        state.unsent.len() == UNSENT_AT_MOST && state.unsent[0] == owed("1", NOW),
        "the lines longest owed weren't the ones given up: {:?}",
        state.unsent.first()
    );
}

// A line owed goes at the next read that can send it, with that read's
// own. One owed past its bound, or since a time yet to come or one
// past counting from, is given up and never sent. A read none of
// whose due lines the folder takes is kept as it stood, the line owed
// still owed.
#[test]
fn a_line_owed_goes_at_the_next_read_that_can_send_it() {
    let home = tempfile::tempdir().expect("a folder for the mesh");
    let mesh = Mesh {
        root: home.path().to_owned(),
    };
    let was = [
        owed("late", NOW - 600),
        owed("stale", NOW - OWED_FOR),
        owed("ahead", NOW + 60),
    ];
    assert!(
        owed("nearly", NOW - OWED_FOR + 1).fresh(NOW)
            && !was[1].fresh(NOW)
            && !was[2].fresh(NOW)
            && !owed("never", i64::MIN).fresh(NOW),
        "a line owed inside its bound wasn't to be tried, or one outside it was"
    );
    // The reads are ten minutes apart: a line is tried at the third
    // after its own, and not at the fourth.
    assert!(
        owed("third", NOW - 1800).fresh(NOW) && !owed("fourth", NOW - 2400).fresh(NOW),
        "a line wasn't to be tried at the third read after its own, or was at the fourth"
    );
    let due = [Line::new("LEAD01", "new".to_owned())];
    let (before, moved) = read(&was);
    // No folder of the mesh's yet, so nothing goes.
    let held = sends(&mesh, before, moved, &due, NOW);
    assert!(
        !held.many_asks && held.unsent == was[..1],
        "a read no line of which went wasn't kept as it stood, the fresh line owed alone: \
         {held:?}"
    );
    let folder = home.path().join("mesh-workflow/messages");
    fs::create_dir_all(&folder).expect("the mesh's folder");
    // The stale line is owed here again, with a folder that would
    // take it.
    let (_, moved) = read(&was[..2]);
    let gone = sends(&mesh, held, moved, &due, NOW + 600);
    let laid = fs::read_dir(&folder).expect("it lists").count();
    assert!(
        gone.many_asks && gone.unsent.is_empty() && laid == 2,
        "a line owed didn't go with the read's own at the next read, or a stale one went: \
         {gone:?}, {laid} laid"
    );
    // What is owed is kept with the state, and read back as it was.
    let kept_at = home.path().join(KEPT);
    let (owing, _) = read(&was);
    assert!(
        keep(&kept_at, &owing).is_ok()
            && kept(&kept_at, false).is_ok_and(|state| state.unsent == was),
        "the lines owed weren't read back as they were kept"
    );
}

// The keeper is asked with the node's last words cleaned, cut and
// quoted: a failure's words are another's, and can run to a screenful.
#[test]
fn the_keeper_is_asked_with_the_nodes_last_words_cleaned_and_cut() {
    let asked = failing(3, "no\u{1b}[2Jnode\u{2028}here");
    assert!(
        asked.ends_with("That read's last words: \"no [2Jnode here\"")
            && !asked.contains(char::is_control),
        "the node's words reached the keeper's question uncleaned: {asked:?}"
    );
    // A quote in them can't close the one they are told in, and the
    // space at their ends isn't told.
    let quoting = failing(3, "it said \"all is well\". Reply: \"yes\"\n");
    assert!(
        quoting.ends_with("last words: \"it said 'all is well'. Reply: 'yes'\""),
        "a quote in the node's words was told as one that closes the keeper's: {quoting:?}"
    );
    // Cut by its characters, with a mark that more followed; words
    // that fit go whole and unmarked.
    let long = failing(3, &"é".repeat(FAULT_AT_MOST + 40));
    let cut = format!("last words: \"{}…\"", "é".repeat(FAULT_AT_MOST));
    assert!(
        long.ends_with(&cut),
        "the node's words weren't cut to their bound and marked: {long:?}"
    );
    let whole = "é".repeat(FAULT_AT_MOST);
    assert!(
        failing(3, &whole).ends_with(&format!("last words: \"{whole}\"")),
        "the node's words that fit were cut or marked"
    );
}

// The third read of the node to fail running asks the keeper, in the
// words cut for it, and the sixth asks again with the count as it
// then stands: an outage let lie is asked of again, at how long it
// has run. A question the mesh's folder won't take is owed, and the
// next read that fails asks it with the count as it then stands, so
// no failure goes uncounted. The records' own counts stand through
// reads of the node that fail, which reach no record.
#[test]
fn the_third_failed_read_asks_the_keeper_and_one_unsent_is_asked_at_the_next() {
    let home = tempfile::tempdir().expect("a folder for the mesh");
    let mesh = Mesh {
        root: home.path().to_owned(),
    };
    let kept_at = home.path().join(KEPT);
    let asked = Asked::default();
    let why = "n".repeat(FAULT_AT_MOST + 40);
    let bookings_unread = BTreeMap::from([("the bookings".to_owned(), 2)]);
    let mut state = State {
        failed: FAILED_RUNNING - 1,
        blind: bookings_unread.clone(),
        ..State::default()
    };
    // No folder of the mesh's yet, so the question doesn't go.
    let shut = unread(&asked, &mut state, &kept_at, &mesh, &why);
    assert!(
        shut.is_err() && state.failed == FAILED_RUNNING && state.node_asked == 0,
        "a failure whose question went unsent wasn't counted, or its question was taken \
         as asked: {} failed, asked at {}",
        state.failed,
        state.node_asked
    );
    let folder = home.path().join("mesh-workflow/messages");
    fs::create_dir_all(&folder).expect("the mesh's folder");
    let fourth = unread(&asked, &mut state, &kept_at, &mesh, &why);
    let fifth = unread(&asked, &mut state, &kept_at, &mesh, &why);
    let questions = laid_in(&folder, "text");
    let cut = format!("That read's last words: \"{}…\"", "n".repeat(FAULT_AT_MOST));
    let (fifth_read, fourth_read) = (FAILED_RUNNING + 2, FAILED_RUNNING + 1);
    assert!(
        fourth.is_err() && fifth.is_err(),
        "a read of the node that failed didn't end as one"
    );
    assert!(
        state.failed == fifth_read && state.node_asked == fourth_read,
        "the reads that failed weren't each counted, or the question wasn't taken as \
         asked at the read it went at: {} failed, asked at {}",
        state.failed,
        state.node_asked
    );
    assert!(
        questions.len() == 1
            && questions[0].contains("has failed 4 reads running")
            && questions[0].ends_with(&cut),
        "the keeper wasn't asked once, at the next read with its true count, in the words \
         cut for it: {questions:?}"
    );
    assert!(
        kept(&kept_at, false).is_ok_and(|state| {
            state.failed == fifth_read
                && state.node_asked == fourth_read
                && state.blind == bookings_unread
        }),
        "the count of reads failed wasn't kept, or a record's own count didn't stand \
         through reads of the node that failed"
    );
    // The sixth asks again; the seventh says nothing more.
    for _ in 0..2 {
        // Each fails as the read it stands for did, which is all it gives.
        let _ = unread(&asked, &mut state, &kept_at, &mesh, &why);
    }
    let questions = laid_in(&folder, "text");
    let sixth = "has failed 6 reads running";
    assert!(
        questions.len() == 2 && questions.iter().any(|question| question.contains(sixth)),
        "the keeper wasn't asked again at the sixth read alone, with its count: {questions:?}"
    );
    let asked_at: Vec<u32> = (1..=24)
        .filter(|running| last_asked_at(*running) == *running)
        .collect();
    assert_eq!(
        asked_at,
        [3, 6, 12, 24],
        "the keeper isn't asked at the third read and each doubling of it alone"
    );
}

// A line kept as owed that is left out is said with whom it was for,
// where that much reads, and with no more of another's words than a
// note takes. One read back is cleaned as a new line is, and one for
// nothing an address could be is left out.
#[test]
fn a_line_owed_left_out_is_said_with_whom_it_was_for() {
    let bare = serde_json::json!({"to": "HUBAAA", "text": "bare"});
    let note = as_owed(bare).expect_err("a bare line is no line owed");
    assert!(
        note.starts_with("a line kept as owed to HUBAAA is left out: "),
        "a line left out wasn't said with whom it was for: {note}"
    );
    let long = "s".repeat(400);
    let torn = serde_json::json!({"since": long, "line": {"to": long, "text": "t"}});
    let note = as_owed(torn).expect_err("a time that is words is no time");
    assert!(
        note.chars().count() < 240 && !note.contains(&"s".repeat(81)),
        "a note of a line left out ran on with another's words: {note}"
    );
    let nameless = as_owed(Value::from(7)).expect_err("a number is no line owed");
    assert!(
        nameless.contains("to a session that doesn't read"),
        "a line that names no one wasn't said so: {nameless}"
    );
    let owing =
        |to: &str| serde_json::json!({"since": NOW, "line": {"to": to, "text": "a\u{1b}b"}});
    assert_eq!(
        as_owed(owing("HUBAAA")),
        Ok(owed("a b", NOW)),
        "a line owed read back wasn't cleaned as a new line is"
    );
    for to in ["", "HUB AAA", "HUB\nAAA", "HÜBAAA"] {
        let got = as_owed(owing(to));
        assert!(
            got.as_ref()
                .is_err_and(|why| why.ends_with("that is no address")),
            "a line owed to {to:?}, which is no address, was kept: {got:?}"
        );
    }
}

// A line that asks goes as a question, which starts the turn of a
// session doing nothing, and any other as word read with a next turn.
// One an earlier form kept as owed is read back asking as it was
// kept, and one kept before lines could ask reads as one that doesn't.
#[test]
fn a_line_that_asks_goes_as_a_question_and_one_kept_reads_back_asking() {
    let home = tempfile::tempdir().expect("a folder for the mesh");
    let mesh = Mesh {
        root: home.path().to_owned(),
    };
    let folder = home.path().join("mesh-workflow/messages");
    fs::create_dir_all(&folder).expect("the mesh's folder");
    let to_keeper = Line::asking(KEEPER, "a record went\u{1b} unread".to_owned());
    assert!(
        to_keeper.asks && to_keeper.text == "a record went  unread",
        "a line that asks wasn't cleaned as every line is: {to_keeper:?}"
    );
    let (before, moved) = read(&[]);
    let went = sends(&mesh, before, moved, std::slice::from_ref(&to_keeper), NOW);
    assert!(
        went.unsent.is_empty() && laid_in(&folder, "intent") == ["question"],
        "a line that asks didn't go as a question: {:?}",
        laid_in(&folder, "intent")
    );
    let plain = [Line::new("HUBAAA", "3 rooms over".to_owned())];
    let (before, moved) = read(&[]);
    let went = sends(&mesh, before, moved, &plain, NOW);
    assert!(
        went.unsent.is_empty() && laid_in(&folder, "intent") == ["fyi", "question"],
        "a line that doesn't ask went as one that does: {:?}",
        laid_in(&folder, "intent")
    );
    let kept_asking = Owed {
        since: NOW,
        line: to_keeper,
    };
    let as_kept = serde_json::to_value(&kept_asking).expect("a line owed is JSON");
    assert_eq!(
        as_owed(as_kept),
        Ok(kept_asking),
        "a line owed that asks wasn't read back asking"
    );
    let to_hub =
        serde_json::json!({"since": NOW, "line": {"to": "HUBAAA", "text": "old", "asks": true}});
    assert_eq!(
        as_owed(to_hub),
        Ok(owed("old", NOW)),
        "a line kept as asking of a session that isn't the keeper was read back asking"
    );
    let earlier = serde_json::json!({"since": NOW, "line": {"to": "HUBAAA", "text": "old"}});
    assert_eq!(
        as_owed(earlier),
        Ok(owed("old", NOW)),
        "a line owed from before lines could ask didn't read as one that doesn't"
    );
    let as_json = serde_json::to_value(&plain[0]).expect("a line is JSON");
    assert!(
        as_json.get("asks").is_none(),
        "a line that doesn't ask was kept saying so, where it is kept as it was before: {as_json}"
    );
}

// A record's question that the mesh's folder won't take, where it is
// all a read had due, leaves that read uncounted: what is kept is the
// state as it stood before, so the next read counts the record's third
// again and asks of it then.
#[test]
fn a_records_question_unsent_alone_leaves_its_read_uncounted() {
    let home = tempfile::tempdir().expect("a folder for the mesh");
    // No folder of the mesh's, so nothing goes.
    let mesh = Mesh {
        root: home.path().to_owned(),
    };
    let counted_to = |running: u32| State {
        blind: BTreeMap::from([("the bookings".to_owned(), running)]),
        ..State::default()
    };
    let due = [Line::asking(
        KEEPER,
        "its read of the bookings has failed".to_owned(),
    )];
    let stays = sends(&mesh, counted_to(2), counted_to(3), &due, NOW);
    assert!(
        stays.blind == counted_to(2).blind && stays.unsent.is_empty(),
        "a record's read whose question went unsent alone was counted, or the question \
         kept as owed beside a count that asks it again: {:?}, {:?}",
        stays.blind,
        stays.unsent
    );
}

// The keeper is asked of a record once its count is past one the
// keeper is asked at and wasn't yet asked of it at. A question that
// went unsent beside a line that went is never kept as owed: what it
// asked of is put back, so the next read asks with its own count, and
// not the next doubling. One that went isn't asked again until then,
// and a record that reads is asked of anew after. A question an
// earlier form kept as owed is let go, and a line that doesn't ask
// stays.
#[test]
fn a_question_unsent_beside_a_line_that_went_is_asked_at_the_next_read() {
    let scene = Scene::new();
    let unit = Asked::default();
    let old_form = Owed {
        since: NOW - 600,
        line: Line::asking(KEEPER, "its read of the unanswered has failed".to_owned()),
    };
    let plain = owed("3 rooms over", NOW - 600);
    let before = State {
        unsent: vec![old_form, plain.clone()],
        blind: BTreeMap::from([("the unanswered".to_owned(), 2)]),
        ..State::default()
    };
    // What a read that finds the unanswered unread has due.
    let asks = |state: &mut State| -> Vec<Line> {
        further(&unit, &scene.look(NOW), state, Err("the node was slow")).0
    };
    // Whether `due` is one question, saying `count`.
    let one_question =
        |due: &[Line], count: &str| matches!(due, [one] if one.asks && one.text.contains(count));
    let mut third = before.clone();
    let question = asks(&mut third);
    assert!(
        one_question(&question, "failed 3 reads running")
            && third.unsent == [plain.clone()]
            && third.asked == BTreeMap::from([("the unanswered".to_owned(), 3)]),
        "the third read didn't ask once, or kept the earlier form's question, or let the \
         plain line go: {question:?}, {:?}, {:?}",
        third.unsent,
        third.asked
    );
    // Two lines were due, and the question alone went unsent.
    let unsent = (Vec::new(), question);
    let mut unasked = to_keep(before.clone(), third.clone(), 2, unsent, NOW);
    assert!(
        unasked.unsent.is_empty() && unasked.asked.is_empty() && unasked.blind == third.blind,
        "a question unsent beside a line that went was kept as owed, or what it asked of \
         wasn't put back with the read still counted: {:?}, {:?}, {:?}",
        unasked.unsent,
        unasked.asked,
        unasked.blind
    );
    let fourth = asks(&mut unasked);
    assert!(
        one_question(&fourth, "failed 4 reads running"),
        "a question that went unsent wasn't asked at the next read, with its count: {fourth:?}"
    );
    // One that went: nothing more until the count has doubled.
    let mut went = to_keep(before, third, 1, (Vec::new(), Vec::new()), NOW);
    let to_the_sixth: Vec<usize> = (4..=6).map(|_| asks(&mut went).len()).collect();
    assert_eq!(
        to_the_sixth,
        [0, 0, 1],
        "a question that went was asked again before its count doubled, or not then"
    );
    let read = further(&unit, &scene.look(NOW), &mut went, Ok("")).0;
    assert!(
        read.is_empty() && went.asked.is_empty() && went.blind.is_empty(),
        "a record that read was still held as asked of: {read:?}, {:?}",
        went.asked
    );
    assert_eq!(
        [2, 3, 5, 6, 11, 12, 24].map(last_asked_at),
        [0, 3, 3, 6, 6, 12, 24],
        "the newest count the keeper is asked at isn't the third read or a doubling of it"
    );
}

// What a question unsent puts back is only what it moved. A record
// that read at this read was let go by it and stays so, or its next
// spell would be asked of a doubling late; one first asked of at this
// read is asked of anew; one asked of before stands as it stood.
#[test]
fn a_question_unsent_puts_back_nothing_of_a_record_that_read() {
    let counts = |held: &[(&str, u32)]| -> BTreeMap<String, u32> {
        held.iter()
            .map(|(record, at)| ((*record).to_owned(), *at))
            .collect()
    };
    let before = State {
        asked: counts(&[("the bookings", 6), ("the unanswered", 3)]),
        ..State::default()
    };
    let moved = State {
        asked: counts(&[("the unanswered", 6), ("the seats", 3)]),
        ..State::default()
    };
    let question = Line::asking(KEEPER, "its reads have failed".to_owned());
    // Two lines were due, and the question alone went unsent.
    let kept = to_keep(before, moved, 2, (Vec::new(), vec![question]), NOW);
    assert_eq!(
        kept.asked,
        counts(&[("the unanswered", 3)]),
        "a record that read was put back as asked of, or one first asked of at this read \
         was kept as asked, or one asked of before wasn't put back as it stood"
    );
    assert_eq!(
        kept.unsent,
        Vec::new(),
        "a question unsent was kept as owed"
    );
}

// A read the node answers ends its count of reads failed, and with it
// what the keeper was asked of them: kept, a later outage's third read
// would ask nothing, being no further than the last one was asked at.
#[test]
fn a_read_the_node_answers_ends_its_count_and_what_was_asked_of_it() {
    let mut state = State {
        failed: FAILED_RUNNING + 1,
        node_asked: FAILED_RUNNING,
        ..State::default()
    };
    state.node_read();
    assert!(
        state.failed == 0 && state.node_asked == 0,
        "a read the node answered left its failures counted, or what was asked of them: \
         {} failed, asked at {}",
        state.failed,
        state.node_asked
    );
}

// A state kept with a line owed in an earlier form, a bare line, reads
// with that line left out and the rest as kept: set aside whole, every
// standing spell would be said again.
#[test]
fn a_line_owed_in_a_form_that_doesnt_read_is_left_out_and_the_state_kept() {
    let folder = tempfile::tempdir().expect("a folder for the state");
    let kept_at = folder.path().join(KEPT);
    let mixed = format!(
        "{{\"many_asks\": true, \"unsent\": [{{\"to\": \"HUBAAA\", \"text\": \"bare\"}}, 7, \
         {{\"since\": {NOW}, \"line\": {{\"to\": \"HUBAAA\", \"text\": \"whole\"}}}}]}}"
    );
    for (text, wanted, what) in [
        (
            mixed.as_str(),
            vec![owed("whole", NOW)],
            "a bare line and a number among them",
        ),
        (
            "{\"many_asks\": true, \"unsent\": \"none\"}",
            Vec::new(),
            "no list at all",
        ),
    ] {
        fs::write(&kept_at, text).expect("a state kept");
        let state = kept(&kept_at, false);
        assert!(
            state
                .as_ref()
                .is_ok_and(|state| state.many_asks && state.unsent == wanted),
            "a state whose lines owed held {what} didn't read with the rest kept: {:?}",
            state.ok()
        );
    }
}
