//! A lane a room's session sprouts on a room beside its own: asked of
//! that room through the link reaching it, to begin in a tree it cuts
//! for the zone named, and refused where it names any other machine,
//! a folder or no zone.

use tokio::sync::mpsc;

use super::super::super::super::Shared;
use super::*;
use crate::link::membership::{Membership as _, Realm};
use crate::placement::tests::machine;
use crate::share::exchange::Places;
use crate::wire::Maker;

/// Skiff as a room kestrel made, its node holding the session `01a1`,
/// answering to `4UHC5Q`, in hold `5e551011`, with this process below
/// that hold's program. Its store keeps tern and wren, rooms as they
/// declare themselves; kestrel and skiff itself, which declare
/// themselves rooms too; and osprey, which declares itself none. What it starts here goes
/// through a stand-in holder that writes what it was given to the
/// file answered, beside the book of its starts.
fn skiff_beside_rooms(dir: &Path) -> (Shared<Memory>, PathBuf, PathBuf) {
    let socket = dir.join("mycelium").join("work.sock");
    let (node_given, given) = sprouting(dir, &socket, None);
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
        store.put_machine(&one).expect("its record is kept");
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
    room.read_sessions();
    (room, given, book)
}

/// What `room` answers the sprout `asked` of it by this process, as
/// the worker socket reads one.
async fn sprouts(room: &Shared<Memory>, asked: Value) -> Result<Started, String> {
    let asked: Sprouting = serde_json::from_value(asked).map_err(|error| error.to_string())?;
    let pid = i32::try_from(std::process::id()).expect("a process id");
    sprout(room, pid, &asked).await
}

// Joel, 5 December 2026 (b4b38cff): "a mycelial network that is self
// supporting and growing". A room took a start from the room beside
// it (#1140) and no seat could ask one: the worker socket's sprout
// began only below its asker's hold, on its own machine. KP0L6A
// 3a087efa, b8c0974a: it names a room beside its own, which cuts a
// tree of its own for the zone named, since the asker's tree isn't
// there and a folder named there could be another seat's.
#[tokio::test]
async fn a_session_sprouts_a_strict_lane_on_a_room_beside_its_own() {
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
        Some(FenceKind::Strict),
        "told the strict fence: {start:?}"
    );
    let [pi, first] = start.command.as_slice() else {
        panic!("a bare pi and its first words: {start:?}");
    };
    assert!(
        pi == "pi" && first.contains(words) && first.contains("4UHC5Q"),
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
        (
            &json!("tern"),
            &json!({"Agent": "strict"}),
            &json!("4UHC5Q")
        ),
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
