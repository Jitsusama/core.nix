//! The chunks two sides share, and what holds a base got beside its
//! tree, case by case.

use super::*;
use crate::scratch::Scratch;

/// A `/proc` whose process has two threads: one with the children 101,
/// which holds 2048 kB, and 102, which ended, the other with 103,
/// which holds 1024 kB, beside 104, a process that is no child of it.
fn proc_of(test: &str) -> Scratch {
    let proc = Scratch::new(test);
    for (task, children) in [("11", "101 102 "), ("12", "103")] {
        let task = proc.join("self/task").join(task);
        fs::create_dir_all(&task).expect("a task");
        fs::write(task.join("children"), children).expect("its children");
    }
    fs::create_dir_all(proc.join("self/task/13")).expect("a task that lists none");
    for (child, kib) in [("101", 2048), ("103", 1024), ("104", 4096)] {
        fs::create_dir_all(proc.join(child)).expect("a process");
        let status = format!("Name:\tnix\nVmHWM:\t    9999 kB\nVmRSS:\t    {kib} kB\n");
        fs::write(proc.join(child).join("status"), status).expect("its status");
    }
    proc
}

#[test]
fn what_the_children_of_every_thread_hold_is_summed() {
    let proc = proc_of("beside-held");

    assert_eq!(
        held(&proc),
        (2048 + 1024) * 1024,
        "the children's resident sets weren't summed, a child that ended or a process \
         that is no child counted, or one thread's children were missed"
    );
    assert_eq!(
        held(&proc.join("nowhere")),
        0,
        "a /proc that lists no tasks held something"
    );
}

#[test]
fn the_most_held_is_read_once_though_stopped_at_once() {
    let proc = proc_of("beside-most");
    let (stop, stopped) = mpsc::channel::<()>();
    drop(stop);

    assert_eq!(
        most_held(&proc, &stopped),
        (2048 + 1024) * 1024,
        "a reading stopped as it began read nothing, so a base had at once would log \
         no memory held"
    );
}

/// The time a busy host is allowed for what takes a moment: long
/// enough that a place given late was never given.
fn heard<T>(waiting: &Receiver<T>) -> Option<T> {
    let timed = test_pace::Timed::start();
    waiting
        .recv_timeout(timed.allowed(Duration::from_secs(5)))
        .ok()
}

/// A chunk of one side that asks for a place on a thread of its own,
/// the base's where it goes `first`: when it had one, which it gives
/// back at once, or why it had none. A case that waits for it through
/// `heard` fails where the chunk never has a place, and doesn't hang.
fn asking(
    slots: &Arc<Slots>,
    first: bool,
    may_begin: fn() -> bool,
    gone: impl Fn() -> Option<String> + Send + 'static,
) -> Receiver<Result<Instant, String>> {
    let (said, waiting) = mpsc::channel();
    let slots = Arc::clone(slots);
    std::thread::spawn(move || {
        let side = slots.side(first, 1);
        let took = side.take(may_begin, gone).map(|_place| Instant::now());
        let _ = said.send(took);
    });
    waiting
}

/// No word that a side failed.
fn going() -> Option<String> {
    None
}

#[test]
fn a_chunk_waits_for_a_place_the_other_side_leaves() {
    let slots = Arc::new(Slots::of(1));
    let side = slots.side(false, 1);
    let first = side.take(|| true, going).expect("a place");
    let waiting = asking(&slots, false, || true, going);
    // Long enough that a second place given at once would be stamped
    // well before this one is left.
    std::thread::sleep(Duration::from_millis(200));
    let left = Instant::now();
    drop(first);

    let waited = heard(&waiting).map(|took| took.map(|took| took >= left));
    assert_eq!(
        waited,
        Some(Ok(true)),
        "a second chunk began while the one place was taken, or never began"
    );
    assert!(
        side.take(|| true, going).is_ok(),
        "a place given back as its chunk ended wasn't there to take"
    );
}

#[test]
fn while_no_further_chunk_may_begin_the_two_sides_keep_one_going() {
    let slots = Arc::new(Slots::of(8));
    let side = slots.side(false, 2);
    let stalled = || false;
    let only = side.take(stalled, going).expect("the one chunk sure to go");
    let waiting = asking(&slots, false, stalled, going);
    // Long enough that a second place given through the stall would
    // be stamped well before the first is left.
    std::thread::sleep(Duration::from_millis(200));
    let left = Instant::now();
    drop(only);

    let waited = heard(&waiting).map(|took| took.map(|took| took >= left));
    assert_eq!(
        waited,
        Some(Ok(true)),
        "a second chunk began through a stall with one under way, or none began once \
         that one ended"
    );
    let first = side.take(stalled, going).expect("the one chunk sure to go");
    assert!(
        side.take(|| true, going).is_ok(),
        "a further chunk had no place though memory stalled no longer"
    );
    drop(first);
}

#[test]
fn slots_given_up_give_no_place_to_one_that_asks_or_waits() {
    let slots = Arc::new(Slots::of(1));
    let side = slots.side(false, 1);
    let taken = side.take(|| true, going).expect("a place");
    let waiting = asking(&slots, false, || true, going);
    // The other side is let reach its wait, though the case holds
    // either way: given up first, it is refused as it asks.
    std::thread::sleep(Duration::from_millis(100));
    slots.ended(false);
    // The place is left only now, so a waiter the giving up didn't
    // refuse takes it.
    drop(taken);

    assert_eq!(
        heard(&waiting).map(|took| took.map(|_| ())),
        Some(Err(GIVEN_UP.to_owned())),
        "a chunk that waited as the slots were given up wasn't told so"
    );
    assert_eq!(
        side.take(|| true, going).map(|_place| ()),
        Err(GIVEN_UP.to_owned()),
        "a place was given after the slots were given up"
    );
}

// A base is kept behind a lock that every other run with that base
// waits on, taken before its evaluation begins. Its chunks took a
// place as any chunk did, whichever asked first, so beside a tree of
// many chunks the base went at about half its width, its lock held
// the while: longer than a run that got its base first held it.
#[test]
fn the_trees_side_takes_no_place_while_a_chunk_of_the_bases_has_yet_to_begin() {
    let slots = Arc::new(Slots::of(2));
    let base = slots.side(true, 2);
    let one = base.take(|| true, going).expect("the base's first chunk");
    // A place is free, and the base's second chunk hasn't asked yet.
    let waiting = asking(&slots, false, || true, going);
    // Long enough that a place the tree took at once would be stamped
    // well before the base's is left.
    std::thread::sleep(Duration::from_millis(200));
    // The base's second place is kept until the tree's side has its:
    // given back at once, the tree's side could take it before the
    // moment below was read, and the case failed for a busy host.
    let two = base.take(|| true, going);
    let left = Instant::now();
    drop(one);

    let waited = heard(&waiting).map(|took| took.map(|took| took >= left));
    assert_eq!(
        (two.is_ok(), waited),
        (true, Some(Ok(true))),
        "a chunk of the tree's took the place the base's second chunk had yet to ask \
         for, or had none once each of the base's had begun"
    );
    drop(two);
    // A base that ends with chunks it never began, as one that failed
    // does, holds the tree back no longer.
    drop(slots.side(true, 3));
    assert!(
        matches!(heard(&asking(&slots, false, || true, going)), Some(Ok(_))),
        "the tree's side had no place once the base's was done with its chunks"
    );
}

// The base's chunks had first call only once they were counted, after
// its thread had its lock and its names: until then the tree's side
// filled every place, and the base held the lock every other run with
// that base waits on for as long as a chunk of the tree's took. And a
// chunk of the base's that failed left its place to the tree's side,
// which began chunks for a run whose base had failed until the base's
// thread ended. The base's side is owed first call through both.
#[test]
fn the_trees_side_takes_no_place_while_the_base_is_owed_first_call() {
    let slots = Arc::new(Slots::of(2));
    // Owed as the base's thread begins its names, until its chunks
    // are counted and have begun.
    slots.owe();
    let waiting = asking(&slots, false, || true, going);
    std::thread::sleep(Duration::from_millis(200));
    let counted = Instant::now();
    let base = slots.side(true, 1);
    let one = base.take(|| true, going).expect("the base's chunk");
    assert_eq!(
        heard(&waiting).map(|took| took.map(|took| took >= counted)),
        Some(Ok(true)),
        "the tree's side took a place before the base's chunks were counted, or had \
         none once each had begun"
    );
    // Owed as a chunk of the base's fails, until its thread ends.
    base.failed();
    drop(one);
    drop(base);
    let waiting = asking(&slots, false, || true, going);
    std::thread::sleep(Duration::from_millis(200));
    slots.ended(false);
    assert_eq!(
        heard(&waiting).map(|took| took.map(|_| ())),
        Some(Err(GIVEN_UP.to_owned())),
        "the tree's side began a chunk in the place a failed chunk of the base's left"
    );
    // And owed no longer once the base's thread ends with its base.
    let slots = Arc::new(Slots::of(2));
    slots.owe();
    let waiting = asking(&slots, false, || true, going);
    std::thread::sleep(Duration::from_millis(200));
    let ended = Instant::now();
    slots.ended(true);
    assert_eq!(
        heard(&waiting).map(|took| took.map(|took| took >= ended)),
        Some(Ok(true)),
        "the tree's side took a place the base was owed, or had none once the base's \
         thread had ended with its base"
    );
}

// A base whose run was carried from an earlier head is evaluated whole
// again, on the same thread, where a chunk of what main moved failed
// (`alone::past`). Counting that try's chunks ended what the failure
// owed the base's side, so once each had begun the tree's side took
// places again: beside a base that had failed once already, on a
// machine that had just killed an evaluation. It takes none until the
// base's thread has ended.
#[test]
fn the_trees_side_waits_out_a_base_tried_again_once_a_chunk_of_its_failed() {
    let slots = Arc::new(Slots::of(2));
    let base = slots.side(true, 1);
    let one = base.take(|| true, going).expect("the base's chunk");
    base.failed();
    drop(one);
    drop(base);
    let again = slots.side(true, 1);
    let begun = again
        .take(|| true, going)
        .expect("the base's chunk, tried again");
    let waiting = asking(&slots, false, || true, going);
    std::thread::sleep(Duration::from_millis(200));
    let ended = Instant::now();
    drop(begun);
    drop(again);
    slots.ended(true);
    assert_eq!(
        heard(&waiting).map(|took| took.map(|took| took >= ended)),
        Some(Ok(true)),
        "the tree's side took a place while a base that had failed was tried again, or \
         had none once the base's thread had ended with its base"
    );
}

// Only a failed chunk of the base's holds the tree's side back until
// the base's thread has ended. One of the tree's own holds no place
// from its side: its chunks are told of it themselves, by what each
// asks with.
#[test]
fn a_failed_chunk_of_the_trees_holds_no_place_back_from_its_side() {
    let slots = Arc::new(Slots::of(2));
    let tree = slots.side(false, 1);
    tree.failed();
    drop(tree);
    let waiting = asking(&slots, false, || true, going);
    assert_eq!(
        heard(&waiting).map(|took| took.is_ok()),
        Some(true),
        "a chunk of the tree's had no place once another of its own had failed, though \
         no base's thread held it back"
    );
}

// A worker takes its chunk and then waits for a place. Once another
// chunk of its side failed it still had its place in turn and
// evaluated, for a side that had failed already: on a machine that
// had just killed an evaluation for memory, as many more began as
// waited. A chunk that waits is told, and has the failure's words.
#[test]
fn a_chunk_that_asks_or_waits_as_its_side_fails_has_no_place() {
    let slots = Arc::new(Slots::of(1));
    let side = slots.side(false, 2);
    let killed = || Some("a chunk was killed".to_owned());
    assert_eq!(
        side.take(|| true, killed).map(|_place| ()),
        Err("a chunk was killed".to_owned()),
        "a chunk that asked once its side had failed was given a place"
    );
    let taken = side.take(|| true, going).expect("a place");
    let failed = Arc::new(Mutex::new(None));
    let told = Arc::clone(&failed);
    let gone = move || told.lock().expect("what failed").clone();
    let waiting = asking(&slots, false, || true, gone);
    // The chunk is let reach its wait, though the case holds either
    // way: told first, it is refused as it asks.
    std::thread::sleep(Duration::from_millis(100));
    *failed.lock().expect("what failed") = Some("a chunk was killed".to_owned());
    // The place is left only now, as the chunk that failed leaves its.
    drop(taken);

    assert_eq!(
        heard(&waiting).map(|took| took.map(|_| ())),
        Some(Err("a chunk was killed".to_owned())),
        "a chunk that waited as another of its side failed took the place it left"
    );
}

// A base's thread gave the places up where its base failed, and one
// that panicked passed that by: the tree evaluated every chunk it
// had, and the run said the panic only then.
#[test]
fn a_bases_thread_that_ends_without_its_base_gives_the_places_up() {
    for panics in [false, true] {
        let slots = Slots::of(2);
        let ended = std::thread::scope(|scope| {
            let ending = scope.spawn(|| {
                let _ending = Ending::of(&slots);
                assert!(!panics, "the base's thread panics, as this case has it");
            });
            ending.join().is_ok()
        });
        let side = slots.side(false, 1);
        assert_eq!(
            (ended, side.take(|| true, going).map(|_place| ())),
            (!panics, Err(GIVEN_UP.to_owned())),
            "a base's thread that ended without its base, by a panic where {panics} \
             says so, left the tree its places"
        );
    }
    let slots = Slots::of(2);
    let mut ending = Ending::of(&slots);
    ending.had = true;
    drop(ending);
    assert!(
        slots.side(false, 1).take(|| true, going).is_ok(),
        "a base's thread that ended with its base gave the places up"
    );
}
