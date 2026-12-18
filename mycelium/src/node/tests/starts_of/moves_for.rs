//! The moves a node holds, asked of it by the end of its link with a
//! machine it made: skiff is the machine asked, wren the worker it
//! made, and the end of their link asks at skiff's socket.
//!
//! `mycelium timings --moves` printed nothing on a worker machine,
//! whose sessions' account holds none of what it reads. The machine
//! that made the workers holds every machine's lines, so a worker's
//! node asks it. The lines name each machine of the realm and each
//! session moved, so these hold the node to saying them only to the
//! end of its link with a machine its book holds standing, for
//! hours an ask may name, the newest where there are more than an
//! answer holds, each landed as the machine it went to told the
//! node, and to keeping nothing of the ask.

use super::super::machines_stopped::works_here;
use super::super::makers::{BESIDE, Keeps, MAKER, a_machine};
use super::super::starter_said::ends_link_with;
use super::super::*;
use crate::declared::Kind;

/// Why skiff refuses an asker that is no end of its link with a
/// machine it made, or says no machine.
const NO_END: &str = "skiff's node says the moves it holds only to the end of its link with a \
                      machine it made, which this asker isn't proved to be: run `mycelium \
                      timings --moves` on skiff";

/// What skiff answers an ask of the moves it holds said as `asked`
/// says at its socket: what it answers as JSON, or why it refused.
async fn asked_of_moves(machine: &Shared<Memory>, asked: Value) -> Result<Value, String> {
    let asked =
        serde_json::from_value(json!({ "MovesFor": asked })).map_err(|error| error.to_string());
    match answered(machine, asked).await {
        Answer::Ok(answer) => Ok(serde_json::to_value(answer).expect("an answer is JSON")),
        Answer::Err(why) => Err(why),
        Answer::Refused(refused) => Err(refused.why),
    }
}

/// Skiff, asked by the end of its link with wren, keeping its
/// timings and its book of the machines it made in `dir`; the book
/// holds wren standing where `made` says so.
fn skiff_asked_by_wrens_end(dir: &Path, made: bool) -> Shared<Memory> {
    let (mut machine, _) = a_machine(dir, Keeps::AsAWorker, false);
    ends_link_with(&mut machine, dir, BESIDE);
    let state = dir.join("state");
    machine.carries = state.join("carries.jsonl");
    machine.timings = Arc::new(crate::timings::Log::at(state.join("timings")));
    machine.book = Book::at(dir.join("made.jsonl")).of_realm(&machine.realm);
    if made {
        let made = made_by("/usr/bin/lend", BESIDE, a_day_out());
        machine.book.made(&made).expect("the make is kept");
    }
    machine
}

/// Skiff where the person works, its asker judged as `by`, keeping
/// its timings in `dir` and a book there that holds wren standing.
/// Its sessions run as its node's own account, as the person's do.
fn skiff_a_person_works_at(dir: &Path, by: By) -> Shared<Memory> {
    let mut machine = works_here(dir);
    let state = dir.join("state");
    machine.carries = state.join("carries.jsonl");
    machine.timings = Arc::new(crate::timings::Log::at(state.join("timings")));
    let made = made_by("/usr/bin/lend", BESIDE, a_day_out());
    machine.book.made(&made).expect("the make is kept");
    machine.vouched = Some(Arc::new(Vouched {
        by,
        charged: None,
        unfenced: None,
        sprouted_from: None,
    }));
    machine
}

/// Keeps in `machine`'s timings a carry of one session from skiff to
/// wren, ordered `ago` seconds before now and ended a second after.
fn carried_ago(machine: &Shared<Memory>, session: &str, ago: i64) {
    let now = jiff::Timestamp::now();
    let at = |seconds: i64| (now - jiff::SignedDuration::from_secs(seconds)).to_string();
    let line = json!({
        "at": at(ago - 1), "act": "carry", "subject": "QEST-20261128-HARBOR",
        "from": "skiff", "to": "wren", "ms": 1_000,
        "steps": [{"step": "find", "ms": 40}, {"step": "answer", "ms": 960}],
        "by": "7KX2QD",
        "sessions": [{"session": session, "asked": at(ago), "told": 100,
                      "handover": {"ms": 300, "steps": [{"step": "session", "ms": 300}]}}],
    });
    let today = jiff::Zoned::now().date();
    (machine.timings.keep(&line, today)).expect("the carry's line is kept");
}

// The machine that made the workers holds every machine's lines, so
// it answers a worker's node the lines its own command prints, read
// as it is asked: one line of them all and a line a move. Its log
// says which machine asked and how many it was said.
#[tokio::test]
async fn a_machine_a_node_made_is_said_the_moves_it_holds_by_the_end_of_its_link() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = skiff_asked_by_wrens_end(dir.path(), true);
    carried_ago(&skiff, "s-harbour", 120);
    let before = crate::lines::said().len();
    let answer = asked_of_moves(&skiff, json!({"hours": 24, "from": BESIDE})).await;
    let answer = answer.expect("the end of its link with a machine it made is answered");
    let said = &answer["Moves"];
    assert_eq!(
        said["by"],
        json!("skiff"),
        "it says whose node read them: {answer}"
    );
    let line = said["line"].as_str().unwrap_or_default();
    assert!(
        line.starts_with("1 move in the last 24 hours"),
        "the one line of them all, as the command prints it: {answer}"
    );
    let moves = said["moves"].as_array().expect("a line a move");
    assert_eq!(moves.len(), 1, "one session carried is one move: {answer}");
    assert!(
        (moves[0].as_str()).is_some_and(|one| one.starts_with("clock kind=move ")),
        "each a line the command prints: {answer}"
    );
    assert_eq!(
        (said.get("left_out"), said.get("alone"), said.get("why")),
        (None, None, None),
        "none left out, and no word that they are one machine's alone: {answer}"
    );
    let logged: Vec<_> = crate::lines::said().into_iter().skip(before).collect();
    let line = "wren's node asks of the moves skiff holds over 24 hours: 1 said".to_owned();
    assert!(logged.contains(&line), "its log says who asked: {logged:?}");
}

// A session's process can say a link's words at this socket, and the
// lines are other sessions' doings. So the node answers only the end
// of its link with the machine named, proved as an asker that relays
// a start is: one that says no machine, or names one whose link it
// doesn't end, is refused in one line that says what works, and the
// log says nothing of it.
#[tokio::test]
async fn an_asker_not_proved_the_end_of_a_made_machines_link_is_said_no_moves() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = skiff_asked_by_wrens_end(dir.path(), true);
    carried_ago(&skiff, "s-harbour", 120);
    let before = crate::lines::said().len();
    for asked in [json!({"hours": 24}), json!({"hours": 24, "from": MAKER})] {
        assert_eq!(
            asked_of_moves(&skiff, asked.clone()).await,
            Err(NO_END.to_owned()),
            "{asked} is refused: no end of a link with the machine it names"
        );
    }
    assert!(
        NO_END.len() < 240,
        "in a line a reader takes in: {}",
        NO_END.len()
    );
    let logged: Vec<_> = crate::lines::said().into_iter().skip(before).collect();
    assert!(
        !logged.iter().any(|line| line.contains("the moves")),
        "and the log says nothing of an asker it didn't prove: {logged:?}"
    );
}

// The machine a person works at made every worker of its realm, and
// its sessions run as its node's own account, so no claim held tells
// a link's end from another process there: proved by a claim alone,
// it refused every worker it made. Its node judges the asker as it
// judges one that hands up a worker's ask of a machine's starts: the
// person's own, as a link's end is, is answered, an agent's process,
// as a session's is, is refused, and its book is held to as ever.
#[tokio::test]
async fn a_maker_a_person_works_at_answers_a_links_end_and_no_agents_process() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = skiff_a_person_works_at(dir.path(), By::Person);
    carried_ago(&skiff, "s-harbour", 120);
    let asked = json!({"hours": 24, "from": BESIDE});
    let answer = asked_of_moves(&skiff, asked.clone()).await;
    let answer = answer.expect("an asker judged the person's, as a link's end is, is answered");
    assert_eq!(
        answer["Moves"]["moves"].as_array().map(Vec::len),
        Some(1),
        "the one move the machine holds is said: {answer}"
    );
    for fence in [Kind::None, Kind::Fence, Kind::Strict] {
        let mut agents = skiff.clone();
        agents.vouched = Some(Arc::new(Vouched {
            by: By::Agent(fence),
            charged: None,
            unfenced: None,
            sprouted_from: None,
        }));
        assert_eq!(
            asked_of_moves(&agents, asked.clone()).await,
            Err(NO_END.to_owned()),
            "an agent's process, fenced {fence:?}, is no link's end and is said none"
        );
    }
    assert_eq!(
        asked_of_moves(&skiff, json!({"hours": 24, "from": MAKER})).await,
        Err(
            "skiff's book of the machines it made holds none standing as \"tern\", so it \
             says its moves to none by that name: run `mycelium timings --moves` on skiff"
                .to_owned()
        ),
        "and a machine its book never made is refused there too"
    );
}

// The asker chooses the hours, and a machine keeps fourteen days of
// its timings. Hours outside 1 to 336 are refused whole, never cut
// to fit, in a line under 240 characters at the longest name a
// machine gets that ends on what to ask.
#[tokio::test]
async fn hours_past_what_a_node_keeps_are_refused_whole_and_never_cut_to_fit() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = skiff_asked_by_wrens_end(dir.path(), true);
    for hours in [0, 337, 65_535] {
        let refused = asked_of_moves(&skiff, json!({"hours": hours, "from": BESIDE})).await;
        let why = format!(
            "skiff says the moves of 1 to 336 hours, and was asked for {hours}: ask for hours \
             within that"
        );
        assert_eq!(refused, Err(why.clone()), "{hours} hours are refused whole");
        // As it reads at a machine's name of 34 letters.
        let longest = why.len() - "skiff".len() + 34;
        assert!(longest < 240, "in a line a reader takes in: {longest}");
    }
    let most = asked_of_moves(&skiff, json!({"hours": 336, "from": BESIDE})).await;
    assert_eq!(
        most,
        Ok(json!({"Moves": {"by": "skiff", "moves": []}})),
        "the most hours are read, and nothing moved in them"
    );
}

// The node says its moves to a machine it made and to no other: one
// its book holds none standing as is refused by name, though its
// link's end asks, and a book that can't be read refuses too, saying
// to ask again, since the node can't say whom it made.
#[tokio::test]
async fn a_machine_the_book_holds_none_standing_as_is_said_no_moves() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = skiff_asked_by_wrens_end(dir.path(), false);
    carried_ago(&skiff, "s-harbour", 120);
    let asked = json!({"hours": 24, "from": BESIDE});
    assert_eq!(
        asked_of_moves(&skiff, asked.clone()).await,
        Err(
            "skiff's book of the machines it made holds none standing as \"wren\", so it \
             says its moves to none by that name: run `mycelium timings --moves` on skiff"
                .to_owned()
        ),
        "a machine its book never made is refused by name"
    );
    fs::create_dir(dir.path().join("made.jsonl")).expect("a folder in the book's place");
    let unread = asked_of_moves(&skiff, asked)
        .await
        .expect_err("an unread book refuses");
    assert!(
        unread.starts_with(
            "skiff can't say whether it made the machine that asks, since its book of the \
             machines it made couldn't be read; ask again: "
        ),
        "a book that can't be read says so, and to ask again: {unread}"
    );
}

// An answer crosses a link in one line, and the asker waits thirty
// seconds on it. So it says the newest 256 moves and how many older
// ones it left out, and its one line still counts them all: a
// reader is never told fewer moved than did.
#[tokio::test]
async fn an_answer_says_the_newest_moves_and_how_many_older_it_left_out() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = skiff_asked_by_wrens_end(dir.path(), true);
    for one in 0..300_i64 {
        carried_ago(&skiff, &format!("s-{one:03}"), 3_000 - one * 5);
    }
    let answer = asked_of_moves(&skiff, json!({"hours": 24, "from": BESIDE})).await;
    let answer = answer.expect("answered");
    let said = &answer["Moves"];
    let moves = said["moves"].as_array().expect("a line a move");
    assert_eq!(
        (moves.len(), &said["left_out"]),
        (256, &json!(44)),
        "the most an answer says, and how many it left out"
    );
    let line = said["line"].as_str().unwrap_or_default();
    assert!(
        line.starts_with("300 moves in the last 24 hours"),
        "its one line counts those left out too: {line}"
    );
    let (first, last) = (moves[0].as_str(), moves[255].as_str());
    assert!(
        first.is_some_and(|one| one.contains("s-044"))
            && last.is_some_and(|one| one.contains("s-299")),
        "the newest are kept, oldest first: {first:?} to {last:?}"
    );
}

// How a carry landed is said by the machine it went to, and a node
// keeps that word in a folder of its own beside what each machine
// told it of its carries. So a node asked by a link's end reads that
// folder as its own command does: the move heron's node told it of
// lands as wren said.
#[tokio::test]
async fn a_move_a_node_was_told_of_is_said_landed_as_the_machine_it_went_to_said() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = skiff_asked_by_wrens_end(dir.path(), true);
    carried_ago(&skiff, "s-harbour", 600);
    let ordered = jiff::Timestamp::now() - jiff::SignedDuration::from_secs(120);
    let came = ordered + jiff::SignedDuration::from_secs(30);
    let carry = json!({
        "from": "heron", "to": BESIDE, "quest": "QEST-20261128-LAGOON", "session": "0a17",
        "at": ordered.to_string(),
    });
    let mut told = carry.clone();
    told["by"] = json!("node@heron");
    told["left"] = json!(true);
    told["timed"] = json!({
        "ms": 40_000, "asked": carry["at"],
        "steps": [{"step": "find", "ms": 40}, {"step": "answer", "ms": 39_960}],
    });
    let mut word = carry;
    word["landed"] = json!({"at": came.to_string(), "whole": true});
    let state = dir.path().join("state");
    let kept = [
        (state.join("claims"), "heron.carries", told),
        (state.join(crate::moves::landed::TOLD), BESIDE, word),
    ];
    for (folder, file, held) in kept {
        fs::create_dir_all(&folder).expect("a folder its node keeps");
        fs::write(folder.join(file), json!([held]).to_string()).expect("what it was told");
    }

    let answer = asked_of_moves(&skiff, json!({"hours": 24, "from": BESIDE})).await;

    let answer = answer.expect("answered");
    let moves = answer["Moves"]["moves"].as_array().expect("a line a move");
    let mut lines = moves.iter().filter_map(Value::as_str);
    let told_of = lines.find(|one| one.contains(" of=0a17 "));
    assert!(
        told_of.is_some_and(|one| one.ends_with(" landed=whole")),
        "the move heron's node told it of lands as wren said: {answer}"
    );
}
