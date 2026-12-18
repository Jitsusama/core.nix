//! The tests of a lend handed here while no link reaches the machine
//! that handed it: a node borrowing from osprey goes on lending its own
//! sessions from what osprey handed it, past when that hand stands with
//! a link, counted in the same day's count and said in the log.

use base64::Engine as _;
use base64::engine::general_purpose::STANDARD;
use tokio::io::AsyncReadExt;

use super::*;

/// What a relay's answer here says it used: 10 tokens asked and 20
/// answered of `a-model`, $3 and $15 a million, so $0.00033 a lend.
const USED: &str = r#"{"usage":{"input_tokens":10,"output_tokens":20}}"#;

/// A relay at `socket`, answering each request whole with [`USED`].
pub(super) fn relay_at(socket: &Path) {
    let answer = format!(
        "HTTP/1.1 200 OK\r\ncontent-type: application/json\r\ncontent-length: {}\r\n\r\n{USED}",
        USED.len()
    );
    relay_answering(socket, answer);
}

/// A relay at `socket`, answering each request with `answer` as it
/// stands, then holding its connection until its asker hangs up.
pub(super) fn relay_answering(socket: &Path, answer: String) {
    let listener = UnixListener::bind(socket).expect("the stand-in relay binds");
    tokio::spawn(async move {
        while let Ok((stream, _)) = listener.accept().await {
            let answer = answer.clone();
            tokio::spawn(async move {
                let (reading, mut writing) = stream.into_split();
                let mut reading = BufReader::new(reading);
                let mut length = 0;
                loop {
                    let mut line = String::new();
                    reading.read_line(&mut line).await.expect("the lender asks");
                    if let Some(said) = line.strip_prefix("content-length: ") {
                        length = said.trim().parse().expect("a length");
                    }
                    if line == "\r\n" || line.is_empty() {
                        break;
                    }
                }
                let mut body = vec![0; length];
                reading.read_exact(&mut body).await.expect("the body comes");
                // A lender that hung up reads nothing.
                let _ = writing.write_all(answer.as_bytes()).await;
                // Held until the lender hangs up, as a relay's is.
                let mut rest = Vec::new();
                let _ = reading.read_to_end(&mut rest).await;
            });
        }
    });
}

/// What osprey hands skiff: `requests` requests a day of `a-model`
/// through the relay in `dir`.
pub(super) fn hands(dir: &Path, requests: u64) -> crate::lend::Hands {
    crate::lend::Hands {
        lend: json!({
            "vms": [{"prefix": "skiff", "budget": "agents", "requests_a_day": requests,
                     "usd_a_day": 10.0}],
            "budgets": {"agents": {
                "upstream": dir.join("relay.sock"), "host": "models.example",
                "paths": ["/v1/messages"], "auth_header": "authorization",
                "prices": {"a-model": {"input": 3.0, "output": 15.0, "most_output": 1000}},
            }},
        }),
        key: crate::lend::Key("Bearer handed-key".to_owned()),
        ..crate::lend::Hands::taken_back()
    }
}

/// Skiff's node, borrowing from osprey, which no link reaches, and
/// holding what osprey handed it, `requests` requests a day, which
/// stands no time at all while a link reaches osprey; its counts and
/// cuts are kept in `dir`, where a relay answers.
fn apart(dir: &Path, requests: u64) -> Shared<Memory> {
    let (to_dial, _) = mpsc::unbounded_channel();
    let membership = Realm {
        name: "work".to_owned(),
        machine: "skiff".to_owned(),
    };
    let given = Given {
        lends_from: Some("osprey".to_owned()),
        ..bare("/nowhere/steer".into(), None)
    };
    let (mut shared, _) = Shared::of(
        Memory::default(),
        (membership.hello(), "/nowhere/node".into()),
        given,
        to_dial,
    );
    let own = dir.join("own");
    let handed =
        crate::lend::lender::Lender::handed_in(own.join("handed"), own, Some(dir.to_owned()))
            .lasting(Duration::ZERO);
    shared.handed = Arc::new(handed);
    relay_at(&dir.join("relay.sock"));
    shared
        .handed
        .hand(hands(dir, requests))
        .expect("the lend is taken");
    shared
}

/// A model call, as pi's shim hands it on.
pub(super) fn call() -> Lend {
    Lend {
        budget: None,
        method: "POST".to_owned(),
        path: "/v1/messages".to_owned(),
        headers: vec![("content-type".to_owned(), "application/json".to_owned())],
        body: STANDARD.encode(br#"{"model":"a-model","max_tokens":64,"messages":[]}"#),
    }
}

/// Asks a model call of skiff's node, which lends it from what osprey
/// handed it.
async fn lent(shared: &Shared<Memory>) {
    let lent = handed_on(shared, call()).await;
    assert!(
        matches!(&lent, Lent::Head { status: 200, .. }),
        "with no link to osprey, it is lent from what osprey handed: {lent:?}"
    );
}

/// The lines the log holds that say `words`.
pub(super) fn said(words: &str) -> Vec<String> {
    crate::lines::said()
        .into_iter()
        .filter(|line| line.contains(words))
        .collect()
}

/// Waits until the log holds `lends` lends' own lines, each written
/// once its lend is settled.
async fn settled(lends: usize) {
    let settling = async {
        while said("mycelium-lend: ").len() < lends {
            tokio::task::yield_now().await;
        }
    };
    tokio::time::timeout(PATIENCE, settling)
        .await
        .expect("each lend is settled in time");
}

#[tokio::test]
async fn a_lend_handed_here_stands_past_its_time_while_no_link_reaches_its_lender() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let shared = apart(dir.path(), 3);

    lent(&shared).await;
}

#[tokio::test]
async fn lends_made_past_a_hands_time_are_said_in_the_log_once_and_not_each() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let shared = apart(dir.path(), 3);

    lent(&shared).await;
    lent(&shared).await;

    let said = said("lends on what osprey handed it");
    assert_eq!(said.len(), 1, "one line for the two of them: {said:?}");
    assert!(
        said[0].contains("no link reaches osprey") && said[0].contains(" ago"),
        "it says that no link reaches osprey, and how long ago the hand was: {said:?}"
    );
}

#[tokio::test]
async fn a_lend_standing_with_no_link_is_counted_in_the_same_days_count() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let shared = apart(dir.path(), 2);

    lent(&shared).await;
    // Handed again, as where a link stood a moment, its time starts
    // again; its day's count doesn't.
    shared
        .handed
        .hand(hands(dir.path(), 2))
        .expect("the lend is taken again");
    lent(&shared).await;

    let third = handed_on(&shared, call()).await;
    assert!(
        matches!(&third, Lent::Refused { status: 429, why } if why.contains("its 2 requests")),
        "a third is past the day's two, and never borrowed past: {third:?}"
    );
}

#[tokio::test]
async fn a_take_back_once_a_link_is_back_ends_it_and_says_what_it_lent_meanwhile() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let shared = apart(dir.path(), 3);
    lent(&shared).await;
    lent(&shared).await;
    settled(2).await;

    let refusal = Lent::Refused {
        status: 503,
        why: "osprey lends nothing here".to_owned(),
    };
    let asked = shared
        .asks
        .lending_as("osprey", vec![vec![refusal.clone()]]);
    shared
        .handed
        .hand(crate::lend::Hands::taken_back())
        .expect("a take-back is taken");

    let said = said("heard from osprey again");
    assert_eq!(
        said.len(),
        1,
        "what it lent meanwhile is said once: {said:?}"
    );
    assert!(
        said[0].contains("lent 2 ") && said[0].contains("$0.00066"),
        "it says the two lends and what they were charged: {said:?}"
    );
    assert_eq!(
        handed_on(&shared, call()).await,
        refusal,
        "and the next is osprey's to lend, over the link"
    );
    let asked = asked
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    assert_eq!(asked.len(), 1, "which osprey was asked once");
}

#[tokio::test]
async fn a_link_back_to_a_lender_that_says_nothing_ends_what_stood_past_its_time() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let shared = apart(dir.path(), 3);
    lent(&shared).await;

    let refusal = Lent::Refused {
        status: 503,
        why: "osprey lends nothing here".to_owned(),
    };
    let asked = shared
        .asks
        .lending_as("osprey", vec![vec![refusal.clone()]]);

    assert_eq!(
        handed_on(&shared, call()).await,
        refusal,
        "a link reaches osprey again, so its time holds and the next is osprey's to lend"
    );
    let asked = asked
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    assert_eq!(asked.len(), 1, "which osprey was asked once");
}
