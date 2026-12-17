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

// A session knows what no node reads of it: a question nobody
// answered, a run that ended on a failed call. It says so in its own
// presence, and its record says it as it says a node's word, with
// whose word it is, so whoever draws the stuck reads one key.
#[tokio::test]
async fn a_living_session_that_says_itself_stuck_is_said_so_in_its_record_as_its_own_word() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    began(dir.path(), 2);
    let store = Memory::default();
    let word = says("peer-silent", SINCE, "[a1b2c3d4] to KESTREL");
    saying(&store, "0d11", true, &word);
    session(&store, "0d12", true, 0, &json!({}));
    let skiff = started(dir.path(), &store);
    assert_eq!(
        stuck(&skiff, "0d11"),
        json!({"why": "peer-silent", "since": SINCE, "by": "session",
               "of": "[a1b2c3d4] to KESTREL"}),
        "its record says its own word: why, since when, whose it is and on what"
    );
    assert_eq!(
        stuck(&skiff, "0d12"),
        Value::Null,
        "one beside it that says nothing of itself is said stuck in no way"
    );
}

// The words a session says are a closed set, each read by name.
#[tokio::test]
async fn each_cause_a_session_names_is_read() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    began(dir.path(), 2);
    let store = Memory::default();
    let whys = [
        ("0d21", "turn-failed"),
        ("0d22", "calls-refused"),
        ("0d23", "call-held"),
        ("0d24", "peer-silent"),
        ("0d25", "job-late"),
        ("0d26", "step-silent"),
    ];
    for (id, why) in whys {
        saying(&store, id, true, &says(why, SINCE, "what it is stuck on"));
    }
    let skiff = started(dir.path(), &store);
    for (id, why) in whys {
        assert_eq!(
            stuck(&skiff, id),
            says(why, SINCE, "what it is stuck on"),
            "{id} is said stuck for {why}, as it says"
        );
    }
}

// A presence is whatever its session's machine wrote, so the word
// is held to its shape as it is read: one line of a hundred and
// twenty characters at most, no key a session doesn't say, and no
// line where it says none.
#[tokio::test]
async fn what_a_session_says_it_is_stuck_on_is_held_to_one_short_line_and_its_own_keys() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    began(dir.path(), 2);
    let store = Memory::default();
    let long = "a guard refused it ".repeat(8);
    assert!(long.chars().count() > 120, "the case's line is long");
    saying(&store, "0d31", true, &says("calls-refused", SINCE, &long));
    let lines = says(
        "turn-failed",
        SINCE,
        "\n  \n  the model's call failed \nand more",
    );
    saying(&store, "0d32", true, &lines);
    let bare = json!({"why": "step-silent", "since": SINCE, "by": "session"});
    saying(&store, "0d33", true, &bare);
    let unsaid = json!({"why": "job-late", "since": SINCE, "by": "session", "of": 7,
                        "weight": {"started": 9, "orchestrates": 9, "quest": "driving"},
                        "more": "a key no session says"});
    saying(&store, "0d34", true, &unsaid);
    let skiff = started(dir.path(), &store);
    let cut: String = long.chars().take(120).collect();
    assert_eq!(
        stuck(&skiff, "0d31"),
        says("calls-refused", SINCE, &cut),
        "a long line is cut to its first hundred and twenty characters"
    );
    assert_eq!(
        stuck(&skiff, "0d32"),
        says("turn-failed", SINCE, "the model's call failed"),
        "one of many lines is the first that says anything, with no space around it"
    );
    assert_eq!(
        stuck(&skiff, "0d33"),
        bare,
        "one that says no line is said with none"
    );
    assert_eq!(
        stuck(&skiff, "0d34"),
        json!({"why": "job-late", "since": SINCE, "by": "session"}),
        "a line that is no string, a weight and a key no session says are left out"
    );
}

// The word comes and goes with the presence that says it, on no
// minute's look: the sessions' watchers are told and a shut
// launcher's digest moves, each way.
#[tokio::test]
async fn a_word_come_or_taken_back_with_its_presence_tells_the_watchers_each_way() {
    use crate::daemon::Holds as _;
    let dir = tempfile::tempdir().expect("a temporary folder");
    began(dir.path(), 2);
    let store = Memory::default();
    session(&store, "0d41", true, 0, &json!({}));
    let skiff = started(dir.path(), &store);
    let mut told = skiff.told("session").expect("it tells of sessions");
    told.mark_unchanged();
    let before = digest(&skiff, "0d41");
    assert!(before.is_string(), "its record bears a digest: {before}");
    let word = says("call-held", SINCE, "#3 push the branch");
    saying(&store, "0d41", true, &word);
    skiff.read_sessions();
    assert_eq!(
        stuck(&skiff, "0d41"),
        word,
        "its record says the word as its presence comes to, before the node looks"
    );
    assert_eq!(
        told.has_changed().ok(),
        Some(true),
        "the watchers of the sessions are told"
    );
    assert_ne!(
        digest(&skiff, "0d41"),
        before,
        "and its record's digest moves, so a launcher that was shut reads it again"
    );
    session(&store, "0d41", true, 0, &json!({}));
    skiff.read_sessions();
    assert_eq!(
        stuck(&skiff, "0d41"),
        Value::Null,
        "it is said stuck no more as its presence says the word no longer"
    );
    assert_eq!(
        digest(&skiff, "0d41"),
        before,
        "and its digest is as it was before the word"
    );
}

// A link reads the store's reading, so the word reaches another
// machine only where the node says it to its store, as it says what
// it finds itself, and is gone from there as the session takes it
// back.
#[tokio::test]
async fn what_a_session_says_of_itself_is_said_to_the_store_as_its_record_says_it() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    began(dir.path(), 2);
    let store = Memory::default();
    let word = says("job-late", SINCE, "a build past its limit");
    saying(&store, "0d51", true, &word);
    session(&store, "0d52", true, 0, &json!({}));
    let skiff = started(dir.path(), &store);
    assert_eq!(
        kept_stuck(&store),
        BTreeMap::from([("0d51".to_owned(), stuck(&skiff, "0d51"))]),
        "the store's reading says the one that says so, as its record does"
    );
    assert_eq!(kept_stuck(&store)["0d51"], word, "which is its own word");
    session(&store, "0d51", true, 0, &json!({}));
    skiff.read_sessions();
    assert_eq!(
        kept_stuck(&store),
        BTreeMap::new(),
        "and says none once its presence says the word no longer"
    );
    saying(&store, "0d51", true, &word);
    skiff.read_sessions();
    assert_eq!(
        kept_stuck(&store).remove("0d51"),
        Some(word.clone()),
        "it is said there again as the session says it again"
    );
    let parked = json!({"stuck": word, "state": "parked"});
    session(&store, "0d51", false, 0, &parked);
    skiff.read_sessions();
    assert_eq!(
        (stuck(&skiff, "0d51"), kept_stuck(&store)),
        (Value::Null, BTreeMap::new()),
        "and no more of one that parked with the word still in its presence"
    );
}

// What only a node knows of a session stands over what the session
// says: one whose carry hangs is said so whatever it says of itself,
// and its own word is said again once the node finds nothing.
#[tokio::test]
async fn what_the_node_finds_of_a_session_stands_over_what_the_session_says_of_itself() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    began(dir.path(), 2);
    let store = Memory::default();
    let word = says("peer-silent", SINCE, "[a1b2c3d4] to KESTREL");
    saying(&store, "0d61", true, &word);
    let mut skiff = started(dir.path(), &store);
    skiff.carries = dir.path().join("carries.jsonl");
    assert_eq!(stuck(&skiff, "0d61"), word, "its own word at first");
    carried(&skiff, "0d61", "kestrel", 40);
    looks(&skiff);
    let hangs = stuck(&skiff, "0d61");
    assert_eq!(
        (hangs["why"].as_str(), hangs["by"].as_str()),
        (Some("carry-stuck"), Some("node")),
        "what the node finds of its carry stands over its own word"
    );
    assert_eq!(
        kept_stuck(&store),
        BTreeMap::from([("0d61".to_owned(), hangs)]),
        "in the store's reading as in its record"
    );
    fs::write(&skiff.carries, "").expect("the carries taken away");
    looks(&skiff);
    assert_eq!(
        stuck(&skiff, "0d61"),
        word,
        "and its own word is said again once the node finds nothing"
    );
    assert_eq!(
        kept_stuck(&store),
        BTreeMap::from([("0d61".to_owned(), word)]),
        "in the store's reading too"
    );
}

// The judge of a worker's connections says its word of a session
// between looks, and takes it back the same way: the session's own
// word gives way to it and is said again as it goes, in its record
// and to the store, with no look between.
#[tokio::test]
async fn a_sessions_own_word_gives_way_to_not_presenting_and_is_said_again_after_it() {
    use crate::record::stuck::{Stuck, Why};
    let dir = tempfile::tempdir().expect("a temporary folder");
    began(dir.path(), 2);
    let store = Memory::default();
    let word = says("call-held", SINCE, "#3 push the branch");
    saying(&store, "0d71", true, &word);
    let skiff = started(dir.path(), &store);
    let judged = Stuck::by_node(Why::NotPresenting, SINCE + 1, Some("hold a0466b52"));
    skiff.says_not_presenting("0d71", Some(judged));
    let said = stuck(&skiff, "0d71");
    assert_eq!(
        (said["why"].as_str(), said["by"].as_str()),
        (Some("not-presenting"), Some("node")),
        "the judge's word stands over its own"
    );
    assert_eq!(
        kept_stuck(&store),
        BTreeMap::from([("0d71".to_owned(), said)]),
        "in the store's reading as in its record"
    );
    skiff.says_not_presenting("0d71", None);
    assert_eq!(
        (stuck(&skiff, "0d71"), kept_stuck(&store).remove("0d71")),
        (word.clone(), Some(word)),
        "and its own word is said again, in both, as the judge takes its word back"
    );
}

// A session at rest takes its word back as each run starts and says
// it again after with a later moment. A record and a store written
// for the moment alone would cost a write, a whole presence over
// each link and a build for each watcher at every run of a session
// that stays stuck on the one thing, so the word held stands until
// its cause or its line moves.
#[tokio::test]
async fn a_moment_that_moves_alone_under_the_same_cause_and_line_moves_no_record_or_store() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    began(dir.path(), 2);
    let store = Memory::default();
    let first = says("peer-silent", SINCE, "[a1b2c3d4] to KESTREL");
    saying(&store, "0d81", true, &first);
    let skiff = started(dir.path(), &store);
    let before = digest(&skiff, "0d81");
    let later = says("peer-silent", SINCE + 90_000, "[a1b2c3d4] to KESTREL");
    saying(&store, "0d81", true, &later);
    skiff.read_sessions();
    assert_eq!(
        (stuck(&skiff, "0d81"), kept_stuck(&store).remove("0d81")),
        (first.clone(), Some(first)),
        "said again for the same cause on the same line, the word held stands in both"
    );
    assert_eq!(
        digest(&skiff, "0d81"),
        before,
        "and its record's digest stands, so a shut launcher reads nothing again"
    );
    let other = says("peer-silent", SINCE + 180_000, "[e5f6a7b8] to OSPREY");
    saying(&store, "0d81", true, &other);
    skiff.read_sessions();
    assert_eq!(
        (stuck(&skiff, "0d81"), kept_stuck(&store).remove("0d81")),
        (other.clone(), Some(other)),
        "a line that moves is said whole, with its own moment"
    );
    let failed = says("turn-failed", SINCE + 270_000, "[e5f6a7b8] to OSPREY");
    saying(&store, "0d81", true, &failed);
    skiff.read_sessions();
    assert_eq!(
        (stuck(&skiff, "0d81"), kept_stuck(&store).remove("0d81")),
        (failed.clone(), Some(failed)),
        "and so is a cause that moves"
    );
}
