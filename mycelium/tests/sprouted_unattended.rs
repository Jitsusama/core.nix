//! `mycelium sprout --unattended`, which says nobody attends the
//! session a sprout starts: said to the node's own socket and to a
//! worker socket alike, and only where its asker said it; and of a
//! node from before the word, asked once and nothing in its stead,
//! the command saying what would mend that and who is told, since no
//! call starts such a lane there.
//!
//! The lead's ruling of 12 December 2026: a harness never writes a
//! socket, it runs this command, so what a cell says of who attends a
//! lane it starts reaches that lane's start by this option or not at
//! all; and a start read without the word begins a session somebody
//! attends, the worse error for the person, so a node that can't keep
//! the word is asked for no lane at all.

use serde_json::json;

mod sprout;
mod sprout_before;

use sprout::{Answer, always, checkout_on_tern, node_answering, worker_sprouts};
use sprout_before::{
    NOT_A_REQUEST, NOT_AN_ASK, Read, a_sprout_read_before, answered_as_json, as_a_node_reading,
    sprouted, started_in, the_one_ask,
};

/// What the command says where its node is from before a sprout said
/// nobody attends its session, whole: what would mend it and whose
/// that is, that no call starts such a lane until then, and who is
/// told.
const BEFORE_UNATTENDED: &str = "the node here is older than --unattended, so nothing was \
                                 started: it would start the lane as one somebody attends. \
                                 What mends it is a build of mycelium here that keeps the \
                                 word, this command's build or a later, which is for whoever \
                                 keeps this machine to bring about. No call starts such a \
                                 lane on this machine until then: a session that meets this \
                                 tells its orchestrator, as a finding";

a_sprout_read_before!(
    /// At a node's own socket, before a sprout said nobody attends
    /// its session.
    OwnBeforeUnattended { words, folder, from, on, needs, cwd, model, typed, quest, surface }
);
a_sprout_read_before!(
    /// At a worker socket, before a sprout said nobody attends its
    /// lane.
    BelowBeforeUnattended { words, folder, on, zone, once, model, needs, from, quest, typed }
);

/// What a node from before a sprout was a node's own to judge answers
/// the line it was asked, made as such a node makes it: serde's own
/// refusal of a request it has no variant for, wrapped as the node
/// wraps any line it can't read. A start it answers `started`.
fn as_a_node_before_sprouts(started: serde_json::Value) -> Answer {
    // The requests of such a node, as far as matters here: serde
    // refuses what isn't among them by name.
    #[derive(serde::Deserialize)]
    enum Old {
        Start(serde_json::Value),
    }
    Box::new(
        move |ask: &str| match serde_json::from_str::<Old>(ask.trim_end()) {
            Ok(Old::Start(read)) => {
                drop(read);
                started
            }
            Err(error) => json!({"Err": format!("{NOT_A_REQUEST}: {error}")}),
        },
    )
}

// The word goes with a sprout that says it and with no other: a node
// from before it refuses any sprout that holds the key, so one whose
// asker said nothing never holds it and starts on every node, as it
// did.
#[test]
fn a_sprout_says_nobody_attends_it_to_either_socket_and_only_where_its_asker_said_so() {
    let (home, rows) = checkout_on_tern();
    for (n, (said_so, kept)) in [(true, Some(json!(true))), (false, None)]
        .into_iter()
        .enumerate()
    {
        let word: &[&str] = if said_so { &["--unattended"] } else { &[] };
        let own = home.path().join(format!("now-{n}.sock"));
        let asked = node_answering(&own, vec![always(started_in(&rows))]);
        let own = own.to_str().expect("a socket said in words");
        let named = [&["--socket", own], word].concat();

        let (ran, said) = worker_sprouts(home.path(), &rows, None, &named);

        assert!(ran, "it started at the node's own socket: {said}");
        let ask = the_one_ask(&asked);
        assert_eq!(
            ask["Sprout"].get("unattended"),
            kept.as_ref(),
            "to the node's own socket, its asker saying so: {said_so}: {ask}"
        );

        for (m, where_named) in [&[][..], &["--on", "wren", "--in", "areas/rows"]]
            .into_iter()
            .enumerate()
        {
            let worker = home.path().join(format!("worker-{n}-{m}.sock"));
            let asked = node_answering(&worker, vec![always(sprouted())]);
            let named = [where_named, word].concat();

            let (ran, said) = worker_sprouts(home.path(), &rows, Some(&worker), &named);

            assert!(ran, "it started, named {where_named:?}: {said}");
            let ask = the_one_ask(&asked);
            assert_eq!(
                ask["Sprout"].get("unattended"),
                kept.as_ref(),
                "to a worker socket, named {where_named:?}, its asker saying so: {said_so}: {ask}"
            );
        }
    }
}

// A node from before the word refuses the whole ask, so nothing
// began. The same ask without the word would start a lane somebody
// attends where its asker said nobody does, so the command asks
// nothing more; and no call starts such a lane on that node, so it
// ends on who is told and names none.
#[test]
fn a_node_from_before_the_word_is_asked_once_and_the_command_says_what_would_mend_it() {
    let (home, rows) = checkout_on_tern();
    for (n, json) in [false, true].into_iter().enumerate() {
        let own = home.path().join(format!("old-{n}.sock"));
        let worker = home.path().join(format!("old-worker-{n}.sock"));
        let before = || as_a_node_reading::<OwnBeforeUnattended>(NOT_A_REQUEST, started_in(&rows));
        let below = || as_a_node_reading::<BelowBeforeUnattended>(NOT_AN_ASK, sprouted());
        let asked_own = node_answering(&own, vec![before(), before()]);
        let asked_below = node_answering(&worker, vec![below(), below()]);
        let own = own.to_str().expect("a socket said in words");
        for (below, named, asked) in [
            (None, &["--socket", own, "--unattended"][..], &asked_own),
            (Some(worker.as_path()), &["--unattended"], &asked_below),
        ] {
            if json {
                let (ran, answer) = answered_as_json(home.path(), &rows, below, named);
                assert_eq!(
                    (ran, answer),
                    (false, json!({"Err": BEFORE_UNATTENDED})),
                    "with -o json it fails too, as a socket answers a failure, below {below:?}"
                );
            } else {
                let (ran, said) = worker_sprouts(home.path(), &rows, below, named);
                assert!(!ran, "nothing started, below {below:?}: {said}");
                assert!(
                    said.trim_end().ends_with(BEFORE_UNATTENDED),
                    "it ends on what would mend it and who is told, below {below:?}: {said}"
                );
            }
            let ask = the_one_ask(asked);
            assert_eq!(
                ask["Sprout"]["unattended"],
                json!(true),
                "the one ask said the word, below {below:?}: {ask}"
            );
        }
    }
}

// A node from before a sprout was its own to judge is asked for the
// start the command judged, as it was then, and reads a start that
// says the word as it reads any key it doesn't know: it would begin a
// lane somebody attends. So where its asker said nobody does, that
// node is asked no start, and the command says of it what it says of
// any node from before the word.
#[test]
fn a_node_from_before_sprouts_were_its_own_is_asked_no_start_for_a_lane_nobody_attends() {
    let (home, rows) = checkout_on_tern();
    let own = home.path().join("older.sock");
    let older = || as_a_node_before_sprouts(started_in(&rows));
    let asked = node_answering(&own, vec![older(), older()]);
    let own = own.to_str().expect("a socket said in words");

    let (ran, said) = worker_sprouts(home.path(), &rows, None, &["--socket", own, "--unattended"]);

    assert!(!ran, "nothing started: {said}");
    assert!(
        said.trim_end().ends_with(BEFORE_UNATTENDED),
        "it ends on what would mend it and who is told: {said}"
    );
    let ask = the_one_ask(&asked);
    assert_eq!(
        ask["Sprout"]["unattended"],
        json!(true),
        "the one ask was the sprout, which said the word: {ask}"
    );
}

/// A refusal of a node's own, which has nothing to do with the word.
const NO_MACHINE: &str = "no machine is what it needs, so nothing was started";

// The command says its own words of a node from before the word only
// where that node's refusal names the key and the ask held it. Any
// other refusal of a sprout that said the word is the node's, said as
// the node said it; and so is one naming the key to an ask that left
// it out, which no node says and a stand-in does here.
#[test]
fn any_other_refusal_is_said_as_the_node_said_it() {
    let (home, rows) = checkout_on_tern();
    let names_the_key =
        |opens: &str| format!("{opens}: unknown field `unattended`, expected `words`");
    let cases = [
        (true, NO_MACHINE.to_owned(), NO_MACHINE.to_owned()),
        (
            false,
            names_the_key(NOT_A_REQUEST),
            names_the_key(NOT_AN_ASK),
        ),
    ];
    for (n, (said_so, at_its_own, below_its_hold)) in cases.into_iter().enumerate() {
        let word: &[&str] = if said_so { &["--unattended"] } else { &[] };
        let own = home.path().join(format!("refuses-{n}.sock"));
        let worker = home.path().join(format!("refuses-worker-{n}.sock"));
        let asked_own = node_answering(&own, vec![always(json!({"Err": at_its_own}))]);
        let asked_below = node_answering(&worker, vec![always(json!({"Err": below_its_hold}))]);
        let own = own.to_str().expect("a socket said in words");
        let at_own = [&["--socket", own], word].concat();
        for (below, named, asked, refusal) in [
            (None, at_own.as_slice(), &asked_own, &at_its_own),
            (Some(worker.as_path()), word, &asked_below, &below_its_hold),
        ] {
            let (ran, said) = worker_sprouts(home.path(), &rows, below, named);
            assert!(!ran, "nothing started, below {below:?}: {said}");
            assert!(
                said.trim_end().ends_with(refusal.as_str()),
                "it ends on the node's own refusal, below {below:?}: {said}"
            );
            assert!(
                !said.contains("older than --unattended"),
                "and says nothing of a node from before the word, below {below:?}: {said}"
            );
            let ask = the_one_ask(asked);
            assert_eq!(
                ask["Sprout"].get("unattended").is_some(),
                said_so,
                "its one ask held the word only where its asker said it, below {below:?}: {ask}"
            );
        }
    }
}
