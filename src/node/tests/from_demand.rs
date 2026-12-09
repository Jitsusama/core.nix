//! The tests of machines made from demand ([`crate::node::demand`]): a
//! room kept while it is used, the budget makes are held to, starts
//! packed onto a room, and marks taken from a machine's maker.
//!
//! Long because its cases share the room, book and budget its helpers
//! make, and a case split from them would make those again elsewhere.

use std::collections::BTreeSet;
use std::sync::atomic::{AtomicBool, Ordering};

use super::*;
use crate::declared::{Effect, Taint};
use crate::made::{Doubt, Marks, Via};
use crate::node::demand::{self, Demand, EMPTY_FOR, Makes, Use, WORLD};

/// The time of day the tests take as now, so none hangs on the clock.
fn pinned_now() -> jiff::Timestamp {
    jiff::Timestamp::from_second(1_800_000_000).expect("a time")
}

/// A node of the realm `work` on skiff, keeping its book in `dir`, that
/// made `machine` for the agent QK4T7Z and named it a room.
fn room_made(dir: &Path, machine: &str) -> (Shared<Memory>, Made) {
    let shared = made_for(dir, &[]);
    let mut made = made_by("/nowhere/lend", machine, a_day_out());
    made.asker = Some("QK4T7Z".to_owned());
    shared.book.made(&made).expect("the make is booked");
    fs::write(dir.join(made::AGENT_ROOMS), format!("{machine}\n")).expect("named a room");
    holding(&shared, machine, 0);
    (shared, made)
}

/// Keeps `machine`'s word that its node holds `holds` programs running.
fn holding(shared: &Shared<Memory>, machine: &str, holds: u32) {
    let mut facts = claiming(machine, &[]);
    facts.holds = Some(holds);
    shared.store.put_machine(&facts).expect("its word is kept");
}

/// A session at `address` on `machine`, standing as `state` says, kept
/// by a holder there where `held` names its id.
fn session_on(address: &str, machine: &str, state: &str, held: Option<&str>) -> Session {
    let mut session = on_quest(
        &address.to_lowercase(),
        address,
        machine,
        state,
        "QEST-20261128-TERNAA",
    );
    session.held = held.map(str::to_owned);
    session
}

/// The taint that keeps every cell not naming world off a world machine.
fn world_taint() -> Taint {
    Taint {
        key: WORLD.to_owned(),
        effect: Effect::Never,
        why: "a world machine".to_owned(),
    }
}

/// The marks of a machine its maker says reaches world and carries its
/// taint.
fn world_marks() -> Marks {
    Marks {
        reach: vec![WORLD.to_owned()],
        taints: vec![world_taint()],
    }
}

/// A machine named `name` that says it reaches `reach`.
fn claiming(name: &str, reach: &[&str]) -> facts::Machine {
    placement::tests::machine(name, "linux", 32, reach)
}

fn reaches_world(machine: &facts::Machine) -> bool {
    machine
        .declared
        .as_ref()
        .is_some_and(|declared| declared.reach.iter().any(|one| one == WORLD))
}

fn world_tainted(machine: &facts::Machine) -> bool {
    machine
        .declared
        .as_ref()
        .is_some_and(|declared| declared.taints.iter().any(|one| one.key == WORLD))
}

#[tokio::test(start_paused = true)]
async fn a_room_is_kept_past_its_handover_while_used_and_let_go_once_empty_a_while() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (shared, made) = room_made(dir.path(), "tern");
    assert!(
        shared.kept_past_handover(&made)(),
        "a room's link keeps it as its first work hands over"
    );
    shared.lock().state.set_sessions(vec![on_quest(
        "s-tern",
        "TERNA1",
        "tern",
        "busy",
        "QEST-20261128-TERNAA",
    )]);
    let dial = shared.book_for(&made);
    let keeping = shared.keeping(&made);
    let kept = tokio::spawn(keep_made(
        dial,
        made,
        keeping,
        Arc::new(Notify::new()),
        std::future::pending(),
    ));

    tokio::time::sleep(EMPTY_FOR * 2).await;
    assert!(
        !kept.is_finished(),
        "a room another cell still runs on is kept, however long"
    );
    shared.lock().state.set_sessions(Vec::new());
    tokio::time::sleep(EMPTY_FOR.saturating_sub(Duration::from_secs(60))).await;
    assert!(
        !kept.is_finished(),
        "a room is kept a while after its last session ends"
    );
    tokio::time::timeout(Duration::from_secs(120), kept)
        .await
        .expect("a room empty for its while is let go within a look of it")
        .expect("what keeps it ends whole");

    let book = fs::read_to_string(dir.path().join("made.jsonl")).expect("the book reads");
    assert!(
        book.contains("no work ran there for 20 minutes"),
        "the book says why it was let go: {book}"
    );
    assert!(
        shared
            .book
            .standing()
            .expect("the book reads")
            .made
            .is_empty(),
        "the book says it was let go"
    );
}

#[tokio::test(start_paused = true)]
async fn a_room_a_start_is_on_its_way_to_is_used() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (shared, _) = room_made(dir.path(), "tern");
    assert_eq!(
        shared.used("tern", pinned_now()),
        Use::Empty,
        "nothing runs there yet"
    );
    shared.lock().starts.placed("tern", pinned_now());
    assert_eq!(
        shared.used("tern", pinned_now()),
        Use::Used,
        "a start placed there that hasn't shown in its room yet uses it"
    );
    assert_eq!(
        shared.used("tern", pinned_now() + placement::STARTS_COUNT_FOR),
        Use::Empty,
        "until it is past the time a start counts for"
    );
}

// The r1 council (28 November), C1: a room holding a build, and no
// session, read empty, and was let go under it.
#[tokio::test(start_paused = true)]
async fn a_room_holding_a_build_is_never_let_go_and_is_once_it_ends() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (shared, made) = room_made(dir.path(), "tern");
    holding(&shared, "tern", 1);
    let dial = shared.book_for(&made);
    let keeping = shared.keeping(&made);
    let kept = tokio::spawn(keep_made(
        dial,
        made,
        keeping,
        Arc::new(Notify::new()),
        std::future::pending(),
    ));

    tokio::time::sleep(EMPTY_FOR * 3).await;
    assert!(
        !kept.is_finished(),
        "a room whose node holds a build no session is, is kept, however long"
    );
    holding(&shared, "tern", 0);
    tokio::time::timeout(EMPTY_FOR + Duration::from_secs(120), kept)
        .await
        .expect("a room is let go a while after its build ends")
        .expect("what keeps it ends whole");
}

// The r1 council (28 November), C1: a run handed on to a room is no
// held program there, so only its asker's node sees it.
#[tokio::test(start_paused = true)]
async fn a_room_a_run_was_handed_on_to_is_used_till_it_ends() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (shared, _) = room_made(dir.path(), "tern");
    let running = shared.demand.running_on("tern");
    let beside = shared.demand.running_on("tern");
    assert_eq!(
        shared.used("tern", pinned_now()),
        Use::Used,
        "a run there uses it"
    );
    drop(running);
    assert_eq!(
        shared.used("tern", pinned_now()),
        Use::Used,
        "so does the other"
    );
    drop(beside);
    assert_eq!(
        shared.used("tern", pinned_now()),
        Use::Empty,
        "with both ended, it is empty"
    );
}

#[tokio::test(start_paused = true)]
async fn a_room_whose_node_hasnt_said_what_it_holds_is_used() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (shared, _) = room_made(dir.path(), "tern");
    shared
        .store
        .put_machine(&claiming("tern", &[]))
        .expect("its word is kept");
    assert_eq!(
        shared.used("tern", pinned_now()),
        Use::Used,
        "a room that may hold work is never read empty"
    );
}

// The r1 council (28 November), C2: any session on a room used it, so
// one that ended long ago kept it for good.
#[tokio::test(start_paused = true)]
async fn a_room_used_only_by_sessions_ended_parked_idle_or_out_of_reach_is_empty() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (shared, _) = room_made(dir.path(), "tern");
    let gone = vec![
        session_on("TERNA1", "tern", "ended", Some("h1")),
        session_on("TERNA2", "tern", "unreachable", None),
        session_on("TERNA3", "tern", "idle", None),
        // Parked, so its holder there doesn't count it as running.
        session_on("TERNA4", "tern", "idle", Some("h4")),
        session_on("WRENA1", "wren", "busy", None),
    ];
    shared.lock().state.set_sessions(gone.clone());
    assert_eq!(
        shared.used("tern", pinned_now()),
        Use::Empty,
        "none of those is work there"
    );

    holding(&shared, "tern", 1);
    assert_eq!(
        shared.used("tern", pinned_now()),
        Use::Empty,
        "an idle session its holder keeps running is still no work"
    );
    holding(&shared, "tern", 2);
    assert_eq!(
        shared.used("tern", pinned_now()),
        Use::Used,
        "a program held beside it that no session is, is work"
    );

    holding(&shared, "tern", 0);
    let mut busy = gone;
    busy.push(session_on("TERNA5", "tern", "busy", None));
    shared.lock().state.set_sessions(busy);
    assert_eq!(
        shared.used("tern", pinned_now()),
        Use::Used,
        "a session's turn is work"
    );
}

#[tokio::test(start_paused = true)]
async fn a_machine_made_for_the_person_is_let_go_as_its_work_hands_over() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let shared = made_for(dir.path(), &[]);
    let mut made = made_by("/nowhere/lend", "osprey", a_day_out());
    made.asker = Some(made::PERSON.to_owned());
    shared.book.made(&made).expect("the make is booked");
    // Another machine is a room, so the rooms file is there and read.
    fs::write(dir.path().join(made::AGENT_ROOMS), "tern\n").expect("named a room");
    let dial = shared.book_for(&made);

    assert!(
        !shared.kept_past_handover(&made)(),
        "a machine made for the person is released as its work hands over, as before"
    );
    assert_eq!(shared.used("osprey", pinned_now()), Use::NoRoom);
    assert!(
        tokio::time::timeout(
            EMPTY_FOR * 6,
            demand::emptied(|| shared.used("osprey", pinned_now()))
        )
        .await
        .is_err(),
        "a machine that is no room is never let go for standing empty"
    );

    let keeping = shared.keeping(&made);
    tokio::time::timeout(
        PATIENCE,
        keep_made(dial, made, keeping, Arc::new(Notify::new()), async {
            Linked::HandedOver
        }),
    )
    .await
    .expect("its link let it go");
    let book = fs::read_to_string(dir.path().join("made.jsonl")).expect("the book reads");
    assert!(
        book.contains("its work handed over"),
        "the book says its work handed over, as before: {book}"
    );
}

#[test]
fn a_room_is_kept_past_its_handover_only_till_near_its_end() {
    let now = pinned_now();
    let until = now + jiff::SignedDuration::from_hours(2);
    assert!(demand::kept_past_handover(true, now, until));
    assert!(
        !demand::kept_past_handover(false, now, until),
        "a machine that is no room is released as its work hands over"
    );
    assert!(
        !demand::kept_past_handover(true, until - jiff::SignedDuration::from_mins(5), until),
        "a room near its end is released as its work hands over, as any machine made is"
    );
}

/// A budget of `budget` for the realm `work`, kept in `dir`, and a book
/// there standing by one make of kestrel, at 0.12 dollars an hour.
fn budgeted(dir: &Path, budget: &str) -> (Arc<Makes>, Book, Made) {
    let file = dir.join("budget.json");
    fs::write(&file, budget).expect("the budget is written");
    let book = Book::at(dir.join("made.jsonl")).of_realm("work");
    let standing = made_by(
        "/nowhere/lend",
        "kestrel",
        pinned_now() + jiff::SignedDuration::from_hours(24),
    );
    book.made(&standing).expect("the make is booked");
    (Arc::new(Makes::at(Some(file), "work")), book, standing)
}

#[tokio::test(start_paused = true)]
async fn a_make_past_the_budget_waits_for_room_and_takes_it_once_a_machine_is_let_go() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (makes, book, standing) = budgeted(dir.path(), r#"{"work": {"machines_at_most": 1}}"#);
    let costs = standing.costs.clone();

    let began = tokio::time::Instant::now();
    let refused = makes
        .room_for(&book, &costs, pinned_now())
        .await
        .err()
        .expect("a make past the budget is refused");
    assert!(
        refused.contains("budget of at most 1 machines made, as 1 are made and not let go")
            && refused.contains("in the 60 seconds it waited"),
        "the refusal says which limit and the counts: {refused}"
    );
    assert!(
        began.elapsed() >= Duration::from_secs(60),
        "it waited for room first"
    );

    let freeing = {
        let (book, standing) = (book.clone(), standing.clone());
        tokio::spawn(async move {
            tokio::time::sleep(Duration::from_secs(20)).await;
            book.released(&standing, "its time was up")
                .expect("its release is kept");
        })
    };
    let began = tokio::time::Instant::now();
    let reserved = makes
        .room_for(&book, &costs, pinned_now())
        .await
        .expect("a make takes the room a machine let go frees");
    assert!(
        began.elapsed() >= Duration::from_secs(20),
        "it waited for the room to free"
    );
    freeing.await.expect("the machine was let go");

    let refused = makes
        .room_for(&book, &costs, pinned_now())
        .await
        .err()
        .expect("a make under way counts against the budget");
    assert!(
        refused.contains("as 1 are made and not let go"),
        "the make under way is counted: {refused}"
    );
    drop(reserved);
    makes
        .room_for(&book, &costs, pinned_now())
        .await
        .expect("a make done with frees its room");
}

#[tokio::test(start_paused = true)]
async fn a_make_past_the_dollars_an_hour_is_refused_with_what_they_cost() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (makes, book, standing) =
        budgeted(dir.path(), r#"{"work": {"usd_an_hour_at_most": "0.20"}}"#);
    let refused = makes
        .room_for(&book, &standing.costs, pinned_now())
        .await
        .err()
        .expect("a make past the dollars an hour is refused");
    assert!(
        refused.contains("budget of at most 0.20 dollars an hour")
            && refused.contains("the 1 machines made and not let go cost 0.12 and it costs 0.12"),
        "the refusal says which limit and the counts: {refused}"
    );
    let free = offer::Costs {
        hourly: "0.00".to_owned(),
        currency: "USD".to_owned(),
    };
    makes
        .room_for(&book, &free, pinned_now())
        .await
        .expect("a machine that costs nothing fits");
}

// The r1 council (28 November), M1: a budget file that wasn't there, or
// left the realm out, let every make through.
#[tokio::test(start_paused = true)]
async fn makes_are_unbounded_without_a_budget_flag_and_refused_by_a_budget_not_seen() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (unnamed_realm, book, standing) = budgeted(dir.path(), "{}");
    let written = |name: &str, budget: &str| {
        let file = dir.path().join(name);
        fs::write(&file, budget).expect("the budget is written");
        Arc::new(Makes::at(Some(file), "work"))
    };
    Arc::new(Makes::at(None, "work"))
        .room_for(&book, &standing.costs, pinned_now())
        .await
        .expect("a node asked for no cap makes without bound");
    let refusing = [
        (unnamed_realm, "names none for work, so nothing is made"),
        (
            written("home.json", r#"{"home": {"machines_at_most": 9}}"#),
            "names none for work, so nothing is made",
        ),
        (
            Arc::new(Makes::at(Some(dir.path().join("none.json")), "work")),
            "isn't there, so nothing is made",
        ),
        (
            written("broken.json", r#"{"work": {"machines": 4}}"#),
            "doesn't read, so nothing is made",
        ),
    ];
    for (makes, said) in refusing {
        let began = tokio::time::Instant::now();
        let refused = makes
            .room_for(&book, &standing.costs, pinned_now())
            .await
            .err()
            .expect("a budget asked for but not seen refuses every make");
        assert!(refused.contains(said), "{refused}");
        assert_eq!(
            began.elapsed(),
            Duration::ZERO,
            "at once, as no room will come"
        );
    }
}

// The r1 council (28 November), M2: a make whose line the book couldn't
// keep let its reservation go, so the next make passed the budget.
#[tokio::test(start_paused = true)]
async fn a_make_the_book_cant_keep_counts_against_the_budget_till_it_ends() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let file = dir.path().join("budget.json");
    fs::write(&file, r#"{"work": {"machines_at_most": 1}}"#).expect("the budget is written");
    let makes = Arc::new(Makes::at(Some(file), "work"));
    let book = Book::at(dir.path().join("made.jsonl")).of_realm("work");
    let now = pinned_now();
    let made = made_by(
        "/nowhere/lend",
        "kestrel",
        now + jiff::SignedDuration::from_hours(2),
    );
    let reserved = makes
        .room_for(&book, &made.costs, pinned_now())
        .await
        .expect("the first make is within the budget");
    let unwritable = Book::at(dir.path().join("no-folder").join("made.jsonl")).of_realm("work");
    fs::write(dir.path().join("no-folder"), "a file, not a folder").expect("in the way");
    reserved.booked(&unwritable, &made, now);

    let refused = makes
        .room_for(&book, &made.costs, pinned_now())
        .await
        .err()
        .expect("the make the book lost still counts");
    assert!(refused.contains("as 1 are made"), "{refused}");
    tokio::time::sleep(Duration::from_secs(2 * 60 * 60)).await;
    makes
        .room_for(&book, &made.costs, pinned_now())
        .await
        .expect("once its make has ended it no longer counts");
}

#[tokio::test]
async fn starts_pack_onto_a_room_with_room_before_any_make() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let shared = made_for(dir.path(), &[("tern", "P9R1KI")]);
    fs::write(dir.path().join(made::AGENT_ROOMS), "tern\n").expect("named a room");
    shared.lock().promised.insert("tern".to_owned(), 3);
    let agent = Admits::Asker("QK4T7Z".to_owned());
    let placed = || match shared.place(
        &work(vec![Need::Reach("basin".to_owned())]),
        Counts::Always,
        None,
        Screen::Ground,
        &agent,
    ) {
        Placement::Placed { machine, .. } => Some(machine),
        _ => None,
    };
    let tern = || Some("tern".to_owned());
    assert_eq!(
        [placed(), placed(), placed()],
        [tern(), tern(), tern()],
        "a second and a third start land on the room made, so none is made for them"
    );
    assert_eq!(
        placed(),
        None,
        "past the sessions it holds, a start goes to no room, and only then is one made"
    );
}

#[test]
fn a_made_machine_reaches_world_and_carries_its_taint_only_as_its_make_says() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let shared = made_for(dir.path(), &[]);
    for name in ["tern", "wren", "kestrel"] {
        shared
            .store
            .put_machine(&claiming(name, &["basin", WORLD]))
            .expect("what it says is kept");
    }
    // Made for the person, whose work below may then be placed on it.
    let mut marked = made_by("/usr/bin/lend", "tern", a_day_out());
    marked.asker = Some(made::PERSON.to_owned());
    marked.marks = Some(world_marks());
    shared.book_for(&marked);
    // Kept before makes said their marks.
    shared.book_for(&made_by("/usr/bin/lend", "kestrel", a_day_out()));

    let others: BTreeMap<String, facts::Machine> = shared
        .others()
        .into_iter()
        .map(|one| (one.name.clone(), one))
        .collect();
    let tern = &others["tern"];
    assert!(
        reaches_world(tern) && world_tainted(tern),
        "the machine its maker marked reaches world and carries its taint"
    );
    assert!(
        tern.declared
            .as_ref()
            .is_some_and(|declared| declared.reach.iter().any(|one| one == "basin")),
        "and still reaches what it says it does"
    );
    for name in ["wren", "kestrel"] {
        assert!(
            !reaches_world(&others[name]) && !world_tainted(&others[name]),
            "{name}, unmarked, doesn't reach world for saying so"
        );
    }

    let mut world_work = work(vec![Need::Reach(WORLD.to_owned())]);
    world_work.tolerates = vec![WORLD.to_owned()];
    let person = Admits::Asker(made::PERSON.to_owned());
    let placed =
        |work: &Work| match shared.place(work, Counts::Never, None, Screen::Ground, &person) {
            Placement::Placed { machine, .. } => Some(machine),
            _ => None,
        };
    assert_eq!(
        placed(&world_work).as_deref(),
        Some("tern"),
        "world work lands only on the machine its maker marked"
    );
    let mut on_tern = work(vec![Need::Machine("tern".to_owned())]);
    assert_eq!(
        placed(&on_tern),
        None,
        "work not naming world never lands on a world machine"
    );
    on_tern.tolerates = vec![WORLD.to_owned()];
    assert_eq!(placed(&on_tern).as_deref(), Some("tern"));
}

#[test]
fn a_machine_whose_make_cant_be_read_marks_nothing_and_takes_nothing_unmarked() {
    let demand = Demand::of(demand::Given::default(), "work");
    let mut kestrel = claiming("kestrel", &["basin", WORLD]);
    let doubt = Doubt::Of {
        machines: BTreeMap::from([("kestrel".to_owned(), BTreeSet::from([None]))]),
        why: "line 3 was cut short".to_owned(),
    };
    demand.mark(&mut kestrel, &doubt);
    assert!(
        !reaches_world(&kestrel),
        "a machine whose make may be lost doesn't reach world"
    );
    assert!(
        world_tainted(&kestrel),
        "and carries the world taint, so nothing unmarked lands on it"
    );

    let mut wren = claiming("wren", &["basin"]);
    demand.mark(&mut wren, &Doubt::Any("it can't be read".to_owned()));
    assert!(
        !world_tainted(&wren),
        "a doubt naming no machine taints none this node didn't make"
    );
}

#[test]
fn a_machine_that_carried_the_world_taint_keeps_it_till_let_go() {
    let demand = Demand::of(demand::Given::default(), "work");
    let mut made = made_by("/usr/bin/lend", "tern", a_day_out());
    made.marks = Some(world_marks());
    demand.booked(&made);
    let mut tern = claiming("tern", &[]);
    demand.mark(&mut tern, &Doubt::None);
    assert!(world_tainted(&tern));

    // A make of its name since, marking nothing, as one lost and made
    // again might.
    let mut again = made.clone();
    again.marks = None;
    "tern-again".clone_into(&mut again.place);
    demand.booked(&again);
    let mut tern = claiming("tern", &[]);
    demand.mark(&mut tern, &Doubt::None);
    assert!(
        world_tainted(&tern),
        "a machine that carried the world taint keeps it, whatever is said since"
    );

    demand.unbooked(&again);
    let mut tern = claiming("tern", &[]);
    demand.mark(&mut tern, &Doubt::None);
    assert!(
        !world_tainted(&tern),
        "once let go, it carries it no longer"
    );
}

#[test]
fn a_via_machine_is_marked_only_by_its_via_marks() {
    let harbour = Program::parse("/usr/bin/lend:harbour-1").expect("a --via");
    let skiff = Program::parse("/usr/bin/lend:skiff-1").expect("a --via");
    let given = demand::via_marks(
        &[harbour.clone(), skiff.clone()],
        vec![Via::of(r#"harbour-1={"reach":["world"],"taints":[]}"#).expect("marks")],
    )
    .expect("each marks a --via");
    harbour.named.set("harbour".to_owned()).expect("named once");
    skiff.named.set("osprey".to_owned()).expect("named once");
    let demand = Demand::of(
        demand::Given {
            via_marks: given,
            makes_within: None,
            ..demand::Given::default()
        },
        "work",
    );
    let mut marked = claiming("harbour", &["basin"]);
    demand.mark(&mut marked, &Doubt::None);
    assert!(
        reaches_world(&marked),
        "a --via machine the person's configuration marks reaches world"
    );
    let mut unmarked = claiming("osprey", &[WORLD]);
    unmarked
        .declared
        .as_mut()
        .expect("declared")
        .taints
        .push(world_taint());
    demand.mark(&mut unmarked, &Doubt::None);
    assert!(
        !reaches_world(&unmarked) && world_tainted(&unmarked),
        "one with none is read as unmade: no world, its own taints kept"
    );

    assert!(
        demand::via_marks(&[skiff], vec![("harbour-1".to_owned(), Via::default())])
            .err()
            .is_some_and(|why| why.contains("no --via dials it")),
        "marks for a place no --via dials are refused"
    );
}

#[test]
fn via_marks_read_as_a_place_and_its_marks() {
    let said = concat!(
        r#"wren-1={"reach":["world"],"#,
        r#""taints":[{"key":"world","effect":"never","why":"a world machine"}]}"#,
    );
    let (place, via) = Via::of(said).expect("they read");
    assert_eq!(
        (place.as_str(), via.marks, via.costs),
        ("wren-1", world_marks(), None)
    );
    for wrong in [
        "wren-1",
        r#"={"reach":[]}"#,
        "wren-1={",
        r#"wren-1={"reaches":[]}"#,
        r#"wren-1={"costs":{"hourly":"cheap","currency":"USD"}}"#,
        r#"wren-1={"costs":{"hourly":"0.12","currency":"dollars"}}"#,
        // The person's own word is read whole or not at all, as a
        // machine's own file is: a slip is told, never read as `never`.
        r#"wren-1={"taints":[{"key":"world","effect":"prefer-not","why":"a world machine"}]}"#,
    ] {
        assert!(Via::of(wrong).is_err(), "{wrong} is refused");
    }
}

// 9R6RA6 (1c05a5a5, 29 November): machines made by hand are dialled
// `--via`, so no make's line keeps their cost and the budget never
// counted them.
#[tokio::test(start_paused = true)]
async fn a_via_machine_given_a_cost_is_counted_by_the_budget_once_it_links() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let budget = r#"{"work": {"usd_an_hour_at_most": "0.30"}}"#;
    let (_, book, standing) = budgeted(dir.path(), budget);
    let costing = r#"{"costs":{"hourly":"0.12","currency":"USD"}}"#;
    let harbour = Program::parse("/usr/bin/lend:harbour-1").expect("a --via");
    let skiff = Program::parse("/usr/bin/lend:skiff-1").expect("a --via");
    let wren = Program::parse("/usr/bin/lend:wren-1").expect("a --via");
    let programs = [harbour.clone(), skiff.clone(), wren.clone()];
    let said = [
        ("harbour-1", costing),
        ("skiff-1", costing),
        ("wren-1", "{}"),
    ]
    .into_iter()
    .map(|(place, marks)| Via::of(&format!("{place}={marks}")).expect("it reads"))
    .collect();
    let demand = Demand::of(
        demand::Given {
            via_marks: demand::via_marks(&programs, said).expect("each marks a --via"),
            makes_within: Some(dir.path().join("budget.json")),
            ..demand::Given::default()
        },
        "work",
    );

    wren.named.set("wren".to_owned()).expect("named once");
    skiff
        .named
        .set(standing.machine.clone())
        .expect("named once");
    let room = demand
        .makes
        .room_for(&book, &standing.costs, pinned_now())
        .await;
    let reserved = room.expect("one costing nothing counts nothing, one made and dialled once");
    drop(reserved);

    harbour.named.set("harbour".to_owned()).expect("named once");
    let refused = demand
        .makes
        .room_for(&book, &standing.costs, pinned_now())
        .await
        .err()
        .expect("a linked machine's cost counts against the budget");
    assert!(
        refused.contains("the 2 machines made and not let go cost 0.24 and it costs 0.12")
            && refused.contains("counting 1 linked by --via"),
        "the refusal counts it and says so: {refused}"
    );
}

// The r1 council (28 November), M4: the world taint a machine carried
// was kept only in its maker's memory, so a node started again let a
// world machine whose marks named no taint take ground work.
#[test]
fn a_node_started_again_keeps_world_machines_off_ground_work() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let book = Book::at(dir.path().join("made.jsonl")).of_realm("work");
    // Made for the person, whose work below may then be placed on it.
    let mut tern = made_by("/usr/bin/lend", "tern", a_day_out());
    tern.asker = Some(made::PERSON.to_owned());
    tern.marks = Some(Marks {
        reach: vec![WORLD.to_owned()],
        taints: Vec::new(),
    });
    book.made(&tern).expect("the make is booked");

    // Started again: only the book and its command line say what it made.
    let harbour = Program::parse("/usr/bin/lend:harbour-1").expect("a --via");
    let via = Via::of(r#"harbour-1={"reach":["world"],"taints":[]}"#).expect("marks");
    let mut given = bare("/nowhere/steer".into(), None);
    given.book = book.clone();
    given.demand = demand::Given {
        via_marks: demand::via_marks(std::slice::from_ref(&harbour), vec![via])
            .expect("it marks a --via"),
        makes_within: None,
        ..demand::Given::default()
    };
    let membership = Realm {
        name: "work".to_owned(),
        machine: "skiff".to_owned(),
    };
    let (to_dial, _) = mpsc::unbounded_channel();
    let (shared, _) = Shared::of(
        Memory::default(),
        (membership.hello(), "/nowhere/node".into()),
        given,
        to_dial,
    );
    let (standing, mut redialled) = mpsc::unbounded_channel();
    redial_standing(
        &book,
        &["/usr/bin/lend".to_owned()],
        &shared.store,
        &standing,
    );
    while let Ok((made, _)) = redialled.try_recv() {
        shared.book_for(&made);
    }
    harbour.named.set("harbour".to_owned()).expect("named once");
    for name in ["tern", "harbour"] {
        shared
            .store
            .put_machine(&claiming(name, &["basin"]))
            .expect("what it says is kept");
    }

    let person = Admits::Asker(made::PERSON.to_owned());
    for name in ["tern", "harbour"] {
        let mut on_it = work(vec![Need::Machine(name.to_owned())]);
        let placed = |work: &Work| {
            matches!(
                shared.place(work, Counts::Never, None, Screen::Ground, &person),
                Placement::Placed { .. }
            )
        };
        assert!(
            !placed(&on_it),
            "{name}, marked to reach world, takes no ground work once started again"
        );
        on_it.tolerates = vec![WORLD.to_owned()];
        assert!(placed(&on_it), "{name} still takes work naming world");
    }
}

// A machine linked but not yet shown to take work had no way to be kept
// from it but its own word, which an image the person can't change says.
#[test]
fn the_taints_file_keeps_work_off_a_machine_till_its_line_goes() {
    use std::os::unix::fs::PermissionsExt as _;
    let dir = tempfile::tempdir().expect("a temporary folder");
    let taints = dir.path().join("vias-taints");
    fs::write(&taints, "harbour unshown not yet shown\n").expect("written");
    fs::set_permissions(&taints, fs::Permissions::from_mode(0o644)).expect("set");
    // The node's book is kept in the test's folder, so nothing it writes
    // lands elsewhere; the taint finds harbour by the name it says alone.
    let mut given = bare("/nowhere/steer".into(), None);
    given.book = Book::at(dir.path().join("made.jsonl")).of_realm("work");
    given.demand = demand::Given {
        taints: Some(taints.clone()),
        ..demand::Given::default()
    };
    let membership = Realm {
        name: "work".to_owned(),
        machine: "skiff".to_owned(),
    };
    let (to_dial, _) = mpsc::unbounded_channel();
    let (shared, _) = Shared::of(
        Memory::default(),
        (membership.hello(), "/nowhere/node".into()),
        given,
        to_dial,
    );
    shared
        .store
        .put_machine(&claiming("harbour", &["basin"]))
        .expect("what it says is kept");

    let person = Admits::Asker(made::PERSON.to_owned());
    let mut on_it = work(vec![Need::Machine("harbour".to_owned())]);
    let placed = |work: &Work| {
        matches!(
            shared.place(work, Counts::Never, None, Screen::Ground, &person),
            Placement::Placed { .. }
        )
    };
    assert!(
        !placed(&on_it),
        "a machine the file taints takes no work that doesn't tolerate it"
    );
    on_it.tolerates = vec!["unshown".to_owned()];
    assert!(placed(&on_it), "work tolerating the taint still goes there");

    fs::write(&taints, "# shown now\n").expect("written");
    on_it.tolerates.clear();
    assert!(
        !placed(&on_it),
        "its line gone at one read, which may have caught a write part-way, it waits"
    );
    assert!(
        placed(&on_it),
        "read again unchanged, it takes work again with no restart"
    );
}

// A taints file refused as the node started keeps work off every machine,
// so one made for work nowhere else takes would be held off it too, and
// let go unused, at each start until the file can be read.
#[tokio::test]
async fn no_machine_is_made_while_the_taints_file_was_never_read() {
    use std::os::unix::fs::PermissionsExt as _;
    let dir = tempfile::tempdir().expect("a temporary folder");
    let taints = dir.path().join("vias-taints");
    fs::write(&taints, "harbour unshown not yet shown\n").expect("written");
    fs::set_permissions(&taints, fs::Permissions::from_mode(0o666)).expect("set");
    let mut given = bare("/nowhere/steer".into(), None);
    given.demand = demand::Given {
        taints: Some(taints.clone()),
        ..demand::Given::default()
    };
    let membership = Realm {
        name: "work".to_owned(),
        machine: "skiff".to_owned(),
    };
    let (to_dial, _) = mpsc::unbounded_channel();
    let (shared, _) = Shared::of(
        Memory::default(),
        (membership.hello(), "/nowhere/node".into()),
        given,
        to_dial,
    );
    let start = || Start {
        title: None,
        owner: None,
        work: work(Vec::new()),
        folder: None,
        command: vec!["pi".to_owned()],
        may_cost: true,
        carries: false,
        none_joined: false.into(),
        once: None,
        strict: false,
        zone: None,
        made_by: None,
        asked: None,
        starter: None,
    };
    for refused in [
        shared
            .start_on_free(start(), "nowhere".to_owned(), None, None)
            .await,
        shared.start_on_made(start(), &[], None, None).await,
    ] {
        let why = refused.expect_err("no machine is made");
        assert!(
            why.contains("the taints file"),
            "it says the taints file holds it: {why}"
        );
    }
    fs::set_permissions(&taints, fs::Permissions::from_mode(0o644)).expect("set");
    let why = shared
        .start_on_free(start(), "nowhere".to_owned(), None, None)
        .await
        .expect_err("nothing offers a machine to make");
    assert!(
        !why.contains("the taints file"),
        "read at last, makes go on as before: {why}"
    );
}

/// A way in to wren, whose far end says its hello, that it holds nothing,
/// that it leaves within a day, and that it has handed over, each time it
/// is dialled, and which tells
/// `released` each time it lets wren go.
struct HandsOver {
    dialled: mpsc::UnboundedSender<()>,
    released: mpsc::UnboundedSender<()>,
}

impl Dial for HandsOver {
    fn describe(&self) -> String {
        "a way in to wren, which hands over".to_owned()
    }

    fn dial(&self, _realm: &str) -> impl Future<Output = io::Result<Connection>> + Send {
        let _ = self.dialled.send(());
        let (near, far) = tokio::io::duplex(4096);
        tokio::spawn(async move {
            let (far_reading, mut far_writing) = tokio::io::split(far);
            let mut lines = BufReader::new(far_reading).lines();
            // Our hello comes first; what follows it is left unread.
            if !matches!(lines.next_line().await, Ok(Some(_))) {
                return;
            }
            let wren = Realm {
                name: "work".to_owned(),
                machine: "wren".to_owned(),
            };
            // Only a machine heard to declare its leaving is let go.
            let mut leaving = facts::measure("wren", &facts::Sources::nowhere());
            leaving.declared = Some(
                serde_json::from_value(serde_json::json!({
                    "reach": [], "outlives": [], "costs_money": true, "taints": [],
                    "leaves_at": jiff::Timestamp::now() + jiff::SignedDuration::from_hours(24),
                }))
                .expect("a declaration"),
            );
            let said = [
                link::Frame::Hello(wren.hello()),
                link::Frame::Have {
                    messages: Vec::new(),
                    living: Some(Vec::new()),
                },
                link::Frame::Machine(Box::new(leaving)),
                link::Frame::HandedOver,
            ];
            for frame in said {
                let mut line = serde_json::to_vec(&frame).expect("a frame is written");
                line.push(b'\n');
                if far_writing.write_all(&line).await.is_err() {
                    return;
                }
            }
            // Held open till this end leaves, so the link ends as handed
            // over rather than as wren leaving.
            while let Ok(Some(_)) = lines.next_line().await {}
        });
        std::future::ready(Ok(Connection {
            releases: true,
            ..piped(near)
        }))
    }

    fn there(&self, words: &[String]) -> Vec<String> {
        let mut there = vec!["into-wren".to_owned()];
        there.extend_from_slice(words);
        there
    }

    fn release(&self) -> impl Future<Output = Option<io::Result<()>>> + Send {
        let _ = self.released.send(());
        std::future::ready(Some(Ok(())))
    }
}

// The r1 council (28 November), M5: nothing drove a room's link past its
// handover, dialled again while kept rather than released.
#[tokio::test]
async fn a_room_kept_past_its_handover_is_dialled_again_and_released_once_not_kept() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (dialled, mut dials) = mpsc::unbounded_channel();
    let (released, mut lettings_go) = mpsc::unbounded_channel();
    let kept = Arc::new(AtomicBool::new(true));
    let keeps = Arc::clone(&kept);
    let membership = Realm {
        name: "work".to_owned(),
        machine: "skiff".to_owned(),
    };
    let keeping = tokio::spawn(keep_linked(
        Arc::new(HandsOver { dialled, released }),
        Memory::default(),
        membership,
        (None, starting_in(dir.path()), Refusals::default()),
        Whose::Made,
        move || keeps.load(Ordering::SeqCst),
    ));

    dials.recv().await.expect("the room is dialled");
    tokio::time::timeout(PATIENCE, dials.recv())
        .await
        .expect("a room kept past its handover is dialled again")
        .expect("the link is kept");
    assert!(
        lettings_go.try_recv().is_err(),
        "and isn't released while it is kept"
    );

    kept.store(false, Ordering::SeqCst);
    let linked = tokio::time::timeout(PATIENCE, keeping)
        .await
        .expect("once not kept, its next handover lets it go")
        .expect("the link's keeping runs");
    assert_eq!(linked, Linked::HandedOver);
    lettings_go.try_recv().expect("it was released");
}
