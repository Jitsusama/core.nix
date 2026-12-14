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

use super::sprout_said::surface::{UNIT, skiff_proving};
use super::*;

/// The address the one session on skiff goes by.
const ADDRESS: &str = "HERE01";

/// What each steer here says.
const SAID: &str = "carry on";

/// How the log says a steer whose word is dropped goes on.
const GOES_ON: &str = "it goes on as one that named no surface";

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

/// The line the log says of the surface launcher proved of a steer.
fn said_proved() -> String {
    format!(
        "a steer is asked by the surface launcher: its asker runs in the unit {UNIT} as the \
         program this machine declares as proving its surfaces"
    )
}

/// Now, as the milliseconds the node lays on a line.
fn now() -> i64 {
    jiff::Timestamp::now().as_millisecond()
}

// The launcher asks through one program, and the node takes that
// program's word of the surface where the kernel tells it runs in
// the unit the machine declares, as the program the declared link
// leads to. A steer it says the launcher asks, told to a session
// here, lays who asked on its line under a key of its own: the
// person, the surface and when the node proved it. The answer
// names the surface, and the log says the proof in one line.
#[tokio::test]
async fn a_steer_the_declared_program_asks_bears_who_asked_and_is_answered_its_surface() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let dir = fs::canonicalize(dir.path()).expect("its whole path");
    let skiff = skiff_listening(&dir, By::Person);
    let before = now();
    let answer = answered_telling(&skiff, ADDRESS, Some("launcher"), persons_words()).await;
    let after = now();
    assert_eq!(
        answer,
        json!({"Ok": {"Steered": {"machine": "skiff", "surface": "launcher"}}}),
        "wanted the answer to name the surface the node proved"
    );
    let line = line_told(&dir);
    let at = line.pointer("/asked/at").and_then(Value::as_i64);
    let at = at.unwrap_or_else(|| panic!("wanted when who asked was proved, in ms: {line}"));
    assert!(
        (before..=after).contains(&at),
        "wanted who asked proved between {before} and {after}: {at}"
    );
    assert_eq!(
        line.get("asked"),
        Some(&json!({"by": "person", "surface": "launcher", "at": at})),
        "wanted who asked whole under a key of its own: the person, the surface and when"
    );
    assert_eq!(
        line.get("from"),
        Some(&json!("person")),
        "wanted the steer's own words left as they were said beside it"
    );
    assert_eq!(
        crate::lines::said_holding("surface"),
        [said_proved()],
        "wanted the one line of a surface proved, naming it and the unit"
    );
}

// Any process of the account may say the word. Said by an asker the
// node judges an agent's, it is dropped, the log saying why, and
// the steer is told as one that named no surface: no word of who
// asked on its line, none in its answer.
#[tokio::test]
async fn a_surface_an_agents_steer_says_is_dropped_and_the_steer_told_without_it() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let dir = fs::canonicalize(dir.path()).expect("its whole path");
    let skiff = skiff_listening(&dir, By::Agent(crate::declared::Kind::Fence));
    let own = json!({"text": SAID, "from": "OSPREY"});
    let answer = answered_telling(&skiff, ADDRESS, Some("launcher"), own).await;
    assert_eq!(
        answer,
        told_bare(),
        "wanted the steer told and answered as one that named no surface"
    );
    assert_eq!(
        line_told(&dir).get("asked"),
        None,
        "wanted no word of who asked on the line of a steer whose surface was dropped"
    );
    assert_eq!(
        crate::lines::said_holding("surface"),
        [format!(
            "a steer says the surface launcher asks it, and the word is dropped: its asker is \
             an agent's process; {GOES_ON}"
        )],
        "wanted the one line of a word dropped, saying why"
    );
}

// A surface is named in one word of lowercase letters. Anything
// else is dropped and never said back, since the log would hold
// whatever an asker wrote, and the steer is told without it.
#[tokio::test]
async fn a_steers_surface_named_in_no_plain_word_is_dropped_and_never_said_back() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let dir = fs::canonicalize(dir.path()).expect("its whole path");
    let skiff = skiff_listening(&dir, By::Person);
    let answer = answered_telling(&skiff, ADDRESS, Some("Launcher 2"), persons_words()).await;
    assert_eq!(
        answer,
        told_bare(),
        "wanted the steer told and answered as one that named no surface"
    );
    assert_eq!(
        line_told(&dir).get("asked"),
        None,
        "wanted no word of who asked on the line of a steer whose surface was misnamed"
    );
    assert_eq!(
        crate::lines::said_holding("surface"),
        [format!(
            "a steer names the surface that asks it in no word of lowercase letters, 32 at \
             most, and the word is dropped; {GOES_ON}"
        )],
        "wanted the one line of a word that names no surface, the word itself unsaid"
    );
}

// A wake says nothing and leaves no line in an inbox, so there is
// nothing to lay who asked on: the surface is proved, the log says
// so, the parked session is woken, and the answer names no surface.
#[tokio::test]
async fn a_wake_the_declared_program_asks_is_answered_no_surface() {
    const PARKED: &str = "PARKED";
    const HOLD: &str = "e0r1";
    let dir = tempfile::tempdir().expect("a temporary folder");
    let dir = fs::canonicalize(dir.path()).expect("its whole path");
    let skiff = skiff_listening(&dir, By::Person);
    let (holder, program) = holds_for_real(&skiff.held, HOLD);
    let _let_go = LetGo(vec![holder, program]);
    let wake = skiff.held.join(format!("{HOLD}.wake"));
    let parked = json!({
        "session": "s-parked", "addresses": [PARKED], "state": "parked",
        "at": jiff::Timestamp::now().to_string(), "wake": wake,
    });
    skiff.store.start_here("s-parked", parked, false);
    skiff.read_sessions();
    let waking = json!({"act": "wake", "from": "person"});
    let answer = answered_telling(&skiff, PARKED, Some("launcher"), waking).await;
    assert_eq!(
        answer,
        told_bare(),
        "wanted a wake answered no surface, since it leaves no line to bear one"
    );
    assert!(
        wake.exists(),
        "wanted the parked session woken through its holder's file"
    );
    assert_eq!(
        held_in(&dir.join("steer").join(PARKED)),
        Vec::<Value>::new(),
        "wanted no line left in the inbox by a wake"
    );
    assert_eq!(
        crate::lines::said_holding("surface"),
        [said_proved()],
        "wanted the one line of a surface proved, though no line bears it"
    );
}

// The surface is proved of the asker before anything of the steer
// is judged, so the log says its line of a steer that is then
// refused too: here one told to an address no session goes by.
#[tokio::test]
async fn a_steer_that_is_refused_has_the_line_of_its_surface_said_all_the_same() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let dir = fs::canonicalize(dir.path()).expect("its whole path");
    let skiff = skiff_listening(&dir, By::Person);
    let answer = answered_telling(&skiff, "NOBODY", Some("launcher"), persons_words()).await;
    assert!(
        answer.get("Err").is_some(),
        "wanted a steer to an address no session goes by refused: {answer}"
    );
    assert_eq!(
        crate::lines::said_holding("surface"),
        [said_proved()],
        "wanted the one line of a surface proved, though the steer was refused"
    );
}
