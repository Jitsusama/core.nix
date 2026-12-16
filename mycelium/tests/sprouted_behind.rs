//! `mycelium sprout --behind`, which says the person is behind the
//! session that asks: said to the node's own socket and to a worker
//! socket alike, and only where its asker said it; and a node from
//! before the word asked once more without it, the command saying
//! so, as one from before what was typed is.
//!
//! A session the person is behind may start another to publish what
//! he asked for, and that one is held from it unless it is told he
//! is behind its asker. A harness never writes a socket, it runs
//! this command, so that word reaches a start by this option or not
//! at all; and a lane that starts and is told nothing of it is
//! nearer what the person asks than none.

use std::path::Path;

use serde_json::json;

mod sprout;
mod sprout_before;

use sprout::{always, checkout_on_tern, node_answering, worker_sprouts};
use sprout_before::{
    NOT_A_REQUEST, NOT_AN_ASK, Read, a_sprout_read_before, answered_as_json, as_a_node_reading,
    sprouted, started_in, the_one_ask,
};

/// What the command says where its node is from before a sprout said
/// the person is behind its asker, whole.
const WITHOUT_BEHIND: &str = "mycelium sprout: the node here is from before a sprout said the \
                              person is behind it, so it is asked once more without it: the \
                              lane is told nothing of who is behind it";

/// What it says where its node is from before a sprout said what was
/// typed, whole.
const WITHOUT_TYPED: &str = "mycelium sprout: the node here is from before a sprout said what \
                             was typed, so it is asked once more without it: the lane is told \
                             nothing of what was typed";

a_sprout_read_before!(
    /// At a node's own socket, before a sprout said the person is
    /// behind its asker.
    OwnBeforeBehind {
        words, folder, from, on, needs, tolerates, cwd, model, typed, quest, unattended, once,
        surface
    }
);
a_sprout_read_before!(
    /// At a worker socket, before a sprout said so.
    BelowBeforeBehind {
        words, folder, on, zone, once, model, needs, tolerates, from, quest, typed, unattended
    }
);
a_sprout_read_before!(
    /// At a node's own socket, before a sprout said that or what was
    /// typed.
    OwnBeforeEither {
        words, folder, from, on, needs, tolerates, cwd, model, quest, unattended, once, surface
    }
);
a_sprout_read_before!(
    /// At a worker socket, before a sprout said either.
    BelowBeforeEither {
        words, folder, on, zone, once, model, needs, tolerates, from, quest, unattended
    }
);

/// What a cell says the person typed, as `--typed` takes it.
fn typed_said() -> String {
    json!({"line": "7e".repeat(32), "at": 1_796_999_880_000_i64, "changes": ["harbour#12"]})
        .to_string()
}

/// Each ask in `asked`, read as JSON, in the order asked.
fn asks_of(asked: &std::sync::Mutex<Vec<String>>) -> Vec<serde_json::Value> {
    let asked = asked.lock().expect("the asks kept");
    asked
        .iter()
        .map(|ask| serde_json::from_str(ask).expect("an ask is JSON"))
        .collect()
}

/// How many lines of `said` are `line`.
fn times(said: &str, line: &str) -> usize {
    said.lines().filter(|one| *one == line).count()
}

/// The words that name `socket` as the node's own, then `more`.
fn at_own<'a>(socket: &'a Path, more: &[&'a str]) -> Vec<&'a str> {
    let socket = socket.to_str().expect("a socket said in words");
    [&["--socket", socket], more].concat()
}

// The word goes on the ask as its asker said it, to either socket,
// and an ask whose asker said nothing holds no such key: a node from
// before the word refuses any sprout that holds it, so one that never
// holds it starts on every node, as it did.
#[test]
fn a_sprout_says_the_person_is_behind_its_asker_to_either_socket_and_only_where_it_was_said() {
    let (home, rows) = checkout_on_tern();
    let sockets: [(bool, &[&str]); 3] = [
        (true, &[]),
        (false, &[]),
        (false, &["--on", "wren", "--in", "areas/rows"]),
    ];
    for (n, (its_own, where_named)) in sockets.into_iter().enumerate() {
        let at = if its_own {
            "the node's own socket"
        } else {
            "a worker socket"
        };
        for (said_so, kept) in [(true, Some(json!(true))), (false, None)] {
            let socket = home.path().join(format!("at-{n}-{said_so}.sock"));
            let answer = if its_own {
                started_in(&rows)
            } else {
                sprouted()
            };
            let asked = node_answering(&socket, vec![always(answer)]);
            let word: &[&str] = if said_so { &["--behind"] } else { &[] };
            let named = [where_named, word].concat();

            let (ran, said) = if its_own {
                worker_sprouts(home.path(), &rows, None, &at_own(&socket, &named))
            } else {
                worker_sprouts(home.path(), &rows, Some(&socket), &named)
            };

            assert!(ran, "it started at {at}, named {where_named:?}: {said}");
            let ask = the_one_ask(&asked);
            assert_eq!(
                ask["Sprout"].get("behind"),
                kept.as_ref(),
                "to {at}, named {where_named:?}, its asker saying so: {said_so}: {ask}"
            );
        }
    }
}

// A node from before the word refuses the whole ask, naming the
// key, so nothing began. It is asked once more without it, at either
// socket, and the command says so: the lane starts and is told
// nothing of who is behind it, which is what it was told before the
// word.
#[test]
fn a_node_from_before_the_word_is_asked_once_more_without_it_and_the_command_says_so() {
    let (home, rows) = checkout_on_tern();
    let own = home.path().join("old.sock");
    let worker = home.path().join("old-worker.sock");
    let before = || as_a_node_reading::<OwnBeforeBehind>(NOT_A_REQUEST, started_in(&rows));
    let below = || as_a_node_reading::<BelowBeforeBehind>(NOT_AN_ASK, sprouted());
    let asked_own = node_answering(&own, vec![before(), before()]);
    let asked_below = node_answering(&worker, vec![below(), below()]);
    for (below, named, asked) in [
        (None, at_own(&own, &["--behind"]), &asked_own),
        (Some(worker.as_path()), vec!["--behind"], &asked_below),
    ] {
        let (ran, said) = worker_sprouts(home.path(), &rows, below, &named);

        assert!(ran, "its second ask started, below {below:?}: {said}");
        assert_eq!(
            times(&said, WITHOUT_BEHIND),
            1,
            "said once, below {below:?}: {said}"
        );
        let asks = asks_of(asked);
        let [first, second] = asks.as_slice() else {
            panic!("asked, and once more, below {below:?}: {asks:?}");
        };
        assert_eq!(
            first["Sprout"].get("behind"),
            Some(&json!(true)),
            "the first says the word, below {below:?}: {first}"
        );
        let mut without = first.clone();
        let dropped = without["Sprout"]
            .as_object_mut()
            .and_then(|sprout| sprout.remove("behind"));
        assert_eq!(
            (dropped, &without),
            (Some(json!(true)), second),
            "the second leaves that word alone out, below {below:?}"
        );
    }

    // With `-o json` what it prints is the second ask's answer
    // alone, one line of JSON: what it says of asking once more goes
    // to its error stream.
    let own = home.path().join("old-json.sock");
    let worker = home.path().join("old-json-worker.sock");
    let asked_own = node_answering(&own, vec![before(), before()]);
    let asked_below = node_answering(&worker, vec![below(), below()]);
    for (below, named, asked) in [
        (None, at_own(&own, &["--behind"]), &asked_own),
        (Some(worker.as_path()), vec!["--behind"], &asked_below),
    ] {
        let (ran, answer) = answered_as_json(home.path(), &rows, below, &named);

        assert!(ran, "its second ask started, below {below:?}: {answer}");
        assert_eq!(
            answer.get("Err"),
            None,
            "what it prints is the start's answer, below {below:?}: {answer}"
        );
        assert_eq!(
            asks_of(asked).len(),
            2,
            "asked, and once more, below {below:?}"
        );
    }
}

// A node from before what was typed too refuses for one key, then
// the other: it is asked without each in turn, each said once, and
// the third ask, which says neither, is the one that starts.
#[test]
fn a_node_from_before_both_words_of_the_person_is_asked_without_each_in_turn() {
    let (home, rows) = checkout_on_tern();
    let own = home.path().join("older.sock");
    let worker = home.path().join("older-worker.sock");
    let before = || as_a_node_reading::<OwnBeforeEither>(NOT_A_REQUEST, started_in(&rows));
    let below = || as_a_node_reading::<BelowBeforeEither>(NOT_AN_ASK, sprouted());
    let asked_own = node_answering(&own, vec![before(), before(), before()]);
    let asked_below = node_answering(&worker, vec![below(), below(), below()]);
    let typed = typed_said();
    for (below, named, asked) in [
        (
            None,
            at_own(&own, &["--typed", &typed, "--behind"]),
            &asked_own,
        ),
        (
            Some(worker.as_path()),
            vec!["--typed", &typed, "--behind"],
            &asked_below,
        ),
    ] {
        let (ran, said) = worker_sprouts(home.path(), &rows, below, &named);

        assert!(ran, "its third ask started, below {below:?}: {said}");
        assert_eq!(
            (times(&said, WITHOUT_BEHIND), times(&said, WITHOUT_TYPED)),
            (1, 1),
            "each said once, below {below:?}: {said}"
        );
        let asks = asks_of(asked);
        let [first, _, third] = asks.as_slice() else {
            panic!("asked three times, below {below:?}: {asks:?}");
        };
        let mut without = first.clone();
        let dropped = without["Sprout"].as_object_mut().map(|sprout| {
            (
                sprout.remove("behind").is_some(),
                sprout.remove("typed").is_some(),
            )
        });
        assert_eq!(
            (dropped, &without),
            (Some((true, true)), third),
            "the first says both and the third leaves those two alone out, below {below:?}"
        );
    }
}

// Any other refusal is the sprout's answer, one naming a key that
// only begins as the word does among them, and so is that one of an
// ask that said no such word: none is asked again.
#[test]
fn a_sprout_refused_for_anything_else_or_that_never_said_the_word_is_not_asked_again() {
    let (home, rows) = checkout_on_tern();
    let stopped = "the person stopped agents here";
    let before = "not a request: unknown field `behind`, expected one of `words`, `folder`";
    let longer = "not a request: unknown field `behinds`, expected one of `words`, `folder`";
    let refusals = [(true, stopped), (true, longer), (false, before)];
    for (n, (says_it, refusal)) in refusals.into_iter().enumerate() {
        let socket = home.path().join(format!("refusing-{n}.sock"));
        let refused = || always(json!({"Err": refusal}));
        let asked = node_answering(&socket, vec![refused(), refused()]);
        let word: &[&str] = if says_it { &["--behind"] } else { &[] };

        let (ran, said) = worker_sprouts(home.path(), &rows, None, &at_own(&socket, word));

        assert!(!ran, "it was refused, saying the word: {says_it}: {said}");
        assert!(said.contains(refusal), "saying why: {said}");
        assert!(
            !said.contains("asked once more"),
            "and asking nothing more, saying the word: {says_it}: {said}"
        );
        assert_eq!(
            asks_of(&asked).len(),
            1,
            "one ask, saying the word: {says_it}"
        );
    }
}
