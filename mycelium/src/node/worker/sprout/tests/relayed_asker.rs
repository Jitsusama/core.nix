//! Which session asked a lane a machine beside relays, as the
//! machine that takes the lane keeps it: on its book's line only of
//! a relay the link's key proved, asked by that link's own end,
//! and with nothing else the relaying node said of who asked.

use super::beside::a_machine;
use super::counted::{ends_link_with, newest_booked, sent_to_tern};
use super::*;

/// What tern, made in `far`, keeps of who asked `start`, relayed
/// from skiff as `proven` says and begun in a folder of its
/// sessions', once `stood` has made tern what the case asks: the
/// `asked` of its book's newest line.
async fn kept_asked(
    far: &Path,
    start: &Start,
    proven: bool,
    stood: impl FnOnce(&mut Shared<Memory>),
) -> Value {
    let (mut tern, _given, _cut) = a_machine(far, "tern");
    stood(&mut tern);
    // It names a folder, so held strict it may still begin.
    let folder = far.join("worker").join("src");
    fs::create_dir_all(&folder).expect("a folder of the sessions'");
    let named = Start {
        folder: Some(folder),
        ..start.clone()
    };
    let began = tern.relayed_over("skiff", named, proven).await;
    assert!(
        matches!(began, Ok(Response::Started(_))),
        "wanted skiff's lane begun on tern: {began:?}"
    );
    let line = newest_booked(far);
    assert_eq!(
        line["relayed_from"], "skiff",
        "wanted the book's newest line to be the relay's: {line}"
    );
    line["asked"].clone()
}

// A relay no key proved names a machine nothing vouches for, and an
// asker that is no link's end could say a key proved its own relay:
// of neither does the machine that takes it keep which session the
// relay says asked, or anything else of who did.
#[tokio::test]
async fn a_relay_unproven_or_asked_by_no_links_end_keeps_nothing_of_who_asked() {
    let start = sent_to_tern().await;
    let says_a_session = |said: &crate::wire::Asked| said.asking_session.is_some();
    assert!(
        start.asked.as_ref().is_some_and(says_a_session),
        "wanted skiff's start to say which session asked it: {start:?}"
    );
    for (proven, ends_a_link) in [(false, true), (true, false)] {
        let far = tempfile::tempdir().expect("a temporary folder");
        let stood = |tern: &mut Shared<Memory>| {
            // Its asker holds skiff's claim either way.
            ends_link_with(tern, far.path(), "skiff");
            if !ends_a_link {
                // When its asker started can't be read, so it
                // speaks as no link's end.
                tern.client_started = None;
            }
        };
        let kept = kept_asked(far.path(), &start, proven, stood).await;
        assert_eq!(
            kept,
            Value::Null,
            "proven {proven}, a link's end {ends_a_link}: wanted nothing kept of who asked"
        );
    }
}

// A session is said on the wire by 1 to 64 lowercase letters, digits
// and `-`. A proven relay that names its asking session in other
// letters names none, and a line that would say who asked and no
// session keeps nothing of who asked.
#[tokio::test]
async fn a_proven_relay_that_names_its_asker_in_other_letters_keeps_nothing_of_who_asked() {
    let start = sent_to_tern().await;
    let said = start.asked.clone().expect("skiff says who asked");
    let long = "a".repeat(65);
    for named in ["01B2", "01b2 ", "", long.as_str()] {
        let misnamed = Start {
            asked: Some(crate::wire::Asked {
                asking_session: Some(named.to_owned()),
                ..said.clone()
            }),
            ..start.clone()
        };
        let far = tempfile::tempdir().expect("a temporary folder");
        let stood = |tern: &mut Shared<Memory>| ends_link_with(tern, far.path(), "skiff");
        let kept = kept_asked(far.path(), &misnamed, true, stood).await;
        assert_eq!(
            kept,
            Value::Null,
            "wanted nothing kept of who asked where the relay names {named:?} as its asker"
        );
    }
}

// What a start hands its session to tell who asked by is a seed, or
// the first words of a sprout's own command. A proven relay whose
// command tells first words behind no sprout's guard hands neither,
// so nothing of who asked it is kept.
#[tokio::test]
async fn a_proven_relay_whose_command_is_no_sprouts_own_keeps_nothing_of_who_asked() {
    let start = sent_to_tern().await;
    let unguarded = Start {
        command: start.command.get(4..).unwrap_or_default().to_vec(),
        ..start.clone()
    };
    assert_eq!(
        unguarded.command.first().map(String::as_str),
        Some("env"),
        "wanted the sprout's command less its guard: {:?}",
        unguarded.command
    );
    let far = tempfile::tempdir().expect("a temporary folder");
    let stood = |tern: &mut Shared<Memory>| ends_link_with(tern, far.path(), "skiff");
    let kept = kept_asked(far.path(), &unguarded, true, stood).await;
    assert_eq!(
        kept,
        Value::Null,
        "wanted nothing kept of who asked a command that is no sprout's own"
    );
}
