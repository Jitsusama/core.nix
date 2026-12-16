//! A client's `Send` as it is read and written on the socket where
//! it names no program: in the bytes every client and node out
//! writes and reads, answered alike whatever key the node doesn't
//! read lies beside the ones it does, and refused in the words it
//! was where it can't be read.

use super::told_lost::started;
use super::*;
use crate::group::Group;
use crate::wire::{Draft, Request, Response};

/// A line as OAR001 to TERN01 that says nothing a send may leave
/// out.
fn bare() -> Draft {
    Draft {
        from: "OAR001".to_owned(),
        groups: vec![Group::said("@TERN01").expect("a group")],
        intent: None,
        text: "are you there?".to_owned(),
        re: None,
        realm: None,
        proposes: false,
    }
}

// A node and the commands that ask it are not built together: one
// machine's command asks an older node, and a newer node is asked
// by a harness built before it. So what a send is written as is
// held byte for byte, and read back as the same send.
#[test]
fn a_send_that_names_no_program_is_written_and_read_as_it_was() {
    let whole = Draft {
        intent: Some(Intent::Question),
        re: Some("1-TERN01-1-a".to_owned()),
        realm: Some("work".to_owned()),
        proposes: true,
        ..bare()
    };
    for (draft, bytes) in [
        (
            bare(),
            r#"{"Send":{"from":"OAR001","groups":["peer.tern01"],"text":"are you there?"}}"#,
        ),
        (
            whole,
            concat!(
                r#"{"Send":{"from":"OAR001","groups":["peer.tern01"],"intent":"question","#,
                r#""text":"are you there?","re":"1-TERN01-1-a","realm":"work","proposes":true}}"#
            ),
        ),
    ] {
        let send = Request::Send(draft.into());
        let written = serde_json::to_string(&send).expect("a send is written");
        assert_eq!(written, bytes, "what it is written as");
        let read: Request = serde_json::from_str(bytes).expect("a send is read");
        assert_eq!(read, send, "what {bytes} is read as");
    }
}

// A client newer than its node says keys that node has no word for,
// and its line is no worse for them: the node reads what it knows
// and keeps nothing of the rest.
#[tokio::test]
async fn a_send_with_a_key_the_node_doesnt_read_is_answered_as_one_without_it() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let skiff = started(dir.path(), &store);
    let said = json!({"Send": {"from": "OAR001", "groups": ["peer.tern01"],
                               "text": "are you there?", "colour": "red"}});
    let asked: Request = serde_json::from_value(said).expect("the node reads it");
    assert_eq!(
        asked,
        Request::Send(bare().into()),
        "as one without the key"
    );

    let answered = skiff.answer(asked);

    let Ok(Response::Sent(sent)) = &answered else {
        panic!("the line is sent: {answered:?}");
    };
    assert_eq!(sent.from, "OAR001", "under the name it was said as");
    assert_eq!(sent.rest.get("colour"), None, "the key isn't handed on");
    let body = store.message(&sent.id).expect("the line is in the store");
    assert_eq!(body.get("colour"), None, "nor kept: {body}");
}

// A send that can't be read is no send, and whoever wrote it reads
// why: a key said twice, one left out, one of the wrong kind. Where
// in the line the reading stopped is no part of that, so the words
// before it are what is held.
#[test]
fn a_send_that_cant_be_read_is_refused_in_the_words_it_was() {
    for (send, why) in [
        (
            r#"{"Send":{"from":"OAR001","groups":["peer.tern01"],"text":"a","text":"b"}}"#,
            "duplicate field `text`",
        ),
        (
            r#"{"Send":{"from":"OAR001","groups":["peer.tern01"]}}"#,
            "missing field `text`",
        ),
        (
            r#"{"Send":{"from":"OAR001","groups":7,"text":"a"}}"#,
            "invalid type: integer `7`, expected a sequence",
        ),
    ] {
        let refused = serde_json::from_str::<Request>(send).expect_err("it is no send");
        let said = refused.to_string();
        assert_eq!(said.split(" at line ").next(), Some(why), "{send}: {said}");
    }
}
