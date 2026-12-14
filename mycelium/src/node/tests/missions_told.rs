//! What a node's log is told of a mission that is not kept: why,
//! once of a session and a way its mission failed, for as long as
//! the store holds that session's presence, and of 1,024 sessions at
//! the most at once.
//!
//! Each case stands a node of its own and has it judge its sessions
//! as it does when a presence moves, so what one case's log was told
//! is no other's: a session whose presence went is told of anew when
//! it comes back ten minutes or more from the last line said of it,
//! and the room it left is the next's that fails. The ten minutes
//! are counted on the clock a node's judgement reads: a case that
//! waits them starts with that clock stopped and moves it by hand.
//! So are the ten minutes in which a node says 512 such lines and no
//! more, whatever sessions they are of, holding the rest back. Each
//! number is written here by hand, as RETRIES.md says it.
//!
//! This file is near the most lines a code file holds, so the cases
//! its folder's README names stand in `missions_told/`, each a module.

use super::told_lost::started;
use super::*;

mod back;
mod left_out;
mod paced;
mod short;

/// The words both lines of a mission that is not kept hold, and no
/// other line of the log.
const UNKEPT: &str = "a mission that is not kept";

/// How a mission whose end holds two keys fails.
const ENDS: &str = "mission.end holds two keys";

/// How a mission said by neither a starter nor a cell fails.
const BY: &str = "mission.by is neither starter nor cell";

/// What the log says once where it is told of as many sessions as it
/// keeps.
const FULL: &str = "1024 sessions' presences say a mission that is not kept, as many as this \
                    node keeps to say each once, so it says no other session's until one of \
                    those presences goes";

/// How long from the last line said of a session, or of the table
/// being full, before the same is said anew: written here by hand,
/// so the node's own bound can't move alone.
const TEN_MINUTES: Duration = Duration::from_secs(600);

/// What the log says where it has said 512 lines of a mission that is
/// not kept in ten minutes and held one back `held` times that no
/// such line of its run counted: written by hand, as that bound is.
fn held_back(held: usize) -> String {
    format!(
        "this node says no more than 512 lines in ten minutes of a mission that is not kept, \
         so it held {held} back, counted in no line before this one since this node \
         started: each is said once it may be, where its session's presence still says \
         that mission then"
    )
}

/// What a mission in its shape says here as its purpose.
const PURPOSE: &str = "Carry the oars to the harbour";

/// A mission that says `purpose`, ends as `end` says and is said by
/// `by`, its other keys as a harness writes them: one in its shape
/// where those three hold theirs.
fn mission(purpose: &str, end: &Value, by: &str) -> Value {
    json!({"purpose": purpose, "end": end, "by": by,
           "at": "2026-12-12T15:56:00.000Z", "changes": 0})
}

/// The end of a mission in its shape: a line that says when.
fn stowed() -> Value {
    json!({"when": "the oars are stowed"})
}

/// A mission in its shape.
fn whole() -> Value {
    mission(PURPOSE, &stowed(), "starter")
}

/// A mission whose end holds two keys, which fails as [`ENDS`] says.
fn two_keys() -> Value {
    let end = json!({"when": "the oars are stowed", "standing": "lead"});
    mission(PURPOSE, &end, "starter")
}

/// A mission said by a person, which fails as [`BY`] says.
fn by_a_person() -> Value {
    mission(PURPOSE, &stowed(), "person")
}

/// What the session `id` says, addressed by its id in capitals with
/// its hyphen out, which is an address's shape, its mission
/// `mission`: written by this process, so its store lets its
/// presence go at this process's word.
fn says(id: &str, mission: &Value) -> Value {
    let address = id.replace('-', "").to_uppercase();
    assert!(
        forage::is_address(&address),
        "{address}, the address of {id}, is one a cell may have"
    );
    json!({"session": id, "addresses": [address], "groups": [], "busy": false,
           "state": "listening", "at": "2026-12-12T15:58:00Z",
           "owner": {"pid": std::process::id()}, "mission": mission})
}

/// Stands skiff's living session `id` in `store`, saying `mission`.
fn stands(store: &Memory, id: &str, mission: &Value) {
    store.start_here(id, says(id, mission), true);
}

/// Stands skiff's living session `id` in `store`, saying no mission:
/// its presence holds no such key.
fn stands_saying_none(store: &Memory, id: &str) {
    let mut body = says(id, &Value::Null);
    let said = body.as_object_mut().and_then(|body| body.remove("mission"));
    assert_eq!(said, Some(Value::Null), "the key is taken out");
    store.start_here(id, body, true);
}

/// Has skiff's session `id` end and its presence be let go, so
/// `store` holds it no more.
fn leaves(store: &Memory, id: &str) {
    store
        .remove_own_presence(id)
        .expect("its presence is let go");
}

/// The line the log is told of `id`, whose mission failed as `fault`
/// says.
fn line_of(id: &str, fault: &str) -> String {
    format!(
        "the presence of {id} says a mission that is not kept, so its session is listed with \
         none: {fault}"
    )
}

/// Each line of a mission that is not kept that the log was told on
/// this thread since it held `before` such lines.
fn told_since(before: usize) -> Vec<String> {
    crate::lines::said_holding(UNKEPT).split_off(before)
}

/// Has `skiff` judge its sessions again, and answers each line of a
/// mission that is not kept that its log was told by it.
fn judged(skiff: &Shared<Memory>) -> Vec<String> {
    let before = crate::lines::said_holding(UNKEPT).len();
    skiff.read_sessions();
    told_since(before)
}

/// The mission `skiff` lists the session `id` with, where it lists
/// it with one.
fn listed_with(skiff: &Shared<Memory>, id: &str) -> Option<Value> {
    let sessions = skiff.lock().state.sessions();
    let found = sessions.into_iter().find(|session| session.id == id);
    let found = found.expect("a session held by that id");
    serde_json::to_value(found.mission)
        .ok()
        .filter(|said| !said.is_null())
}

// What the log is told of a session's mission is its node's own and
// goes with that session's presence: told once of a way while the
// store holds the presence, however often it is written, and told
// anew of a session that ended and came back failing as it did, ten
// minutes or more from the last line said of it.
#[tokio::test]
async fn a_session_whose_presence_left_is_told_anew_when_it_comes_back_failing_the_same_way() {
    // The ten minutes pass by the paused clock, no test's to wait out.
    tokio::time::pause();
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    stands(&store, "s-reef", &two_keys());
    stands(&store, "s-kelp", &whole());
    let before = crate::lines::said_holding(UNKEPT).len();
    let skiff = started(dir.path(), &store);
    assert_eq!(
        told_since(before),
        [line_of("s-reef", ENDS)],
        "the log is told why once, and nothing of a mission that is kept"
    );
    assert_eq!(
        (listed_with(&skiff, "s-reef"), listed_with(&skiff, "s-kelp")),
        (None, Some(whole())),
        "the one is listed with none and the other with its own"
    );
    assert_eq!(judged(&skiff), [""; 0], "nothing moved, nothing more");
    for _ in 0..3 {
        stands(&store, "s-reef", &two_keys());
        assert_eq!(
            judged(&skiff),
            [""; 0],
            "written again failing the same way, it says nothing more"
        );
    }
    stands(&store, "s-reef", &by_a_person());
    assert_eq!(
        judged(&skiff),
        [line_of("s-reef", BY)],
        "failing another way says that way once"
    );
    stands(&store, "s-reef", &two_keys());
    assert_eq!(judged(&skiff), [""; 0], "and the first way no more");
    stands(&store, "s-reef", &whole());
    assert_eq!(judged(&skiff), [""; 0], "mended, nothing is said of it");
    assert_eq!(
        listed_with(&skiff, "s-reef"),
        Some(whole()),
        "and it is listed with its mission"
    );
    stands(&store, "s-reef", &two_keys());
    assert_eq!(
        judged(&skiff),
        [""; 0],
        "failing again as it did says nothing while its presence stands"
    );

    // A reading that came up short says nothing of the presence it
    // leaves out: the session may stand as it did, so it is kept as
    // told of.
    store.refuse_presences(&["s-reef"]);
    assert_eq!(judged(&skiff), [""; 0], "a short reading tells nothing");
    store.refuse_presences(&[]);
    assert_eq!(
        judged(&skiff),
        [""; 0],
        "and one a short reading left out is told of no more once it is read again"
    );

    // Its session ends and its presence is let go; then it comes back
    // as it was: at once, which says nothing more, and ten minutes
    // on from the last line said of it.
    store
        .remove_own_presence("s-reef")
        .expect("its presence is let go");
    assert_eq!(judged(&skiff), [""; 0], "a presence that goes says nothing");
    stands(&store, "s-reef", &two_keys());
    assert_eq!(
        judged(&skiff),
        [""; 0],
        "back within ten minutes of the last line said of it, it is told of no more"
    );
    leaves(&store, "s-reef");
    assert_eq!(judged(&skiff), [""; 0], "nor as it goes again");
    tokio::time::advance(TEN_MINUTES).await;
    stands(&store, "s-reef", &two_keys());
    assert_eq!(
        judged(&skiff),
        [line_of("s-reef", ENDS)],
        "back failing the same way ten minutes on, it is told of anew"
    );
    assert_eq!(judged(&skiff), [""; 0], "and once");

    // Another machine's session, as a link carries it, is told of the
    // same; the link drops its presence, and carries it again.
    let far = says("s-jetty", &by_a_person());
    store.start_elsewhere("s-jetty", "kestrel", far.clone());
    assert_eq!(
        judged(&skiff),
        [line_of("s-jetty", BY)],
        "a far session's is told of once too"
    );
    store
        .remove_presence("s-jetty", "kestrel")
        .expect("the link lets its presence go");
    assert_eq!(judged(&skiff), [""; 0], "dropped, it says nothing");
    tokio::time::advance(TEN_MINUTES).await;
    store.start_elsewhere("s-jetty", "kestrel", far);
    assert_eq!(
        judged(&skiff),
        [line_of("s-jetty", BY)],
        "and carried again failing the same way ten minutes on, it is told of anew"
    );
}

// A whole reading may still leave a presence's file out, one given
// up unread or caught as it is written again, and says nothing of
// that file's session: the store has not let its presence go. So
// what the log was told of it is held while its file stays unread
// for less than ten minutes, and the same failing mission is told no
// second time when the file reads. One unread for ten minutes is no
// file being written again: its session is let go as one whose
// presence went, and is told of anew when its file reads.
#[tokio::test(start_paused = true)]
async fn a_session_whose_file_whole_readings_left_out_is_told_anew_only_after_ten_minutes_unread() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    stands(&store, "s-reef", &two_keys());
    stands(&store, "s-kelp", &by_a_person());
    let before = crate::lines::said_holding(UNKEPT).len();
    let skiff = started(dir.path(), &store);
    let once = [line_of("s-kelp", BY), line_of("s-reef", ENDS)];
    assert_eq!(told_since(before), once, "each is told of once");
    // A whole reading, one that leaves s-reef's file out, and a
    // whole one again, three times over: at once, and with the file
    // unread for five minutes and for a second less than ten.
    let nearly = Duration::from_secs(599);
    for unread in [Duration::ZERO, TEN_MINUTES / 2, nearly] {
        assert_eq!(judged(&skiff), [""; 0], "a whole reading tells nothing");
        store.give_up_presences(&["s-reef"]);
        assert_eq!(
            judged(&skiff),
            [""; 0],
            "a whole reading that leaves its file out tells nothing"
        );
        tokio::time::advance(unread).await;
        assert_eq!(judged(&skiff), [""; 0], "nor does the next like it");
        store.give_up_presences(&[]);
        assert_eq!(
            judged(&skiff),
            [""; 0],
            "its file read again {unread:?} on, it is told of no more: its presence never went"
        );
    }
    assert_eq!(
        told_since(before),
        once,
        "so the log holds two lines of a mission, one a session, as it did"
    );
    store.give_up_presences(&["s-reef"]);
    assert_eq!(judged(&skiff), [""; 0], "its file left out once more");
    tokio::time::advance(TEN_MINUTES).await;
    assert_eq!(judged(&skiff), [""; 0], "and for ten minutes: it is let go");
    store.give_up_presences(&[]);
    assert_eq!(
        judged(&skiff),
        [line_of("s-reef", ENDS)],
        "its file read again ten minutes on, it is told of anew, as one that left and returned"
    );
    stands(&store, "s-reef", &by_a_person());
    assert_eq!(
        judged(&skiff),
        [line_of("s-reef", BY)],
        "and a way it has not failed in before is told of still"
    );
}

// A presence that leaves and returns buys no line at each return: a
// session back within ten minutes of the last line said of it takes
// up what it was told, so one that leaves and returns at every
// reading is told of once in ten minutes, and of another way once.
#[tokio::test(start_paused = true)]
async fn a_session_that_leaves_and_returns_at_every_reading_is_told_anew_once_in_ten_minutes() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    stands(&store, "s-reef", &two_keys());
    let before = crate::lines::said_holding(UNKEPT).len();
    let skiff = started(dir.path(), &store);
    assert_eq!(told_since(before), [line_of("s-reef", ENDS)], "told once");
    for minute in 1..=9 {
        leaves(&store, "s-reef");
        assert_eq!(judged(&skiff), [""; 0], "a presence that goes says nothing");
        tokio::time::advance(TEN_MINUTES / 10).await;
        stands(&store, "s-reef", &two_keys());
        assert_eq!(
            judged(&skiff),
            [""; 0],
            "back {minute} minutes from its line, failing the same way, it says nothing"
        );
    }
    leaves(&store, "s-reef");
    assert_eq!(judged(&skiff), [""; 0], "gone once more");
    tokio::time::advance(TEN_MINUTES / 10).await;
    stands(&store, "s-reef", &two_keys());
    assert_eq!(
        judged(&skiff),
        [line_of("s-reef", ENDS)],
        "back ten minutes from its line, it is told of anew"
    );
    // Its ten minutes are counted again from that line, and a way it
    // was not told of is said at once, as of a session that stands.
    let gone = |skiff: &Shared<Memory>| {
        leaves(&store, "s-reef");
        assert_eq!(judged(skiff), [""; 0], "a presence that goes says nothing");
    };
    gone(&skiff);
    stands(&store, "s-reef", &two_keys());
    assert_eq!(judged(&skiff), [""; 0], "and no sooner again");
    gone(&skiff);
    stands(&store, "s-reef", &by_a_person());
    assert_eq!(
        judged(&skiff),
        [line_of("s-reef", BY)],
        "back failing another way, it says that way once"
    );
    gone(&skiff);
    stands(&store, "s-reef", &by_a_person());
    assert_eq!(judged(&skiff), [""; 0], "and that way no more either");
    assert_eq!(
        told_since(before).len(),
        3,
        "three lines in all of a session that left and returned 13 times"
    );
}

// A presence that says no mission is no fault and is no line: its
// session is looked at where it is made, as every session listed
// with no mission is, and says nothing and takes no place among the
// 1,024 told of, however many say none.
#[tokio::test]
async fn a_presence_that_says_no_mission_tells_the_log_nothing_and_takes_no_place() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    for n in 0..1024 {
        stands_saying_none(&store, &flood(n));
    }
    stands(&store, "s-reef", &two_keys());
    let before = crate::lines::said_holding(UNKEPT).len();
    let skiff = started(dir.path(), &store);
    assert_eq!(
        told_since(before),
        [line_of("s-reef", ENDS)],
        "of 1,024 sessions that say no mission and one that says one not kept, one line"
    );
    assert_eq!(
        listed_with(&skiff, &flood(0)),
        None,
        "one that says none is listed with none"
    );
    for n in [0, 1023] {
        stands_saying_none(&store, &flood(n));
    }
    assert_eq!(judged(&skiff), [""; 0], "written again, it says nothing");
    stands(&store, "s-kelp", &by_a_person());
    assert_eq!(
        judged(&skiff),
        [line_of("s-kelp", BY)],
        "and the 1,024 took no place: the next that fails is told of, the table not full"
    );
}

// The judging says nothing in any log, and the node's judgement of
// its sessions says of a mission only that one is not kept: of a
// mission kept, of one refused and of none, read in one judgement,
// the log gains one line, the one that tells why the second is not
// kept.
#[tokio::test]
async fn a_judgement_says_no_line_of_a_kept_mission_a_refused_one_or_none_but_the_one_telling() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let skiff = started(dir.path(), &store);
    let before = crate::lines::said().len();
    stands(&store, "s-kelp", &whole());
    stands(&store, "s-reef", &two_keys());
    stands_saying_none(&store, "s-tide");
    skiff.read_sessions();
    assert_eq!(
        crate::lines::said().split_off(before),
        [line_of("s-reef", ENDS)],
        "every line the log gained by that judgement"
    );
    assert_eq!(
        (
            listed_with(&skiff, "s-kelp"),
            listed_with(&skiff, "s-reef"),
            listed_with(&skiff, "s-tide")
        ),
        (Some(whole()), None, None),
        "the first listed with its mission, the others with none"
    );
    skiff.read_sessions();
    assert_eq!(
        crate::lines::said().len(),
        before + 1,
        "and judged again as they stand, nothing more"
    );
}

// What a line holds is its session's to write, so the log is told of
// it and never given it: its length only as past the bound, and
// nothing a line held.
#[tokio::test]
async fn the_log_is_told_the_way_a_mission_failed_and_nothing_the_mission_held() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let long = format!("OSPREY-{}", "z".repeat(400));
    let turned = "GULL-\u{1b}]0;heron\u{7}";
    let hidden = "FINCH-\u{202e}nerw";
    stands(&store, "s-jetty", &mission(&long, &stowed(), "starter"));
    let turns = json!({"when": turned});
    stands(&store, "s-kelp", &mission(PURPOSE, &turns, "starter"));
    stands(&store, "s-reef", &mission(hidden, &stowed(), "starter"));
    let before = crate::lines::said_holding(UNKEPT).len();
    let _skiff = started(dir.path(), &store);
    let said = told_since(before);
    assert_eq!(
        said,
        [
            line_of("s-jetty", "mission.purpose is longer than 240 bytes"),
            line_of("s-kelp", "mission.end.when holds a control character"),
            line_of(
                "s-reef",
                "mission.purpose holds a direction-turning character"
            ),
        ],
        "each is told of by its id, in the words that name its key"
    );
    for word in [
        "OSPREY",
        "zzz",
        "400",
        "407",
        "GULL",
        "heron",
        "\\u{1b}",
        "FINCH",
        "nerw",
        "\\u{202e}",
    ] {
        assert!(
            !said.iter().any(|line| line.contains(word)),
            "no line holds {word}, which the line it is told of held: {said:?}"
        );
    }
}

/// The `n`th of a case's sessions that fill what a node keeps, named
/// so that they are read in their order.
fn flood(n: usize) -> String {
    format!("flood{n:04}")
}

/// Skiff's node over `dir` and `store`, in which as many sessions as
/// a node's log is told of at once each say a mission whose end
/// holds two keys, and the lines its log was told of them: of half
/// as it starts, as many as it says in ten minutes, the log told
/// that the other half are held back, and of those ten minutes on.
/// It answers ten minutes later still, when the log may be told any
/// line again and each of these is ten minutes old or more.
async fn flooded(dir: &Path, store: &Memory) -> (Shared<Memory>, Vec<String>) {
    for n in 0..1024 {
        stands(store, &flood(n), &two_keys());
    }
    let before = crate::lines::said_holding(UNKEPT).len();
    let skiff = started(dir, store);
    let mut told = told_since(before);
    assert_eq!(
        (told.len(), told.pop()),
        (513, Some(held_back(512))),
        "512 sessions are told of, and the log says last that as many lines are held back"
    );
    tokio::time::advance(TEN_MINUTES).await;
    told.extend(judged(&skiff));
    tokio::time::advance(TEN_MINUTES).await;
    (skiff, told)
}

// What is kept to say a fault once is bounded, at 1,024 sessions at
// once. While a node keeps that many it says no other session's,
// which its log says once; and again only after it has had room and
// filled, ten minutes or more from when it last said so, so one
// writer of a thousand presences can't have the log say so at every
// look, nor leave it mute once they are gone.
#[tokio::test]
async fn a_full_table_says_so_once_and_again_only_after_one_left_and_it_filled() {
    // The ten minutes pass by the paused clock, no test's to wait out.
    tokio::time::pause();
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let (skiff, told) = flooded(dir.path(), &store).await;
    let each: Vec<String> = (0..1024).map(|n| line_of(&flood(n), ENDS)).collect();
    assert_eq!(
        told, each,
        "each of 1,024 sessions is told of once, in the order its store reads them"
    );
    assert_eq!(
        judged(&skiff),
        [""; 0],
        "and the log is not yet told it is full"
    );

    stands(&store, &flood(1024), &two_keys());
    stands(&store, &flood(1025), &two_keys());
    assert_eq!(
        judged(&skiff),
        [FULL],
        "past them the log says once that it is told of no other, and names neither"
    );
    stands(&store, &flood(1025), &by_a_person());
    assert_eq!(
        judged(&skiff),
        [""; 0],
        "a session past those kept says nothing, however it fails"
    );
    stands(&store, &flood(7), &by_a_person());
    assert_eq!(
        judged(&skiff),
        [line_of(&flood(7), BY)],
        "a session kept is still told a way it has not failed in before"
    );
    stands(&store, &flood(1023), &two_keys());
    assert_eq!(judged(&skiff), [""; 0], "and nothing of the way it did");

    // Two presences go, and their room is taken by the two that went
    // unsaid: the table is full again with nothing left unsaid, so
    // the log says nothing of it.
    for gone in [0, 1] {
        store
            .remove_own_presence(&flood(gone))
            .expect("its presence is let go");
    }
    assert_eq!(
        judged(&skiff),
        [line_of(&flood(1024), ENDS), line_of(&flood(1025), BY)],
        "each that went unsaid is told once there is room, as it fails now"
    );
    assert_eq!(judged(&skiff), [""; 0], "full again, with none unsaid");

    // One more fails: it has had room and filled again, so it says
    // so once more, ten minutes from when it last did, and no
    // oftener.
    stands(&store, "s-jetty", &two_keys());
    assert_eq!(
        judged(&skiff),
        [""; 0],
        "filled again within ten minutes of saying it is full, the log is not told so yet"
    );
    tokio::time::advance(TEN_MINUTES).await;
    assert_eq!(
        judged(&skiff),
        [FULL],
        "filled again after it had room, the log says once more that it is full"
    );
    stands(&store, "s-tide", &two_keys());
    assert_eq!(judged(&skiff), [""; 0], "and not again while it stays full");

    // The presences that filled it go, every one: it is mute of
    // nothing that fails after.
    for n in 2..1026 {
        store
            .remove_own_presence(&flood(n))
            .expect("its presence is let go");
    }
    assert_eq!(
        judged(&skiff),
        [line_of("s-jetty", ENDS), line_of("s-tide", ENDS)],
        "once those are gone, the sessions that went unsaid are told of"
    );
    stands(&store, "s-quay", &by_a_person());
    assert_eq!(
        judged(&skiff),
        [line_of("s-quay", BY)],
        "and so is the next that fails"
    );
}

// The room a presence leaves is the next's: the 1,025th session to
// fail goes unsaid while 1,024 are kept, and is told of once the
// first of them has left, though its own presence stands as it was
// written and nothing else of it moved.
#[tokio::test]
async fn the_1025th_session_is_told_once_the_first_has_left() {
    // Filling the table takes ten minutes of the paused clock.
    tokio::time::pause();
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let (skiff, told) = flooded(dir.path(), &store).await;
    assert_eq!(told.len(), 1024, "1,024 sessions are told of");
    stands(&store, &flood(1024), &two_keys());
    assert_eq!(
        judged(&skiff),
        [FULL],
        "the 1,025th is not told of, and the log says that no other is"
    );
    assert_eq!(judged(&skiff), [""; 0], "nor at the next look");
    store
        .remove_own_presence(&flood(0))
        .expect("its presence is let go");
    assert_eq!(
        judged(&skiff),
        [line_of(&flood(1024), ENDS)],
        "the first has left, so the 1,025th is told of"
    );
    assert_eq!(judged(&skiff), [""; 0], "once");
}

// Sessions that take turns leaving a full table buy no line at each
// turn: the one that left is back within ten minutes of its line and
// takes up what it was told, and the table, full again each time,
// says so no sooner than ten minutes from when it last did.
#[tokio::test(start_paused = true)]
async fn sessions_that_take_turns_leaving_a_full_table_buy_no_line_at_each_turn() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let (skiff, told) = flooded(dir.path(), &store).await;
    assert_eq!(told.len(), 1024, "1,024 sessions are told of");
    stands(&store, "s-jetty", &two_keys());
    assert_eq!(judged(&skiff), [FULL], "the 1,025th goes unsaid");
    // The first's line is twenty minutes old: it fails another way,
    // which is said, so its last line is of now.
    stands(&store, &flood(0), &by_a_person());
    assert_eq!(judged(&skiff), [line_of(&flood(0), BY)], "said once");
    let before = crate::lines::said_holding(UNKEPT).len();
    for turn in 0..3 {
        leaves(&store, &flood(0));
        let told = judged(&skiff);
        if turn == 0 {
            assert_eq!(told, [line_of("s-jetty", ENDS)], "the one unsaid is told");
        } else {
            assert_eq!(
                told, [""; 0],
                "turn {turn}: the one back takes up what it was told"
            );
        }
        stands(&store, &flood(0), &by_a_person());
        assert_eq!(
            judged(&skiff),
            [""; 0],
            "turn {turn}: full again within ten minutes of saying so, the log is told nothing"
        );
        leaves(&store, "s-jetty");
        assert_eq!(
            judged(&skiff),
            [""; 0],
            "turn {turn}: the first, back within ten minutes of its line, is told of no more"
        );
        stands(&store, "s-jetty", &two_keys());
        assert_eq!(
            judged(&skiff),
            [""; 0],
            "turn {turn}: nor is the log told it is full"
        );
        tokio::time::advance(TEN_MINUTES / 10).await;
    }
    assert_eq!(told_since(before).len(), 1, "one line in three turns");
    tokio::time::advance(TEN_MINUTES).await;
    assert_eq!(
        judged(&skiff),
        [FULL],
        "ten minutes on, a session unsaid still, the log is told once more that it is full"
    );
    assert_eq!(judged(&skiff), [""; 0], "and once");
    leaves(&store, &flood(1));
    assert_eq!(
        judged(&skiff),
        [line_of("s-jetty", ENDS)],
        "and with room, the one unsaid is told of anew, ten minutes past its line"
    );
}

// What a node keeps of sessions that left is bounded as what it
// keeps of those it holds, at 1,024: past them those told longest
// ago are forgotten first, of those told at once the first by their
// ids, and no more than are past 1,024; the one told last is kept
// though its id is the first. A node says 512 such lines in ten
// minutes, so more than 1,024 leave inside ten minutes only where
// some were held back: 512 are told, and 1,023 held back a minute on.
#[tokio::test(start_paused = true)]
async fn of_more_than_1024_sessions_that_left_the_one_told_longest_ago_is_forgotten_first() {
    let wave = |n: usize| format!("wave{n:04}");
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    for n in 0..512 {
        stands(&store, &wave(n), &two_keys());
    }
    let before = crate::lines::said_holding(UNKEPT).len();
    let skiff = started(dir.path(), &store);
    let told = told_since(before).len();
    assert_eq!(told, 512, "512 are told, none held back");
    for n in 0..512 {
        leaves(&store, &wave(n));
    }
    assert_eq!(judged(&skiff), [""; 0], "each goes and says nothing");
    tokio::time::advance(TEN_MINUTES / 10).await;
    for n in 0..1023 {
        stands(&store, &flood(n), &two_keys());
    }
    let held = [held_back(1023)];
    assert_eq!(judged(&skiff), held, "1,023 more are held back a minute on");
    for n in 0..1023 {
        leaves(&store, &flood(n));
    }
    assert_eq!(judged(&skiff), [""; 0], "and go: 1,535 have left");
    // Of the 512 told at once, the 511 past 1,024 are forgotten, the
    // first by their ids: the 511th, back, is one never told of, held
    // back and said once a line may be, and the 512th says nothing.
    stands(&store, &wave(510), &two_keys());
    stands(&store, &wave(511), &two_keys());
    assert_eq!(judged(&skiff), [""; 0], "back, one is held back");
    tokio::time::advance(TEN_MINUTES / 10 * 9).await;
    assert_eq!(
        judged(&skiff),
        [line_of(&wave(510), ENDS)],
        "511 were forgotten, the first by their ids: the 511th is told of anew, the 512th not"
    );
    // The one told last is the first by its id, and with the one
    // told before it the 1,025th kept of those that left: it is kept.
    stands(&store, "a-reef", &two_keys());
    let last = [line_of("a-reef", ENDS)];
    assert_eq!(judged(&skiff), last, "one more is told, and the last");
    leaves(&store, &wave(510));
    leaves(&store, "a-reef");
    assert_eq!(judged(&skiff), [""; 0], "and they go: 1,025 have left");
    stands(&store, "a-reef", &two_keys());
    let kept = "back, the first by its id is told of no more: the one told last was kept";
    assert_eq!(judged(&skiff), [""; 0], "{kept}");
}
