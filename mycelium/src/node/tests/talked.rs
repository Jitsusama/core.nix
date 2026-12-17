//! The day's talk by ten-minute spans, as a node answers it when
//! asked: what each span says of the messages held, that nothing of
//! it is kept between two asks, and that no watch is kept of it.

use std::sync::atomic::{AtomicU32, Ordering};

use super::*;

/// A minute, in milliseconds.
const MINUTE: i64 = 60 * 1000;

/// A span, in milliseconds.
const SPAN: i64 = 10 * MINUTE;

/// An hour, in milliseconds.
const HOUR: i64 = 60 * MINUTE;

/// Now, in milliseconds since the epoch.
fn now() -> i64 {
    jiff::Timestamp::now().as_millisecond()
}

/// When the span holding `at` starts, in milliseconds since the epoch.
fn span_of(at: i64) -> i64 {
    at.div_euclid(SPAN) * SPAN
}

/// `at` as a message says when it was sent.
fn said_at(at: i64) -> String {
    let at = jiff::Timestamp::from_millisecond(at).expect("a time of this age");
    format!("{at:.3}")
}

/// The key of the span that starts at `start`.
fn key(start: i64) -> String {
    let start = jiff::Timestamp::from_millisecond(start).expect("a time of this age");
    format!("talked:{start}")
}

/// Has `from` say a line with `intent` to `to`, each as the mesh
/// writes it, in `store`, sent at `at` and answering the message `re`
/// where one is named, and gives the id it was sent under.
fn says(store: &Memory, at: i64, (from, to): (&str, &[&str]), intent: &str) -> String {
    answers(store, at, (from, to), intent, None)
}

/// [`says`], answering the message `re`.
fn answers(
    store: &Memory,
    at: i64,
    (from, to): (&str, &[&str]),
    intent: &str,
    re: Option<&str>,
) -> String {
    static SAID: AtomicU32 = AtomicU32::new(0);
    let nth = SAID.fetch_add(1, Ordering::Relaxed);
    let id = format!("{at}-{from}-1-{nth:08x}");
    let mut body = json!({
        "v": 1, "id": id, "at": said_at(at), "from": from, "to": to,
        "intent": intent, "text": "words that stay here", "pid": 1,
    });
    if let Some(re) = re {
        body["re"] = json!(re);
    }
    store.send_here(&id, body);
    id
}

/// Skiff's node over `store`, having read its sessions and messages.
fn skiff_over(dir: &Path, store: &Memory) -> Shared<Memory> {
    let processes = Processes::Folder("/nowhere/proc".into());
    let shared = holding_skiff(dir, store.clone(), None, processes);
    shared.read_sessions();
    shared.read_messages();
    shared
}

/// A store in which KELP01 listens, and TERN01, which goes by TERN0B
/// too.
fn of_two() -> Memory {
    let store = Memory::default();
    store.start_here("s-kelp", listening("s-kelp", &["KELP01"]), true);
    store.start_here("s-tern", listening("s-tern", &["TERN01", "TERN0B"]), true);
    store
}

/// The day's talk as `shared` answers a list or a get of it, each
/// record parsed, by key.
fn talked(shared: &Shared<Memory>) -> BTreeMap<String, Value> {
    let records = daemon::Holds::read_records(shared, "talked");
    let records = records.expect("a node answers the day's talk when asked");
    let parsed = |(key, record): (String, daemon::Record)| (key, record.value());
    records.into_iter().map(parsed).collect()
}

/// What a tie's strength is at `end` of one message sent at each of
/// `sent`, to three places.
fn strength(sent: &[i64], end: i64) -> f64 {
    let whole: f64 = sent.iter().map(|sent| tie::faded(end - sent)).sum();
    (whole * 1000.0).round() / 1000.0
}

/// Three hours ago's span, in which KELP01 wrote TERN01 twice, once by
/// its other address, and TERN01 answered, and the span twenty minutes
/// on, in which TERN01 wrote again: when the first starts, and when
/// each message was sent.
fn a_morning(store: &Memory) -> (i64, [i64; 4]) {
    let first = span_of(now() - 3 * HOUR);
    let sent = [
        first + MINUTE,
        first + 2 * MINUTE,
        first + 3 * MINUTE,
        first + 25 * MINUTE,
    ];
    says(store, sent[0], ("KELP01", &["@TERN01"]), "fyi");
    says(
        store,
        sent[1],
        ("KELP01", &["@TERN0B", "#quest/kelp01"]),
        "fyi",
    );
    says(store, sent[2], ("TERN01", &["@KELP01"]), "finding");
    says(store, sent[3], ("TERN0B", &["@KELP01"]), "fyi");
    (first, sent)
}

// The map's slider plays the day back, and the node said of a tie
// only its hour and its day as they stand now: nothing said which
// ten minutes a pair talked in, or how strong their tie was then.
#[tokio::test]
async fn the_days_talk_is_answered_by_ten_minutes_with_what_each_end_sent_and_the_ties_strength() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = of_two();
    let (first, sent) = a_morning(&store);
    let shared = skiff_over(dir.path(), &store);

    let spans = talked(&shared);

    let later = first + 2 * SPAN;
    assert_eq!(
        spans.keys().collect::<Vec<_>>(),
        [&key(first), &key(later)],
        "a span in which a pair talked has a record, keyed by its start, and one in which \
         nobody did has none: {spans:?}"
    );
    let at = |start: i64| key(start).trim_start_matches("talked:").to_owned();
    assert_eq!(
        spans[&key(first)],
        json!({
            "key": key(first), "kind": "talked", "heard": first + SPAN, "at": at(first),
            "pairs": [["KELP01", "TERN01", 2, 1, strength(&sent[..3], first + SPAN)]],
            "waits": [],
        }),
        "a span says its start, each pair as its tie names it with what each end sent the \
         other in it, and the tie's strength at its end, when it is heard"
    );
    assert_eq!(
        spans[&key(later)],
        json!({
            "key": key(later), "kind": "talked", "heard": later + SPAN, "at": at(later),
            "pairs": [["KELP01", "TERN01", 0, 1, strength(&sent, later + SPAN)]],
            "waits": [],
        }),
        "a later span counts its own messages alone, and its strength all the day's until \
         its end"
    );
    let whole = serde_json::to_string(&spans).expect("the spans write");
    for unsaid in ["words", "-KELP01-1-", "quest", "peer.", "fyi", "finding"] {
        assert!(
            !whole.contains(unsaid),
            "no span says a word said, an id, a group or an intent, and these say {unsaid}: \
             {whole}"
        );
    }
}

// A span counts by cell and says by name: the end the node met first
// need not be the one a tie names first, and nothing held each
// count to its own end, a span's pairs to their order, or a message
// sent on a span's first millisecond to that span.
#[tokio::test]
async fn a_span_gives_each_end_its_own_count_whoever_spoke_first_and_begins_on_its_start() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = of_two();
    let first = span_of(now() - 3 * HOUR);
    let sent = [first, first + MINUTE, first + 2 * MINUTE];
    says(&store, sent[0], ("TERN01", &["@KELP01"]), "fyi");
    says(&store, sent[1], ("TERN01", &["@KELP01"]), "fyi");
    says(&store, sent[2], ("KELP01", &["@TERN0B"]), "fyi");
    let other = first + 3 * MINUTE;
    says(&store, other, ("TERN01", &["@AUKLET"]), "fyi");
    let shared = skiff_over(dir.path(), &store);

    let spans = talked(&shared);

    assert_eq!(
        spans.keys().collect::<Vec<_>>(),
        [&key(first)],
        "a message sent as a span starts is in that span, and in none before it: {spans:?}"
    );
    let end = first + SPAN;
    assert_eq!(
        spans[&key(first)]["pairs"],
        json!([
            ["AUKLET", "TERN01", 0, 1, strength(&[other], end)],
            ["KELP01", "TERN01", 1, 2, strength(&sent, end)],
        ]),
        "each pair is named as its tie is, the pairs in the order of those names, and each \
         end's count is what that end sent, though the other spoke first"
    );
}

// What waited when is the other half of the day played back: the
// `unanswered` kind says only what waits now.
#[tokio::test]
async fn a_question_waits_in_each_span_until_answered_or_two_hours_pass_and_a_hold_in_none() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = of_two();
    let asked = span_of(now() - 5 * HOUR);
    let question = asked + MINUTE;
    let first = says(&store, question, ("KESTRL", &["@TERN01"]), "question");
    says(&store, question + 1, ("KESTRL", &["#machine"]), "hold");
    let answer = ("TERN0B", &["@KESTRL"][..]);
    answers(&store, asked + 25 * MINUTE, answer, "fyi", Some(&first));
    let again = asked + HOUR + 3 * MINUTE;
    let both = ("KESTRL", &["@TERN01", "@KELP01"][..]);
    says(&store, again, both, "question");
    let shared = skiff_over(dir.path(), &store);

    let spans = talked(&shared);

    let waits = |start: i64| spans.get(&key(start)).map(|span| span["waits"].clone());
    let waited = json!([["KESTRL", "TERN01", said_at(question)]]);
    assert_eq!(
        [waits(asked), waits(asked + SPAN), waits(asked + 2 * SPAN)],
        [Some(waited.clone()), Some(waited), Some(json!([]))],
        "a question waits on its peer, named as what waits names both and since it was \
         asked, at the end of each span until the one its peer answers in, under any \
         address it goes by; and a hold waits on nobody: {spans:?}"
    );
    assert_eq!(
        spans[&key(asked + SPAN)]["pairs"],
        json!([]),
        "a span in which a question only waited says no pair"
    );
    assert_eq!(
        waits(asked + 3 * SPAN),
        None,
        "and once nothing waits, a span in which nobody talked has no record"
    );
    let unanswered = json!([
        ["KESTRL", "TERN01", said_at(again)],
        ["KESTRL", "KELP01", said_at(again)],
    ]);
    let still: Vec<i64> = (6..18).map(|nth| asked + nth * SPAN).collect();
    for start in &still {
        assert_eq!(
            waits(*start),
            Some(unanswered.clone()),
            "a question nobody answers waits on each peer it went to at each span's end \
             for two hours: {spans:?}"
        );
    }
    assert_eq!(
        waits(asked + 18 * SPAN),
        None,
        "and at no end past them, as what waits lets it go"
    );
}

#[tokio::test]
async fn a_question_asked_before_the_day_still_waits_in_it_and_what_was_said_then_ties_none() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = of_two();
    let before = now() - 24 * HOUR - 30 * MINUTE;
    says(&store, before, ("KELP01", &["@TERN01"]), "question");
    let shared = skiff_over(dir.path(), &store);

    let spans = talked(&shared);

    let opens = spans.values().next().expect("a span of the day");
    assert_eq!(
        (&opens["pairs"], &opens["waits"]),
        (&json!([]), &json!([["KELP01", "TERN01", said_at(before)]])),
        "a message sent more than a day ago is in no span's talk, as it is in no tie's, \
         and a question among them waits in the day's first spans all the same: {spans:?}"
    );
    let last = spans.keys().next_back().expect("a span of the day");
    assert!(
        *last <= key(span_of(before + 2 * HOUR)),
        "until two hours after it was asked, and in no span that ends later: {spans:?}"
    );
}

// The span the ask falls in is still open, and the map draws it as
// it draws now: a tie's record said as it stands at the ask.
#[tokio::test]
async fn the_span_still_open_is_answered_as_at_the_ask_and_nothing_is_kept_for_the_next() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = of_two();
    let shared = skiff_over(dir.path(), &store);
    let sent = now();
    let asked = says(&store, sent, ("KELP01", &["@TERN01"]), "question");
    shared.read_messages();

    let spans = talked(&shared);

    let open = &spans[&key(span_of(sent))];
    let read = now();
    let heard = open["heard"].as_i64().unwrap_or_default();
    assert!(
        (sent..=read).contains(&heard) && heard <= span_of(sent) + SPAN,
        "the open span is heard at the ask, and no later than its end: {open}"
    );
    assert_eq!(
        (&open["pairs"], &open["waits"]),
        (
            &json!([["KELP01", "TERN01", 1, 0, strength(&[sent], heard)]]),
            &json!([["KELP01", "TERN01", said_at(sent)]]),
        ),
        "it says the talk and what waits as they stand when it is heard: {open}"
    );

    answers(&store, sent, ("TERN01", &["@KELP01"]), "fyi", Some(&asked));
    shared.read_messages();
    let spans = talked(&shared);

    let open = &spans[&key(span_of(sent))];
    assert_eq!(
        (&open["pairs"][0][2], &open["pairs"][0][3], &open["waits"]),
        (&json!(1), &json!(1), &json!([])),
        "a message come since is in the very next answer, which is folded anew: {open}"
    );
}

#[tokio::test]
async fn a_node_started_again_answers_the_same_of_the_same_messages() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let again = tempfile::tempdir().expect("a temporary folder");
    let store = of_two();
    a_morning(&store);
    // Asked long enough ago that it waits in closed spans alone: one
    // still waiting at the ask is said in the open span, which is
    // heard at each ask's own moment and so differs between two.
    let asked = span_of(now() - 4 * HOUR) + MINUTE;
    says(&store, asked, ("KELP01", &["@TERN01"]), "question");
    let first = skiff_over(dir.path(), &store);
    let spans = talked(&first);
    drop(first);

    let second = skiff_over(again.path(), &store);

    assert!(
        spans.len() > 2 && talked(&second) == spans,
        "the day is folded of the messages held and of no log, so a node that begins again \
         says each span as the one before it did: {spans:?}"
    );
}

// A page reaches the node through the local sites' feed, which
// passes `list`, `get` and `watch`.
#[tokio::test]
async fn the_days_talk_is_listed_and_got_by_key_and_a_watch_of_it_is_refused_in_words() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("skiff").join("work.sock");
    let store = of_two();
    let (first, _) = a_morning(&store);
    let (_stop, _node) = alone(&store, "skiff", &socket);
    let (mut client, hello) = Speaking::hello(&socket).await;
    assert_eq!(
        hello["kinds"]["talked"],
        json!({"live": []}),
        "hello names the day's talk, and nothing of it that changes: {hello}"
    );

    client
        .ask(json!({"id": 2, "ask": "list", "kind": "talked"}))
        .await;
    let listed = client.next().await;
    let keys = |answer: &Value| -> Vec<Value> {
        let records = answer["records"].as_array().into_iter().flatten();
        records.map(|record| record["key"].clone()).collect()
    };
    let later = first + 2 * SPAN;
    assert_eq!(
        keys(&listed),
        [json!(key(first)), json!(key(later))],
        "a list answers every span of the day, the earliest first: {listed}"
    );

    let nobody = key(first + SPAN);
    client
        .ask(json!({"id": 3, "ask": "get", "keys": [key(later), nobody, key(first)]}))
        .await;
    let got = client.next().await;
    assert_eq!(
        (keys(&got), &got["records"][1]),
        (
            vec![json!(key(later)), json!(key(first))],
            &listed["records"][0]
        ),
        "a get answers the spans named that have a record, in the order asked, each as \
         the list said it: {got}"
    );

    client
        .ask(json!({"id": 4, "ask": "watch", "kind": "talked"}))
        .await;
    let refused = client.next().await;
    let why = refused["error"]["message"].as_str().unwrap_or_default();
    assert!(
        refused["error"]["code"] == "refused"
            && why.starts_with("skiff's node ")
            && why.ends_with("ask `list` with the kind `talked`, or `get` with its keys")
            && why.len() < 240,
        "a watch of it is refused in words that name the machine and end on the asks \
         that answer it, where a kind the node doesn't hold is only unknown: {refused}"
    );
}
