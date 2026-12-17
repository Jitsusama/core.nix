//! Which sprouts end with the hold they came from: only those of a
//! hold the person ended. One gone with no end asked, one a session
//! ended, its own or a cell's that started it or another machine's
//! node asking for such a cell, and one held again under its id each
//! leave what they sprouted holding. A machine's session ends the
//! lane it sprouted below its own hold, that lane alone, and no lane
//! sprouted from another.
//!
//! No node runs in these: each case makes the node's sweep itself
//! and waits it out ([`swept`]), so what stands is read after a
//! sweep and never before one. A case that says a sprout holds
//! shows beside it, in the same sweep, one that ends: the sprout of
//! a hold the person ended.

use super::beside::{skiff_beside_machines, sprouts};
use super::ended::asks_socket;
use super::*;
use crate::node::Shared;
use crate::node::tests::{LetGo, holds_for_real};

/// When the starts below were asked, in milliseconds since the epoch.
pub(super) const AT: i64 = 1_795_000_000_000;

/// Holds `id` in `machine`: a record whose holder runs, begun at `since`,
/// and a file where its socket would be, so an end of it signals
/// nothing and only takes them away. The record is laid whole, by a
/// name of its own first.
fn held_since(machine: &Shared<Memory>, id: &str, since: &str) {
    let keeps = crate::hold::Held {
        id: id.to_owned(),
        command: vec!["pi".to_owned()],
        folder: machine.held.clone(),
        holder: std::process::id(),
        pid: P5151,
        parked: false,
        since: since.to_owned(),
        joined: None,
        unjoined_since: None,
        windows: Vec::new(),
    };
    let record = serde_json::to_vec(&keeps).expect("a record");
    let part = machine.held.join(format!(".{id}.json.tmp"));
    fs::write(&part, record).expect("its record is written");
    fs::rename(&part, machine.held.join(format!("{id}.json"))).expect("its record is laid");
    fs::write(machine.held.join(format!("{id}.sock")), "").expect("its socket stands");
}

/// [`held_since`], begun before any case runs.
fn held(machine: &Shared<Memory>, id: &str) {
    held_since(machine, id, "2026-11-28T06:00:00Z");
}

/// Holds `child` in `machine` as a lane its book says 4UHC5Q sprouted
/// here from the hold `parent`.
pub(super) fn lane(machine: &Shared<Memory>, child: &str, parent: &str) {
    held(machine, child);
    let line = json!({"at": AT, "by": {"Agent": "strict"}, "started_by": "4UHC5Q",
                      "sprouted_from": parent});
    let kept: crate::node::starts::Kept =
        serde_json::from_value(line).expect("a start as the book keeps it");
    let admitted = machine.starts.admit(kept).expect("it may start");
    let landed = Ok(("skiff".to_owned(), child.to_owned()));
    machine.starts.keep(admitted, landed, 0);
}

/// The record of the hold `id` in `machine`.
fn record(machine: &Shared<Memory>, id: &str) -> PathBuf {
    machine.held.join(format!("{id}.json"))
}

/// Takes the hold `id` out of `machine` as one goes that nothing here
/// asked to end: its record and its socket, with no word to the node.
pub(super) fn goes_unasked(machine: &Shared<Memory>, id: &str) {
    fs::remove_file(record(machine, id)).expect("its record goes");
    fs::remove_file(machine.held.join(format!("{id}.sock"))).expect("its socket goes");
}

/// Ends the hold `id` in `machine` as the person's own login asks its
/// node's own socket to, the stand-in for /proc in `dir` saying this
/// process is a shell in the person's terminal from here on.
async fn person_ends(machine: &Shared<Memory>, dir: &Path, id: &str) {
    let client = dir.join("proc").join(std::process::id().to_string());
    fs::write(client.join("status"), "Name:\tsh\nPPid:\t1\n").expect("its status is written");
    fs::write(
        client.join("cgroup"),
        "0::/user.slice/user-1000.slice/user@1000.service/session.slice/kitty.scope\n",
    )
    .expect("its group is written");
    let mut person = machine.clone();
    person.client = i32::try_from(std::process::id()).ok();
    let ended = person.end(id, None).await;
    assert!(
        !record(machine, id).exists(),
        "the person's end took {id} away: {ended:?}"
    );
}

/// One sweep of `machine`'s sprouts, as its node makes one as what is
/// held changes and each minute, waited out.
async fn swept(machine: &Shared<Memory>) {
    let sweeping = Arc::new(AtomicBool::new(false));
    end_orphans(machine, &sweeping);
    let over = async {
        while sweeping.load(Ordering::Acquire) {
            tokio::time::sleep(Duration::from_millis(5)).await;
        }
    };
    tokio::time::timeout(Duration::from_secs(30), over)
        .await
        .expect("the sweep ends");
}

/// Sweeps `machine` once the person has ended the hold `0c0c0c0c`, a
/// lane `c0c0c0c0` sprouted from it: the control each case below
/// stands on, a sprout that same sweep ends.
async fn swept_ending_the_control(machine: &Shared<Memory>, dir: &Path) {
    held(machine, "0c0c0c0c");
    lane(machine, "c0c0c0c0", "0c0c0c0c");
    person_ends(machine, dir, "0c0c0c0c").await;
    swept(machine).await;
    assert!(
        !record(machine, "c0c0c0c0").exists(),
        "the control: the sweep ends the sprout of a hold the person ended"
    );
}

// What stood and stays: the person ends a hold, and what it sprouted
// ends with it, however deep.
#[tokio::test]
async fn the_persons_end_of_a_hold_ends_what_it_sprouted_and_nothing_beside_it() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (machine, _given, _book) = skiff_beside_machines(dir.path());
    lane(&machine, "c1c1c1c1", "b0b0d1ce");
    lane(&machine, "c2c2c2c2", "c1c1c1c1");
    lane(&machine, "c3c3c3c3", "5e551011");

    person_ends(&machine, dir.path(), "b0b0d1ce").await;
    swept(&machine).await;

    for id in ["c1c1c1c1", "c2c2c2c2"] {
        assert!(
            !record(&machine, id).exists(),
            "{id}, sprouted below the hold the person ended, stands"
        );
    }
    for id in ["5e551011", "c3c3c3c3"] {
        assert!(
            record(&machine, id).exists(),
            "{id}, no sprout of the hold ended, was ended with it"
        );
    }
}

// 11 December 2026: a seat carried to another room left its hold
// here, as a carried seat does, and the node here ended every lane
// that seat had sprouted, their work with them, since any hold gone
// ended its sprouts. A carry asks no end of the hold it leaves: its
// record and socket go with nothing said to the node.
#[tokio::test]
async fn a_hold_gone_with_no_end_asked_leaves_what_it_sprouted_holding() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (machine, _given, _book) = skiff_beside_machines(dir.path());
    lane(&machine, "c1c1c1c1", "b0b0d1ce");
    lane(&machine, "c2c2c2c2", "c1c1c1c1");

    goes_unasked(&machine, "b0b0d1ce");
    swept_ending_the_control(&machine, dir.path()).await;

    for id in ["c1c1c1c1", "c2c2c2c2"] {
        assert!(
            record(&machine, id).exists(),
            "{id} was ended with a hold nothing asked to end"
        );
    }
}

// KP0L6A e78a070a: a session that finishes and quits leaves its
// lanes living. Its own end of its hold is no end asked for them.
#[tokio::test]
async fn a_session_that_ends_its_own_hold_leaves_what_it_sprouted_holding() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (machine, _given, _book) = skiff_beside_machines(dir.path());
    lane(&machine, "c1c1c1c1", "5e551011");

    let ending = asks_socket(&machine, &json!({"EndOwn": {}})).await;
    assert_eq!(ending, json!({"Ok": "Ending"}), "its own end is taken");
    let own = record(&machine, "5e551011");
    let gone = async {
        while own.exists() {
            tokio::time::sleep(Duration::from_millis(5)).await;
        }
    };
    tokio::time::timeout(Duration::from_secs(30), gone)
        .await
        .expect("its own hold goes");
    swept_ending_the_control(&machine, dir.path()).await;

    assert!(
        record(&machine, "c1c1c1c1").exists(),
        "the lane was ended with a hold its own session ended"
    );
}

// KP0L6A e78a070a: a hold started again under its id keeps its
// lanes. While it is away nothing asked its end, so they stand, and
// they are its sprouts still once it is back: the person's end of it
// then ends them.
#[tokio::test]
async fn a_hold_held_again_under_its_id_keeps_what_it_sprouted_until_its_end_is_asked() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (machine, _given, _book) = skiff_beside_machines(dir.path());
    lane(&machine, "c1c1c1c1", "b0b0d1ce");

    goes_unasked(&machine, "b0b0d1ce");
    swept_ending_the_control(&machine, dir.path()).await;
    assert!(
        record(&machine, "c1c1c1c1").exists(),
        "the lane was ended while its hold was away, no end asked of it"
    );

    held(&machine, "b0b0d1ce");
    swept(&machine).await;
    assert!(
        record(&machine, "c1c1c1c1").exists(),
        "the lane was ended once its hold was held again"
    );
    person_ends(&machine, dir.path(), "b0b0d1ce").await;
    swept(&machine).await;
    assert!(
        !record(&machine, "c1c1c1c1").exists(),
        "the lane stands though the person ended the hold it sprouted from"
    );
}

// An end asked of a hold is of the hold as it stood then. One begun
// again under its id since, as where the end failed and its seat was
// started again, sprouts lanes that end says nothing of: what is
// kept of it is let go, so the hold's going later ends none of them.
#[tokio::test]
async fn an_end_asked_before_a_hold_began_again_ends_nothing_it_sprouts_since() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (machine, _given, _book) = skiff_beside_machines(dir.path());
    end_asked_of(&machine.held, "b0b0d1ce");
    let asked = machine.held.with_extension("families").join("b0b0d1ce");
    let a_minute_on = jiff::Timestamp::from_second(jiff::Timestamp::now().as_second() + 60)
        .expect("a time a minute on");
    held_since(&machine, "b0b0d1ce", &a_minute_on.to_string());
    lane(&machine, "c1c1c1c1", "b0b0d1ce");

    swept(&machine).await;
    assert!(
        !asked.exists(),
        "what was kept of an end asked before the hold began again is kept still"
    );

    goes_unasked(&machine, "b0b0d1ce");
    swept_ending_the_control(&machine, dir.path()).await;
    assert!(
        record(&machine, "c1c1c1c1").exists(),
        "the lane was ended by an end asked before its hold began again"
    );
}

// KP0L6A 40229048, 11 December 2026: with a hold's going ending
// nothing, a room's session had no way to end a lane it sprouted
// below its own hold: the worker socket ended only a lane beside,
// and the node's own socket isn't a room's session's to open. It
// ends it as that socket ends a hold for its starter.
#[tokio::test]
async fn a_machines_session_ends_the_lane_it_sprouted_below_its_own_hold() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, _given, _book) = skiff_beside_machines(dir.path());
    let below = sprouts(&skiff, json!({"words": ["Look"]}))
        .await
        .expect("it sprouts below its hold");
    assert_eq!(below.machine, "skiff", "begun here");
    let (holder, program) = holds_for_real(&skiff.held, &below.held);
    let _let_go = LetGo(vec![holder, program]);
    lane(&skiff, "c1c1c1c1", &below.held);

    let ended = asks_socket(&skiff, &json!({"EndStarted": {"held": below.held}})).await;

    assert_eq!(
        ended,
        json!({"Ok": {"Ended": {"machine": "skiff", "held": below.held, "ending": "gently"}}}),
        "the cell that sprouted it ends it, answered of this machine and its hold"
    );
    assert!(
        !record(&skiff, &below.held).exists(),
        "the lane's record stands though its end was answered"
    );
    assert!(
        record(&skiff, "5e551011").exists(),
        "its asker's own hold was ended with it"
    );
    swept_ending_the_control(&skiff, dir.path()).await;
    assert!(
        record(&skiff, "c1c1c1c1").exists(),
        "what the lane sprouted was ended with it, and its starter asked that lane's end alone"
    );
}

// Another machine's node asks the end of a start it relayed here, for
// the cell there that started it, asking as a link's end does, which
// is judged the person's. That is the cell's end all the same, of the
// one hold: what the hold sprouted is no part of what the cell asked.
#[tokio::test]
async fn an_end_another_machines_node_asks_for_a_starter_leaves_what_the_hold_sprouted() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (machine, _given, _book) = skiff_beside_machines(dir.path());
    held(&machine, "b0b0d1ce");
    let line = json!({"at": AT, "by": "Person", "relayed_from": "tern", "relay_proven": true});
    let kept: crate::node::starts::Kept =
        serde_json::from_value(line).expect("a start as the book keeps it");
    let admitted = machine.starts.admit(kept).expect("it may start");
    let landed = Ok(("skiff".to_owned(), "b0b0d1ce".to_owned()));
    machine.starts.keep(admitted, landed, 0);
    lane(&machine, "c1c1c1c1", "b0b0d1ce");

    let mut terns = machine.clone();
    terns.vouched = Some(Arc::new(Vouched {
        by: By::Person,
        charged: None,
        unfenced: None,
        sprouted_from: None,
    }));
    let ended = terns.end_start("b0b0d1ce", "tern", "KESTRL", None).await;
    assert!(
        !record(&machine, "b0b0d1ce").exists(),
        "the control: tern's end for its starter took b0b0d1ce away: {ended:?}"
    );
    swept_ending_the_control(&machine, dir.path()).await;

    assert!(
        record(&machine, "c1c1c1c1").exists(),
        "c1c1c1c1 was ended with the hold it was sprouted from, which a starter's end took"
    );
}

/// What `machine` keeps beside its holds as the word of who asked
/// the end of the hold `id`; nothing where nothing reads.
fn asker_kept(machine: &Shared<Memory>, id: &str) -> Value {
    let kept = fs::read_to_string(machine.held.join(format!("{id}.asker"))).unwrap_or_default();
    serde_json::from_str(&kept).unwrap_or_default()
}

// An end says that it was asked and nothing of who asked, and of
// sessions ended on machines no person sits at most read as taken
// by a signal with nobody named. The node judges each asker, so it
// keeps who that was beside the hold as it passes the end on, with
// when that hold began: the cell that started a lane by the address
// the node proved, a session ending its own hold as the hold
// itself, since the kernel proves the hold and no address, and the
// person's own login as the person.
#[tokio::test]
async fn each_end_the_node_passes_on_keeps_who_asked_beside_the_hold() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, _given, _book) = skiff_beside_machines(dir.path());
    let below = sprouts(&skiff, json!({"words": ["Look"]}))
        .await
        .expect("it sprouts below its hold");
    let (holder, program) = holds_for_real(&skiff.held, &below.held);
    let _let_go = LetGo(vec![holder, program]);
    let began = "2026-11-28T06:00:00Z";

    let ended = asks_socket(&skiff, &json!({"EndStarted": {"held": below.held}})).await;
    assert_eq!(
        ended["Ok"]["Ended"]["held"],
        json!(below.held),
        "the cell that sprouted the lane ends it: {ended}"
    );
    assert_eq!(
        asker_kept(&skiff, &below.held),
        json!({"since": "2026-11-16T15:00:00Z", "by": "4UHC5Q"}),
        "a lane's end, asked by the cell that started it"
    );

    let ending = asks_socket(&skiff, &json!({"EndOwn": {}})).await;
    assert_eq!(ending, json!({"Ok": "Ending"}), "its own end is taken");
    let own = record(&skiff, "5e551011");
    let gone = async {
        while own.exists() {
            tokio::time::sleep(Duration::from_millis(5)).await;
        }
    };
    tokio::time::timeout(Duration::from_secs(30), gone)
        .await
        .expect("its own hold goes");
    assert_eq!(
        asker_kept(&skiff, "5e551011"),
        json!({"since": began, "by": "itself"}),
        "a session's end of its own hold, asked from inside it"
    );

    person_ends(&skiff, dir.path(), "b0b0d1ce").await;
    assert_eq!(
        asker_kept(&skiff, "b0b0d1ce"),
        json!({"since": began, "by": "person"}),
        "the person's end, asked of the node's own socket"
    );
}

// Every refusal of that end stands for a lane here as for one
// beside: the book says which hold a lane was sprouted from, so the
// cell's address said from another hold ends nothing here either.
#[tokio::test]
async fn a_lane_here_sprouted_from_another_hold_is_refused_its_end() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (machine, _given, _book) = skiff_beside_machines(dir.path());
    lane(&machine, "c1c1c1c1", "b0b0d1ce");

    let refused = asks_socket(&machine, &json!({"EndStarted": {"held": "c1c1c1c1"}})).await;

    assert_eq!(
        refused["Err"],
        "this node's book names no lane held as c1c1c1c1, here or on a room beside skiff, \
         that 4UHC5Q sprouted from 5e551011, so nothing is ended: a cell ends a lane it \
         sprouted from the hold it still runs in with `mycelium holds <id> end`, the id \
         its sprout was answered; any other hold isn't this cell's to end: tell your \
         orchestrator, as a finding",
        "a lane sprouted from another hold than its asker's: {refused}"
    );
    assert!(
        record(&machine, "c1c1c1c1").exists(),
        "and the lane was ended all the same"
    );
}

// Our council 000025 (four readers alike), 11 December 2026: a cell
// learns its own hold's id from `mycelium holds`, and on a room
// `mycelium holds <that id> end` comes here as the end of a lane. Its
// own hold is no lane it sprouted, so it was answered as every other
// hold is, in a refusal that names no ask that ends the asker: right
// for every hold but this one, which is its own to end. It is
// answered in words of its own, which name the ask that ends it.
#[tokio::test]
async fn a_cell_that_names_its_own_hold_is_told_the_ask_that_ends_it() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (machine, _given, _book) = skiff_beside_machines(dir.path());

    let refused = asks_socket(&machine, &json!({"EndStarted": {"held": "5e551011"}})).await;

    assert_eq!(
        refused["Err"],
        "5e551011 is the hold this cell runs in, and no lane it sprouted, so this ask ends \
         nothing: a cell ends its own hold with `mycelium holds self end`",
        "its own hold, named by its id: {refused}"
    );
    assert!(
        record(&machine, "5e551011").exists(),
        "its own hold was ended by the ask that ends a lane"
    );
}

// Our council 000024 (F22), 11 December 2026: what was kept of an end
// that failed was taken back by whatever name the end was asked under,
// and a name that is a path led out of the node's own folder. Asked to
// end `../kept`, with a `kept.json` beside the folder of held sessions,
// a node took away the folder `kept` there and all in it. Only an id
// names what is kept of an end asked, as it is kept and as it is taken
// back.
#[test]
fn an_end_asked_under_a_path_takes_nothing_away_beside_the_held_sessions() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let held = dir.path().join("held");
    fs::create_dir(&held).expect("the folder of held sessions");
    end_asked_of(&held, "0dd0dd00");
    let beside = dir.path().join("kept");
    fs::write(dir.path().join("kept.json"), b"{}").expect("a file beside the held sessions");
    fs::create_dir(&beside).expect("a folder beside them");
    fs::write(beside.join("note"), "kept\n").expect("a file in it");

    let refused = end_with_its_sprouts(&held, "../kept").expect_err("no hold's id");
    assert_eq!(
        refused.kind(),
        io::ErrorKind::NotFound,
        "the control: refused as a hold that isn't held, not otherwise: {refused}"
    );
    assert!(
        beside.join("note").exists(),
        "an end asked under a path took away a folder beside the held sessions"
    );
    assert!(
        held.with_extension("families").join("0dd0dd00").is_file(),
        "what was kept of another hold's end is gone, which no end under a path takes"
    );
}

// HBZALA's trial of the same fault, 11 December 2026: nothing need
// stand beside what is named. A whole path, padded until its record's
// name is past the longest path while the path itself is not, can't be
// looked for, so it read as a hold that left something, and the folder
// it names was emptied.
#[test]
fn an_end_asked_under_a_path_too_long_to_look_for_empties_no_folder() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let held = dir.path().join("held");
    fs::create_dir(&held).expect("the folder of held sessions");
    let other = dir.path().join("kept");
    fs::create_dir(&other).expect("a folder of the node's account");
    fs::write(other.join("note"), "kept\n").expect("a file in it");
    let mut named = other.to_str().expect("a path in words").to_owned();
    while named.len() + 2 <= 4093 {
        named.push_str("/.");
    }

    let refused = end_with_its_sprouts(&held, &named).expect_err("no hold's id");
    assert_eq!(
        refused.kind(),
        io::ErrorKind::NotFound,
        "the control: refused as a hold that isn't held, not otherwise: {refused}"
    );
    assert!(
        other.join("note").exists(),
        "an end asked under a whole path emptied the folder it names"
    );
}

// The same held at the lowest calls, so no later caller hands either
// a path: what is taken away of what is kept is one name in its
// folder, and what is no id is looked for nowhere.
#[test]
fn what_is_taken_away_is_one_name_kept_and_never_a_path() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let keeps = dir.path().join("keeps");
    fs::create_dir(&keeps).expect("the folder of what is kept");
    fs::write(keeps.join("0dd0dd00"), "0dd0dd00").expect("a word kept");
    let beside = dir.path().join("kept");
    fs::create_dir(&beside).expect("a folder beside it");
    fs::write(beside.join("note"), "kept\n").expect("a file in it");

    for path in [
        "../kept",
        beside.to_str().expect("a path in words"),
        "",
        ".",
        "..",
    ] {
        assert!(
            !taken(&mut keeping(), &keeps, path.as_ref()),
            "{path:?} was said taken away, and it is no name kept there"
        );
        assert!(
            beside.join("note").exists(),
            "{path:?} led out of the folder of what is kept"
        );
        assert!(
            keeps.join("0dd0dd00").exists(),
            "{path:?} took away the folder of what is kept, or what it holds"
        );
    }
    assert!(
        taken(&mut keeping(), &keeps, "0dd0dd00".as_ref()) && !keeps.join("0dd0dd00").exists(),
        "the control: a name kept there wasn't taken away"
    );
}

#[test]
fn a_name_that_is_no_id_is_looked_for_nowhere_as_a_hold() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let held = dir.path().join("held");
    fs::create_dir(&held).expect("the folder of held sessions");
    fs::write(dir.path().join("kept.json"), b"{}").expect("a file beside the held sessions");
    fs::write(held.join("0dd0dd00.json"), b"{}").expect("a hold's record");
    assert!(
        left_nothing(&held, "../kept"),
        "a path was looked for beside the held sessions as a hold's record"
    );
    assert!(
        !left_nothing(&held, "0dd0dd00"),
        "the control: a hold whose record stands was said to have left nothing"
    );
}
