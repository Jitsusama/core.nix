//! What the wait under a catch-up's cases refuses, a line a
//! catch-up leaves where two sessions answer to one address, and
//! the record a link leaves that ends before a catch-up of its own.
//! And where a keep asks its store of the folders whole, its
//! catch-up's listing of the messages held and its keeping of what
//! it holds back: away from the thread its link shares with every
//! other link and its node's loop, what a keep does where the
//! task that asks is lost, and that a link ending amid a keep's
//! writing waits it out. And which keep a case hears pass, where
//! one's listing is out as the far end speaks.
//!
//! Our council on the cases of what a catch-up leaves (000020, 11
//! December 2026) found that no case held either refusal of the
//! wait they share, `heard_until_noted`, and that none held, since
//! one was made to tell an id alone, that a line under an address
//! is left where one of the two that answer to it ended and the
//! other stands. These cases lay their lines by the helpers of the
//! catch-up's cases in the end's own file, and stand here since
//! that file may not grow.

use super::*;

/// The threads `told` has named so far, each once for each time it
/// was told.
fn told_so_far(
    told: &mut mpsc::UnboundedReceiver<std::thread::ThreadId>,
) -> Vec<std::thread::ThreadId> {
    std::iter::from_fn(|| told.try_recv().ok()).collect()
}

/// A membership that is `by`'s until a case withdraws it, telling
/// the case as its link is told so.
struct Withdrawn<M> {
    by: M,
    asked: Arc<AtomicBool>,
    told: mpsc::UnboundedSender<()>,
}

impl<M: Membership> Membership for Withdrawn<M> {
    fn hello(&self) -> Hello {
        self.by.hello()
    }

    fn admit(&self, other: &Hello) -> Result<(), String> {
        self.by.admit(other)
    }

    fn withdrawn(&self) -> Option<String> {
        self.asked.load(Ordering::Relaxed).then(|| {
            // A case no longer hearing it has let its link go.
            let _ = self.told.send(());
            "a case withdrew it".to_owned()
        })
    }
}

// A node's links and its loop share one thread, and a store's
// listing of the messages held reads folders of tens of thousands
// of names from the disk and sorts them: made on that thread, each
// link's keep holds every line that crosses the node until its
// listing ends. A line no watch told of crosses only at a keep, so
// the listings told once it has crossed are a keep's, and this
// case's thread is its link's: none is made on it.
#[tokio::test(start_paused = true)]
async fn a_keeps_catch_up_lists_the_messages_held_away_from_its_links_thread() {
    let skiff = Memory::default();
    let kestrel = Memory::default();
    apart_since(&skiff, &kestrel, 60_000);
    let _link = linked(&skiff, &kestrel, 1 << 16);
    let first = recent(0, "WCJQSG", 0);
    said(&skiff, &first, "@20KSI7");
    until(&kestrel, |store| store.message(&first).is_some()).await;
    let (tell, mut told) = mpsc::unbounded_channel();
    skiff.tell_listings(tell);

    let missed = recent(0, "E1EV6B", 0);
    skiff.miss(
        &missed,
        json!({"id": missed, "to": ["@CIJMZQ"], "text": "missed"}),
    );
    let mut changes = kestrel.changes().expect("a memory store tells its changes");
    let waited = tokio::time::timeout(2 * KEEP_EVERY, async {
        while kestrel.message(&missed).is_none() {
            changes.changes.recv().await;
        }
    })
    .await;
    assert!(
        waited.is_ok(),
        "the line no watch told of crossed at no keep of two"
    );

    let listed = told_so_far(&mut told);
    let here = std::thread::current().id();
    let on_it = listed.iter().filter(|thread| **thread == here).count();
    assert!(
        !listed.is_empty(),
        "the keep that sent the line no watch told of listed the messages held"
    );
    assert_eq!(
        on_it,
        0,
        "of the {} listings a keep made of the messages held, {on_it} were made on the \
         thread its link shares with every other link of its node",
        listed.len()
    );
}

// And a keep writes the record of what it holds back, which lists
// the same folders to say what is still held, away from that
// thread too. A line for a peer that lives on a third machine is
// held back, so the keep after it writes the record.
#[tokio::test(start_paused = true)]
async fn a_keep_writes_what_it_holds_back_away_from_its_links_thread() {
    let (skiff, _skiff_end, _far_writing, _lines) = skiff_knowing_osprey().await;
    let (tell, mut told) = mpsc::unbounded_channel();
    skiff.tell_keeps_back(tell);
    said(&skiff, &recent(0, "16V6F4", 0), "@20KSI7");

    let on = tokio::time::timeout(2 * KEEP_EVERY, told.recv()).await;
    let on = on.expect("a keep of two writes what was held back since the last");
    assert_ne!(
        on.expect("the store tells while it stands"),
        std::thread::current().id(),
        "a keep wrote what it holds back on the thread its link shares with every other \
         link of its node"
    );
}

// A listing whose task is lost is no empty list: the keep it was
// for has read nothing, so it sends no catch-up and counts none as
// read. Its link ends on the error, which says what was lost, and
// the link after reads anew. The link's own task ends in order: it
// is the listing's that was lost.
#[tokio::test(start_paused = true)]
async fn a_keep_whose_listing_of_the_messages_held_is_lost_ends_its_link_on_an_error() {
    let skiff = Memory::default();
    let kestrel = Memory::default();
    apart_since(&skiff, &kestrel, 60_000);
    let (skiff_end, _kestrel_end) = linked(&skiff, &kestrel, 1 << 16);
    let first = recent(0, "WCJQSG", 0);
    said(&skiff, &first, "@20KSI7");
    until(&kestrel, |store| store.message(&first).is_some()).await;

    skiff.lose_listings(true);
    let ended = tokio::time::timeout(2 * KEEP_EVERY, skiff_end).await;
    skiff.lose_listings(false);
    let ended = ended.expect("the link ends at the keep whose listing was lost");
    assert!(
        matches!(ended, Ok(Err(_))),
        "the link ends in order, on an error that says its listing was lost: {ended:?}"
    );
}

// A record whose task is lost isn't written, so what is held back
// still counts as moved: the keep says it couldn't keep it and the
// keep after writes it, where one whose record was written writes
// none until what is held moves again.
#[tokio::test(start_paused = true)]
async fn a_keep_whose_record_of_what_is_held_back_is_lost_writes_it_at_the_next() {
    let (skiff, _skiff_end, _far_writing, _lines) = skiff_knowing_osprey().await;
    let (tell, mut told) = mpsc::unbounded_channel();
    skiff.tell_keeps_back(tell);
    skiff.lose_keeps_back(true);
    said(&skiff, &recent(0, "16V6F4", 0), "@20KSI7");

    let lost = tokio::time::timeout(2 * KEEP_EVERY, told.recv()).await;
    assert!(
        matches!(lost, Ok(Some(_))),
        "a keep of two writes what was held back since the last: {lost:?}"
    );
    skiff.lose_keeps_back(false);
    let again = tokio::time::timeout(2 * KEEP_EVERY, told.recv()).await;
    assert!(
        matches!(again, Ok(Some(_))),
        "the keep after one whose record was lost writes it, nothing held having moved \
         since: {again:?}"
    );
    let said = said_of("couldn't keep what was held back from kestrel");
    assert_eq!(
        said.len(),
        1,
        "one line says the record that was lost wasn't kept: {said:?}"
    );
}

// A keep let go of amid its writing, as one whose link's membership
// is withdrawn under it is, leaves that writing going on a thread
// of its own. The link's end writes the record too, on the link's
// thread, and the later of the two is the one that stands: begun
// before the keep's has ended, the end's could land first and the
// older stand, a line held back since lost to the next link. So
// the end waits the keep's writing out. The clock stands while a
// writing is held, so the case moves it past the look a link takes
// for its membership; and this thread, the link's own, passes what
// holds the keep's writing, as the end's writing on it must.
#[tokio::test(start_paused = true)]
async fn a_link_that_ends_amid_a_keeps_writing_waits_it_out_before_its_own() {
    Memory::pass_reads_here();
    let here = std::thread::current().id();
    let skiff = Memory::default();
    skiff.start_here("16V6F4", json!({"session": "16V6F4"}), true);
    let osprey = json!({"session": "osprey-1", "addresses": ["20KSI7"]});
    (skiff.put_presence("osprey-1", "osprey", &osprey)).expect("a memory store puts");
    (skiff.mark_linked("kestrel", now() - 60_000)).expect("a memory store marks");
    let withdrawn = Arc::new(AtomicBool::new(false));
    let (told, mut told_withdrawn) = mpsc::unbounded_channel();
    let membership = Withdrawn {
        by: realm("skiff"),
        asked: Arc::clone(&withdrawn),
        told,
    };
    let (near, far) = tokio::io::duplex(1 << 16);
    let (reading, writing) = tokio::io::split(near);
    let store = skiff.clone();
    let _skiff_end = tokio::spawn(async move {
        run(store, &membership, connection(reading, writing), None, None).await
    });
    let (far_reading, mut far_writing) = tokio::io::split(far);
    let have = Frame::Have {
        messages: Vec::new(),
        living: Some(Vec::new()),
    };
    says(
        &mut far_writing,
        &[Frame::Hello(realm("kestrel").hello()), have],
    )
    .await;
    let mut lines = BufReader::new(far_reading).lines();
    heard_until(&mut lines, |frame| presence_of(frame, "16V6F4")).await;

    let (tell, mut written) = mpsc::unbounded_channel();
    skiff.tell_keeps_back(tell);
    let held = skiff.hold_keeps_back();
    let kept = recent(0, "16V6F4", 0);
    said(&skiff, &kept, "@20KSI7");
    let on = tokio::time::timeout(2 * KEEP_EVERY, written.recv()).await;
    let on = on.expect("a keep of two writes what was held back since the last");
    assert_ne!(
        on.expect("the store tells while it stands"),
        here,
        "a keep's writing of what it holds back is under way on its link's own thread, \
         where no end of its link can come amid it"
    );
    withdrawn.store(true, Ordering::Relaxed);
    tokio::time::advance(KEEP_EVERY).await;
    let asked = told_withdrawn.recv().await;
    assert!(
        asked.is_some(),
        "the link is told its membership is withdrawn, amid its keep"
    );

    let early = told_so_far(&mut written);
    assert!(
        early.is_empty(),
        "the link's end began its record of what is held back while its keep's was still \
         being written: {early:?}"
    );
    drop(held);
    let after = tokio::time::timeout(PATIENCE, written.recv()).await;
    assert_eq!(
        after.ok().flatten(),
        Some(here),
        "the link's end writes its record on its link's thread, once its keep's has ended"
    );
    assert!(
        skiff.held_back("kestrel", 0).contains(&kept),
        "the record that stands, the end's, holds the line held back"
    );
}

// A case that hears a keep pass ([`a_keep_heard`]) judges what
// that keep said of all the far end told the link before it. Here
// a keep is under way, its listing of the messages held out at a
// slow disk, as kestrel says a session that lives on skiff, and
// the disk answers as the case next waits. The keep under way
// heard nothing of that session, so it holds none unkept and says
// no count, and it says its machine past whatever the case says
// next: a case that takes the first machine said for its keep's,
// its clock moved on by hand, judges a keep that began before
// kestrel spoke. A link's loop takes one of what is ready, by
// chance, and a read made away from its thread ends when the disk
// likes, so which of a keep and a frame said before it comes first
// is nothing a case may lean on: the keep it hears is one that fell
// due once the link stood idle, all the far end said heard.
#[tokio::test(start_paused = true)]
async fn a_keep_a_case_hears_pass_came_after_all_the_far_end_said_before_it() {
    Memory::pass_reads_here();
    let here = std::thread::current().id();
    let before = crate::lines::said().len();
    let skiff = Memory::default();
    skiff.start_here("16V6F4", json!({"session": "16V6F4"}), true);
    let (_skiff_end, mut far_writing, mut lines) = heard_first_presence_of(&skiff, "16V6F4").await;
    a_keep_heard(&skiff, &mut lines, 0).await;

    let (tell, mut told) = mpsc::unbounded_channel();
    skiff.tell_listings(tell);
    let held = skiff.hold_listings();
    tokio::time::advance(KEEP_EVERY).await;
    // A listing made on this thread passes what holds the keep's.
    while told.recv().await.expect("the store tells while it stands") == here {}
    says(&mut far_writing, &[present("16V6F4")]).await;
    let answers = tokio::spawn(async move { drop(held) });
    a_keep_heard(&skiff, &mut lines, 1).await;
    answers.await.expect("the disk answers");

    let said = said_past(before, "of the presences kestrel said unkept here");
    assert!(
        said.len() == 1 && said[0].contains("the link with kestrel holds 1 of the presences"),
        "the keep heard held the one kestrel said before it unkept, and said so: {:?}",
        crate::lines::said()
    );
}

// Our council 000020 (F6), 11 December 2026: no case held what
// the wait under these cases refuses, so with its count's
// assert gone each passed. Of the five lines three go and two
// are left: a wait for four of them runs out, and its red says
// how many went beside how many were waited for. A line counted
// as often as it went is held by neither case here, since none
// of these lines goes twice (council 000022).
#[tokio::test(start_paused = true)]
#[should_panic(expected = "3 of the 5 watched went, 4 waited for, with each of the 2 left")]
async fn a_catch_ups_wait_for_more_lines_than_go_says_how_many_went() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let kept = dir.path().join(SIBLING.machine);
    let _never = caught_up(&kept, SIBLING, (4, &[1, 3])).await;
}

// And the other refusal: a line that goes is noted as no end's
// by another way, so a wait told it was left runs out and its
// red names it, with as many gone as were waited for.
#[tokio::test(start_paused = true)]
#[should_panic(expected = "as wren's by another way; 3 of the 5 watched went, 3 waited for")]
async fn a_catch_ups_wait_for_a_line_it_left_that_went_names_it_never_noted() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let kept = dir.path().join(SIBLING.machine);
    let _never = caught_up(&kept, SIBLING, (3, &[0])).await;
}

// U30BT9's row (80d6df0d) and our council 000020 (F2, F10, F14,
// F24), 11 December 2026: the case of a session ended and long
// out of reach, in the end's own file, held this until it was
// made to tell an id alone, and then no case did. The two that
// answer to an address are both of a machine long out of reach,
// one saying it ended and one standing. The one that stands
// holds the address by its own word, however long this machine
// has seen its machine gone ([`holds_by_its_word`]), and the
// one that ended beside it takes nothing from that: the line
// under the address is left, as the one under the id is.
#[tokio::test(start_paused = true)]
async fn a_catch_up_leaves_a_line_a_session_long_gone_holds_beside_one_that_ended() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    for far in [SIBLING, HOME] {
        let (skiff, said) = skiff_holding_one_ended_beside("lane-e2", "lane-e1");
        store::out_of_reach(&skiff, "gull", now() - 20 * 60_000, None, i64::MAX);
        // What the case stands on, held before anything is said
        // and again once the link has said what it says: each
        // of gull's two by whether it says it ended, is long
        // out of reach, and holds the address against a
        // worker's word here and by its own word.
        let gulls = || -> Vec<(String, [bool; 4])> {
            (skiff.presences().into_iter())
                .filter(|one| one.elsewhere.as_deref() == Some("gull"))
                .map(|one| {
                    let read = [
                        says_ended(&one.body),
                        long_gone(&one, now()),
                        holds_name(&one, "EBB3D1", now()),
                        holds_by_its_word(&one, "EBB3D1"),
                    ];
                    (one.session, read)
                })
                .collect()
        };
        let paired = [
            ("lane-e1".to_owned(), [true, true, false, false]),
            ("lane-e2".to_owned(), [false, true, false, true]),
        ];
        assert_eq!(
            gulls(),
            paired,
            "{}: gull's two aren't read here as one that ended and one that stands, \
             both long out of reach, the address held by the word of the one that \
             stands alone",
            far.machine
        );
        let kept = dir.path().join(far.machine);
        let (_end, mut lines, _writing) = skiff_linking(&skiff, (&kept, true), far).await;
        let until = (1, far.machine, &[1, 2][..]);
        let went = went_until_left(&skiff, &mut lines, &said, until).await;
        assert_eq!(
            went,
            [0],
            "{}: its own goes, once, and neither the line under the address gull's \
             standing session holds nor the one under the id of the one that ended",
            far.machine
        );
        assert_eq!(
            gulls(),
            paired,
            "{}: gull's two are read so no more once the link has said what it says",
            far.machine
        );
    }
}

// A link's record names each word the last link held back or let
// go within the week, thousands on a busy machine, and a link that
// opens on it holds each to be judged. One that ends in order
// before its first catch-up, as one taken over or dropped as it
// opens does, has judged none and moved none: it leaves the record
// as it stood, each word named, and says none let go.
#[tokio::test]
async fn a_link_that_ends_before_its_first_catch_up_leaves_the_record_it_opened_on_whole() {
    let skiff = Memory::default();
    let handed: BTreeSet<String> = (0..10_000)
        .map(|n| recent(2 * 3_600_000, "TIDE01", n))
        .collect();
    skiff
        .keep_held_back("tern", &handed, 0)
        .expect("a memory store keeps");
    let (skiff_end, far_reading, mut far_writing) =
        skiff_over(skiff.clone(), |connection| connection, None);
    let mut lines = BufReader::new(far_reading).lines();
    says(&mut far_writing, &[Frame::Hello(realm("tern").hello())]).await;
    heard_until(&mut lines, |frame| matches!(frame, Frame::Hello(_))).await;
    drop((lines, far_writing));

    let ended = tokio::time::timeout(PATIENCE, skiff_end).await;
    assert!(
        matches!(ended, Ok(Ok(_))),
        "the link ends as tern leaves it: {ended:?}"
    );
    assert_eq!(
        skiff.held_back("tern", 0),
        handed,
        "the record names each word it named as the link opened"
    );
    assert_eq!(
        crate::lines::said_holding("let go"),
        Vec::<String>::new(),
        "and the end says none let go"
    );
}
