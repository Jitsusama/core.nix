//! What the node that made a machine tells whoever its make was for of
//! the taints that machine declares of itself that would rather not
//! take work: each once as it comes, once more as it goes, the
//! cordon's key aside, and none of it again by a node started again.

use super::*;
use crate::declared::{Effect, Taint};
use crate::placement::CORDONED;

/// The key of the taint these cases have a machine declare.
const KEY: &str = "no-nix-cache";

/// Why they have it declare it.
const WHY: &str = "it holds no credential for the nix cache";

/// A make of `machine` that says `asker` asked for it.
fn made_for(machine: &str, asker: Option<&str>) -> Made {
    let mut made = made_by("/nowhere/lend", machine, a_day_out());
    made.asker = asker.map(str::to_owned);
    made
}

/// Skiff's node over `dir`, started with each of `makes` booked as its
/// book would have it booked, and its first minute's look done.
fn started(dir: &Path, store: &Memory, makes: &[Made]) -> Shared<Memory> {
    let processes = Processes::Folder("/nowhere/proc".into()).unattended();
    let skiff = holding_skiff(dir, store.clone(), None, processes);
    for made in makes {
        drop(skiff.book_for(made));
    }
    skiff.tell_idle();
    skiff
}

/// Keeps in `store` what `name` says of itself now: that it declares
/// each of `taints`, a key with how hard it refuses and why.
fn declares(store: &Memory, name: &str, taints: &[(&str, Effect, &str)]) {
    let mut machine = placement::tests::machine(name, "linux", 32, &[]);
    let declared = machine.declared.get_or_insert_default();
    declared.taints = (taints.iter())
        .map(|(key, effect, why)| Taint {
            key: (*key).to_owned(),
            effect: *effect,
            why: (*why).to_owned(),
        })
        .collect();
    store.put_machine(&machine).expect("its word is kept");
}

/// Keeps in `store` that `name` declares [`KEY`], which would rather
/// not, for [`WHY`].
fn would_rather_not(store: &Memory, name: &str) {
    declares(store, name, &[(KEY, Effect::PreferNot, WHY)]);
}

/// Each finding `store` holds that skiff's node said to `cell`, in no
/// order: two said within a millisecond are told apart by nothing.
fn told(store: &Memory, cell: &str) -> Vec<String> {
    let peer = format!("peer.{}", cell.to_ascii_lowercase());
    (store.message_ids(0).iter())
        .filter_map(|id| store.message(id))
        .filter_map(|body| mesh::message(&body))
        .filter(|told| told.from == "mycelium@skiff" && told.intent == Some(Intent::Finding))
        .filter(|told| told.groups.iter().any(|group| group.as_str() == peer))
        .map(|told| told.text)
        .collect()
}

/// Those of `said` that tell of a taint its machine stopped declaring.
fn cleared(said: &[String]) -> Vec<&String> {
    (said.iter())
        .filter(|one| one.contains("has stopped declaring"))
        .collect()
}

// Fourteen machines a node made ran two days with no credential for
// the nix cache. Each came to declare so, as a taint that would rather
// not, and that rode in its facts to every node linked to it, which
// told nobody: a session learned it only by asking for the balance.
#[tokio::test]
async fn a_made_machine_that_comes_to_declare_it_would_rather_not_is_told_to_its_asker_once() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    declares(&store, "tern", &[]);
    let skiff = started(dir.path(), &store, &[made_for("tern", Some("OAR001"))]);
    assert_eq!(told(&store, "OAR001"), [""; 0], "it declares none yet");

    would_rather_not(&store, "tern");
    skiff.tell_idle();
    let said = told(&store, "OAR001");
    assert_eq!(said.len(), 1, "whoever its make was for is told: {said:?}");
    assert!(
        said[0].contains("tern") && said[0].contains(KEY) && said[0].contains(WHY),
        "of the machine, the key and why: {said:?}"
    );

    skiff.tell_idle();
    skiff.tell_idle();
    assert_eq!(
        told(&store, "OAR001").len(),
        1,
        "once, however many minutes it stands declared"
    );
}

#[tokio::test]
async fn a_made_machine_that_declares_it_no_longer_is_told_once_more() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    would_rather_not(&store, "tern");
    let skiff = started(dir.path(), &store, &[made_for("tern", Some("OAR001"))]);
    assert_eq!(
        told(&store, "OAR001").len(),
        1,
        "told as it stands declared"
    );

    declares(&store, "tern", &[]);
    skiff.tell_idle();
    let said = told(&store, "OAR001");
    assert_eq!(said.len(), 2, "its asker is told once more: {said:?}");
    let gone = cleared(&said);
    assert_eq!(gone.len(), 1, "that it stopped declaring it: {said:?}");
    assert!(
        gone[0].contains("tern") && gone[0].contains(KEY),
        "of the machine and the key: {said:?}"
    );
    assert!(
        !gone[0].contains(WHY),
        "and not as though it came to declare it: {said:?}"
    );

    skiff.tell_idle();
    assert_eq!(told(&store, "OAR001").len(), 2, "once");

    would_rather_not(&store, "tern");
    skiff.tell_idle();
    assert_eq!(
        told(&store, "OAR001").len(),
        3,
        "and one that comes to declare it again is told of again"
    );
}

// Each take of a build is a start of the node, several a day: one
// that kept what it told for its own life alone would tell every
// asker again of every taint that still stood.
#[tokio::test]
async fn a_node_started_again_tells_of_no_taint_it_told_of_before() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    would_rather_not(&store, "tern");
    let makes = [made_for("tern", Some("OAR001"))];
    let first = started(dir.path(), &store, &makes);
    assert_eq!(told(&store, "OAR001").len(), 1, "told by the first node");
    drop(first);

    let again = started(dir.path(), &store, &makes);
    again.tell_idle();
    assert_eq!(
        told(&store, "OAR001").len(),
        1,
        "the node started again tells of nothing that hasn't changed"
    );
    drop(again);

    // It clears while no node runs here.
    declares(&store, "tern", &[]);
    let _third = started(dir.path(), &store, &makes);
    let said = told(&store, "OAR001");
    assert_eq!(said.len(), 2, "what changed meanwhile is told: {said:?}");
    assert_eq!(cleared(&said).len(), 1, "as cleared: {said:?}");
}

// The cordon is the node's own doing, said to whoever empties the
// machine, and a taint that refuses is no rather-not.
#[tokio::test]
async fn the_cordon_and_a_taint_that_refuses_are_told_of_never() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    declares(
        &store,
        "tern",
        &[
            (CORDONED, Effect::PreferNot, "it is being emptied"),
            ("unkeyed", Effect::Never, "not yet keyed"),
            (KEY, Effect::PreferNot, WHY),
        ],
    );
    let skiff = started(dir.path(), &store, &[made_for("tern", Some("OAR001"))]);
    let said = told(&store, "OAR001");
    assert_eq!(said.len(), 1, "the one rather-not is told: {said:?}");
    assert!(said[0].contains(KEY), "by its key: {said:?}");
    assert!(
        !said[0].contains(CORDONED) && !said[0].contains("unkeyed"),
        "and neither the cordon nor the refusal: {said:?}"
    );

    // The cordon and the refusal go: nothing told of has changed.
    would_rather_not(&store, "tern");
    skiff.tell_idle();
    assert_eq!(told(&store, "OAR001").len(), 1, "nor is their going told");
}

#[tokio::test]
async fn only_a_machine_this_node_made_is_told_of() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    would_rather_not(&store, "tern");
    would_rather_not(&store, "osprey");
    let _skiff = started(dir.path(), &store, &[made_for("tern", Some("OAR001"))]);
    let said = told(&store, "OAR001");
    assert_eq!(said.len(), 1, "of the machine made for it: {said:?}");
    assert!(
        said[0].contains("tern") && !said[0].contains("osprey"),
        "and of no machine this node didn't make: {said:?}"
    );
}

#[tokio::test]
async fn each_asker_is_told_of_its_own_machines_in_one_finding() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    for machine in ["tern", "heron", "osprey"] {
        would_rather_not(&store, machine);
    }
    let makes = [
        made_for("tern", Some("OAR001")),
        made_for("heron", Some("OAR001")),
        made_for("osprey", Some("HARBOR")),
    ];
    let _skiff = started(dir.path(), &store, &makes);
    let (oar, harbor) = (told(&store, "OAR001"), told(&store, "HARBOR"));
    assert_eq!(oar.len(), 1, "one finding for the two made for it: {oar:?}");
    assert!(
        oar[0].contains("tern") && oar[0].contains("heron") && !oar[0].contains("osprey"),
        "naming both and no other's: {oar:?}"
    );
    assert_eq!(harbor.len(), 1, "and one for the other asker: {harbor:?}");
    assert!(
        harbor[0].contains("osprey") && !harbor[0].contains("tern"),
        "naming its own alone: {harbor:?}"
    );
}

// A make booked for the person, for no session proven or before makes
// said for whom names no session to tell: the log says why nobody was
// told, once, and no finding is sent to a name that is no session's.
#[tokio::test]
async fn a_machine_made_for_no_session_is_told_to_nobody_and_the_log_says_why_once() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    for machine in ["tern", "heron", "osprey"] {
        would_rather_not(&store, machine);
    }
    let makes = [
        made_for("tern", Some(made::PERSON)),
        made_for("heron", Some(made::UNKNOWN)),
        made_for("osprey", None),
    ];
    let skiff = started(dir.path(), &store, &makes);
    skiff.tell_idle();
    let logged = crate::lines::said_holding(KEY);
    assert_eq!(
        logged.len(),
        3,
        "the log says each once, though two looks passed: {logged:?}"
    );
    for machine in ["tern", "heron", "osprey"] {
        assert!(
            (logged.iter()).any(|line| line.contains(machine) && line.contains("nobody is told")),
            "{machine} is said, with that nobody is told: {logged:?}"
        );
    }
    for name in [made::PERSON, made::UNKNOWN] {
        assert_eq!(told(&store, name), [""; 0], "no finding goes to {name}");
    }
}

// A record that says nothing of what its machine declares, as one
// whose declaration couldn't be read, is no word that a taint went.
#[tokio::test]
async fn a_record_that_says_nothing_of_what_it_declares_clears_nothing() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    would_rather_not(&store, "tern");
    let skiff = started(dir.path(), &store, &[made_for("tern", Some("OAR001"))]);
    assert_eq!(
        told(&store, "OAR001").len(),
        1,
        "told as it stands declared"
    );

    let mut unsaid = placement::tests::machine("tern", "linux", 32, &[]);
    unsaid.declared = None;
    store.put_machine(&unsaid).expect("its word is kept");
    skiff.tell_idle();
    assert_eq!(
        told(&store, "OAR001").len(),
        1,
        "nothing is told while it says nothing of what it declares"
    );

    would_rather_not(&store, "tern");
    skiff.tell_idle();
    assert_eq!(
        told(&store, "OAR001").len(),
        1,
        "nor once it says the same again"
    );
}

// A name is a make's only at its place: a machine released and made
// again under the name is another machine, whose asker is told of
// what it declares though the one before it declared the same.
#[tokio::test]
async fn a_machine_made_again_under_its_name_is_told_of_anew() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    would_rather_not(&store, "tern");
    let made = made_for("tern", Some("OAR001"));
    let skiff = started(dir.path(), &store, std::slice::from_ref(&made));
    assert_eq!(told(&store, "OAR001").len(), 1, "told of the first make");

    // The first make is let go.
    skiff.unbook(&made);
    skiff.tell_idle();
    assert_eq!(
        told(&store, "OAR001").len(),
        1,
        "a machine let go is not said to have cleared"
    );

    let mut again = made_for("tern", Some("OAR001"));
    again.place = "tern-place-again".to_owned();
    drop(skiff.book_for(&again));
    skiff.tell_idle();
    assert_eq!(
        told(&store, "OAR001").len(),
        2,
        "the make after it is told of as a machine of its own"
    );
}
