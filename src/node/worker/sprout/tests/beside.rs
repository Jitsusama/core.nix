//! A lane a room's session sprouts on a room beside its own: asked of
//! that room through the link reaching it, to begin in a tree it cuts
//! for the zone named, and refused where it names any other machine,
//! a folder or no zone.

use tokio::io::{AsyncBufReadExt as _, AsyncWriteExt as _, BufReader};
use tokio::sync::mpsc;

use super::super::super::super::Shared;
use super::super::super::super::fences;
use super::super::super::Processes;
use super::*;
use crate::declared::Kind;
use crate::facts::Attended;
use crate::hold::end::Asker;
use crate::link::membership::{Membership as _, Realm};
use crate::placement::FenceKind;
use crate::placement::tests::machine;
use crate::share::exchange::Places;
use crate::wire::Maker;

/// Skiff as a room kestrel made, its node holding the session `01a1`,
/// answering to `4UHC5Q`, in hold `5e551011`, which the node said it
/// started in its agent fence, with this process below that hold's
/// program, its sessions running as an account of their own. Its
/// store keeps tern and wren, rooms as they declare themselves, each
/// saying no person works there and a way to cut a tree; kestrel and
/// skiff itself, which say the same; and osprey, which declares itself none and says a person
/// works there. What it starts here goes
/// through a stand-in holder that writes what it was given to the
/// file answered, beside the book of its starts. A session is present
/// in the hold each test has tern, wren and kestrel begin a lane in
/// ([`lane_present`]), so a sprout there is answered at once.
pub(super) fn skiff_beside_rooms(dir: &Path) -> (Shared<Memory>, PathBuf, PathBuf) {
    let socket = dir.join("mycelium").join("work.sock");
    let (node_given, given) = sprouting(dir, &socket, None);
    // Each room declares an agent fence beside the strict one, as a
    // room's image does.
    declares_agent_fence(&node_given.declared, |_| {});
    let store = Memory::default();
    let mut own = presence("01a1", "4UHC5Q");
    // Its owner is the program hold `5e551011` keeps.
    own["owner"] = json!({"pid": 4242});
    store.start_here("01a1", own, true);
    let fences = crate::declared::read(&node_given.declared)
        .expect("skiff declares")
        .fence;
    for (name, costs) in [
        ("tern", true),
        ("wren", true),
        ("kestrel", true),
        ("skiff", true),
        ("osprey", false),
    ] {
        let mut one = machine(name, "linux", 32, &["basin"]);
        let said = one.declared.as_mut().expect("declared");
        said.costs_money = costs;
        said.fence.clone_from(&fences);
        said.trees = Some(crate::declared::Trees {
            cut: dir.join("cut"),
        });
        one.attended = if costs {
            Attended::ByNone
        } else {
            Attended::ByAPerson
        };
        store.put_machine(&one).expect("its record is kept");
    }
    for (machine, held) in [
        ("tern", "7e7e7e7e"),
        ("wren", "3e3e3e3e"),
        ("kestrel", "0f0f0f0f"),
    ] {
        lane_present(&store, machine, held, false);
    }
    let state = dir.join("state");
    fs::create_dir_all(&state).expect("the shares' state");
    fs::write(state.join("made-by"), "kestrel").expect("who made the room");
    let places = Places {
        quests: dir.join("quests"),
        scratch: dir.join("scratch"),
        home: dir.join("home"),
        state,
    };
    let membership = Realm {
        name: "work".to_owned(),
        machine: "skiff".to_owned(),
    };
    let (to_dial, _) = mpsc::unbounded_channel();
    let book = socket.with_file_name("starts.jsonl");
    let (mut room, _) = Shared::of(store, (membership.hello(), socket), node_given, to_dial);
    room.shares = Some(Arc::new(places));
    room.starts_apart = true;
    crate::hold::say_fenced(&room.held, "5e551011", Kind::Fence).expect("said fenced");
    room.read_sessions();
    (room, given, book)
}

/// Stands in `store` a session of the lane `machine` holds as `held`,
/// as the link from that room tells one: present, or `parked`.
pub(super) fn lane_present(store: &Memory, machine: &str, held: &str, parked: bool) {
    let session = format!("lane-{machine}-{held}");
    let address = format!("{}{}", &machine[..1], &held[..5]).to_ascii_uppercase();
    let mut lane = presence(&session, &address);
    lane[crate::mesh::HELD_AS] = json!(held);
    if parked {
        lane["state"] = json!("parked");
    }
    store.start_elsewhere(&session, machine, lane);
}

/// `name` as a room, its node in `dir`: no person works there, its
/// sessions run as an account of their own through the launchers it
/// declares, its agent fence opens no forge and no secret, and it cuts
/// a tree for a start's zone with the program answered last. It holds
/// the session `01a1`, answering to `4UHC5Q`, in hold `5e551011`, which
/// the node said it started in its agent fence, with
/// this process below that hold's program, and a link's end that SSH
/// started asks it as process 31. What it starts goes through a
/// stand-in holder that writes what it was given to the file answered.
fn a_room(dir: &Path, name: &str) -> (Shared<Memory>, PathBuf, PathBuf) {
    let socket = dir.join("mycelium").join("work.sock");
    let (mut node_given, given) = sprouting(dir, &socket, None);
    declares_agent_fence(&node_given.declared, |_| {});
    let cut = dir.join("cut");
    let mut said = crate::declared::read(&node_given.declared).expect("it declares");
    said.trees = Some(crate::declared::Trees { cut: cut.clone() });
    fs::write(
        &node_given.declared,
        serde_json::to_vec(&said).expect("JSON"),
    )
    .expect("written");
    let procs = dir.join("proc");
    for (pid, status) in [
        (30, "Name:\tsshd\nPPid:\t1\n"),
        (31, "Name:\tmycelium\nPPid:\t30\n"),
    ] {
        let process = procs.join(pid.to_string());
        fs::create_dir_all(&process).expect("its folder is made");
        fs::write(process.join("status"), status).expect("its status is written");
        let group = "0::/user.slice/user-1000.slice/session-4.scope\n";
        fs::write(process.join("cgroup"), group).expect("its group is written");
        let stat = format!("{pid} (x) S 1 1 1 0 -1 0 0 0 0 0 0 0 0 0 20 0 1 0 {pid}0 0\n");
        fs::write(process.join("stat"), stat).expect("its stat is written");
    }
    node_given.processes = Processes::Folder(procs).unattended();
    let store = Memory::default();
    let mut own = presence("01a1", "4UHC5Q");
    own["owner"] = json!({"pid": 4242});
    store.start_here("01a1", own, true);
    let membership = Realm {
        name: "work".to_owned(),
        machine: name.to_owned(),
    };
    let (to_dial, _) = mpsc::unbounded_channel();
    let (mut room, _) = Shared::of(store, (membership.hello(), socket), node_given, to_dial);
    room.fences = Arc::new(fences::Seen::at(dir.join("fences.json")));
    room.fences_held = true;
    room.starts_apart = true;
    room.launches_as = Some(rustix::process::geteuid().as_raw());
    let theirs = dir.join("worker");
    fs::create_dir_all(&theirs).expect("the sessions' home");
    room.launches_home = Some(theirs);
    room.client = Some(31);
    room.client_started = Some(310);
    crate::hold::say_fenced(&room.held, "5e551011", Kind::Fence).expect("said fenced");
    room.read_sessions();
    (room, given, cut)
}

/// The fence the stand-in holder was last started in, by the words it
/// kept in `given`.
fn fenced_by(given: &Path) -> Option<&'static str> {
    let words = fs::read_to_string(given).ok()?;
    ["FENCED=fence", "FENCED=strict"]
        .into_iter()
        .find(|fence| words.contains(fence))
}

/// What `room` answers the sprout `asked` of it by this process, as
/// the worker socket reads one.
pub(super) async fn sprouts(room: &Shared<Memory>, asked: Value) -> Result<Started, String> {
    let asked: Sprouting = serde_json::from_value(asked).map_err(|error| error.to_string())?;
    let pid = i32::try_from(std::process::id()).expect("a process id");
    let client = (pid, crate::node::started_at(Some(pid), &room.processes));
    sprout(room, client, &asked).await
}

/// What `room`'s worker socket answers a connection of this process's
/// that opens with `asked`, as a line's JSON.
async fn asks_socket(room: &Shared<Memory>, asked: &Value) -> Value {
    let (mut ours, theirs) = tokio::net::UnixStream::pair().expect("a pair of sockets");
    let answers = super::super::super::socket::Answers {
        uid: rustix::process::geteuid().as_raw(),
        senses: false,
    };
    let holdings = super::super::super::Holdings::default();
    tokio::spawn(super::super::super::serve(
        theirs,
        room.clone(),
        answers,
        holdings,
    ));
    ours.write_all(format!("{asked}\n").as_bytes())
        .await
        .expect("it is asked");
    let mut answer = String::new();
    BufReader::new(ours)
        .read_line(&mut answer)
        .await
        .expect("it is answered");
    serde_json::from_str(&answer).expect("an answer is JSON")
}

/// Has the session `01a1`, in hold `5e551011` on `room`, answer to
/// `address`, as a presence of its own says.
fn answers_to(room: &Shared<Memory>, address: &str) {
    let mut own = presence("01a1", address);
    own["owner"] = json!({"pid": 4242});
    room.store.start_here("01a1", own, true);
    room.read_sessions();
}

// Joel, 5 December 2026 (b4b38cff): "a mycelial network that is self
// supporting and growing". A room took a start from the room beside
// it (#1140) and no seat could ask one: the worker socket's sprout
// began only below its asker's hold, on its own machine. KP0L6A
// 3a087efa, b8c0974a: it names a room beside its own, which cuts a
// tree of its own for the zone named, since the asker's tree isn't
// there and a folder named there could be another seat's. KP0L6A
// d29c68d1: a room's image starts no session strict, so the start
// declares the agent fence, which the room asked keeps or refuses.
#[tokio::test]
async fn a_session_sprouts_a_lane_on_a_room_beside_its_own_at_its_fence_level() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (room, given, book) = skiff_beside_rooms(dir.path());
    let tern = room.asks.starting_as("tern", "7e7e7e7e");
    let kestrel = room.asks.starting_as("kestrel", "0f0f0f0f");
    let words = "Look at why the lent builder answered slowly";
    let asked = json!({"words": [words], "on": "tern", "zone": "areas/rows"});
    let sprouted = sprouts(&room, asked).await.expect("it sprouts on tern");
    assert_eq!(
        (sprouted.machine.as_str(), sprouted.held.as_str()),
        ("tern", "7e7e7e7e"),
        "where tern says it began"
    );
    let asked = tern.lock().expect("what tern was asked").clone();
    let [start] = asked.as_slice() else {
        panic!("tern is asked one start: {asked:?}");
    };
    assert_eq!(
        (start.folder.as_deref(), start.zone.as_deref()),
        (None, Some(Path::new("areas/rows"))),
        "in a tree of tern's own, cut for the zone, and no folder of skiff's"
    );
    assert!(
        start.strict && !start.may_cost && !start.carries,
        "strict, making no machine and carrying nothing: {start:?}"
    );
    assert_eq!(
        start.work.fence.as_ref().map(|fence| fence.kind),
        Some(FenceKind::Fence),
        "declaring the agent fence, a lane's level on a room: {start:?}"
    );
    // A sprout's own command, which a room can tell opens a new pi and
    // so keeps the fence it declares for, its guard ending it where it
    // would begin in that room's home.
    assert!(
        crate::sprout::is_a_sprouts(&start.command),
        "a sprout's own command, word for word: {start:?}"
    );
    let told = |word: &&String| word.contains(words) && word.contains("4UHC5Q");
    assert!(
        start.command.iter().any(|word| told(&word)),
        "its first words carry the words and who sprouted it: {start:?}"
    );
    assert_eq!(
        start.made_by,
        Some(Maker::Cell("4UHC5Q".to_owned())),
        "it says which cell asked for it"
    );
    assert!(
        kestrel.lock().expect("what kestrel was asked").is_empty(),
        "the machine that made skiff is asked nothing"
    );
    assert!(!given.exists(), "nothing was started on skiff");
    let book = fs::read_to_string(book).expect("a book");
    let line: Value = book
        .lines()
        .filter_map(|line| serde_json::from_str::<Value>(line).ok())
        .find(|line| line["held"] == json!("7e7e7e7e"))
        .expect("the book keeps its start");
    assert_eq!(
        (&line["machine"], &line["by"], &line["started_by"]),
        (&json!("tern"), &json!({"Agent": "fence"}), &json!("4UHC5Q")),
        "counted toward its cell, as landed on tern: {line}"
    );
    assert_eq!(line["sprouted_from"], "5e551011", "{line}");
    assert!(
        !book.contains(words),
        "the book keeps no word it was asked: {book}"
    );
    assert!(
        !kept_by(&room.runs.journal).join("7e7e7e7e").exists(),
        "kept as no sprout of a hold here, which a sweep would end with that hold"
    );
    // A machine keeping no record of what made it, as the person's own
    // keeps none, holds no machine out as that one: the room asked is
    // the judge.
    fs::remove_file(dir.path().join("state").join("made-by")).expect("the record goes");
    let asked = json!({"words": [words], "on": "kestrel", "zone": "areas/rows"});
    let sprouted = sprouts(&room, asked).await.expect("it sprouts on kestrel");
    assert_eq!(sprouted.held, "0f0f0f0f", "where kestrel says it began");
}

// Council, 6 December 2026 (round two, F42 F47 F48 F32): a lane beside
// was strict only for a hold whose fence read strict, so one whose
// fence was never said, couldn't be read or wasn't the node's word
// alone sprouted the agent fence, and a strict hold's was sent to a
// room that could only refuse it, spending its cell a start. Every
// other judge on this socket takes a hold's fence from the node's own
// word, sealed, where sessions run apart: so does this, and what it
// can't take as looser than strict it refuses here, asking nothing.
#[tokio::test]
async fn a_sprout_beside_is_asked_only_from_a_hold_the_node_itself_says_is_looser_than_strict() {
    use std::os::unix::fs::PermissionsExt as _;
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (mut room, given, _book) = skiff_beside_rooms(dir.path());
    let tern = room.asks.starting_as("tern", "7e7e7e7e");
    let beside = || json!({"words": ["hello"], "on": "tern", "zone": "areas/rows"});
    let said = room.held.join("5e551011.fenced");
    fs::remove_file(&said).expect("its fence is said no more");
    let refused = sprouts(&room, beside()).await.expect_err("no fence said");
    assert!(refused.contains("said no fence"), "{refused}");
    fs::write(&said, "\"walled\"").expect("a fence no build reads");
    let refused = sprouts(&room, beside()).await.expect_err("none read");
    assert!(refused.contains("said no fence"), "{refused}");
    fs::write(&said, "\"fence\"").expect("a fence anyone may say");
    fs::set_permissions(&said, fs::Permissions::from_mode(0o666)).expect("open to all");
    let refused = sprouts(&room, beside()).await.expect_err("not its word");
    assert!(refused.contains("this node's word alone"), "{refused}");
    fs::remove_file(&said).expect("it goes");
    crate::hold::say_fenced(&room.held, "5e551011", Kind::Strict).expect("said strict");
    let refused = sprouts(&room, beside()).await.expect_err("a strict hold");
    assert!(refused.contains("strictly fenced"), "{refused}");
    fs::remove_file(&said).expect("it goes");
    crate::hold::say_fenced(&room.held, "5e551011", Kind::Fence).expect("said fenced");
    room.starts_apart = false;
    let refused = sprouts(&room, beside())
        .await
        .expect_err("sessions not apart");
    assert!(refused.contains("its own account"), "{refused}");
    assert!(
        tern.lock().expect("what tern was asked").is_empty(),
        "tern is asked nothing by any of them"
    );
    assert!(!given.exists(), "and nothing was started on skiff");
    room.starts_apart = true;
    fs::remove_file(&said).expect("it goes");
    crate::hold::say_fenced(&room.held, "5e551011", Kind::None).expect("said unfenced");
    sprouts(&room, beside()).await.expect("an unfenced hold's");
    let asked = tern.lock().expect("what tern was asked").clone();
    let [start] = asked.as_slice() else {
        panic!("tern is asked one start: {asked:?}");
    };
    assert_eq!(
        start.work.fence.as_ref().map(|fence| fence.kind),
        Some(FenceKind::Fence),
        "a hold started unfenced sprouts a lane no looser than itself: {start:?}"
    );
}

// Council, 6 December 2026 (round two, F33 F43 F50): a machine where
// a person works takes its link's relay as theirs and would keep the
// fence a start declares, so a seat's words would begin a session
// among a person's things. A room is one whose node says no person
// works there; one that says a person does, or says neither, is named
// by no sprout, unless the machine that made this one names it (the
// tests in `named.rs`). Nor is one that declares no way to cut a tree, where
// the lane would begin in its sessions' home and end at its guard,
// its asker told it sprouted (F34 F51).
#[tokio::test]
async fn a_sprout_beside_names_no_machine_that_doesnt_say_no_person_works_there() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (room, given, _book) = skiff_beside_rooms(dir.path());
    let tern = room.asks.starting_as("tern", "7e7e7e7e");
    let mut record = (room.store.machines().into_iter())
        .find(|one| one.name == "tern")
        .expect("tern's record");
    let cuts = record.declared.as_ref().and_then(|said| said.trees.clone());
    for (attended, trees, why) in [
        (Attended::ByAPerson, cuts.clone(), "a person works there"),
        (Attended::Untold, cuts, "its node says neither"),
        (Attended::ByNone, None, "it declares no way to cut a tree"),
    ] {
        record.attended = attended;
        record.declared.as_mut().expect("it declares").trees = trees;
        room.store.put_machine(&record).expect("its record is kept");
        let asked = json!({"words": ["hello"], "on": "tern", "zone": "areas/rows"});
        let refused = sprouts(&room, asked).await.expect_err(why);
        assert!(
            refused.contains("no such room is in reach"),
            "{why}: {refused}"
        );
    }
    assert!(
        tern.lock().expect("what tern was asked").is_empty(),
        "tern is asked nothing"
    );
    assert!(!given.exists(), "and nothing was started on skiff");
}

// The start a seat's sprout sends a room beside its own, handed to that
// room's own node as its link hands one on: begun at the room's agent
// fence, in a tree the room cuts for the zone, where the link's key
// proved the asking room and the room's agent fence opens nothing of
// the person's; refused, nothing begun, anywhere else, since strict it
// would begin at home (9R6RA6, 23 November).
#[tokio::test]
async fn a_room_begins_a_sprout_from_beside_it_in_a_tree_it_cuts_at_its_fence_level() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, _, _) = skiff_beside_rooms(dir.path());
    let sent = skiff.asks.starting_as("tern", "7e7e7e7e");
    let asked = json!({"words": ["hello"], "on": "tern", "zone": "areas/rows"});
    sprouts(&skiff, asked).await.expect("it sprouts on tern");
    let start = sent.lock().expect("what tern was asked")[0].clone();
    // It needs tern alone and takes no name of its own, and what a
    // sweep here reads names it no sprout of a hold on skiff.
    assert!(
        start.work.needs == [Need::Machine("tern".to_owned())]
            && start.once.is_none()
            && start.title.is_none()
            && start.owner.is_none(),
        "needing tern alone, by no name of its own: {start:?}"
    );
    assert!(
        skiff.starts.sprouted("skiff").is_empty(),
        "and no sweep here would end it"
    );
    let far = tempfile::tempdir().expect("a temporary folder");
    let (tern, given, cut) = a_room(far.path(), "tern");
    let refused = |answered: Result<Response, String>, why: &str| match answered {
        Err(said) => assert!(
            said.contains(start::AT_HOME_STRICTLY),
            "{why}, it is held strict and refused a home to begin in: {said}"
        ),
        other => panic!("{why}, it is refused: {other:?}"),
    };
    refused(
        tern.relayed_over("skiff", start.clone(), false).await,
        "over a link no key proved",
    );
    declares_agent_fence(&tern.declared, |doors| {
        doors.forges.insert("github".to_owned());
    });
    refused(
        tern.relayed_over("skiff", start.clone(), true).await,
        "on a machine whose agent fence opens a forge",
    );
    assert!(!given.exists(), "and nothing began either time");
    declares_agent_fence(&tern.declared, |_| {});
    match tern.relayed_over("skiff", start.clone(), true).await {
        Ok(Response::Started(started)) => assert_eq!(started.machine, "tern"),
        other => panic!("a room begins it: {other:?}"),
    }
    assert_eq!(
        fenced_by(&given),
        Some("FENCED=fence"),
        "at its agent fence"
    );
    let words = fs::read_to_string(&given).expect("its words");
    assert!(
        words.contains(&*cut.display().to_string()) && words.contains("areas/rows"),
        "behind the cut of a tree for its zone: {words}"
    );
    // Where the room declares no way to cut a tree the lane is begun
    // in its sessions' home all the same, and only the guard its
    // command carries ends it there: that is open (round two, F36).
    let mut said = crate::declared::read(&tern.declared).expect("it declares");
    said.trees = None;
    fs::write(&tern.declared, serde_json::to_vec(&said).expect("JSON")).expect("written");
    match tern.relayed_over("skiff", start, true).await {
        Ok(Response::Started(started)) => assert_eq!(
            started.folder,
            far.path().join("worker"),
            "begun in the sessions' home"
        ),
        other => panic!("a room that cuts no tree begins it: {other:?}"),
    }
    let words = fs::read_to_string(&given).expect("its words");
    assert!(
        words.contains("pwd -P") && !words.contains(&*cut.display().to_string()),
        "behind its guard alone, no tree cut: {words}"
    );
}

// A room's image starts no session strict: its fence level is a lane's
// there (KP0L6A d29c68d1). So a seat's sprout below its own hold on a
// room declares the agent fence, and anywhere a person works, or the
// agent fence opens something of theirs, it is strict as it was; and
// a hold started strict sprouts strict whatever the machine.
#[tokio::test]
async fn a_sprout_below_its_hold_on_a_room_begins_at_the_rooms_fence_level() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (mut room, given, _) = a_room(dir.path(), "skiff");
    let book = dir.path().join("mycelium").join("starts.jsonl");
    let below = || json!({"words": ["hello"]});
    let sprouted = sprouts(&room, below()).await.expect("it sprouts here");
    assert_eq!(sprouted.machine, "skiff");
    assert_eq!(fenced_by(&given), Some("FENCED=fence"), "on a room");
    let kept = fs::read_to_string(&book).expect("a book");
    let line: Value = kept
        .lines()
        .filter_map(|line| serde_json::from_str::<Value>(line).ok())
        .find(|line| line["held"] == json!(sprouted.held))
        .expect("the book keeps its start");
    assert_eq!(
        (&line["by"], &line["sprouted_from"]),
        (&json!({"Agent": "fence"}), &json!("5e551011")),
        "booked at that fence, a sprout of its hold: {line}"
    );
    let unattended = room.processes.clone();
    room.processes = Arc::new(unattended.kernel().clone());
    sprouts(&room, below()).await.expect("it sprouts here");
    assert_eq!(
        fenced_by(&given),
        Some("FENCED=strict"),
        "where a person works"
    );
    room.processes = unattended;
    declares_agent_fence(&room.declared, |doors| {
        doors.secrets.insert("a-key".to_owned());
    });
    sprouts(&room, below()).await.expect("it sprouts here");
    assert_eq!(
        fenced_by(&given),
        Some("FENCED=strict"),
        "where the agent fence opens a secret"
    );
    declares_agent_fence(&room.declared, |_| {});
    // Only the node's own word that a hold is looser than strict
    // loosens its lane: none said is none (round two, F42).
    fs::remove_file(room.held.join("5e551011.fenced")).expect("its fence is said no more");
    sprouts(&room, below()).await.expect("it sprouts here");
    assert_eq!(
        fenced_by(&given),
        Some("FENCED=strict"),
        "from a hold whose fence was never said"
    );
    crate::hold::say_fenced(&room.held, "5e551011", Kind::Strict).expect("said strict");
    sprouts(&room, below()).await.expect("it sprouts here");
    assert_eq!(
        fenced_by(&given),
        Some("FENCED=strict"),
        "from a hold started strict"
    );
}

// What a seat names is refused here, before any machine is asked: a
// machine that is no room beside this one, by this node's own links
// and records and its maker's word; a folder, which is within the
// asking hold's tree and nowhere on another room; and anything but a
// zone a cut may be given.
#[tokio::test]
async fn a_sprout_beside_is_refused_what_it_may_not_name_and_asks_nothing() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (room, given, _book) = skiff_beside_rooms(dir.path());
    let tern = room.asks.starting_as("tern", "7e7e7e7e");
    let kestrel = room.asks.starting_as("kestrel", "0f0f0f0f");
    let osprey = room.asks.starting_as("osprey", "05050505");
    let skiff = room.asks.starting_as("skiff", "5c5c5c5c");
    for (on, why) in [
        ("wren", "a room no link here reaches"),
        ("kestrel", "the machine that made this one, though a room"),
        ("osprey", "a machine that declares itself no room"),
        (
            "skiff",
            "this machine, though a link reached one saying its name",
        ),
        ("gull", "a machine nothing here knows"),
    ] {
        let asked = json!({"words": ["hello"], "on": on, "zone": "areas/rows"});
        let refused = sprouts(&room, asked).await.expect_err(why);
        assert!(
            refused.contains("it could be tern"),
            "{on}, {why}, is refused with the rooms it could be: {refused}"
        );
    }
    let with_a_folder = json!({"words": ["hello"], "on": "tern", "folder": "src",
                               "zone": "areas/rows"});
    let refused = sprouts(&room, with_a_folder).await.expect_err("a folder");
    assert!(refused.contains("no folder"), "{refused}");
    let no_zone = json!({"words": ["hello"], "on": "tern"});
    let refused = sprouts(&room, no_zone).await.expect_err("no zone");
    assert!(refused.contains("names a zone"), "{refused}");
    for zone in [
        "../rows",
        "/abs/rows",
        "-rf",
        "areas/../rows",
        "areas/ rows",
        "",
    ] {
        let asked = json!({"words": ["hello"], "on": "tern", "zone": zone});
        let refused = sprouts(&room, asked)
            .await
            .expect_err("no zone a cut is given");
        assert!(refused.contains("names a zone"), "{zone:?}: {refused}");
    }
    let here = json!({"words": ["hello"], "zone": "areas/rows"});
    let refused = sprouts(&room, here).await.expect_err("a zone, here");
    assert!(refused.contains("only on a room beside"), "{refused}");
    // Which machine made this one can't be read, so no room is told
    // from it.
    let made_by = dir.path().join("state").join("made-by");
    fs::remove_file(&made_by).expect("the record goes");
    fs::create_dir(&made_by).expect("a folder in its place");
    let asked = json!({"words": ["hello"], "on": "tern", "zone": "areas/rows"});
    let refused = sprouts(&room, asked).await.expect_err("no maker read");
    assert!(refused.contains("can't be read"), "{refused}");
    let each = [
        ("tern", tern),
        ("kestrel", kestrel),
        ("osprey", osprey),
        ("skiff", skiff),
    ];
    for (machine, asked) in each {
        assert!(
            asked.lock().expect("what it was asked").is_empty(),
            "{machine} is asked nothing"
        );
    }
    assert!(!given.exists(), "nothing was started on skiff");
}

// Council, 6 December 2026 (F23, F49; KP0L6A a5cfb495): a sprout
// beside said no name of its own for its start, so a seat that heard
// no answer in time and asked again began a second lane on the room,
// counted twice. It says its asker's own name, as a `"Start"` does,
// and an ask again under it is answered the lane that began.
#[tokio::test]
async fn a_sprout_beside_asked_again_under_its_name_begins_one_lane() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (room, given, _book) = skiff_beside_rooms(dir.path());
    let tern = room.asks.starting_as("tern", "7e7e7e7e");
    let asked =
        || json!({"words": ["hello"], "on": "tern", "zone": "areas/rows", "once": "01J-mine"});
    let first = sprouts(&room, asked()).await.expect("it sprouts on tern");
    let again = sprouts(&room, asked())
        .await
        .expect("asked again, it is answered");
    assert_eq!(
        (first.machine.as_str(), first.held.as_str()),
        ("tern", "7e7e7e7e"),
        "where tern says it began"
    );
    assert_eq!(
        (&again.machine, &again.held, &again.folder),
        (&first.machine, &first.held, &first.folder),
        "the same lane both times"
    );
    let starts = tern.lock().expect("what tern was asked").clone();
    let [start] = starts.as_slice() else {
        panic!("tern is asked one start: {starts:?}");
    };
    assert!(
        start.once.as_deref().is_some_and(|name| name != "01J-mine"),
        "under a name of this node's making, which tern takes for no other asker's: {start:?}"
    );
    assert!(!given.exists(), "nothing was started on skiff");
}

// A name is its asker's own: the same one from another cell is
// another lane, as it is of any start.
#[tokio::test]
async fn a_sprout_beside_under_a_name_another_cell_said_begins_its_own_lane() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (room, _given, _book) = skiff_beside_rooms(dir.path());
    let tern = room.asks.starting_as("tern", "7e7e7e7e");
    let asked =
        || json!({"words": ["hello"], "on": "tern", "zone": "areas/rows", "once": "01J-mine"});
    sprouts(&room, asked()).await.expect("4UHC5Q's sprouts");
    // Another cell answers in that hold now.
    let mut other = presence("01a1", "OTHER1");
    other["owner"] = json!({"pid": 4242});
    room.store.start_here("01a1", other, true);
    room.read_sessions();
    sprouts(&room, asked()).await.expect("OTHER1's sprouts");
    let starts = tern.lock().expect("what tern was asked").clone();
    let [first, second] = starts.as_slice() else {
        panic!("tern is asked two starts: {starts:?}");
    };
    assert_eq!(
        (first.made_by.clone(), second.made_by.clone()),
        (
            Some(Maker::Cell("4UHC5Q".to_owned())),
            Some(Maker::Cell("OTHER1".to_owned()))
        ),
        "one for each cell"
    );
    assert_ne!(first.once, second.once, "each under a name of its own");
}

// A name out of a start's own bounds, or one for a lane that begins
// here, is refused at this node and no machine is asked.
#[tokio::test]
async fn a_sprout_beside_under_no_name_a_start_takes_asks_nothing() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (room, given, _book) = skiff_beside_rooms(dir.path());
    let tern = room.asks.starting_as("tern", "7e7e7e7e");
    for (name, why) in [
        (String::new(), "a name of no bytes"),
        ("n".repeat(65), "a name past 64 bytes"),
    ] {
        let asked = json!({"words": ["hello"], "on": "tern", "zone": "areas/rows", "once": name});
        let refused = sprouts(&room, asked).await.expect_err(why);
        assert!(refused.contains("1 to 64 bytes"), "{why}: {refused}");
    }
    let here = json!({"words": ["hello"], "once": "01J-mine"});
    let refused = sprouts(&room, here).await.expect_err("a name, here");
    assert!(refused.contains("only on a room beside"), "{refused}");
    assert!(
        tern.lock().expect("what tern was asked").is_empty(),
        "tern is asked nothing"
    );
    assert!(!given.exists(), "nothing was started on skiff");
}

/// What the words `given` keeps of a start begun behind `cut` do, run
/// from `began` with `echo ran` in place of the start's own command:
/// whether they ended well, and what they said on each stream.
fn cut_then_ran(given: &Path, cut: &Path, began: &Path) -> (bool, String, String) {
    let told = fs::read_to_string(given).expect("its words");
    // The holder is told what each run goes within as one word of JSON.
    let within = told
        .lines()
        .skip_while(|word| *word != "--within")
        .nth(1)
        .expect("what it runs within");
    let words: Vec<String> = serde_json::from_str(within).expect("words");
    let at = words
        .iter()
        .position(|word| Path::new(word) == cut)
        .expect("the cut's program among its words");
    assert_eq!(words[at - 4], "sh", "a shell runs the cut: {words:?}");
    // `-c WORDS cut CUT NAME ZONE`, then the start's own command.
    let out = std::process::Command::new("sh")
        .args(&words[at - 3..at + 3])
        .args(["echo", "ran"])
        .current_dir(began)
        .output()
        .expect("it runs");
    (
        out.status.success(),
        String::from_utf8_lossy(&out.stdout).into_owned(),
        String::from_utf8_lossy(&out.stderr).into_owned(),
    )
}

// KP0L6A 855a6a07: a lane from beside names no folder, so where the
// room's cut failed its command ran where the launcher began, the
// sessions' home, and only the guard a sprout's own command carries
// ended it there. A strict start naming no folder has nowhere else to
// begin: where no tree is cut it runs no command and ends badly, the
// cut's line its last words. One naming a folder still begins there,
// since a session in the wrong folder can still cut a tree.
#[tokio::test]
async fn a_lane_from_beside_whose_cut_fails_runs_no_command() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, _, _) = skiff_beside_rooms(dir.path());
    let sent = skiff.asks.starting_as("tern", "7e7e7e7e");
    let asked = json!({"words": ["hello"], "on": "tern", "zone": "areas/rows"});
    sprouts(&skiff, asked).await.expect("it sprouts on tern");
    let start = sent.lock().expect("what tern was asked")[0].clone();
    let far = tempfile::tempdir().expect("a temporary folder");
    let (tern, given, cut) = a_room(far.path(), "tern");
    crate::stand_in::program(&cut, "#!/bin/sh\necho 'no room for a tree' >&2\nexit 3\n");
    match tern.relayed_over("skiff", start.clone(), true).await {
        Ok(Response::Started(started)) => assert_eq!(started.machine, "tern"),
        other => panic!("a room begins it: {other:?}"),
    }
    let (well, out, err) = cut_then_ran(&given, &cut, far.path());
    assert!(
        !well && out.is_empty(),
        "it runs no command and ends badly: {out:?} {err:?}"
    );
    let last = err.lines().last().unwrap_or_default();
    assert!(
        last.contains("no tree was cut") && last.contains("areas/rows"),
        "the cut's line its last words: {err:?}"
    );
    assert!(
        err.starts_with("no room for a tree"),
        "after the cut's own: {err:?}"
    );
    // One that names a folder begins there all the same.
    let folder = far.path().join("worker").join("src");
    fs::create_dir_all(&folder).expect("a folder of the sessions'");
    let named = Start {
        folder: Some(folder),
        ..start
    };
    match tern.relayed_over("skiff", named, true).await {
        Ok(Response::Started(started)) => assert_eq!(started.machine, "tern"),
        other => panic!("a room begins one naming a folder: {other:?}"),
    }
    let (well, out, err) = cut_then_ran(&given, &cut, far.path());
    assert!(
        well && out == "ran\n" && err.contains("no tree was cut"),
        "its command runs where it began, the cut's line said: {out:?} {err:?}"
    );
}

/// What tern, standing in, was asked to end, and for whom.
fn ended_for(ends: &Mutex<Vec<(String, Asker)>>) -> Vec<(String, Asker)> {
    ends.lock().expect("what tern was asked").clone()
}

// KP0L6A a5cfb495, 855a6a07, on Joel's "a mycelial network that is self
// supporting and growing" (5 December 2026, b4b38cff): a sprout beside
// was answered as the room began its hold, before its tree was cut and
// any session stood in it, so a seat was told of a lane that might
// never live and, having no way to end it, left its hold on a room
// that counted it. It is answered now once a session of the lane is
// present, as the person's sprout is, and one that never is is ended
// there for the cell that asked it.
#[tokio::test(start_paused = true)]
async fn a_sprout_beside_is_answered_once_its_lane_is_present_and_ended_where_it_never_is() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (room, _given, _book) = skiff_beside_rooms(dir.path());
    // tern begins a lane in a hold no session is present in.
    let ends = room.asks.ending_as("tern", "7a7a7a7a", None);
    let asked = || json!({"words": ["Look"], "on": "tern", "zone": "areas/rows"});
    let sprouting = sprouts(&room, asked());
    tokio::pin!(sprouting);
    let early = tokio::time::timeout(Duration::from_secs(60), &mut sprouting).await;
    assert!(
        early.is_err(),
        "it answered before a session of its lane was present: {early:?}"
    );
    // One parked proves no lane that lives, nor does another hold's.
    lane_present(&room.store, "tern", "7a7a7a7a", true);
    lane_present(&room.store, "wren", "7a7a7a7a", false);
    room.read_sessions();
    let early = tokio::time::timeout(Duration::from_secs(60), &mut sprouting).await;
    assert!(
        early.is_err(),
        "a parked session, or one on another room, proved it: {early:?}"
    );
    lane_present(&room.store, "tern", "7a7a7a7a", false);
    room.read_sessions();
    let sprouted = sprouting.await.expect("it answers once present");
    assert_eq!(
        (sprouted.machine.as_str(), sprouted.held.as_str()),
        ("tern", "7a7a7a7a"),
        "where tern says it began"
    );
    assert_eq!(ended_for(&ends), Vec::new(), "and nothing is ended");

    // A lane no session of which is ever present is ended on its room,
    // for the cell that sprouted it, and its asker told so, after the
    // two minutes a session has to be present and the three a cut has.
    let wren = room.asks.ending_as("wren", "3a3a3a3a", None);
    let began = tokio::time::Instant::now();
    let asked = json!({"words": ["Look"], "on": "wren", "zone": "areas/rows"});
    let refused = sprouts(&room, asked)
        .await
        .expect_err("no session of it is ever present");
    assert_eq!(
        refused,
        "it started on wren as 3a3a3a3a, but no session of it was present within 300 \
         seconds, so it was ended there"
    );
    let waited = began.elapsed();
    assert!(
        (300..301).contains(&waited.as_secs()),
        "after its patience and no sooner: {waited:?}"
    );
    assert_eq!(
        ended_for(&wren),
        vec![("3a3a3a3a".to_owned(), Asker::Starter("4UHC5Q".to_owned()))],
        "ended on wren, as its starter"
    );

    // An end its room refuses is said as that, with how to ask again.
    let kestrel = room
        .asks
        .ending_as("kestrel", "0a0a0a0a", Some("0a0a0a0a isn't held here"));
    fs::remove_file(dir.path().join("state").join("made-by")).expect("the record goes");
    let asked = json!({"words": ["Look"], "on": "kestrel", "zone": "areas/rows"});
    let refused = sprouts(&room, asked)
        .await
        .expect_err("no session of it is ever present");
    assert_eq!(
        refused,
        "it started on kestrel as 0a0a0a0a, but no session of it was present within 300 \
         seconds, so its end was asked of kestrel, which didn't end it: 0a0a0a0a isn't \
         held here; `mycelium holds 0a0a0a0a end` asks again"
    );
    assert_eq!(ended_for(&kestrel).len(), 1, "asked once");
}

// KP0L6A a5cfb495: a seat could begin a lane on a room beside its own
// and end none: `holds ID end` asks the node's own socket, which a
// room's session can't open, and the worker socket ended only the hold
// its asker runs in. The cell this node's own book names the starter
// of a start that landed on another machine ends it now, through the
// link reaching that room, and nothing else it names.
#[tokio::test]
async fn a_session_ends_the_lane_its_cell_sprouted_beside_and_no_other_hold() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (room, _given, _book) = skiff_beside_rooms(dir.path());
    let ends = room.asks.ending_as("tern", "7e7e7e7e", None);
    let asked = json!({"words": ["Look"], "on": "tern", "zone": "areas/rows"});
    sprouts(&room, asked).await.expect("it sprouts on tern");
    let end = |held: &str| json!({"EndStarted": {"held": held}});
    let none = |address: &str, held: &str| {
        json!({"Err": format!(
            "this node's book names {address} the starter of no lane held as {held} on a \
             room beside skiff, so 5e551011 ends nothing: a cell ends here the lane it \
             sprouted beside, and its own hold by holds self end"
        )})
    };

    // Another cell in the same hold ends no lane of this one's.
    answers_to(&room, "7WRKR9");
    assert_eq!(
        asks_socket(&room, &end("7e7e7e7e")).await,
        none("7WRKR9", "7e7e7e7e"),
        "a cell the book doesn't name its starter"
    );
    assert_eq!(ended_for(&ends), Vec::new(), "and tern is asked nothing");

    answers_to(&room, "4UHC5Q");
    assert_eq!(
        asks_socket(&room, &end("7e7e7e7e")).await,
        json!({"Ok": {"Ended": {"machine": "tern", "held": "7e7e7e7e", "ending": "gently"}}}),
        "the cell that sprouted it ends it, as tern answered"
    );
    assert_eq!(
        ended_for(&ends),
        vec![("7e7e7e7e".to_owned(), Asker::Starter("4UHC5Q".to_owned()))],
        "asked of tern for that cell, as its start's starter"
    );

    // A lane it sprouted below its own hold, here, is no start beside,
    // nor is its own hold, one the book never kept or what is no id.
    let below = sprouts(&room, json!({"words": ["Look"]}))
        .await
        .expect("it sprouts below its hold");
    assert_eq!(below.machine, "skiff", "begun here");
    for held in [below.held.as_str(), "5e551011", "0a0a0a0a", "../7e7e7e7e"] {
        assert_eq!(
            asks_socket(&room, &end(held)).await,
            none("4UHC5Q", held),
            "{held} is no lane it sprouted beside"
        );
    }
    assert_eq!(ended_for(&ends).len(), 1, "and tern is asked no more");

    // It names its hold and nothing else.
    let more = json!({"EndStarted": {"held": "7e7e7e7e", "on": "wren"}});
    let refused = asks_socket(&room, &more).await;
    assert!(
        refused["Err"]
            .as_str()
            .is_some_and(|why| why.contains("unknown field")),
        "a machine named is refused: {refused}"
    );
}
