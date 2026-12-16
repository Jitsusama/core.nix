//! What a model's lend takes and counts of each family of models: a
//! messages request, a chat completion's and a responses request, each
//! naming its most tokens, ending its stream and counting its cache's
//! tokens in its own way, and each settled to what its answer says it
//! used, never under it.

use super::spending::{STREAMED, asking, cached, chunk};
use super::*;

mod as_written;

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

/// Each way a request names the most tokens it may be answered with,
/// and where one naming it so is asked.
const MOSTS: [(&str, &str); 3] = [
    ("/v1/chat/completions", "max_tokens"),
    ("/v1/chat/completions", "max_completion_tokens"),
    ("/v1/responses", "max_output_tokens"),
];

#[tokio::test]
async fn a_request_names_its_most_tokens_by_any_one_of_three_names() {
    for (path, most) in MOSTS {
        let mut lending = openai();
        let mut body = json!({"model": "a-model"});
        body[most] = json!(64);
        // An answer saying nothing of what it used is charged all that
        // was held for it, which shows what was.
        let lend = asking_at(path, &body);
        let (ended, used) = carried_to_its_end(&mut lending, lend, said_whole(&json!({}))).await;
        assert!(matches!(ended, Ended::Whole), "{body}");
        assert_eq!(used.charged, Some(reserved_for(&body, 64)), "{body}");
    }
}

#[tokio::test]
async fn a_request_naming_two_mosts_that_differ_is_refused() {
    let mut lending = openai();
    for (body, why) in [
        (
            json!({"model": "a-model", "max_tokens": 64, "max_output_tokens": 65}),
            "a model's request names max_tokens 64 and max_output_tokens 65, which differ",
        ),
        (
            json!({"model": "a-model", "max_completion_tokens": 1, "max_tokens": 64}),
            "a model's request names max_tokens 64 and max_completion_tokens 1, which differ",
        ),
        (
            json!({"model": "a-model", "max_tokens": 64, "max_completion_tokens": 64,
                   "max_output_tokens": 1000}),
            "a model's request names max_tokens 64 and max_output_tokens 1000, which differ",
        ),
    ] {
        let lend = asking_at("/v1/chat/completions", &body);
        let mut answers = answer(&lending.lender, "agents-1", lend);
        let (status, said) = refusal_and_why(&mut answers).await;
        assert_eq!((status, said.as_str()), (400, why), "{body}");
    }
    assert!(!lending.relay.was_asked(), "none was carried");
}

#[tokio::test]
async fn a_request_is_held_to_its_models_most_however_it_names_its_own() {
    let mut lending = openai();
    for (path, most) in MOSTS {
        let mut body = json!({"model": "a-model"});
        body[most] = json!(1001);
        let mut answers = answer(&lending.lender, "agents-1", asking_at(path, &body));
        let (status, why) = refusal_and_why(&mut answers).await;
        assert_eq!(
            (status, why.as_str()),
            (
                400,
                "a request of a-model may ask at most 1000 tokens, not 1001"
            ),
            "{body}"
        );
    }
    let body = json!({"model": "a-model", "input": []});
    let lend = asking_at("/v1/responses", &body);
    let mut answers = answer(&lending.lender, "agents-1", lend);
    let (status, why) = refusal_and_why(&mut answers).await;
    assert_eq!(
        (status, why.as_str()),
        (
            400,
            "a model's request names no max_tokens, max_completion_tokens or \
             max_output_tokens"
        ),
        "one naming none"
    );
    assert!(!lending.relay.was_asked(), "none was carried");
}

#[tokio::test]
async fn a_request_naming_a_service_tier_the_lend_has_no_price_for_is_refused() {
    let mut lending = openai();
    for (tier, named) in [
        (json!("priority"), "\"priority\""),
        (json!("scale"), "\"scale\""),
        (json!("Default"), "\"Default\""),
        (json!(2), "2"),
    ] {
        let body = json!({"model": "a-model", "max_output_tokens": 64, "service_tier": tier});
        let lend = asking_at("/v1/responses", &body);
        let mut answers = answer(&lending.lender, "agents-1", lend);
        let (status, why) = refusal_and_why(&mut answers).await;
        let refused = format!(
            "a model's request names the service tier {named}, which this machine's lend has \
             no price for"
        );
        assert_eq!((status, why), (400, refused), "{body}");
    }
    assert!(!lending.relay.was_asked(), "none was carried");
    // The tiers that cost no more than the lend's prices are carried,
    // among them the one a messages request names to stay at them.
    for tier in [
        json!("auto"),
        json!("default"),
        json!("flex"),
        json!("standard_only"),
        serde_json::Value::Null,
    ] {
        let body = json!({"model": "a-model", "max_output_tokens": 64, "service_tier": tier});
        let lend = asking_at("/v1/responses", &body);
        let _answers = answer(&lending.lender, "agents-1", lend);
        assert_eq!(
            lending.relay.asked().await.body,
            body.to_string().into_bytes()
        );
    }
}

#[tokio::test]
async fn a_request_asking_more_answers_than_one_is_refused() {
    let mut lending = openai();
    for n in [0, 2, 128] {
        let body = json!({"model": "a-model", "max_completion_tokens": 64, "n": n});
        let lend = asking_at("/v1/chat/completions", &body);
        let mut answers = answer(&lending.lender, "agents-1", lend);
        let (status, why) = refusal_and_why(&mut answers).await;
        let refused = format!("a model's request may ask one answer, not {n}");
        assert_eq!((status, why), (400, refused), "{body}");
    }
    assert!(!lending.relay.was_asked(), "none was carried");
    let body = json!({"model": "a-model", "max_completion_tokens": 64, "n": 1});
    let lend = asking_at("/v1/chat/completions", &body);
    let _answers = answer(&lending.lender, "agents-1", lend);
    lending.relay.asked().await;
}

#[tokio::test]
async fn a_request_asking_with_what_its_upstream_keeps_is_refused() {
    let mut lending = openai();
    // Each has its upstream ask with what it keeps, an earlier answer's
    // whole conversation or a prompt stored there, up to the model's
    // window and none of it in the body's bytes a reservation counts.
    for (name, kept) in [
        ("previous_response_id", json!("resp_1")),
        ("conversation", json!("conv_1")),
        ("conversation", json!({"id": "conv_1"})),
        ("prompt", json!({"id": "pmpt_1", "version": "2"})),
    ] {
        let mut body = json!({"model": "a-model", "max_output_tokens": 64, "input": "Hi."});
        body[name] = kept;
        let lend = asking_at("/v1/responses", &body);
        let mut answers = answer(&lending.lender, "agents-1", lend);
        let (status, why) = refusal_and_why(&mut answers).await;
        let refused = format!(
            "a model's request names {name}, asking with what its upstream keeps, which \
             its body can't bound"
        );
        assert_eq!((status, why), (400, refused), "{body}");
    }
    assert!(!lending.relay.was_asked(), "none was carried");
    assert_eq!(lending.spent("agents-1"), 0, "and none spent any");
    // One naming none of them, and a prompt its own body spells, asks
    // with its body alone.
    let body = json!({"model": "a-model", "max_output_tokens": 64, "prompt": "Hi.",
                      "previous_response_id": null, "conversation": null});
    let lend = asking_at("/v1/responses", &body);
    let _answers = answer(&lending.lender, "agents-1", lend);
    lending.relay.asked().await;
}

/// What a responses request's answer says it used: 1,000 tokens asked,
/// 600 of them read from its cache, and 50 answered, 30 of them in
/// reasoning.
fn responses_usage() -> serde_json::Value {
    json!({"input_tokens": 1000, "input_tokens_details": {"cached_tokens": 600},
           "output_tokens": 50, "output_tokens_details": {"reasoning_tokens": 30},
           "total_tokens": 1050})
}

/// What an answer saying it used 1,000 tokens asked, 600 of them read
/// from its cache, and 50 answered costs of [`openai`]'s model: 400 at
/// $3 a million, 600 at $0.30 a million and 50 at $15 a million, which
/// its reasoning's 30 are among.
const WITHIN: u64 = 2130;

/// A responses request, streamed, with at most 64 tokens answered.
fn responses_asked() -> serde_json::Value {
    json!({"model": "a-model", "max_output_tokens": 64, "stream": true, "store": false,
           "input": [{"role": "user", "content": "hello"}]})
}

/// An event of a responses stream, of `kind`, its response standing as
/// `status` and saying it used `usage`.
fn responses_event(kind: &str, status: &str, usage: &serde_json::Value) -> serde_json::Value {
    json!({"type": kind, "response": {
        "id": "resp_1", "object": "response", "status": status, "model": "a-model",
        "service_tier": "default", "output": [], "usage": usage}})
}

/// A responses stream as it begins: made, and its text coming, which
/// says a usage of its own that is never read for one.
fn responses_begun() -> Vec<serde_json::Value> {
    vec![
        responses_event("response.created", "in_progress", &serde_json::Value::Null),
        responses_event(
            "response.in_progress",
            "in_progress",
            &serde_json::Value::Null,
        ),
        json!({"type": "response.output_text.delta", "output_index": 0,
               "delta": "\"usage\":{\"output_tokens\":9999}"}),
    ]
}

#[tokio::test]
async fn a_responses_stream_is_settled_to_what_it_says_it_used_as_it_ends() {
    for (kind, status) in [
        ("response.completed", "completed"),
        ("response.incomplete", "incomplete"),
    ] {
        let mut lending = openai();
        let mut events = responses_begun();
        events.push(responses_event(kind, status, &responses_usage()));
        let lend = asking_at("/v1/responses", &responses_asked());
        // No `[DONE]` ends it: its last event says it is done.
        let (ended, used) = carried_to_its_end(&mut lending, lend, said_streamed(&events)).await;
        assert!(matches!(ended, Ended::Whole), "{kind}");
        assert_eq!(
            used.charged,
            Some(WITHIN),
            "{kind}: its cache's tokens taken from those asked, its reasoning's never added"
        );
        assert_eq!(lending.spent("agents-1"), WITHIN, "{kind}");
    }
}

#[tokio::test]
async fn a_responses_stream_that_fails_or_says_no_end_is_charged_its_reservation() {
    let reserved = reserved_for(&responses_asked(), 64);
    let mut failed = responses_begun();
    // Even one that says what it used: a failed answer isn't a done one.
    failed.push(responses_event(
        "response.failed",
        "failed",
        &responses_usage(),
    ));
    let mut unsaid = responses_begun();
    unsaid.push(
        json!({"type": "response.output_text.done", "output_index": 0,
                       "text": "Hello."}),
    );
    for (events, how) in [(failed, "failed"), (unsaid, "said no end")] {
        let mut lending = openai();
        let lend = asking_at("/v1/responses", &responses_asked());
        let (ended, used) = carried_to_its_end(&mut lending, lend, said_streamed(&events)).await;
        assert!(matches!(ended, Ended::Whole), "{how}");
        assert_eq!(used.charged, Some(reserved), "{how}");
        assert_eq!(lending.spent("agents-1"), reserved, "{how}");
    }
}

#[tokio::test]
async fn a_responses_stream_cut_before_it_says_what_it_used_is_charged_its_reservation() {
    let mut lending = openai();
    let lend = asking_at("/v1/responses", &responses_asked());
    // Its relay hangs up after `response.in_progress`: a responses
    // stream says what it used on its last event alone.
    let answer = said_partway(&responses_begun());
    let (ended, used) = carried_to_its_end(&mut lending, lend, answer).await;
    assert!(
        matches!(ended, Ended::Refused(Refusal { status: 502, .. })),
        "it is cut short"
    );
    let reserved = reserved_for(&responses_asked(), 64);
    assert_eq!(used.charged, Some(reserved));
    assert_eq!(lending.spent("agents-1"), reserved);
}

#[tokio::test]
async fn a_responses_streams_last_event_is_read_however_much_of_its_answer_it_holds() {
    let mut lending = openai();
    let mut events = responses_begun();
    let mut last = responses_event("response.completed", "completed", &responses_usage());
    // Its last event says its whole answer again, and the tools it was
    // asked with: here 300 KiB of them.
    last["response"]["output"] = json!([{"type": "message", "role": "assistant",
        "content": [{"type": "output_text", "text": "x".repeat(300 * 1024)}]}]);
    events.push(last);
    let lend = asking_at("/v1/responses", &responses_asked());
    let (ended, used) = carried_to_its_end(&mut lending, lend, said_streamed(&events)).await;
    assert!(matches!(ended, Ended::Whole), "it is answered whole");
    assert_eq!(used.charged, Some(WITHIN));
}

#[tokio::test]
async fn an_answer_whole_is_charged_its_caches_tokens_within_those_asked_apart() {
    let mut answer = responses_event("", "completed", &responses_usage())["response"].take();
    answer["output"] = json!([{"type": "message", "role": "assistant",
        "content": [{"type": "output_text", "text": "Hello."}]}]);
    let mut asked = responses_asked();
    asked["stream"] = json!(false);
    for (path, body, answer) in [
        ("/v1/responses", asked, answer),
        (
            "/v1/chat/completions",
            json!({"model": "a-model", "max_completion_tokens": 64,
                   "messages": [{"role": "user", "content": "hello"}]}),
            json!({"id": "chatcmpl-1", "object": "chat.completion", "model": "a-model",
                   "service_tier": "default",
                   "choices": [{"index": 0, "finish_reason": "stop",
                                "message": {"role": "assistant", "content": "Hello."}}],
                   "usage": {"prompt_tokens": 1000, "completion_tokens": 50,
                             "total_tokens": 1050,
                             "prompt_tokens_details": {"cached_tokens": 600},
                             "completion_tokens_details": {"reasoning_tokens": 30}}}),
        ),
    ] {
        let mut lending = openai();
        let lend = asking_at(path, &body);
        let (ended, used) = carried_to_its_end(&mut lending, lend, said_whole(&answer)).await;
        assert!(matches!(ended, Ended::Whole), "{path}");
        assert_eq!(used.charged, Some(WITHIN), "{path}");
        assert_eq!(lending.spent("agents-1"), WITHIN, "{path}");
    }
}

#[tokio::test]
async fn an_answer_saying_more_of_its_cache_than_it_asked_is_charged_both_whole() {
    let mut lending = openai();
    let body = json!({"model": "a-model", "max_completion_tokens": 64,
                      "messages": [{"role": "user", "content": "hello"}]});
    // Its cache's 600 can't be among the 100 it asked, so they were
    // counted beside them.
    let answer = json!({"id": "chatcmpl-1", "object": "chat.completion", "model": "a-model",
                        "choices": [],
                        "usage": {"prompt_tokens": 100, "completion_tokens": 50,
                                  "prompt_tokens_details": {"cached_tokens": 600}}});
    let lend = asking_at("/v1/chat/completions", &body);
    let (_, used) = carried_to_its_end(&mut lending, lend, said_whole(&answer)).await;
    // 100 asked at $3 a million, 600 read at $0.30 and 50 answered at $15.
    assert_eq!(used.charged, Some(300 + 180 + 750));
}

/// A chat completion's request, streamed and asking its usage at the
/// stream's end, with at most 64 tokens answered.
fn completion_asked() -> serde_json::Value {
    json!({"model": "a-model", "max_completion_tokens": 64, "stream": true,
           "stream_options": {"include_usage": true},
           "messages": [{"role": "user", "content": "hello"}]})
}

/// A chat completion's stream up to its usage: 1,000 tokens asked, 600
/// of them read from its cache and 100 written to it, and 50 answered,
/// 30 of them in reasoning.
fn completion_said() -> Vec<serde_json::Value> {
    let mut last = completion_piece("", true);
    last["choices"][0]["finish_reason"] = json!("stop");
    vec![
        completion_piece("Hello.", true),
        last,
        json!({"id": "chatcmpl-1", "object": "chat.completion.chunk", "model": "a-model",
               "choices": [],
               "usage": {"prompt_tokens": 1000, "completion_tokens": 50,
                         "total_tokens": 1050,
                         "prompt_tokens_details": {"cached_tokens": 600,
                                                   "cache_write_tokens": 100},
                         "completion_tokens_details": {"reasoning_tokens": 30}}}),
    ]
}

#[tokio::test]
async fn a_chat_completions_stream_is_charged_its_caches_tokens_within_those_asked_apart() {
    let mut lending = openai();
    let lend = asking_at("/v1/chat/completions", &completion_asked());
    let answer = done(said_streamed(&completion_said()));
    let (ended, used) = carried_to_its_end(&mut lending, lend, answer).await;
    assert!(matches!(ended, Ended::Whole), "it is answered whole");
    // 300 asked at $3 a million, 600 read at $0.30, 100 written at $3.75
    // and 50 answered at $15.
    assert_eq!(used.charged, Some(900 + 180 + 375 + 750));
    assert_eq!(lending.spent("agents-1"), 2205);
}

#[tokio::test]
async fn a_stream_cut_after_its_usage_is_charged_its_caches_tokens_apart_and_its_most() {
    let mut lending = openai();
    let lend = asking_at("/v1/chat/completions", &completion_asked());
    // Its relay hangs up before the stream says it is done.
    let answer = said_partway(&completion_said());
    let (ended, used) = carried_to_its_end(&mut lending, lend, answer).await;
    assert!(
        matches!(ended, Ended::Refused(Refusal { status: 502, .. })),
        "it is cut short"
    );
    // As above for those asked, and its 64 answered at most at $15.
    assert_eq!(used.charged, Some(900 + 180 + 375 + 960));
    assert_eq!(lending.spent("agents-1"), 2415);
}

#[tokio::test]
async fn an_answer_saying_a_service_tier_the_lend_has_no_price_for_is_charged_its_reservation() {
    // A request with more bytes than the tokens its answer says were
    // asked, as every one has, so it reserves more than they cost.
    let mut asked = responses_asked();
    asked["input"][0]["content"] = json!("x".repeat(4000));
    let reserved = reserved_for(&asked, 64);
    assert!(reserved > WITHIN, "{reserved} against {WITHIN}");
    for tier in ["priority", "scale"] {
        let mut lending = openai();
        let mut events = responses_begun();
        let mut last = responses_event("response.completed", "completed", &responses_usage());
        last["response"]["service_tier"] = json!(tier);
        events.push(last);
        let lend = asking_at("/v1/responses", &asked);
        let (ended, used) = carried_to_its_end(&mut lending, lend, said_streamed(&events)).await;
        assert!(matches!(ended, Ended::Whole), "{tier}");
        assert_eq!(
            used.charged,
            Some(reserved),
            "{tier}: what it says it used costs more than the lend's prices say"
        );
    }
    // A chat completion says its tier at its top. One saying it used
    // more at the lend's prices than it reserved is charged that.
    let mut lending = openai();
    let mut asked = completion_asked();
    asked["stream"] = json!(false);
    let answer = json!({"id": "chatcmpl-1", "object": "chat.completion", "model": "a-model",
                        "service_tier": "priority", "choices": [],
                        "usage": {"prompt_tokens": 1000, "completion_tokens": 50}});
    assert!(reserved_for(&asked, 64) < UNTOLD, "it reserves less");
    let lend = asking_at("/v1/chat/completions", &asked);
    let (_, used) = carried_to_its_end(&mut lending, lend, said_whole(&answer)).await;
    assert_eq!(used.charged, Some(UNTOLD));
}
