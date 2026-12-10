//! What a model's lend takes and counts of each family of models: a
//! messages request, a chat completion's and a responses request, each
//! naming its most tokens, ending its stream and counting its cache's
//! tokens in its own way, and each settled to what its answer says it
//! used, never under it.

use super::spending::{STREAMED, asking, cached, chunk};
use super::*;

/// A lend of `agents-` machines through `models`, asked where a chat
/// completion's request and a responses request are, whose `a-model`
/// costs $3 a million tokens asked, $0.30 a million read from its cache
/// and $15 a million answered; a cache's write, having no price of its
/// own, costs a quarter more than a token asked, $3.75 a million.
fn openai() -> Lending {
    let price = json!({"input": 3.0, "output": 15.0, "cache_read": 0.3, "most_output": 1000});
    Lending::with(&json!({
        "vms": [{"prefix": "agents-", "budget": "models", "requests_a_day": 100}],
        "budgets": {"models": {
            "upstream": "relay/agents.sock",
            "host": "models.example",
            "paths": ["/v1/responses", "/v1/chat/completions"],
            "auth_header": "authorization",
            "prices": {"a-model": price},
            "spend_watch": "proxy",
        }},
    }))
}

/// A model call asking `body` at `path`, as pi's shim hands it on.
fn asking_at(path: &str, body: &serde_json::Value) -> Lend {
    Lend {
        body: STANDARD.encode(body.to_string()),
        ..lend(path)
    }
}

/// What `body` reserves of a model whose dearest token asked is a cache
/// write's $3.75 a million and whose tokens answered cost $15 a million,
/// with `most` answered: its every byte a token at the first, rounded up.
fn reserved_for(body: &serde_json::Value, most: u64) -> u64 {
    let bytes = u64::try_from(body.to_string().len()).expect("a length");
    (bytes * 3_750_000 + most * 15_000_000).div_ceil(1_000_000)
}

/// An answer that isn't streamed, saying `body`.
fn said_whole(body: &serde_json::Value) -> Vec<Vec<u8>> {
    let body = body.to_string();
    let head = format!(
        "HTTP/1.1 200 OK\r\ncontent-type: application/json\r\ncontent-length: {}\r\n\r\n",
        body.len()
    );
    vec![format!("{head}{body}").into_bytes()]
}

/// A streamed answer saying each of `events` on a `data:` line, in a
/// chunk of its own, and then ending whole.
fn said_streamed(events: &[serde_json::Value]) -> Vec<Vec<u8>> {
    let mut pieces = said_partway(events);
    pieces.push(b"0\r\n\r\n".to_vec());
    pieces
}

/// A streamed answer saying each of `events` as [`said_streamed`] does,
/// and no end, so its relay hangs up partway.
fn said_partway(events: &[serde_json::Value]) -> Vec<Vec<u8>> {
    let mut pieces = vec![STREAMED.to_vec()];
    pieces.extend(
        events
            .iter()
            .map(|event| chunk(&format!("data: {event}\n\n"))),
    );
    pieces
}

/// The line that ends a stream of chat completions, in a chunk of its
/// own, put before the stream's end.
fn done(mut pieces: Vec<Vec<u8>>) -> Vec<Vec<u8>> {
    let end = pieces.pop().expect("the stream's end");
    pieces.push(chunk("data: [DONE]\n\n"));
    pieces.push(end);
    pieces
}

/// Carries `lend` for `agents-1`, its relay answering `pieces` and then
/// hanging up: how it ended, and what it used. It fails where the lend
/// ends before its relay is asked.
async fn carried_to_its_end(
    lending: &mut Lending,
    lend: Lend,
    pieces: Vec<Vec<u8>>,
) -> (Ended, Used) {
    let (sending, mut answers) = mpsc::channel(BACKLOG);
    let lender = lending.lender.clone();
    let mut carrying = tokio::spawn(async move {
        let mut used = Used::default();
        let ended = lent(&lender, ("agents-1", true), lend, &sending, &mut used).await;
        (ended, used)
    });
    let asked = tokio::select! {
        asked = lending.relay.asked() => asked,
        ended = &mut carrying => match ended.expect("it was carried").0 {
            Ended::Refused(refusal) => panic!("its relay is asked, and it was {refusal:?}"),
            _ => panic!("its relay is asked"),
        },
    };
    for piece in pieces {
        asked.answer.send(piece).expect("a piece of the answer");
    }
    drop(asked);
    while next(&mut answers).await.is_some() {}
    carrying.await.expect("it was carried")
}

/// What an answer saying it used 1,000 tokens asked from no cache, 200
/// written to its cache, 2,000 read from it and 50 answered costs of
/// [`cached`]'s model: 3000, 750, 600 and 750 millionths of a dollar.
const BESIDE: u64 = 5100;

#[tokio::test]
async fn an_anthropic_answer_whole_is_charged_its_caches_tokens_beside_those_asked() {
    let mut lending = cached();
    let body = json!({"model": "a-model", "max_tokens": 64,
                      "messages": [{"role": "user", "content": "hello"}]});
    let answer = json!({
        "id": "msg_1", "type": "message", "role": "assistant", "model": "a-model",
        "content": [{"type": "text", "text": "Hello."}], "stop_reason": "end_turn",
        "usage": {"input_tokens": 1000, "cache_creation_input_tokens": 200,
                  "cache_read_input_tokens": 2000, "output_tokens": 50,
                  "service_tier": "standard"},
    });
    let lend = asking(&body);
    let (ended, used) = carried_to_its_end(&mut lending, lend, said_whole(&answer)).await;
    assert!(matches!(ended, Ended::Whole), "it is answered whole");
    assert_eq!(used.charged, Some(BESIDE), "each at its own price");
    assert_eq!(lending.spent("agents-1"), BESIDE);
}

#[tokio::test]
async fn an_anthropic_stream_is_charged_its_caches_tokens_beside_those_asked() {
    let mut lending = cached();
    let body = json!({"model": "a-model", "max_tokens": 64, "stream": true,
                      "messages": [{"role": "user", "content": "hello"}]});
    let events = [
        json!({"type": "message_start", "message": {
            "id": "msg_1", "type": "message", "role": "assistant", "model": "a-model",
            "content": [], "stop_reason": null,
            "usage": {"input_tokens": 1000, "cache_creation_input_tokens": 200,
                      "cache_read_input_tokens": 2000, "output_tokens": 1,
                      "service_tier": "standard"}}}),
        json!({"type": "content_block_start", "index": 0,
               "content_block": {"type": "text", "text": ""}}),
        json!({"type": "content_block_delta", "index": 0,
               "delta": {"type": "text_delta", "text": "Hello."}}),
        json!({"type": "content_block_stop", "index": 0}),
        // Its last count says again what was asked, as the first did.
        json!({"type": "message_delta", "delta": {"stop_reason": "end_turn"},
               "usage": {"input_tokens": 1000, "cache_creation_input_tokens": 200,
                         "cache_read_input_tokens": 2000, "output_tokens": 50}}),
        json!({"type": "message_stop"}),
    ];
    let lend = asking(&body);
    let (ended, used) = carried_to_its_end(&mut lending, lend, said_streamed(&events)).await;
    assert!(matches!(ended, Ended::Whole), "it is answered whole");
    assert_eq!(used.charged, Some(BESIDE), "each at its own price, once");
    assert_eq!(lending.spent("agents-1"), BESIDE);
}

/// A piece of a chat completion's stream saying `text`, its `usage` null
/// where the request asked for usage at the stream's end.
fn completion_piece(text: &str, asked_usage: bool) -> serde_json::Value {
    let mut piece = json!({
        "id": "chatcmpl-1", "object": "chat.completion.chunk", "model": "a-model",
        "choices": [{"index": 0, "delta": {"content": text}, "finish_reason": null}],
    });
    if asked_usage {
        piece["usage"] = serde_json::Value::Null;
    }
    piece
}

/// What an answer saying it used 1,000 tokens asked and 50 answered,
/// and nothing of a cache, costs of [`openai`]'s model: 3000 and 750
/// millionths of a dollar.
const UNTOLD: u64 = 3750;

#[tokio::test]
async fn a_chat_completions_stream_asked_for_no_usage_is_charged_its_reservation() {
    let mut lending = openai();
    let body = json!({"model": "a-model", "max_tokens": 64, "stream": true,
                      "messages": [{"role": "user", "content": "hello"}]});
    let mut last = completion_piece("", false);
    last["choices"][0]["finish_reason"] = json!("stop");
    let events = [completion_piece("Hello.", false), last];
    let lend = asking_at("/v1/chat/completions", &body);
    let answer = done(said_streamed(&events));
    let (ended, used) = carried_to_its_end(&mut lending, lend, answer).await;
    assert!(matches!(ended, Ended::Whole), "it is answered whole");
    let reserved = reserved_for(&body, 64);
    assert_eq!(
        used.charged,
        Some(reserved),
        "it never said what it used, so all that was held for it"
    );
    assert_eq!(lending.spent("agents-1"), reserved);
}

#[tokio::test]
async fn a_chat_completions_stream_asked_for_usage_is_settled_to_what_it_says_it_used() {
    let mut lending = openai();
    let body = json!({"model": "a-model", "max_tokens": 64, "stream": true,
                      "stream_options": {"include_usage": true},
                      "messages": [{"role": "user", "content": "hello"}]});
    let mut last = completion_piece("", true);
    last["choices"][0]["finish_reason"] = json!("stop");
    let events = [
        completion_piece("Hello.", true),
        last,
        json!({"id": "chatcmpl-1", "object": "chat.completion.chunk", "model": "a-model",
               "choices": [],
               "usage": {"prompt_tokens": 1000, "completion_tokens": 50,
                         "total_tokens": 1050}}),
    ];
    let lend = asking_at("/v1/chat/completions", &body);
    let answer = done(said_streamed(&events));
    let (ended, used) = carried_to_its_end(&mut lending, lend, answer).await;
    assert!(matches!(ended, Ended::Whole), "it is answered whole");
    assert_eq!(
        used.charged,
        Some(UNTOLD),
        "its prompt's tokens as those asked, its completion's as those answered"
    );
    assert_eq!(lending.spent("agents-1"), UNTOLD);
}

#[tokio::test]
async fn a_chat_completion_whole_is_settled_to_what_it_says_it_used() {
    let mut lending = openai();
    let body = json!({"model": "a-model", "max_tokens": 64,
                      "messages": [{"role": "user", "content": "hello"}]});
    let answer = json!({
        "id": "chatcmpl-1", "object": "chat.completion", "model": "a-model",
        "choices": [{"index": 0, "finish_reason": "stop",
                     "message": {"role": "assistant", "content": "Hello."}}],
        "usage": {"prompt_tokens": 1000, "completion_tokens": 50, "total_tokens": 1050},
    });
    let lend = asking_at("/v1/chat/completions", &body);
    let (ended, used) = carried_to_its_end(&mut lending, lend, said_whole(&answer)).await;
    assert!(matches!(ended, Ended::Whole), "it is answered whole");
    assert_eq!(used.charged, Some(UNTOLD));
    assert_eq!(lending.spent("agents-1"), UNTOLD);
}

#[tokio::test]
async fn a_model_with_no_price_is_refused_however_its_request_names_its_most_tokens() {
    let mut lending = openai();
    for (path, most) in [
        ("/v1/chat/completions", "max_tokens"),
        ("/v1/chat/completions", "max_completion_tokens"),
        ("/v1/responses", "max_output_tokens"),
    ] {
        let mut body = json!({"model": "another"});
        body[most] = json!(64);
        let mut answers = answer(&lending.lender, "agents-1", asking_at(path, &body));
        let (status, why) = refusal_and_why(&mut answers).await;
        assert_eq!(
            (status, why.as_str()),
            (403, "the model another has no price in this machine's lend"),
            "{body}"
        );
    }
    assert!(!lending.relay.was_asked(), "none was carried");
    assert_eq!(lending.spent("agents-1"), 0, "and none spent any");
}

#[tokio::test]
async fn a_request_naming_its_most_tokens_twice_alike_is_held_to_that() {
    let mut lending = openai();
    let body = json!({"model": "a-model", "max_tokens": 64, "max_completion_tokens": 64,
                      "max_output_tokens": null});
    let lend = asking_at("/v1/chat/completions", &body);
    let (ended, used) = carried_to_its_end(&mut lending, lend, said_whole(&json!({}))).await;
    assert!(matches!(ended, Ended::Whole), "{body}");
    assert_eq!(used.charged, Some(reserved_for(&body, 64)));
}
