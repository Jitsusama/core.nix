//! What the node that made a machine tells whoever its make was for of
//! the taints that machine declares of itself that would rather not
//! take work: each once as it comes, once more as it goes, the
//! cordon's key aside, and none of it again by a node started again
//! or for a machine stopped and started.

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

/// Skiff's node over `dir` with a book of its own there, which holds
/// nothing yet and books nothing.
fn keeping_a_book(dir: &Path, store: &Memory) -> Shared<Memory> {
    let processes = Processes::Folder("/nowhere/proc".into()).unattended();
    let mut skiff = holding_skiff(dir, store.clone(), None, processes);
    skiff.book = Book::at(dir.join("made.jsonl")).of_realm("work");
    skiff
}

/// Skiff's node over `dir` with a book of its own, which holds a make
/// of tern for OAR001 that the node booked: tern declares it would
/// rather not, and a look has told OAR001 so once.
fn told_of_tern(dir: &Path, store: &Memory) -> (Shared<Memory>, Made) {
    would_rather_not(store, "tern");
    let made = made_for("tern", Some("OAR001"));
    let skiff = keeping_a_book(dir, store);
    skiff.book.made(&made).expect("the make is kept");
    drop(skiff.book_for(&made));
    skiff.tell_idle();
    assert_eq!(told(store, "OAR001").len(), 1, "told as it stands declared");
    (skiff, made)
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
// what it declares though the one before it declared the same. It is
// told of by what it says itself: the record the one before it left
// stands in the store until it does, and says nothing of it.
#[tokio::test]
async fn a_machine_made_again_under_its_name_is_told_of_by_what_it_says_itself() {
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
        1,
        "the record the machine before it left says nothing of the one made after"
    );

    would_rather_not(&store, "tern");
    skiff.tell_idle();
    assert_eq!(
        told(&store, "OAR001").len(),
        2,
        "the make after it is told of as a machine of its own, once it says so itself"
    );
}

// A node started again books the makes its book holds one by one, as
// its loop takes each, and its first look may run before any is
// booked. A taint told of before stands through that look: a make
// the book still holds was not let go.
#[tokio::test]
async fn a_look_before_the_books_makes_are_booked_tells_of_none_again() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let (skiff, made) = told_of_tern(dir.path(), &store);
    drop(skiff);

    let again = keeping_a_book(dir.path(), &store);
    again.tell_idle();
    drop(again.book_for(&made));
    again.tell_idle();
    again.tell_idle();
    assert_eq!(
        told(&store, "OAR001").len(),
        1,
        "a look that ran before the make was booked forgot nothing told"
    );
}

// A provider that stops a machine has its booking taken away, and one
// that starts it books it again at its place. It is the same machine,
// declaring what it declared, and its asker was told.
#[tokio::test]
async fn a_made_machine_stopped_and_started_is_told_of_no_more() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let (skiff, made) = told_of_tern(dir.path(), &store);

    // It is stopped: booked no longer, and held by the book still.
    skiff.unbook(&made);
    skiff.tell_idle();
    drop(skiff.book_for(&made));
    skiff.tell_idle();
    assert_eq!(
        told(&store, "OAR001").len(),
        1,
        "a machine started again is the machine that was told of"
    );
}

// Two findings the store refuses in one look are two troubles, and a
// refusal names the message it refused, which differs each look. The
// log says each trouble once, however many looks meet it.
#[tokio::test]
async fn two_troubles_in_one_look_are_each_said_in_the_log_once() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    would_rather_not(&store, "tern");
    would_rather_not(&store, "osprey");
    store.refuse_messages_to(&["@OAR001", "@HARBOR"]);
    let makes = [
        made_for("tern", Some("OAR001")),
        made_for("osprey", Some("HARBOR")),
    ];
    let skiff = started(dir.path(), &store, &makes);
    skiff.tell_idle();
    skiff.tell_idle();
    let said = crate::lines::said_holding("can't be told of the taints that changed");
    assert_eq!(said.len(), 2, "each asker's trouble once: {said:?}");
    assert!(
        said.iter().any(|line| line.starts_with("OAR001 "))
            && said.iter().any(|line| line.starts_with("HARBOR ")),
        "naming each: {said:?}"
    );
}

// A write of what was told that fails leaves the file behind what the
// node holds, and a node started again would tell again of what the
// file lacks. So the write is made again at each look until it lands,
// not left until a taint next changes.
#[tokio::test]
async fn what_was_told_and_couldnt_be_written_is_written_at_a_later_look() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    would_rather_not(&store, "tern");
    // A folder where the file is set aside as it is written refuses
    // each write.
    let aside = dir.path().join("rather-not-told-work.jsonl.new");
    fs::create_dir(&aside).expect("a folder in the way");
    let skiff = started(dir.path(), &store, &[made_for("tern", Some("OAR001"))]);
    assert_eq!(told(&store, "OAR001").len(), 1, "told, though unwritten");

    fs::remove_dir(&aside).expect("the folder goes");
    skiff.tell_idle();
    let file = dir.path().join("rather-not-told-work.jsonl");
    let kept = fs::read_to_string(&file).unwrap_or_default();
    assert!(
        kept.contains(KEY),
        "the next look writes what the last couldn't, though nothing changed: {kept:?}"
    );
    assert_eq!(told(&store, "OAR001").len(), 1, "and tells nothing again");
}

// A taint told of as one that would rather not, which its machine
// comes to declare as one that refuses, has not stopped being
// declared: the machine now takes no work at all by it, and its asker
// is told that, not that the taint went.
#[tokio::test]
async fn a_taint_that_comes_to_refuse_is_told_as_refusing_not_as_gone() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    would_rather_not(&store, "tern");
    let skiff = started(dir.path(), &store, &[made_for("tern", Some("OAR001"))]);
    assert_eq!(
        told(&store, "OAR001").len(),
        1,
        "told as it stands declared"
    );

    declares(&store, "tern", &[(KEY, Effect::Never, WHY)]);
    skiff.tell_idle();
    skiff.tell_idle();
    let said = told(&store, "OAR001");
    let refusing = format!(
        "A taint changed on a machine this node made for you:\n\
         tern now declares that it refuses work by its taint \"{KEY}\", where it declared \
         that it would rather not take work: \"{WHY}\""
    );
    assert!(
        said.len() == 2 && said.contains(&refusing),
        "told once that it refuses: {said:?}"
    );
    assert!(
        cleared(&said).is_empty(),
        "and never that it went: {said:?}"
    );

    declares(&store, "tern", &[]);
    skiff.tell_idle();
    assert_eq!(
        told(&store, "OAR001").len(),
        2,
        "a taint that refuses is told of no more, as it goes too"
    );
}

// A machine that declares keys without end would fill its asker's
// findings and what the node keeps. Sixteen of one machine's are told
// of at once; the log says once that there are more, and the rest are
// told as those go.
#[tokio::test]
async fn a_machine_is_told_of_as_declaring_sixteen_taints_at_most() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let keys: Vec<String> = (1..=18).map(|n| format!("lacks-{n:02}")).collect();
    let declared = |keys: &[String]| {
        let taints: Vec<(&str, Effect, &str)> = (keys.iter())
            .map(|key| (key.as_str(), Effect::PreferNot, WHY))
            .collect();
        declares(&store, "tern", &taints);
    };
    declared(&keys);
    let skiff = started(dir.path(), &store, &[made_for("tern", Some("OAR001"))]);
    skiff.tell_idle();
    let said = told(&store, "OAR001");
    assert_eq!(
        said.len(),
        1,
        "one finding, and no more at the next look: {said:?}"
    );
    assert_eq!(said[0].lines().count(), 17, "of sixteen taints: {said:?}");
    let over = crate::lines::said_holding("tern declares over 16 taints");
    assert_eq!(
        over.len(),
        1,
        "the log says once that it declares more: {over:?}"
    );

    declared(&keys[2..]);
    skiff.tell_idle();
    let said = told(&store, "OAR001");
    let next = said.iter().find(|one| one.starts_with("4 taints changed"));
    let next = next.expect("a finding of the two that went and the two that then fit");
    assert!(
        next.contains("\"lacks-17\"") && next.contains("\"lacks-18\""),
        "the rest are told as others go: {next:?}"
    );
    assert_eq!(cleared(&said).len(), 1, "in the one finding: {said:?}");
}

// One finding lists twenty changes at most, so a node that made many
// machines fills no session's reading at once: the rest are told at
// the next look.
#[tokio::test]
async fn a_finding_lists_twenty_changes_and_the_rest_are_told_at_the_next_look() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let names: Vec<String> = (1..=25).map(|n| format!("tern{n:02}")).collect();
    let makes: Vec<Made> = (names.iter())
        .map(|name| {
            would_rather_not(&store, name);
            made_for(name, Some("OAR001"))
        })
        .collect();
    let skiff = started(dir.path(), &store, &makes);
    let said = told(&store, "OAR001");
    assert_eq!(said.len(), 1, "one finding a look: {said:?}");
    assert!(
        said[0].starts_with("20 taints changed on machines this node made for you:\n"),
        "of twenty: {said:?}"
    );
    assert_eq!(said[0].lines().count(), 21, "a line each: {said:?}");

    skiff.tell_idle();
    let said = told(&store, "OAR001");
    let rest = said.iter().find(|one| one.starts_with("5 taints changed"));
    assert_eq!(
        (said.len(), rest.map(|rest| rest.lines().count())),
        (2, Some(6)),
        "the five left are told at the next look: {said:?}"
    );

    skiff.tell_idle();
    assert_eq!(told(&store, "OAR001").len(), 2, "and none of them again");
}

// The key and the why are the machine's own words: each is said on
// one line and between quotes, so neither can pass for a line of the
// finding, and a why that says nothing is said to say none.
#[tokio::test]
async fn a_finding_says_each_change_on_one_line_with_the_machines_words_quoted() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    would_rather_not(&store, "tern");
    let skiff = started(dir.path(), &store, &[made_for("tern", Some("OAR001"))]);
    let came = format!(
        "A taint changed on a machine this node made for you:\n\
         tern declares that it would rather not take work, by its taint \"{KEY}\": \"{WHY}\""
    );
    assert_eq!(told(&store, "OAR001"), [came], "as it comes");

    let split = "one line\nand another";
    declares(&store, "tern", &[("no-swap", Effect::PreferNot, split)]);
    skiff.tell_idle();
    let said = told(&store, "OAR001");
    let both = said.iter().find(|one| one.starts_with("2 taints changed"));
    let both = both.expect("one finding of the key that went and the one that came");
    assert_eq!(
        both.lines().count(),
        3,
        "a why that holds a line's end is said on one line: {both:?}"
    );
    let went = format!(
        "\ntern has stopped declaring that it would rather not take work by its taint \"{KEY}\""
    );
    assert!(both.contains(&went), "and the one that went so: {both:?}");

    declares(&store, "tern", &[("bare", Effect::PreferNot, " ")]);
    skiff.tell_idle();
    let said = told(&store, "OAR001");
    let bare = "tern declares that it would rather not take work, by its taint \"bare\", and \
                says no reason";
    assert!(
        said.iter().any(|one| one.lines().any(|line| line == bare)),
        "a why that says nothing is said to say none: {said:?}"
    );
}

// A finding the store refuses is not taken as told: it is sent at a
// later look, and once.
#[tokio::test]
async fn a_finding_that_cant_be_sent_is_sent_at_a_later_look_once() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    would_rather_not(&store, "tern");
    store.refuse_messages_to(&["@OAR001"]);
    let skiff = started(dir.path(), &store, &[made_for("tern", Some("OAR001"))]);
    skiff.tell_idle();
    assert_eq!(told(&store, "OAR001"), [""; 0], "none reached it");

    store.refuse_messages_to(&[]);
    skiff.tell_idle();
    skiff.tell_idle();
    assert_eq!(
        told(&store, "OAR001").len(),
        1,
        "it is told once the store takes the finding, and once"
    );
}

// What was told is kept in a file, and a file can go wrong: one that
// can't be read has each taint told once more, never each minute, and
// the log says once that it can't be read and once that it can't be
// written.
#[tokio::test]
async fn a_file_that_cant_be_read_has_each_taint_told_once_more_and_no_more() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    would_rather_not(&store, "tern");
    let file = dir.path().join("rather-not-told-work.jsonl");
    fs::create_dir(&file).expect("a folder where the file would be");
    let skiff = started(dir.path(), &store, &[made_for("tern", Some("OAR001"))]);
    skiff.tell_idle();
    skiff.tell_idle();
    assert_eq!(told(&store, "OAR001").len(), 1, "told once, by memory");
    let said = |words: &str| crate::lines::said_holding(words).len();
    assert_eq!(
        (said("can't be read from"), said("can't be kept in")),
        (1, 1),
        "and the log says each trouble once: {:?}",
        crate::lines::said()
    );
}
