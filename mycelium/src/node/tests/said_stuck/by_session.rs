//! That a session is stuck by its own word: what a living session
//! of this machine says of itself in its presence's `stuck`, said in
//! its record and to the store as the node says what it finds
//! itself, where the node finds nothing of the session. Never of one
//! that says none or a word out of shape, of one that lives no more,
//! or of one another machine runs, whose node says its word.

use super::*;

/// The moment the cases' sessions say they are stuck since, in
/// milliseconds since the epoch.
const SINCE: i64 = 1_797_000_000_000;

/// A word a session says of itself: stuck for `why` since `since`,
/// on `of`.
fn says(why: &str, since: i64, of: &str) -> Value {
    json!({"why": why, "since": since, "by": "session", "of": of})
}

/// Stands `id` on skiff, living or not, its presence saying `stuck`.
fn saying(store: &Memory, id: &str, lives: bool, stuck: &Value) {
    session(store, id, lives, 0, &json!({"stuck": stuck}));
}

// A presence that says no such word, or one in any shape but the
// one a session says its own in, tells nothing: the node guesses at
// no word, and a word said as a node's or as anybody's but the
// session's is not the session's to say.
#[tokio::test]
async fn a_presence_that_says_none_or_a_word_out_of_shape_is_said_stuck_in_no_way() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    began(dir.path(), 2);
    let store = Memory::default();
    let mut unnamed = says("peer-silent", SINCE, "[a1b2c3d4] to KESTREL");
    unnamed.as_object_mut().expect("an object").remove("by");
    let mut undated = says("peer-silent", SINCE, "[a1b2c3d4] to KESTREL");
    undated.as_object_mut().expect("an object").remove("since");
    let since = |since: Value| json!({"why": "job-late", "since": since, "by": "session"});
    let said = [
        ("0c11", json!(null), "it says none"),
        ("0c12", json!("peer-silent"), "its word is a string"),
        (
            "0c13",
            json!([says("job-late", SINCE, "a build")]),
            "a list",
        ),
        ("0c14", unnamed, "it names nobody whose word it is"),
        (
            "0c15",
            json!({"why": "peer-silent", "since": SINCE, "by": "node"}),
            "it says the word is a node's",
        ),
        (
            "0c16",
            json!({"why": "peer-silent", "since": SINCE, "by": "person"}),
            "it says the word is its person's",
        ),
        (
            "0c17",
            json!({"why": "gone", "since": SINCE, "by": "session"}),
            "it says a word only a node says",
        ),
        (
            "0c18",
            json!({"why": "a word of later", "since": SINCE, "by": "session"}),
            "it says a word no session says",
        ),
        ("0c19", undated, "it says no moment"),
        (
            "0c1a",
            since(json!("1797000000000")),
            "its moment is a string",
        ),
        ("0c1b", since(json!(-1)), "its moment is before the epoch"),
        (
            "0c1c",
            since(json!(8_640_000_000_000_001_i64)),
            "its moment is past the last a date holds",
        ),
        ("0c1d", since(json!(true)), "its moment is no number"),
        (
            "0c1e",
            since(json!(1_797_000_000_000.5_f64)),
            "its moment is no whole number",
        ),
    ];
    for (id, stuck, _) in &said {
        saying(&store, id, true, stuck);
    }
    let skiff = started(dir.path(), &store);
    looks(&skiff);
    for (id, _, why) in &said {
        assert_eq!(
            stuck(&skiff, id),
            Value::Null,
            "{id} is said stuck in no way: {why}"
        );
    }
    assert_eq!(
        kept_stuck(&store),
        BTreeMap::new(),
        "and the store's reading says none of them stuck"
    );
}

// A session takes its word back while it lives. One that said it
// ended, or parked, with the word still in its last presence can
// take nothing back, so the word says nothing of it.
#[tokio::test]
async fn one_that_ended_or_parked_is_not_said_stuck_by_a_word_its_last_presence_kept() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    began(dir.path(), 2);
    let store = Memory::default();
    let word = says("peer-silent", SINCE, "[a1b2c3d4] to KESTREL");
    let ended = json!({"ended": jiff::Timestamp::now().to_string(), "stuck": word});
    session(&store, "0c21", false, 0, &ended);
    let parked = json!({"state": "parked", "stuck": word});
    session(&store, "0c22", false, 0, &parked);
    let skiff = started(dir.path(), &store);
    looks(&skiff);
    for (id, why) in [("0c21", "it said it ended"), ("0c22", "it parked")] {
        assert_eq!(
            stuck(&skiff, id),
            Value::Null,
            "{id} is said stuck in no way: {why}"
        );
    }
    assert_eq!(
        kept_stuck(&store),
        BTreeMap::new(),
        "and the store's reading says neither stuck"
    );
}

/// Keeps in `store` the presence tern says of `session`, its body
/// saying `own` as the session's word of itself, with what tern's
/// node says the session is stuck on, as a link that heard both
/// keeps them.
fn heard_saying(store: &Memory, session: &str, own: Option<&Value>, stuck: Option<&Value>) {
    use crate::store::Store as _;
    let at = jiff::Timestamp::now().to_string();
    let mut says = json!({"session": session, "addresses": [session.to_ascii_uppercase()],
                          "groups": [], "busy": false, "state": "listening", "at": at});
    if let Some(own) = own {
        says["stuck"] = own.clone();
    }
    store
        .put_presence_stuck(session, "tern", &says, stuck)
        .expect("kept");
}

// A session another machine runs is that machine's node's to read:
// what its body says of itself is read by no node but its own, so
// its record here says what tern's node said and nothing else.
#[tokio::test]
async fn one_another_machine_runs_is_said_stuck_by_no_word_of_its_own_body_here() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    began(dir.path(), 2);
    let store = Memory::default();
    let word = says("peer-silent", SINCE, "[a1b2c3d4] to KESTREL");
    heard_saying(&store, "0c31", Some(&word), None);
    let skiff = started(dir.path(), &store);
    looks(&skiff);
    assert_eq!(
        stuck(&skiff, "0c31"),
        Value::Null,
        "tern's node said nothing of it, so its record here says none"
    );
    assert_eq!(
        kept_stuck(&store),
        BTreeMap::new(),
        "and the store's reading says it stuck in no way"
    );
}

// A node that knows neither whose word `session` is nor the words a
// session says keeps what another machine's node said all the same:
// the word is kept whole and unread, so such a node loses nothing
// of the presence, the session or the word.
#[tokio::test]
async fn what_another_machines_node_says_a_session_said_of_itself_is_said_here_whole() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    began(dir.path(), 2);
    let store = Memory::default();
    heard_saying(&store, "0c41", None, None);
    let skiff = started(dir.path(), &store);
    looks(&skiff);
    for why in [
        "turn-failed",
        "calls-refused",
        "call-held",
        "peer-silent",
        "job-late",
        "step-silent",
    ] {
        let word = says(why, SINCE, "what it is stuck on");
        heard_saying(&store, "0c41", Some(&word), Some(&word));
        skiff.read_sessions();
        assert_eq!(
            stuck(&skiff, "0c41"),
            word,
            "tern's node's word of it is said whole, as the session's own for {why}"
        );
        assert_eq!(
            kept_stuck(&store),
            BTreeMap::from([("0c41".to_owned(), word)]),
            "and the store's reading keeps it as it came"
        );
    }
    heard_saying(&store, "0c41", None, None);
    skiff.read_sessions();
    assert_eq!(
        stuck(&skiff, "0c41"),
        Value::Null,
        "and no more once tern's node says it of the session no longer"
    );
}
