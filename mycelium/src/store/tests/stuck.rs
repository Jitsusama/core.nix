//! What a store keeps of a session said to be stuck: the word its
//! machine's node said, whole, read beside the session's presence and
//! nowhere else. One body of asserts runs over the folders and over
//! the fake, so the fake can't drift from what the folders do. The
//! folders are read with their watch standing, as a node reads them,
//! so a reading made before a word moved must not be handed out
//! after it.

use std::collections::BTreeMap;
use std::fs;
use std::io;
use std::os::unix::fs::PermissionsExt;
use std::path::PathBuf;

use serde_json::{Value, json};

use crate::store::folders::Folders;
use crate::store::{Change, Changes, Store, memory};

/// Keeps `body` as the presence `machine` says of `session`, with
/// what that machine says the session is stuck on, as a link that
/// heard both keeps them.
fn put_with(
    store: &impl Store,
    (session, machine): (&str, &str),
    body: &Value,
    stuck: Option<&Value>,
) -> io::Result<()> {
    // A stand-in until a store keeps such a word: the presence alone.
    let _ = stuck;
    store.put_presence(session, machine, body)
}

/// Says to `store` what this machine's node finds its own `session`
/// stuck on, or that it finds it so no more.
fn says_own(store: &impl Store, session: &str, stuck: Option<&Value>) {
    // A stand-in until a store keeps such a word: nothing is said.
    let _ = (store, session, stuck);
}

/// What `store`'s reading says each of its sessions is stuck on.
fn read_stuck(store: &impl Store) -> BTreeMap<String, Value> {
    // A stand-in until a reading holds such words: none is read.
    let _ = store;
    BTreeMap::new()
}

/// What one session alone is read stuck on.
fn only(session: &str, stuck: &Value) -> BTreeMap<String, Value> {
    BTreeMap::from([(session.to_owned(), stuck.clone())])
}

/// A presence as a session says one.
fn presence(session: &str) -> Value {
    json!({"session": session, "addresses": [], "groups": [], "state": "listening"})
}

/// A word as a node says one, with `of` as what the session is stuck
/// on.
fn word(of: &str) -> Value {
    json!({"why": "gone", "since": 7, "by": "node", "of": of})
}

/// A word that is `bytes` long as JSON.
fn word_sized(bytes: usize) -> Value {
    let bare = word("").to_string().len();
    word(&"a".repeat(bytes - bare))
}

/// How many changes of presence `changes` holds told and not yet
/// taken.
fn told(changes: &mut Changes) -> usize {
    let mut told = 0;
    while let Ok(change) = changes.changes.try_recv() {
        if matches!(change, Change::Presence) {
            told += 1;
        }
    }
    told
}

/// A store over folders of its own, and its presence folder.
fn folders() -> (tempfile::TempDir, Folders, PathBuf) {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (mesh, claims) = (dir.path().join("mesh"), dir.path().join("claims"));
    let presence = mesh.join("presence");
    fs::create_dir_all(&presence).expect("the presence folder");
    fs::create_dir_all(&claims).expect("the claims");
    // This account's alone to write in, whatever this run's mask.
    for own in [&presence, &mesh, &claims] {
        fs::set_permissions(own, fs::Permissions::from_mode(0o755)).expect("its own");
    }
    let store = Folders::open(&mesh, &claims).expect("the folders open");
    (dir, store, presence)
}

/// A word another machine says with a presence is read whole beside
/// it, words this build knows nothing of among them, and a put that
/// says none takes it away.
fn a_word_said_with_a_presence_is_read_whole_until_a_put_says_none(store: &impl Store) {
    let said = json!({"why": "a word of later", "since": 7, "by": "node",
                      "more": {"told": [1, "two"]}});
    put_with(store, ("s-tern", "tern"), &presence("s-tern"), Some(&said)).expect("kept");
    put_with(store, ("s-heron", "tern"), &presence("s-heron"), None).expect("kept");
    assert_eq!(
        read_stuck(store),
        only("s-tern", &said),
        "the word is read whole beside its presence, and none beside one put with none"
    );
    let other = word("killed by signal 9");
    put_with(store, ("s-tern", "tern"), &presence("s-tern"), Some(&other)).expect("kept");
    assert_eq!(
        read_stuck(store),
        only("s-tern", &other),
        "a later word stands in the first's place, the presence saying what it said"
    );
    store
        .put_presence("s-tern", "tern", &presence("s-tern"))
        .expect("kept");
    assert_eq!(
        read_stuck(store),
        BTreeMap::new(),
        "a put that says no word takes away the one said before"
    );
}

#[test]
fn a_word_said_with_a_presence_is_read_whole_from_the_fake_until_a_put_says_none() {
    a_word_said_with_a_presence_is_read_whole_until_a_put_says_none(&memory::Memory::default());
}

#[tokio::test]
async fn a_word_said_with_a_presence_is_read_whole_from_the_folders_until_a_put_says_none() {
    let (_dir, store, _presence) = folders();
    let _watch = store.changes().expect("the store tells its changes");
    a_word_said_with_a_presence_is_read_whole_until_a_put_says_none(&store);
}

/// A presence that is refused leaves the word kept of its session as
/// it stood.
fn a_presence_refused_leaves_the_word_that_stood(store: &impl Store) {
    let said = word("exited with code 3");
    put_with(store, ("s-tern", "tern"), &presence("s-tern"), Some(&said)).expect("kept");
    let refused = put_with(
        store,
        ("s-tern", "tern"),
        &presence("s-heron"),
        Some(&word("killed by signal 9")),
    );
    assert_eq!(
        refused.map_err(|error| error.kind()),
        Err(io::ErrorKind::InvalidData),
        "a presence that names another session is refused"
    );
    assert_eq!(
        read_stuck(store),
        only("s-tern", &said),
        "and the word that stood is the word read"
    );
}

#[test]
fn a_presence_the_fake_refuses_leaves_the_word_that_stood() {
    a_presence_refused_leaves_the_word_that_stood(&memory::Memory::default());
}

#[tokio::test]
async fn a_presence_the_folders_refuse_leaves_the_word_that_stood() {
    let (_dir, store, _presence) = folders();
    let _watch = store.changes().expect("the store tells its changes");
    a_presence_refused_leaves_the_word_that_stood(&store);
}

/// A word is read only beside a presence its sayer says: this
/// machine's node's beside one of this machine's own, another
/// machine's beside one that machine says.
fn a_word_is_read_only_beside_a_presence_its_sayer_says(store: &impl Store) {
    let (own, far) = (word("as this machine's node says"), word("as tern says"));
    put_with(store, ("s-tern", "tern"), &presence("s-tern"), None).expect("kept");
    says_own(store, "s-tern", Some(&own));
    assert_eq!(
        read_stuck(store),
        BTreeMap::new(),
        "what this machine's node says is not read beside a presence tern says"
    );
    put_with(store, ("s-tern", "tern"), &presence("s-tern"), Some(&far)).expect("kept");
    assert_eq!(
        read_stuck(store),
        only("s-tern", &far),
        "tern's word is the one read beside tern's presence"
    );
    store
        .put_own_presence("s-skiff", &presence("s-skiff"))
        .expect("held");
    says_own(store, "s-skiff", Some(&own));
    let both = BTreeMap::from([
        ("s-skiff".to_owned(), own.clone()),
        ("s-tern".to_owned(), far.clone()),
    ]);
    assert_eq!(
        read_stuck(store),
        both,
        "this machine's node's word is read beside its own session's presence"
    );
    says_own(store, "s-skiff", None);
    assert_eq!(
        read_stuck(store),
        only("s-tern", &far),
        "and no more once its node finds it stuck no longer"
    );
}

#[test]
fn a_word_is_read_from_the_fake_only_beside_a_presence_its_sayer_says() {
    a_word_is_read_only_beside_a_presence_its_sayer_says(&memory::Memory::default());
}

#[tokio::test]
async fn a_word_is_read_from_the_folders_only_beside_a_presence_its_sayer_says() {
    let (_dir, store, _presence) = folders();
    let _watch = store.changes().expect("the store tells its changes");
    a_word_is_read_only_beside_a_presence_its_sayer_says(&store);
}

/// The log's line of a word past the most kept, whole.
fn past_most(session: &str, stuck: &Value) -> String {
    let size = stuck.to_string().len();
    format!(
        "tern says {session} is stuck in {size} bytes, past the 1024 kept of such a word, so \
         its presence is kept without it"
    )
}

/// How many lines this thread's log holds that read `line` whole.
fn lines_reading(line: &str) -> usize {
    let said = crate::lines::said();
    said.iter().filter(|one| one.as_str() == line).count()
}

/// A word past a kibibyte is left out, its presence kept, and the log
/// says so once for as long as the session's word stays past it: a
/// word that fits, and the presence let go, each begin it anew. The
/// two words are a kibibyte whole and one byte more.
fn a_word_past_the_most_kept_is_left_out_and_said_once(store: &impl Store) {
    let (fits, long) = (word_sized(1024), word_sized(1025));
    let line = past_most("s-tern", &long);
    put_with(store, ("s-tern", "tern"), &presence("s-tern"), Some(&fits)).expect("kept");
    assert_eq!(
        read_stuck(store),
        only("s-tern", &fits),
        "a word of the most kept, 1024 bytes, is read"
    );
    put_with(store, ("s-tern", "tern"), &presence("s-tern"), Some(&long)).expect("kept");
    put_with(store, ("s-tern", "tern"), &presence("s-tern"), Some(&long)).expect("kept");
    assert_eq!(
        read_stuck(store),
        BTreeMap::new(),
        "one a byte past it is left out, and the word that fit is read no more"
    );
    let kept: Vec<String> = (store.presences().into_iter())
        .map(|one| one.session)
        .collect();
    assert_eq!(kept, ["s-tern"], "its presence is kept all the same");
    assert_eq!(lines_reading(&line), 1, "said once, though put twice");
    put_with(store, ("s-tern", "tern"), &presence("s-tern"), Some(&fits)).expect("kept");
    put_with(store, ("s-tern", "tern"), &presence("s-tern"), Some(&long)).expect("kept");
    assert_eq!(
        lines_reading(&line),
        2,
        "said again once a word that fit came between"
    );
    store.remove_presence("s-tern", "tern").expect("let go");
    put_with(store, ("s-tern", "tern"), &presence("s-tern"), Some(&long)).expect("kept");
    assert_eq!(
        lines_reading(&line),
        3,
        "and again of a session whose presence was let go between"
    );
}

#[test]
fn a_word_past_the_most_the_fake_keeps_is_left_out_and_said_once() {
    a_word_past_the_most_kept_is_left_out_and_said_once(&memory::Memory::default());
}

#[tokio::test]
async fn a_word_past_the_most_the_folders_keep_is_left_out_and_said_once() {
    let (_dir, store, _presence) = folders();
    let _watch = store.changes().expect("the store tells its changes");
    a_word_past_the_most_kept_is_left_out_and_said_once(&store);
}

/// No word outlasts its presence: one let go takes its word with it,
/// and one that comes back with no word says none.
fn no_word_outlasts_its_presence(store: &impl Store) {
    let said = word("killed by signal 9");
    put_with(store, ("s-tern", "tern"), &presence("s-tern"), Some(&said)).expect("kept");
    assert_eq!(
        read_stuck(store),
        only("s-tern", &said),
        "read while its presence stands"
    );
    store.remove_presence("s-tern", "tern").expect("let go");
    assert_eq!(
        read_stuck(store),
        BTreeMap::new(),
        "none is read of a session whose presence was let go"
    );
    store
        .put_presence("s-tern", "tern", &presence("s-tern"))
        .expect("kept");
    assert_eq!(
        read_stuck(store),
        BTreeMap::new(),
        "nor once its presence comes back saying none"
    );
}

#[test]
fn no_word_outlasts_its_presence_in_the_fake() {
    no_word_outlasts_its_presence(&memory::Memory::default());
}

#[tokio::test]
async fn no_word_outlasts_its_presence_in_the_folders() {
    let (_dir, store, _presence) = folders();
    let _watch = store.changes().expect("the store tells its changes");
    no_word_outlasts_its_presence(&store);
}

/// What this machine's node says of its own session is told as a
/// change of presence where it moved, and only there.
fn an_own_word_is_told_only_where_it_moved(store: &impl Store, changes: &mut Changes) {
    let said = word("exited with code 3");
    let _ = told(changes);
    says_own(store, "s-skiff", Some(&said));
    says_own(store, "s-skiff", Some(&said));
    assert_eq!(
        told(changes),
        1,
        "a word said, and said again the same, is told once"
    );
    says_own(store, "s-skiff", None);
    says_own(store, "s-skiff", None);
    assert_eq!(told(changes), 1, "and its going is told once");
    says_own(store, "s-skiff", Some(&said));
    says_own(store, "s-skiff", Some(&word("killed by signal 9")));
    assert_eq!(told(changes), 2, "a word that changes is told each time");
}

#[tokio::test]
async fn an_own_word_is_told_by_the_fake_only_where_it_moved() {
    let store = memory::Memory::default();
    let mut changes = store.changes().expect("the store tells its changes");
    an_own_word_is_told_only_where_it_moved(&store, &mut changes);
}

#[tokio::test]
async fn an_own_word_is_told_by_the_folders_only_where_it_moved() {
    let (_dir, store, _presence) = folders();
    let mut changes = store.changes().expect("the store tells its changes");
    an_own_word_is_told_only_where_it_moved(&store, &mut changes);
}

// The folders alone: the file a presence lies in can come to say
// another machine than the one whose word is kept, written by a node
// that ran before this one or a hand. The word kept is tern's, so it
// is not read beside what wren says.
#[tokio::test]
async fn a_word_is_not_read_beside_a_file_that_says_another_machine() {
    let (_dir, store, folder) = folders();
    let said = word("killed by signal 9");
    put_with(&store, ("s-tern", "tern"), &presence("s-tern"), Some(&said)).expect("kept");
    assert_eq!(
        read_stuck(&store),
        only("s-tern", &said),
        "read beside the presence tern says"
    );
    let file = folder.join("s-tern.json");
    let kept = fs::read_to_string(&file).expect("the file the put wrote");
    let staged = folder.join(".s-tern.json.tmp");
    fs::write(&staged, kept.replace("\"tern\"", "\"wren\"")).expect("staged");
    fs::rename(&staged, &file).expect("laid over it");
    let reading = store.reading();
    let whose = reading
        .presences
        .first()
        .and_then(|one| one.elsewhere.clone());
    assert_eq!(
        whose.as_deref(),
        Some("wren"),
        "the presence read is the one wren is said to say"
    );
    assert_eq!(
        read_stuck(&store),
        BTreeMap::new(),
        "and tern's word is not read beside it"
    );
}

// The folders alone: a file can be laid in the presence folder by
// another hand once this store let the session's presence go. The
// word went with that presence, so none is read beside a file laid
// since, though it says the same machine.
#[tokio::test]
async fn a_word_let_go_with_its_presence_is_not_read_beside_a_file_laid_since() {
    let (_dir, store, folder) = folders();
    let said = word("killed by signal 9");
    put_with(&store, ("s-tern", "tern"), &presence("s-tern"), Some(&said)).expect("kept");
    assert_eq!(
        read_stuck(&store),
        only("s-tern", &said),
        "read while its presence stands"
    );
    let file = folder.join("s-tern.json");
    let kept = fs::read_to_string(&file).expect("the file the put wrote");
    store.remove_presence("s-tern", "tern").expect("let go");
    let staged = folder.join(".s-tern.json.tmp");
    fs::write(&staged, kept).expect("staged");
    fs::rename(&staged, &file).expect("laid again");
    let reading = store.reading();
    let whose = reading
        .presences
        .first()
        .and_then(|one| one.elsewhere.clone());
    assert_eq!(
        whose.as_deref(),
        Some("tern"),
        "the presence read is one tern is said to say"
    );
    assert_eq!(
        read_stuck(&store),
        BTreeMap::new(),
        "and the word let go with the first is not read beside it"
    );
}
