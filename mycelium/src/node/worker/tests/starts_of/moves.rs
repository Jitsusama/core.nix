//! The hour's moves asked through the worker socket: asked of the
//! machine that made this one, for a hold that reads the realm and
//! for no other, and answered with this node's own, said as its
//! own, where that machine can't be asked.
//!
//! `mycelium timings --moves` reads the folders of the account that
//! runs it, and a session on a worker machine runs as an account
//! whose folders hold none: it printed nothing and ended well, which
//! read as an hour in which nothing moved. Skiff is the worker,
//! kestrel the machine that made it, and the session asks from the
//! hold `5e551011`.

use super::*;

/// How long a case waits on an answer before failing: past the
/// thirty seconds a case moves the clock by.
const LONG: Duration = Duration::from_secs(120);

/// What the link with kestrel says as it connects: that it carries
/// an ask of the moves a machine holds where `moves`.
fn carries_moves(moves: bool) -> Value {
    let mut carry = json!({"Carry": {"machine": "kestrel", "reopens": true}});
    if moves {
        carry["Carry"]["moves"] = json!(true);
    }
    carry
}

/// An ask of the last day's moves, as a session says it at the
/// worker socket.
fn of_a_day() -> Value {
    json!({"Moves": {"hours": 24}})
}

/// What kestrel's node answers of the moves it holds.
fn kestrels() -> Value {
    json!({"Ok": {"Moves": {
        "by": "kestrel",
        "line": "2 moves in the last 24 hours, 1 begun by software and 1 asked",
        "moves": ["clock kind=move of=01b2 at=2026-11-28T20:00:00Z end=ok by=asked landed=whole",
                  "clock kind=move of=7f3a at=2026-11-28T21:00:00Z end=unsaid by=software \
                   landed=unknown"],
    }}})
}

/// What skiff's node answers this process, which runs in the hold
/// `5e551011`, asking `asked` at its worker socket on a connection
/// of its own, waited on for [`LONG`].
async fn asks_long(skiff: &Shared<Memory>, asked: &Value) -> Value {
    let mut session = BufReader::new(served(skiff, &Holdings::default()));
    let line = format!("{asked}\n");
    let asking = session.get_mut().write_all(line.as_bytes());
    asking.await.expect("the session asks");
    let mut answer = String::new();
    let read = tokio::time::timeout(LONG, session.read_line(&mut answer)).await;
    read.expect("the node answers in time")
        .expect("its answer reads");
    serde_json::from_str(&answer).expect("a line of JSON")
}

/// What skiff's node answers `asked` where it is to hand the link
/// nothing.
async fn answered_alone(
    skiff: &Shared<Memory>,
    lines: &mut Lines<BufReader<OwnedReadHalf>>,
    asked: &Value,
) -> Value {
    tokio::select! {
        biased;
        handed = heard(lines) => panic!("what the node answers itself was handed on: {handed}"),
        answer = asks_long(skiff, asked) => answer,
    }
}

/// Skiff as kestrel made it, keeping its timings in `dir`, where one
/// session was carried to tern two minutes ago.
fn skiff_that_carried(dir: &Path) -> Shared<Memory> {
    let (mut skiff, _given, _book) = skiff_made_by_a_persons(dir);
    skiff.carries = dir.join("state").join("carries.jsonl");
    skiff.timings = Arc::new(crate::timings::Log::at(dir.join("state").join("timings")));
    let now = jiff::Timestamp::now();
    let at = |seconds: i64| (now - jiff::SignedDuration::from_secs(seconds)).to_string();
    let line = json!({
        "at": at(119), "act": "carry", "subject": "QEST-20261128-HARBOR",
        "from": "skiff", "to": "tern", "ms": 1_000,
        "steps": [{"step": "find", "ms": 40}, {"step": "answer", "ms": 960}],
        "by": "7KX2QD",
        "sessions": [{"session": "s-harbour", "asked": at(120), "told": 100,
                      "handover": {"ms": 300, "steps": [{"step": "session", "ms": 300}]}}],
    });
    let today = jiff::Zoned::now().date();
    (skiff.timings.keep(&line, today)).expect("the carry's line is kept");
    skiff
}

/// Holds `answer` to skiff's own node's lines, said as its own for
/// the reason `why`: the one move [`skiff_that_carried`] keeps.
fn holds_skiffs_own(answer: &Value, why: &str) {
    let said = &answer["Ok"]["Moves"];
    assert_eq!(
        (&said["by"], &said["alone"], &said["why"]),
        (&json!("skiff"), &json!(true), &json!(why)),
        "the answer is skiff's own node's, and says so and why: {answer}"
    );
    let moves = said["moves"].as_array().expect("a line a move");
    assert_eq!(moves.len(), 1, "the one move skiff's node holds: {answer}");
    assert!(
        (said["line"].as_str()).is_some_and(|line| line.starts_with("1 move in the last 24 hours")),
        "with the one line of them, as the command prints it: {answer}"
    );
}

// The machine that made the workers holds every machine's lines, so
// a session's ask goes to it over the link that reaches it, hours
// and nothing else, and its answer reaches the session as the lines
// that machine's command prints, said as that machine's whatever
// name the answer bore. The log says which hold asked.
#[tokio::test]
async fn a_session_is_said_the_hours_moves_by_the_machine_that_made_its_own() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = skiff_that_carried(dir.path());
    let (mut lines, mut writing) = carried(&skiff, &carries_moves(true)).await;
    let before = crate::lines::said().len();
    let asked = of_a_day();
    let mut asking = std::pin::pin!(asks_long(&skiff, &asked));
    let handed = handed(&mut lines, &mut asking).await;
    assert_eq!(
        handed["asked"],
        json!({"Moves": {"hours": 24}}),
        "the link with the machine that made skiff is handed the hours: {handed}"
    );
    let mut there = kestrels();
    there["Ok"]["Moves"]["by"] = json!("osprey");
    said(&mut writing, &json!({"ask": handed["ask"], "reply": there})).await;
    assert_eq!(
        asking.await,
        kestrels(),
        "the session hears that machine's lines, said as the machine that was asked"
    );
    let log: Vec<_> = crate::lines::said().into_iter().skip(before).collect();
    let line = "5e551011 asks kestrel, which made skiff, of the moves it holds over 24 hours";
    assert!(
        log.iter().any(|said| said == line),
        "skiff's log says which hold asked which machine: {log:?}"
    );
}

// It is a read of the realm: the lines name every machine and each
// session moved. So a hold is weighed as for any other read before
// anything is asked or read, and a strict hold is told nothing of
// the moves, not this node's own either. An ask that says a machine
// it comes from is no session's, and hours an ask may not name are
// refused whole; none of them is handed to a link.
#[tokio::test]
async fn a_strict_hold_is_said_no_moves_and_an_ask_out_of_bounds_goes_to_no_machine() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = skiff_that_carried(dir.path());
    let (mut lines, _writing) = carried(&skiff, &carries_moves(true)).await;
    let from = json!({"Moves": {"hours": 24, "from": "kestrel"}});
    assert_eq!(
        answered_alone(&skiff, &mut lines, &from).await,
        json!({"Err": "skiff's worker socket takes an ask of the hour's moves from a session, \
                       and this one says the machine it comes from, which only a link's end \
                       says; ask again leaving `from` out"}),
        "an ask that says a machine it comes from is no session's"
    );
    for hours in [0, 337] {
        let asked = json!({"Moves": {"hours": hours}});
        let why = format!(
            "skiff says the moves of 1 to 336 hours, and was asked for {hours}: ask for hours \
             within that"
        );
        assert_eq!(
            answered_alone(&skiff, &mut lines, &asked).await,
            json!({ "Err": why }),
            "{hours} hours are refused whole at the socket"
        );
    }
    let later = json!({"Moves": {"hours": 24, "since": "2026-11-28"}});
    let unread = answered_alone(&skiff, &mut lines, &later).await;
    assert!(
        (unread["Err"].as_str()).is_some_and(|why| why.contains("unknown field `since`")),
        "an ask that says a word this build can't read is refused whole: {unread}"
    );
    crate::hold::say_fenced(&skiff.held, "5e551011", Kind::Strict).expect("said strict");
    let strict = answered_alone(&skiff, &mut lines, &of_a_day()).await;
    let why = strict["Err"].as_str().unwrap_or_default();
    assert!(
        why.starts_with("5e551011 runs in the strict fence"),
        "a strict hold is refused the read, as any read of the realm: {strict}"
    );
    assert!(
        !strict.to_string().contains("clock kind=move"),
        "and is said none of this node's own lines either: {strict}"
    );
}

// A link runs apart from its node and is older after each update,
// and the machine that made this one may run a build from before
// the ask. Neither reads it, so neither is asked: the session is
// answered this node's own lines, which say in one sentence that
// they are its own and why, and never nothing.
#[tokio::test]
async fn a_machine_from_before_the_ask_leaves_a_session_its_own_nodes_lines_said_as_its_own() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = skiff_that_carried(dir.path());
    let before = "kestrel, which made skiff, runs a node from before this ask, so these are \
                  the moves skiff's own node holds and no other machine's";
    // A link that never said it carries the ask is handed none.
    let (mut lines, _writing) = carried(&skiff, &carries_moves(false)).await;
    let answer = answered_alone(&skiff, &mut lines, &of_a_day()).await;
    holds_skiffs_own(&answer, before);
    drop(lines);

    // An end, or its node, from before the ask says so by name.
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = skiff_that_carried(dir.path());
    let (mut lines, mut writing) = carried(&skiff, &carries_moves(true)).await;
    for older in [
        "kestrel runs a node from before this ask, so it was asked nothing of the moves it holds",
        "kestrel's link here is from before this ask, so kestrel was asked nothing of the \
         moves it holds",
    ] {
        let asked = of_a_day();
        let mut asking = std::pin::pin!(asks_long(&skiff, &asked));
        let handed = handed(&mut lines, &mut asking).await;
        said(
            &mut writing,
            &json!({"ask": handed["ask"], "reply": {"Err": older}}),
        )
        .await;
        holds_skiffs_own(&asking.await, before);
    }
}

// With the machine that made this one out of reach, or reached and
// silent for the thirty seconds its answer is waited on, a session
// reads its own node's lines, and the sentence beside them says
// which it was: a worker counts only its own until that machine
// answers again.
#[tokio::test]
async fn a_machine_out_of_reach_or_silent_leaves_a_session_its_own_nodes_lines() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = skiff_that_carried(dir.path());
    let answer = asks_long(&skiff, &of_a_day()).await;
    holds_skiffs_own(
        &answer,
        "kestrel, which made skiff, wasn't reached, so these are the moves skiff's own node \
         holds and no other machine's: no link reaches kestrel now",
    );

    let (mut lines, _writing) = carried(&skiff, &carries_moves(true)).await;
    let asked = of_a_day();
    let mut asking = std::pin::pin!(asks_long(&skiff, &asked));
    let _handed = handed(&mut lines, &mut asking).await;
    tokio::time::pause();
    tokio::time::advance(Duration::from_secs(31)).await;
    tokio::time::resume();
    holds_skiffs_own(
        &asking.await,
        "kestrel, which made skiff, was asked and answered nothing in 30 s, so these are the \
         moves skiff's own node holds and no other machine's",
    );
}

// What the machine that made this one refuses in words of its own
// reaches the session as a refusal, since it says what to do; and
// an answer that is none of moves, or holds more than an answer of
// this build does, is passed on none of: a session prints what its
// node vouched for.
#[tokio::test]
async fn a_refusal_reaches_the_session_as_one_and_an_answer_out_of_bounds_is_passed_on_none_of() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = skiff_that_carried(dir.path());
    let (mut lines, mut writing) = carried(&skiff, &carries_moves(true)).await;
    let refused = "kestrel's book of the machines it made holds none standing as \"skiff\", so \
                   it says its moves to none by that name: run `mycelium timings --moves` on \
                   kestrel";
    let none = "kestrel, which made skiff, answered an ask of the moves it holds with \
                something else, or with more than an answer holds, so none of it is printed; \
                ask again";
    let many: Vec<String> = (0..257)
        .map(|one| format!("clock kind=move of={one}"))
        .collect();
    for (reply, heard) in [
        (json!({"Err": refused}), refused),
        (
            json!({"Ok": {"Stays": {"machine": "kestrel", "stands": "as it read it"}}}),
            none,
        ),
        (
            json!({"Ok": {"Moves": {"by": "kestrel", "moves": many}}}),
            none,
        ),
        (
            json!({"Ok": {"Moves": {"by": "kestrel", "moves": ["clock \u{1b}[2J"]}}}),
            none,
        ),
    ] {
        let asked = of_a_day();
        let mut asking = std::pin::pin!(asks_long(&skiff, &asked));
        let handed = handed(&mut lines, &mut asking).await;
        said(&mut writing, &json!({"ask": handed["ask"], "reply": reply})).await;
        assert_eq!(
            asking.await,
            json!({ "Err": heard }),
            "what kestrel said reaches the session as a refusal: {reply}"
        );
    }
}

// A connection that says a presence is kept for its session's
// lines, and an answer of every move would come between them. So
// the ask is the first and only one of a connection of its own,
// and one made after a presence is refused in words that say so.
#[tokio::test]
async fn the_hours_moves_asked_after_a_presence_are_refused_for_a_connection_of_their_own() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = skiff_that_carried(dir.path());
    let mut client = reads::client_of(&skiff);
    let answer = tokio::task::spawn_blocking(move || {
        let present = client.ask(&json!({"Presence": {"presence": presence("01c3", "7WRKR1")}}));
        (present, client.ask(&of_a_day()))
    })
    .await
    .expect("the session's run");
    let (present, answer) = answer;
    assert_eq!(
        present,
        json!({"Ok": "Present"}),
        "the connection holds a presence"
    );
    assert_eq!(
        answer,
        json!({"Err": "the hour's moves are asked on a connection of their own"}),
        "an ask after a presence is told to ask on a connection of its own"
    );
}
