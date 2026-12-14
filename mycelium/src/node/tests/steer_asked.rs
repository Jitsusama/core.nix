//! What a steer bears of the surface that asks it. A steer may say
//! one word of which of the person's surfaces asks it, and the node
//! keeps that word only where it proves its asker as it proves a
//! sprout's: then the line laid in the session's inbox bears who
//! asked under a key of its own, and the answer names the surface.
//! A word the node can't prove is dropped, its log saying why, and
//! the steer is told as one that named no surface. Nothing a steer
//! holds in its own words lays that key. The kernel's folder of
//! processes, the program and what the machine declares are the
//! stand-ins the sprout's cases use.

use super::sprout_said::surface::skiff_proving;
use super::*;

/// The address the one session on skiff goes by.
const ADDRESS: &str = "HERE01";

/// What each steer here says.
const SAID: &str = "carry on";

/// Skiff under `dir`, its asker judged `by` and proved as
/// [`skiff_proving`] stands it, with one session listening there
/// as [`ADDRESS`] and its steers' inboxes kept under `dir`.
fn skiff_listening(dir: &Path, by: By) -> Shared<Memory> {
    let mut skiff = skiff_proving(dir, by);
    let presence = listening("s-here", &[ADDRESS]);
    skiff.store.start_here("s-here", presence, true);
    skiff.read_sessions();
    skiff.steers = dir.join("steer");
    skiff
}

/// The person's words to [`ADDRESS`], as a steer says them.
fn persons_words() -> Value {
    json!({"text": SAID, "from": "person"})
}

/// What `skiff` answers as it is asked to tell `steer` to `address`,
/// the ask saying `surface` asks it where it says one: the answer
/// whole, as the line a client reads.
async fn answered_telling(
    skiff: &Shared<Memory>,
    address: &str,
    surface: Option<&str>,
    steer: Value,
) -> Value {
    let mut asked = json!({"address": address, "steer": steer});
    if let (Some(surface), Some(asked)) = (surface, asked.as_object_mut()) {
        asked.insert("surface".to_owned(), json!(surface));
    }
    let asked = serde_json::from_value::<Request>(json!({"Steer": asked}));
    let asked = asked.expect("a steer may say which surface asks it");
    let answer = tokio::time::timeout(PATIENCE, answered(skiff, Ok(asked)))
        .await
        .expect("a steer is answered within the case's patience");
    serde_json::to_value(answer).expect("an answer is a line of JSON")
}

/// The one line in the inbox [`ADDRESS`] has under `dir` that says
/// [`SAID`].
fn line_told(dir: &Path) -> Value {
    let held = held_in(&dir.join("steer").join(ADDRESS));
    let mut told = held
        .iter()
        .filter(|line| line.get("text") == Some(&json!(SAID)));
    match (told.next(), told.next()) {
        (Some(line), None) => line.clone(),
        _ => panic!("wanted one line in its inbox saying {SAID:?}: {held:?}"),
    }
}

/// What skiff answers a steer told to a session standing there
/// that bears no surface.
fn told_bare() -> Value {
    json!({"Ok": {"Steered": {"machine": "skiff"}}})
}

// Most steers name no surface: a session's, the command's, a
// surface of a build that says none. Such a steer lays no word of
// who asked, is answered none, and the log says nothing of a
// surface, though everything would prove its asker.
#[tokio::test]
async fn a_steer_that_names_no_surface_bears_none_and_is_answered_none() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let dir = fs::canonicalize(dir.path()).expect("its whole path");
    let skiff = skiff_listening(&dir, By::Person);
    let answer = answered_telling(&skiff, ADDRESS, None, persons_words()).await;
    assert_eq!(
        answer,
        told_bare(),
        "wanted the answer of a steer told here, naming no surface"
    );
    assert_eq!(
        line_told(&dir).get("asked"),
        None,
        "wanted no word of who asked on the line of a steer that named no surface"
    );
    assert_eq!(
        crate::lines::said_holding("surface"),
        Vec::<String>::new(),
        "wanted no line of a surface where none was named"
    );
}

// Who asked is the node's to lay and nobody's to say: a steer that
// holds the key in its own words, as a session handed them could
// pass them on, has it left out of the line, and is answered as
// one that named no surface.
#[tokio::test]
async fn who_asked_handed_in_a_steers_own_words_is_left_off_its_line() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let dir = fs::canonicalize(dir.path()).expect("its whole path");
    let skiff = skiff_listening(&dir, By::Person);
    let mut handed = persons_words();
    if let Some(handed) = handed.as_object_mut() {
        let asked = json!({"by": "person", "surface": "launcher", "at": 1});
        handed.insert("asked".to_owned(), asked);
    }
    let answer = answered_telling(&skiff, ADDRESS, None, handed).await;
    assert_eq!(
        answer,
        told_bare(),
        "wanted the answer of a steer that named no surface"
    );
    assert_eq!(
        line_told(&dir).get("asked"),
        None,
        "wanted the key a steer's own words held left off its line"
    );
}
