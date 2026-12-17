//! Which session asked a lane a machine beside relays, as the
//! machine that takes the lane keeps it: on its book's line only of
//! a relay the link's key proved, asked by that link's own end,
//! naming a session this machine's store holds on the relaying
//! machine by that id and the address of the cell said to ask, and
//! with nothing else the relaying node said of who asked.

use super::beside::a_machine;
use super::counted::{ends_link_with, newest_booked, sent_to_tern};
use super::made_as::SEED;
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

/// The cell skiff's session answers to, which its sprouts say asks.
pub(super) const SKIFFS_CELL: &str = "4UHC5Q";

/// Stands in `taking`'s store the session `id` on `machine`,
/// answering to `address`, as a link tells this node a session
/// present on another machine, and has `taking` list it. A session
/// `taking` holds by that id itself gives way to it, as the store
/// keeps one session to an id.
pub(super) fn shown_on(taking: &Shared<Memory>, machine: &str, id: &str, address: &str) {
    let store = &taking.store;
    store.start_elsewhere(id, machine, presence(id, address));
    taking.read_sessions();
}

/// Has `tern` hold skiff's claim as its link's end does and list the
/// session `start` says asked it as present on skiff, answering to
/// the cell the start says it is made by: all a relay of it needs
/// for tern to keep who asked.
pub(super) fn ends_and_shows(tern: &mut Shared<Memory>, far: &Path, start: &Start) {
    ends_link_with(tern, far, "skiff");
    let said = start.asked.as_ref().expect("skiff says who asked");
    let asker = said.asking_session.as_deref().expect("and which session");
    shown_on(tern, "skiff", asker, SKIFFS_CELL);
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
            // Its asker holds skiff's claim either way, and the
            // session said to ask is listed on skiff.
            ends_and_shows(tern, far.path(), &start);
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
// command tells first words behind no sprout's guard, and names no
// seed, hands neither, so nothing of who asked it is kept.
#[tokio::test]
async fn a_proven_relay_whose_command_is_no_sprouts_own_keeps_nothing_of_who_asked() {
    let start = sent_to_tern().await;
    let behind = start.command.get(4..).unwrap_or_default();
    let unseeded = behind.iter().filter(|word| !word.starts_with(SEED));
    let unguarded = Start {
        command: unseeded.cloned().collect(),
        ..start.clone()
    };
    assert_eq!(
        unguarded.command.first().map(String::as_str),
        Some("env"),
        "wanted the sprout's command less its guard and its seed: {:?}",
        unguarded.command
    );
    let far = tempfile::tempdir().expect("a temporary folder");
    let stood = |tern: &mut Shared<Memory>| ends_and_shows(tern, far.path(), &unguarded);
    let kept = kept_asked(far.path(), &unguarded, true, stood).await;
    assert_eq!(
        kept,
        Value::Null,
        "wanted nothing kept of who asked a command that is no sprout's own"
    );
}

// A session that sprouts a lane on a machine beside asks its own
// node, which proves which session that is and says so in the
// start it hands on. The machine that takes the lane counts it as
// an agent's and drops what that start says of who asked, but for
// one word of a relay the link's key proved, asked by that link's
// own end: which session asked, where it lists that session on the
// relaying machine, answering to the cell the start is made by. It
// keeps that beside who asked as
// the start's own `made_by` says, when it counted the start and
// the hash of what the command hands, each as it reads them
// itself whatever the relaying node said, and with nothing of how
// the asking hold stood.
#[tokio::test]
async fn a_machine_keeps_which_session_asked_a_lane_a_machine_beside_relays() {
    let start = sent_to_tern().await;
    let said = start.asked.clone().expect("skiff says who asked");
    let asker = said.asking_session.clone().expect("and which session did");
    let made_by = json!(start.made_by.clone().expect("the cell it is for"));
    // Skiff's word of who asked, of when and of which words is made
    // another than what tern reads for itself, and it says how its
    // asking hold stood, so each is told apart.
    let stood_so = crate::wire::Asker {
        joined: 2,
        unjoined_since: None,
        typed: None,
        behind: true,
    };
    let missaid = Start {
        asked: Some(crate::wire::Asked {
            by: Maker::Cell("OAR009".to_owned()),
            at: 1,
            words: Some("f".repeat(64)),
            asker: Some(Box::new(stood_so)),
            ..said.clone()
        }),
        ..start.clone()
    };
    let far = tempfile::tempdir().expect("a temporary folder");
    let stood = |tern: &mut Shared<Memory>| ends_and_shows(tern, far.path(), &missaid);

    let kept = kept_asked(far.path(), &missaid, true, stood).await;

    assert_eq!(
        kept["asker"],
        json!(asker),
        "wanted the session skiff's node said asked kept on tern's line: {kept}"
    );
    assert_eq!(
        kept["by"], made_by,
        "wanted who asked said as the start's own `made_by` says: {kept}"
    );
    assert_eq!(
        kept["words"],
        json!(said.words),
        "wanted the hash tern reads of the first words it was handed, not the one said: {kept}"
    );
    assert!(
        kept["at"].as_i64().is_some_and(|at| at > 1),
        "wanted when tern counted the start, not when skiff's node said it did: {kept}"
    );
    for key in ["joined", "unjoined_since", "typed", "behind", "surface"] {
        assert_eq!(
            kept.get(key),
            None,
            "wanted no `{key}` kept of what skiff said of its asking hold: {kept}"
        );
    }
}

// The letters a session is said in bound its name at one and at
// sixty-four: a proven relay that names its asker in either keeps
// it.
#[tokio::test]
async fn a_proven_relay_keeps_an_asker_named_in_one_letter_and_in_sixty_four() {
    let start = sent_to_tern().await;
    let said = start.asked.clone().expect("skiff says who asked");
    let longest = "a".repeat(64);
    for named in ["a", longest.as_str()] {
        let renamed = Start {
            asked: Some(crate::wire::Asked {
                asking_session: Some(named.to_owned()),
                ..said.clone()
            }),
            ..start.clone()
        };
        let far = tempfile::tempdir().expect("a temporary folder");
        let stood = |tern: &mut Shared<Memory>| ends_and_shows(tern, far.path(), &renamed);
        let kept = kept_asked(far.path(), &renamed, true, stood).await;
        assert_eq!(
            kept["asker"],
            json!(named),
            "wanted the asker a relay names in {} of a session's letters kept: {kept}",
            named.len()
        );
    }
}

// The relaying node's word for which of its sessions asked is held
// to what this machine's own store lists of that machine: a relay
// the link's key proved, asked by that link's own end, names a
// cell the session it began will be told asked it, so a session
// nothing lists there, one listed there answering to another cell,
// and one of that id and cell listed on another machine each keep
// nothing of who asked. The lane begins all the same.
#[tokio::test]
async fn a_relay_naming_a_session_not_listed_on_its_machine_keeps_nothing_of_who_asked() {
    let start = sent_to_tern().await;
    let said = start.asked.clone().expect("skiff says who asked");
    let asker = said.asking_session.clone().expect("and which session did");
    let listed: [(&str, Option<(&str, &str)>); 3] = [
        ("no session of that id", None),
        ("one answering to another cell", Some(("skiff", "OAR009"))),
        ("one on another machine", Some(("wren", SKIFFS_CELL))),
    ];
    for (what, shown) in listed {
        let far = tempfile::tempdir().expect("a temporary folder");
        let stood = |tern: &mut Shared<Memory>| {
            ends_link_with(tern, far.path(), "skiff");
            if let Some((machine, address)) = shown {
                shown_on(tern, machine, &asker, address);
            }
        };
        let kept = kept_asked(far.path(), &start, true, stood).await;
        assert_eq!(
            kept,
            Value::Null,
            "tern lists {what}: wanted nothing kept of who asked"
        );
    }
}
