//! What a worker given a session on a quest is sent of the quest's
//! attachments: each whole, as one given them whole is, and nothing
//! of its handover.

use super::*;

/// An attachment of [`QUEST`] a byte past what a reader is sent.
const NOTES: &str = "record/attachments/notes.md";

/// Skiff sharing [`QUEST`] with [`NOTES`] and a note in its
/// handover, and tern, a worker given the quest as `give` gives it,
/// with each one's end of their link.
fn with_large_notes(give: impl Fn(&Places)) -> (Machine, Machine, Exchange, Exchange) {
    let (skiff, tern) = (Machine::new("skiff"), Machine::new("tern"));
    shared(&skiff, QUEST, "# Given\n");
    let attachments = skiff.places.record(QUEST).join("attachments");
    fs::create_dir_all(&attachments).expect("made");
    let large = fs::File::create(attachments.join("notes.md")).expect("made");
    large.set_len(READER_LARGEST + 1).expect("sized");
    let handover = skiff.places.scratch.join(QUEST).join(HANDOVER);
    fs::create_dir_all(handover.join("skiff")).expect("made");
    fs::write(handover.join("skiff/note.md"), "small\n").expect("written");
    skiff.places.name_scratch(QUEST, HANDOVER).expect("named");
    give(&skiff.places);
    let near = skiff.exchange(&tern).for_worker();
    let far = tern.exchange(&skiff);
    (skiff, tern, near, far)
}

/// How long [`NOTES`] is on tern, where it is there, and whether the
/// handover's note is.
fn landed(tern: &Machine) -> (Option<u64>, bool) {
    let large = tern.places.record(QUEST).join("attachments/notes.md");
    let handover = tern.places.scratch.join(QUEST).join(HANDOVER);
    let large = fs::metadata(large).ok();
    (
        large.as_ref().map(fs::Metadata::len),
        handover.join("skiff/note.md").exists(),
    )
}

// A session moved to another machine landed there without a file of
// 766 KB among its own quest's attachments, and one the day before
// did too: the machine that made both sent a worker given a session
// what a reader is sent, so no attachment past 256 KiB, and the wait
// before the move counted none.
#[test]
fn a_worker_given_a_session_is_sent_each_attachment_whole_and_no_handover() {
    let give = |places: &Places| {
        let given = places.give_a_session("tern", QUEST);
        given.expect("a session given");
    };
    let (_skiff, tern, mut near, mut far) = with_large_notes(give);
    let before = crate::lines::said().len();
    talk(&mut near, &mut far);
    assert_eq!(
        landed(&tern),
        (Some(READER_LARGEST + 1), false),
        "the attachment past a reader's size is there whole, the handover not"
    );
    let told = stay_home_said(before);
    assert!(
        matches!(told.as_slice(), [line] if line.contains("its attachments being given it whole")),
        "and the log says its scratch alone stays home: {told:?}"
    );
}

#[test]
fn a_worker_given_a_session_for_a_carry_is_sent_each_attachment_whole() {
    let give = |places: &Places| {
        let given = places.session_for_a_carry("tern", QUEST);
        given.expect("a session given for a carry");
    };
    let (_skiff, tern, mut near, mut far) = with_large_notes(give);
    talk(&mut near, &mut far);
    assert_eq!(
        landed(&tern),
        (Some(READER_LARGEST + 1), false),
        "the attachment past a reader's size is there whole, the handover not"
    );
}

#[test]
fn a_reader_given_a_session_is_said_the_attachments_that_stayed_home() {
    let give = |places: &Places| {
        let given = places.give("tern", QUEST);
        given.expect("given to read");
    };
    let (skiff, _tern, mut near, _far) = with_large_notes(give);
    let said = holds_said(&mut near);
    assert!(!said.contains(NOTES), "only read, it stays home: {said:?}");
    let given = skiff.places.give_a_session("tern", QUEST);
    given.expect("a session given");
    let said = holds_said(&mut near);
    assert!(
        said.contains(NOTES),
        "given a session, it is said the attachment: {said:?}"
    );
    let handed = said.iter().any(|key| key.starts_with("scratch/"));
    assert!(!handed, "and nothing of the handover: {said:?}");
}
