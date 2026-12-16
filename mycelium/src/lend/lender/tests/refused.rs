//! A lend's refusal as its borrower hears it, read by every test that
//! asks for one, a lend borrowed whole, for a test that spends a
//! machine's day, and which refusals a lender counts as a difference
//! between a machine it lends to and one made for the person
//! ([`crate::unlike`]).

use std::collections::BTreeMap;

use super::answering::answer_handed;
use super::spending::asking;
use super::*;

/// The status a lend is refused with, before any head.
pub(super) async fn refusal(answers: &mut mpsc::Receiver<Lent>) -> u16 {
    refusal_and_why(answers).await.0
}

/// The status a lend is refused with, before any head, and why, so a
/// test can tell refusals of one status apart.
pub(super) async fn refusal_and_why(answers: &mut mpsc::Receiver<Lent>) -> (u16, String) {
    match next(answers).await {
        Some(Lent::Refused { status, why }) => (status, why),
        other => panic!("the lend is refused, not {other:?}"),
    }
}

/// Lends `agents-1` three requests, each answered whole by the relay:
/// the whole of the day [`Lending::new`] lends it.
pub(super) async fn its_day_is_borrowed(lending: &mut Lending) {
    for _ in 0..3 {
        let mut answers = answer(&lending.lender, "agents-1", lend("/v1/messages"));
        let asked = lending.relay.asked().await;
        let answered = b"HTTP/1.1 200 OK\r\ncontent-length: 0\r\n\r\n".to_vec();
        asked.answer.send(answered).expect("the relay answers");
        let (lent, _) = whole(&mut answers).await;
        assert_eq!(lent.last(), Some(&Lent::Done), "{lent:?}");
    }
}

/// What the machine `lending` lends from counted as differences, each
/// kind by its name with how often: the day's, and the day before's
/// where midnight fell between a refusal and this reading.
fn counted(lending: &Lending) -> BTreeMap<String, u64> {
    let now = jiff::Timestamp::now().as_second();
    let kept = crate::unlike::kept_in(lending.folder.path(), "work");
    let unlike = crate::unlike::read(&kept, now);
    let before = unlike.before.map(|before| before.kinds).unwrap_or_default();
    let mut counted = BTreeMap::new();
    for (name, kind) in unlike.kinds.into_iter().chain(before) {
        *counted.entry(name).or_default() += kind.count;
    }
    counted
}

// A lender told its log of each lend it refused and counted none, so
// what a machine it made was kept from, that the person's own machine
// is never kept from, could be read only from a log on that machine.
// Each refusal the lend makes of what its borrower may ask is counted
// as it is said, by what it is; one for a fault or for a request no
// upstream would take is not, and neither is one left unsaid for
// another lender to lend past.
#[tokio::test]
async fn a_lend_refused_for_what_its_borrower_may_ask_is_counted_as_the_difference_it_is() {
    let mut lending = Lending::new();
    cut(&lending.state(), &Cut::Machine("agents-9".to_owned())).expect("cut");
    let whole = json!({"model": "a-model", "max_tokens": 64, "messages": []});
    let unpriced = asking(&json!({"model": "another", "max_tokens": 64}));
    let uncapped = asking(&json!({"model": "a-model", "messages": []}));
    let twice = asking(&json!({"model": "a-model", "max_tokens": 64, "n": 2}));
    let through_another = || Lend {
        budget: Some("another".to_owned()),
        ..lend("/v1/messages")
    };
    let mut misheaded = lend("/v1/messages");
    misheaded.headers[0].1 = "a\r\nx: y".to_owned();
    let unreadable = Lend {
        body: "not base64".to_owned(),
        ..lend("/v1/messages")
    };
    let asked = [
        ("agents-9", lend("/v1/messages"), 403),
        ("others-1", lend("/v1/messages"), 403),
        ("agents-1", lend("/v1/batches"), 403),
        ("agents-1", lend("/v1/batches"), 403),
        ("agents-1", through_another(), 403),
        ("agents-1", unpriced, 403),
        ("agents-1", uncapped, 400),
        ("agents-1", twice, 400),
        ("agents-1", asking(&json!({"max_tokens": 64})), 400),
        ("agents-1", misheaded, 400),
        ("agents-1", unreadable, 400),
    ];
    for (machine, lend, status) in asked {
        let said = format!("{machine} asking {} {:.60}", lend.path, lend.body);
        let mut answers = answer(&lending.lender, machine, lend);
        assert_eq!(refusal(&mut answers).await, status, "{said}");
    }
    let mut unsaid = answer_handed(&lending.lender, "agents-1", through_another());
    assert_eq!(next(&mut unsaid).await, None, "left for another to lend");
    lending.spend_watch_says(&json!([]));
    let mut answers = answer(&lending.lender, "agents-1", asking(&whole));
    assert_eq!(refusal(&mut answers).await, 503, "spend-watch is silent");
    assert!(!lending.relay.was_asked(), "none of them is carried");
    let expected = [
        ("lend:budget", 1),
        ("lend:cost", 2),
        ("lend:cut-off", 1),
        ("lend:model", 1),
        ("lend:not-named", 1),
        ("lend:path", 2),
        ("lend:spend-watch", 1),
    ];
    let expected = expected.map(|(name, count)| (name.to_owned(), count));
    assert_eq!(
        counted(&lending),
        expected.into(),
        "each by what it is, and a fault or a shape as none"
    );
}

// A machine past its day's count is refused what the person's own
// machine, which has no day of a lend's, is given: counted each time
// it is refused so, and never while it still borrows.
#[tokio::test]
async fn a_machine_refused_past_its_day_is_counted_each_time_it_is_refused() {
    let mut lending = Lending::new();
    its_day_is_borrowed(&mut lending).await;
    assert_eq!(counted(&lending), BTreeMap::new(), "none while it borrows");
    for _ in 0..2 {
        let mut answers = answer(&lending.lender, "agents-1", lend("/v1/messages"));
        assert_eq!(refusal(&mut answers).await, 429);
    }
    assert_eq!(
        counted(&lending),
        BTreeMap::from([("lend:day".to_owned(), 2)]),
        "each refusal past its day"
    );
}
