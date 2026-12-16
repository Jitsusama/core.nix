//! Whose bidding an end takes, how long one may be, how many wait on
//! the node and what the log says of one let go, the asking of the
//! node for each with the count of those it keeps none of, and a link
//! run whole that hears one. What an end tells is in `tests/told.rs`.

use super::*;
use crate::facts;
use crate::link::dial::{self, Connection};
use crate::link::frames::read_and_sent::send;
use crate::link::frames::tally::Counted;
use crate::link::membership::{Hello, Membership, Proven, Realm};
use crate::link::starts::{self, Asking, Starting};
use crate::link::tests::makers::dialled_starting;
use crate::link::{Frame, run};
use crate::share::exchange::Places;
use crate::store::memory::Memory;
use serde_json::json;
use std::path::Path;
use std::sync::Arc;
use std::sync::atomic::AtomicBool;
use std::time::Duration;
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader, DuplexStream, Lines, ReadHalf};
use tokio::io::{WriteHalf, split};
use tokio::net::UnixListener;

mod told;

/// How long a case waits on what it expects before it fails.
const PATIENCE: Duration = Duration::from_secs(30);

/// A bidding as a node's file lays one out, on the change `change`.
fn a_bidding(change: &str) -> Value {
    json!({
        "change": change,
        "person": "wren",
        "mode": "post",
        "by": "press",
        "surface": "launcher",
        "at": "2026-12-15T12:00:00Z",
    })
}

/// The lines the log holds that say `words`, once `at_least` of them
/// are said.
async fn said_of(words: &str, at_least: usize) -> Vec<String> {
    let waited = tokio::time::timeout(PATIENCE, async {
        loop {
            let said = crate::lines::said_holding(words);
            if said.len() >= at_least {
                return said;
            }
            tokio::time::sleep(Duration::from_millis(2)).await;
        }
    });
    let said = crate::lines::said_holding(words);
    waited
        .await
        .unwrap_or_else(|_| panic!("{at_least} lines saying {words:?} in time, of {said:?}"))
}

// A bidding stands for what the person bid, so an end takes one only
// from a machine a key proved, and of those only one it tells its
// carries with or the one that made it: a worker's link shows no
// carries, and a machine this one made is neither.
#[test]
fn a_bidding_is_taken_from_a_proven_machine_that_shows_carries_or_made_this_one() {
    for own in [(true, false), (false, true), (true, true)] {
        assert_eq!(
            whose((true, false), false, own, true),
            Ok(()),
            "a proven end that shows carries or made this machine, {own:?}"
        );
        assert_eq!(
            whose((false, false), false, own, true),
            Err(LetGo::Unproved),
            "the same end over a link no key proved, {own:?}"
        );
        assert_eq!(
            whose((true, false), false, own, false),
            Err(LetGo::Nodeless),
            "the same end where no node takes one, {own:?}"
        );
    }
    assert_eq!(
        whose((true, false), false, (false, false), true),
        Err(LetGo::NotItsOwn),
        "a proven end that neither shows carries nor made this machine"
    );
    assert_eq!(
        whose((false, false), false, (false, false), false),
        Err(LetGo::Unproved),
        "what no key proved is said first"
    );
}

// An end the other machine dialled runs apart from its node, which
// takes a bidding such an end hands it only where it is the end of
// its link with the machine that made this one. So over such a link
// only that machine is taken from: one that shows its carries and
// made nothing here is let go as that, and what else lets one go
// does there as anywhere.
#[test]
fn a_bidding_over_a_link_the_other_machine_dialled_is_taken_from_the_maker_alone() {
    let dialled = (true, true);
    for maker in [(false, true), (true, true)] {
        assert_eq!(
            whose(dialled, false, maker, true),
            Ok(()),
            "the machine that made this one, having dialled, {maker:?}"
        );
        assert_eq!(
            whose(dialled, false, maker, false),
            Err(LetGo::Nodeless),
            "the same end where no node takes one, {maker:?}"
        );
        assert_eq!(
            whose(dialled, true, maker, true),
            Err(LetGo::MadeHere),
            "the same end where this end's way says it made that machine, {maker:?}"
        );
    }
    assert_eq!(
        whose(dialled, false, (true, false), true),
        Err(LetGo::Dialled),
        "a proven end that shows carries, dialled and made nothing here"
    );
    assert_eq!(
        whose(dialled, false, (false, false), true),
        Err(LetGo::NotItsOwn),
        "a proven end that is neither, which is said first"
    );
    assert_eq!(
        whose((false, true), false, (true, false), true),
        Err(LetGo::Unproved),
        "what no key proved is said first"
    );
}

// A machine this one made holds what its sessions hold, so its word
// of what the person bid is never taken. Today a link whose way
// releases the other end shows no carries and so is refused as not
// this machine's own; the refusal is its own all the same, and stands
// whatever such a link is ever said to show, or to be made by.
#[test]
fn a_bidding_is_taken_from_no_machine_this_one_made_whatever_else_is_so_of_it() {
    for own in [(false, false), (true, false), (false, true), (true, true)] {
        assert_eq!(
            whose((true, false), true, own, true),
            Err(LetGo::MadeHere),
            "a proven end this one made, said to show carries or to be the maker as {own:?}"
        );
        assert_eq!(
            whose((false, false), true, own, true),
            Err(LetGo::Unproved),
            "the same end over a link no key proved, {own:?}"
        );
    }
}

// What waits on the node is bounded in bytes as in count: a bidding
// a node keeps holds a change of 300 letters at the most, and one
// told longer than the bound, written as JSON, is let go unread.
#[test]
fn a_bidding_told_longer_than_its_bound_is_let_go() {
    let of = |letters: usize| json!("b".repeat(letters));
    let quotes = 2;
    assert_eq!(
        short(&of(LONGEST - quotes)),
        Ok(()),
        "one of {LONGEST} bytes as written"
    );
    assert_eq!(
        short(&of(LONGEST - quotes + 1)),
        Err(LetGo::Long),
        "one a byte longer"
    );
    let longest_kept = json!({
        "change": "\u{1F980}".repeat(300),
        "person": "person",
        "mode": "decline",
        "by": "\u{1F980}".repeat(64),
        "surface": "\u{1F980}".repeat(64),
        "at": "2026-12-15T12:00:00.123456789Z",
    });
    assert_eq!(
        short(&longest_kept),
        Ok(()),
        "the longest a node keeps, each letter of four bytes"
    );
}

// An end that tells biddings faster than the node keeps them grows
// nothing here: as many as may wait do, in the order told, and one
// told past them is let go. Each reason one is let go for is said
// once a link.
#[test]
fn a_bidding_told_past_those_that_may_wait_is_let_go_and_a_reason_is_first_once() {
    let (for_node, mut from_end) = for_node();
    for told in 0..WAITING_MOST {
        assert_eq!(for_node.bid(json!(told)), Ok(()), "the wait of {told}");
    }
    assert_eq!(
        for_node.bid(json!("one more")),
        Err(LetGo::Crowded),
        "one told while {WAITING_MOST} wait"
    );
    assert_eq!(
        from_end.biddings.try_recv().ok(),
        Some(json!(0)),
        "the first told is the first given"
    );
    assert_eq!(
        for_node.bid(json!("with a place free")),
        Ok(()),
        "one told once one was given"
    );
    assert!(
        for_node.first(LetGo::Crowded),
        "a reason not yet said on this link is to say"
    );
    assert!(
        !for_node.first(LetGo::Crowded),
        "the same reason is said once"
    );
    assert!(
        for_node.first(LetGo::Uncarried),
        "another reason is still to say"
    );
    drop(from_end);
    assert_eq!(
        for_node.bid(json!("to nothing")),
        Err(LetGo::Uncarried),
        "one told where nothing gives the node any"
    );
}

// What the log says of one let go names the machine that told it and
// why, in words that say what to look at.
#[test]
fn each_reason_a_bidding_is_let_go_for_is_said_in_its_own_words() {
    let said = |why: LetGo| why.said("tern");
    assert_eq!(
        said(LetGo::Unproved),
        "tern told a bidding over a link its key didn't prove, which is dropped",
        "of an end no key proved"
    );
    assert_eq!(
        said(LetGo::NotItsOwn),
        "tern told a bidding, which is taken only over a link whose two ends tell each other \
         their carries or from the machine that made this one, so it is dropped",
        "of an end that is neither"
    );
    assert_eq!(
        said(LetGo::MadeHere),
        "tern told a bidding, which is taken from no machine this one made, so it is dropped",
        "of an end this machine made"
    );
    assert_eq!(
        said(LetGo::Dialled),
        "tern told a bidding over a link it dialled, which is taken only from the machine \
         that made this one, so it is dropped",
        "of an end that dialled and made nothing here"
    );
    assert_eq!(
        said(LetGo::Nodeless),
        "tern told a bidding, which no node here takes",
        "where no node is"
    );
    assert_eq!(
        said(LetGo::Long),
        "tern told a bidding longer than 4096 bytes, which is dropped",
        "of one past its bound"
    );
    assert_eq!(
        said(LetGo::Uncarried),
        "tern told a bidding over a link that hands this machine's node nothing, so it is \
         dropped",
        "over a link that hands its node nothing"
    );
    assert_eq!(
        said(LetGo::Crowded),
        "tern told a bidding while 64 wait on this machine's node, so it is dropped",
        "past those that may wait"
    );
}

// What the node refuses holds words of the bidding itself, so a
// machine that tells another with each would write a line a bidding.
// Each why is counted by itself and said of its first, its tenth and
// each ten times as many, with how many there were: a thousand
// refused write four lines, and a why not yet met is still said at
// once.
#[test]
fn one_the_node_keeps_none_of_is_said_of_its_whys_first_tenth_and_ten_times_as_many() {
    let mut unkept = Unkepts::default();
    let mut said = Vec::new();
    for told in 1..=1000 {
        let why = format!("no bidding is kept: the {told}th reason");
        said.extend(unkept.heard(Unkept::Refused, "tern", &why));
    }
    assert_eq!(
        said,
        [
            "mycelium: a bidding tern told this machine isn't kept: no bidding is kept: the \
             1th reason; the first of this link its node refused, and the next is said when \
             there are ten",
            "mycelium: a bidding tern told this machine isn't kept: no bidding is kept: the \
             10th reason; 10 of this link its node refused so far, and the next is said when \
             there are 100",
            "mycelium: a bidding tern told this machine isn't kept: no bidding is kept: the \
             100th reason; 100 of this link its node refused so far, and the next is said \
             when there are 1000",
            "mycelium: a bidding tern told this machine isn't kept: no bidding is kept: the \
             1000th reason; 1000 of this link its node refused so far, and the next is said \
             when there are 10000",
        ],
        "a thousand refused, each for words of its own"
    );
    let others = [
        (Unkept::Another, "its node answered otherwise"),
        (Unkept::Silent, "its node gave no answer to"),
        (Unkept::Stopped, "whose giving stopped"),
    ];
    for (kind, of) in others {
        assert_eq!(
            unkept.heard(kind, "tern", "why"),
            Some(format!(
                "mycelium: a bidding tern told this machine isn't kept: why; the first of \
                 this link {of}, and the next is said when there are ten"
            )),
            "the first of another why, after a thousand refused"
        );
        assert_eq!(unkept.heard(kind, "tern", "why"), None, "its second");
    }
    let forged = format!("one line\nmycelium: another{}", "z".repeat(300));
    let line = (Unkepts::default().heard(Unkept::Refused, "tern", &forged)).expect("its first");
    assert!(
        line.contains(": one line mycelium: another") && !line.contains('\n'),
        "what ends a line is a blank in the one line said: {line:?}"
    );
    let parted = "one line\u{2028}mycelium: a second\u{2029}a third\u{202e}turned";
    let unparted = Unkepts::default().heard(Unkept::Refused, "tern", parted);
    assert_eq!(
        unparted.as_deref(),
        Some(
            "mycelium: a bidding tern told this machine isn't kept: one line mycelium: a \
             second a third turned; the first of this link its node refused, and the next is \
             said when there are ten"
        ),
        "a line or paragraph separator, and a letter that doesn't show, are each a blank"
    );
    let shown = line.matches('z').count();
    assert_eq!(
        shown,
        WHY_SHOWN - "one line mycelium: another".len(),
        "the why is cut to {WHY_SHOWN} letters"
    );
}

/// Takes the asks of the node behind `listener` until one brings a
/// bidding a link heard, answers that one the line `answer` and gives
/// what it asked. Any other ask, as a link's of what its machine is,
/// is answered that this node answers none such.
async fn bidden_next(listener: &UnixListener, answer: &Value) -> Value {
    loop {
        let (stream, _) = tokio::time::timeout(PATIENCE, listener.accept())
            .await
            .expect("the node is asked in time")
            .expect("the node takes the call");
        let (reading, mut writing) = stream.into_split();
        let mut lines = BufReader::new(reading).lines();
        let line = lines.next_line().await.expect("the ask is read");
        let asked: Value =
            serde_json::from_str(&line.expect("an ask is said")).expect("an ask is JSON");
        let bidden = asked.get("Bidden").is_some();
        let other = json!({"Err": "a node of these cases answers a bidding alone"});
        let says = if bidden { answer } else { &other };
        let wrote = writing.write_all(format!("{says}\n").as_bytes()).await;
        if bidden {
            // Any other asker may have hung up by now; this one waits.
            wrote.expect("the node answers");
            return asked;
        }
    }
}

// Each bidding told is asked of the node as one a link heard, under
// the name of the machine that told it, one at a time and in the
// order told. What the node refuses is counted and said of the
// first and the tenth, whatever each was refused for, so a machine
// that tells ten the node won't keep writes two lines.
#[tokio::test]
async fn each_bidding_told_is_asked_of_the_node_in_order_and_its_refusals_said_by_their_count() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let node = dir.path().join("node.sock");
    let listener = UnixListener::bind(&node).expect("the node listens");
    let (telling, told) = mpsc::channel(WAITING_MOST);
    let _giving = to_node(node, "tern", told);
    let changes: Vec<String> = (1..=12).map(|change| format!("o/r#{change}")).collect();
    for change in &changes {
        (telling.send(a_bidding(change)).await).expect("a bidding waits");
    }
    let old = json!({"Err": "no bidding is kept: it was bid over 30 days ago"});
    let kept = json!({"Ok": {"Bidding": a_bidding("o/r#3")}});
    let ahead = json!({"Err": "no bidding is kept: it was bid 301 s ahead"});
    for (told, change) in changes.iter().enumerate() {
        // The third and the last are kept; of the ten refused between
        // them the tenth, the eleventh told, is for another reason.
        let answer = match told {
            2 | 11 => &kept,
            10 => &ahead,
            _ => &old,
        };
        assert_eq!(
            bidden_next(&listener, answer).await,
            json!({"Bidden": {"from": "tern", "bidding": a_bidding(change)}}),
            "the ask that brings {change}"
        );
    }
    let said = said_of("a bidding tern told this machine isn't kept", 2).await;
    assert_eq!(
        said,
        [
            "mycelium: a bidding tern told this machine isn't kept: no bidding is kept: it was \
             bid over 30 days ago; the first of this link its node refused, and the next is \
             said when there are ten",
            "mycelium: a bidding tern told this machine isn't kept: no bidding is kept: it was \
             bid 301 s ahead; 10 of this link its node refused so far, and the next is said \
             when there are 100",
        ],
        "ten refused, two kept among them"
    );
}

/// How skiff's end of a link with tern is let in and runs.
struct Linked {
    /// Who tern is to skiff.
    tern: Tern,
    /// Whether skiff's node keeps the link, having dialled it, or
    /// tern dialled it.
    kept: bool,
}

/// Who the machine that tells a bidding is to the one that hears it.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Tern {
    /// A machine a key proved, which shows its carries.
    Proven,
    /// A machine no key proved.
    Unproved,
    /// A worker of skiff's.
    Worker,
    /// A machine skiff made: skiff's way in releases it.
    Made,
    /// The machine that made skiff, as skiff's record of it and
    /// tern's hello both say, its key proving it.
    Maker,
}

/// What a case holds of skiff's end of a link with tern.
struct Skiff {
    /// What skiff's node asks of the links it keeps.
    asks: starts::Asks,
    /// What skiff's end keeps.
    store: Memory,
    /// Whether skiff's machine is measured as one its person is away
    /// from.
    away: Arc<AtomicBool>,
    /// What skiff's end says, as tern reads it, a line a frame.
    says: Lines<BufReader<ReadHalf<DuplexStream>>>,
    /// What tern says, kept so the link stands.
    tern: WriteHalf<DuplexStream>,
}

/// The hello tern says, as a machine of skiff's realm.
fn tern_hello() -> Hello {
    let tern = Realm {
        name: "work".to_owned(),
        machine: "tern".to_owned(),
    };
    tern.hello()
}

/// Skiff's end of a link with tern, as `linked` says, its node's
/// socket in `dir` and `asks` what its node asks of its links, tern
/// having said `hello` and that it has nothing.
async fn skiff_linked(dir: &Path, linked: &Linked, hello: Hello, asks: starts::Asks) -> Skiff {
    let there: starts::There = Arc::new(|_: &str, words: &[String]| words.to_vec());
    let asking = if linked.kept {
        Asking::Kept(asks.clone(), there)
    } else {
        Asking::Dialled
    };
    let away = Arc::new(AtomicBool::new(false));
    let measure: starts::Measure = Arc::new({
        let away = Arc::clone(&away);
        move || {
            let mut machine = facts::measure("skiff", &facts::Sources::nowhere());
            let mark = if away.load(Ordering::SeqCst) {
                facts::Here::Away
            } else {
                facts::Here::Here
            };
            machine.here_mark = Some(facts::HereMark {
                mark,
                written: 0,
                heard: None,
            });
            machine
        }
    });
    let starting = Starting {
        asking: Some(asking),
        measure: Some(measure),
        ..dialled_starting(dir, dir.join("node.sock"))
    };
    let (near, far) = tokio::io::duplex(1 << 16);
    let (reading, writing) = split(near);
    let connection = Connection {
        reading: Box::new(reading),
        writing: Box::new(writing),
        keep: Box::new(()),
        said: None,
        releases: linked.tern == Tern::Made,
        worker: linked.tern == Tern::Worker,
        keeps_copies: None,
        hello_within: Some(dial::HELLO_WITHIN),
        named: None,
        booked: None,
        lined: None,
        way: None,
        reached: None,
    };
    let realm = |machine: &str| Realm {
        name: "work".to_owned(),
        machine: machine.to_owned(),
    };
    let (skiff, proven) = (realm("skiff"), linked.tern != Tern::Unproved);
    let store = Memory::default();
    let shares = (linked.tern == Tern::Maker).then(|| {
        let state = dir.join("state");
        std::fs::create_dir_all(&state).expect("its state");
        std::fs::write(state.join("made-by"), "tern").expect("its maker kept");
        Places {
            quests: dir.join("quests"),
            scratch: dir.join("scratch"),
            home: dir.join("home"),
            state,
        }
    });
    tokio::spawn({
        let (store, starting) = (store.clone(), Some(starting));
        async move {
            if proven {
                let by_its_key = Proven {
                    by: skiff,
                    far: "tern".to_owned(),
                };
                run(store, &by_its_key, connection, shares, starting).await
            } else {
                run(store, &skiff, connection, shares, starting).await
            }
        }
    });
    let (far_reading, mut tern) = split(far);
    let frames = [
        Frame::Hello(hello),
        Frame::Have {
            messages: Vec::new(),
            living: Some(Vec::new()),
        },
    ];
    for frame in &frames {
        send(&mut Counted::new(&mut tern, 0), frame)
            .await
            .expect("tern speaks");
    }
    Skiff {
        asks,
        store,
        away,
        says: BufReader::new(far_reading).lines(),
        tern,
    }
}

/// Skiff's end of a link with tern, as `linked` says, its node's
/// socket in `dir`, tern having said its hello, that it has nothing
/// and the bidding `told`.
async fn tern_tells_skiff(dir: &Path, linked: &Linked, told: Value) -> Skiff {
    let hello = Hello {
        releases: linked.tern == Tern::Maker,
        ..tern_hello()
    };
    let mut skiff = skiff_linked(dir, linked, hello, starts::Asks::default()).await;
    send(
        &mut Counted::new(&mut skiff.tern, 0),
        &Frame::Bidding { bidding: told },
    )
    .await
    .expect("tern speaks");
    skiff
}

/// Whether the node behind `listener` is asked to keep no bidding
/// for as long as a link takes to give one many times over.
async fn bidden_nothing(listener: &UnixListener) -> bool {
    let none = json!({"Err": "no bidding is kept: a node of these cases keeps none"});
    tokio::time::timeout(Duration::from_millis(300), bidden_next(listener, &none))
        .await
        .is_err()
}

// A machine a key proved, over a link this machine's node dialled and
// so keeps, tells a bidding: the node is asked to keep it as one that
// machine told, whole as it was told.
#[tokio::test]
async fn a_link_its_node_keeps_asks_the_node_to_keep_a_bidding_a_proven_machine_told() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let listener = UnixListener::bind(dir.path().join("node.sock")).expect("the node listens");
    let linked = Linked {
        tern: Tern::Proven,
        kept: true,
    };
    let _tern = tern_tells_skiff(dir.path(), &linked, a_bidding("o/r#7")).await;
    let kept = json!({"Ok": {"Bidding": a_bidding("o/r#7")}});
    assert_eq!(
        bidden_next(&listener, &kept).await,
        json!({"Bidden": {"from": "tern", "bidding": a_bidding("o/r#7")}}),
        "what skiff's node is asked"
    );
}

// A worker speaks for its own sessions and never for the person, a
// machine no key proved is whoever it says it is, and a machine this
// one made holds what its sessions hold: a bidding any of them tells
// reaches no node, nor does one past its bound from a machine that
// is believed, and the log says which it was.
#[tokio::test]
async fn a_bidding_a_worker_or_a_machine_no_key_proved_tells_reaches_no_node() {
    let linked = |tern: Tern| Linked { tern, kept: true };
    let (told, long) = (a_bidding("o/r#8"), a_bidding(&"r".repeat(LONGEST)));
    let cases = [
        (Tern::Unproved, &told, "over a link its key didn't prove"),
        (
            Tern::Worker,
            &told,
            "which is taken only over a link whose two ends",
        ),
        (
            Tern::Made,
            &told,
            "which is taken from no machine this one made",
        ),
        (Tern::Proven, &long, "longer than 4096 bytes"),
    ];
    for (tern, told, why) in cases {
        let linked = linked(tern);
        let dir = tempfile::tempdir().expect("a temporary folder");
        let listener = UnixListener::bind(dir.path().join("node.sock")).expect("the node listens");
        let before = crate::lines::said_holding("tern told a bidding").len();
        let _tern = tern_tells_skiff(dir.path(), &linked, told.clone()).await;
        let said = said_of("tern told a bidding", before + 1).await;
        assert!(
            said.last().is_some_and(|line| line.contains(why)),
            "the line said of it, which holds {why:?}: {said:?}"
        );
        assert!(
            bidden_nothing(&listener).await,
            "the node was asked to keep it, the log having said {why:?}"
        );
    }
}

// The way an end came in by says whether it made the other machine,
// and neither hello's word of what it shows changes that: one such a
// machine tells is refused as a made machine's where the two tell
// each other no carries too.
#[tokio::test]
async fn a_bidding_a_machine_this_one_made_tells_is_refused_as_that_whatever_its_hello_shows() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let listener = UnixListener::bind(dir.path().join("node.sock")).expect("the node listens");
    let linked = Linked {
        tern: Tern::Made,
        kept: true,
    };
    let unshown = Hello {
        shows: false,
        ..tern_hello()
    };
    let before = crate::lines::said_holding("tern told a bidding").len();
    let mut skiff = skiff_linked(dir.path(), &linked, unshown, starts::Asks::default()).await;
    let told = Frame::Bidding {
        bidding: a_bidding("o/r#11"),
    };
    send(&mut Counted::new(&mut skiff.tern, 0), &told)
        .await
        .expect("tern speaks");
    let said = said_of("tern told a bidding", before + 1).await;
    let why = "which is taken from no machine this one made";
    assert!(
        said.last().is_some_and(|line| line.contains(why)),
        "the line said of it, which holds {why:?}: {said:?}"
    );
    assert!(
        bidden_nothing(&listener).await,
        "the node was asked to keep one a made machine told"
    );
}

// A link the other machine dialled runs apart from this machine's
// node, which takes a bidding from such an end only where that
// machine made this one: one a machine that made nothing here told
// over it is let go, and said so once however many are told.
#[tokio::test]
async fn a_bidding_told_over_a_link_the_other_machine_dialled_is_let_go_and_said_once() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let linked = Linked {
        tern: Tern::Proven,
        kept: false,
    };
    let mut skiff = tern_tells_skiff(dir.path(), &linked, a_bidding("o/r#9")).await;
    let again = Frame::Bidding {
        bidding: a_bidding("o/r#10"),
    };
    let sentinel = Frame::Bidding {
        bidding: json!("unread by a node, and told last"),
    };
    let presence = Frame::presence("tern01".to_owned(), json!({"session": "tern01"}));
    for frame in [&again, &sentinel, &presence] {
        send(&mut Counted::new(&mut skiff.tern, 0), frame)
            .await
            .expect("tern speaks");
    }
    let said = said_of("tern told a bidding", 1).await;
    // Heard in the order told, so once skiff keeps tern's next word,
    // its session, all three were.
    let kept = tokio::time::timeout(PATIENCE, async {
        while !(skiff.store.presences().iter()).any(|one| one.session == "tern01") {
            tokio::time::sleep(Duration::from_millis(2)).await;
        }
    });
    assert!(
        kept.await.is_ok(),
        "skiff kept the session tern said after its biddings, in time"
    );
    assert_eq!(
        crate::lines::said_holding("tern told a bidding"),
        said,
        "what is said of three told is what was said of the first"
    );
    assert_eq!(
        said,
        [
            "mycelium: tern told a bidding over a link it dialled, which is taken only from \
             the machine that made this one, so it is dropped"
        ],
        "the one line"
    );
}

// The person bids at the machine their worker machines are made
// from, which dials each: a worker's end of that link runs apart from
// its node, and asks it at its socket to keep what that machine
// told, whole and under its name, as an end the node keeps does.
#[tokio::test]
async fn a_link_the_machine_that_made_this_one_dialled_asks_the_node_to_keep_what_it_told() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let listener = UnixListener::bind(dir.path().join("node.sock")).expect("the node listens");
    let linked = Linked {
        tern: Tern::Maker,
        kept: false,
    };
    let _tern = tern_tells_skiff(dir.path(), &linked, a_bidding("o/r#12")).await;
    let kept = json!({"Ok": {"Bidding": a_bidding("o/r#12")}});
    assert_eq!(
        bidden_next(&listener, &kept).await,
        json!({"Bidden": {"from": "tern", "bidding": a_bidding("o/r#12")}}),
        "what skiff's node is asked"
    );
}
