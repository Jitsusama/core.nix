//! What a shut launcher's watch hears through a running node of a
//! session whose presence moves: nothing while it moves only what a
//! harness says as the session works, and one line, holding the
//! session as it stands, once it moves a field the launcher reads
//! shut. And what the node itself says of a session, laid on its
//! record from no presence, moves what a shut launcher is told by.

use super::*;

mod names_shown;

/// What the session `id` says on kestrel, titled `title`, written ten
/// seconds before this is asked for less `second`, so a later
/// `second` is a later writing, each field a harness moves as a
/// session works saying `moving`.
fn working(id: &str, title: &str, moving: &str, second: i64) -> Value {
    let at = jiff::Timestamp::now() - jiff::SignedDuration::from_secs(10 - second);
    json!({
        "session": id, "addresses": [id.to_uppercase()], "groups": [],
        "busy": true, "state": "working", "title": title,
        "at": at.to_string(),
        "changed": moving, "signsSince": moving, "waits": [moving],
        "trees": [moving], "events": [{"what": moving}],
        "strip": {"now": moving},
    })
}

// 8 December 2026: a shut launcher on a home of five hundred
// presences heard 46 lines a minute and read nothing of what had
// moved, since a harness had come to say six fields its digest held.
// The digest's own tests move each on a record made by hand, and the
// watch's own move a step and its time alone; this moves the six, and
// when each was written, as a harness does, through a node, on a
// watch asked as the shell asks one. A watch of every change beside
// it says the node judged the work before the title moved. That the
// shut one was sent nothing of it is held by its next line, which
// holds the one retitled and not the other, whose work was judged
// first.
#[tokio::test]
async fn a_shut_launchers_watch_hears_nothing_of_what_a_session_says_as_it_works() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("skiff").join("work.sock");
    let store = Memory::default();
    let (_stop, _node) = alone(&store, "skiff", &socket);
    let mut shut = Speaking::greeted(&socket).await;
    let put = |id: &str, title: &str, moving: &str, second: i64| {
        store
            .put_presence(id, "kestrel", &working(id, title, moving, second))
            .expect("the presence is kept");
    };
    shut.ask(json!({"id": 4, "ask": "watch", "kind": "session", "when": ["told"]}))
        .await;
    let stood = shut.next().await;
    assert_eq!(stood["records"], json!([]), "no session runs yet");
    let mut open = watching_sessions(&socket).await;
    put("there", "one", "first", 1);
    let keys = |line: &Value| -> Vec<String> {
        // A line that holds no changes names none, so the assert
        // that reads this prints the line it was sent.
        let changed = line["changed"].as_array();
        (changed.into_iter().flatten())
            .map(|one| one["key"].as_str().unwrap_or_default().to_owned())
            .collect()
    };
    let began = shut.next().await;
    assert_eq!(keys(&began), ["session:there"], "it alone: {began}");
    put("beside", "other", "first", 2);
    let began = shut.next().await;
    assert_eq!(keys(&began), ["session:beside"], "it alone: {began}");

    // Both work on, and the node judges it: an open launcher is sent
    // each.
    put("beside", "other", "second", 3);
    put("there", "one", "second", 4);
    changed_to(&mut open, &["session:there", "session:beside"], |one| {
        one["presence"]["changed"] == "second"
    })
    .await;

    // One of them is then titled anew.
    put("there", "two", "third", 5);
    let retitled = shut.next().await;
    let changed = retitled["changed"]
        .as_array()
        .map_or(&[][..], Vec::as_slice);
    assert_eq!(
        changed.len(),
        1,
        "the one retitled is sent alone, the other's work held back: {retitled}"
    );
    assert_eq!(
        (
            &changed[0]["key"],
            &changed[0]["presence"]["title"],
            &changed[0]["presence"]["changed"]
        ),
        (&json!("session:there"), &json!("two"), &json!("third")),
        "and no line came of its own work before its title moved: {retitled}"
    );
}

// The fence a node saw a session in is its record's own word, laid
// on from no presence. The digest is made once it is laid, so the
// record of a session first seen fenced says another digest, the one
// a shut launcher's watch is told by, and no other's does. No watch
// is asked here: that a moved digest is sent is the watch's own.
#[tokio::test]
async fn the_record_of_a_session_first_seen_in_a_fence_says_another_digest() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let present = [
        ("s-kelp", "KELP01", json!({}), true),
        ("s-tern", "TERN01", json!({}), true),
    ];
    let (mut shared, _store) = skiff_woven(dir.path(), &present);
    shared.fences = Arc::new(fences::Seen::at(dir.path().join("fences.json")));
    let told = |session: &str| {
        let sessions = daemon::Holds::records(&shared, "session").expect("the sessions");
        sessions[&format!("session:{session}")].value()["told"].clone()
    };
    let before = (told("s-kelp"), told("s-tern"));
    assert!(before.0.is_string(), "a session's record says its digest");

    let seen = [("s-kelp".to_owned(), crate::declared::Kind::Fence)];
    assert!(shared.fences.raise(&seen.into()), "it was seen fenced");
    assert_ne!(told("s-kelp"), before.0, "its record says another digest");
    assert_eq!(
        told("s-tern"),
        before.1,
        "and the other's says what it said"
    );
}

/// A mission in its shape that says `purpose`, changed `changes`
/// times, the last of them at `at`.
fn mission(purpose: &str, at: &str, changes: u64) -> Value {
    json!({"purpose": purpose, "end": {"when": "the kelp is charted"}, "by": "cell",
           "at": at, "changes": changes})
}

/// Two missions of one session: as it was first said, and as its
/// session's own edits left it, each of which moves its purpose, its
/// `at` and its `changes`.
fn missions() -> (Value, Value) {
    (
        mission("Chart the kelp", "2026-12-12T15:56:00.000Z", 0),
        mission("Chart the kelp beds", "2026-12-12T16:20:07.512Z", 3),
    )
}

/// What skiff's record of kind `kind` named `name` says as its digest
/// and as its mission, each where it says one, as the session at
/// KELP01 comes to say each of `said` as its mission in turn, none
/// where it comes to say no mission: skiff's node judges its
/// sessions at each, as it does when a presence moves.
fn told_with_each(
    kind: &str,
    name: &str,
    said: &[Option<&Value>],
) -> Vec<(Option<Value>, Option<Value>)> {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let present = [
        ("s-kelp", "KELP01", json!({}), true),
        ("s-tern", "TERN01", json!({}), true),
    ];
    let (shared, store) = skiff_woven(dir.path(), &present);
    let mut each = Vec::new();
    for mission in said {
        let mut says = json!({"session": "s-kelp", "addresses": ["KELP01"], "groups": [],
                              "busy": true, "state": "working",
                              "at": jiff::Timestamp::now().to_string()});
        if let Some(mission) = mission {
            says["mission"] = (*mission).clone();
        }
        store.start_here("s-kelp", says, true);
        shared.read_sessions();
        let record = said_of(&shared, kind, name);
        assert!(record.is_object(), "skiff holds a {kind} named {name}");
        each.push((record.get("told").cloned(), record.get("mission").cloned()));
    }
    each
}

// A cell's record says its session's mission and no digest: no
// launcher is woken by a cell, whose watch is sent each change. So
// what a cell's record says to wake a shut reader is the same with a
// mission, with another and with none: nothing.
#[tokio::test]
async fn a_cells_record_says_no_digest_with_a_mission_with_another_or_with_none() {
    let (first, other) = missions();
    assert_eq!(
        told_with_each("cell", "KELP01", &[Some(&first), Some(&other), None]),
        [
            (None, Some(first.clone())),
            (None, Some(other.clone())),
            (None, None)
        ],
        "its cell says each mission whole, and none where there is none, with no digest"
    );
}

// A session's digest is what a shut launcher wakes on. A launcher draws
// a mission only while it is open, and a mission's `at` and `changes`
// move with every edit its session makes: so the digest holds no
// mission, which would wake every shut launcher at each. Its record
// says the mission as it stands, and the same digest with it, with
// another and with none.
#[tokio::test]
async fn a_sessions_digest_is_the_same_with_a_mission_with_another_and_with_none() {
    let (first, other) = missions();
    let said = told_with_each(
        "session",
        "s-kelp",
        &[None, Some(&first), Some(&other), None],
    );
    let digest = said[0].0.clone();
    assert!(
        digest.as_ref().is_some_and(Value::is_string),
        "a session's record says its digest: {said:?}"
    );
    assert_eq!(
        said,
        [
            (digest.clone(), None),
            (digest.clone(), Some(first)),
            (digest.clone(), Some(other)),
            (digest, None)
        ],
        "its record says each mission as it stands, and one digest through them all"
    );
}
