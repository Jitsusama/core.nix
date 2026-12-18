//! A steer's mark at the node's own socket: laid as the node writes
//! the steer into its inbox, where it saw the person's own login ask
//! it, bearing the surface it proved and whether the line was said
//! typed; told once, to the pi the node proves owns a session here
//! that goes by the steer's address, and to no other asker.

use super::super::sprout_said::surface::skiff_proving;
use super::*;

/// The address the one session on skiff goes by.
const ADDRESS: &str = "HERE01";

/// The pi that owns that session.
pub(super) const PI: i32 = P7003;

/// Skiff under `dir`, answering the program its machine declares as
/// proving its surfaces, which the person's login runs, with one
/// session listening there as [`ADDRESS`] that the pi [`PI`] is
/// proved to own, and its steers' inboxes kept under `dir`.
pub(super) fn skiff_listening(dir: &Path) -> Shared<Memory> {
    let mut skiff = skiff_proving(dir, By::Person);
    let socket = dir.join("node.sock");
    let mut presence = listening("s-here", &[ADDRESS]);
    presence["owner"] = json!({"pid": PI, "startTicks": started_at(PI)});
    skiff.store.start_here("s-here", presence, true);
    skiff.read_sessions();
    pi_runs(&socket, PI, UNFENCED);
    holds_log(&socket, PI, "s-here");
    skiff.logs = socket.with_file_name("sessions");
    skiff.hosts = socket.with_file_name("hosts");
    skiff.steers = dir.join("steer");
    skiff
}

/// What `skiff` answers a steer of `words` told to [`ADDRESS`], the
/// ask saying the surface launcher asks it.
pub(super) async fn told(skiff: &Shared<Memory>, words: Value) -> Value {
    let steer = json!({"address": ADDRESS, "steer": words, "surface": "launcher"});
    said(skiff, &json!({"Steer": steer})).await
}

/// The one file in the inbox [`ADDRESS`] has under `dir`, by its
/// name and the sum of its bytes, as a session that takes it says
/// them.
pub(super) fn delivered(dir: &Path) -> (String, String) {
    let inbox = dir.join("steer").join(ADDRESS);
    let mut files: Vec<PathBuf> = fs::read_dir(&inbox)
        .into_iter()
        .flatten()
        .flatten()
        .map(|entry| entry.path())
        .filter(|path| path.extension().is_some_and(|it| it == "json"))
        .collect();
    let (Some(file), None) = (files.pop(), files.pop()) else {
        panic!("wanted one steer in its inbox: {inbox:?}");
    };
    let name = file.file_name().and_then(|name| name.to_str());
    let bytes = fs::read(&file).expect("the steer's file is read");
    (name.expect("its name is text").to_owned(), sum_of(&bytes))
}

/// The ask of the steer written as `name`, its bytes of the sum
/// `sha`, sent to [`ADDRESS`] in its own letters.
pub(super) fn was_steered(name: &str, sha: &str) -> Value {
    json!({"WasSteered": {"address": "here01", "name": name, "sha": sha}})
}

// A steer's file says who asked it, and any process of the account
// writes one into an inbox. So the node marks the steers it wrote
// itself for an asker it saw was the person's own login, and a
// session that takes one asks whether this is such a steer: by the
// file's name and the sum of its bytes, which no copy under another
// name and no other words share. It is told once, so the file
// copied back is vouched no second time; a miss and a refusal drop
// nothing; and only the session it was sent to is told.
#[tokio::test]
async fn a_steer_the_persons_login_asks_is_marked_and_its_mark_told_once_to_its_session() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let dir = fs::canonicalize(dir.path()).expect("its whole path");
    let skiff = skiff_listening(&dir);
    let before = now_ms();
    let words = json!({"text": "carry on", "from": "joel", "typed": true});
    assert_eq!(
        told(&skiff, words).await,
        json!({"Ok": {"Steered": {"machine": "skiff", "surface": "launcher"}}}),
        "wanted the steer told, its surface proved"
    );
    let after = now_ms();
    let (name, sha) = delivered(&dir);
    // The process that asked the steer owns no session here.
    let asker = skiff.client.expect("the kit names its asker");
    let not_its_pi = words::naming(words::NOT_GOING_BY, asker, ADDRESS);
    let answer = said(&skiff, &was_steered(&name, &sha)).await;
    refused_as(&answer, &not_its_pi, "a process that owns no session there");
    let pi = asked_by(&skiff, PI, Some(started_at(PI)));
    assert_eq!(
        said(&pi, &was_steered(&name, &sum_of(b"other words"))).await,
        none_of("WasSteered"),
        "wanted none of other bytes under its name"
    );
    assert_eq!(
        said(&pi, &was_steered("0-other.json", &sha)).await,
        none_of("WasSteered"),
        "wanted none of its bytes under another name"
    );
    let answer = said(&pi, &was_steered(&name, &sha)).await;
    let at = answer.pointer("/Ok/WasSteered/at").and_then(Value::as_i64);
    let at = at.unwrap_or_else(|| panic!("wanted the steer's mark, saying when: {answer}"));
    assert!(
        (before..=after).contains(&at),
        "wanted it marked between {before} and {after}, on the node's clock: {at}"
    );
    assert_eq!(
        answer,
        json!({"Ok": {"WasSteered": {"surface": "launcher", "at": at, "typed": true}}}),
        "wanted the mark whole, after a refusal and a miss that dropped nothing"
    );
    assert_eq!(
        said(&pi, &was_steered(&name, &sha)).await,
        none_of("WasSteered"),
        "wanted the mark told once"
    );
}

// A steer the node writes for any other asker is told as words from
// outside, and bears no mark: here one the kernel's stand-in tells
// nothing of, which the node can't see as the person's login.
#[tokio::test]
async fn a_steer_the_node_did_not_see_the_persons_login_ask_bears_no_mark() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let dir = fs::canonicalize(dir.path()).expect("its whole path");
    let skiff = skiff_listening(&dir);
    let unread = asked_by(&skiff, crate::stand_in::pid(7654), None);
    let answer = told(&unread, json!({"text": "carry on", "from": "person"})).await;
    assert_eq!(
        answer,
        json!({"Ok": {"Steered": {"machine": "skiff"}}}),
        "wanted the steer told as one that named no surface"
    );
    let (name, sha) = delivered(&dir);
    let pi = asked_by(&skiff, PI, Some(started_at(PI)));
    assert_eq!(
        said(&pi, &was_steered(&name, &sha)).await,
        none_of("WasSteered"),
        "wanted no mark of a steer no login of the person's was seen to ask"
    );
}

// A pi asks of the steers sent to its own session, so one the
// kernel names no process for is told nothing, in words that end
// on a way.
#[tokio::test]
async fn a_steers_mark_is_told_to_no_asker_the_kernel_names_no_process_for() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let dir = fs::canonicalize(dir.path()).expect("its whole path");
    let mut skiff = skiff_listening(&dir);
    (skiff.client, skiff.client_started) = (None, None);
    let sha = sum_of(b"carry on");
    let answer = said(&skiff, &was_steered("1-a.json", &sha)).await;
    refused_as(&answer, words::UNNAMED_ASKS, "an asker unnamed");
}
