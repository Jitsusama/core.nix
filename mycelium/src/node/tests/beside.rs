//! The tests of a session the person carries from a machine beside to a
//! machine that keeps which one made it: its start is an agent's, and its
//! arrival is noted, so it stands as the cell it left as, only on the
//! proofs the machine can check, and renames nothing that stands there.

use super::makers::{BESIDE, Keeps, a_machine, booked_last, relayed_as};
use super::*;

/// The quest the session carried from the machine beside works.
const CARRIED: &str = "QEST-20261112-HARBOR";

/// Leaves in skiff's scratch under `dir` the cell `cell` that
/// `session` left the machine beside as, with a tie to KELP01 twice as
/// strong as a message here makes one. Skiff reads its arrivals there.
fn left_beside(link: &mut Shared<Memory>, dir: &Path, (session, cell): (&str, &str)) {
    link.scratch = Some(dir.join("scratch"));
    let handover = (dir.join("scratch").join(CARRIED).join("handover")).join(BESIDE);
    fs::create_dir_all(&handover).expect("its handover");
    let heard = jiff::Timestamp::now().as_millisecond() - 60_000;
    let tie = format!("tie:{cell}~KELP01");
    let brought = json!({
        "session": session, "cell": cell,
        "ties": [{"key": tie, "kind": "tie", "heard": heard, "strength": 2.0}],
    });
    fs::write(
        handover.join(format!("{session}.cell.json")),
        brought.to_string(),
    )
    .expect("its cell left");
}

/// Judges `link`'s sessions again here, once no judgement a minute
/// began apart still runs ([`judged_out`]): the cases here pass a
/// minute by their own hand too, and one made beside it may land
/// before it.
fn judged_alone(link: &Shared<Memory>) {
    judged_out(link);
    link.read_sessions();
}

/// Has `session` run on skiff under `address`, as a carry's arrival
/// starts it, or where `lives` says not, have ended there.
fn runs(link: &Shared<Memory>, (session, address): (&str, &str), lives: bool) {
    link.store.start_here(
        session,
        json!({"session": session, "addresses": [address], "groups": [],
               "busy": true, "state": "working", "quest": CARRIED,
               "at": jiff::Timestamp::now().to_string()}),
        lives,
    );
    judged_alone(link);
}

/// Has `session` stand on skiff under `address` in `state`, as its
/// presence says it: `working`, its program alive, or `parked`, its
/// program ended to be woken.
fn stands_as(link: &Shared<Memory>, (session, address): (&str, &str), state: &str) {
    link.store.start_here(
        session,
        json!({"session": session, "addresses": [address], "groups": [],
               "busy": state == "working", "state": state, "quest": CARRIED,
               "at": jiff::Timestamp::now().to_string()}),
        state == "working",
    );
    judged_alone(link);
}

/// Has `session` stand yet on the machine beside under `address`, as skiff
/// hears of it while that machine's record of the session it carried away
/// has not gone.
fn lingers_beside(link: &Shared<Memory>, (session, address): (&str, &str)) {
    link.store.start_elsewhere(
        session,
        BESIDE,
        json!({"session": session, "addresses": [address], "groups": [],
               "busy": true, "state": "working", "quest": CARRIED,
               "at": jiff::Timestamp::now().to_string()}),
    );
    judged_alone(link);
}

/// What `s-harbour` stands as on `link` once the arrival just asked
/// has it run there as STAND1 ([`stands`]). It has ended there after,
/// so the next arrival asked finds none of it running, as a carry
/// does.
fn arrives_as(link: &Shared<Memory>) -> &'static str {
    runs(link, ("s-harbour", "STAND1"), true);
    let stood = stands(link);
    runs(link, ("s-harbour", "STAND1"), false);
    stood
}

/// The person's carry of `session` in [`CARRIED`] to skiff, as the
/// node of `from` relays it: word for word what its carry writes,
/// declaring the agent fence an agents' machine's session ran in there.
fn carried_from(from: &str, session: &str) -> Start {
    let done = crate::carry::Done {
        session: session.to_owned(),
        started_before: None,
    };
    Start {
        work: Work {
            fence: Some(DeclaredFence {
                kind: FenceKind::Fence,
                from: FenceFrom::Spawn,
            }),
            ..work(vec![Need::Machine("skiff".to_owned())])
        },
        carries: true,
        once: None,
        ..crate::carry::arriving(CARRIED, from, "skiff", &done, None)
    }
}

// KP0L6A, 6 December 2026 (3de595d0, 2a866da3), on what the ruling
// above cost: a room that keeps which machine made it takes a room
// beside's relay as an agent's, and with it the person's carry of a
// seat from that room, which then stood as a cell nobody had heard
// of, its name and its ties left behind, where the room took it as
// the person's before and it stood as the cell it was. The start
// stays an agent's, in the fence and toward the count that ruling
// gives it. Its arrival is noted, so its cell is read, on five
// proofs together: this machine's end of the link says its key proved
// the room beside; the asker is a link's end; sessions run apart from
// the node, so none says the end's word for it; the start is word
// for word that room's arrival of that session; and that room's node
// marked it the person's carry. Each missing in turn, it is a new
// cell, as it was.
#[tokio::test]
async fn a_session_carried_from_a_machine_beside_stands_as_the_cell_it_was() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (mut link, _) = a_machine(dir.path(), Keeps::AsAWorker, true);
    left_beside(&mut link, dir.path(), ("s-harbour", "HARBOR"));
    let carried = carried_from(BESIDE, "s-harbour");
    // An arrival begins at home, where no strict start may, so one a
    // proof is missing of is refused. Each names a folder here, to
    // show what such a start would stand as were it started.
    let in_a_folder = Start {
        folder: Some(dir.path().to_owned()),
        ..carried.clone()
    };
    let unmarked = Start {
        carries: false,
        ..in_a_folder.clone()
    };
    for (missing, proven, start, fence) in [
        (
            "no key proved its link",
            false,
            in_a_folder.clone(),
            "strict",
        ),
        ("its node marked no carry", true, unmarked, "fence"),
    ] {
        let began = relayed_as(&link, dir.path(), (BESIDE, proven, false), start).await;
        let fenced = format!("FENCED={fence}");
        assert_eq!(began, Ok(fenced.as_str()), "{missing}: an agent's start");
        assert_eq!(arrives_as(&link), "STAND1", "{missing}: a new cell");
    }
    runs(&link, ("s-harbour", "STAND1"), true);
    // Named as leaving another machine than relays it, it is no
    // carry: any start of a session live here.
    let astray = Start {
        folder: Some(dir.path().to_owned()),
        ..carried_from("osprey", "s-harbour")
    };
    let refused = relayed_as(&link, dir.path(), (BESIDE, true, false), astray).await;
    let refused = refused.expect_err("no carry of the room beside's");
    assert!(refused.contains("is still live on skiff"), "{refused}");
    assert_eq!(arrives_as(&link), "STAND1", "nor read for one");
    // Nor is one that names the machine beside in other letters than the
    // link knows it by: no arrival of that machine's, word for word.
    let lettered = Start {
        folder: Some(dir.path().to_owned()),
        ..carried_from("WREN", "s-harbour")
    };
    let began = relayed_as(&link, dir.path(), (BESIDE, true, false), lettered).await;
    assert_eq!(began, Ok("FENCED=strict"), "in other letters it starts");
    assert_eq!(arrives_as(&link), "STAND1", "in other letters: a new cell");
    // Begun at home with a proof missing, it is refused, and the
    // refusal promises no standing as the cell it left as.
    let refused = relayed_as(&link, dir.path(), (BESIDE, false, false), carried.clone()).await;
    let refused = refused.expect_err("a strict start begins nowhere at home");
    assert!(refused.contains("arriving as a new cell"), "{refused}");
    // The end's word is believed only of a link's end, and only where
    // no session opens this socket to say it.
    link.client = Some(50);
    link.client_started = Some(500);
    let forged = relayed_as(
        &link,
        dir.path(),
        (BESIDE, true, false),
        in_a_folder.clone(),
    )
    .await;
    assert_eq!(forged, Ok("FENCED=strict"), "a fenced process's relay");
    assert_eq!(
        arrives_as(&link),
        "STAND1",
        "a fenced process proves nothing"
    );
    link.client = Some(31);
    link.client_started = Some(310);
    link.starts_apart = false;
    let shared = relayed_as(&link, dir.path(), (BESIDE, true, false), in_a_folder).await;
    assert_eq!(
        shared,
        Ok("FENCED=strict"),
        "where sessions run as the node"
    );
    assert_eq!(
        arrives_as(&link),
        "STAND1",
        "there any of them says the word"
    );
    link.starts_apart = true;

    // Only its own standing here bars the note: not another session
    // that runs here, nor what the machine it leaves still says of it.
    stands_as(&link, ("s-tern", "TERN01"), "working");
    lingers_beside(&link, ("s-harbour", "HARBOR"));
    let began = relayed_as(&link, dir.path(), (BESIDE, true, false), carried).await;
    assert_eq!(began, Ok("FENCED=fence"), "an agent's start still");
    assert_eq!(
        booked_last(dir.path()),
        (json!({ "Agent": "fence" }), json!(BESIDE), false),
        "counted and booked as an agent's, relayed from the room beside"
    );
    assert_eq!(
        arrives_as(&link),
        "HARBOR",
        "it stands as the cell it left as"
    );
    assert!(
        crate::lines::said().iter().any(|line| {
            line.contains("\"s-harbour\" carried from \"wren\" is noted, to stand as the cell")
        }),
        "and the log says by what it is noted"
    );
}

// The same ruling's bounds. A carry that would have stood so and is
// refused, as an agent's start may be, says that and leaves no note
// for a later start of its session to be read by. Its cell is the
// handover's file, which its quest's sessions write: read once, each
// tie it brings held to what any arrival's is, and standing as none
// while another live session goes by its name. Only a machine that
// keeps its maker, where a person works, reads it so: one that keeps
// none takes the carry as a new cell where no person works, and
// refuses it where one does; and one that keeps its maker where no
// person works looks at the carry, a new cell, as it did.
#[tokio::test]
async fn a_session_carried_from_a_machine_beside_brings_no_more_than_any_arrival() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (mut link, _) = a_machine(dir.path(), Keeps::AsAWorker, true);
    left_beside(&mut link, dir.path(), ("s-harbour", "HARBOR"));
    let carried = carried_from(BESIDE, "s-harbour");
    fs::write(dir.path().join("starts.stopped"), "").expect("the person's stop");
    let stopped = relayed_as(&link, dir.path(), (BESIDE, true, false), carried.clone()).await;
    let why = stopped.expect_err("the person stopped agents");
    assert!(
        why.starts_with(
            "skiff takes only what the machine that made it relays as the person's, so it \
             takes the person's carry as an agent's start, to stand as the cell it left as, \
             and refused it: the person stopped agents"
        ),
        "it promises no new cell where none would have come: {why}"
    );
    assert_eq!(link.arrivals.carrying(), 0, "and leaves no note");
    fs::remove_file(dir.path().join("starts.stopped")).expect("the stop is lifted");
    let began = relayed_as(&link, dir.path(), (BESIDE, true, false), carried.clone()).await;
    assert_eq!(
        began,
        Ok("FENCED=fence"),
        "it starts once the stop is lifted"
    );
    runs(&link, ("s-harbour", "STAND1"), true);
    assert_eq!(stands(&link), "HARBOR", "as the cell it left as");
    let brought = |link: &Shared<Memory>| strength_now(&link.tie_records()["tie:HARBOR~KELP01"]);
    let first = brought(&link);
    assert!(
        (first - 1.0).abs() < 1e-3,
        "a tie said twice as strong is held to a message's here: {first}"
    );
    let left = (dir.path().join("scratch").join(CARRIED).join("handover")).join(BESIDE);
    let forged = json!({"session": "s-harbour", "cell": "FORGED"});
    fs::write(left.join("s-harbour.cell.json"), forged.to_string()).expect("written again");
    assert_eq!(stands(&link), "HARBOR", "its file is read once");
    assert!(!link.cell_records().contains_key("cell:STAND1"));
    link.store.start_here(
        "s-other",
        json!({"session": "s-other", "addresses": ["HARBOR"], "groups": [],
               "busy": true, "state": "working",
               "at": jiff::Timestamp::now().to_string()}),
        true,
    );
    judged_alone(&link);
    link.each_minute();
    assert!(
        link.cell_records().contains_key("cell:STAND1"),
        "it takes no name another live session goes by"
    );

    let none = tempfile::tempdir().expect("a temporary folder");
    let (mut bare, _) = a_machine(none.path(), Keeps::None, false);
    left_beside(&mut bare, none.path(), ("s-harbour", "HARBOR"));
    let began = relayed_as(&bare, none.path(), (BESIDE, true, false), carried.clone()).await;
    assert_eq!(began, Ok("FENCED=fence"), "a room that keeps no maker");
    assert_eq!(
        arrives_as(&bare),
        "STAND1",
        "takes no room's word for a cell"
    );
    let unworked = tempfile::tempdir().expect("a temporary folder");
    let (mut alone, _) = a_machine(unworked.path(), Keeps::AsAWorker, false);
    left_beside(&mut alone, unworked.path(), ("s-harbour", "HARBOR"));
    let began = relayed_as(
        &alone,
        unworked.path(),
        (BESIDE, true, false),
        carried.clone(),
    )
    .await;
    assert_eq!(began, Ok("FENCED=fence"), "where no person works");
    assert_eq!(
        arrives_as(&alone),
        "STAND1",
        "its carry is looked at: a new cell"
    );
    let worked = tempfile::tempdir().expect("a temporary folder");
    let (mut plain, _) = a_machine(worked.path(), Keeps::None, true);
    plain.client = Some(50);
    plain.client_started = Some(500);
    let refused = relayed_as(&plain, worked.path(), (BESIDE, true, false), carried).await;
    let refused = refused.expect_err("a person works there, and it keeps no maker");
    assert!(
        refused.starts_with(
            "skiff takes no carry from \"wren\" here, so the carried session couldn't stand \
             as its cell: "
        ) && refused.ends_with(
            ". Its files stay in the handover, so the carry can be taken again once this \
             machine's end of the link runs outside every agent's session"
        ),
        "refused whole, saying when it can be taken again: {refused}"
    );
}

// Councils 000048 (F1, F3, F6) and 000050 (F13), 6 December 2026. The
// note is made on a room beside's word, and a seat there writes the
// handover that room's node reads a carry's sessions from, and can
// have its node ask an arrival again. So the note takes no cell from
// a session that has one, nor names one that stands here: an arrival
// asked again while its session runs, or once it ended with its cell
// still kept, is read no second time, by whatever was written there
// since, and a session of this machine's own that runs or is parked
// here keeps its name whatever file is left there for it.
#[tokio::test]
async fn a_session_carried_from_a_machine_beside_renames_nothing_that_stands_here() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (mut link, _) = a_machine(dir.path(), Keeps::AsAWorker, true);
    left_beside(&mut link, dir.path(), ("s-harbour", "HARBOR"));
    let carried = carried_from(BESIDE, "s-harbour");
    let began = relayed_as(&link, dir.path(), (BESIDE, true, false), carried.clone()).await;
    assert_eq!(began, Ok("FENCED=fence"), "the carry starts");
    runs(&link, ("s-harbour", "STAND1"), true);
    assert_eq!(stands(&link), "HARBOR", "as the cell it left as");
    left_beside(&mut link, dir.path(), ("s-harbour", "FORGED"));
    for (when, lives) in [
        ("while it runs", true),
        ("once it ended, its cell kept", false),
    ] {
        runs(&link, ("s-harbour", "STAND1"), lives);
        let again = relayed_as(&link, dir.path(), (BESIDE, true, false), carried.clone()).await;
        assert_eq!(again, Ok("FENCED=fence"), "asked again {when}, it starts");
        runs(&link, ("s-harbour", "STAND1"), true);
        assert_eq!(stands(&link), "HARBOR", "asked again {when}");
        assert!(
            !link.cell_records().contains_key("cell:FORGED"),
            "asked again {when}, its file is read no second time"
        );
    }
    let said = |words: &str| {
        let said = crate::lines::said();
        said.iter().filter(|line| line.contains(words)).count()
    };
    assert_eq!(
        said("\"s-harbour\" carried from \"wren\" isn't noted again: a cell is kept"),
        1,
        "and the log says which kept its cell"
    );
    left_beside(&mut link, dir.path(), ("s-native", "FORGED"));
    let native = carried_from(BESIDE, "s-native");
    for (nth, state) in ["working", "parked"].into_iter().enumerate() {
        stands_as(&link, ("s-native", "NATIVE"), state);
        let began = relayed_as(&link, dir.path(), (BESIDE, true, false), native.clone()).await;
        assert_eq!(
            began,
            Ok("FENCED=fence"),
            "{state}: an agent's start, begun"
        );
        runs(&link, ("s-native", "NATIVE"), true);
        link.each_minute();
        let cells = link.cell_records();
        assert!(
            cells.contains_key("cell:NATIVE") && !cells.contains_key("cell:FORGED"),
            "{state}: a session that stands here is named by no file left beside"
        );
        assert_eq!(
            said("\"s-native\" carried from \"wren\" isn't noted: it stands here already"),
            nth + 1,
            "{state}: and the log says it keeps what it stands as"
        );
    }
}

/// Asks `link` the arrival of `s-native`, which stands there already
/// in a way its node's record doesn't hold, as the machine beside relays
/// the person's carry of it with a cell file left for it, and holds that it
/// runs after as NATIVE, named by no file left beside, the log saying once
/// that it stands `how`.
async fn native_keeps_its_name(link: &Shared<Memory>, dir: &Path, how: &str) {
    let before = crate::lines::said().len();
    let native = carried_from(BESIDE, "s-native");
    let began = relayed_as(link, dir, (BESIDE, true, false), native).await;
    assert_eq!(began, Ok("FENCED=fence"), "an agent's start, begun");
    runs(link, ("s-native", "NATIVE"), true);
    link.each_minute();
    let cells = link.cell_records();
    assert!(
        cells.contains_key("cell:NATIVE") && !cells.contains_key("cell:FORGED"),
        "one that stands here {how} is named by no file left beside: {:?}",
        cells.keys()
    );
    let said = crate::lines::said();
    let unnoted = format!(
        "\"s-native\" carried from \"wren\" isn't noted: it stands here already, {how}, so \
         it keeps what it stands as"
    );
    assert_eq!(
        said[before..]
            .iter()
            .filter(|line| line.contains(&unnoted))
            .count(),
        1,
        "and the log says once how it stands: {said:?}"
    );
}

// The security register's row of 8 December 2026 on a carry asked
// back, and our round on its mend (000126): a session parked here
// that its pi host has just woken is neither parked nor running in
// the node's record until its own pi names itself, half a minute or
// so. A carry asked back names none such; a room beside's word, held
// to the record alone, still named it by the file left there.
#[tokio::test]
async fn a_session_carried_from_a_machine_beside_renames_none_a_host_here_just_woke() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (mut link, _) = a_machine(dir.path(), Keeps::AsAWorker, true);
    left_beside(&mut link, dir.path(), ("s-native", "FORGED"));
    let woken = json!({"session": "s-native", "addresses": ["NATIVE"], "groups": [],
                       "busy": false, "state": "listening", "quest": CARRIED,
                       "hosted": {"host": "work-background", "conversation": "c-native"},
                       "boot": store::folders::boot_id(),
                       "at": jiff::Timestamp::now().to_string()});
    link.store.start_here("s-native", woken, false);
    judged_alone(&link);
    let how = "woken by its host, its own pi yet to name itself";
    native_keeps_its_name(&link, dir.path(), how).await;
}

// The security register's rank of our round on the hold above
// (000022, 9 December 2026): a wake no host finished stood by its
// wake for two minutes, a bound cut for who is told of a carry and
// what a claim keeps, and by nothing after, where before its wake
// the record held the session as parked. From then the room
// beside's word named it again.
#[tokio::test]
async fn a_session_carried_from_a_machine_beside_renames_none_whose_wake_no_host_finished() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (mut link, _) = a_machine(dir.path(), Keeps::AsAWorker, true);
    left_beside(&mut link, dir.path(), ("s-native", "FORGED"));
    let long_ago = jiff::Timestamp::now() - jiff::SignedDuration::from_mins(10);
    // A boot is named whether or not this machine's reads, so the
    // wake is of this boot however lately the machine started.
    let boot = store::folders::boot_id().unwrap_or_else(|| "a-boot".to_owned());
    let woken = json!({"session": "s-native", "addresses": ["NATIVE"], "groups": [],
                       "busy": false, "state": "listening", "quest": CARRIED,
                       "hosted": {"host": "work-background", "conversation": "c-native"},
                       "boot": boot, "at": long_ago.to_string()});
    link.store.start_here("s-native", woken, false);
    judged_alone(&link);
    let how = "woken by its host, its own pi yet to name itself";
    native_keeps_its_name(&link, dir.path(), how).await;
}

// Our round on the hold above (000022): the record makes no session
// of a presence that lists no address, so one parked here that
// lists none stands by its presence alone, however lately the
// record was read. The room beside's word named it too.
#[tokio::test]
async fn a_session_carried_from_a_machine_beside_renames_none_its_presence_alone_says_stands() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (mut link, _) = a_machine(dir.path(), Keeps::AsAWorker, true);
    left_beside(&mut link, dir.path(), ("s-native", "FORGED"));
    let parked = json!({"session": "s-native", "addresses": [], "groups": [],
                        "busy": false, "state": "parked", "quest": CARRIED,
                        "at": jiff::Timestamp::now().to_string()});
    link.store.start_here("s-native", parked, false);
    judged_alone(&link);
    let how = "running or parked as its presence here says now, which this node's record \
               doesn't hold";
    native_keeps_its_name(&link, dir.path(), how).await;
}
