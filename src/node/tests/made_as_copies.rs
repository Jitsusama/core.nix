//! A machine made under the name of the machine that keeps copies
//! of the quests this machine shares, which the node dials by its
//! start line alone: a start whose make a provider names so is
//! refused and the provider asked to release the machine, and one
//! the book holds from before the node started is dialled no more
//! and started again for no start. Either is let go in the book
//! alone: no leaving is said under the name, the name its way kept
//! is neither moved nor kept as let go and no ledger lets go of
//! the name, since what stands under that name is that one
//! machine's. One its provider doesn't release still stands, so
//! the book keeps it until its time, when it is let go in the book
//! whatever the realm lists under the name, which the log says
//! once the book does. The name is named no room, which the log
//! says as it does of any ask refused, one that stood among the
//! rooms from before is taken out as the node finds its make, or
//! said to stay where the rooms can't be written again, and
//! only the name as the node was told it, letter for letter, is one
//! the ledgers never let go of.
//!
//! The row of our own review of the change that guarded that name
//! by the node's word of it (8 December 2026): the page said nothing
//! under the name is moved as a way in says its machine stopped or
//! gone, and that held for a way the node was given and not for a
//! machine the node made, whose end said a leaving under the name,
//! tried its claim and kept the name as let go.

use super::*;

/// The provider every make here was made by.
pub(super) const LENDER: &str = "/usr/bin/lend";

/// The way a machine that provider made as wren is dialled by.
const WRENS_WAY: &str = "lend wren-place";

/// A book of the work realm's makes in `dir`.
pub(super) fn book_in(dir: &Path) -> Book {
    Book::at(dir.join("made.jsonl")).of_realm("work")
}

/// A store whose node was told wren keeps copies, that keeps wren
/// as the machine [`WRENS_WAY`] reaches, as a make booked it.
pub(super) fn told_wren_keeps_copies() -> Memory {
    let store = Memory::default();
    store.tell_copies(Some("wren"));
    store
        .keep_named_over(WRENS_WAY, "wren")
        .expect("the name is kept");
    store
}

/// Keeps a record of `name` in `store`, out of reach, as one that
/// couldn't be taken away stands.
fn out_of_reach(store: &Memory, name: &str) {
    store
        .put_machine(&facts::Machine {
            state: Readiness::Unreachable,
            declared: Some(crate::declared::Declared {
                costs_money: true,
                ..crate::declared::Declared::default()
            }),
            ..facts::measure(name, &facts::Sources::nowhere())
        })
        .expect("what it said is kept");
}

/// What `store` holds under wren's name that a make's end writes:
/// when it was said left, and the names its way keeps.
fn kept_under_wren(store: &Memory) -> (Option<jiff::Timestamp>, Vec<String>) {
    let reached = store.reached_over(WRENS_WAY).expect("its names");
    (store.left_at("wren"), reached)
}

#[test]
fn a_make_the_book_holds_under_the_copies_machines_name_is_dialled_no_more() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let book = book_in(dir.path());
    // Named in other letters, as a provider may say it.
    for name in ["Wren", "tern"] {
        book.made(&made_by(LENDER, name, a_day_out()))
            .expect("the make is kept");
    }
    let store = told_wren_keeps_copies();
    let (to_dial, mut dials) = mpsc::unbounded_channel();

    redial_standing(&book, &[LENDER.to_owned()], &store, &to_dial);

    let mut dialled = Vec::new();
    while let Ok((made, _)) = dials.try_recv() {
        dialled.push(made.machine);
    }
    assert_eq!(
        dialled,
        ["tern"],
        "a make of another name is linked again, and the one under that name is not"
    );
    let said = crate::lines::said();
    let told = said.iter().filter(|line| {
        line.starts_with("Wren was made")
            && line.contains("keeps copies")
            && line.ends_with("it ends at its time")
    });
    assert_eq!(told.count(), 1, "which the log says, once: {said:?}");
    assert_eq!(
        book.standing().expect("the book reads").made.len(),
        2,
        "and the book keeps both standing until their time"
    );
}

#[test]
fn a_make_under_that_name_whose_time_was_up_as_the_node_started_is_let_go_in_the_book_alone() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let book = book_in(dir.path());
    let earlier = jiff::Timestamp::now() - jiff::SignedDuration::from_hours(1);
    book.made(&made_by(LENDER, "wren", earlier))
        .expect("the make is kept");
    let store = told_wren_keeps_copies();
    let (to_dial, _dialled) = mpsc::unbounded_channel();

    redial_standing(&book, &[LENDER.to_owned()], &store, &to_dial);

    assert_eq!(
        kept_under_wren(&store),
        (None, vec!["wren".to_owned()]),
        "no leaving is said under the name, and its way's name stays where it was"
    );
    assert!(
        book.standing().expect("the book reads").made.is_empty(),
        "the book says it was let go"
    );
}

#[test]
fn a_make_under_that_name_no_link_reached_past_its_time_is_let_go_in_the_book_alone() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let book = book_in(dir.path());
    let now = jiff::Timestamp::now();
    let ended = now - jiff::SignedDuration::from_hours(1);
    let wren = made_by(LENDER, "wren", ended);
    book.made(&wren).expect("the make is kept");
    // One kept before makes named their realm, which nothing books.
    Book::at(dir.path().join("made.jsonl"))
        .made(&made_by(LENDER, "WREN", ended))
        .expect("a make naming no realm is kept");
    let store = told_wren_keeps_copies();
    out_of_reach(&store, "wren");
    out_of_reach(&store, "WREN");

    let let_go = let_go_ended(&book, &store, now, |_| false);

    assert_eq!(
        (kept_under_wren(&store), store.left_at("WREN")),
        ((None, vec!["wren".to_owned()]), None),
        "no leaving is said under the name, in whatever letters, and its way's name stays"
    );
    assert_eq!(let_go, vec![wren], "the make is booked as let go");
    assert!(
        book.standing().expect("the book reads").made.is_empty(),
        "so the book holds it no more"
    );
}

/// Puts a provider beside `socket` offering a free machine reaching
/// `basin`, whose make says it made one it names `name`, and whose
/// release runs the shell `release`, the place asked for its `$2`.
fn provider_making(socket: &Path, name: &str, release: &str) {
    let until = jiff::Timestamp::now() + jiff::SignedDuration::from_hours(1);
    crate::stand_in::program(
        &socket.with_file_name("provider"),
        &r#"#!/bin/sh
case "$1" in
offers) echo '{"shape": "cell", "costs": {"hourly": "0", "currency": "USD"}, "lasts": 600, "facts": {"declared": {"reach": ["basin"], "outlives": [], "costs_money": false, "taints": [], "fence": SHUT}}}' ;;
make) echo '{"place": "NAMED-place", "machine": "NAMED", "until": "UNTIL"}' ;;
release) RELEASE ;;
*) exit 1 ;;
esac
"#
        .replace("SHUT", &shut_fences().to_string())
        .replace("NAMED", name)
        .replace("UNTIL", &until.to_string())
        .replace("RELEASE", release),
    );
}

/// A start of work only a made machine reaching `basin` would take.
fn start_reaching_basin() -> Request {
    Request::Start(Start {
        title: None,
        owner: None,
        work: work(vec![Need::Reach("basin".to_owned())]),
        folder: None,
        strict: false,
        command: vec!["pi".to_owned()],
        may_cost: false,
        carries: false,
        none_joined: false.into(),
        once: None,
        zone: None,
        made_by: None,
        asked: None,
        starter: None,
    })
}

#[tokio::test]
async fn a_machine_a_provider_makes_under_that_name_is_released_and_its_start_refused() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("skiff").join("work.sock");
    let released = dir.path().join("released");
    let store = Memory::default();
    store.tell_copies(Some("wren"));
    let (_stop, _node) = alone(&store, "skiff", &socket);
    let release = format!("printf '%s\\n' \"$2\" > '{}'", released.display());
    provider_making(&socket, "Wren", &release);
    asks_as_person(&socket);

    let asked = ask(socket.clone(), start_reaching_basin());
    let started = tokio::time::timeout(PATIENCE, asked).await;

    let Ok(Err(why)) = started else {
        panic!("the start is refused as the make answers, with no wait for a link: {started:?}");
    };
    assert!(
        why.contains("names Wren") && why.contains("keeps copies"),
        "and is told why: {why}"
    );
    let book = Book::at(socket.with_file_name("made.jsonl"));
    let let_go = async {
        let stands = || {
            let standing = book.standing().expect("the book reads");
            standing.made.len() + standing.unnamed.len()
        };
        while !released.exists() || stands() > 0 {
            tokio::time::sleep(Duration::from_millis(20)).await;
        }
    };
    tokio::time::timeout(PATIENCE, let_go)
        .await
        .expect("its provider is asked to release it, and the book says it was let go");
    assert_eq!(
        fs::read_to_string(&released).expect("what was released"),
        "Wren-place\n",
        "the machine made is the one released"
    );
    assert_eq!(
        (store.left_at("Wren"), store.way_keeps("Wren")),
        (None, false),
        "and nothing is kept under the name: no leaving, and no way's name"
    );
}

#[tokio::test]
async fn a_make_under_that_name_its_provider_wont_release_stands_in_the_book_until_its_time() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("skiff").join("work.sock");
    let asked = dir.path().join("asked");
    let store = Memory::default();
    store.tell_copies(Some("wren"));
    // The node's book names its realm, as a node's does, so the make
    // is read among those the budget counts.
    fs::create_dir_all(dir.path().join("skiff")).expect("the machine's folder");
    fs::set_permissions(dir.path().join("skiff"), fs::Permissions::from_mode(0o700))
        .expect("the machine's folder is its own");
    fs::write(socket.with_file_name("realm"), "work").expect("the realm is named");
    let (_stop, _node) = alone(&store, "skiff", &socket);
    let release = format!("echo release >> '{}'; exit 1", asked.display());
    provider_making(&socket, "wren", &release);
    asks_as_person(&socket);

    let asking = ask(socket.clone(), start_reaching_basin());
    let started = tokio::time::timeout(PATIENCE, asking).await;

    assert!(
        matches!(started, Ok(Err(_))),
        "the start is refused as the make answers: {started:?}"
    );
    // The node runs on this test's one thread, so what it says is
    // read here, and the line and what the book is told are one step.
    let given_up = async {
        let said = || {
            let said = crate::lines::said();
            said.iter()
                .any(|line| line.contains("wasn't released, asked"))
        };
        while !said() {
            tokio::time::sleep(Duration::from_millis(20)).await;
        }
    };
    tokio::time::timeout(PATIENCE, given_up)
        .await
        .expect("its release is given up on, which the log says");
    assert_eq!(
        fs::read_to_string(&asked).expect("its provider was asked"),
        "release\n".repeat(RELEASE_AGAIN_AFTER.len() + 1),
        "it is asked once and then once after each wait"
    );
    let standing = Book::at(socket.with_file_name("made.jsonl"))
        .of_realm("work")
        .standing()
        .expect("the book reads");
    let stands: Vec<&str> = standing
        .made
        .iter()
        .map(|made| made.machine.as_str())
        .collect();
    assert_eq!(
        stands,
        ["wren"],
        "a machine that still stands is still among the makes the budget counts, until \
         its time"
    );
}

#[tokio::test]
async fn a_stopped_make_under_that_name_is_started_again_for_no_start() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, mut dials) = skiff_with_osprey_stopped(dir.path(), "exit 0");
    // In other letters than its record's, which is so never taken away.
    skiff.store.tell_copies(Some("Osprey"));
    let at = jiff::Timestamp::now().as_millisecond();

    let placed = skiff.placed((start_of_osprey(true), at), None, Screen::Ground, false);
    let answered = tokio::select! {
        answered = tokio::time::timeout(PATIENCE, placed) => answered,
        dialled = dials.recv() => panic!(
            "it is dialled for no start: {:?}",
            dialled.map(|(made, _)| made.machine)
        ),
    };

    assert!(
        matches!(answered, Ok(Err(_))),
        "nothing else takes the start, and nothing offers to make one: {answered:?}"
    );
    assert!(
        !dir.path().join("asked").exists() && dials.try_recv().is_err(),
        "its provider isn't asked to start it, and nothing is dialled"
    );
}

#[test]
fn a_make_released_under_that_name_is_none_the_ledgers_let_go_of() {
    let store = Memory::default();
    store.tell_copies(Some("wren"));
    let released = ["wren", "osprey"].map(str::to_owned);

    assert_eq!(
        unreached(released.into(), &store),
        std::collections::BTreeSet::from(["osprey".to_owned()]),
        "what the ledgers hold of the machine that keeps copies stays, and a make of \
         another name is let go of as any"
    );
}

// The ledgers key a machine by its name letter for letter, and the
// copies machine's link is let in only under the name as told, so a
// make named in other letters is none of that machine's: held back,
// what it read and was sent would wait in the ledgers for good.
#[test]
fn a_make_released_in_other_letters_than_that_name_is_let_go_of_by_the_ledgers() {
    let store = Memory::default();
    store.tell_copies(Some("wren"));
    let released = ["wren", "Wren", "WREN"].map(str::to_owned);

    assert_eq!(
        unreached(released.into(), &store),
        std::collections::BTreeSet::from(["WREN".to_owned(), "Wren".to_owned()]),
        "only the name as the node was told it is the copies machine's in the ledgers"
    );
}

#[test]
fn a_make_under_that_name_the_realm_lists_in_reach_is_let_go_in_the_book_at_its_time() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let book = book_in(dir.path());
    let now = jiff::Timestamp::now();
    let wren = made_by(LENDER, "wren", now - jiff::SignedDuration::from_hours(1));
    book.made(&wren).expect("the make is kept");
    let store = told_wren_keeps_copies();
    // A record under the name that was never taken away, and in reach:
    // it is none of the make's, which this node never linked.
    store
        .put_machine(&facts::Machine {
            state: Readiness::Ready,
            ..facts::measure("wren", &facts::Sources::nowhere())
        })
        .expect("what it said is kept");

    let let_go = let_go_ended(&book, &store, now, |_| false);

    assert_eq!(let_go, vec![wren], "the make is booked as let go");
    assert!(
        book.standing().expect("the book reads").made.is_empty(),
        "so it stands in the book, counted, no longer than its time"
    );
    assert_eq!(
        kept_under_wren(&store),
        (None, vec!["wren".to_owned()]),
        "no leaving is said under the name, and its way's name stays where it was"
    );
    let said = crate::lines::said();
    let told = said
        .iter()
        .filter(|line| line.starts_with("wren, made under the name"));
    assert_eq!(told.count(), 1, "which the log says, once: {said:?}");
}

#[tokio::test]
async fn the_name_of_the_machine_that_keeps_copies_is_named_no_room() {
    use crate::wire::RoomsAct;
    let dir = tempfile::tempdir().expect("a temporary folder");
    let shared = made_for(dir.path(), &[]);
    shared.store.tell_copies(Some("Tern"));
    // One its provider didn't release, which so stands in the book.
    let mut tern = made_by(LENDER, "tern", a_day_out());
    tern.asker = Some("ASKER1".to_owned());
    shared.book.made(&tern).expect("the make is kept");

    for who in ["ASKER1", made::PERSON] {
        let refused = shared
            .rooms_asked_by(RoomsAct::Add, Some("tern".to_owned()), who)
            .await;
        assert!(
            refused
                .as_ref()
                .is_err_and(|said| said.contains("keeps copies")),
            "it isn't named a room for {who}, its asker or the person, saying why: {refused:?}"
        );
    }
    assert!(
        shared.book.agent_rooms().is_empty(),
        "so no agent's work is sent to that name"
    );
}

// The release is asked on a task of its own: awaited where the start
// is answered, the asker would wait out every ask of it, nine minutes
// where a provider never answers.
#[tokio::test]
async fn a_start_refused_for_that_name_is_answered_before_its_make_is_released() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("skiff").join("work.sock");
    let (go, released) = (dir.path().join("go"), dir.path().join("released"));
    let store = Memory::default();
    store.tell_copies(Some("wren"));
    let (_stop, _node) = alone(&store, "skiff", &socket);
    let release = format!(
        "while [ ! -e '{}' ]; do sleep 0.05; done; echo done > '{}'",
        go.display(),
        released.display()
    );
    provider_making(&socket, "wren", &release);
    asks_as_person(&socket);

    let asking = ask(socket.clone(), start_reaching_basin());
    let started = tokio::time::timeout(PATIENCE, asking).await;

    let Ok(Err(why)) = started else {
        panic!("the start is refused as the make answers: {started:?}");
    };
    assert!(
        why.contains("names wren") && why.contains("keeps copies"),
        "and is told why: {why}"
    );
    // An answer that waited the release out comes only once the
    // release was given up on, which the log says first. The node
    // runs on this test's one thread, so what it says is read here.
    let said = crate::lines::said();
    assert!(
        !said.iter().any(|line| line.contains("wasn't released")),
        "its release was not waited for: {said:?}"
    );
    let book = Book::at(socket.with_file_name("made.jsonl"));
    let stands = || {
        let standing = book.standing().expect("the book reads");
        standing.made.len() + standing.unnamed.len()
    };
    assert!(
        !released.exists() && stands() == 1,
        "with its release still under way, and the make in the book until that ends"
    );
    fs::write(&go, "").expect("the release is let end");
    let let_go = async {
        while stands() > 0 {
            tokio::time::sleep(Duration::from_millis(20)).await;
        }
    };
    tokio::time::timeout(PATIENCE, let_go)
        .await
        .expect("the book says it was let go once it was released");
    assert!(released.exists(), "which its provider was asked for");
}

// A make named a room before its node was told that name: every
// agent's work would else be sent to a machine this node links no
// more, until its time.
#[test]
fn a_make_under_that_name_that_was_a_room_is_one_no_longer_as_the_node_finds_it() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let book = book_in(dir.path());
    // Named in other letters, as a provider may say it. The make
    // beside it names no asker, so no start names it a room anew:
    // it stays one only where it was left one.
    for name in ["Wren", "tern"] {
        book.made(&made_by(LENDER, name, a_day_out()))
            .expect("the make is kept");
        book.name_room(name).expect("it is named a room");
    }
    let store = told_wren_keeps_copies();
    let (to_dial, _dials) = mpsc::unbounded_channel();

    // A second start finds it a room no more, and says nothing again.
    for _start in 0..2 {
        redial_standing(&book, &[LENDER.to_owned()], &store, &to_dial);
    }

    assert_eq!(
        book.agent_rooms(),
        std::collections::BTreeSet::from(["tern".to_owned()]),
        "the make under that name is a room no longer, and one of another name stays one"
    );
    let said = crate::lines::said();
    let told = said
        .iter()
        .filter(|line| line.starts_with("Wren is a room no longer, since it was made under"));
    assert_eq!(told.count(), 1, "which the log says, once: {said:?}");
}

// A rooms file that reads and can't be written again, as a link to
// one is: the name stays, and the log says so, since nothing else
// would.
#[test]
fn a_make_under_that_name_that_cant_be_taken_out_of_the_rooms_is_said_to_stay_one() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let book = book_in(dir.path());
    book.made(&made_by(LENDER, "wren", a_day_out()))
        .expect("the make is kept");
    fs::write(dir.path().join("rooms-kept"), "wren\n").expect("the rooms are written");
    std::os::unix::fs::symlink(
        dir.path().join("rooms-kept"),
        dir.path().join(made::AGENT_ROOMS),
    )
    .expect("the rooms file is a link");
    let store = told_wren_keeps_copies();
    let (to_dial, _dials) = mpsc::unbounded_channel();

    redial_standing(&book, &[LENDER.to_owned()], &store, &to_dial);

    assert!(
        book.agent_rooms().contains("wren"),
        "the name is read a room still"
    );
    let said = crate::lines::said();
    assert!(
        said.iter()
            .any(|line| line.starts_with("wren stays named a room, though made under")),
        "which the log says: {said:?}"
    );
}

// The bound is the one any make is let go by, and the book's reason
// is the make's own: no link was ever asked to reach it.
#[test]
fn a_make_under_that_name_is_booked_let_go_past_the_bound_alone_and_for_what_it_was() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let book = book_in(dir.path());
    let now = jiff::Timestamp::now();
    let minute = jiff::SignedDuration::from_mins(1);
    let wren = made_by(LENDER, "wren", now - ENDED_LET_GO_AFTER + minute);
    // A make of another name beside it, which no link reached.
    let osprey = made_by(LENDER, "osprey", now - ENDED_LET_GO_AFTER + minute);
    for made in [&wren, &osprey] {
        book.made(made).expect("the make is kept");
    }
    let store = told_wren_keeps_copies();

    let early = let_go_ended(&book, &store, now, |_| false);

    assert!(
        early.is_empty() && book.standing().expect("the book reads").made.len() == 2,
        "a minute short of the bound both still stand: {early:?}"
    );
    assert!(
        !crate::lines::said()
            .iter()
            .any(|line| line.starts_with("wren, made under the name")),
        "and nothing is said of it"
    );

    let late = let_go_ended(&book, &store, now + minute + minute, |_| false);

    assert_eq!(
        late,
        vec![wren, osprey],
        "a minute past it, each is booked as let go"
    );
    let kept = fs::read_to_string(dir.path().join("made.jsonl")).expect("the book's lines");
    let why = |name: &str| {
        kept.lines()
            .filter_map(|line| serde_json::from_str::<Value>(line).ok())
            .find(|line| line["released"]["machine"] == name)
            .and_then(|line| line["released"]["why"].as_str().map(str::to_owned))
            .unwrap_or_default()
    };
    assert!(
        why("wren").contains("made under the name of the machine that keeps copies")
            && !why("wren").contains("no link reached it"),
        "the one under that name for what it was, and not as one no link reached: {kept}"
    );
    assert_eq!(
        why("osprey"),
        "its time was up and no link reached it",
        "and the other as any make no link reached"
    );
}

// Said before the book was written, the line told of a book that
// said no such thing, each minute anew.
#[test]
fn a_make_under_that_name_is_said_let_go_in_the_book_only_once_the_book_says_so() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let book = book_in(dir.path());
    let now = jiff::Timestamp::now();
    let wren = made_by(LENDER, "wren", now - jiff::SignedDuration::from_hours(1));
    book.made(&wren).expect("the make is kept");
    let kept = dir.path().join("made.jsonl");
    fs::set_permissions(&kept, fs::Permissions::from_mode(0o400)).expect("made read-only");
    if fs::OpenOptions::new().append(true).open(&kept).is_ok() {
        println!("skipped: this user writes a file whatever its mode");
        return;
    }
    let store = told_wren_keeps_copies();

    let_go_ended(&book, &store, now, |_| false);

    let said = crate::lines::said();
    assert!(
        said.iter()
            .any(|line| line.starts_with("wren at ") && line.contains("the book doesn't say so")),
        "that the book couldn't be written is said: {said:?}"
    );
    assert!(
        !said
            .iter()
            .any(|line| line.contains("was let go in the book alone")),
        "and not that the make was let go in it: {said:?}"
    );
    assert_eq!(
        book.standing().expect("the book reads").made.len(),
        1,
        "so it stands for the next minute to try"
    );
}

#[tokio::test]
async fn an_ask_to_name_that_name_a_room_is_said_in_the_log_as_any_refused() {
    use crate::wire::RoomsAct;
    let dir = tempfile::tempdir().expect("a temporary folder");
    let shared = made_for(dir.path(), &[]);
    shared.store.tell_copies(Some("tern"));
    // One its provider didn't release, which so stands in the book.
    let mut tern = made_by(LENDER, "tern", a_day_out());
    tern.asker = Some("ASKER1".to_owned());
    shared.book.made(&tern).expect("the make is kept");

    let refused = shared
        .rooms_asked_by(RoomsAct::Add, Some("tern".to_owned()), "ASKER1")
        .await;

    assert!(
        refused
            .as_ref()
            .is_err_and(|said| said.contains("keeps copies")),
        "the name as the node was told it is named no room: {refused:?}"
    );
    let said = crate::lines::said();
    assert!(
        said.iter().any(|line| {
            line.starts_with("ASKER1 asked to name tern a room, refused: ")
                && line.contains("keeps copies")
        }),
        "which the log says, with who asked and why: {said:?}"
    );
}

// Only naming is refused: taking a name out sends work back to the
// machines it would go to anyway, so that name is taken out as any.
#[tokio::test]
async fn that_name_is_taken_out_of_the_rooms_as_any_is() {
    use crate::wire::RoomsAct;
    let dir = tempfile::tempdir().expect("a temporary folder");
    let shared = made_for(dir.path(), &[]);
    shared.store.tell_copies(Some("tern"));
    for name in ["tern", "wren"] {
        shared.book.name_room(name).expect("it is named a room");
    }

    let left = shared
        .rooms_asked_by(RoomsAct::Remove, Some("tern".to_owned()), "ASKER1")
        .await;

    assert!(
        matches!(left, Ok(Response::Rooms { ref rooms }) if rooms == &["wren"]),
        "it is a room no longer, as asked: {left:?}"
    );
    assert_eq!(
        shared.book.agent_rooms(),
        std::collections::BTreeSet::from(["wren".to_owned()]),
        "and the file says so"
    );
}
