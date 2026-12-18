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
//!
//! And what a steer bears of the person having typed it. Words said
//! as typed read in their session as a line of the person's own, so
//! the node lays that word itself, and only where it saw the
//! person's own login say them: said by any other asker, or of
//! anything but the person's bare words, the steer is refused whole
//! and nothing of it is written.
//!
//! And what a steer the node refuses is answered in the daemon
//! interface, by what it says or by what the node can't do
//! (`steer_asked/no_steer.rs`), and what one it hands nowhere, its
//! session's machine out of reach, is answered there
//! (`steer_asked/unreached.rs`). And what a steer asked there bears
//! of the surface its client says asks it (`steer_asked/surfaced.rs`).
//! And what a cleared answer bears and grants as it is told
//! (`steer_asked/cleared.rs`).

use super::sprout_said::surface::{UNIT, grouped, skiff_proving};
use super::*;

mod cleared;
mod no_steer;
mod passed;
mod passed_cleared;
mod surfaced;
mod unreached;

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
pub(super) async fn answered_telling(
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

// The word `command` is a sprout's alone: it says the person's own
// command asked a start. A steer that says it is proved as any
// surface's word is, so said from a terminal's unit it is dropped
// and the steer told without it.
#[tokio::test]
async fn a_steer_that_says_the_command_asks_is_proved_as_any_surface_and_so_dropped() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let dir = fs::canonicalize(dir.path()).expect("its whole path");
    let skiff = skiff_listening(&dir, By::Person);
    let found = "app.slice/app-kitty-2830.scope";
    grouped(
        &dir,
        &format!("/user.slice/user-1000.slice/user@1000.service/{found}"),
    );
    let answer = answered_telling(&skiff, ADDRESS, Some("command"), persons_words()).await;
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
            "a steer says the surface command asks it, and the word is dropped: its asker \
             runs in the unit {found}, not in {UNIT}, which this machine declares as proving \
             its surfaces; {GOES_ON}"
        )],
        "wanted the one line of a word dropped for the unit found"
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

// A session on a machine this one's link reaches has its steer
// written there, by that link's far end, so this node lays no line.
// It hands the steer to its link bearing who asked, under the key
// no steer's own words lay, where it proved a surface: the link
// says the word on, and the far node marks the steer by it. A
// steer that names no surface is handed on bearing nothing.
#[tokio::test]
async fn a_steer_a_link_takes_to_another_machine_is_handed_on_with_the_surface_proved() {
    const AFAR: &str = "AFAR01";
    let dir = tempfile::tempdir().expect("a temporary folder");
    let dir = fs::canonicalize(dir.path()).expect("its whole path");
    let skiff = skiff_listening(&dir, By::Person);
    let afar = listening("s-afar", &[AFAR]);
    (skiff.store)
        .put_presence("s-afar", "tern", &afar)
        .expect("it stands on tern");
    skiff.read_sessions();
    let handed = skiff.asks.steering_as("tern");
    let on_tern = json!({"Ok": {"Steered": {"machine": "tern"}}});
    for (surface, what) in [
        (Some("launcher"), "a steer whose surface the node proved"),
        (None, "a steer that named no surface"),
    ] {
        let answer = answered_telling(&skiff, AFAR, surface, persons_words()).await;
        assert_eq!(answer, on_tern, "wanted {what} answered as tern's end did");
        let steer = handed.lock().expect("the steers handed on").pop();
        let steer = steer.unwrap_or_else(|| panic!("wanted {what} handed to tern's link"));
        assert_eq!(
            (steer.asked_as().0.as_deref(), steer.checked),
            (surface, true),
            "wanted {what} handed on as checked, bearing that surface and no other: {:?}",
            steer.body
        );
    }
    assert_eq!(
        held_in(&dir.join("steer").join(AFAR)),
        Vec::<Value>::new(),
        "wanted no line laid here of a steer its link takes to tern"
    );
}

/// The person's words to [`ADDRESS`], said as a line they typed.
fn typed_words() -> Value {
    json!({"text": SAID, "from": "joel", "typed": true})
}

/// Holds `answer` to a refusal in `why`, whole, short enough to be
/// read on one row, and the inbox [`ADDRESS`] has under `dir` to no
/// line.
fn refused_whole(dir: &Path, answer: &Value, why: &str) {
    assert_eq!(
        answer,
        &json!({"Err": why}),
        "wanted the steer refused in these words"
    );
    assert!(why.len() < 240, "wanted a refusal under 240: {}", why.len());
    assert_eq!(
        held_in(&dir.join("steer").join(ADDRESS)),
        Vec::<Value>::new(),
        "wanted nothing of a refused steer written"
    );
}

// A line the person types to a session from outside its window is
// theirs as one typed in it is. The node saw their own login say
// it, so the line it lays bears the word, as `true`, and the
// answer is that of any steer told here.
#[tokio::test]
async fn a_line_the_persons_own_login_says_typed_bears_the_word_as_the_node_lays_it() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let dir = fs::canonicalize(dir.path()).expect("its whole path");
    let skiff = skiff_listening(&dir, By::Person);
    let answer = answered_telling(&skiff, ADDRESS, None, typed_words()).await;
    assert_eq!(answer, told_bare(), "wanted a typed line told here");
    let line = line_told(&dir);
    assert_eq!(
        line.get("typed"),
        Some(&json!(true)),
        "wanted the word laid on the line of a steer the person's login said typed: {line}"
    );
    assert_eq!(
        line.get("from"),
        Some(&json!("joel")),
        "wanted the steer's own words left as they were said beside it"
    );
}

// A typed line claims the person, so a `no_turn` a program put
// beside it changes nothing: the node drops the field, lays the
// word and who asked as it does of any typed line, and its log
// counts the field under the surface it proved.
#[tokio::test]
async fn a_typed_line_saying_no_turn_is_told_typed_without_it_and_the_log_names_its_surface() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let dir = fs::canonicalize(dir.path()).expect("its whole path");
    let skiff = skiff_listening(&dir, By::Person);
    let mut said = typed_words();
    said["no_turn"] = json!(true);
    let answer = answered_telling(&skiff, ADDRESS, Some("launcher"), said).await;
    assert_eq!(
        answer,
        json!({"Ok": {"Steered": {"machine": "skiff", "surface": "launcher"}}}),
        "wanted the typed line told, its surface proved"
    );
    let line = line_told(&dir);
    assert_eq!(
        (
            line.get("no_turn"),
            line.get("typed"),
            &line["asked"]["surface"]
        ),
        (None, Some(&json!(true)), &json!("launcher")),
        "wanted the line typed, asked by the launcher and saying nothing of no turn: {line}"
    );
    let dropped = format!(
        "`no_turn` dropped from words that claim the person: a steer to {ADDRESS}, asked by \
         launcher, keeps its turn and its waking"
    );
    assert_eq!(
        crate::lines::said_holding("`no_turn` dropped"),
        [dropped],
        "wanted the log to count the field once, naming the surface that asked"
    );
}

// The word carries the person's say into a session, so one the
// node didn't see their own login say is never told with the word
// dropped, as a surface's is: it is refused whole, in words that
// end on a way. The same words without it are told, so what was
// refused is the word and not the asker.
#[tokio::test]
async fn a_line_said_typed_by_an_asker_not_seen_as_the_persons_login_is_refused_whole() {
    /// A process the kernel's stand-in holds no folder of.
    const UNREAD: i32 = 7_654;
    let dir = tempfile::tempdir().expect("a temporary folder");
    let dir = fs::canonicalize(dir.path()).expect("its whole path");
    let mut skiff = skiff_listening(&dir, By::Person);
    skiff.client = Some(UNREAD);
    let answer = answered_telling(&skiff, ADDRESS, None, typed_words()).await;
    let unseen = "this line says the person typed it, and this node didn't see the person's own \
                  login say it, so it isn't told as theirs: say it without `typed`, and it is \
                  told as words from outside";
    refused_whole(&dir, &answer, unseen);
    let answer = answered_telling(&skiff, ADDRESS, None, persons_words()).await;
    assert_eq!(
        answer,
        told_bare(),
        "wanted the same words told once they say nothing of being typed"
    );
    assert_eq!(
        line_told(&dir).get("typed"),
        None,
        "wanted no such word on the line of a steer that said none"
    );
}

// Only the person's bare words are typed: an act is pressed, and
// words that name another writer are that writer's. And the word is
// said one way, as `true`. Anything else that says it is refused
// whole, whoever asks.
#[tokio::test]
async fn typed_said_of_anything_but_the_persons_bare_words_is_refused_whole() {
    let only = "only words of the person's own are said as typed, and this steer does an act or \
                names another writer: say it without `typed`";
    let one_way = "a line the person typed says `\"typed\": true`, and nothing else is said of \
                   it: say that, or leave `typed` out";
    let anothers = json!({"text": SAID, "from": "OSPREY", "typed": true});
    let an_act = json!({"act": "pause", "from": "person", "typed": true});
    let a_word = json!({"text": SAID, "from": "person", "typed": "yes"});
    let untyped = json!({"text": SAID, "from": "person", "typed": false});
    let said = [
        (anothers, only),
        (an_act, only),
        (a_word, one_way),
        (untyped, one_way),
    ];
    for (said, why) in said {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let dir = fs::canonicalize(dir.path()).expect("its whole path");
        let skiff = skiff_listening(&dir, By::Person);
        let answer = answered_telling(&skiff, ADDRESS, None, said).await;
        refused_whole(&dir, &answer, why);
    }
}
