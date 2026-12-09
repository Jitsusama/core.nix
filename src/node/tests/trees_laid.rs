//! The tests of a quest's own trees arriving at a machine that holds
//! all the sessions it may: the second start a whole carry asks of
//! the machine it goes to, which puts trees in place and ends, opening
//! no session. What the node a carry leaves places of it, and what
//! the node it is relayed to starts of it, each by what it can prove.

use super::makers::{BESIDE, Keeps, MAKER, a_room, relayed_as};
use super::starter_said::{arriving, ends_link_with};
use super::*;

/// The quest whose trees are relayed to the room these tests fill.
const QUEST: &str = "QEST-20261107-HARBOR";

/// What a machine holding all it may says of a start it refuses.
const FULL: &str = "holds the 1 sessions it holds at most";

/// Has the room `link` is declare that it holds one session at most.
fn holds_one_at_most(link: &Shared<Memory>) {
    let said = fs::read(&link.declared).expect("it declares");
    let mut said: Value = serde_json::from_slice(&said).expect("it is JSON");
    said["sessions_at_most"] = json!(1);
    fs::write(
        &link.declared,
        serde_json::to_vec(&said).expect("it is JSON"),
    )
    .expect("this machine's declaration is written");
}

/// Skiff, a room holding one session at most whose node placed a
/// start on it a moment ago, as the session's own start of a whole
/// carry is placed before its trees', so it holds all it may; with
/// the start its tests relay and when that start was placed.
fn a_room_filled(dir: &Path) -> (Shared<Memory>, Start, jiff::Timestamp) {
    let (link, fenced) = a_room(dir, Keeps::AsAWorker, false);
    holds_one_at_most(&link);
    let placed = jiff::Timestamp::now();
    link.lock().starts.placed("skiff", placed);
    (link, fenced, placed)
}

// The order of the work (9 December 2026), a bar of the node easing
// itself: a whole carry asks two starts of the machine it goes to,
// its session's and its quest's own trees', and a room with one
// place left took the first and refused the second as full, so the
// session stood there without the trees no session held. The trees'
// arrival opens no session, so the room starts it holding all it
// may, where the end of its link with the machine those words name
// relayed it over a link a key proved, and counts no start for it:
// with the first start's place given back, a session still begins.
#[tokio::test]
async fn a_room_holding_all_it_may_starts_the_quests_own_trees_a_proved_end_relays() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (mut link, fenced, placed) = a_room_filled(dir.path());
    ends_link_with(&mut link, dir.path(), MAKER);
    ends_link_with(&mut link, dir.path(), BESIDE);
    let heron = arriving(&fenced, "s-heron", MAKER, Some("WCJQSG"));
    let refused = relayed_as(&link, dir.path(), (MAKER, true, true), heron.clone())
        .await
        .expect_err("a session's arrival is refused a room holding all it may");
    assert!(
        refused.contains(FULL),
        "in the full room's words: {refused}"
    );
    for (what, marked, by) in [
        ("its maker's order", (MAKER, true, true), Some("WCJQSG")),
        ("its maker's person", (MAKER, true, true), None),
        (
            "a room beside's order",
            (BESIDE, true, false),
            Some("WCJQSG"),
        ),
        ("a room beside's person", (BESIDE, true, false), None),
    ] {
        let trees = arriving(&fenced, QUEST, marked.0, by);
        let began = relayed_as(&link, dir.path(), marked, trees).await;
        assert!(
            began.is_ok(),
            "the trees of {what} begin in a room holding all it may: {began:?}"
        );
    }
    let refused = relayed_as(&link, dir.path(), (MAKER, true, true), heron.clone())
        .await
        .expect_err("a session's arrival is refused it still");
    assert!(
        refused.contains(FULL),
        "in the full room's words: {refused}"
    );
    link.lock().starts.unplaced("skiff", placed);
    let began = relayed_as(&link, dir.path(), (MAKER, true, true), heron).await;
    assert!(
        began.is_ok(),
        "the trees' starts counted none, so with the first's place given back a session \
         begins: {began:?}"
    );
}

// The same order: the words of a start prove nothing of who carried
// it, so a room holding all it may starts no trees but those the
// machine their words name relayed, by the end holding this node's
// claim on that machine, over a link a key proved, word for word.
// Each of the rest is refused as full, as it was.
#[tokio::test]
async fn a_room_holding_all_it_may_starts_no_trees_relayed_any_other_way() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (mut link, fenced, _placed) = a_room_filled(dir.path());
    ends_link_with(&mut link, dir.path(), MAKER);
    let trees = |from: &str| arriving(&fenced, QUEST, from, Some("WCJQSG"));
    let mut shaped = trees(MAKER);
    shaped.command.push("one word more".to_owned());
    for (what, marked, start) in [
        ("no key proved", (MAKER, false, true), trees(MAKER)),
        ("no claim held on", (BESIDE, true, false), trees(BESIDE)),
        (
            "they left another than",
            (MAKER, true, true),
            trees("kestrel"),
        ),
        (
            "they name in other letters",
            (MAKER, true, true),
            trees("TERN"),
        ),
        ("only shaped as from", (MAKER, true, true), shaped),
    ] {
        let refused = relayed_as(&link, dir.path(), marked, start)
            .await
            .expect_err("it is refused a room holding all it may");
        assert!(
            refused.contains(FULL),
            "trees {what} {marked:?} are refused in the full room's words: {refused}"
        );
    }
}

/// The arrival of `quest`'s own trees that tern left by no order,
/// placed as `fenced` is.
fn trees_of(fenced: &Start, quest: &str) -> Start {
    let one = crate::carry::Done {
        session: quest.to_owned(),
        started_before: None,
    };
    let asked = crate::carry::arriving(quest, MAKER, "skiff", &one, None);
    Start {
        command: asked.command,
        ..fenced.clone()
    }
}

/// A room filled as [`a_room_filled`] fills one, the end of its link
/// with its maker standing, that keeps its holds in `dir`.
fn a_room_filled_holding(dir: &Path) -> (Shared<Memory>, Start) {
    let (mut link, fenced, _placed) = a_room_filled(dir);
    ends_link_with(&mut link, dir, MAKER);
    link.held = dir.join("held");
    (link, fenced)
}

/// Has the room `link` is hold the arrival of `quest`'s own trees
/// that tern left, as hold `held`: its record beside its socket, held
/// by this process, so it reads as running.
fn runs_the_trees_of(link: &Shared<Memory>, held: &str, quest: &str) {
    let one = crate::carry::Done {
        session: quest.to_owned(),
        started_before: None,
    };
    let trees = crate::carry::arriving(quest, MAKER, "skiff", &one, None);
    fs::create_dir_all(&link.held).expect("the holders' folder is made");
    let record = json!({"id": held, "command": trees.command, "folder": "/",
                        "holder": std::process::id(), "pid": 0, "parked": false,
                        "since": "2026-12-09T06:00:00Z", "windows": []});
    fs::write(link.held.join(format!("{held}.json")), record.to_string()).expect("its record");
    fs::write(hold::socket(&link.held, held), b"").expect("its socket stands");
}

/// What `link` answers the trees of `quest` its maker's end relays
/// over a link a key proved.
async fn trees_relayed(
    link: &Shared<Memory>,
    dir: &Path,
    fenced: &Start,
    quest: &str,
) -> Result<&'static str, String> {
    relayed_as(link, dir, (MAKER, true, true), trees_of(fenced, quest)).await
}

// The order of the work (9 December 2026), the room's half of what
// the trees' pass loosened: a room can't see the carry its trees are
// of, so the end of a proved link could stack such arrivals on it
// past its count, bounded by its load alone. A room starts outside
// its count the trees of no quest whose trees' arrival runs there
// already: a second is weighed as any start, so refused a room
// holding all it may, while another quest's still begins.
#[tokio::test]
async fn a_room_where_a_quests_trees_arrival_runs_weighs_a_second_as_any_start() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (link, fenced) = a_room_filled_holding(dir.path());
    runs_the_trees_of(&link, "hharbor", QUEST);
    let refused = trees_relayed(&link, dir.path(), &fenced, QUEST)
        .await
        .expect_err("a second arrival of the quest's trees is weighed as any start");
    assert!(
        refused.contains(FULL),
        "in the full room's words: {refused}"
    );
    let began = trees_relayed(&link, dir.path(), &fenced, "QEST-20261107-WHARF1").await;
    assert!(
        began.is_ok(),
        "another quest's trees begin there still: {began:?}"
    );
}

/// Other quests whose trees a room of these tests holds.
const OTHERS: [&str; 4] = [
    "QEST-20261107-WHARF1",
    "QEST-20261107-WHARF2",
    "QEST-20261107-WHARF3",
    "QEST-20261107-WHARF4",
];

// The same order: and it starts outside its count no more than four
// trees' arrivals at once, whatever quests they are of. With four
// running, one more is weighed as any start.
#[tokio::test]
async fn a_room_where_four_trees_arrivals_run_weighs_one_more_as_any_start() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (link, fenced) = a_room_filled_holding(dir.path());
    for (at, quest) in OTHERS.iter().enumerate() {
        runs_the_trees_of(&link, &format!("hwharf{at}"), quest);
    }
    let refused = trees_relayed(&link, dir.path(), &fenced, QUEST)
        .await
        .expect_err("a fifth trees' arrival is weighed as any start");
    assert!(
        refused.contains(FULL),
        "in the full room's words: {refused}"
    );
}

// The same order, its other side: with three running, a fourth
// quest's trees still begin in a room holding all it may.
#[tokio::test]
async fn a_room_where_three_trees_arrivals_run_starts_a_fourth_holding_all_it_may() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (link, fenced) = a_room_filled_holding(dir.path());
    for (at, quest) in OTHERS[..3].iter().enumerate() {
        runs_the_trees_of(&link, &format!("hwharf{at}"), quest);
    }
    let began = trees_relayed(&link, dir.path(), &fenced, QUEST).await;
    assert!(
        began.is_ok(),
        "a fourth quest's trees begin in a room holding all it may: {began:?}"
    );
}

/// Has `link` hold what it starts with a holder that answers the
/// first start given it only once a file `go` stands in `dir`, or
/// after ten seconds, and every later one at once; and begins the
/// arrival of `quest`'s trees its maker's end relays, answering
/// once that holder was asked, with whether it began in the end.
async fn begins_slowly(
    link: &mut Shared<Memory>,
    dir: &Path,
    fenced: &Start,
    quest: &str,
) -> tokio::task::JoinHandle<bool> {
    let (holder, at) = (dir.join("slow"), dir.display());
    crate::stand_in::program(
        &holder,
        &format!(
            "#!/bin/sh\nif [ ! -e {at}/reached ]; then\n  : > {at}/reached\n  tries=0\n  \
             while [ ! -e {at}/go ] && [ $tries -lt 500 ]; do\n    sleep 0.02\n    \
             tries=$((tries + 1))\n  done\nfi\nprintf '%s\\n' \"$@\" > {at}/given\necho held\n"
        ),
    );
    link.starter = Some(Arc::new(Starter {
        program: holder,
        scope: start::Scope::None,
        kit: None,
        worker_socket: None,
    }));
    let first = tokio::spawn({
        let (link, start) = (link.clone(), trees_of(fenced, quest));
        async move {
            let relayed = Request::Relayed {
                from: MAKER.to_owned(),
                start,
                proven: true,
                made: true,
            };
            matches!(answered(&link, Ok(relayed)).await, Answer::Ok(_))
        }
    });
    let reached = dir.join("reached");
    eventually("the slow holder is asked", || reached.exists()).await;
    first
}

// The same order: a hold's record stands only once its holder
// answered, so arrivals asked together would each read the others
// as not running. The room counts each it is beginning among the
// four, from when it weighed it until its start answered: with
// three running and a fourth beginning, a fifth is weighed as any
// start, and begins once the fourth's start answered and no hold of
// it runs.
#[tokio::test]
async fn a_room_counts_the_trees_arrival_it_is_beginning_among_the_four() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (mut link, fenced) = a_room_filled_holding(dir.path());
    for (at, quest) in OTHERS[..3].iter().enumerate() {
        runs_the_trees_of(&link, &format!("hwharf{at}"), quest);
    }
    let fourth = begins_slowly(&mut link, dir.path(), &fenced, QUEST).await;
    let refused = trees_relayed(&link, dir.path(), &fenced, OTHERS[3])
        .await
        .expect_err("a fifth asked as the fourth begins is weighed as any start");
    assert!(
        refused.contains(FULL),
        "in the full room's words: {refused}"
    );
    fs::write(dir.path().join("go"), b"").expect("the holder is told to answer");
    assert!(fourth.await.expect("it ends"), "the fourth began");
    let began = trees_relayed(&link, dir.path(), &fenced, OTHERS[3]).await;
    assert!(
        began.is_ok(),
        "with the fourth's start answered and no hold of it running, another's trees \
         begin: {began:?}"
    );
}

// The same order, what stood before it: a second arrival of one
// quest's trees asked while the first is beginning never reaches
// the count. Its session's word is held across the first's start,
// as any session being reopened is, so the second is refused
// outright.
#[tokio::test]
async fn a_second_arrival_of_a_quests_trees_is_refused_as_the_first_begins() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (mut link, fenced) = a_room_filled_holding(dir.path());
    let first = begins_slowly(&mut link, dir.path(), &fenced, QUEST).await;
    let refused = trees_relayed(&link, dir.path(), &fenced, QUEST)
        .await
        .expect_err("a second asked as the first begins is refused");
    assert!(
        refused.contains(&format!("{QUEST} is being reopened on skiff already")),
        "as a session being reopened is: {refused}"
    );
    fs::write(dir.path().join("go"), b"").expect("the holder is told to answer");
    assert!(first.await.expect("it ends"), "the first began");
}

// What our council (000222) found: the trees' pass asked only that
// a start's words be shaped as a quest's own trees' arrival, so one
// naming nothing a quest goes by, an empty word or one opening with
// a dash among them, was laid past the count too. Trees that name no
// quest's id are weighed as any start.
#[tokio::test]
async fn a_room_weighs_trees_that_name_no_quests_id_as_any_start() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (link, fenced) = a_room_filled_holding(dir.path());
    for named in ["", "--help", "QEST-HARBOR", "QEST-20261107-harbor"] {
        let refused = trees_relayed(&link, dir.path(), &fenced, named)
            .await
            .expect_err("trees naming no quest's id are weighed as any start");
        assert!(
            refused.contains(FULL),
            "trees naming {named:?} are refused in the full room's words: {refused}"
        );
    }
}

/// Skiff carrying HARBOR's session to tern, a room booked for HARBOR
/// by a make that promised one session at most, on which skiff
/// placed a start a moment ago, as the session's own start is placed
/// before its quest's trees', so tern holds all it may. It counts
/// the starts it asks, as the clone of a node that carries a carry
/// on does. Where `shared_room` says so, agent-rooms names tern, so
/// it takes any agent's start by no carry's line.
async fn carrying_to_tern_filled(
    dir: &Path,
    shared_room: bool,
) -> (Shared<Memory>, tokio::task::JoinHandle<()>) {
    let (mut shared, tern) = carrying_to_tern(dir, Some("HARBOR")).await;
    shared.carry_starts = Some(Arc::default());
    if shared_room {
        let socket = dir.join("skiff").join("work.sock");
        fs::write(socket.with_file_name(made::AGENT_ROOMS), "tern\n").expect("named");
    }
    let stays = jiff::Timestamp::now() + jiff::SignedDuration::from_hours(24 * 40);
    let mut made = made_by("/usr/bin/lend", "tern", stays);
    made.asker = Some("HARBOR".to_owned());
    made.sessions_at_most = Some(1);
    shared.book_for(&made);
    shared.lock().starts.placed("tern", jiff::Timestamp::now());
    (shared, tern)
}

/// The count `skiff` keeps of the starts the carry it carries on
/// asked.
fn starts_counted(skiff: &Shared<Memory>) -> Arc<CarryStarts> {
    skiff.carry_starts.clone().expect("it counts its starts")
}

// The same order, at the node a carry leaves: its placement refused
// the trees' start a machine its own count read as full, before any
// link was asked. Where this node kept the carry those trees are
// of, their start is placed on a machine holding all it may and
// asked of it, once a start of that carrying began, and counts no
// start there beside that one. In the room its session's own make
// booked, and in one agent-rooms names besides.
#[tokio::test]
async fn the_trees_of_a_carry_kept_here_are_asked_of_a_machine_holding_all_it_may() {
    let agent = By::Agent(crate::declared::Kind::Fence);
    for shared_room in [false, true] {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let (shared, _tern) = carrying_to_tern_filled(dir.path(), shared_room).await;
        let _stops = Stops(shared.stopped.clone());
        keeps_harbours_carry(&shared, "HARBOR", "tern", jiff::SignedDuration::ZERO);
        // Its session's start began there.
        let starts = starts_counted(&shared);
        starts.asking();
        starts.sent();
        starts.answered(true);
        let answer =
            harbours_arrival_answered(&shared, agent, Some("HARBOR"), HARBOURS_QUEST).await;
        assert!(
            answer.starts_with("Started(") && relayed_to(dir.path(), "tern").len() == 1,
            "the trees' start is asked of tern, which holds all it may: {answer}"
        );
        assert_eq!(
            placed_on(&shared, "tern"),
            1,
            "the trees' start counts none placed on tern beside the first"
        );
    }
}

// What our council (000222) found: a start that went to a link is
// no start that began. The room may have refused the session, and
// the trees then went on alone into the room that had turned it
// away. Until a start of the carry began, its trees are weighed as
// any start: where its session's start went to tern's link and
// began nowhere, they are refused a tern holding all it may.
#[tokio::test]
async fn a_carry_whose_start_a_link_took_and_none_began_sends_no_trees_on() {
    let agent = By::Agent(crate::declared::Kind::Fence);
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (shared, _tern) = carrying_to_tern_filled(dir.path(), true).await;
    let _stops = Stops(shared.stopped.clone());
    keeps_harbours_carry(&shared, "HARBOR", "tern", jiff::SignedDuration::ZERO);
    let starts = starts_counted(&shared);
    starts.asking();
    starts.sent();
    starts.answered(false);
    let answer = harbours_arrival_answered(&shared, agent, Some("HARBOR"), HARBOURS_QUEST).await;
    assert!(
        answer.starts_with("refused: ")
            && answer.contains(FULL)
            && relayed_to(dir.path(), "tern").is_empty(),
        "the trees are refused tern and asked of no link: {answer}"
    );
}

// Found as our council's reading of the full room's words was
// traced: a carry this node carries on whose session's start its
// own placement answered nowhere has sent nothing on, and the node
// brings that session back here once every start it asked was
// answered so. Until a start of the carry began, its trees are
// weighed as any start, and refused the same machine: sent on
// alone they would leave the session closed here and started
// nowhere. So are trees asked before any session, as those of a
// carry that told none are.
#[tokio::test]
async fn a_carry_of_which_nothing_left_sends_no_trees_on_alone() {
    let agent = By::Agent(crate::declared::Kind::Fence);
    for asked in [&["s-harbour", HARBOURS_QUEST][..], &[HARBOURS_QUEST]] {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let (shared, _tern) = carrying_to_tern_filled(dir.path(), true).await;
        let _stops = Stops(shared.stopped.clone());
        keeps_harbours_carry(&shared, "HARBOR", "tern", jiff::SignedDuration::ZERO);
        for arriving in asked {
            let answer = harbours_arrival_answered(&shared, agent, Some("HARBOR"), arriving).await;
            assert!(
                answer.starts_with("refused: ")
                    && answer.contains(FULL)
                    && relayed_to(dir.path(), "tern").is_empty(),
                "the start of {arriving} is refused tern and asked of no link: {answer}"
            );
        }
        assert!(
            starts_counted(&shared).none_left(),
            "nothing of the carry left skiff, so its session is brought back here"
        );
    }
}

// The same order: a session's arrival takes a session's room, so it
// is refused a machine holding all it may, as it was; and so are
// trees no carry kept here brings, whose words alone prove nothing:
// none kept, one kept to another machine, and one another asked.
// The person's carry is ridden by no agent: its trees asked in the
// person's unordered words, or as an order naming the person, are
// refused too. Tern is a room agent-rooms names, so each is refused
// by the count and not by its booking.
#[tokio::test]
async fn a_machine_holding_all_it_may_is_asked_no_session_and_no_trees_of_no_carry_kept() {
    let agent = By::Agent(crate::declared::Kind::Fence);
    let now = jiff::SignedDuration::ZERO;
    let ordered = Some("HARBOR");
    for (what, kept, (asked_by, arriving)) in [
        (
            "a session's arrival",
            Some(("HARBOR", "tern")),
            (ordered, "s-harbour"),
        ),
        ("trees of no carry kept", None, (ordered, HARBOURS_QUEST)),
        (
            "trees of a carry kept to another machine",
            Some(("HARBOR", "wren")),
            (ordered, HARBOURS_QUEST),
        ),
        (
            "trees of a carry another asked",
            Some(("QUAY", "tern")),
            (ordered, HARBOURS_QUEST),
        ),
        (
            "trees of the person's carry an agent asks in the person's words",
            Some(("person", "tern")),
            (None, HARBOURS_QUEST),
        ),
        (
            "trees of the person's carry an agent orders as the person",
            Some(("person", "tern")),
            (Some("person"), HARBOURS_QUEST),
        ),
    ] {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let (shared, _tern) = carrying_to_tern_filled(dir.path(), true).await;
        let _stops = Stops(shared.stopped.clone());
        // A start of the carry began already, so its trees are held
        // from tern by the count alone.
        let starts = starts_counted(&shared);
        starts.asking();
        starts.answered(true);
        if let Some((by, to)) = kept {
            keeps_harbours_carry(&shared, by, to, now);
        }
        let answer = harbours_arrival_answered(&shared, agent, asked_by, arriving).await;
        assert!(
            answer.starts_with("refused: ")
                && answer.contains(FULL)
                && relayed_to(dir.path(), "tern").is_empty(),
            "{what} is refused tern, which holds all it may, and asked of no link: {answer}"
        );
    }
}

// What our council (000222) found no test held: the person's own
// carry, whose arrival says no order, has its trees asked of a
// machine holding all it may too, where the person asks them.
#[tokio::test]
async fn the_persons_own_trees_are_asked_of_a_machine_holding_all_it_may() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (shared, _tern) = carrying_to_tern_filled(dir.path(), true).await;
    let _stops = Stops(shared.stopped.clone());
    keeps_harbours_carry(&shared, "person", "tern", jiff::SignedDuration::ZERO);
    let starts = starts_counted(&shared);
    starts.asking();
    starts.answered(true);
    let answer = harbours_arrival_answered(&shared, By::Person, None, HARBOURS_QUEST).await;
    assert!(
        answer.starts_with("Started(") && relayed_to(dir.path(), "tern").len() == 1,
        "the person's trees are asked of tern, which holds all it may: {answer}"
    );
}

/// Has tern, which `skiff` carries to, read out of reach on a link
/// that dropped this moment, as a start naming it finds it between
/// two dials.
fn terns_link_dropped(skiff: &Shared<Memory>) {
    let known = skiff.store.machines();
    let mut tern = (known.into_iter())
        .find(|one| one.name == "tern")
        .expect("skiff knows tern");
    tern.state = Readiness::Unreachable;
    skiff.store.put_machine(&tern).expect("tern is kept");
    let now = jiff::Timestamp::now().as_millisecond();
    skiff.store.mark_ended("tern", now).expect("its ending");
}

/// Whether the log says a start waited for tern's dropped link.
fn waited_for_terns_link() -> bool {
    crate::lines::said().iter().any(|line| {
        line.contains("waited") && line.contains("for tern's link, which dropped lately")
    })
}

// What stood before our council's finding below, kept by it: a
// start waits for a dropped link only where being out of reach is
// all that keeps it from the machine it names. A session's arrival
// takes a session's room, so one bound for a tern that holds all
// it may waits for no link: the dial mends nothing of the count.
#[tokio::test(start_paused = true)]
async fn a_sessions_arrival_waits_for_no_dropped_link_to_a_machine_holding_all_it_may() {
    let agent = By::Agent(crate::declared::Kind::Fence);
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (shared, _tern) = carrying_to_tern_filled(dir.path(), true).await;
    let _stops = Stops(shared.stopped.clone());
    keeps_harbours_carry(&shared, "HARBOR", "tern", jiff::SignedDuration::ZERO);
    terns_link_dropped(&shared);
    let answer = harbours_arrival_answered(&shared, agent, Some("HARBOR"), "s-harbour").await;
    assert!(
        answer.starts_with("refused: ") && !waited_for_terns_link(),
        "refused with no wait for tern's link: {answer}, {:?}",
        crate::lines::said()
    );
}

// What our council (000222) found: the look ahead of a start that
// decides whether it waits for a dropped link weighed the trees as
// a session, so with tern holding all it may a link that dropped
// between a carry's two starts failed the trees at once, where any
// start with room waits for the next dial. The look weighs a start
// as its placing will: the trees of a carry kept here, a start of
// which began, wait for tern's link.
#[tokio::test(start_paused = true)]
async fn the_trees_of_a_carry_kept_here_wait_for_a_dropped_link_to_a_machine_holding_all_it_may() {
    let agent = By::Agent(crate::declared::Kind::Fence);
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (shared, _tern) = carrying_to_tern_filled(dir.path(), true).await;
    let _stops = Stops(shared.stopped.clone());
    keeps_harbours_carry(&shared, "HARBOR", "tern", jiff::SignedDuration::ZERO);
    let starts = starts_counted(&shared);
    starts.asking();
    starts.sent();
    starts.answered(true);
    terns_link_dropped(&shared);
    let answer = harbours_arrival_answered(&shared, agent, Some("HARBOR"), HARBOURS_QUEST).await;
    assert!(
        waited_for_terns_link(),
        "the trees' start waits for tern's link: {answer}, {:?}",
        crate::lines::said()
    );
}

/// Has the room `link` is declare that it holds `most` sessions at
/// most.
fn holds_at_most(link: &Shared<Memory>, most: u32) {
    let said = fs::read(&link.declared).expect("it declares");
    let mut said: Value = serde_json::from_slice(&said).expect("it is JSON");
    said["sessions_at_most"] = json!(most);
    let said = serde_json::to_vec(&said).expect("it is JSON");
    fs::write(&link.declared, said).expect("this machine's declaration is written");
}

/// Has the room `link` is keep a hold `held` of `command`, whose
/// holder is the process `holder`, with its socket where `socket`
/// says so.
fn holds_what(link: &Shared<Memory>, held: &str, command: &[String], holder: u32, socket: bool) {
    fs::create_dir_all(&link.held).expect("the holders' folder is made");
    let record = json!({"id": held, "command": command, "folder": "/",
                        "holder": holder, "pid": 0, "parked": false,
                        "since": "2026-12-09T06:00:00Z", "windows": []});
    fs::write(link.held.join(format!("{held}.json")), record.to_string()).expect("its record");
    if socket {
        fs::write(hold::socket(&link.held, held), b"").expect("its socket stands");
    }
}

// What our council (000224) found no test held: past the bound an
// arrival is weighed as any start, never refused for the bound
// alone. With the quest's trees' arrival running in a room that has
// a place, a second is placed there and counted, as any start is.
#[tokio::test]
async fn a_room_with_a_place_starts_a_quests_second_trees_arrival_and_counts_it() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (mut link, fenced, placed) = a_room_filled(dir.path());
    ends_link_with(&mut link, dir.path(), MAKER);
    link.held = dir.path().join("held");
    holds_at_most(&link, 2);
    runs_the_trees_of(&link, "hharbor", QUEST);
    let refused = trees_relayed(&link, dir.path(), &fenced, QUEST).await;
    assert!(
        refused
            .as_ref()
            .is_err_and(|said| said.contains("holds the 2 sessions")),
        "the hold and the start placed fill the room, so it is full: {refused:?}"
    );
    link.lock().starts.unplaced("skiff", placed);
    let began = trees_relayed(&link, dir.path(), &fenced, QUEST).await;
    assert!(
        began.is_ok() && placed_on(&link, "skiff") == 1,
        "the second begins and takes the place, as any start: {began:?}"
    );
}

// The same finding: what counts as running was pinned from one side
// alone. A hold whose holder runs no more, one whose socket doesn't
// stand, and one that holds a session's arrival are no trees'
// arrival running: with three running beside them, a fourth quest's
// trees still begin in a room holding all it may.
#[tokio::test]
async fn a_room_counts_among_the_four_no_hold_that_runs_no_trees_arrival() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (link, fenced) = a_room_filled_holding(dir.path());
    for (at, quest) in OTHERS[..3].iter().enumerate() {
        runs_the_trees_of(&link, &format!("hwharf{at}"), quest);
    }
    let own = std::process::id();
    let trees = trees_of(&fenced, OTHERS[3]).command;
    holds_what(&link, "hended", &trees, u32::MAX, true);
    holds_what(&link, "hunmade", &trees, own, false);
    let heron = arriving(&fenced, "s-heron", MAKER, Some("WCJQSG")).command;
    holds_what(&link, "hheron", &heron, own, true);
    let began = trees_relayed(&link, dir.path(), &fenced, QUEST).await;
    assert!(
        began.is_ok(),
        "none of the three counts, so a fourth quest's trees begin: {began:?}"
    );
}

// The same finding: a carry names its trees' start, and a second
// ask under that name never reaches the count either: it is joined
// to the first, and answered as it was, though by then that
// arrival runs and a second weighed here would be refused a room
// holding all it may.
#[tokio::test]
async fn a_carrys_second_ask_of_its_trees_is_answered_as_its_first_was() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (link, fenced) = a_room_filled_holding(dir.path());
    let one = crate::carry::Done {
        session: QUEST.to_owned(),
        started_before: None,
    };
    let asked = crate::carry::arriving(QUEST, MAKER, "skiff", &one, None);
    assert!(asked.once.is_some(), "a carry names its trees' start");
    let named = Start {
        command: asked.command,
        once: asked.once,
        ..fenced.clone()
    };
    let relayed = |start: Start| Request::Relayed {
        from: MAKER.to_owned(),
        start,
        proven: true,
        made: true,
    };
    let first = answered(&link, Ok(relayed(named.clone()))).await;
    assert!(matches!(first, Answer::Ok(_)), "the first begins");
    runs_the_trees_of(&link, "hharbor", QUEST);
    let second = answered(&link, Ok(relayed(named))).await;
    assert!(
        matches!(second, Answer::Ok(_)),
        "the second is answered as the first was"
    );
}

/// Whether the log says the trees of `quest` tern relayed were
/// weighed as any start for `why`.
fn said_weighed(quest: &str, why: &str) -> bool {
    let line = format!("the trees of {quest} that tern relayed are weighed as any start: {why}");
    crate::lines::said().iter().any(|said| said.contains(&line))
}

// What our council (000224) found: where the bound weighed an
// arrival as any start, the room said only that it was full, so
// nothing told a carry that failed for it from one that met a full
// room, nor which hold stood in its way. The log says each arrival
// the bound weighed so: the hold that runs that quest's trees
// already, or how many run.
#[tokio::test]
async fn a_room_says_what_kept_a_quests_trees_inside_its_count() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (link, fenced) = a_room_filled_holding(dir.path());
    runs_the_trees_of(&link, "hharbor", QUEST);
    let refused = trees_relayed(&link, dir.path(), &fenced, QUEST).await;
    assert!(
        refused.is_err()
            && said_weighed(QUEST, "hold hharbor runs an arrival of its trees already"),
        "the log names the hold in its way: {refused:?}, {:?}",
        crate::lines::said()
    );
    for (at, quest) in OTHERS[..3].iter().enumerate() {
        runs_the_trees_of(&link, &format!("hwharf{at}"), quest);
    }
    let refused = trees_relayed(&link, dir.path(), &fenced, OTHERS[3]).await;
    assert!(
        refused.is_err() && said_weighed(OTHERS[3], "4 trees' arrivals run here"),
        "the log says how many run: {refused:?}, {:?}",
        crate::lines::said()
    );
    assert!(
        !said_weighed(OTHERS[3], "hold "),
        "and names no hold of another quest as that quest's"
    );
}
