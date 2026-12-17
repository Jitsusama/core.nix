//! What a node tells its own starter of a sprout asked at its own
//! socket, by what the asking session's presence says of who chose
//! that session's realm. Held to Linux, as every case of a start at
//! the node's own socket: off it no such sprout starts.

use super::typed::at_its_own_socket_given;
use super::*;

/// The word a sprout's command sets where a sprout chose its
/// session's realm.
const CHOSEN: &str = "PI_REALM_CHOSEN_BY=sprout";

/// A model as pi names one.
const MODEL: &str = "anthropic/claude-fable-5-2";

/// Has the presence of `01b2` in `store` say `word` of who chose its
/// realm, all else of it as it was.
fn says_chosen_by(store: &Memory, word: &Value) {
    let reading = store.reading();
    let its = reading.presences.iter().find(|one| one.session == "01b2");
    let mut said = Value::clone(&its.expect("wanted 01b2 present").body);
    said["realmChosenBy"] = word.clone();
    store.start_here("01b2", said, true);
}

/// Each word a node's starter is given, in order, for a sprout a
/// process proved `01b2`'s asks at the node's own socket, saying
/// `more` beside its words, where that session's presence says
/// `word` of who chose its realm, or nothing of it with none. The
/// words are read once they end as the sprout's command does: on the
/// model `more` names, or on pi. The node is stopped once they are
/// read.
async fn told_of(word: Option<&Value>, more: &Value) -> Vec<String> {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("mycelium").join("work.sock");
    let store = Memory::default();
    let (mut node_given, given) = sprouting(dir.path(), &socket, None);
    let logs = dir.path().join("logs");
    node_given.logs.clone_from(&logs);
    let (stop, node) = at_its_own_socket_given(dir.path(), &socket, &store, node_given).await;
    asker::proved_as_its_pis(dir.path(), &socket, &store, &logs).await;
    if let Some(word) = word {
        says_chosen_by(&store, word);
    }
    let mut sprout = json!({"words": ["review", "harbour#12"], "on": "skiff",
                            "folder": dir.path().join("harbour")});
    let last = more["model"].as_str().unwrap_or("pi").to_owned();
    for (key, value) in more.as_object().expect("wanted its fields as a map") {
        sprout[key] = value.clone();
    }
    let whole = move || {
        let told = fs::read_to_string(&given).unwrap_or_default();
        let ended = told.ends_with(&format!("\n{last}\n"));
        ended.then(|| told.lines().map(str::to_owned).collect::<Vec<_>>())
    };
    let asked = json!({"Sprout": sprout});
    let told = asked_until(&socket, asked, "its starter was told a command", whole).await;
    stop.send(())
        .expect("wanted the node running still, to be stopped");
    node.await.expect("the node's task").expect("the node ends");
    told
}

/// The words of `told` up to pi, the last a sprout's command says
/// before any model, and those after it.
fn at_pi(told: &[String]) -> (&[String], &[String]) {
    let pi = told.iter().rposition(|word| word == "pi");
    let pi = pi.unwrap_or_else(|| panic!("wanted pi among the words told: {told:?}"));
    told.split_at(pi)
}

// A session begun with no realm named presents to its machine's
// first realm, and says nothing of who chose it. A sprout it asks
// begins in that realm by default too, so its command says no
// starter chose it: the session it starts may still be carried to
// the realm its quest belongs to.
#[tokio::test]
async fn a_sprout_of_a_session_that_says_nothing_chose_its_realm_is_told_no_word() {
    let told = told_of(None, &json!({})).await;

    assert!(
        !told
            .iter()
            .any(|word| word.starts_with("PI_REALM_CHOSEN_BY")),
        "wanted no word of who chose its realm: {told:?}"
    );
    let (_, after) = at_pi(&told);
    assert_eq!(after, ["pi"], "wanted pi last, no model named: {told:?}");
}

// What a presence says is a session's own writing, and a model
// writes its commands, so only a word in the shape a starter's kind
// has counts: a small letter, then small letters, digits and dashes,
// thirty-two in all at most. Any other reads as nothing said.
#[tokio::test]
async fn a_sprout_of_a_session_whose_word_is_out_of_shape_is_told_no_word() {
    let long = "a".repeat(33);
    for word in [
        json!("Launcher"),
        json!(["launcher"]),
        json!(""),
        json!("-launcher"),
        json!("4launcher"),
        json!("launcher one"),
        json!(long),
        json!(true),
    ] {
        let told = told_of(Some(&word), &json!({})).await;

        assert!(
            !told
                .iter()
                .any(|said| said.starts_with("PI_REALM_CHOSEN_BY")),
            "wanted no word of who chose its realm where its asker says {word}: {told:?}"
        );
    }
}

// A session the launcher started in a realm the person chose says
// so, and a lane that session sprouts takes its realm. With nothing
// said of it, a node reads the lane's own session as begun in a
// realm by default and judges it free to be carried to another. So
// the lane's command sets the one word a sprout has for it, last
// before pi, and its session says a sprout chose its realm. A
// session a sprout started says that word itself, so a lane it
// sprouts says it in turn.
#[tokio::test]
async fn a_sprout_of_a_session_a_starter_chose_a_realm_for_says_a_sprout_chose_its_own() {
    for word in ["launcher", "sprout", "desk-2"] {
        let told = told_of(Some(&json!(word)), &json!({})).await;

        let (before, after) = at_pi(&told);
        assert_eq!(
            before.last().map(String::as_str),
            Some(CHOSEN),
            "wanted the word last before pi where its asker says {word}: {told:?}"
        );
        assert_eq!(
            told.iter().filter(|said| *said == CHOSEN).count(),
            1,
            "wanted the word said once: {told:?}"
        );
        assert_eq!(after, ["pi"], "wanted pi last, no model named: {told:?}");
    }
}

// The word that leaves a session no screen of pi's stands before the
// one that says a sprout chose its realm, the order a node reads a
// sprout's own command by.
#[tokio::test]
async fn a_sprout_with_no_screen_says_a_sprout_chose_its_realm_after_that_and_before_pi() {
    let told = told_of(Some(&json!("launcher")), &json!({"screen": "none"})).await;

    let (before, after) = at_pi(&told);
    let [.., screen, chosen] = before else {
        panic!("wanted two words set before pi: {told:?}");
    };
    assert_eq!(
        [screen.as_str(), chosen.as_str()],
        ["PI_SCREEN=none", CHOSEN],
        "wanted no screen, then the word, then pi: {told:?}"
    );
    assert_eq!(after, ["pi"], "wanted pi last, no model named: {told:?}");
}

// A model a sprout names ends its command, after pi, so the word
// stands before pi and the model stays last.
#[tokio::test]
async fn a_sprout_on_a_named_model_says_a_sprout_chose_its_realm_before_pi() {
    let told = told_of(Some(&json!("launcher")), &json!({"model": MODEL})).await;

    let (before, after) = at_pi(&told);
    assert_eq!(
        before.last().map(String::as_str),
        Some(CHOSEN),
        "wanted the word last before pi: {told:?}"
    );
    assert_eq!(
        after,
        ["pi", "--model", MODEL],
        "wanted the model its last two words: {told:?}"
    );
}
