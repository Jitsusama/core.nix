//! A wait for a quest to reach a worker that is sent its attachments
//! whole: one given them so, and one given a session on the quest.
//! Those past the size a reader is sent are counted, and the wait
//! says how many they were and what they weigh.

use serde_json::json;

use super::*;

/// An attachment of the quest a byte past what a reader is sent.
const NOTES: &str = "record/attachments/notes.md";

/// The done file of a carry in the quest's handover.
const CARRY: &str = "scratch/handover/kestrel/one.done.json";

/// Kestrel sharing the quest with [`NOTES`], and what it holds of
/// the quest's record but for [`NOTES`], with that file's state.
fn kestrel_with_notes(dir: &std::path::Path) -> (Places, BTreeMap<String, State>, State) {
    let places = kestrel(dir);
    let attachments = places.record(QUEST).join("attachments");
    fs::create_dir_all(&attachments).expect("made");
    let large = fs::File::create(attachments.join("notes.md")).expect("made");
    large.set_len((256 << 10) + 1).expect("sized");
    let mut here = holds_here(&places, QUEST, "kestrel").expect("read");
    let large = here.remove(NOTES).expect("kestrel holds the notes");
    assert!(here.remove(CARRY).is_some(), "and a carry");
    (places, here, large)
}

/// A wait of up to ten seconds for the quest to reach skiff, a
/// worker.
fn waits(places: &Places) -> Reached {
    let mut watching = clock(true);
    watching.worker = true;
    let within = Duration::from_secs(10);
    reach(places, QUEST, ("kestrel", "skiff"), within, &mut watching).expect("waited")
}

// A session moved to another machine landed there without a file of
// 766 KB among its own quest's attachments: the wait before its move
// counted none past 256 KiB for a worker given a session, as the
// link sent it none, and said the quest held.
#[test]
fn a_wait_for_a_session_counts_a_large_attachment_and_says_what_it_weighs() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (places, mut here, large) = kestrel_with_notes(dir.path());
    places
        .give_a_session("skiff", QUEST)
        .expect("a session given");
    says_skiff_holds(&places, here.clone());

    let reached = waits(&places);
    assert_eq!(
        (reached.reason, reached.lacking),
        (Some(Reason::Behind), vec![NOTES.to_owned()]),
        "its large attachment is waited for, and nothing of the handover"
    );
    here.insert(NOTES.to_owned(), large);
    says_skiff_holds(&places, here);
    let reached = waits(&places);
    assert!(reached.held, "held with it and no carry: {reached:?}");
    let line = serde_json::to_value(&reached).expect("a line");
    assert_eq!(
        (
            line.get("large_attachments"),
            line.get("large_attachment_bytes")
        ),
        (Some(&json!(1)), Some(&json!((256 << 10) + 1))),
        "and it says how many it counted past a reader's size, and their bytes: {line}"
    );
}

#[test]
fn a_wait_for_a_writer_says_what_its_large_attachments_weigh() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (places, here, _large) = kestrel_with_notes(dir.path());
    places
        .give_to_write("skiff", QUEST)
        .expect("given to write");
    says_skiff_holds(&places, here);
    let line = serde_json::to_value(waits(&places)).expect("a line");
    assert_eq!(
        (
            line.get("large_attachments"),
            line.get("large_attachment_bytes")
        ),
        (Some(&json!(1)), Some(&json!((256 << 10) + 1))),
        "a writer's wait says the one it counts, and its bytes: {line}"
    );
}

// A wait counts what the link sends (KP0L6A's ruling 3a85153c), and
// the link sends a reader marked `attachments` in `given` the
// quest's attachments whole: counted as for any reader, the wait
// said the quest held while the link still sent the large ones.
#[test]
fn a_wait_for_a_reader_given_the_attachments_counts_the_large_ones() {
    const GALLERY: &str = "record/attachments/gallery.png";
    const CARRY: &str = "scratch/handover/kestrel/one.done.json";
    let dir = tempfile::tempdir().expect("a temporary folder");
    let places = kestrel(dir.path());
    let attachments = places.record(QUEST).join("attachments");
    fs::create_dir_all(&attachments).expect("made");
    let gallery = fs::File::create(attachments.join("gallery.png")).expect("made");
    gallery.set_len((256 << 10) + 1).expect("sized");
    places.give("skiff", QUEST).expect("given to read");
    let mark = places.state.join("given").join("skiff").join(QUEST);
    fs::write(mark, "attachments\n").expect("marked");
    let mut here = holds_here(&places, QUEST, "kestrel").expect("read");
    let large = here.remove(GALLERY).expect("kestrel holds the gallery");
    assert!(here.remove(CARRY).is_some(), "and a carry");
    let skiff_holds = |files: BTreeMap<String, State>| {
        let mut held = places.ledgers().hold(QUEST).expect("held");
        held.ledger.read.insert("skiff".to_owned(), files);
        held.keep().expect("kept");
    };
    skiff_holds(here.clone());
    let wait = || {
        let mut watching = clock(true);
        watching.worker = true;
        let within = Duration::from_secs(10);
        reach(&places, QUEST, ("kestrel", "skiff"), within, &mut watching).expect("waited")
    };

    let reached = wait();
    assert_eq!(
        (reached.reason, reached.lacking),
        (Some(Reason::Behind), vec![GALLERY.to_owned()]),
        "a large attachment is waited for, and nothing of the handover"
    );
    here.insert(GALLERY.to_owned(), large);
    skiff_holds(here);
    let reached = wait();
    assert!(reached.held, "held with it and no carry: {reached:?}");
}
