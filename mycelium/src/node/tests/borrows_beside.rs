//! The tests of a machine borrowing a lend of the machines beside it: at
//! once where no link reaches the machine it borrows from, never while one
//! does, and with the wait for its lender running on where no machine
//! beside it lends.

use super::*;

/// Skiff's node as it borrows from `lender`, with no link to it yet.
fn borrowing_from(lender: &str) -> Shared<Memory> {
    let (to_dial, _) = mpsc::unbounded_channel();
    let membership = Realm {
        name: "work".to_owned(),
        machine: "skiff".to_owned(),
    };
    let given = Given {
        lends_from: Some(lender.to_owned()),
        ..bare("/nowhere/steer".into(), None)
    };
    let node = (membership.hello(), "/nowhere/node".into());
    Shared::of(Memory::default(), node, given, to_dial).0
}

/// Every line a client hears of `lend`, handed on by skiff's node.
async fn all_handed_on(shared: &Shared<Memory>, lend: Lend) -> Vec<Lent> {
    let (near, far) = UnixStream::pair().expect("a pair of sockets");
    let (reading, writing) = near.into_split();
    hand_on_lend(shared, lend, BufReader::new(reading).lines(), writing).await;
    let mut client = BufReader::new(far).lines();
    let mut heard = Vec::new();
    while let Some(line) = client.next_line().await.expect("it reads") {
        heard.push(serde_json::from_str(&line).expect("a lend's answer"));
    }
    heard
}

/// A model's answer whole, as a lender says it.
fn an_answer() -> Vec<Lent> {
    let head = Lent::Head {
        status: 200,
        headers: Vec::new(),
    };
    vec![head, Lent::Body("aGk=".to_owned()), Lent::Done]
}

/// A refusal as a lender says one.
fn refusing(status: u16, why: &str) -> Lent {
    Lent::Refused {
        status,
        why: why.to_owned(),
    }
}

/// How many lends `asked_of`, a stand-in for a link, was asked.
fn asked(asked_of: &Arc<Mutex<Vec<Lend>>>) -> usize {
    asked_of
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
        .len()
}

/// Waits until no link reaches `machine`, whose stand-in lets its link
/// go once its last answer is said: by turns given, not by the clock,
/// which stands still here, and never without end.
async fn unreached(shared: &Shared<Memory>, machine: &str) {
    for _ in 0..100_000 {
        if shared.asks.there(machine).is_none() {
            return;
        }
        tokio::task::yield_now().await;
    }
    panic!("a link still reaches {machine}");
}

// KP0L6A's ruling (f33ba66e), (b): with its lender out of reach a room
// waited out the whole of its lender's absence and then refused the
// lend, though a room beside it held a hand it could lend of. It asks
// the rooms beside it at once where its ask finds no link to its
// lender, and never while one stands, whatever that lender answers.
#[tokio::test(start_paused = true)]
async fn a_machine_no_link_to_its_lender_reaches_borrows_of_the_worker_machine_beside_it_at_once() {
    let (lend, _) = asked_and_refused_as_stopping();
    let shared = borrowing_from("osprey");
    let tern = shared.asks.lending_as("tern", vec![an_answer()]);
    let began = tokio::time::Instant::now();

    let heard = all_handed_on(&shared, lend.clone()).await;

    assert_eq!(heard, an_answer(), "tern's answer is pi's, whole");
    assert_eq!(
        began.elapsed(),
        Duration::ZERO,
        "asked at once, no wait run"
    );
    assert_eq!(
        tern.lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .as_slice(),
        std::slice::from_ref(&lend),
        "the lend went to tern whole, once"
    );

    // While a link to its lender stands, what the lender says is said,
    // a refusal too, and no machine beside it is asked.
    let shared = borrowing_from("osprey");
    // One of the request's own shape, so nothing of it is kept past this test.
    let enough = refusing(403, "a lend may not ask DELETE");
    let osprey = shared.asks.lending_as("osprey", vec![vec![enough.clone()]]);
    let tern = shared.asks.lending_as("tern", vec![an_answer()]);
    let heard = all_handed_on(&shared, lend).await;
    assert_eq!(heard, [enough], "its lender's refusal stands");
    assert_eq!(
        (asked(&osprey), asked(&tern)),
        (1, 0),
        "tern is asked nothing"
    );
}

// The same ruling's second pin: where no room beside it lends, the wait
// for its lender runs on as it did, each room asked once however often
// the lender is, and the refusal names the lender and what each room
// said. One that can't be asked a lend at all, as one too old to lend,
// is passed over as the others are: it once ended the lend 503 there.
#[tokio::test(start_paused = true)]
async fn where_no_worker_machine_beside_it_lends_the_wait_for_its_lender_runs_on_and_names_each() {
    let (lend, _) = asked_and_refused_as_stopping();
    let shared = borrowing_from("osprey");
    let kept = refusing(429, "tern lends skiff, a room beside it, no more for now");
    let _kestrel = shared.asks.starting_as("kestrel", "held");
    let tern = shared
        .asks
        .lending_as("tern", vec![vec![kept], an_answer()]);
    let wren = shared
        .asks
        .lending_as("wren", vec![Vec::new(), an_answer()]);
    let began = tokio::time::Instant::now();

    let heard = all_handed_on(&shared, lend).await;

    assert_eq!(
        heard,
        [refusing(
            503,
            "no link reaches osprey now, and no link to it stood within 1s; and no room \
             beside it lent: kestrel: only a start is answered here; tern: tern lends skiff, \
             a room beside it, no more for now; wren: its link ended before it said anything"
        )],
        "refused once the wait is over, naming its lender and each room beside it"
    );
    assert!(
        began.elapsed() + LENDER_ASKED_EVERY >= LENDER_AWAITED_MOST,
        "the wait for its lender ran on: {:?}",
        began.elapsed()
    );
    assert_eq!(
        (asked(&tern), asked(&wren)),
        (1, 1),
        "each room beside it is asked once a lend, however often its lender is"
    );
}

// The ruling's third pin: the journal says that lends go beside once
// each time its lender's link goes, and once that they go back, never
// once a lend. Its lender here is kestrel, which no other test borrows
// from, as what was last said is kept by the lender's name.
#[tokio::test(start_paused = true)]
async fn the_journal_says_once_a_change_that_lends_go_beside_and_come_back() {
    let (lend, _) = asked_and_refused_as_stopping();
    let shared = borrowing_from("kestrel");
    let said = |words: &str| {
        let lines = crate::lines::said();
        lines.iter().filter(|line| line.contains(words)).count()
    };
    let beside = "no link reaches kestrel, the machine this one borrows from, so each lend is \
                  asked of the rooms beside this one until a link does";
    let back = "a link reaches kestrel, the machine this one borrows from, again, so each \
                lend is asked of it and no longer of the rooms beside this one";
    let _tern = shared.asks.lending_as("tern", vec![an_answer(); 3]);

    for _ in 0..2 {
        assert_eq!(all_handed_on(&shared, lend.clone()).await, an_answer());
    }
    assert_eq!(
        (said(beside), said(back)),
        (1, 0),
        "said once for two lends"
    );

    let _kestrel = shared.asks.lending_as("kestrel", vec![an_answer(); 2]);
    for _ in 0..2 {
        assert_eq!(all_handed_on(&shared, lend.clone()).await, an_answer());
    }
    assert_eq!(
        (said(beside), said(back)),
        (1, 1),
        "and once that they go back, for two lends"
    );

    // Its lender's link goes once its last answer is said.
    unreached(&shared, "kestrel").await;
    assert_eq!(all_handed_on(&shared, lend).await, an_answer());
    assert_eq!(
        (said(beside), said(back)),
        (2, 1),
        "and again once it is gone again"
    );
}

// A machine beside whose link ends partway through its answer is said so by
// its own name, whether one piece of it came or more: once the lender was
// blamed for the second.
#[tokio::test(start_paused = true)]
async fn a_machine_beside_whose_answer_ends_partway_is_named_as_the_one_that_ended_it() {
    let (lend, _) = asked_and_refused_as_stopping();
    let partway = refusing(503, "the link to tern ended partway through its answer");
    for pieces in 1..=2 {
        let shared = borrowing_from("osprey");
        let begun: Vec<Lent> = an_answer().into_iter().take(pieces).collect();
        let _tern = shared.asks.lending_as("tern", vec![begun.clone()]);

        let heard = all_handed_on(&shared, lend.clone()).await;

        let mut ended = begun;
        ended.push(partway.clone());
        assert_eq!(heard, ended, "what tern said, then that its link ended");
    }
}

/// What pi hears of `lend` once wren, the machine skiff borrows from,
/// has said `last` of one, which pi heard whole, and its link has gone.
async fn heard_once_wren_said(shared: &Shared<Memory>, lend: &Lend, last: Vec<Lent>) -> Vec<Lent> {
    let _wren = shared.asks.lending_as("wren", vec![last.clone()]);
    let heard = all_handed_on(shared, lend.clone()).await;
    assert_eq!(heard, last, "its lender's word is pi's");
    unreached(shared, "wren").await;
    all_handed_on(shared, lend.clone()).await
}

/// How skiff says again a refusal of wren's that stands, in the words
/// `kept`.
fn stands(status: u16, kept: &str) -> Lent {
    let why = format!(
        "no link reaches wren now, and its last word to this machine refused its lends, which \
         stands until it lends again, so no room beside this one is asked: {kept}"
    );
    refusing(status, &why)
}

// KP0L6A's rulings on the lending half's F25 (82d08d12) and on this
// half (4c3965c0): a room its own lender refused whatever it asks, as
// cut off, lent nothing or past its day, asks no room beside it, or a
// neighbour's hand would lend past the cut or the cap; that refusal
// stands and is said, until the lender lends. Its lender here is wren,
// which no other test borrows from, as what it last said is kept by
// the lender's name.
#[tokio::test(start_paused = true)]
async fn a_machine_its_lender_cut_off_asks_no_machine_beside_while_no_link_reaches_that_lender() {
    let (lend, _) = asked_and_refused_as_stopping();
    let shared = borrowing_from("wren");
    let tern = shared.asks.lending_as("tern", vec![an_answer()]);
    let began = tokio::time::Instant::now();

    let cut = "skiff is cut off from this machine's lend";
    assert_eq!(
        heard_once_wren_said(&shared, &lend, vec![refusing(403, cut)]).await,
        [stands(403, cut)],
        "with its lender's link gone, the cut stands and is said"
    );
    assert_eq!(
        (asked(&tern), began.elapsed()),
        (0, Duration::ZERO),
        "tern is asked nothing, and nothing is waited for"
    );

    // Its day's cap stands the same, in the cut's place.
    let capped = "skiff has made its 4 requests today";
    assert_eq!(
        heard_once_wren_said(&shared, &lend, vec![refusing(429, capped)]).await,
        [stands(429, capped)],
        "a room past its day borrows of no room beside it"
    );

    // A refusal of one request's shape, or a failure, judges nothing
    // of skiff: it neither keeps anything nor lets what is kept go.
    for (status, why) in [
        (403, "a lend may not ask DELETE"),
        (502, "the model's maker answered nothing"),
    ] {
        assert_eq!(
            heard_once_wren_said(&shared, &lend, vec![refusing(status, why)]).await,
            [stands(429, capped)],
            "what stood stands on after {status}: {why}"
        );
    }
    assert_eq!(asked(&tern), 0, "tern is asked nothing all the while");

    // Only its lender lets it go, by lending.
    assert_eq!(
        heard_once_wren_said(&shared, &lend, an_answer()).await,
        an_answer(),
        "so with that link gone a room beside it lends"
    );
    let said = |words: &str| {
        let lines = crate::lines::said();
        lines.iter().filter(|line| line.contains(words)).count()
    };
    assert_eq!(
        (
            said("refused this machine's lends (403: skiff is cut off"),
            said("refused this machine's lends (429: skiff has made"),
            said("wren, the machine this one borrows from, lends to this machine again"),
        ),
        (1, 1, 1),
        "the journal says each change once"
    );

    // One no lend names is refused the same, and a request's own 403
    // alone keeps nothing.
    let barred = vec![refusing(403, "a lend may not ask DELETE")];
    let _tern = shared.asks.lending_as("tern", vec![an_answer()]);
    assert_eq!(
        heard_once_wren_said(&shared, &lend, barred).await,
        an_answer(),
        "a room beside it lends after a refusal that judges nothing of skiff"
    );
    let unnamed = "this machine lends nothing to skiff";
    assert_eq!(
        heard_once_wren_said(&shared, &lend, vec![refusing(403, unnamed)]).await,
        [stands(403, unnamed)],
        "a room its lender lends nothing borrows of no room beside it"
    );
}

// #1243's council (F3, F22, F28): a room beside that took a lend and
// said nothing of it held the lend for as long as its own wait ran,
// ten minutes, though a link reached the lender again meanwhile; and
// the wait for the lender was counted from before the rooms were
// asked, so a room slower than that wait left none of it and the lend
// was refused with its lender never asked again.
#[tokio::test(start_paused = true)]
async fn a_machine_beside_that_says_nothing_is_let_go_once_a_link_reaches_the_lender_again() {
    let (lend, _) = asked_and_refused_as_stopping();
    let busy = vec![vec![refusing(503, "tern is busy")]];

    // Tern says nothing for an hour. A link reaches osprey long before,
    // and osprey is asked then, not once tern speaks.
    let shared = borrowing_from("osprey");
    let silent = Duration::from_secs(3600);
    let tern = shared.asks.lending_late_as("tern", silent, busy.clone());
    let wren = shared.asks.lending_as("wren", vec![an_answer()]);
    let back = LENDER_AWAITED_MOST * 5;
    let began = tokio::time::Instant::now();
    let reached = async {
        tokio::time::sleep(back).await;
        shared.asks.lending_as("osprey", vec![an_answer()])
    };
    let (heard, osprey) = tokio::join!(all_handed_on(&shared, lend.clone()), reached);
    assert_eq!(heard, an_answer(), "its lender's answer is pi's, whole");
    assert!(
        began.elapsed() < back + LENDER_AWAITED_MOST,
        "its lender is asked as a link reaches it, not once tern speaks: {:?}",
        began.elapsed()
    );
    assert_eq!((asked(&tern), asked(&osprey)), (1, 1), "each asked once");
    assert_eq!(asked(&wren), 0, "no room after tern is asked");

    // Tern refuses only after longer than the whole wait for a lender,
    // and that wait is still whole then: a link reaching osprey within
    // it is asked.
    let shared = borrowing_from("osprey");
    let slow = LENDER_AWAITED_MOST * 3;
    let tern = shared.asks.lending_late_as("tern", slow, busy);
    let reached = async {
        tokio::time::sleep(slow + LENDER_AWAITED_MOST / 4).await;
        shared.asks.lending_as("osprey", vec![an_answer()])
    };
    let (heard, osprey) = tokio::join!(all_handed_on(&shared, lend.clone()), reached);
    assert_eq!(
        heard,
        an_answer(),
        "its lender is waited on from when the rooms beside it were done"
    );
    assert_eq!((asked(&tern), asked(&osprey)), (1, 1), "each asked once");

    // Osprey's link is going as the lend is asked: it reads as there
    // a moment more, though it takes no ask, which is just when a lend
    // goes beside. Tern is let go for no such link, and lends.
    let shared = borrowing_from("osprey");
    shared.asks.going_as("osprey", LENDER_ASKED_EVERY / 2);
    let late = LENDER_ASKED_EVERY * 2;
    let tern = shared.asks.lending_late_as("tern", late, vec![an_answer()]);
    let heard = all_handed_on(&shared, lend).await;
    assert_eq!(
        heard,
        an_answer(),
        "a room beside is let go for no link that is going"
    );
    assert_eq!(asked(&tern), 1, "tern is asked once");
}
