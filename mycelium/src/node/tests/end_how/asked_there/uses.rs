//! What sessions use, read of another machine. A node says what a
//! hold's scope uses of its own sessions alone, and no link carries
//! that beside a presence, so whatever draws what a session on
//! another machine costs asks the one node whose socket it reaches
//! to ask there: over the link that reaches the machine now, once,
//! of the sessions it names. It is answered what that machine said
//! of those sessions alone, or why not in words that open with the
//! machine's name.

use super::*;

/// The line that asks what each of `sessions` uses on `machine`.
fn on(machine: &str, sessions: &[&str]) -> Value {
    json!({"UsesOn": {"machine": machine, "sessions": sessions}})
}

/// What a node answers that says each session uses what `uses` says.
fn using(uses: &Value) -> Value {
    json!({"Ok": {"Uses": uses}})
}

/// What a node says a hold's scope uses, read at `at`: each count
/// but the most memory it held, which its kernel says none of, and
/// no log of its session.
fn read_at(at: &str) -> Value {
    json!({"at": at, "since": "2026-12-16T07:00:00Z", "cpu_usec": 50_553_974_u64,
           "memory_bytes": 770_293_760_u64, "memory_peak_bytes": null,
           "read_bytes": 148_456, "written_bytes": 303_257_552_u64, "processes": 3,
           "log_bytes": null, "trees": null})
}

// A session's log lies on its own machine's disk, read by that
// machine's node alone. The bytes it says the log holds are passed
// on with the scope's counts, as it said them, and none where it
// said none.
#[tokio::test]
async fn the_bytes_a_sessions_log_holds_on_another_machine_are_passed_on_as_said() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let (skiff, mut link) = skiff_linked(dir.path(), &store, &terns_end_now()).await;

    let mut logged = read_at("2026-12-16T09:00:03Z");
    logged["log_bytes"] = json!(70_001);
    let said_there = json!({"0u60": logged, "0u61": read_at("2026-12-16T09:00:03Z")});
    let ask = on("tern", &["0u60", "0u61"]);
    let (answer, handed) = asked(&skiff, &mut link, &ask, &using(&said_there)).await;

    assert_eq!(
        answer,
        using(&said_there),
        "each session's log as tern said it, one it found no log of null"
    );
    assert!(handed.is_some(), "tern was asked");
}

// A session's work trees lie on its own machine's disk, counted by
// that machine's guard and said by its node alone. What it says they
// hold is passed on with the scope's counts, as it said it, and
// none where it said none; and its time is a word the other machine
// chose, so one shaped as no node says a time passes nothing on.
#[tokio::test]
async fn what_a_sessions_trees_hold_there_is_passed_on_as_said_and_no_time_misshapen() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let (skiff, mut link) = skiff_linked(dir.path(), &store, &terns_end_now()).await;

    let mut counted = read_at("2026-12-16T09:00:03Z");
    counted["trees"] = json!({"at": "2026-12-16T03:00:00Z", "bytes": 70_001, "whole": false});
    let said_there = json!({"0u70": counted, "0u71": read_at("2026-12-16T09:00:03Z")});
    let ask = on("tern", &["0u70", "0u71"]);
    let (answer, handed) = asked(&skiff, &mut link, &ask, &using(&said_there)).await;
    assert_eq!(
        answer,
        using(&said_there),
        "each session's trees as tern said them, null where it said none"
    );
    assert!(handed.is_some(), "tern was asked");

    let mut steers = said_there;
    steers["0u70"]["trees"]["at"] = json!("2026-12-16\u{1b}[2J");
    let (answer, _handed) = asked(&skiff, &mut link, &ask, &using(&steers)).await;
    let opens = "tern answered what sessions use in words shaped as no node says them";
    assert!(
        refused(&answer).starts_with(opens),
        "a time of its trees that steers a terminal passes nothing on: {answer}"
    );
}

/// The end of tern's link as it says what it carries over its
/// `Carry` connection, of a build that carries an ask what sessions
/// use.
fn terns_end_now() -> Value {
    json!({"Carry": {"machine": "tern", "reopens": true, "stands": true, "uses": true}})
}

// What draws each session's cost runs on one machine and the
// sessions on others, whose nodes alone read their holds' scopes:
// of every one elsewhere it had nothing to draw. Its node asks the
// machine over the link reaching it and passes on what that machine
// said of the sessions asked, and of no other; one it said none of
// is left out, which is not nought.
#[tokio::test]
async fn what_sessions_use_on_another_machine_is_passed_on_of_the_sessions_asked_alone() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let (skiff, mut link) = skiff_linked(dir.path(), &store, &terns_end_now()).await;

    let read = read_at("2026-12-16T09:00:03Z");
    let said_there = json!({"0u01": read, "0u99": read_at("2026-12-16T09:00:01Z")});
    let ask = on("tern", &["0u01", "0u02", "0u03"]);
    let (answer, handed) = asked(&skiff, &mut link, &ask, &using(&said_there)).await;

    assert_eq!(
        answer,
        using(&json!({"0u01": read})),
        "the session tern said figures of as it said them, a count it said none of null, \
         those it said nothing of left out, and none unasked"
    );
    assert_eq!(
        handed,
        Some(json!({"Uses": {"sessions": ["0u01", "0u02", "0u03"]}})),
        "tern is asked over its link, by the ids"
    );
    assert!(handed_nothing(&mut link.0).await, "and it is asked once");
}

// Whatever draws every machine's sessions names this node's own
// among them, and so does the end of a link that asks for another
// machine: it answers from its own holds, and asks no link.
#[tokio::test]
async fn asked_of_its_own_machine_a_node_answers_from_its_own_holds_and_asks_no_link() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let (skiff, mut link) = skiff_linked(dir.path(), &store, &terns_end_now()).await;

    let ask = on(&skiff.machine, &["0u10"]);
    let (answer, handed) = asked(&skiff, &mut link, &ask, &using(&json!({}))).await;

    assert_eq!(
        answer,
        using(&json!({})),
        "a session no hold of its own keeps here is left out"
    );
    assert_eq!(handed, None, "no link is asked");
}

// A view that draws every session's cost names machines that are
// gone and machines whose link the node let rest to spare them: a
// read that dialled each would wake what was put to rest. A machine
// no link reaches is refused in words, and nothing is dialled.
#[tokio::test]
async fn a_machine_no_link_reaches_is_refused_what_its_sessions_use_and_one_at_rest_rests_on() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let (skiff, mut link) = skiff_linked(dir.path(), &store, &terns_end_now()).await;
    assert!(
        skiff.at_rest.ask("heron", "nothing is on it"),
        "heron's rest is asked"
    );
    skiff.at_rest.taken("heron", 7).expect("and taken");

    for machine in ["wren", "heron"] {
        let ask = on(machine, &["0u20"]);
        let (answer, handed) = asked(&skiff, &mut link, &ask, &using(&json!({}))).await;
        let why = refused(&answer);
        assert!(
            why.starts_with(&format!("{machine} is reached by no link here now"))
                && why.contains("this ask dials none")
                && why.ends_with("ask again once `mycelium machines` says a link reaches it"),
            "refused by its name, saying what to do: {answer}"
        );
        assert_eq!(handed, None, "tern's link is asked nothing");
    }
    assert!(
        skiff.at_rest.of_machine("heron").is_some(),
        "heron rests yet: the ask dialled nothing"
    );
}

// A link's end runs apart from its node and is older after each
// update, and one from before the ask carries none, though it
// carries an ask how sessions stand: the machine was asked nothing,
// which reads as no word of what its sessions use.
#[tokio::test]
async fn a_machine_whose_link_is_from_before_an_ask_of_uses_is_refused_and_handed_nothing() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let (skiff, mut link) = skiff_linked(dir.path(), &store, &terns_end()).await;

    let ask = on("tern", &["0u30"]);
    let (answer, handed) = asked(&skiff, &mut link, &ask, &using(&json!({}))).await;

    let why = refused(&answer);
    assert!(
        why.starts_with("tern's link here is too old to carry an ask what sessions use")
            && why.ends_with("`mycelium stood tern` says the build it runs"),
        "refused by its name, saying what to read: {answer}"
    );
    assert_eq!(handed, None, "the link is handed nothing it can't read");
}

// A link carries what its far end holds an ask to, and that end
// would refuse more; the node says so itself, before it asks, of
// its own machine as of another.
#[tokio::test]
async fn more_sessions_than_an_ask_of_uses_carries_are_refused_by_the_machines_name_unasked() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let (skiff, mut link) = skiff_linked(dir.path(), &store, &terns_end_now()).await;

    let many: Vec<String> = (0..257).map(|one| format!("0u{one:04}")).collect();
    let many: Vec<&str> = many.iter().map(String::as_str).collect();
    let (long, own) = ("u".repeat(129), skiff.machine.clone());
    for machine in ["tern", own.as_str()] {
        for sessions in [many.as_slice(), &[long.as_str()]] {
            let ask = on(machine, sessions);
            let (answer, handed) = asked(&skiff, &mut link, &ask, &using(&json!({}))).await;
            let why = refused(&answer);
            assert!(
                why.starts_with(&format!("{machine} is asked what 256 sessions use at most"))
                    && why.contains("128 bytes")
                    && why.ends_with("ask of fewer in each ask, by their ids"),
                "refused by its name, saying what to do: {answer}"
            );
            assert_eq!(handed, None, "the link is asked nothing");
        }
    }
}

// What comes back was chosen figure by figure on the other machine,
// and whoever asked reads it here as this node's answer. A time
// shaped as no node says one, an answer to something else and that
// machine's own refusal each pass on nothing it said of a session,
// the session it said well beside the one it said badly among them.
#[tokio::test]
async fn what_another_machine_answers_of_uses_out_of_shape_is_refused_and_none_passed_on() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let (skiff, mut link) = skiff_linked(dir.path(), &store, &terns_end_now()).await;

    let well = read_at("2026-12-16T09:00:03Z");
    let steers = json!({"0u40": well, "0u41": read_at("2026-12-16\u{1b}[2J")});
    let mut long = read_at("2026-12-16T09:00:03Z");
    long["since"] = json!("s".repeat(129));
    let shaped = "tern answered what sessions use in words shaped as no node says them";
    let other = "tern answered what sessions use with an answer to something else";
    let answers = [
        (using(&steers), shaped),
        (using(&json!({"0u40": long})), shaped),
        (json!({"Ok": "Carrying"}), other),
        (json!({"Ok": {"Stands": {"0u40": {"is": "runs"}}}}), other),
        (
            json!({"Err": "nothing proved who\u{1b}[2J asks"}),
            "tern answered nothing of what sessions use there: nothing proved who [2J asks",
        ),
    ];
    for (reply, opens) in answers {
        let ask = on("tern", &["0u40", "0u41"]);
        let (answer, handed) = asked(&skiff, &mut link, &ask, &reply).await;
        let why = refused(&answer);
        assert!(
            why.starts_with(opens) && why.contains("ask again"),
            "refused by its name, and what it said steers no terminal: {answer}"
        );
        assert!(handed.is_some(), "tern was asked");
    }
}

// A view asks again each few seconds, and one started twice would
// keep two of these waiting on a link at once. One is out to a
// machine at a time: a second is refused while it is, and asked
// once it is answered. An ask how sessions stand there is another
// kind and is held up by none of these, so a view that asks often
// keeps no read of ended sessions waiting.
#[tokio::test]
async fn a_second_ask_of_uses_is_refused_while_one_is_out_and_an_ask_how_sessions_stand_is_not() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let (skiff, mut link) = skiff_linked(dir.path(), &store, &terns_end_now()).await;

    let mut one = at_socket(&skiff);
    said(&mut one.1, &on("tern", &["0u51"])).await;
    let came = first(&mut one, &mut link).await;
    let (second, handed) = asked(
        &skiff,
        &mut link,
        &on("tern", &["0u52"]),
        &using(&json!({})),
    )
    .await;
    let why = refused(&second);
    assert!(
        why.starts_with("tern is being asked what sessions use there for another ask")
            && why.ends_with("ask again once that one is answered"),
        "the second is refused by the machine's name while the first is out: {second}"
    );
    assert_eq!(handed, None, "and the link is handed no second ask");

    let stands = json!({"StandsOn": {"machine": "tern", "sessions": ["0u51"]}});
    let runs = json!({"Ok": {"Stands": {"0u51": {"is": "runs"}}}});
    let (stood, handed) = asked(&skiff, &mut link, &stands, &runs).await;
    assert_eq!(stood, runs, "how a session stands there is asked meanwhile");
    assert!(handed.is_some(), "over the link");

    let Came::Handed(out) = came else {
        panic!("the first was handed to tern's link: {came:?}");
    };
    let read = json!({"0u51": read_at("2026-12-16T09:00:03Z")});
    said(&mut link.1, &replied(&out, &using(&read))).await;
    assert_eq!(
        heard(&mut one.0).await,
        using(&read),
        "the first is answered"
    );
    let next = json!({"0u52": read_at("2026-12-16T09:00:08Z")});
    let ask = on("tern", &["0u52"]);
    let (answer, handed) = asked(&skiff, &mut link, &ask, &using(&next)).await;
    assert_eq!(answer, using(&next), "and the next is asked and answered");
    assert!(handed.is_some(), "over the link");
}
