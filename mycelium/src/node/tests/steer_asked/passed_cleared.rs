//! What a clearing of a stub's row is answered. The person clears
//! an ask held in an open panel with an answer that says `cleared`
//! in place of a choice, which ends the ask with no yes and no no.
//! For a session this node holds only as a stub, a clearing goes
//! where a pick of that row goes and on the same terms: handed to
//! the node that told the stub, for the machine the stub names,
//! only where this node saw the person's own login make it and can
//! prove a surface at all, bearing the surface it proved. Each
//! refusal says a clearing by its own word, never as a pick.

use super::no_steer::refusing;
use super::passed::{ON_HERON, WANT, handed_to, skiff_told_of_heron};
use super::surfaced::{answered_in_the_interface, steer_by};
use super::*;

/// The person's clearing of heron's ask as it was shown the third
/// time, as a desk says it.
fn clearing() -> Value {
    json!({"act": "answer", "want": WANT, "raised": 3, "cleared": true, "from": "person"})
}

// His Clear, pressed on the laptop for a cloud session the laptop
// lists by home's stub, was refused here as no pick of a shown
// choice, so the ask stood until he reached that session's window.
// The node now hands a clearing to the node that told the stub as
// it hands a pick: for the machine the stub names, as one it saw
// the person make, bearing the surface it proved, and still no
// pick of anything.
#[tokio::test]
async fn a_clearing_of_a_stubs_row_goes_to_the_node_that_told_it_bearing_its_surface() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let dir = fs::canonicalize(dir.path()).expect("its whole path");
    let skiff = skiff_told_of_heron(&dir, By::Person);
    let handed = skiff.asks.steering_for("kestrel", "heron");
    let by_the_desk = steer_by(ON_HERON, &clearing(), &json!("launcher"));
    let answer = answered_in_the_interface(&skiff, &by_the_desk).await;
    assert_eq!(
        answer["steered"],
        json!({"machine": "heron"}),
        "wanted the desk's clearing answered as told on heron: {answer}"
    );
    let handed = handed_to(&handed);
    let [steer] = handed.as_slice() else {
        panic!("wanted kestrel's link handed the one clearing: {handed:?}");
    };
    assert_eq!(
        (steer.passes_to(), steer.checked, steer.address.as_str()),
        (Some("heron"), true, ON_HERON),
        "wanted it handed for heron, as one skiff saw the person make"
    );
    assert_eq!(
        steer.asked_as(),
        (Some("launcher".to_owned()), false),
        "wanted it to bear the surface skiff proved, and nothing typed"
    );
    assert_eq!(
        (
            &steer.body["want"],
            &steer.body["raised"],
            &steer.body["cleared"],
            steer.body.get("value"),
        ),
        (&json!(WANT), &json!(3), &json!(true), None),
        "wanted the clearing as the person made it, giving no choice: {:?}",
        steer.body
    );
    assert!(
        !steer.picks() && steer.talk().is_some(),
        "wanted no pick, going with a talk as the person's answers do: {:?}",
        steer.body
    );
}

// The node that passes a clearing on takes it only by a surface
// this node proved, as it takes a pick. Where this node can prove
// none at all, a clearing made here can't cross: it is refused
// here, in a clearing's own words, and handed to no link.
#[tokio::test]
async fn a_clearing_made_where_the_node_can_prove_no_surface_is_refused_here_as_a_clearing() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let dir = fs::canonicalize(dir.path()).expect("its whole path");
    let mut skiff = skiff_told_of_heron(&dir, By::Person);
    let handed = skiff.asks.steering_for("kestrel", "heron");
    skiff.declared = dir.join("declares-nothing.json");
    let refused = json!({"code": "refused", "message":
        "skiff's node can prove no surface of the person's, so it passes no clearing on to \
         HERON1 on heron: open that session's window and answer in it"});
    assert_eq!(
        refusing(&skiff, ON_HERON, &clearing()).await,
        refused,
        "wanted a clearing refused here, saying where the person answers"
    );
    let line = refused["message"].as_str().unwrap_or_default();
    let worker = "w".repeat(34);
    let at_workers = line.replace("skiff", &worker).replace("heron", &worker);
    assert!(
        at_workers.len() < 240 && line.starts_with("skiff") && line.contains(": open "),
        "wanted one line under 240 characters at a worker machine's names, that names its \
         machine first and ends on a way: {}",
        at_workers.len()
    );
    assert_eq!(
        handed_to(&handed),
        Vec::<Steer>::new(),
        "wanted nothing handed to kestrel's link of a clearing that can't cross"
    );
}

// A clearing ends the person's ask, so the node passes on only one
// it saw their own login make. One a process it can tell nothing
// of asks is refused in a clearing's words, the log saying which
// process asked.
#[tokio::test]
async fn a_clearing_nobody_was_seen_to_make_is_passed_on_to_nobody_and_the_log_says_who_asked() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let dir = fs::canonicalize(dir.path()).expect("its whole path");
    let mut skiff = skiff_told_of_heron(&dir, By::Person);
    let handed = skiff.asks.steering_for("kestrel", "heron");
    // A process the stand-in kernel tells nothing of.
    skiff.client = Some(7_000_001);
    assert_eq!(
        refusing(&skiff, ON_HERON, &clearing()).await,
        json!({"code": "refused", "message":
            "this machine's node didn't see the person's own login make this clearing for \
             HERON1, so it is passed on to nobody: make it again here, or on heron"}),
        "wanted a clearing nobody was seen to make refused"
    );
    assert_eq!(
        handed_to(&handed),
        Vec::<Steer>::new(),
        "wanted nothing handed to kestrel's link of it"
    );
    let said = crate::lines::said_holding("passed on to nobody");
    assert!(
        matches!(said.as_slice(), [line] if line.starts_with("a clearing for HERON1 on heron")
            && line.contains("process 7000001")),
        "wanted one line of the log naming the clearing and the process: {said:?}"
    );
}

// A clearing that can go nowhere now was written nowhere, so the
// desk keeps it and makes it again as it stands, as it keeps a
// pick: answered `unreached` where no link reaches the node that
// told the stub, and where that node says the session's machine is
// out of its own reach. What that node refuses of it is answered
// `refused` in that node's words.
#[tokio::test]
async fn a_clearing_that_can_go_nowhere_now_is_answered_unreached_and_a_refusal_refused() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let dir = fs::canonicalize(dir.path()).expect("its whole path");
    let skiff = skiff_told_of_heron(&dir, By::Person);
    assert_eq!(
        refusing(&skiff, ON_HERON, &clearing()).await,
        json!({"code": "unreached", "message": "no link reaches kestrel now"}),
        "wanted a clearing whose teller no link reaches answered as handed nowhere"
    );
    let takes_none = "HERON1's ask takes no clearing from another machine, so kestrel passes \
                      none on: answer it on its row, or on heron";
    let answers = [
        (
            "passed nowhere: heron is out of reach, so HERON1 can't be told now",
            "unreached",
            "heron is out of reach, so HERON1 can't be told now",
        ),
        (takes_none, "refused", takes_none),
    ];
    for (refusal, code, message) in answers {
        let _link = skiff.asks.refusing_starts_as("kestrel", refusal);
        assert_eq!(
            refusing(&skiff, ON_HERON, &clearing()).await,
            json!({"code": code, "message": message}),
            "wanted a clearing kestrel answers {refusal:?} answered {code}"
        );
    }
}

// The node that told the stub may be from before a clearing was
// passed on. Its link's end then turns the clearing back as no
// pick, in the words it had, before its node is asked and with
// nothing written there, and one from before any steer was passed
// on takes none of it. This node makes nothing of either: the
// first is answered `refused` in that node's words as they came,
// the second `unreached`, for the desk to keep, and no steer of
// the clearing is written into an inbox of this machine, so it is
// half told nowhere.
#[tokio::test]
async fn a_clearing_an_older_node_turns_back_is_answered_in_that_nodes_words_and_written_nowhere() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let dir = fs::canonicalize(dir.path()).expect("its whole path");
    let skiff = skiff_told_of_heron(&dir, By::Person);
    let as_no_pick = "kestrel passes on only a pick, a choice an ask or a look shows, and this \
                      steer for HERON1 on heron is none: say it on that machine";
    let too_old = "kestrel's mycelium is too old to pass a steer on";
    for (refusal, code) in [(as_no_pick, "refused"), (too_old, "unreached")] {
        let _link = skiff.asks.refusing_starts_as("kestrel", refusal);
        assert_eq!(
            refusing(&skiff, ON_HERON, &clearing()).await,
            json!({"code": code, "message": refusal}),
            "wanted a clearing an older kestrel answers {refusal:?} answered {code}, in its words"
        );
    }
    let inboxes = fs::read_dir(&skiff.steers);
    let written: Vec<PathBuf> = (inboxes.into_iter().flatten().flatten())
        .flat_map(|inbox| fs::read_dir(inbox.path()).into_iter().flatten().flatten())
        .map(|file| file.path())
        .filter(|file| file.is_file())
        .collect();
    assert_eq!(
        written,
        Vec::<PathBuf>::new(),
        "wanted no steer in an inbox on skiff of a clearing an older node turned back"
    );
}
