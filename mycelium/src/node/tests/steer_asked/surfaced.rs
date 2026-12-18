//! What a steer asked in the daemon interface bears of the surface
//! that asks it. The node's own socket answers a refusal in words
//! alone, so a desk that must tell a steer nobody takes from one
//! handed nowhere and from one refused asks in the interface, where
//! each has a code; and a desk says which of the person's surfaces
//! asks. So the interface's `steer` reads that word too, the node
//! proves it as it does at its own socket, and the answer names the
//! surface the node laid.

use super::super::sprout_said::surface::the_portals::{PROVED, a_shell_asks, portal_asks};
use super::*;

/// What `skiff` answers `ask` in the daemon interface, an ask said
/// with the id 1: the answer whole.
pub(super) async fn answered_in_the_interface(skiff: &Shared<Memory>, ask: &Value) -> Value {
    let (near, far) = tokio::io::duplex(1 << 16);
    let (reading, writing) = tokio::io::split(far);
    let hello = daemon::read(r#"{"id":0,"ask":"hello"}"#).expect("a hello");
    let lines = BufReader::new(reading).lines();
    tokio::spawn(daemon::speak(
        Arc::new(skiff.clone()),
        hello,
        lines,
        writing,
    ));
    let (answers, mut asks) = tokio::io::split(near);
    asks.write_all(format!("{ask}\n").as_bytes())
        .await
        .expect("the node hears the ask");
    let mut answers = BufReader::new(answers).lines();
    loop {
        let line = tokio::time::timeout(PATIENCE, answers.next_line())
            .await
            .expect("an ask is answered within the case's patience")
            .expect("a readable line")
            .expect("an answer before the hang-up");
        let answer: Value = serde_json::from_str(&line).expect("an answer is a line of JSON");
        if answer["id"] == json!(1) {
            return answer;
        }
    }
}

/// The interface's ask to tell `steer` to `address`, saying
/// `surface` under the word a steer names its surface by.
pub(super) fn steer_by(address: &str, steer: &Value, surface: &Value) -> Value {
    json!({"id": 1, "ask": "steer", "address": address, "steer": steer, "surface": surface})
}

// A desk said its surface at the node's own socket, where a steer
// handed nowhere and one refused read alike, or asked in the
// interface, where each has its code and no surface was read. So
// the interface's steer reads the word: the node proves it of the
// client as it does at its own socket, lays who asked on the line
// and names the surface in its answer. One that names none is
// answered none, as before.
#[tokio::test]
async fn a_steer_asked_in_the_interface_by_the_declared_program_is_answered_its_surface() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let dir = fs::canonicalize(dir.path()).expect("its whole path");
    let skiff = skiff_listening(&dir, By::Person);
    let ask = steer_by(ADDRESS, &persons_words(), &json!("launcher"));
    let answer = answered_in_the_interface(&skiff, &ask).await;
    assert_eq!(
        answer["steered"],
        json!({"machine": "skiff", "surface": "launcher"}),
        "wanted the answer to name the surface the node proved: {answer}"
    );
    assert_eq!(
        line_told(&dir).pointer("/asked/surface"),
        Some(&json!("launcher")),
        "wanted who asked laid on the steer's line"
    );
    assert_eq!(
        crate::lines::said_holding("a steer is asked by the surface"),
        [said_proved()],
        "wanted the log to say the proof in one line"
    );
    let bare = json!({"id": 1, "ask": "steer", "address": ADDRESS, "steer": persons_words()});
    for unnamed in [bare, steer_by(ADDRESS, &persons_words(), &Value::Null)] {
        let answer = answered_in_the_interface(&skiff, &unnamed).await;
        assert_eq!(
            answer["steered"],
            json!({"machine": "skiff"}),
            "wanted a steer that names no surface answered none: {answer}"
        );
    }
}

// The word is a client's, and proves nothing by being said: where
// the machine declares no program as proving its surfaces, the node
// drops it, its log saying why, and the steer is told and answered
// as one that named no surface.
#[tokio::test]
async fn a_surface_the_node_cant_prove_is_dropped_of_a_steer_asked_in_the_interface() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let dir = fs::canonicalize(dir.path()).expect("its whole path");
    let mut skiff = skiff_listening(&dir, By::Person);
    skiff.declared = dir.join("declares-nothing.json");
    let ask = steer_by(ADDRESS, &persons_words(), &json!("launcher"));
    let answer = answered_in_the_interface(&skiff, &ask).await;
    assert_eq!(
        answer["steered"],
        json!({"machine": "skiff"}),
        "wanted the steer told, its answer naming no surface: {answer}"
    );
    assert_eq!(
        line_told(&dir).get("asked"),
        None,
        "wanted no word of who asked on its line"
    );
    let said = crate::lines::said_holding("the word is dropped");
    assert!(
        matches!(said.as_slice(), [line] if line.contains("the surface launcher")
            && line.contains("declares nothing as proving its surfaces")
            && line.ends_with(GOES_ON)),
        "wanted one line of the log saying the word was dropped and why: {said:?}"
    );
}

// A surface is one word of lowercase letters. A steer that says
// it as anything else is no ask of the interface, and nothing of
// it is told: its client reads that it said the word wrongly,
// where a word left off unread would only show as a pick turned
// back later.
#[tokio::test]
async fn a_steer_that_says_its_surface_as_no_word_is_no_ask_and_is_told_to_nobody() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let dir = fs::canonicalize(dir.path()).expect("its whole path");
    let skiff = skiff_listening(&dir, By::Person);
    let no_words = [
        json!(7),
        json!(["launcher"]),
        json!({"by": "launcher"}),
        json!("Launcher"),
        json!(""),
        json!("a".repeat(33)),
    ];
    for no_word in no_words {
        let ask = steer_by(ADDRESS, &persons_words(), &no_word);
        let answer = answered_in_the_interface(&skiff, &ask).await;
        assert_eq!(
            answer["error"],
            json!({"code": "not-an-ask", "message":
                "not an ask: a steer's `surface` is one word of 1 to 32 lowercase letters, \
                 and this is none"}),
            "wanted a surface said as {no_word} refused as no ask: {answer}"
        );
    }
    assert_eq!(
        held_in(&dir.join("steer").join(ADDRESS)),
        Vec::<Value>::new(),
        "wanted nothing told of a steer that is no ask"
    );
}

// A portal's pick is a steer it asks of the node itself, in the
// interface, from a terminal the person opened: it runs in no unit
// a machine declares. The node takes its word that the portal asks
// of the program the machine declares as saying where the person's
// keys go, lays who asked on the line and names the surface in its
// answer. Another program in that terminal says the word for
// nothing: its steer is told and answered as one that named none.
#[tokio::test]
async fn a_steer_the_portal_asks_in_the_interface_is_answered_the_surface_portal() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let dir = fs::canonicalize(dir.path()).expect("its whole path");
    let skiff = skiff_listening(&dir, By::Person);
    portal_asks(&dir);
    let ask = steer_by(ADDRESS, &persons_words(), &json!("portal"));
    let answer = answered_in_the_interface(&skiff, &ask).await;
    assert_eq!(
        answer["steered"],
        json!({"machine": "skiff", "surface": "portal"}),
        "wanted the answer to name the portal as the surface proved: {answer}"
    );
    assert_eq!(
        line_told(&dir).pointer("/asked/surface"),
        Some(&json!("portal")),
        "wanted who asked laid on the steer's line"
    );
    assert_eq!(
        crate::lines::said_holding("a steer is asked by the surface"),
        [format!("a steer {PROVED}")],
        "wanted the log to say the proof in one line"
    );
    a_shell_asks(&dir);
    let answer = answered_in_the_interface(&skiff, &ask).await;
    assert_eq!(
        answer["steered"],
        json!({"machine": "skiff"}),
        "wanted another program's steer answered no surface: {answer}"
    );
}

// A portal's steer for a session on another machine crosses as the
// launcher's does: this node, which proved the portal, hands it to
// its link bearing the surface under the key no steer's own words
// lay, and the far node marks it by that word and proves nothing
// anew. Another program's is handed on bearing none.
#[tokio::test]
async fn a_steer_the_portal_asks_is_handed_to_a_link_bearing_the_surface_this_node_proved() {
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
    portal_asks(&dir);
    for (surface, what) in [
        (Some("portal"), "the portal's steer"),
        (None, "another program's steer"),
    ] {
        assert_eq!(
            answered_telling(&skiff, AFAR, Some("portal"), persons_words()).await,
            json!({"Ok": {"Steered": {"machine": "tern"}}}),
            "wanted {what} answered as tern's end did"
        );
        let steer = handed.lock().expect("the steers handed on").pop();
        let steer = steer.unwrap_or_else(|| panic!("wanted {what} handed to tern's link"));
        assert_eq!(
            (steer.asked_as().0.as_deref(), steer.checked),
            (surface, true),
            "wanted {what} handed on as checked, bearing that surface and no other: {:?}",
            steer.body
        );
        a_shell_asks(&dir);
    }
}
