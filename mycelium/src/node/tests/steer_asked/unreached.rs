//! What a steer asked in the daemon interface is answered where the
//! node reads it as one and hands it nowhere, because the machine
//! its session runs on is out of reach: `unreached`, in the words
//! the node's own socket refuses it by. Nothing of it was written
//! anywhere, so whoever asked keeps it and sends it again as it
//! stands. It is so where the session is listed only as out of
//! reach, where no link reaches its machine, and where the link
//! dropped as the steer was put to it.

use super::no_steer::{AFAR, refusing, standing_afar};
use super::*;

/// What each case here steers: the person's answer, as a to-do's
/// daemon hands it on.
fn answer() -> Value {
    json!({"text": SAID, "from": "OSPREY"})
}

/// Skiff under `dir` with a session standing on tern as [`AFAR`].
fn skiff_with_one_afar(dir: &Path) -> Shared<Memory> {
    let skiff = skiff_listening(dir, By::Person);
    standing_afar(&skiff);
    skiff
}

/// The words `skiff` refuses a steer of [`answer`] for [`AFAR`] in
/// at its own socket.
async fn refused_at_its_socket(skiff: &Shared<Memory>) -> String {
    let answered = answered_telling(skiff, AFAR, None, answer()).await;
    let why = answered.get("Err").and_then(Value::as_str);
    why.unwrap_or_else(|| panic!("wanted the steer refused at the node's own socket: {answered}"))
        .to_owned()
}

// No link reaches tern, so the steer leaves skiff by none: it is
// answered by the code of its own, in the words that said so
// before the code.
#[tokio::test]
async fn a_steer_for_a_session_no_link_reaches_is_answered_unreached() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let dir = fs::canonicalize(dir.path()).expect("its whole path");
    let skiff = skiff_with_one_afar(&dir);
    assert_eq!(
        refusing(&skiff, AFAR, &answer()).await,
        json!({"code": "unreached", "message": "no link reaches tern now"}),
        "wanted a steer for a session no link reaches answered as handed nowhere"
    );
    assert_eq!(
        refused_at_its_socket(&skiff).await,
        "no link reaches tern now",
        "wanted the node's own socket to refuse it in the same words"
    );
}

// A link that reads as there and takes no ask dropped between the
// look that found tern and the steer put to it: the steer never
// left skiff, so it is answered the same.
#[tokio::test]
async fn a_steer_whose_link_dropped_as_it_was_put_to_it_is_answered_unreached() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let dir = fs::canonicalize(dir.path()).expect("its whole path");
    let skiff = skiff_with_one_afar(&dir);
    skiff.asks.taking_no_ask_as("tern");
    assert_eq!(
        refusing(&skiff, AFAR, &answer()).await,
        json!({"code": "unreached", "message": "the link to tern has just dropped"}),
        "wanted a steer its link took none of answered as handed nowhere"
    );
}

// The one session going by the address is listed only as out of
// reach, so the node hands the steer to no link, though one stands
// that would take it, and answers by the same code.
#[tokio::test]
async fn a_steer_for_a_session_listed_only_as_out_of_reach_is_answered_unreached() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let dir = fs::canonicalize(dir.path()).expect("its whole path");
    let skiff = skiff_with_one_afar(&dir);
    let since = jiff::Timestamp::now().as_millisecond() - 60_000;
    skiff.store.miss_unreachable("s-afar", "tern", since, None);
    skiff.read_sessions();
    let handed = skiff.asks.steering_as("tern");
    let words = format!("tern is out of reach, so {AFAR} can't be told now");
    assert_eq!(
        refusing(&skiff, AFAR, &answer()).await,
        json!({"code": "unreached", "message": words}),
        "wanted a steer for a session listed only as out of reach answered as handed nowhere"
    );
    assert_eq!(
        refused_at_its_socket(&skiff).await,
        words,
        "wanted the node's own socket to refuse it in the same words"
    );
    assert!(
        handed.lock().expect("the steers handed on").is_empty(),
        "wanted nothing handed to tern's link for a session listed only as out of reach"
    );
}
