//! The tests of a machine borrowing a lend of the rooms beside it: at
//! once where no link reaches the machine it borrows from, never while
//! one does, and with the wait for its lender running on where no room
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

// KP0L6A's ruling (f33ba66e), (b): with its lender out of reach a room
// waited out the whole of its lender's absence and then refused the
// lend, though a room beside it held a hand it could lend of. It asks
// the rooms beside it at once where its ask finds no link to its
// lender, and never while one stands, whatever that lender answers.
#[tokio::test(start_paused = true)]
async fn a_room_no_link_to_its_lender_reaches_borrows_of_the_room_beside_it_at_once() {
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
    // a refusal too, and no room beside it is asked.
    let shared = borrowing_from("osprey");
    let enough = refusing(429, "skiff has had its day");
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
// said.
#[tokio::test(start_paused = true)]
async fn where_no_room_beside_it_lends_the_wait_for_its_lender_runs_on_and_names_each() {
    let (lend, _) = asked_and_refused_as_stopping();
    let shared = borrowing_from("osprey");
    let kept = refusing(429, "tern lends skiff, a room beside it, no more for now");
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
             beside it lent: tern: tern lends skiff, a room beside it, no more for now; wren: \
             its link ended before it said anything"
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

    let _kestrel = shared.asks.lending_as("kestrel", vec![an_answer()]);
    assert_eq!(all_handed_on(&shared, lend.clone()).await, an_answer());
    assert_eq!(
        (said(beside), said(back)),
        (1, 1),
        "and once that they go back"
    );

    // Its lender's link goes once its one answer is said.
    while shared.asks.there("kestrel").is_some() {
        tokio::task::yield_now().await;
    }
    assert_eq!(all_handed_on(&shared, lend).await, an_answer());
    assert_eq!(
        (said(beside), said(back)),
        (2, 1),
        "and again once it is gone again"
    );
}

// KP0L6A's ruling on the lending half's F25 (82d08d12): a room its own
// lender refused as cut off asks no room beside it, or a neighbour's
// hand would lend past the cut; that refusal stands and is said, until
// the lender itself answers a lend otherwise. Its lender here is wren,
// which no other test borrows from, as what it last said is kept by
// the lender's name.
#[tokio::test(start_paused = true)]
async fn a_room_its_lender_cut_off_asks_no_room_beside_it_while_no_link_reaches_that_lender() {
    let (lend, _) = asked_and_refused_as_stopping();
    let shared = borrowing_from("wren");
    let cut = refusing(403, "skiff is cut off from this machine's lend");
    let _wren = shared.asks.lending_as("wren", vec![vec![cut.clone()]]);
    let tern = shared.asks.lending_as("tern", vec![an_answer(); 2]);
    let gone = || async {
        while shared.asks.there("wren").is_some() {
            tokio::task::yield_now().await;
        }
    };

    assert_eq!(
        all_handed_on(&shared, lend.clone()).await,
        [cut],
        "its lender's refusal is said"
    );
    gone().await;
    let began = tokio::time::Instant::now();
    assert_eq!(
        all_handed_on(&shared, lend.clone()).await,
        [refusing(
            403,
            "no link reaches wren now, and it last refused this machine's lend as cut off, \
             which stands, so no room beside this one is asked: skiff is cut off from this \
             machine's lend"
        )],
        "with its lender's link gone, the cut stands and is said"
    );
    assert_eq!(
        (asked(&tern), began.elapsed()),
        (0, Duration::ZERO),
        "tern is asked nothing, and nothing is waited for"
    );

    // Only its lender lets the cut go, by answering a lend otherwise.
    let enough = refusing(429, "skiff has had its day");
    let _wren = shared.asks.lending_as("wren", vec![vec![enough.clone()]]);
    assert_eq!(
        all_handed_on(&shared, lend.clone()).await,
        [enough],
        "its lender answers it again, as one not cut off"
    );
    gone().await;
    assert_eq!(
        all_handed_on(&shared, lend.clone()).await,
        an_answer(),
        "so with that link gone a room beside it lends"
    );

    // A 403 of another kind is no cut, and keeps nothing.
    let barred = refusing(403, "skiff may ask no forge of this machine's lend");
    let _wren = shared.asks.lending_as("wren", vec![vec![barred.clone()]]);
    assert_eq!(all_handed_on(&shared, lend.clone()).await, [barred]);
    gone().await;
    assert_eq!(
        all_handed_on(&shared, lend).await,
        an_answer(),
        "a room beside it lends after a refusal that is no cut"
    );
    assert_eq!(asked(&tern), 2, "asked once each time");
}
