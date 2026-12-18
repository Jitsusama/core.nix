//! What a pick of a stub's row is answered. A session of a machine
//! this node links through another's node alone is held here as a
//! stub, and listed as a row where it asks its person. No inbox
//! here is its session's and no link of this node's reaches its
//! machine, so a pick the person makes of that row goes to the node
//! that told the stub, to pass on to the machine the stub names.
//! Only a pick goes, and only one this node saw the person's own
//! login make; what they type stays here, refused in words. One
//! that can go nowhere now is answered `unreached`, so the desk it
//! was made on keeps it and makes it again as it stands. The node
//! that passes it on takes it only by a surface this node proved,
//! so a pick bears that surface, and where this node can prove
//! none at all a pick is refused here and handed to nobody.

use super::no_steer::refusing;
use super::surfaced::{answered_in_the_interface, steer_by};
use super::*;

/// The address heron's session goes by, as kestrel's stub says.
pub(super) const ON_HERON: &str = "HERON1";

/// The want heron's session asks its person by.
pub(super) const WANT: &str = "question@2026-12-17T09:30:00.000Z";

/// What kestrel's node, which lends heron, tells skiff of heron's
/// session: a stub that asks its person to pick one of two.
fn stub() -> Value {
    json!({
        "session": "h-1", "addresses": [ON_HERON], "groups": [],
        "relayedFrom": "heron", "state": "idle", "title": "Sounding the bar",
        "fence": "none",
        "wants": {
            "id": WANT, "kind": "question", "since": "2026-12-17T09:30:00.000Z",
            "said": "Which tide?",
            "ask": {"choices": [{"value": "ebb"}, {"value": "flood"}], "raised": 3},
        },
    })
}

/// The person's pick of the first choice, as a desk says it.
fn pick() -> Value {
    json!({"act": "answer", "want": WANT, "value": "ebb", "raised": 3, "from": "person"})
}

/// Skiff under `dir`, its asker judged `by`, told by kestrel of
/// heron's session and reaching heron by no link of its own.
pub(super) fn skiff_told_of_heron(dir: &Path, by: By) -> Shared<Memory> {
    let skiff = skiff_listening(dir, by);
    skiff.store.start_elsewhere("h-1", "kestrel", stub());
    skiff.read_sessions();
    skiff
}

/// The steers `handed` holds, as kestrel's link was handed them.
pub(super) fn handed_to(handed: &Mutex<Vec<Steer>>) -> Vec<Steer> {
    handed.lock().expect("the steers handed on").clone()
}

// The laptop listed a cloud session's ask by the stub home told it
// of, and a pick made of that row was answered that no session
// goes by its address: the laptop judges no session there. So the
// node hands the pick to the node that told the stub, naming the
// machine the stub says the session lives on, as one it saw the
// person make, and answers as that node does.
#[tokio::test]
async fn a_pick_of_a_stubs_row_goes_to_the_node_that_told_it_for_the_machine_it_names() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let dir = fs::canonicalize(dir.path()).expect("its whole path");
    let skiff = skiff_told_of_heron(&dir, By::Person);
    let handed = skiff.asks.steering_for("kestrel", "heron");
    assert_eq!(
        answered_telling(&skiff, ON_HERON, None, pick()).await,
        json!({"Ok": {"Steered": {"machine": "heron"}}}),
        "wanted the pick answered as told on heron"
    );
    let handed = handed_to(&handed);
    let [steer] = handed.as_slice() else {
        panic!("wanted kestrel's link handed the one pick: {handed:?}");
    };
    assert_eq!(
        (steer.passes_to(), steer.checked, steer.address.as_str()),
        (Some("heron"), true, ON_HERON),
        "wanted it handed for heron, as one skiff saw the person make"
    );
    assert_eq!(
        (
            &steer.body["want"],
            &steer.body["value"],
            &steer.body["raised"]
        ),
        (&json!(WANT), &json!("ebb"), &json!(3)),
        "wanted the pick as the person made it: {:?}",
        steer.body
    );
    assert!(
        steer.picks() && steer.talk().is_some(),
        "wanted a pick still, going with a talk as the person's words do: {:?}",
        steer.body
    );
}

// The node that passes a pick on takes it only where this node
// proved which of the person's surfaces made it. A desk asks in
// the interface and says its surface, so the pick handed to the
// node that told the stub bears the surface this node proved; a
// bare pick bears none, and is that node's to turn back.
#[tokio::test]
async fn a_pick_a_proved_surface_makes_of_a_stubs_row_bears_that_surface_to_its_teller() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let dir = fs::canonicalize(dir.path()).expect("its whole path");
    let skiff = skiff_told_of_heron(&dir, By::Person);
    let handed = skiff.asks.steering_for("kestrel", "heron");
    let by_the_desk = steer_by(ON_HERON, &pick(), &json!("launcher"));
    let answer = answered_in_the_interface(&skiff, &by_the_desk).await;
    assert_eq!(
        answer["steered"],
        json!({"machine": "heron"}),
        "wanted the desk's pick answered as told on heron: {answer}"
    );
    let bare = steer_by(ON_HERON, &pick(), &Value::Null);
    let answer = answered_in_the_interface(&skiff, &bare).await;
    assert_eq!(
        answer["steered"],
        json!({"machine": "heron"}),
        "wanted a bare pick handed on too, for its teller to judge: {answer}"
    );
    let handed = handed_to(&handed);
    let surfaces: Vec<_> = handed.iter().map(|steer| steer.asked_as().0).collect();
    assert_eq!(
        surfaces,
        [Some("launcher".to_owned()), None],
        "wanted the desk's pick to bear its surface and the bare one none"
    );
}

// A Mac's node proves no surface: its kernel names no unit of a
// process, and it declares no program as proving one. The node
// that would pass a pick on takes none that bears no surface, so
// a pick made on such a machine can't cross, and sent on it would
// come back telling the person to pick on a row that offers them
// nothing. So the node refuses it here, hands it to no link, and
// says where the person answers: in the session's own window.
#[tokio::test]
async fn a_pick_made_where_the_node_can_prove_no_surface_is_refused_here_and_handed_to_no_link() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let dir = fs::canonicalize(dir.path()).expect("its whole path");
    let mut skiff = skiff_told_of_heron(&dir, By::Person);
    let handed = skiff.asks.steering_for("kestrel", "heron");
    skiff.declared = dir.join("declares-nothing.json");
    let refused = json!({"code": "refused", "message":
        "skiff's node can prove no surface of the person's, so it passes no pick on to \
         HERON1 on heron: open that session's window and answer in it"});
    assert_eq!(
        refusing(&skiff, ON_HERON, &pick()).await,
        refused,
        "wanted a bare pick refused here, saying where the person answers"
    );
    let by_the_desk = steer_by(ON_HERON, &pick(), &json!("launcher"));
    let answer = answered_in_the_interface(&skiff, &by_the_desk).await;
    assert_eq!(
        answer["error"], refused,
        "wanted a pick that says a surface refused the same: {answer}"
    );
    let line = refused["message"].as_str().unwrap_or_default();
    assert!(
        line.len() < 240 && line.starts_with("skiff"),
        "wanted one line under 240 characters that names its machine first"
    );
    assert_eq!(
        handed_to(&handed),
        Vec::<Steer>::new(),
        "wanted nothing handed to kestrel's link of a pick that can't cross"
    );
}

// What the person types stays on the machine they typed it on: a
// row a stub is listed as takes a shown choice and nothing else.
// Words, an answer in their own words and what another writer says
// are refused here, saying where to say them, and go to no link.
#[tokio::test]
async fn words_said_to_a_stubs_row_are_refused_here_and_handed_to_no_link() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let dir = fs::canonicalize(dir.path()).expect("its whole path");
    let skiff = skiff_told_of_heron(&dir, By::Person);
    let handed = skiff.asks.steering_for("kestrel", "heron");
    let no_picks = [
        (
            json!({"text": SAID, "from": "person"}),
            "the person's words",
        ),
        (
            json!({"act": "answer", "want": WANT, "other": "neap", "from": "person"}),
            "an answer in the person's own words",
        ),
        (
            json!({"act": "answer", "want": WANT, "value": "ebb", "from": "OSPREY"}),
            "a choice another writer picks",
        ),
    ];
    for (said, what) in no_picks {
        assert_eq!(
            refusing(&skiff, ON_HERON, &said).await,
            json!({"code": "refused", "message":
                "HERON1 lives on heron, which this machine reaches through another's node \
                 alone, and only the shown choices can be picked from here: say this on heron"}),
            "wanted {what} refused, saying where to say it"
        );
    }
    assert_eq!(
        handed_to(&handed),
        Vec::<Steer>::new(),
        "wanted nothing handed to kestrel's link of what is no pick"
    );
}

// A pick is the person's answer, so the node passes on only one it
// saw their own login make. A process it can tell nothing of is
// taken at its word for a session here and seen by nobody: its
// pick is refused, the log saying which process asked, and never
// what it picked.
#[tokio::test]
async fn a_pick_nobody_was_seen_to_make_is_passed_on_to_nobody_and_the_log_says_who_asked() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let dir = fs::canonicalize(dir.path()).expect("its whole path");
    let mut skiff = skiff_told_of_heron(&dir, By::Person);
    let handed = skiff.asks.steering_for("kestrel", "heron");
    // A process the stand-in kernel tells nothing of.
    skiff.client = Some(7_000_001);
    assert_eq!(
        refusing(&skiff, ON_HERON, &pick()).await,
        json!({"code": "refused", "message":
            "this machine's node didn't see the person's own login make this pick for \
             HERON1, so it is passed on to nobody: make it again here, or on heron"}),
        "wanted a pick nobody was seen to make refused"
    );
    assert_eq!(
        handed_to(&handed),
        Vec::<Steer>::new(),
        "wanted nothing handed to kestrel's link of it"
    );
    let said = crate::lines::said_holding("passed on to nobody");
    assert!(
        matches!(said.as_slice(), [line] if line.contains("process 7000001")
            && line.contains("HERON1 on heron") && !line.contains("ebb")),
        "wanted one line of the log naming the process and never the choice: {said:?}"
    );
}

// A pick that can go nowhere now was written nowhere, so the desk
// keeps it and makes it again as it stands: where no link reaches
// the node that told the stub, where that node is from before it
// passed a steer on, where it says the session's machine is out of
// its own reach, and where the stub itself says so. Each is
// answered `unreached`. Whatever else that node refuses is its
// word of the pick, and is answered `refused` as it came.
#[tokio::test]
async fn a_pick_that_can_go_nowhere_now_is_answered_unreached_and_any_other_refusal_refused() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let dir = fs::canonicalize(dir.path()).expect("its whole path");
    let skiff = skiff_told_of_heron(&dir, By::Person);
    assert_eq!(
        refusing(&skiff, ON_HERON, &pick()).await,
        json!({"code": "unreached", "message": "no link reaches kestrel now"}),
        "wanted a pick whose teller no link reaches answered as handed nowhere"
    );
    let answers = [
        (
            "kestrel's mycelium is too old to pass a steer on",
            "unreached",
            "kestrel's mycelium is too old to pass a steer on",
        ),
        (
            "passed nowhere: heron is out of reach, so HERON1 can't be told now",
            "unreached",
            "heron is out of reach, so HERON1 can't be told now",
        ),
        (
            "HERON1 asks an approval, and kestrel passes a yes on from no other machine: \
             approve on heron",
            "refused",
            "HERON1 asks an approval, and kestrel passes a yes on from no other machine: \
             approve on heron",
        ),
    ];
    for (refusal, code, message) in answers {
        let _link = skiff.asks.refusing_starts_as("kestrel", refusal);
        assert_eq!(
            refusing(&skiff, ON_HERON, &pick()).await,
            json!({"code": code, "message": message}),
            "wanted a pick kestrel answers {refusal:?} answered {code}"
        );
    }
    let handed = skiff.asks.steering_for("kestrel", "heron");
    let since = jiff::Timestamp::now().as_millisecond() - 60_000;
    skiff.store.miss_unreachable("h-1", "kestrel", since, None);
    skiff.read_sessions();
    assert_eq!(
        refusing(&skiff, ON_HERON, &pick()).await,
        json!({"code": "unreached",
               "message": "heron is out of reach, so HERON1 can't be told now"}),
        "wanted a pick of a row its stub says is out of reach answered as handed nowhere"
    );
    assert_eq!(
        handed_to(&handed),
        Vec::<Steer>::new(),
        "wanted nothing handed to kestrel's link for a row out of reach"
    );
}

// An agent's process that says a pick as the person's is refused
// as it is for any steer, before and after a stub's row took one.
#[tokio::test]
async fn a_pick_an_agent_says_as_the_persons_is_refused_and_handed_to_no_link() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let dir = fs::canonicalize(dir.path()).expect("its whole path");
    let skiff = skiff_told_of_heron(&dir, By::Person);
    let handed = skiff.asks.steering_for("kestrel", "heron");
    grouped(
        &dir,
        "/user.slice/user-1000.slice/user@1000.service/agents.slice/\
         pi-host-work-background.service",
    );
    let answer = answered_telling(&skiff, ON_HERON, None, pick()).await;
    let why = answer
        .get("Err")
        .and_then(Value::as_str)
        .unwrap_or_default();
    assert!(
        why.ends_with("only the person's own login says what they say"),
        "wanted an agent's pick refused as no word of the person's: {answer}"
    );
    assert_eq!(
        handed_to(&handed),
        Vec::<Steer>::new(),
        "wanted nothing handed to kestrel's link of it"
    );
}
