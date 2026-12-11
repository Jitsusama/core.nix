use serde_json::json;

use super::{call, said};
use crate::Refused;

#[test]
fn a_channels_newest_message_is_asked_of_the_gateways_channel_reader_as_slacks_json() {
    assert_eq!(
        call(
            "conversations.history",
            &[("channel", "C2"), ("limit", "1")]
        ),
        Some(json!({
            "name": "slack_read_channel",
            "arguments": {"channel_id": "C2", "limit": 1, "format": "json"},
        })),
    );
}

#[test]
fn a_threads_newest_reply_is_asked_of_the_gateways_thread_reader_by_its_stamp() {
    assert_eq!(
        call(
            "conversations.replies",
            &[
                ("channel", "C2"),
                ("ts", "1796490000.000100"),
                ("limit", "1")
            ],
        ),
        Some(json!({
            "name": "slack_read_thread",
            "arguments": {
                "channel_id": "C2",
                "message_ts": "1796490000.000100",
                "limit": 1,
                "format": "json",
            },
        })),
        "the stamp goes as text, as Slack keeps it, never as a number that loses its digits"
    );
}

#[test]
fn what_sort_a_conversation_is_is_asked_of_the_gateways_own_reader_of_it() {
    assert_eq!(
        call("conversations.info", &[("channel", "C6")]),
        Some(json!({
            "name": "slack_read_conversation_info",
            "arguments": {"channel_id": "C6"},
        })),
    );
}

#[test]
fn nothing_but_the_three_reads_is_ever_asked_of_the_gateway() {
    for (method, query) in [
        ("search.messages", &[("query", "in:@ada")][..]),
        ("users.info", &[("user", "U7")][..]),
        (
            "chat.postMessage",
            &[("channel", "C2"), ("text", "hello")][..],
        ),
        ("client.counts", &[][..]),
    ] {
        assert_eq!(
            call(method, query),
            None,
            "{method} is asked of nobody here"
        );
    }
}

#[test]
fn a_field_the_mapping_does_not_name_or_a_limit_that_is_no_number_is_never_sent() {
    assert_eq!(
        call(
            "conversations.history",
            &[("channel", "C2"), ("limit", "1"), ("oldest", "0")],
        ),
        None,
        "a field the gateway's tool might read otherwise is left unsent, so the call goes \
         unasked"
    );
    assert_eq!(
        call(
            "conversations.history",
            &[("channel", "C2"), ("limit", "one")]
        ),
        None
    );
}

/// The gateway's answer to the call carrying `text`, marked an error or
/// not.
fn answer(text: &str, error: bool) -> String {
    json!({
        "jsonrpc": "2.0",
        "id": 1,
        "result": {"content": [{"type": "text", "text": text}], "isError": error},
    })
    .to_string()
}

#[test]
fn slacks_own_answer_is_read_from_the_text_the_gateway_answers_with() {
    let slack = r#"{"ok": true, "messages": [{"ts": "1796490000.000100"}]}"#;
    assert_eq!(
        said(&answer(slack, false)).ok(),
        Some(json!({"ok": true, "messages": [{"ts": "1796490000.000100"}]})),
    );
}

#[test]
fn an_answer_sent_as_server_sent_events_is_read_the_same() {
    let slack = r#"{"ok": true, "messages": []}"#;
    let events = format!("event: message\ndata: {}\n\n", answer(slack, false));
    assert_eq!(
        said(&events).ok(),
        Some(json!({"ok": true, "messages": []}))
    );
}

#[test]
fn slacks_refusal_the_gateway_marks_an_error_is_slacks_answer_all_the_same() {
    let slack = r#"{"ok": false, "error": "missing_scope", "needed": "channels:read"}"#;
    assert_eq!(
        said(&answer(slack, true)).ok(),
        Some(json!({"ok": false, "error": "missing_scope", "needed": "channels:read"})),
        "the rules that read Slack's refusals read this one as they read any"
    );
}

#[test]
fn a_gateway_that_answers_no_answer_of_slacks_is_slack_out_of_reach() {
    let not_slacks = [
        answer("the gateway could not reach Slack", true),
        answer(r#"{"messages": []}"#, false),
        answer(r#"[{"ok": true}]"#, false),
        json!({"jsonrpc": "2.0", "id": 1, "error": {"code": -32602, "message": "no"}}).to_string(),
        json!({"jsonrpc": "2.0", "id": 2, "result": {"content": []}}).to_string(),
        "<html>busy</html>".to_owned(),
        String::new(),
    ];
    for body in not_slacks {
        assert!(
            matches!(said(&body), Err(Refused::Unreachable(_))),
            "{body} holds no answer of Slack's to the call"
        );
    }
}

#[test]
fn no_word_the_gateway_says_is_kept_in_why_it_was_out_of_reach() {
    let Err(Refused::Unreachable(why)) = said(&answer("marmalade quokka", true)) else {
        panic!("a text that is no answer of Slack's is Slack out of reach");
    };
    assert!(
        !why.contains("marmalade") && !why.contains("quokka"),
        "what the gateway carries may be a message's, so none of it is said: {why}"
    );
}
