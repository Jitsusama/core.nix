//! That a maker's word and a node's own acts move a make once
//! between them. A start said beside what keeps a make linked is
//! owed one dial, and only where that keeper's dial says the machine
//! stopped within a minute; and the maker's program says each act it
//! did, a start or a release the node asked of it among them, which
//! must dial nothing more and write the book no second time.

use super::*;

/// What is sent to be dialled once what keeps `made` linked ends
/// on a dial that says the machine stopped.
async fn dialled_as_its_keeper_hears_stopped(
    shared: &Shared<Memory>,
    made: &Made,
    dialled: &mut Dialled,
) -> Vec<String> {
    let (dial, keeping) = (shared.book_for(made), shared.keeping(made));
    let said_stopped = async { Linked::Stopped("mycelium-stopped: it is TERMINATED".to_owned()) };
    let unwanted = Arc::new(Notify::new());
    let kept = keep_made(dial, made.clone(), keeping, unwanted, said_stopped);
    tokio::time::timeout(PATIENCE, kept)
        .await
        .expect("its keeper ends");
    sent_to_dial(dialled)
}

#[tokio::test]
async fn a_start_said_beside_a_keeper_links_the_make_once_more_where_its_dial_says_stopped() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (shared, mut dialled) = made_and_heard(dir.path(), &[("tern", "ASKER1")]);
    let tern = make_of("tern", "ASKER1");
    let started = maker_says(&shared, ("tern-place", "started", BY), "").await;
    assert_eq!(
        started,
        Ok((
            true,
            "tern has a link kept, which dials it as its wait ends, 60 s at the most where it \
             linked ever and 600 s where it never has, and once more where a dial of its says \
             it stopped within 60 s of this word"
                .to_owned()
        )),
        "what keeps it linked dials it"
    );
    assert_eq!(
        sent_to_dial(&mut dialled),
        Vec::<String>::new(),
        "so the word itself dials nothing"
    );
    // A dial of that keeper begun before the start ended says the
    // machine stopped, which ends the keeper for good.
    let (dial, keeping) = (shared.book_for(&tern), shared.keeping(&tern));
    let said_stopped = async { Linked::Stopped("mycelium-stopped: tern is TERMINATED".to_owned()) };
    let kept = keep_made(
        dial,
        tern.clone(),
        keeping,
        Arc::new(Notify::new()),
        said_stopped,
    );
    tokio::time::timeout(PATIENCE, kept)
        .await
        .expect("its keeper ends");
    assert_eq!(
        sent_to_dial(&mut dialled),
        ["tern"],
        "the make is linked once more"
    );
    // The dial that brings says it stopped again: no word stands for it.
    let (dial, keeping) = (shared.book_for(&tern), shared.keeping(&tern));
    let said_stopped = async { Linked::Stopped("mycelium-stopped: tern is TERMINATED".to_owned()) };
    let kept = keep_made(dial, tern, keeping, Arc::new(Notify::new()), said_stopped);
    tokio::time::timeout(PATIENCE, kept)
        .await
        .expect("its keeper ends");
    assert_eq!(
        sent_to_dial(&mut dialled),
        Vec::<String>::new(),
        "once, and not again"
    );
}

// A start said beside a keeper stands for the dial that keeper had
// begun: a stop said after it, or a minute gone, and a dial that
// says the machine stopped is the machine's own state.
#[tokio::test(start_paused = true)]
async fn a_start_said_beside_a_keeper_stands_a_minute_and_until_a_stop_is_said() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let made = [("tern", "ASKER1"), ("wren", "ASKER1"), ("gull", "ASKER1")];
    let (shared, mut dialled) = made_and_heard(dir.path(), &made);
    let started = |place: &'static str| maker_says(&shared, (place, "started", BY), "");
    let beside = |answered: Result<(bool, String), String>| {
        answered.is_ok_and(|(kept, words)| kept && words.contains(" has a link kept, "))
    };
    assert!(beside(started("tern-place").await), "tern's keeper runs");
    let stopped = maker_says(&shared, ("tern-place", "stopped", BY), "").await;
    assert!(
        matches!(stopped, Ok((true, _))),
        "then it is said stopped: {stopped:?}"
    );
    let tern = make_of("tern", "ASKER1");
    assert_eq!(
        dialled_as_its_keeper_hears_stopped(&shared, &tern, &mut dialled).await,
        Vec::<String>::new(),
        "a stop said after the start takes the start back"
    );
    assert!(beside(started("wren-place").await), "wren's keeper runs");
    tokio::time::advance(REDIAL_MOST + Duration::from_secs(1)).await;
    let wren = make_of("wren", "ASKER1");
    assert_eq!(
        dialled_as_its_keeper_hears_stopped(&shared, &wren, &mut dialled).await,
        Vec::<String>::new(),
        "a start said more than a minute before the dial's word stands for nothing"
    );
    assert!(beside(started("gull-place").await), "gull's keeper runs");
    assert_eq!(starts_kept(&shared), 1, "its start is kept beside it");
    // A later make of gull's name is booked at another place, and
    // the older make's keeper then hears its machine stopped.
    let gull = make_of("gull", "ASKER1");
    let (dial, keeping) = (shared.book_for(&gull), shared.keeping(&gull));
    let mut later = make_of("gull", "ASKER1");
    later.place = "gull-later".to_owned();
    shared.book_for(&later);
    let said_stopped = async { Linked::Stopped("mycelium-stopped: it is TERMINATED".to_owned()) };
    let kept = keep_made(dial, gull, keeping, Arc::new(Notify::new()), said_stopped);
    tokio::time::timeout(PATIENCE, kept)
        .await
        .expect("its keeper ends");
    assert!(
        sent_to_dial(&mut dialled).is_empty(),
        "a start said of a make that a later one stands over is owed no dial"
    );
    assert_eq!(
        starts_kept(&shared),
        0,
        "and no start outlasts the keeper it was said beside"
    );
}

// A node asks a make's provider to start it for a start that would
// go there, and the provider's program says the start it did as any:
// said while that asking is unanswered, or as its dial is on its
// way, the word must dial nothing more.
#[tokio::test]
async fn a_start_said_of_a_make_this_node_is_itself_starting_dials_nothing_more() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (shared, mut dialled) = made_and_heard(dir.path(), &[("tern", "ASKER1")]);
    let tern = make_of("tern", "ASKER1");
    shared.unbook(&tern);
    let (answers, asking) = watch::channel(None);
    asking_begun(&shared, &tern, asking);
    let unanswered = maker_says(&shared, ("tern-place", "started", BY), "").await;
    assert_eq!(
        unanswered,
        Ok((
            true,
            "tern is being started by an asking of this node's, which dials it once it \
             ends, well or not, so it is dialled once and not twice"
                .to_owned()
        )),
        "the asking dials it"
    );
    assert!(
        sent_to_dial(&mut dialled).is_empty(),
        "and the word doesn't"
    );
    // The asking ended well, its dial said the machine stopped again
    // and what kept it linked ended: a start said now is a new one.
    answers.send_replace(Some((Ok(()), tokio::time::Instant::now())));
    let anew = maker_says(&shared, ("tern-place", "started", BY), "").await;
    assert_eq!(
        anew,
        Ok((true, "tern is dialled now".to_owned())),
        "an asking that ended stands for no word"
    );
    assert_eq!(sent_to_dial(&mut dialled), ["tern"], "so it is dialled");
}

#[tokio::test]
async fn a_make_this_node_started_again_is_marked_as_dialled_until_it_is_booked() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, mut dials) = skiff_with_osprey_stopped(dir.path(), "exit 0");
    let standing = skiff.book.standing().expect("the book reads").made;
    let osprey = standing.first().expect("osprey's make stands").clone();
    let provider = osprey.provider.clone();
    let mut asked = skiff.started_again(&osprey, provider, "ASKER1".to_owned());
    let well = {
        let answered = tokio::time::timeout(PATIENCE, asked.wait_for(Option::is_some)).await;
        matches!(answered, Ok(Ok(ref ended)) if matches!(**ended, Some((Ok(()), _))))
    };
    assert!(well, "its provider started it");
    let said = (osprey.place.as_str(), "started", BY);
    assert_eq!(
        maker_says(&skiff, said, "").await,
        Ok((
            true,
            "osprey is being dialled already, so it is dialled once and not twice".to_owned()
        )),
        "the asking's own dial is on its way"
    );
    let dialled: Vec<String> = std::iter::from_fn(|| dials.try_recv().ok())
        .map(|(made, _)| made.machine)
        .collect();
    assert_eq!(dialled, ["osprey"], "so it is dialled once");
    skiff.book_for(&osprey);
    assert_eq!(
        maker_says(&skiff, said, "").await,
        Ok((
            true,
            "osprey has a link kept, which dials it as its wait ends, 60 s at the most where \
             it linked ever and 600 s where it never has, and once more where a dial of its \
             says it stopped within 60 s of this word"
                .to_owned()
        )),
        "booked, its mark is gone and what keeps it linked dials it"
    );
}

// The asking may end refused though the machine runs, as where its
// provider refuses one it is starting already: a start its maker
// said meanwhile is then the only word that it runs, so the asking
// dials the make as it ends.
#[tokio::test]
async fn a_start_said_while_this_node_asks_for_it_is_dialled_though_that_asking_is_refused() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let let_end = dir.path().join("let-end");
    let ends = ends_once_let(&let_end, 1);
    let (skiff, mut dials) = skiff_with_osprey_stopped(dir.path(), &ends);
    let standing = skiff.book.standing().expect("the book reads").made;
    let osprey = standing.first().expect("osprey's make stands").clone();
    let provider = osprey.provider.clone();
    let mut asked = skiff.started_again(&osprey, provider, "ASKER1".to_owned());
    assert_eq!(
        maker_says(&skiff, (osprey.place.as_str(), "started", BY), "").await,
        Ok((
            true,
            "osprey is being started by an asking of this node's, which dials it once it \
             ends, well or not, so it is dialled once and not twice"
                .to_owned()
        )),
        "the asking is unanswered"
    );
    assert!(dials.try_recv().is_err(), "and the word dials nothing");
    fs::write(&let_end, "").expect("the provider is let end");
    let refused = {
        let answered = tokio::time::timeout(PATIENCE, asked.wait_for(Option::is_some)).await;
        matches!(answered, Ok(Ok(ref ended)) if matches!(**ended, Some((Err(_), _))))
    };
    assert!(refused, "its provider refused the start");
    let dialled: Vec<String> = std::iter::from_fn(|| dials.try_recv().ok())
        .map(|(made, _)| made.machine)
        .collect();
    assert_eq!(dialled, ["osprey"], "and the make is dialled, once");
    assert_eq!(
        starts_kept(&skiff),
        0,
        "the word kept beside the asking is spent"
    );
}

// What keeps a make linked lets it go by asking its provider to
// release it, then writes the book; the provider's program says the
// release it did as any, while the keeper waits on it, and a start
// said then must link no second keeper beside the release.
#[tokio::test(start_paused = true)]
async fn a_word_said_of_a_make_this_node_is_letting_go_is_left_to_its_keeper() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (shared, mut dialled) = made_and_heard(dir.path(), &[("tern", "ASKER1")]);
    let tern = make_of("tern", "ASKER1");
    let (dial, keeping) = (shared.book_for(&tern), shared.keeping(&tern));
    let gone = async { Linked::Gone("mycelium-gone: tern no longer exists".to_owned()) };
    let unwanted = Arc::new(Notify::new());
    let keeper = tokio::spawn(keep_made(dial, tern, keeping, unwanted, gone));
    // Its provider is no program, so the keeper waits between its
    // asks to release, the clock standing still while this case runs.
    for _ in 0..10_000 {
        if shared.store.left_at("tern").is_some() {
            break;
        }
        tokio::task::yield_now().await;
    }
    assert!(
        shared.store.left_at("tern").is_some(),
        "its keeper says tern left before it asks the provider"
    );
    let released = maker_says(&shared, ("tern-place", "released", BY), made::PERSON).await;
    assert_eq!(
        released,
        Ok((
            false,
            "this node is letting tern go itself and writes the book as its provider answers, \
             so nothing more is kept now"
                .to_owned()
        )),
        "the keeper writes the book"
    );
    assert_eq!(
        maker_says(&shared, ("tern-place", "started", BY), "").await,
        Ok((
            false,
            "this node is letting tern go itself and writes the book as its provider answers, \
             so it is dialled no more"
                .to_owned()
        )),
        "a start is left to it too"
    );
    assert!(
        sent_to_dial(&mut dialled).is_empty(),
        "and nothing is dialled beside the release"
    );
    tokio::time::timeout(PATIENCE, keeper)
        .await
        .expect("its keeper ends")
        .expect("its keeper ends well");
    let book = fs::read_to_string(dir.path().join("made.jsonl")).expect("the book reads");
    assert_eq!(
        book.matches("\"released\"").count(),
        1,
        "the book says it once, in the keeper's words: {book}"
    );
    assert!(
        !book.contains("its maker says"),
        "and not in the maker's: {book}"
    );
    let after = maker_says(&shared, ("tern-place", "released", BY), made::PERSON).await;
    assert_eq!(
        after,
        Ok((
            false,
            "the make at \"tern-place\" is released already, so nothing more is kept".to_owned()
        )),
        "the keeper ended, a word finds the make released"
    );
}

// What keeps a make linked ends too where nothing names its machine,
// and the book keeps the make standing: no keeper writes the book's
// line of it, so a release said after is the maker's to have kept.
#[tokio::test]
async fn a_release_said_once_a_keeper_ended_and_left_the_make_standing_is_kept() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (shared, _dialled) = made_and_heard(dir.path(), &[("tern", "ASKER1")]);
    let tern = make_of("tern", "ASKER1");
    let (dial, keeping) = (shared.book_for(&tern), shared.keeping(&tern));
    let unnamed = async { Linked::Unnamed };
    let kept = keep_made(dial, tern, keeping, Arc::new(Notify::new()), unnamed);
    tokio::time::timeout(PATIENCE, kept)
        .await
        .expect("its keeper ends");
    assert_eq!(
        maker_says(&shared, ("tern-place", "released", BY), made::PERSON).await,
        Ok((true, "tern was let go, and the book says so".to_owned())),
        "the keeper gone, the word writes the book"
    );
}

#[test]
fn a_starting_node_answers_the_place_of_each_make_it_sends_to_be_dialled() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let book = Book::at(dir.path().join("made.jsonl")).of_realm("work");
    book.made(&make_of("tern", "ASKER1"))
        .expect("the make is kept");
    let mut ended = make_of("wren", "ASKER1");
    ended.until = jiff::Timestamp::now() - jiff::SignedDuration::from_mins(1);
    book.made(&ended).expect("the make is kept");
    let (to_dial, mut dialled) = mpsc::unbounded_channel();
    assert_eq!(
        marks_sent(&book, &to_dial),
        [("tern".to_owned(), "tern-place".to_owned())],
        "the one it links again, and not the one whose time is up"
    );
    assert_eq!(sent_to_dial(&mut dialled), ["tern"], "which it sends");
}

/// Whether `asked`, an asking of a make's provider to start it, ended
/// well within the cases' patience.
async fn started_well(asked: &mut StartedAgain) -> bool {
    let answered = tokio::time::timeout(PATIENCE, asked.wait_for(Option::is_some)).await;
    matches!(answered, Ok(Ok(ref ended)) if matches!(**ended, Some((Ok(()), _))))
}

// A maker's stop is kept while what keeps the make linked waits to
// dial again, so the machine reads stopped beside a keeper, and a
// start that only its being stopped keeps off has this node ask its
// provider to start it: the make must have its one keeper still.
#[tokio::test]
async fn a_make_this_node_started_again_beside_its_keeper_is_left_to_that_keeper() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, mut dials) = skiff_with_osprey_stopped(dir.path(), "exit 0");
    let standing = skiff.book.standing().expect("the book reads").made;
    let osprey = standing.first().expect("osprey's make stands").clone();
    skiff.book_for(&osprey);
    let provider = osprey.provider.clone();
    let mut asked = skiff.started_again(&osprey, provider, "ASKER1".to_owned());
    assert!(started_well(&mut asked).await, "its provider started it");
    assert!(
        sent_to_dial(&mut dials).is_empty(),
        "what keeps it linked dials it, and no second keeper is sent for"
    );
    assert_eq!(
        starts_kept(&skiff),
        1,
        "the start is kept beside that keeper, owed a dial where its own says stopped"
    );
    assert_eq!(
        crate::lines::said_holding(
            "osprey has a link kept, which dials it as its wait ends, 60 s at the most where \
             it linked ever and 600 s where it never has, so nothing dials it beside that"
        )
        .len(),
        1,
        "and the log says how long that keeper may wait, in numbers"
    );
}

// The dial a start said beside a keeper is owed reads stopped until
// its link comes, so a start placed then has this node ask the
// provider too: the make on its way is dialled by that one dial.
#[tokio::test]
async fn a_make_this_node_started_again_as_a_dial_of_it_is_on_its_way_is_dialled_once() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, mut dials) = skiff_with_osprey_stopped(dir.path(), "exit 0");
    let standing = skiff.book.standing().expect("the book reads").made;
    let osprey = standing.first().expect("osprey's make stands").clone();
    skiff.dial_made(osprey.clone(), Arc::new(Notify::new()));
    assert_eq!(sent_to_dial(&mut dials), ["osprey"], "a dial is on its way");
    let provider = osprey.provider.clone();
    let mut asked = skiff.started_again(&osprey, provider, "ASKER1".to_owned());
    assert!(started_well(&mut asked).await, "its provider started it");
    assert!(
        sent_to_dial(&mut dials).is_empty(),
        "it is dialled once and not twice"
    );
}

// What keeps a make linked says, as it ends on a stop, that the make
// isn't dialled again until the node starts again: said of one it
// has just had linked once more, the log would say two things.
#[tokio::test]
async fn a_make_linked_once_more_is_not_said_to_wait_for_the_nodes_next_start() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (shared, mut dialled) = made_and_heard(dir.path(), &[("tern", "ASKER1")]);
    let tern = make_of("tern", "ASKER1");
    let started = maker_says(&shared, ("tern-place", "started", BY), "").await;
    assert!(
        started.is_ok_and(|(kept, _)| kept),
        "kept beside what keeps it linked"
    );
    assert_eq!(
        dialled_as_its_keeper_hears_stopped(&shared, &tern, &mut dialled).await,
        ["tern"],
        "it is dialled once more"
    );
    assert_eq!(
        crate::lines::said_holding("so it is linked once more").len(),
        1,
        "the log says so"
    );
    assert_eq!(
        crate::lines::said_holding("tern isn't dialled again until the node starts again"),
        Vec::<String>::new(),
        "and doesn't say it waits for the node's next start"
    );
}

/// A node on skiff whose provider starts a machine well, what it
/// sends to be dialled, and osprey's make, which its book holds
/// standing and its provider stopped.
fn skiff_and_stopped_osprey(dir: &Path) -> (Shared<Memory>, Dialled, Made) {
    let (skiff, dials) = skiff_with_osprey_stopped(dir, "exit 0");
    let standing = skiff.book.standing().expect("the book reads").made;
    let osprey = standing.first().expect("osprey's make stands").clone();
    (skiff, dials, osprey)
}

/// Whether `skiff`'s asking of `osprey`'s provider to start it,
/// begun here, ended well.
async fn started_again_well(skiff: &Shared<Memory>, osprey: &Made) -> bool {
    let provider = osprey.provider.clone();
    let mut asked = skiff.started_again(osprey, provider, "ASKER1".to_owned());
    started_well(&mut asked).await
}

// What keeps a make linked unbooks it as it lets it go and then
// waits on its provider, so an asking of this node's that ends well
// meanwhile finds nothing keeping the make: it must dial none.
#[tokio::test]
async fn a_make_this_node_started_again_as_its_keeper_lets_it_go_is_dialled_no_more() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, mut dials, osprey) = skiff_and_stopped_osprey(dir.path());
    skiff.keeper_leaves(&osprey, jiff::Timestamp::now(), &mut || ());
    assert!(
        started_again_well(&skiff, &osprey).await,
        "its provider started it"
    );
    assert_eq!(
        sent_to_dial(&mut dials),
        Vec::<String>::new(),
        "nothing is dialled beside the release"
    );
    assert_eq!(
        crate::lines::said_holding("osprey is being let go by this node, so it is dialled no more")
            .len(),
        1,
        "and the log says why"
    );
}

// A dial on its way is marked until the node's loop books it, and
// what keeps the make linked takes the booking as it ends on a stop:
// started again after both, nothing stands for the make.
#[tokio::test]
async fn a_make_booked_and_unbooked_since_its_dial_is_dialled_as_this_node_starts_it_again() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, mut dials, osprey) = skiff_and_stopped_osprey(dir.path());
    skiff.dial_made(osprey.clone(), Arc::new(Notify::new()));
    assert_eq!(sent_to_dial(&mut dials), ["osprey"], "a dial is on its way");
    skiff.book_for(&osprey);
    skiff.unbook(&osprey);
    assert!(
        started_again_well(&skiff, &osprey).await,
        "its provider started it"
    );
    assert_eq!(
        sent_to_dial(&mut dials),
        ["osprey"],
        "booked, its mark went, so the make is dialled"
    );
}

// A later make of the name booked at another place has the name, as
// where its maker says a start of the older one: dialled, the older
// make would take the booking from what keeps the later one linked.
#[tokio::test]
async fn a_make_this_node_started_again_under_a_later_one_of_its_name_is_dialled_no_more() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, mut dials, osprey) = skiff_and_stopped_osprey(dir.path());
    let mut later = osprey.clone();
    later.place = "osprey-later".to_owned();
    skiff.book_for(&later);
    assert!(
        started_again_well(&skiff, &osprey).await,
        "its provider started it"
    );
    assert_eq!(
        sent_to_dial(&mut dials),
        Vec::<String>::new(),
        "the name is the later make's, so the older is dialled no more"
    );
    assert_eq!(
        crate::lines::said_holding(
            "another make of osprey is booked at another place, so the one this node \
             started again is dialled no more"
        )
        .len(),
        1,
        "and the log says why"
    );
    assert_eq!(
        starts_kept(&skiff),
        0,
        "with no start kept beside a keeper that isn't its own"
    );
}

// What keeps a make linked ends on a stop with no start owed a
// dial, and says the make waits; as it does of an older make a
// later one of its name is booked over.
#[tokio::test]
async fn a_make_its_keeper_hears_stopped_is_said_to_wait_for_the_nodes_next_start() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let made = [("tern", "ASKER1"), ("gull", "ASKER1")];
    let (shared, mut dialled) = made_and_heard(dir.path(), &made);
    let waits = |name: &str| {
        let line = format!("{name} isn't dialled again until the node starts again");
        crate::lines::said_holding(&line).len()
    };
    let tern = make_of("tern", "ASKER1");
    assert!(
        dialled_as_its_keeper_hears_stopped(&shared, &tern, &mut dialled)
            .await
            .is_empty(),
        "no start is owed a dial"
    );
    assert_eq!(waits("tern"), 1, "so the log says tern waits");
    let gull = make_of("gull", "ASKER1");
    let (dial, keeping) = (shared.book_for(&gull), shared.keeping(&gull));
    let mut later = make_of("gull", "ASKER1");
    later.place = "gull-later".to_owned();
    shared.book_for(&later);
    let said_stopped = async { Linked::Stopped("mycelium-stopped: it is TERMINATED".to_owned()) };
    let kept = keep_made(dial, gull, keeping, Arc::new(Notify::new()), said_stopped);
    tokio::time::timeout(PATIENCE, kept)
        .await
        .expect("its keeper ends");
    assert_eq!(
        waits("gull"),
        1,
        "and says so of a make a later one of its name is booked over"
    );
}

// A start this node had the provider do is owed the dial a maker's
// word of a start is: left to what keeps the make linked, it has
// the make linked once more where that keeper hears it stopped.
#[tokio::test]
async fn a_make_this_node_started_again_beside_its_keeper_is_linked_once_more_on_a_stop() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, mut dials, osprey) = skiff_and_stopped_osprey(dir.path());
    skiff.book_for(&osprey);
    assert!(
        started_again_well(&skiff, &osprey).await,
        "its provider started it"
    );
    assert_eq!(
        dialled_as_its_keeper_hears_stopped(&skiff, &osprey, &mut dials).await,
        ["osprey"],
        "it is dialled once more"
    );
    assert_eq!(
        crate::lines::said_holding(
            "osprey was started within 60 s of a dial that says it stopped, so it is linked \
             once more"
        )
        .len(),
        1,
        "and the log says so, and inside what time"
    );
}

/// How `asked`, an asking of a make's provider to start it, ended
/// within the cases' patience: well or refused, and neither where
/// it didn't end.
async fn start_ended(asked: &mut StartedAgain) -> Option<bool> {
    let answered = tokio::time::timeout(PATIENCE, asked.wait_for(Option::is_some)).await;
    let ended = answered.ok()?.ok()?;
    ended.as_ref().map(|(answer, _)| answer.is_ok())
}

// A start kept beside what keeps a make linked is that keeper's to
// spend, as its own dial says the machine stopped: an asking of this
// node's that its provider refuses reads it as no word said while
// it asked, so nothing dials the make beside its keeper.
#[tokio::test]
async fn an_asking_refused_beside_a_start_kept_beside_a_keeper_dials_nothing() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, mut dials, osprey) = skiff_and_stopped_osprey(dir.path());
    skiff.book_for(&osprey);
    let said = maker_says(&skiff, (osprey.place.as_str(), "started", BY), "").await;
    assert!(
        matches!(said, Ok((true, _))),
        "a start said beside its keeper is kept: {said:?}"
    );
    let beside = start_kept(&skiff, &osprey);
    assert!(
        matches!(beside, Some(crate::node::made_said::StartSaid::Beside(_))),
        "kept as said beside that keeper: {beside:?}"
    );
    let none = dir.path().join("no-program").display().to_string();
    let mut asked = skiff.started_again(&osprey, none, "ASKER1".to_owned());
    assert_eq!(
        start_ended(&mut asked).await,
        Some(false),
        "a provider that is no program refuses the start"
    );
    assert_eq!(
        sent_to_dial(&mut dials),
        Vec::<String>::new(),
        "nothing dials the make beside its keeper"
    );
    assert_eq!(
        crate::lines::said_holding("but its maker said it started meanwhile"),
        Vec::<String>::new(),
        "the start kept beside the keeper is no word said while this asked"
    );
    assert_eq!(
        crate::lines::said_holding("osprey wasn't started again: ").len(),
        1,
        "and the log says the start was refused"
    );
    assert_eq!(
        start_kept(&skiff, &osprey),
        beside,
        "the start kept beside the keeper is that keeper's to spend still, its moment the same"
    );
}

// An asking's place is kept under its machine's name while the
// asking stands, to tell a word of its make from one of another
// make of the name: spent, it must leave no place behind.
#[tokio::test]
async fn an_asking_spent_leaves_no_place_kept_under_its_machines_name() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, _dials, osprey) = skiff_and_stopped_osprey(dir.path());
    let provider = osprey.provider.clone();
    let mut asked = skiff.started_again(&osprey, provider, "ASKER1".to_owned());
    assert_eq!(
        asking_of(&skiff, "osprey").as_deref(),
        Some(osprey.place.as_str()),
        "an asking begun is kept as being of its make's place"
    );
    assert_eq!(
        start_ended(&mut asked).await,
        Some(true),
        "its provider started it"
    );
    skiff.spent("osprey", &asked);
    assert_eq!(
        asking_of(&skiff, "osprey"),
        None,
        "spent, the asking keeps no place under the name"
    );
}

// A stop is taken from any asker, and takes a start kept beside
// what keeps the make linked, this node's own as a maker's: that
// keeper's dial then owes none, and the machine waits for the next
// start to ask its provider.
#[tokio::test]
async fn a_stop_said_by_any_asker_takes_the_start_this_node_had_kept_beside_a_keeper() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, mut dials, osprey) = skiff_and_stopped_osprey(dir.path());
    skiff.book_for(&osprey);
    assert!(
        started_again_well(&skiff, &osprey).await,
        "its provider started it"
    );
    assert_eq!(
        starts_kept(&skiff),
        1,
        "the start is kept beside its keeper"
    );
    let stopped = maker_says(&skiff, (osprey.place.as_str(), "stopped", BY), "ASKER9").await;
    assert_eq!(
        stopped,
        Ok((true, "osprey reads stopped on its maker's word".to_owned())),
        "a stop is taken from one the make wasn't made for"
    );
    assert_eq!(starts_kept(&skiff), 0, "and takes the start kept");
    assert_eq!(
        dialled_as_its_keeper_hears_stopped(&skiff, &osprey, &mut dials).await,
        Vec::<String>::new(),
        "so its keeper's dial that says it stopped is owed no dial more"
    );
}
