//! A line a worker's session says, kept as one whose sender the
//! node proved. A session here says a line on the connection that
//! holds its presence, or from a process in its hold, and the node
//! writes the line again before it is kept: so the key that says
//! its sender was proved is the node's own word, written where the
//! connection or the kernel says which one session asks, and never
//! what the line said of itself.

use super::*;

/// The key a node writes into a line whose sender it proved.
const KEY: &str = "from_proved";

// The connection that holds a session's presence is that session's
// own program, so a line said on it is the session's.
#[tokio::test]
async fn a_line_said_on_the_connection_that_holds_a_presence_is_kept_as_proved() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let machine = worker_machine(dir.path(), None);
    let holdings = Holdings::default();
    let session = present(&machine, &holdings, "01c3").await;

    let (id, saying) = line("7WRKR3", "fyi");
    let message = saying["SendOwn"]["message"].clone();
    let (_session, sent) = asked(session, json!({"Send": {"message": message}})).await;
    assert_eq!(
        (&sent["Ok"]["Sent"]["id"], &sent["Ok"]["Sent"][KEY]),
        (&json!(id), &json!(true)),
        "as its watchers hear it: {sent}"
    );
    let kept = machine.store.message(&id).expect("the line is kept");
    assert_eq!(kept[KEY], json!(true), "as it is kept: {kept}");
}

// The hold a process runs in is the kernel's word, and one session
// present in that hold is the only one the process can be. Once a
// second presents there, as a session's helper does beside it,
// which of them asks is only what the line names: it is kept all
// the same, as nobody's proved, whatever it says of itself.
#[tokio::test]
async fn a_line_from_a_hold_is_kept_as_proved_only_while_one_session_presents_in_it() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let machine = worker_machine(dir.path(), None);
    let holdings = Holdings::default();
    let _session = present(&machine, &holdings, "01c3").await;

    let (id, saying) = line("7WRKR3", "fyi");
    let (_, sent) = asked(client_with(&machine, &holdings), saying).await;
    assert_eq!(
        (&sent["Ok"]["Sent"]["id"], &sent["Ok"]["Sent"][KEY]),
        (&json!(id), &json!(true)),
        "the one session of its hold says it: {sent}"
    );
    let kept = machine.store.message(&id).expect("the line is kept");
    assert_eq!(kept[KEY], json!(true), "as it is kept: {kept}");

    let helper = json!({"Presence": {"presence": presence("01c4", "7WRKR4")}});
    let (_helper, answer) = asked(client_with(&machine, &holdings), helper).await;
    assert_eq!(answer, json!({"Ok": "Present"}), "a second is present");
    let (second, mut saying) = line("7WRKR3", "question");
    saying["SendOwn"]["message"][KEY] = json!(true);
    let (_, sent) = asked(client_with(&machine, &holdings), saying).await;
    assert_eq!(
        (&sent["Ok"]["Sent"]["id"], sent["Ok"]["Sent"].get(KEY)),
        (&json!(second), None),
        "one of two sessions in the hold says it: {sent}"
    );
    let kept = machine.store.message(&second).expect("it is kept too");
    assert_eq!(kept.get(KEY), None, "without the key: {kept}");
}
