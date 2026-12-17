//! How the holds of relayed starts ended, as a node says them to the
//! end of its link with the machine that relayed the starts, and as
//! it is told them by the end of its link with the machine the holds
//! ended on.
//!
//! Each book here is its file as a node wrote it whole, laid before
//! the node is made, so a case says each start, its hold and its end
//! as lines and no clock moves between them.

use super::super::makers::{BESIDE, Keeps, MAKER, a_machine};
use super::super::starter_said::ends_link_with;
use super::*;
use crate::wire::relayed_ended::HoldEnded;

/// A start the person asked `ago` milliseconds before `now` that
/// `from` relayed where it names one, as a book's file says a start
/// that landed `on` a machine as a hold there, with `more` of its
/// keys.
fn kept(now: i64, ago: i64, from: Option<&str>, on: (&str, &str), more: &Value) -> Value {
    let (machine, held) = on;
    let mut line = json!({"at": now - ago, "by": "Person", "machine": machine, "held": held});
    if let Some(from) = from {
        line["relayed_from"] = json!(from);
    }
    for (key, value) in more.as_object().into_iter().flatten() {
        line[key] = value.clone();
    }
    line
}

/// Skiff, its book of starts holding `lines` as its file kept them,
/// asked by the end of its link with `with`.
fn skiff_keeping(dir: &Path, lines: &[Value], with: &str) -> Shared<Memory> {
    let book = lines
        .iter()
        .map(ToString::to_string)
        .collect::<Vec<_>>()
        .join("\n");
    fs::write(dir.join("starts.jsonl"), book + "\n").expect("the book's file is laid");
    let (mut skiff, _) = a_machine(dir, Keeps::AsAWorker, false);
    ends_link_with(&mut skiff, dir, with);
    skiff
}

/// What `node` answers `asked`, said at its socket as JSON: its
/// answer as JSON, or why it refused.
async fn says(node: &Shared<Memory>, asked: Value) -> Result<Value, String> {
    let asked = serde_json::from_value(asked).map_err(|error| error.to_string());
    match answered(node, asked).await {
        Answer::Ok(answer) => Ok(serde_json::to_value(answer).expect("an answer is JSON")),
        Answer::Err(why) => Err(why),
        Answer::Refused(refused) => Err(refused.why),
    }
}

/// How skiff's book says the hold `held` on `machine` ended.
fn ended_as(skiff: &Shared<Memory>, machine: &str, held: &str) -> Option<starts::Ended> {
    skiff
        .starts
        .started(held, machine)
        .and_then(|start| start.ended)
}

/// The lines of their own by which the book's file in `dir` says a
/// hold ended.
fn ends_said(dir: &Path) -> Vec<Value> {
    let said = fs::read_to_string(dir.join("starts.jsonl")).unwrap_or_default();
    let lines = said
        .lines()
        .filter_map(|line| serde_json::from_str::<Value>(line).ok());
    lines
        .filter(|line| line["ended"]["held"].is_string())
        .collect()
}

/// A hold that left with the code `exit`, `after_ms` after it began.
fn left(held: &str, after_ms: u64, exit: i32) -> Value {
    json!({"held": held, "after_ms": after_ms, "exit": exit})
}

// A start tern relays to skiff is counted by tern's node and begun by
// skiff's, and only skiff's book is told how its hold ended. So skiff
// says those ends to the end of its link with tern: of the holds on
// skiff whose newest start tern relayed, and of no other.
#[tokio::test]
async fn a_machine_says_the_end_of_its_link_how_the_holds_of_its_relayed_starts_ended() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let now = jiff::Timestamp::now().as_millisecond();
    let lines = [
        kept(
            now,
            9000,
            Some(MAKER),
            ("skiff", "aa000009"),
            &json!({"ended": {"after_ms": 1, "exit": 1}}),
        ),
        kept(
            now,
            4000,
            Some(MAKER),
            ("skiff", "aa000001"),
            &json!({"ended": {"after_ms": 4000, "exit": 78}}),
        ),
        kept(
            now,
            3000,
            Some(MAKER),
            ("skiff", "aa000002"),
            &json!({"ended": {"after_ms": 12, "signal": 9}}),
        ),
        kept(now, 2000, Some(MAKER), ("skiff", "aa000003"), &json!({})),
        kept(
            now,
            1000,
            Some(MAKER),
            ("skiff", "aa000004"),
            &json!({"session": ["s-wren"]}),
        ),
        kept(
            now,
            800,
            Some(BESIDE),
            ("skiff", "aa000005"),
            &json!({"ended": {"after_ms": 5, "exit": 5}}),
        ),
        kept(
            now,
            700,
            None,
            ("skiff", "aa000006"),
            &json!({"ended": {"after_ms": 6, "exit": 6}}),
        ),
        kept(
            now,
            600,
            Some(MAKER),
            ("heron", "aa000007"),
            &json!({"ended": {"after_ms": 7, "exit": 7}}),
        ),
        kept(now, 500, Some(MAKER), ("skiff", "aa000009"), &json!({})),
    ];
    let skiff = skiff_keeping(dir.path(), &lines, MAKER);

    let said = says(&skiff, json!({"RelayedEnded": {"from": MAKER}})).await;

    let ended = json!([
        {"held": "aa000002", "after_ms": 12, "signal": 9},
        {"held": "aa000001", "after_ms": 4000, "exit": 78},
    ]);
    assert_eq!(
        said,
        Ok(json!({"RelayedEnded": {"ended": ended, "unsettled": 2, "at": now - 500}})),
        "wanted the two ended holds tern's starts began here, the newest start first, and two \
         unsettled, the newest asked half a second ago: the hold begun again under an older \
         id and the one that says no end; and none of a hold a session names, one another \
         machine relayed, one asked here or one on another machine"
    );
}

// What is said is bounded, whoever asks: the newest sixty-four, with
// how many more stand unsaid, so the asker knows it was cut and a
// book of thousands of ended holds is one answer of a known size.
#[tokio::test]
async fn a_machine_says_the_newest_sixty_four_ends_and_how_many_more_stand_unsaid() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let now = jiff::Timestamp::now().as_millisecond();
    let lines: Vec<Value> = (0..66_i32)
        .map(|n| {
            let ended = json!({"ended": {"after_ms": n, "exit": 0}});
            let held = format!("bb{n:06}");
            kept(
                now,
                i64::from(6600 - n * 100),
                Some(MAKER),
                ("skiff", &held),
                &ended,
            )
        })
        .collect();
    let skiff = skiff_keeping(dir.path(), &lines, MAKER);

    let said = says(&skiff, json!({"RelayedEnded": {"from": MAKER}})).await;

    let said = said.expect("wanted an answer to the end of the link with the machine that relayed");
    let answer = &said["RelayedEnded"];
    let held: Vec<&str> = (answer["ended"].as_array().into_iter().flatten())
        .filter_map(|one| one["held"].as_str())
        .collect();
    let newest: Vec<String> = (2..66).rev().map(|n| format!("bb{n:06}")).collect();
    assert_eq!(
        held, newest,
        "wanted the sixty-four newest starts' holds, the newest first"
    );
    assert_eq!(
        (&answer["cut"], &answer["unsettled"], answer.get("at")),
        (&json!(2), &json!(0), None),
        "wanted the two oldest counted as cut, none unsettled and so no time of one: {answer}"
    );
}

// A session's process can say a link's words at a node's socket, and
// how another session's hold ended is not its to read: only the end
// of the link with the machine that relayed the starts is answered.
#[tokio::test]
async fn a_machine_says_how_holds_ended_to_no_client_and_no_asker_unproved_that_links_end() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let now = jiff::Timestamp::now().as_millisecond();
    let ended = json!({"ended": {"after_ms": 5, "exit": 5}});
    let lines = [kept(now, 800, Some(BESIDE), ("skiff", "aa000005"), &ended)];
    let skiff = skiff_keeping(dir.path(), &lines, MAKER);
    let only = "skiff says how the holds of relayed starts ended only to the end of its link \
                with the machine that relayed them";

    assert_eq!(
        says(&skiff, json!({"RelayedEnded": {}})).await,
        Err(only.to_owned()),
        "wanted a client, which says no machine it asks for, refused in those words"
    );
    assert_eq!(
        says(&skiff, json!({"RelayedEnded": {"from": BESIDE}})).await,
        Err(format!("{only}, and this asker isn't proved that end")),
        "wanted the end of the link with tern refused the ends of wren's starts"
    );
}

// Tern's node says how the holds skiff's starts began there ended,
// and the end of skiff's link with tern tells skiff's node, whose
// book keeps each by the start it counted: on the newest start of
// that hold on tern, where no session named it and it says no end
// yet, as it keeps the end of a hold skiff itself began.
#[tokio::test]
async fn a_machine_told_how_holds_ended_on_another_keeps_each_by_the_start_it_counted() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let now = jiff::Timestamp::now().as_millisecond();
    let lines = [
        kept(now, 4000, None, (MAKER, "cc000001"), &json!({})),
        kept(
            now,
            3000,
            None,
            (MAKER, "cc000002"),
            &json!({"session": ["s-wren"]}),
        ),
        kept(
            now,
            2000,
            None,
            (MAKER, "cc000003"),
            &json!({"ended": {"after_ms": 7, "exit": 0}}),
        ),
        kept(now, 1000, None, (BESIDE, "cc000001"), &json!({})),
    ];
    let skiff = skiff_keeping(dir.path(), &lines, MAKER);
    let ended = json!([
        left("cc000001", 900, 3),
        left("cc000002", 5, 1),
        left("cc000003", 8, 9),
        left("cc0000ff", 1, 1),
    ]);
    let told = json!({"EndedFrom": {"from": MAKER, "ended": ended}});

    let first = says(&skiff, told.clone()).await;

    assert_eq!(
        first,
        Ok(json!("Noted")),
        "wanted the telling noted, each end kept or needing none"
    );
    let exit_3 = starts::Ended {
        after_ms: 900,
        exit: Some(3),
        signal: None,
    };
    let ends = ["cc000001", "cc000002", "cc000003"].map(|held| ended_as(&skiff, MAKER, held));
    let before = starts::Ended {
        after_ms: 7,
        exit: Some(0),
        signal: None,
    };
    assert_eq!(
        ends,
        [Some(exit_3), None, Some(before)],
        "wanted the start of the first hold on tern to say the end told, none on the one a \
         session names, and the one that said an end to say it still"
    );
    assert_eq!(
        ended_as(&skiff, BESIDE, "cc000001"),
        None,
        "wanted no end on wren's hold of the same id: tern says the ends of tern's holds alone"
    );
    let line = json!({"ended": {"machine": MAKER, "held": "cc000001", "after_ms": 900, "exit": 3}});
    assert_eq!(
        ends_said(dir.path()),
        std::slice::from_ref(&line),
        "wanted the book's file to say the one end kept, on a line of its own"
    );

    let again = says(&skiff, told).await;

    assert_eq!(
        again,
        Ok(json!("Noted")),
        "wanted the same telling noted again"
    );
    assert_eq!(
        ends_said(dir.path()),
        [line],
        "wanted a telling the book keeps already to write no line more"
    );
}

// A telling is the other machine's words, and any process can say a
// link's words at a node's socket. So one past its bounds, one that
// names what could be no machine, one that says a hold ended two
// ways, and one from an asker not proved the end of the link with
// the machine it names are each refused whole, in fixed words.
#[tokio::test]
async fn a_telling_past_its_bounds_or_from_no_proved_end_is_refused_whole_and_keeps_nothing() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let now = jiff::Timestamp::now().as_millisecond();
    let lines = [
        kept(now, 4000, None, (MAKER, "cc000001"), &json!({})),
        kept(now, 1000, None, (BESIDE, "cc000001"), &json!({})),
    ];
    let skiff = skiff_keeping(dir.path(), &lines, MAKER);
    let good = left("cc000001", 900, 3);
    let many: Vec<Value> = (0..65).map(|_| good.clone()).collect();
    let long = left(&"c".repeat(65), 1, 1);
    let twice = json!({"held": "cc000002", "after_ms": 1, "exit": 1, "signal": 9});
    let sent = "skiff takes no telling of how holds ended that is sent so: ";
    for (from, ended, why) in [
        (
            MAKER,
            json!(many),
            format!("{sent}it tells of more than 64 holds"),
        ),
        (
            MAKER,
            json!([good, long]),
            format!("{sent}it names no hold, or one past 64 bytes"),
        ),
        (
            MAKER,
            json!([good, left("", 1, 1)]),
            format!("{sent}it names no hold, or one past 64 bytes"),
        ),
        (
            MAKER,
            json!([good, twice]),
            format!("{sent}a hold it tells of ended by both a code and a signal"),
        ),
        (
            "../tern",
            json!([good]),
            format!("{sent}the machine it names could be no machine's name"),
        ),
        (
            BESIDE,
            json!([good]),
            "skiff is told how holds ended on a machine only by the end of its link with that \
             machine, and this asker isn't proved that end"
                .to_owned(),
        ),
    ] {
        let told = json!({"EndedFrom": {"from": from, "ended": ended}});
        assert_eq!(
            says(&skiff, told).await,
            Err(why),
            "wanted the telling from {from} refused so"
        );
        assert_eq!(
            (
                ended_as(&skiff, MAKER, "cc000001"),
                ended_as(&skiff, BESIDE, "cc000001")
            ),
            (None, None),
            "wanted no end kept of a telling refused, the one it told within its bounds neither"
        );
    }
    assert_eq!(
        ends_said(dir.path()),
        [json!(null); 0],
        "wanted no line of an end in the file"
    );
}

// An end of a link the node keeps in its own process asks at no
// socket: it reads the book its node handed its links. So a node
// hands them its own book of starts as it is made, and that book
// says of the holds a machine relayed what the node's socket says
// to the end of its link with that machine.
#[tokio::test]
async fn a_node_hands_its_links_its_book_which_says_how_the_holds_a_machine_relayed_ended() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let now = jiff::Timestamp::now().as_millisecond();
    let lines = [
        kept(
            now,
            3000,
            Some(MAKER),
            ("skiff", "aa000002"),
            &json!({"ended": {"after_ms": 12, "signal": 9}}),
        ),
        kept(now, 2000, Some(MAKER), ("skiff", "aa000003"), &json!({})),
        kept(
            now,
            800,
            Some(BESIDE),
            ("skiff", "aa000005"),
            &json!({"ended": {"after_ms": 5, "exit": 5}}),
        ),
        kept(
            now,
            600,
            Some(MAKER),
            ("heron", "aa000007"),
            &json!({"ended": {"after_ms": 7, "exit": 7}}),
        ),
    ];
    let skiff = skiff_keeping(dir.path(), &lines, MAKER);

    let handed = skiff.asks.ends_read();
    let said = handed.map(|book| json!(book.relayed_ended(MAKER)));

    let ended = json!([{"held": "aa000002", "after_ms": 12, "signal": 9}]);
    let wanted = json!({"ended": ended, "unsettled": 1, "at": now - 2000});
    assert_eq!(
        said,
        Some(wanted.clone()),
        "wanted the node to have handed its links a book, and that book to say the one ended \
         hold tern's starts began on skiff and the one that says no end; and none of a hold \
         wren relayed or one on another machine"
    );
    assert_eq!(
        says(&skiff, json!({"RelayedEnded": {"from": MAKER}})).await,
        Ok(json!({"RelayedEnded": wanted})),
        "wanted the node's socket to say the same to the end of its link with tern"
    );
}

// And what the other end tells of the holds this node's starts began
// there, an end the node keeps gives that book: it is the node's own,
// so each end is kept by the start the node counted, as one told at
// its socket is, and told there again writes no line more.
#[tokio::test]
async fn the_book_a_node_hands_its_links_keeps_an_end_told_by_the_start_the_node_counted() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let now = jiff::Timestamp::now().as_millisecond();
    let lines = [
        kept(now, 4000, None, (MAKER, "cc000001"), &json!({})),
        kept(now, 1000, None, (BESIDE, "cc000001"), &json!({})),
    ];
    let skiff = skiff_keeping(dir.path(), &lines, MAKER);
    let told = json!([left("cc000001", 900, 3), left("cc0000ff", 1, 1)]);
    let ended: Vec<HoldEnded> = serde_json::from_value(told.clone()).expect("ends as a link says");

    let handed = skiff.asks.ends_read();
    let kept_of_them = handed.map(|book| book.ended_from(MAKER, &ended));

    assert_eq!(
        kept_of_them,
        Some((1, 0)),
        "wanted the node to have handed its links a book, and that book to keep the one end of \
         a start it counted, its file taking the line"
    );
    let exit_3 = starts::Ended {
        after_ms: 900,
        exit: Some(3),
        signal: None,
    };
    assert_eq!(
        (
            ended_as(&skiff, MAKER, "cc000001"),
            ended_as(&skiff, BESIDE, "cc000001")
        ),
        (Some(exit_3), None),
        "wanted the node's own start of the hold on tern to say the end told, and none on \
         wren's hold of the same id"
    );
    let line = json!({"ended": {"machine": MAKER, "held": "cc000001", "after_ms": 900, "exit": 3}});
    assert_eq!(
        ends_said(dir.path()),
        std::slice::from_ref(&line),
        "wanted the node's book's file to say the one end kept, on a line of its own"
    );
    assert_eq!(
        says(&skiff, json!({"EndedFrom": {"from": MAKER, "ended": told}})).await,
        Ok(json!("Noted")),
        "wanted the same ends told at the node's socket noted"
    );
    assert_eq!(
        ends_said(dir.path()),
        [line],
        "wanted the socket's telling to write no line more: the book handed is the node's own"
    );
}

// The book's file may take no line: its disk full, its folder gone.
// The start says the end all the same while the node runs, and the
// end of the link is answered that the file didn't, so nothing reads
// a kept line into a telling the file never took.
#[tokio::test]
async fn an_end_the_books_file_takes_no_line_of_is_answered_as_failed_and_kept_meanwhile() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let now = jiff::Timestamp::now().as_millisecond();
    let lines = [kept(now, 4000, None, (MAKER, "cc000001"), &json!({}))];
    let skiff = skiff_keeping(dir.path(), &lines, MAKER);
    let file = dir.path().join("starts.jsonl");
    fs::remove_file(&file).expect("the book's file out of the way");
    fs::create_dir(&file).expect("a folder where the book's file stood");
    let told = json!({"EndedFrom": {"from": MAKER, "ended": [left("cc000001", 900, 3)]}});

    let first = says(&skiff, told.clone()).await;

    let unkept = "skiff keeps how 1 of those holds ended only while its node runs: its book's \
                  file took no line of them, and says each when it is next written whole, so \
                  none need be told again";
    assert_eq!(
        first,
        Err(unkept.to_owned()),
        "wanted the telling answered as failed, saying what"
    );
    let exit_3 = starts::Ended {
        after_ms: 900,
        exit: Some(3),
        signal: None,
    };
    assert_eq!(
        ended_as(&skiff, MAKER, "cc000001"),
        Some(exit_3),
        "wanted the start to say the end though the file took no line"
    );
    assert_eq!(
        says(&skiff, told).await,
        Ok(json!("Noted")),
        "wanted the telling noted once the start says the end, nothing being left to keep"
    );
}
