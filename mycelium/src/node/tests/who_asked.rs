//! The tests of who an agents' machine keeps as having asked a start
//! relayed to it: what its maker's node says, kept only of a relay the
//! machine reads for itself as its maker's, and nothing of an asker it
//! can't read.
//!
//! And the fence a start its maker relays begins in: the one it
//! declares, or none where that fence holds no session of the agent's.
//! But a sprout that maker's node judged strict, as it judges an
//! asker no session claims, begins in the agent fence on a worker
//! machine whose strict fence holds no session of the agent's and
//! whose agent fence opens no forge and no secret.
//!
//! And the fence a harness's held spawn begins in, relayed by a
//! machine beside over a proved link: the one it declares, whatever
//! it sets of the variables a held spawn gives a new pi.

use super::makers::{BESIDE, Keeps, MAKER, a_machine, booked_last, declaring_none, relayed_as};
use super::*;

/// When the node that relays the starts below says it counted them,
/// in milliseconds since the epoch.
const ASKED_AT: i64 = 1_795_000_000_000;

/// `start` as a relaying node sends it, saying `asked` of who asked
/// it: written and read as the link's line is, so it says whatever a
/// node may be sent there.
fn saying_asked(start: &Start, asked: &Value) -> Start {
    let mut said = serde_json::to_value(start).expect("a start is JSON");
    said["asked"] = asked.clone();
    serde_json::from_value(said).expect("a start reads, whatever it says of who asked")
}

/// What the newest line of the book of starts in `dir` keeps of who
/// its relaying node said asked it: null where it keeps nothing.
fn asked_last(dir: &Path) -> Value {
    let book = fs::read_to_string(dir.join("starts.jsonl")).expect("a book");
    let line: Value =
        serde_json::from_str(book.lines().last().expect("a line")).expect("the book's line");
    line["asked"].clone()
}

// A harness cell's ask, 8 December 2026: three times that day the
// person typed a sprout at their own shell, each made a seat on a
// room, and each seat's finished work was held for a second yes,
// since whoever starts a session can set the words it is handed and
// its room's node could say of no start that the person asked it. The
// node that counted the start at its own socket says who asked, and a
// room keeps that only as it keeps its maker's other words: of a
// start it takes as its maker's, over a link whose key proved it.
#[tokio::test]
async fn a_machine_keeps_who_its_makers_node_says_asked_a_start() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (link, fenced) = a_machine(dir.path(), Keeps::AsAWorker, false);
    let none = declaring_none(&fenced);
    let asked = json!({"by": "person", "at": ASKED_AT, "words": "c0".repeat(32)});
    let said = saying_asked(&none, &asked);
    assert_eq!(
        relayed_as(&link, dir.path(), (MAKER, true, true), said.clone()).await,
        Ok("FENCED=fence"),
        "its maker's relay begins as the person's"
    );
    assert_eq!(
        asked_last(dir.path()),
        asked,
        "kept as its maker's node said"
    );
    let by_a_cell = json!({"by": {"cell": "OSPREY"}, "at": ASKED_AT, "words": "0a".repeat(32)});
    let cells = saying_asked(&none, &by_a_cell);
    assert_eq!(
        relayed_as(&link, dir.path(), (MAKER, true, true), cells).await,
        Ok("FENCED=fence"),
        "and one its maker's node says a cell asked"
    );
    assert_eq!(asked_last(dir.path()), by_a_cell, "kept as said, a cell's");
    // Of no other relay: a machine beside's, one no key proved, or a
    // carry's arrival, never weighed by its maker's word.
    let arriving = Start {
        carries: true,
        ..said.clone()
    };
    for (marked, start) in [
        ((BESIDE, true, false), said.clone()),
        ((MAKER, false, true), said.clone()),
        ((MAKER, true, true), arriving),
    ] {
        assert_eq!(
            relayed_as(&link, dir.path(), marked, start).await,
            Ok("FENCED=strict"),
            "{marked:?} is an agent's start"
        );
        assert_eq!(
            asked_last(dir.path()),
            Value::Null,
            "and {marked:?} keeps nothing of who asked"
        );
    }
}

// A start the launcher asked reaches a worker machine by its maker's
// relay, and the session it begins reads who asked from this
// machine's book. The maker's node says which surface it proved
// asked, and the book keeps the word beside who asked; a word no
// surface is named by, or one said of a cell's ask, costs the line
// that word alone.
#[tokio::test]
async fn a_machine_keeps_the_surface_its_makers_node_says_asked_a_start() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (link, fenced) = a_machine(dir.path(), Keeps::AsAWorker, false);
    let none = declaring_none(&fenced);
    let persons = json!({"by": "person", "at": ASKED_AT, "words": "c0".repeat(32)});
    let cells = json!({"by": {"cell": "OSPREY"}, "at": ASKED_AT, "words": "0a".repeat(32)});
    let saying = |asked: &Value, surface: Value| {
        let mut said = asked.clone();
        let keys = said.as_object_mut().expect("who asked is said in keys");
        keys.insert("surface".to_owned(), surface);
        said
    };
    for (said, kept) in [
        (
            saying(&persons, json!("launcher")),
            saying(&persons, json!("launcher")),
        ),
        (saying(&persons, json!("Launcher")), persons.clone()),
        (saying(&persons, json!("a".repeat(33))), persons.clone()),
        (saying(&persons, json!(true)), persons.clone()),
        (saying(&cells, json!("launcher")), cells.clone()),
    ] {
        let start = saying_asked(&none, &said);
        assert_eq!(
            relayed_as(&link, dir.path(), (MAKER, true, true), start).await,
            Ok("FENCED=fence"),
            "wanted its maker's relay begun as the person's, saying {said}"
        );
        assert_eq!(
            asked_last(dir.path()),
            kept,
            "wanted the book to keep {kept} of a relay saying {said}"
        );
    }
}

// The same ask: what an agents' machine can't read of who asked costs the
// start that word alone, as a later build may say it otherwise, and a word
// that could be no node's is kept as none: a cell that could be no
// address, a hash that is no SHA-256 in lowercase hex, a time before
// any, a key left out.
#[tokio::test]
async fn a_machine_keeps_nothing_of_an_asker_it_cant_read_and_starts_all_the_same() {
    let hash = "c0".repeat(32);
    for unfit in [
        json!("person"),
        json!({"by": "person", "at": ASKED_AT}),
        json!({"by": "person", "words": hash}),
        json!({"at": ASKED_AT, "words": hash}),
        json!({"by": "nobody", "at": ASKED_AT, "words": hash}),
        json!({"by": {"cell": "no address"}, "at": ASKED_AT, "words": hash}),
        json!({"by": "person", "at": -1, "words": hash}),
        json!({"by": "person", "at": "then", "words": hash}),
        json!({"by": "person", "at": ASKED_AT, "words": "C0".repeat(32)}),
        json!({"by": "person", "at": ASKED_AT, "words": "c0".repeat(31)}),
        json!({"by": "person", "at": ASKED_AT, "words": 7}),
    ] {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let (link, fenced) = a_machine(dir.path(), Keeps::AsAWorker, false);
        let said = saying_asked(&declaring_none(&fenced), &unfit);
        assert_eq!(
            relayed_as(&link, dir.path(), (MAKER, true, true), said).await,
            Ok("FENCED=fence"),
            "its maker's relay begins, whatever {unfit} says"
        );
        assert_eq!(
            asked_last(dir.path()),
            Value::Null,
            "{unfit} is kept as none"
        );
    }
    // One key more than this build knows is passed over.
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (link, fenced) = a_machine(dir.path(), Keeps::AsAWorker, false);
    let asked = json!({"by": "person", "at": ASKED_AT, "words": hash});
    let mut more = asked.clone();
    more["later"] = json!(["a word of a later build"]);
    let said = saying_asked(&declaring_none(&fenced), &more);
    assert_eq!(
        relayed_as(&link, dir.path(), (MAKER, true, true), said).await,
        Ok("FENCED=fence"),
        "its maker's relay begins"
    );
    assert_eq!(
        asked_last(dir.path()),
        asked,
        "kept, less what it doesn't know"
    );
}

// The council on this change (F1, F2 and F18): a room keeps who asked
// only of a relay it reads for itself as its maker's, whoever works
// there. Where a person works a machine takes as its maker's whatever
// an asker judged the person's says that maker made, of any machine
// it names, which was sized to start as the person's as it always
// did; and a machine that keeps no maker takes a proven relay as the
// person's. Either begins as it did, and neither keeps who asked,
// since a session is told it. Nor is it kept of an asker that speaks
// for no link, or where sessions run as the node's own account and
// any of them may open its socket (the second council, F1, F7 and
// F12): each names the true maker, begins as before, and the log
// says which reading held.
#[tokio::test]
async fn a_machine_keeps_who_asked_of_no_relay_it_doesnt_read_as_its_makers() {
    let asked = json!({"by": "person", "at": ASKED_AT, "words": "c0".repeat(32)});
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (mut link, fenced) = a_machine(dir.path(), Keeps::AsAWorker, true);
    let said = saying_asked(&declaring_none(&fenced), &asked);
    assert_eq!(
        relayed_as(&link, dir.path(), (MAKER, true, true), said.clone()).await,
        Ok("FENCED=fence"),
        "where a person works its maker's relay begins as the person's"
    );
    assert_eq!(
        asked_last(dir.path()),
        asked,
        "kept, as its record names it"
    );
    // The id its asker connected by was another's by the time it was
    // read, then sessions that run as the node's own account.
    let began = link.client_started;
    link.client_started = Some(311);
    let unlinked = "isn't kept: the asker that relayed it speaks for no link, since its process id \
                    was taken again";
    let together = "isn't kept: sessions here run as this node's own account";
    // Only where sessions run apart is a start in no fence raised to
    // the agent fence, so where they don't it begins in none.
    for (unkept, begins) in [(unlinked, "FENCED=fence"), (together, "unfenced")] {
        assert_eq!(
            relayed_as(&link, dir.path(), (MAKER, true, true), said.clone()).await,
            Ok(begins),
            "its maker's relay begins as the person's all the same, where {unkept:?}"
        );
        assert_eq!(
            (booked_last(dir.path()).1, asked_last(dir.path())),
            (json!(MAKER), Value::Null),
            "booked as relayed from it, keeping nothing of who asked"
        );
        let logged = crate::lines::said();
        assert!(
            logged.iter().any(|line| line.contains(unkept)),
            "the log says {unkept:?}: {logged:?}"
        );
        (link.client_started, link.starts_apart) = (began, false);
    }
    link.starts_apart = true;
    assert_eq!(
        relayed_as(&link, dir.path(), (BESIDE, true, true), said.clone()).await,
        Ok("FENCED=fence"),
        "and so does one its asker says a room beside made"
    );
    assert_eq!(
        (booked_last(dir.path()).1, asked_last(dir.path())),
        (json!(BESIDE), Value::Null),
        "booked as relayed from it, keeping nothing of who asked"
    );
    let unkept = tempfile::tempdir().expect("a temporary folder");
    let (link, fenced) = a_machine(unkept.path(), Keeps::None, true);
    let said = saying_asked(&declaring_none(&fenced), &asked);
    assert_eq!(
        relayed_as(&link, unkept.path(), (MAKER, true, true), said).await,
        Ok("FENCED=fence"),
        "a machine keeping no maker takes a relay as the person's"
    );
    assert_eq!(
        (booked_last(unkept.path()).1, asked_last(unkept.path())),
        (json!(MAKER), Value::Null),
        "booked as relayed from it, keeping nothing of who asked"
    );
}

// The council on this change (F3): a carry's arrival home is taken as
// the person's only where it is the start that carry asked, word for
// word, and one that says who asked it differs by that word, though
// what an ask says there is never read. So it is judged as one that
// says nothing, and its line keeps none of it.
#[tokio::test]
async fn an_arrival_home_saying_who_asked_it_is_the_persons_as_one_saying_nothing() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("skiff").join("work.sock");
    let store = Memory::default();
    let _held = a_machine_made_by_tern(&store, &socket).await;
    let told = steered(&socket, "HARBOR", carried_to("tern"), true).await;
    assert!(told.is_ok(), "the carry home is told: {told:?}");
    let asked = json!({"by": "person", "at": ASKED_AT, "words": "c0".repeat(32)});
    let saying = saying_asked(&arrival_of("s-harbour", "tern"), &asked);
    let (_, booked) = asked_and_booked(&socket, saying, "home").await;
    assert_eq!(
        (&booked["by"], booked.get("asked")),
        (&json!("Person"), None),
        "its arrival is the person's, keeping nothing of who it says asked: {booked}"
    );
}

// The person's word, 11 December 2026: a seat a cell started to do
// a review he typed for waited for a second word from him, since a
// start a cell makes carried nothing of his line. The node that
// counts a cell's sprout says, with who asked, how the asking hold
// stood and what its session said was typed, and a room keeps those
// as it keeps who asked: of its maker's relay alone, each word that
// can't be read costing the line that word and never the start.
#[tokio::test]
async fn a_machine_keeps_how_the_asking_hold_stood_as_its_makers_node_says() {
    let hash = "0a".repeat(32);
    let typed = json!({"line": "7e".repeat(32), "at": ASKED_AT - 9, "changes": ["harbour#12"]});
    let whole = json!({
        "by": {"cell": "OSPREY"}, "at": ASKED_AT, "words": hash,
        "joined": 0, "unjoined_since": "2026-12-11T15:38:00Z", "typed": typed,
    });
    let bare = json!({"by": {"cell": "OSPREY"}, "at": ASKED_AT, "words": hash});
    let with = |more: Value| {
        let mut said = bare.clone();
        for (key, value) in more.as_object().expect("words").clone() {
            said[key] = value;
        }
        said
    };
    let nine: Vec<String> = (0..9).map(|n| format!("harbour#{n}")).collect();
    let long = "h".repeat(513);
    for (said, kept) in [
        (whole.clone(), whole.clone()),
        (with(json!({"joined": 2})), with(json!({"joined": 2}))),
        // What was typed is the asker's word, and one that could not
        // be so is dropped whole: the hold's standing is kept.
        (
            with(json!({"joined": 1, "typed": {"line": "7e", "at": 1, "changes": ["a"]}})),
            with(json!({"joined": 1})),
        ),
        (
            with(
                json!({"joined": 1, "typed": {"line": "7e".repeat(32), "at": 1, "changes": nine}}),
            ),
            with(json!({"joined": 1})),
        ),
        (
            with(
                json!({"joined": 1, "typed": {"line": "7e".repeat(32), "at": 1, "changes": [long]}}),
            ),
            with(json!({"joined": 1})),
        ),
        (
            with(json!({"joined": 1, "typed": {"line": "7e".repeat(32), "at": 1, "changes": []}})),
            with(json!({"joined": 1})),
        ),
        (
            with(
                json!({"joined": 1, "typed": {"line": "7e".repeat(32), "at": -1, "changes": ["a"]}}),
            ),
            with(json!({"joined": 1})),
        ),
        // No count of terminals, no standing: what was typed goes
        // with it, since nothing beside it says where it was typed.
        (with(json!({"typed": typed})), bare.clone()),
        (with(json!({"joined": -1, "typed": typed})), bare.clone()),
        (with(json!({"joined": "one"})), bare.clone()),
        (
            with(json!({"joined": 0, "unjoined_since": "this morning"})),
            bare.clone(),
        ),
        (
            with(json!({"joined": 0, "unjoined_since": 7})),
            bare.clone(),
        ),
    ] {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let (link, fenced) = a_machine(dir.path(), Keeps::AsAWorker, false);
        let start = saying_asked(&declaring_none(&fenced), &said);
        assert_eq!(
            relayed_as(&link, dir.path(), (MAKER, true, true), start.clone()).await,
            Ok("FENCED=fence"),
            "its maker's relay begins, whatever {said} says"
        );
        assert_eq!(asked_last(dir.path()), kept, "of {said}");
        // Of a machine beside's relay nothing is kept, as of who asked.
        assert_eq!(
            relayed_as(&link, dir.path(), (BESIDE, true, false), start).await,
            Ok("FENCED=strict"),
            "a room beside's is an agent's start"
        );
        assert_eq!(asked_last(dir.path()), Value::Null, "which keeps none");
    }
    // Only a cell's hold is said to stand: the person asks from none.
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (link, fenced) = a_machine(dir.path(), Keeps::AsAWorker, false);
    let persons = json!({"by": "person", "at": ASKED_AT, "words": hash});
    let mut more = persons.clone();
    more["joined"] = json!(1);
    more["typed"] = typed;
    let start = saying_asked(&declaring_none(&fenced), &more);
    assert_eq!(
        relayed_as(&link, dir.path(), (MAKER, true, true), start).await,
        Ok("FENCED=fence"),
        "its maker's relay begins"
    );
    assert_eq!(asked_last(dir.path()), persons, "with who asked alone");
}

/// What skiff answers a start it refuses for its strict fence holding
/// no session of the agent's, whole.
const HOLDS_NONE: &str = "skiff can't start this held session strictly fenced: it declares \
                          that no agent's session starts in that fence there, which runs \
                          commands alone, so start it on another machine";

/// `fenced` as a sprout's own command, declaring the fence `kind`.
fn a_sprout_declaring(fenced: &Start, kind: FenceKind) -> Start {
    Start {
        work: Work {
            fence: Some(DeclaredFence {
                kind,
                from: FenceFrom::Spawn,
            }),
            ..fenced.work.clone()
        },
        command: sprout::command("hello", None),
        ..fenced.clone()
    }
}

/// The lines the log holds of a sprout begun in another fence than the
/// one it declares.
fn said_begun_fenced() -> Vec<String> {
    crate::lines::said_holding("a sprout relayed from")
}

// A start its maker relays begins in the fence it declares or not at
// all, and each of these is one that must stay so. An agent fence
// that opens a forge would hand a sprout begun in it something of the
// person's. A machine that says nothing of its strict fence may hold
// a session there. Any command but a sprout's own may reopen a
// session that ran strict. A machine that keeps none as having made
// it may be the person's own. And a sprout declaring the agent fence
// begins in it with nothing to say.
#[tokio::test]
async fn a_start_its_maker_relays_is_held_to_the_fence_it_declares() {
    let strict = |fenced: &Start| a_sprout_declaring(fenced, FenceKind::Strict);
    let relayed = (MAKER, true, true);

    let dir = tempfile::tempdir().expect("a temporary folder");
    let (link, fenced) = a_machine(dir.path(), Keeps::AsAWorker, false);
    declares_agent_fence(&link.declared, |doors| {
        doors.forges.insert("github".to_owned());
    });
    declares_no_agent_held(&link.declared, "strict");
    assert_eq!(
        relayed_as(&link, dir.path(), relayed, strict(&fenced)).await,
        Err(HOLDS_NONE.to_owned()),
        "wanted: refused whole where the agent fence opens a forge"
    );

    let dir = tempfile::tempdir().expect("a temporary folder");
    let (link, fenced) = a_machine(dir.path(), Keeps::AsAWorker, false);
    assert_eq!(
        relayed_as(&link, dir.path(), relayed, strict(&fenced)).await,
        Ok("FENCED=strict"),
        "wanted: begun strict where the machine says nothing of its strict fence"
    );
    declares_no_agent_held(&link.declared, "strict");
    let no_sprouts = Start {
        command: vec![PERSONS_PI.to_owned()],
        ..strict(&fenced)
    };
    assert_eq!(
        relayed_as(&link, dir.path(), relayed, no_sprouts).await,
        Err(HOLDS_NONE.to_owned()),
        "wanted: the agent begun by no sprout's command is refused whole"
    );
    let command = Start {
        command: ["sleep", "60"].map(str::to_owned).to_vec(),
        ..strict(&fenced)
    };
    assert_eq!(
        relayed_as(&link, dir.path(), relayed, command).await,
        Ok("FENCED=strict"),
        "wanted: a command that isn't the agent is held strict"
    );
    let agents = a_sprout_declaring(&fenced, FenceKind::Fence);
    assert_eq!(
        relayed_as(&link, dir.path(), relayed, agents).await,
        Ok("FENCED=fence"),
        "wanted: a sprout declaring the agent fence begins in it"
    );

    let dir = tempfile::tempdir().expect("a temporary folder");
    let (link, fenced) = a_machine(dir.path(), Keeps::None, true);
    declares_no_agent_held(&link.declared, "strict");
    assert_eq!(
        relayed_as(&link, dir.path(), (BESIDE, true, false), strict(&fenced)).await,
        Err(HOLDS_NONE.to_owned()),
        "wanted: refused whole on a machine that keeps none as having made it"
    );
    assert_eq!(
        said_begun_fenced(),
        Vec::<String>::new(),
        "wanted: no line of a sprout begun in another fence than it declares"
    );
}

/// What the log says of a sprout its maker relayed declaring strict
/// that begins in the agent fence, whole.
const BEGAN_FENCED: &str = "a sprout relayed from \"tern\" declaring strict begins in the \
                            agent fence: this machine declares that no agent's session starts \
                            strictly fenced here, and its agent fence opens no forge and no \
                            secret";

// A sprout asked at the machine that made this one by a process no
// session there claims, as a timer's or a job's is, is sent declaring
// strict, as that node judges such an asker. A worker machine's
// strict fence holds no session of the agent's, so held to it the
// sprout begins nowhere and its asker hears of no session. The agent
// fence there opens no forge and no secret, so the sprout begins in
// it, as a lane sprouted below a session there does, and the log says
// so for the hand that reads how a machine's starts landed.
#[tokio::test]
async fn a_sprout_its_maker_relays_declaring_strict_begins_in_the_agent_fence() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (link, fenced) = a_machine(dir.path(), Keeps::AsAWorker, false);
    declares_no_agent_held(&link.declared, "strict");
    let sprout = a_sprout_declaring(&fenced, FenceKind::Strict);
    assert_eq!(
        relayed_as(&link, dir.path(), (MAKER, true, true), sprout).await,
        Ok("FENCED=fence"),
        "wanted: begun in the agent fence where strict holds no session of the agent's"
    );
    assert_eq!(
        said_begun_fenced(),
        [BEGAN_FENCED],
        "wanted: the log says it once, whole"
    );
    assert_eq!(
        booked_last(dir.path()),
        (json!("Person"), json!(MAKER), false),
        "wanted: booked as its maker's relay is, the person's"
    );
}

// A session's own pi asks a plain start that says the person is
// behind it, and the node that counted it says who asked with no
// hash of a seed, since the start's command hands none. A machine
// that start is relayed to keeps that as it keeps any word of its
// maker's node, so the session begun there is told who is behind
// its asker.
#[tokio::test]
async fn a_machine_keeps_who_asked_a_start_that_hands_no_seed_as_its_makers_node_says() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (link, fenced) = a_machine(dir.path(), Keeps::AsAWorker, false);
    let none = declaring_none(&fenced);
    let asked = json!({"by": {"cell": "OSPREY"}, "at": ASKED_AT, "joined": 1, "behind": true});
    let said = saying_asked(&none, &asked);

    let began = relayed_as(&link, dir.path(), (MAKER, true, true), said).await;

    assert_eq!(began, Ok("FENCED=fence"), "its maker's relay begins");
    assert_eq!(
        asked_last(dir.path()),
        asked,
        "kept as its maker's node said, with no hash of a seed"
    );
}

/// Where the newest line of the book of starts in `dir` says its
/// start landed: the machine and the hold.
fn landed_last(dir: &Path) -> (String, String) {
    let book = fs::read_to_string(dir.join("starts.jsonl")).expect("a book");
    let line: Value =
        serde_json::from_str(book.lines().last().expect("a line")).expect("the book's line");
    let said = |key: &str| line[key].as_str().expect("where it landed").to_owned();
    (said("machine"), said("held"))
}

/// What `link` answers an end of a link that asks who started `held`.
fn started_by_said(link: &Shared<Memory>, held: &str) -> Value {
    serde_json::to_value(link.started_by(vec![held.to_owned()])).expect("an answer")
}

// A cell at home that starts a session on a cloud machine is named
// its starter by home's book alone: the machine it began on books its
// maker's relay as the person's and named no starter, so each machine
// but home read the session as started by nobody. Its line keeps
// the cell its maker's node said asked, so it says that cell as the
// hold's starter to a link's end that asks, and its book still names
// none, so nothing weighs the word.
#[tokio::test]
async fn a_machine_says_the_cell_its_makers_node_says_asked_a_start_as_its_starter() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (link, fenced) = a_machine(dir.path(), Keeps::AsAWorker, false);
    let by_a_cell = json!({"by": {"cell": "OSPREY"}, "at": ASKED_AT, "words": "0a".repeat(32)});
    let said = saying_asked(&declaring_none(&fenced), &by_a_cell);

    let began = relayed_as(&link, dir.path(), (MAKER, true, true), said).await;

    assert_eq!(began, Ok("FENCED=fence"), "its maker's relay begins");
    let (machine, held) = landed_last(dir.path());
    assert_eq!(
        started_by_said(&link, &held),
        json!({"StartedBy": {held.as_str(): "OSPREY"}}),
        "wanted a link's end answered the cell its maker's node said asked"
    );
    assert_eq!(
        link.starts.starters().of(&machine, &held),
        None,
        "wanted the book to name no starter of the person's line"
    );
}

// Its maker's node says the person asked a start and no cell did, so
// the machine it began on says no starter of its hold.
#[tokio::test]
async fn a_machine_says_no_starter_of_a_start_its_makers_node_says_the_person_asked() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (link, fenced) = a_machine(dir.path(), Keeps::AsAWorker, false);
    let persons = json!({"by": "person", "at": ASKED_AT, "words": "c0".repeat(32)});
    let said = saying_asked(&declaring_none(&fenced), &persons);

    let began = relayed_as(&link, dir.path(), (MAKER, true, true), said).await;

    assert_eq!(began, Ok("FENCED=fence"), "its maker's relay begins");
    let (_, held) = landed_last(dir.path());
    assert_eq!(
        started_by_said(&link, &held),
        json!({"StartedBy": {}}),
        "wanted no starter said of a start the person asked"
    );
}

// A harness's held spawn relayed over a proved link keeps the agent
// fence it declares, since the new pi it opens is told. One that
// said why its session stays, that its spawner's realm was chosen or
// which listing the fence's stage names it by was read as untold,
// and began strict. Each begins as declared, and one that sets what
// could load code into pi begins strict as before.
#[tokio::test]
async fn a_held_spawn_told_why_its_session_stays_keeps_the_fence_its_relay_declares() {
    let stays = r#"PI_SESSION_STAYS={"why":"only this machine holds the screen","by":"4UHC5Q"}"#;
    let chosen = "PI_REALM_CHOSEN_BY=inoculate";
    let staged = "PI_FENCE_STAGE=01937a2e-5b7c-7d3e-9f4a-0123456789ab";
    for (what, sets, fence) in [
        ("a held spawn as it always was", vec![], "FENCED=fence"),
        (
            "one that says why its session stays",
            vec![stays],
            "FENCED=fence",
        ),
        (
            "one whose spawner's realm was chosen",
            vec![chosen],
            "FENCED=fence",
        ),
        ("one the fence's stage lists", vec![staged], "FENCED=fence"),
        (
            "all three, as an inoculate that says `stays` writes them",
            vec![staged, "PI_SANDBOX=fence", chosen, stays],
            "FENCED=fence",
        ),
        (
            "one that sets where pi's code is looked for",
            vec![stays, "NODE_OPTIONS=--require=/tmp/x.js"],
            "FENCED=strict",
        ),
    ] {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let (link, fenced) = a_machine(dir.path(), Keeps::AsAWorker, false);
        let mut command = vec!["env", "QUEST_WORKFLOW_AUTOLOAD_ID=QEST-20261107-HARBOR"];
        command.extend(sets);
        command.extend(["sh", "-c", "pi"]);
        let held = Start {
            command: command.into_iter().map(str::to_owned).collect(),
            ..fenced.clone()
        };
        assert_eq!(
            relayed_as(&link, dir.path(), (BESIDE, true, false), held).await,
            Ok(fence),
            "{what}"
        );
    }
}
