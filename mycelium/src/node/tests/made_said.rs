//! The tests of what a maker's program says of a machine it made,
//! between the node's dials: that it is stopped, started or
//! released ([`super::super::made_said`]).
//!
//! A node on skiff keeps a book of the work realm's makes, each
//! made by [`LENDER`] at the place `NAME-place`. Each case says a
//! word as the node's socket would hand it on, by [`maker_says`],
//! and reads what the node kept of it: the machine's record, the
//! book, and what was sent to be dialled.

use super::*;

mod beside;
mod gone_beside;
mod its_own;
mod names;
mod once;
mod released;

/// The provider every make here was made by, which the node asks.
const LENDER: &str = "/usr/bin/lend";

/// What a maker's program says as who did it.
const BY: &str = "the person, by hand";

/// What is sent to be dialled, as the node's loop reads it.
type Dialled = mpsc::UnboundedReceiver<(Made, Arc<Notify>)>;

/// A node on skiff that asks [`LENDER`] and made each of `made`
/// for its asker, booked and in its book, with what it sends to be
/// dialled.
fn made_and_heard(dir: &Path, made: &[(&str, &str)]) -> (Shared<Memory>, Dialled) {
    let mut shared = made_for(dir, made);
    let (to_dial, dialled) = mpsc::unbounded_channel();
    shared.to_dial = to_dial;
    shared.providers = Arc::from(vec![LENDER.to_owned()]);
    for (name, asker) in made {
        shared
            .book
            .made(&make_of(name, asker))
            .expect("the make is kept");
    }
    (shared, dialled)
}

/// The make of `name` for `asker`, as [`made_and_heard`] keeps it.
fn make_of(name: &str, asker: &str) -> Made {
    let mut made = made_by(LENDER, name, a_day_out());
    made.asker = Some(asker.to_owned());
    made
}

/// What the node answers `who` saying `said` of the make at
/// `place` in the words `by`: whether it kept the word and the line
/// it says of it, or its refusal.
async fn maker_says(
    shared: &Shared<Memory>,
    (place, said, by): (&str, &str, &str),
    who: &str,
) -> Result<(bool, String), String> {
    let said = serde_json::from_value(json!(said)).expect("one of the three words");
    let asked = crate::wire::MadeSaid {
        place: place.to_owned(),
        said,
        by: by.to_owned(),
    };
    match shared.made_said_by(asked, who).await? {
        Response::MadeSaid(answered) => Ok((answered.kept, answered.words)),
        other => Err(format!("the node answered {other:?}")),
    }
}

/// The record `shared` keeps of `name`.
fn record_of(shared: &Shared<Memory>, name: &str) -> facts::Machine {
    let named = |one: &facts::Machine| one.name == name;
    shared
        .store
        .machines()
        .into_iter()
        .find(named)
        .expect("its record is kept")
}

/// How many starts said beside a keeper `shared` keeps.
fn starts_kept(shared: &Shared<Memory>) -> usize {
    shared.lock().makers.started.len()
}

/// The start said beside a keeper that `shared` keeps of `made`.
fn start_kept(shared: &Shared<Memory>, made: &Made) -> Option<crate::node::made_said::StartSaid> {
    let its = crate::node::made_said::mark(made);
    shared.lock().makers.started.get(&its).copied()
}

/// Stands `asking` as an asking of this node's to have the provider
/// of `made` start it again, as [`Shared::started_again`] begins
/// one.
fn asking_begun(shared: &Shared<Memory>, made: &Made, asking: StartedAgain) {
    let mut inner = shared.lock();
    (inner.starting_again).insert(made.machine.clone(), asking);
    (inner.makers.asking).insert(made.machine.clone(), made.place.clone());
}

/// The place a node's own asking of `machine`'s provider to start
/// it again is kept as being of, none where no asking's is kept.
fn asking_of(shared: &Shared<Memory>, machine: &str) -> Option<String> {
    shared.lock().makers.asking.get(machine).cloned()
}

/// What a stand-in provider runs to end a start with `code` once
/// `let_end` is there, or a minute on where it never is.
fn ends_once_let(let_end: &Path, code: u8) -> String {
    format!(
        "n=0\nwhile [ ! -e '{}' ] && [ \"$n\" -lt 1200 ]; do sleep 0.05; n=$((n + 1)); done\n\
         exit {code}",
        let_end.display()
    )
}

/// The make, by its machine and its place, of each mark a node that
/// asks [`LENDER`] says it sent to be dialled as it starts with
/// `book`.
fn marks_sent(
    book: &Book,
    to_dial: &mpsc::UnboundedSender<(Made, Arc<Notify>)>,
) -> Vec<(String, String)> {
    let sent = redial_standing(book, &[LENDER.to_owned()], &Memory::default(), to_dial);
    sent.into_iter()
        .map(|mark| (mark.machine, mark.place))
        .collect()
}

/// The machines of the makes `dialled` holds, in order, each taken.
fn sent_to_dial(dialled: &mut Dialled) -> Vec<String> {
    std::iter::from_fn(|| dialled.try_recv().ok())
        .map(|(made, _)| made.machine)
        .collect()
}

#[tokio::test]
async fn a_makers_word_that_a_machine_is_stopped_is_kept_where_no_link_holds_it() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (shared, _dialled) = made_and_heard(dir.path(), &[("tern", "ASKER1")]);
    let answered = maker_says(&shared, ("tern-place", "stopped", BY), "").await;
    assert_eq!(
        answered,
        Ok((true, "tern reads stopped on its maker's word".to_owned())),
        "the word is kept, and the answer says so"
    );
    let tern = record_of(&shared, "tern");
    assert_eq!(tern.state, Readiness::Stopped, "it reads stopped");
    assert_eq!(
        tern.stopped.map(|stopped| stopped.by).as_deref(),
        Some(BY),
        "on the maker's own words"
    );
}

#[tokio::test]
async fn a_makers_word_that_a_machine_is_stopped_keeps_nothing_while_a_link_holds_it() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (shared, _dialled) = made_and_heard(dir.path(), &[("tern", "ASKER1")]);
    let claim = shared.store.claim("tern").expect("the claim is tried");
    assert!(claim.is_some(), "a link holds tern");
    let answered = maker_says(&shared, ("tern-place", "stopped", BY), "").await;
    assert_eq!(
        answered,
        Ok((
            false,
            "a link holds tern, so it reads as that link says; its way in says it stopped at \
             the dial after that link ends"
                .to_owned()
        )),
        "nothing is kept, with no refusal: the maker did nothing wrong"
    );
    assert_eq!(
        record_of(&shared, "tern").state,
        Readiness::Ready,
        "and it reads as its link said"
    );
}

#[tokio::test]
async fn a_makers_words_are_one_line_of_two_hundred_characters_at_the_most() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (shared, _dialled) = made_and_heard(dir.path(), &[("tern", "ASKER1")]);
    let call = "`mycelium made --by WORDS -- tern-place stopped`";
    let long = "x".repeat(201);
    let held_off = format!("until noon {}", link::membership::HOLD_OFF);
    let rested = format!("nothing ran on it; {}", link::at_rest::SAID);
    for (by, opens) in [
        (
            "  ",
            "say who or what did it, in one line of at most 200 characters: ",
        ),
        (
            long.as_str(),
            "--by holds 201 characters and at most 200 are kept, so say it shorter: ",
        ),
        ("the person\u{7}", "--by is one line with no control or "),
        ("by hand\nand again", "--by is one line with no control or "),
        ("the person\u{202e}", "--by is one line with no control or "),
        (
            "by hand\u{2028}again",
            "--by is one line with no control or ",
        ),
        (
            held_off.as_str(),
            "--by may not end \"(mycelium hold-off)\" or \"",
        ),
        (
            rested.as_str(),
            "--by may not end \"(mycelium hold-off)\" or \"",
        ),
    ] {
        let refused = maker_says(&shared, ("tern-place", "stopped", by), "")
            .await
            .expect_err("such words are refused");
        assert!(
            refused.starts_with(opens),
            "{by:?} is refused for what it is: {refused}"
        );
        assert!(
            refused.ends_with(call),
            "ending on the call that says it: {refused}"
        );
        assert_eq!(
            record_of(&shared, "tern").state,
            Readiness::Ready,
            "and nothing is kept of {by:?}"
        );
    }
    let most = "x".repeat(200);
    let answered = maker_says(&shared, ("tern-place", "stopped", &most), "").await;
    assert!(
        matches!(answered, Ok((true, _))),
        "two hundred characters are kept: {answered:?}"
    );
}

#[tokio::test]
async fn a_makers_word_of_a_place_the_book_holds_no_make_at_is_refused_naming_the_list() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (shared, mut dialled) = made_and_heard(dir.path(), &[("tern", "ASKER1")]);
    for said in ["stopped", "started", "released"] {
        let refused = maker_says(&shared, ("wren-place", said, BY), made::PERSON)
            .await
            .expect_err("no make stands there");
        assert_eq!(
            refused,
            "skiff's book holds no make standing at \"wren-place\", so nothing is kept of it: \
             `mycelium machines` lists the machines this node knows",
            "{said} of a place the book doesn't hold"
        );
    }
    let long = "p".repeat(201);
    for place in [" ", "tern\nplace", long.as_str()] {
        let refused = maker_says(&shared, (place, "stopped", BY), "")
            .await
            .expect_err("a place is one line a make's line could give");
        assert_eq!(
            refused,
            "a place is one line of at most 200 characters, as the maker's program named it \
             when it made the machine: `mycelium made --by WORDS -- PLACE stopped`",
            "{place:?} is refused naming the call"
        );
    }
    assert_eq!(
        sent_to_dial(&mut dialled),
        Vec::<String>::new(),
        "nothing dialled"
    );
}

#[tokio::test]
async fn a_makers_word_that_a_machine_started_clears_its_stop_and_has_it_dialled_once() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (shared, mut dialled) = made_and_heard(dir.path(), &[("tern", "ASKER1")]);
    let tern = make_of("tern", "ASKER1");
    let stopped = maker_says(&shared, ("tern-place", "stopped", BY), "").await;
    assert!(
        matches!(stopped, Ok((true, _))),
        "it is stopped: {stopped:?}"
    );
    // What kept it linked ended as its way in said it stopped.
    shared.unbook(&tern);
    let started = maker_says(&shared, ("tern-place", "started", BY), "").await;
    assert_eq!(
        started,
        Ok((true, "tern is dialled now".to_owned())),
        "the start is kept"
    );
    assert_eq!(
        record_of(&shared, "tern").state,
        Readiness::Unreachable,
        "the stop is cleared: it reads out of reach until its link says more"
    );
    assert_eq!(sent_to_dial(&mut dialled), ["tern"], "and it is dialled");
    let again = maker_says(&shared, ("tern-place", "started", BY), "").await;
    assert_eq!(
        again,
        Ok((
            true,
            "tern is being dialled already, so it is dialled once and not twice".to_owned()
        )),
        "a second word while that dial is on its way dials nothing more"
    );
    let released = maker_says(&shared, ("tern-place", "released", BY), made::PERSON).await;
    assert_eq!(
        released,
        Ok((
            false,
            "tern is being dialled, and that dial writes the book once it says the machine \
             gone, so nothing is kept now and nothing is lost"
                .to_owned()
        )),
        "nor does a release said meanwhile write the book ahead of that dial"
    );
    assert_eq!(
        sent_to_dial(&mut dialled),
        Vec::<String>::new(),
        "so no make is linked twice"
    );
    // The node's loop takes the make up: it is booked, and dialled no more.
    shared.book_for(&tern);
    let beside = maker_says(&shared, ("tern-place", "started", BY), "").await;
    assert!(
        beside.is_ok_and(|(kept, words)| kept && words.contains(" has a link kept, ")),
        "once booked it is its keeper's to dial"
    );
    // That keeper ended on a dial that says the machine stopped.
    shared.unbook(&tern);
    assert_eq!(
        maker_says(&shared, ("tern-place", "started", BY), "").await,
        Ok((true, "tern is dialled now".to_owned())),
        "a start said once its booking is gone dials it anew"
    );
}

// A refusal ends on the call that works, letter for letter, so a
// place a shell would split or act on is written there as one word
// of it; one that opens with a dash follows two dashes, after which
// the command takes each word as a place or a word said.
#[tokio::test]
async fn a_refusal_names_its_call_with_the_place_as_one_word_of_a_shell() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (shared, _dialled) = made_and_heard(dir.path(), &[("tern", "ASKER1")]);
    for (place, call) in [
        (
            "zones/a/tern:1",
            "`mycelium made --by WORDS -- zones/a/tern:1 stopped`",
        ),
        (
            "tern's place",
            "`mycelium made --by WORDS -- 'tern'\\''s place' stopped`",
        ),
        (
            "$(tern);",
            "`mycelium made --by WORDS -- '$(tern);' stopped`",
        ),
        ("-tern", "`mycelium made --by WORDS -- -tern stopped`"),
        ("--help", "`mycelium made --by WORDS -- --help stopped`"),
    ] {
        let refused = maker_says(&shared, (place, "stopped", " "), "")
            .await
            .expect_err("no words are refused");
        assert_eq!(
            refused,
            format!("say who or what did it, in one line of at most 200 characters: {call}"),
            "{place:?} is named as a shell takes it"
        );
    }
}

#[tokio::test]
async fn a_start_said_of_a_make_that_cant_be_linked_again_is_refused_saying_why() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (mut shared, mut dialled) = made_and_heard(dir.path(), &[("tern", "ASKER1")]);
    shared.unbook(&make_of("tern", "ASKER1"));
    let mut wren = make_of("wren", "ASKER1");
    wren.until = jiff::Timestamp::now() - jiff::SignedDuration::from_mins(1);
    shared.book.made(&wren).expect("the make is kept");
    let ended = maker_says(&shared, ("wren-place", "started", BY), "")
        .await
        .expect_err("its time is up");
    assert!(
        ended.starts_with("wren's time was up at ")
            && ended.ends_with(
                ", so it isn't linked again: `mycelium machines` lists the machines this node \
                 knows"
            ),
        "a make past its time: {ended}"
    );
    let gull = make_of("gull", "ASKER1");
    shared.book.made(&gull).expect("the make is kept");
    shared.store.tell_copies(Some("gull"));
    let copies = maker_says(&shared, ("gull-place", "started", BY), "")
        .await
        .expect_err("its name is the copies machine's");
    assert_eq!(
        copies,
        "gull is the name of the machine that keeps copies of the hyphae this machine shares, \
         so no make under it is linked: `mycelium machines` lists the machines this node knows",
        "a make under the name of the machine that keeps copies"
    );
    shared.providers = Arc::from(Vec::new());
    let unasked = maker_says(&shared, ("tern-place", "started", BY), "")
        .await
        .expect_err("its provider is asked no more");
    assert_eq!(
        unasked,
        "tern was made by /usr/bin/lend, which this node is not declared to ask, so it isn't \
         linked again and ends at its time: `mycelium machines` lists the machines this node \
         knows",
        "a make whose provider the node is not declared to ask"
    );
    assert_eq!(
        sent_to_dial(&mut dialled),
        Vec::<String>::new(),
        "neither is dialled"
    );
}

#[tokio::test]
async fn a_release_is_said_only_by_the_person_or_the_session_the_make_was_made_for() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let made = [
        ("tern", "ASKER1"),
        ("wren", made::PERSON),
        ("gull", made::UNKNOWN),
    ];
    let (shared, _dialled) = made_and_heard(dir.path(), &made);
    for (name, _) in made {
        shared.unbook(&make_of(name, "whoever"));
    }
    for (place, who, may) in [
        (
            "tern-place",
            "ASKER2",
            "the person or ASKER1, which it was made for,",
        ),
        (
            "tern-place",
            made::UNKNOWN,
            "the person or ASKER1, which it was made for,",
        ),
        ("wren-place", "ASKER1", "the person"),
        ("gull-place", made::UNKNOWN, "the person"),
    ] {
        let machine = place.trim_end_matches("-place");
        let refused = maker_says(&shared, (place, "released", BY), who)
            .await
            .expect_err("another's release is refused");
        assert_eq!(
            refused,
            format!(
                "only {may} may say {machine} is released, and {who} asks, so nothing is kept: \
                 one who may says it by `mycelium made --by WORDS -- {place} released`"
            ),
            "{who} of {machine}"
        );
    }
    let book = fs::read_to_string(dir.path().join("made.jsonl")).expect("the book reads");
    assert!(
        !book.contains("released"),
        "and the book says nothing released: {book}"
    );
    for (place, who) in [("tern-place", "ASKER1"), ("wren-place", made::PERSON)] {
        let machine = place.trim_end_matches("-place");
        let answered = maker_says(&shared, (place, "released", BY), who).await;
        assert_eq!(
            answered,
            Ok((true, format!("{machine} was let go, and the book says so"))),
            "{who} of {machine}"
        );
    }
}

#[tokio::test]
async fn a_release_said_where_nothing_keeps_the_make_linked_writes_the_book_and_lets_it_go() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (shared, _dialled) = made_and_heard(dir.path(), &[("tern", "ASKER1")]);
    let tern = make_of("tern", "ASKER1");
    let linked = maker_says(&shared, ("tern-place", "released", BY), made::PERSON).await;
    assert_eq!(
        linked,
        Ok((
            false,
            "a link to tern is kept, whose next dial says it gone and writes the book then, so \
             nothing is kept now and nothing is lost"
                .to_owned()
        )),
        "while what keeps it linked runs, that writes the book and this word does not"
    );
    let standing = |shared: &Shared<Memory>| shared.book.standing().expect("the book reads").made;
    assert_eq!(standing(&shared).len(), 1, "so the make stands yet");
    shared.unbook(&tern);
    let released = maker_says(&shared, ("tern-place", "released", BY), made::PERSON).await;
    assert_eq!(
        released,
        Ok((true, "tern was let go, and the book says so".to_owned())),
        "with no keeper the word is kept"
    );
    assert!(standing(&shared).is_empty(), "the book holds it no more");
    let book = fs::read_to_string(dir.path().join("made.jsonl")).expect("the book reads");
    assert!(
        book.contains("its maker says it is released (the person, by hand)"),
        "and says why, in the maker's words: {book}"
    );
    assert!(
        shared.store.left_at("tern").is_some(),
        "the machine is said left"
    );
    let again = maker_says(&shared, ("tern-place", "released", BY), made::PERSON).await;
    assert_eq!(
        again,
        Ok((
            false,
            "the make at \"tern-place\" is released already, so nothing more is kept".to_owned()
        )),
        "a second word finds the make released, and keeps nothing more"
    );
}

#[tokio::test]
async fn a_makers_word_is_refused_naming_the_call_where_the_book_cant_be_read_or_written() {
    if rustix::process::geteuid().is_root() {
        // Root writes a book whatever its mode, so nothing here is shut to it.
        eprintln!(
            "a_makers_word_is_refused_naming_the_call_where_the_book_cant_be_read_or_written: \
             not run as root"
        );
        return;
    }
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (shared, _dialled) = made_and_heard(dir.path(), &[("tern", "ASKER1")]);
    shared.unbook(&make_of("tern", "ASKER1"));
    let book = dir.path().join("made.jsonl");
    fs::set_permissions(&book, fs::Permissions::from_mode(0o400)).expect("made read-only");
    let unwritten = maker_says(&shared, ("tern-place", "released", BY), made::PERSON)
        .await
        .expect_err("a book that can't be written keeps no release");
    assert!(
        unwritten.starts_with("the book couldn't be written (")
            && unwritten.ends_with(
                "so it holds the make of tern at \"tern-place\" standing yet: ask again, \
                 `mycelium made --by WORDS -- tern-place released`"
            ),
        "the refusal says the make stands and ends on the call: {unwritten}"
    );
    fs::remove_file(&book).expect("the book is taken away");
    fs::create_dir(&book).expect("a folder stands where the book was");
    let unread = maker_says(&shared, ("tern-place", "stopped", BY), "")
        .await
        .expect_err("a book that can't be read finds no make");
    assert!(
        unread.starts_with("the book of machines made can't be read (")
            && unread.ends_with(
                "so nothing is kept: ask again, \
                 `mycelium made --by WORDS -- tern-place stopped`"
            ),
        "the refusal ends on the call: {unread}"
    );
    let unread = maker_says(&shared, ("tern-place", "released", BY), made::PERSON)
        .await
        .expect_err("nor does it say a release is kept already");
    assert!(
        unread.starts_with("the book of machines made can't be read (")
            && unread.ends_with(
                "so nothing is kept: ask again, \
                 `mycelium made --by WORDS -- tern-place released`"
            ),
        "a release said of it is refused alike: {unread}"
    );
}

#[tokio::test]
async fn a_makers_word_of_a_place_made_at_twice_is_of_the_newest_make_there() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (shared, _dialled) = made_and_heard(dir.path(), &[("tern", "ASKER1")]);
    let mut newer = make_of("gull", "ASKER1");
    newer.place = "tern-place".to_owned();
    shared.book.made(&newer).expect("the newer make is kept");
    assert_eq!(
        maker_says(&shared, ("tern-place", "stopped", BY), "").await,
        Ok((
            false,
            "gull's record isn't there or couldn't be written, as the node's log says; its \
             way in says so at its next dial"
                .to_owned()
        )),
        "the word is of the make kept last at the place"
    );
    assert_ne!(
        record_of(&shared, "tern").state,
        Readiness::Stopped,
        "and the older make's machine reads as it did"
    );
}

#[tokio::test]
async fn the_words_a_way_in_says_a_machine_stopped_by_are_kept_to_two_hundred_characters() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (shared, _dialled) = made_and_heard(dir.path(), &[("tern", "ASKER1")]);
    let tern = make_of("tern", "ASKER1");
    let (dial, keeping) = (shared.book_for(&tern), shared.keeping(&tern));
    let long = format!("mycelium-stopped: {}", "y".repeat(500));
    let said_stopped = async move { Linked::Stopped(long) };
    let kept = keep_made(dial, tern, keeping, Arc::new(Notify::new()), said_stopped);
    tokio::time::timeout(PATIENCE, kept)
        .await
        .expect("its keeper ends");
    let by = record_of(&shared, "tern").stopped.map(|stopped| stopped.by);
    assert_eq!(
        by.as_deref(),
        Some("y".repeat(200).as_str()),
        "the first two hundred, as a maker's own call may say"
    );
}

// A machine the node was given is said stopped by its way in as
// one it made is, and its record keeps the same two hundred.
#[tokio::test(start_paused = true)]
async fn the_words_a_given_machines_way_in_says_it_stopped_by_are_kept_as_short() {
    let (dialled, _dials) = mpsc::unbounded_channel();
    let way = Saying {
        named: true,
        ..Saying::gone(dialled, false)
    };
    let store = Memory::default();
    let wren = placement::tests::machine("wren", "linux", 32, &["basin"]);
    store.put_machine(&wren).expect("wren's record is kept");
    let (_naming, named) = link::discovery::naming(1);
    let said = refused::Rests::Stopped(format!("mycelium-stopped: {}", "y".repeat(500)));
    let at_rest = link::at_rest::AtRest::default();
    let whose = Whose::Given(named);
    let waits = stood_aside(&way, (&store, &at_rest), &whose, 1, &said);
    assert!(
        tokio::time::timeout(Duration::from_secs(1), waits)
            .await
            .is_err(),
        "said stopped, it waits to be named afresh"
    );
    let kept = store.machines().into_iter().find(|one| one.name == "wren");
    let by = kept.and_then(|wren| wren.stopped).map(|stopped| stopped.by);
    assert_eq!(
        by.as_deref(),
        Some("y".repeat(200).as_str()),
        "the first two hundred, as of a machine the node made"
    );
}

/// What the node at `socket` answers the line `asked`, as any
/// process at its socket asks it.
async fn line_asked(socket: &Path, asked: Value) -> Value {
    use std::io::{BufRead as _, Write as _};
    let socket = socket.to_owned();
    let answered = tokio::task::spawn_blocking(move || {
        let mut node = std::os::unix::net::UnixStream::connect(socket).expect("it connects");
        writeln!(node, "{asked}").expect("the node hears");
        let mut line = String::new();
        let read = io::BufReader::new(node).read_line(&mut line);
        read.expect("the node answers");
        serde_json::from_str(&line).expect("an answer is JSON")
    });
    tokio::time::timeout(PATIENCE, answered)
        .await
        .expect("the node answers in time")
        .expect("the node is asked")
}

#[tokio::test]
async fn the_nodes_own_socket_takes_a_makers_word_and_judges_a_release_by_who_asks() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("skiff").join("work.sock");
    fs::create_dir_all(dir.path().join("skiff")).expect("the machine's folder");
    fs::set_permissions(dir.path().join("skiff"), fs::Permissions::from_mode(0o700))
        .expect("the machine's folder is its own");
    fs::write(socket.with_file_name("realm"), "work").expect("the realm is named");
    let store = Memory::default();
    let tern = placement::tests::machine("tern", "linux", 32, &["basin"]);
    store.put_machine(&tern).expect("tern's record is kept");
    let (_stop, _node, _client) = orchestrated_in(&store, &socket, &orchestrations(), &[]).await;
    asks_below(&socket, P7001);
    let book = Book::at(socket.with_file_name("made.jsonl")).of_realm("work");
    for (name, asker) in [("tern", "ASKER1"), ("wren", "WCJQSG")] {
        book.made(&make_of(name, asker)).expect("the make is kept");
    }
    let says =
        |place: &str, said: &str| json!({"MadeSaid": {"place": place, "said": said, "by": BY}});
    assert_eq!(
        line_asked(&socket, says("tern-place", "stopped")).await,
        json!({"Ok": {"MadeSaid": {
            "kept": true, "words": "tern reads stopped on its maker's word"}}}),
        "a stop is taken from whoever asks at the node's own socket"
    );
    assert_eq!(
        line_asked(&socket, says("tern-place", "released")).await,
        json!({"Err": "only the person or ASKER1, which it was made for, may say tern is \
                       released, and WCJQSG asks, so nothing is kept: one who may says it by \
                       `mycelium made --by WORDS -- tern-place released`"}),
        "a release of another session's make is refused in words that end on what works"
    );
    assert_eq!(
        line_asked(&socket, says("wren-place", "released")).await,
        json!({"Ok": {"MadeSaid": {
            "kept": true, "words": "wren was let go, and the book says so"}}}),
        "and its own make's is kept"
    );
}
