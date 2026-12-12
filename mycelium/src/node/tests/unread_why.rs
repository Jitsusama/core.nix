//! The tests of why a recall leaves a session unread: the answer
//! says it beside `unread`, as `unread_why`, in one of a few fixed
//! lines for each session, so its asker tells a session on another
//! machine from one a reader failed at, and a search that was not
//! made from one that found nothing.

use super::recalled::{line, socket_in};
use super::recalled::{reader_doing, reader_saying, recalls, seeks, skiff, skiff_keeping};
use super::*;

/// The most characters a reason holds.
const LONGEST: usize = 96;

/// Why each session `answered` leaves unread is so, in the order it
/// names them: held to naming those sessions and no other, each
/// with one printable line of [`LONGEST`] characters at most.
fn whys(answered: &Value) -> Vec<(String, String)> {
    let unread: Vec<&str> = (answered["unread"].as_array())
        .expect("an answer names its unread")
        .iter()
        .filter_map(Value::as_str)
        .collect();
    let why = (answered["unread_why"].as_object())
        .unwrap_or_else(|| panic!("an answer says why its unread are: {answered}"));
    let mut named: Vec<&str> = why.keys().map(String::as_str).collect();
    let mut sought = unread.clone();
    named.sort_unstable();
    sought.sort_unstable();
    assert_eq!(
        named, sought,
        "a reason for each session unread and for no other: {answered}"
    );
    unread
        .into_iter()
        .map(|id| {
            let reason = why[id].as_str().expect("a reason is a line");
            let printable = !reason.chars().any(char::is_control);
            assert!(
                !reason.is_empty() && printable && reason.chars().count() <= LONGEST,
                "a reason is one printable line of {LONGEST} characters at most: {reason:?}"
            );
            (id.to_owned(), reason.to_owned())
        })
        .collect()
}

/// `whys` as the pairs a test names: a session and its reason.
fn told(pairs: &[(&str, &str)]) -> Vec<(String, String)> {
    (pairs.iter())
        .map(|(id, reason)| ((*id).to_owned(), (*reason).to_owned()))
        .collect()
}

// A portal that searched sessions on a room was answered `unread`
// and nothing more, so a session on another machine, one a reader
// failed at and one its reader never heard of read alike, and as a
// search that found nothing (the keeper's row of 9 December 2026).
#[tokio::test]
async fn a_session_unread_says_whether_it_is_elsewhere_left_out_or_out_of_shape() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let nobody = json!({"entry": "e1", "nth": 1, "who": "nobody", "text": "tide"});
    // The reader would answer tern's too, were it asked of it.
    let said = json!({"recalled": [
        {"id": "s-far", "lines": [line(1, "a far tide")], "older": 0},
        {"id": "s-a", "lines": [line(2, "a near tide")], "older": 0},
        {"id": "s-shape", "lines": [nobody], "older": 0},
    ], "unread": []});
    reader_saying(dir.path(), &said.to_string());
    let store = Memory::default();
    let (mut client, _node) = skiff_keeping(dir.path(), &store).await;
    let at = jiff::Timestamp::now().to_string();
    let far = json!({"session": "s-far", "addresses": ["FARAWY"], "groups": [],
                     "busy": true, "state": "working", "at": at});
    store
        .put_presence("s-far", "tern", &far)
        .expect("tern's session is kept");
    listed(socket_in(dir.path()), "s-far").await;

    let sessions = json!([
        seeks("s-far"),
        seeks("s-a"),
        seeks("s-left"),
        seeks("s-shape")
    ]);
    let answered = recalls(&mut client, sessions).await;
    assert_eq!(
        answered["recalled"],
        json!([{"id": "s-a", "lines": [line(2, "a near tide")], "older": 0}]),
        "the one session read: {answered}"
    );
    assert_eq!(
        whys(&answered),
        told(&[
            ("s-far", "not on this machine"),
            ("s-left", "left out by its reader"),
            ("s-shape", "its answer was out of shape"),
        ]),
        "and each other says why it is unread: {answered}"
    );
}

#[tokio::test]
async fn a_recall_that_reads_each_session_says_no_reason_and_names_the_field() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let said = json!({"recalled": [{"id": "s-a", "lines": [], "older": 0}], "unread": []});
    reader_saying(dir.path(), &said.to_string());
    let (mut client, _node) = skiff(dir.path()).await;

    let answered = recalls(&mut client, json!([seeks("s-a")])).await;
    assert_eq!(
        (&answered["unread"], &answered["unread_why"]),
        (&json!([]), &json!({})),
        "none unread and so no reason, the field there all the same: {answered}"
    );
}

#[tokio::test]
async fn a_machine_given_no_reader_says_so_of_each_session() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (mut client, _node) = skiff(dir.path()).await;

    let answered = recalls(&mut client, json!([seeks("s-a"), seeks("s-b")])).await;
    assert_eq!(
        whys(&answered),
        told(&[("s-a", "no reader here"), ("s-b", "no reader here")]),
        "{answered}"
    );
}

#[tokio::test]
async fn a_reader_that_fails_is_told_from_one_that_was_not_in_time() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    reader_doing(dir.path(), "cat > /dev/null; exit 3");
    let (mut client, _node) = skiff(dir.path()).await;
    let answered = recalls(&mut client, json!([seeks("s-a")])).await;
    assert_eq!(
        whys(&answered),
        told(&[("s-a", "its reader answered nothing")]),
        "one that ended badly: {answered}"
    );

    let dir = tempfile::tempdir().expect("a temporary folder");
    reader_doing(dir.path(), "cat > /dev/null; sleep 600");
    let (mut client, _node) = skiff(dir.path()).await;
    let ask = json!({"id": 2, "ask": "recall", "sessions": [seeks("s-a"), seeks("s-b")],
                     "within": 300});
    client.ask(ask).await;
    let answered = client.next().await;
    assert_eq!(
        whys(&answered),
        told(&[("s-a", "not in time"), ("s-b", "not in time")]),
        "one still reading as its ask's wait ended: {answered}"
    );
}

#[tokio::test]
async fn a_session_past_a_mebibyte_of_text_says_so() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    // Each line 400 characters of three bytes: 24,000 bytes a session,
    // so 43 sessions fit whole under 1,048,576 and 13 lines of the 44th.
    let text = "\u{20ac}".repeat(400);
    let lines: Vec<Value> = (0..20).map(|nth| line(nth, &text)).collect();
    let ids: Vec<String> = (10..57).map(|nth| format!("s-{nth}")).collect();
    // The last is out of shape, which is why it is unread whatever
    // room was left: asking of fewer sessions would mend nothing of
    // it, as it would of the two before it.
    let recalled: Vec<Value> = (ids.iter().enumerate())
        .map(|(nth, id)| {
            let who = if nth == 46 { "nobody" } else { "person" };
            let lines: Vec<Value> = (lines.iter().cloned())
                .map(|mut line| {
                    line["who"] = json!(who);
                    line
                })
                .collect();
            json!({"id": id, "lines": lines, "older": 0})
        })
        .collect();
    reader_saying(
        dir.path(),
        &json!({"recalled": recalled, "unread": []}).to_string(),
    );
    let (mut client, _node) = skiff(dir.path()).await;

    let sessions: Vec<Value> = ids.iter().map(|id| seeks(id)).collect();
    let answered = recalls(&mut client, json!(sessions)).await;
    assert_eq!(
        whys(&answered),
        told(&[
            ("s-54", "past a mebibyte of text"),
            ("s-55", "past a mebibyte of text"),
            ("s-56", "its answer was out of shape"),
        ]),
        "each session after the one cut, but one its reader answered out of shape: {answered}"
    );
}
