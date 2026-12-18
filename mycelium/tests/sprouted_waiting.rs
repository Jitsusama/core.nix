//! What `mycelium sprout` from a worker's session says before it asks
//! the worker socket: what the ask waits on, and what asking again
//! does where the command is ended before its answer comes.

use std::sync::{Arc, Mutex};

mod sprout;

use sprout::{Answer, always, checkout_on_tern, node_answering, worker_sprout, worker_sprouts};

/// A machine beside and a zone of it, as a worker's session names them.
const BESIDE: [&str; 4] = ["--on", "wren", "--in", "areas/rows"];

/// What the node standing in refuses each ask with.
const REFUSED: &str = "asked of the worker socket";

/// What the command had said when its ask reached the node, and that
/// ask. Its error stream goes to a file, which the node standing in
/// reads as it takes the ask and before it answers, with a refusal.
fn said_before_asked(named: &[&str]) -> (String, serde_json::Value) {
    let (home, rows) = checkout_on_tern();
    let worker = home.path().join("worker.sock");
    let stream = home.path().join("said");
    let before = Arc::new(Mutex::new(None));
    let (read, kept) = (stream.clone(), Arc::clone(&before));
    let refusing: Answer = Box::new(move |_| {
        *kept.lock().expect("what it had said") = std::fs::read_to_string(read).ok();
        serde_json::json!({"Err": REFUSED})
    });
    let asked = node_answering(&worker, vec![refusing]);
    let said = std::fs::File::create(&stream).expect("a file for its error stream");
    let ran = worker_sprout(home.path(), &rows, Some(&worker), named)
        .stderr(said)
        .status()
        .expect("mycelium runs");
    assert!(
        !ran.success(),
        "the node refused the ask and the command ran well"
    );
    let asks = asked.lock().expect("the asks kept");
    let ask = asks.first().expect("the node was asked nothing");
    let before = before.lock().expect("what it had said").take();
    (
        before.expect("the file of its error stream couldn't be read"),
        serde_json::from_str(ask).expect("an ask is JSON"),
    )
}

// A lane asked of a machine that cuts its first tree is answered
// minutes on, and a caller that bounds the command ends it before
// then, while the lane goes on to begin. The command keeps no bound
// of its own and hears of none, so it can say nothing once it is
// ended: what it waits on and what asking again does are said before
// it asks, with the name that asking again goes under.
#[test]
fn a_sprout_under_a_name_it_was_given_says_before_it_asks_what_it_waits_on() {
    let named = [&BESIDE[..], &["--once", "01J-mine"]].concat();
    let (before, ask) = said_before_asked(&named);
    assert_eq!(
        ask["Sprout"]["once"], "01J-mine",
        "the ask went under another name than the one given: {ask}"
    );
    assert_eq!(
        before,
        "mycelium sprout: asking the node under the name 01J-mine. It answers once a session \
         of the lane is present, which may be minutes where a machine cuts a tree first, and \
         this command waits that long. If this command is ended first the lane may begin all \
         the same: asking again with --once 01J-mine answers with that lane, or begins it \
         where it never began, and begins no second\n",
        "what stood on its error stream as the ask came is not the one line that says what \
         it waits on"
    );
}

// A name of the command's own making is known to nobody else until
// the same line says it.
#[test]
fn a_sprout_under_a_name_of_its_own_making_says_the_name_before_it_asks() {
    let (before, ask) = said_before_asked(&BESIDE);
    let name = ask["Sprout"]["once"]
        .as_str()
        .expect("the ask went under no name");
    assert_eq!(
        before,
        format!(
            "mycelium sprout: asking the node under the name {name}. It answers once a \
             session of the lane is present, which may be minutes where a machine cuts a \
             tree first, and this command waits that long. If this command is ended first \
             the lane may begin all the same: asking again with --once {name} answers with \
             that lane, or begins it where it never began, and begins no second\n"
        ),
        "what stood on its error stream as the ask came is not the one line that says what \
         it waits on and the name it asks under"
    );
}

// A lane below its own hold goes under no name where none is given,
// so asking again joins nothing: the line says that it begins a
// second, and the flag that names one.
#[test]
fn a_sprout_under_no_name_says_before_it_asks_that_asking_again_begins_a_second() {
    let (before, ask) = said_before_asked(&[]);
    assert_eq!(
        ask["Sprout"].get("once"),
        None,
        "an ask below its own hold that was given no name went under one: {ask}"
    );
    assert_eq!(
        before,
        "mycelium sprout: asking the node under no name. It answers once a session of the \
         lane is present, and this command waits that long. If this command is ended first \
         the lane may begin all the same, and asking again begins a second: say --once with \
         a name of your choosing and asking again can't\n",
        "what stood on its error stream as the ask came is not the one line that says what \
         it waits on"
    );
}

// A harness that reads the answer as JSON bounds the command as any
// caller does, so the line is said there too, first, and the
// refusal after it, with the name to ask again under.
#[test]
fn a_sprout_answered_as_json_says_what_it_waits_on_first_all_the_same() {
    let (home, rows) = checkout_on_tern();
    let worker = home.path().join("worker.sock");
    let _asked = node_answering(&worker, vec![always(serde_json::json!({"Err": REFUSED}))]);
    let named = [&BESIDE[..], &["--once", "01J-mine", "-o", "json"]].concat();
    let (ran, said) = worker_sprouts(home.path(), &rows, Some(&worker), &named);
    assert!(
        !ran,
        "a refusal printed as JSON ended the command well: {said}"
    );
    assert_eq!(
        said,
        "mycelium sprout: asking the node under the name 01J-mine. It answers once a session \
         of the lane is present, which may be minutes where a machine cuts a tree first, and \
         this command waits that long. If this command is ended first the lane may begin all \
         the same: asking again with --once 01J-mine answers with that lane, or begins it \
         where it never began, and begins no second\n\
         mycelium: asked of the worker socket; if it began all the same, asking again with \
         --once 01J-mine joins it\n",
        "its error stream is not the line that says what it waits on and then the refusal, \
         with the name to ask again under"
    );
}
