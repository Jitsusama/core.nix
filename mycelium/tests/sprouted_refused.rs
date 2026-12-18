//! How `mycelium sprout` ends where its node refuses it, at either
//! socket and however its answer is printed: as a failure, the
//! refusal the last line of its error stream, and with `-o json` the
//! node's answer printed whole before it. A harness runs this command
//! and reads how it ended, so a refused lane whose command ended well
//! read as one begun.
//!
//! A refusal ends with the call that works from where its asker
//! stands, so the sprout that a lane refused its sessions' home is
//! told is run here as it is written, against the same stand-in.

use std::process::Output;

use serde_json::{Value, json};

mod called;
mod sprout;

use sprout::{always, checkout_on_tern, node_answering, worker_sprout, worker_sprouts};

/// What the node on tern answers a lane it would begin in its
/// sessions' home, which its strict fence won't let it write.
const AT_HOME: &str = "tern would begin this start at home, which its strict fence won't let it \
     write, so the start must name the folder of the work it's for: \
     `mycelium sprout --in DIR -- WORDS`";

/// The one line of JSON `ran` printed.
fn printed(ran: &Output) -> Value {
    let printed = String::from_utf8_lossy(&ran.stdout);
    serde_json::from_str(printed.trim_end())
        .unwrap_or_else(|error| panic!("one line of JSON, not {printed:?}: {error}"))
}

/// The last line of `said`, a command's error stream.
fn last_of(said: &str) -> &str {
    said.lines().next_back().unwrap_or_default()
}

// A session on a cloud machine asked for a strict lane that named no
// folder, as its harness asks one, with `-o json`. Its node refused
// it the sessions' home, and the command printed the refusal and
// ended well, so what ran it could take the lane as begun. It ends
// as a failure, and the sprout its refusal names, run as it is
// written, names a folder and is answered a lane.
#[test]
fn a_lane_refused_at_home_ends_as_failed_and_the_sprout_it_names_begins_one() {
    let (home, rows) = checkout_on_tern();
    let worker = home.path().join("worker.sock");
    let begun = json!({"Ok": {"Sprouted": {"machine": "tern", "held": "7e7e7e7e"}}});
    let answers = vec![always(json!({"Err": AT_HOME})), always(begun.clone())];
    let asked = node_answering(&worker, answers);
    let named = ["--fence=strict", "-o", "json"];
    let mut refused = worker_sprout(home.path(), &rows, Some(&worker), &named);
    let ran = refused.output().expect("mycelium runs");
    assert_eq!(
        ran.status.code(),
        Some(1),
        "a lane its node refused did not end as a failure ends: {ran:?}"
    );
    assert_eq!(
        printed(&ran),
        json!({"Err": AT_HOME}),
        "its node's refusal is printed whole: {ran:?}"
    );
    assert_eq!(
        last_of(&String::from_utf8_lossy(&ran.stderr)),
        format!("mycelium: {AT_HOME}"),
        "and is the last line of its error stream: {ran:?}"
    );

    let ran = called::called(AT_HOME, &refused);
    assert!(
        ran.status.success(),
        "the sprout it names is answered: {ran:?}"
    );
    assert_eq!(
        printed(&ran),
        begun,
        "and prints the lane its node began: {ran:?}"
    );
    let asks: Vec<Value> = asked
        .lock()
        .expect("the asks kept")
        .iter()
        .map(|ask| serde_json::from_str(ask).expect("an ask is JSON"))
        .collect();
    let [first, second] = asks.as_slice() else {
        panic!("the node is asked twice, once by each call: {asks:?}");
    };
    assert_eq!(
        (&first["Sprout"]["folder"], &first["Sprout"]["words"]),
        (&Value::Null, &json!(["make", "tea"])),
        "the lane refused named no folder"
    );
    let here = std::env::current_dir().expect("this test stands in a folder");
    assert_eq!(
        (&second["Sprout"]["folder"], &second["Sprout"]["words"]),
        (&json!(here.join("DIR")), &json!(["WORDS"])),
        "and the sprout named asks a lane of its words in the folder it names, from where it \
         is run"
    );
}

// At a node's own socket a sprout the node refused ended as a failure
// only where its answer was said in words. However it is printed it
// ends so, the refusal the last line of its error stream: one a flow
// refuses is no `Err`, which a program that reads the answer may not
// know, and that line tells it why all the same.
#[test]
fn a_sprout_its_own_node_refuses_ends_as_failed_however_its_answer_is_printed() {
    let (home, rows) = checkout_on_tern();
    let failed = json!({"Err": "agents were stopped on tern"});
    let flowed = json!({"Refused": {"code": "no_machine", "why": "no machine takes it"}});
    let refusals = [
        (failed, "mycelium: agents were stopped on tern"),
        (flowed, "mycelium: no machine takes it"),
    ];
    for (n, (answer, last)) in refusals.into_iter().enumerate() {
        let own = home.path().join(format!("own-{n}.sock"));
        let _asked = node_answering(&own, vec![always(answer.clone()), always(answer.clone())]);
        let own = own.to_str().expect("a socket said in words");

        let (ran, said) = worker_sprouts(home.path(), &rows, None, &["--socket", own]);
        assert!(!ran, "said in words, {answer} ends as a failure: {said}");
        assert_eq!(last_of(&said), last, "its refusal said last: {said}");

        let named = ["--socket", own, "-o", "json"];
        let ran = worker_sprout(home.path(), &rows, None, &named)
            .output()
            .expect("mycelium runs");
        assert_eq!(
            ran.status.code(),
            Some(1),
            "printed as JSON, {answer} did not end as it ends said in words: {ran:?}"
        );
        assert_eq!(
            printed(&ran),
            answer,
            "the node's answer is printed whole: {ran:?}"
        );
        assert_eq!(
            last_of(&String::from_utf8_lossy(&ran.stderr)),
            last,
            "and its refusal is the last line of its error stream: {ran:?}"
        );
    }
}
