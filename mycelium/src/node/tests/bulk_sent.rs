//! A session's scratch parts sent as a node is asked at its socket:
//! the two bulk asks as a client's lines, each answered or refused in
//! words, and the turn a send's stream takes among the node's dials.

use std::sync::atomic::{AtomicUsize, Ordering};

use super::chemosense::answers;
use super::*;
use crate::bulk::resumed::{Dials, Undialled};
use crate::bulk::unsent;
use crate::link::budget::{Flight, IN_FLIGHT};
use crate::link::dial::bulk::{Asked, Through, Unborne};
use crate::node::bulk_sent::Dialling;
use crate::share::tree::content;

/// The hypha whose scratch the cases send parts of.
const QUEST: &str = "QEST-20261216-AAAAAA";

/// The session whose parts they are.
const SESSION: &str = "0193-ab";

/// How long a case waits for a turn that should come, or that
/// shouldn't: more than every pace of the node's dials.
const PATIENCE: Duration = Duration::from_secs(60);

/// How many programs [`held_open`] started.
static STARTED: AtomicUsize = AtomicUsize::new(0);

/// A stream's program that stands in for SSH: one that reads until
/// its stream is let go, counted as it starts.
fn held_open(asked: &Asked) -> io::Result<crate::bulk::dialled::Stream> {
    STARTED.fetch_add(1, Ordering::Relaxed);
    let asked = Asked {
        through: Through::Ssh,
        words: vec!["-c".to_owned(), "cat >/dev/null".to_owned()],
        destination: asked.destination.clone(),
    };
    crate::bulk::dialled::Stream::run("sh", &asked)
}

/// A way in to `machine`, which said its name over it this run, that
/// carries a bulk stream, or says why it carries none.
pub(super) fn line_to(machine: &str, carries: Result<(), Unborne>) -> given::Line {
    let (said, to) = (machine.to_owned(), machine.to_owned());
    let asked = move |_: &str| {
        carries.map(|()| Asked {
            through: Through::Ssh,
            words: vec![format!("{to}.example"), "bulk".to_owned()],
            destination: format!("{to}.example"),
        })
    };
    given::Line {
        words: None,
        by_file: true,
        pinned: Box::new(move || Some(said.clone())),
        bulk: Some(Box::new(asked)),
    }
}

/// What dials a send's streams to tern over `ways`, its turns taken
/// of `bringing`.
fn dialling(ways: &Arc<given::Ways>, bringing: &refused::Bringing) -> Dialling {
    Dialling {
        ways: Arc::clone(ways),
        bringing: bringing.clone(),
        realm: "work".to_owned(),
        to: "tern".to_owned(),
        through: held_open,
    }
}

/// Whether a turn to dial `machine` comes of `bringing` within
/// [`PATIENCE`], and the turn where one did.
async fn turn(bringing: &refused::Bringing, machine: &str) -> Option<Flight> {
    turn_within(PATIENCE, bringing, machine).await
}

/// Whether a turn to dial `machine` comes of `bringing` within
/// `within`, and the turn where one did.
async fn turn_within(
    within: Duration,
    bringing: &refused::Bringing,
    machine: &str,
) -> Option<Flight> {
    let turn = bringing.turn(machine, "a way of the case");
    tokio::time::timeout(within, turn).await.ok()
}

// A stream's program is a dial like a link's: it starts no sooner
// than its turn, holds a place among the dials in flight until the
// landing end first answers, and holds none once it is let go. A
// far end that says nothing holds the place as long as a link's dial
// that says nothing does, and no longer: four machines that take no
// connection would else stall every dial of the node.
#[tokio::test(start_paused = true)]
async fn a_bulk_stream_waits_its_turn_among_the_nodes_dials_and_gives_it_on_answered_or_silent() {
    let ways = Arc::<given::Ways>::default();
    let _way = ways.keeping(line_to("tern", Ok(())));
    let bringing = refused::Bringing::default();
    let mut flights = Vec::new();
    for number in 0..IN_FLIGHT {
        let flight = turn(&bringing, &format!("osprey-{number}")).await;
        flights.push(flight.unwrap_or_else(|| panic!("turn {number} of the case never came")));
    }
    let dialling = dialling(&ways, &bringing);

    let waited = tokio::time::timeout(PATIENCE, dialling.dial()).await;

    assert!(
        waited.is_err(),
        "a bulk stream was dialled while {IN_FLIGHT} dials were in flight"
    );
    assert_eq!(
        STARTED.load(Ordering::Relaxed),
        0,
        "a stream's program started before its turn came"
    );

    flights.pop();
    let dialled = tokio::time::timeout(PATIENCE, dialling.dial()).await;

    let Ok(Ok(unanswered)) = dialled else {
        panic!("no bulk stream was dialled once a dial in flight ended");
    };
    assert_eq!(
        STARTED.load(Ordering::Relaxed),
        1,
        "its program started otherwise"
    );
    let silent = bringing.silent();
    assert!(
        (turn_within(silent / 2, &bringing, "skiff").await).is_none(),
        "a stream dialled and not yet answered holds no place among the dials in flight"
    );
    let given_on = turn_within(silent, &bringing, "skiff").await;
    assert!(
        given_on.is_some(),
        "a stream whose far end said nothing for {silent:?} still holds its turn"
    );
    drop(given_on);
    drop(unanswered);

    // A stream that ends before its landing end answered, and before
    // it was silent that long.
    let Ok(Ok(ended)) = tokio::time::timeout(PATIENCE, dialling.dial()).await else {
        panic!("no second bulk stream was dialled once the first ended");
    };
    assert!(
        (turn_within(silent / 2, &bringing, "skiff").await).is_none(),
        "the second stream holds no place among the dials in flight before its answer"
    );
    drop(ended);
    let freed = turn_within(silent / 4, &bringing, "skiff").await;
    assert!(
        freed.is_some(),
        "a stream that ended unanswered still holds a place among the dials in flight"
    );
    drop(freed);

    let Ok(Ok(mut answered)) = tokio::time::timeout(PATIENCE, dialling.dial()).await else {
        panic!("no third bulk stream was dialled once the second ended");
    };
    assert!(
        (turn_within(silent / 2, &bringing, "skiff").await).is_none(),
        "the third stream holds no place among the dials in flight before its answer"
    );
    (answered.answered)();
    assert!(
        (turn_within(silent / 4, &bringing, "skiff").await).is_some(),
        "a stream whose landing end answered didn't give its turn on"
    );
}

#[tokio::test(start_paused = true)]
async fn a_bulk_stream_no_way_carries_takes_no_turn_and_says_which_it_lacks() {
    let bringing = refused::Bringing::default();
    let mut flights = Vec::new();
    for number in 0..IN_FLIGHT {
        flights.push(turn(&bringing, &format!("osprey-{number}")).await);
    }
    let ways = Arc::<given::Ways>::default();

    // Every place among the dials in flight is taken, so a dial that
    // answers at all waited for none.
    let unlinked = dialling(&ways, &bringing).dial().await;
    assert!(
        matches!(unlinked, Err(Undialled::NoWay)),
        "a node that keeps no way to tern dials it a stream, or says another lack"
    );

    let _elsewhere = ways.keeping(line_to("osprey", Ok(())));
    let other = dialling(&ways, &bringing).dial().await;
    assert!(
        matches!(other, Err(Undialled::NoWay)),
        "a way to osprey is asked for a stream to tern"
    );

    let _way = ways.keeping(line_to("tern", Err(Unborne::KeepsCopies)));
    let copies = dialling(&ways, &bringing).dial().await;
    assert!(
        matches!(copies, Err(Undialled::Unborne(Unborne::KeepsCopies))),
        "a way that carries no stream is dialled one, or says another lack"
    );
}

/// A node named skiff that shares hyphae under `dir`, where `shares`;
/// what keeps it running, and its socket.
fn skiff(dir: &Path, shares: bool) -> (impl Sized + use<>, PathBuf) {
    let socket = dir.join("skiff").join("work.sock");
    let places = Places {
        quests: dir.join("quests"),
        scratch: dir.join("scratch"),
        home: dir.to_owned(),
        state: dir.join("state"),
    };
    let store = Memory::default();
    let dials = Vec::<Piped>::new();
    let node = node_sharing(
        &store,
        "skiff",
        dials,
        None,
        &socket,
        shares.then_some(places),
    );
    (node, socket)
}

/// A bulk ask named `ask` of the cases' session, sent to `to`.
fn ask(name: &str, to: &str) -> Value {
    json!({name: {"quest": QUEST, "session": SESSION, "to": to}})
}

/// The name this machine's sessions hand over under: its hostname,
/// up to its first dot, whatever its node is named in a case.
fn host() -> String {
    let host = rustix::system::uname()
        .nodename()
        .to_string_lossy()
        .into_owned();
    through::short_host(&host).to_owned()
}

/// Has skiff hold a part of 300 bytes of the cases' session under
/// `dir`, the done file that names it, and the mark of its carry as
/// going to tern.
fn carried_to_tern(dir: &Path) {
    let part = vec![7_u8; 300];
    let scratch = dir.join("scratch").join(QUEST);
    let handover = scratch.join("handover").join(host());
    let bulk = scratch.join("bulk").join(host());
    fs::create_dir_all(&handover).expect("the handover is made");
    fs::create_dir_all(&bulk).expect("the parts' folder is made");
    fs::write(bulk.join(format!("{SESSION}.scratch.1.tar")), &part).expect("the part");
    let done = json!({
        "session": SESSION,
        "scratch": {"archive": format!("{SESSION}.scratch.tar"), "parts": [{
            "file": format!("{SESSION}.scratch.1.tar"),
            "bytes": part.len(),
            "sha256": crate::bulk::lines::sum_of(&part),
        }]},
    })
    .to_string();
    fs::write(handover.join(format!("{SESSION}.done.json")), &done).expect("the done file");
    let mark = format!("{SESSION}\ntern\n{}\n", content(done.as_bytes()).hash);
    fs::write(handover.join(format!("{SESSION}.going")), mark).expect("the mark");
}

#[tokio::test]
async fn a_node_asked_at_its_socket_takes_a_send_and_says_how_its_parts_fared() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (_node, socket) = skiff(dir.path(), true);
    carried_to_tern(dir.path());

    let before = answers(&socket, ask("BulkFared", "tern")).await;
    let taken = answers(&socket, ask("BulkSend", "tern")).await;

    assert_eq!(
        before,
        json!({"Err": unsent::none_asked("skiff", SESSION, "tern")}),
        "a node asked how a send it never took fared says otherwise than that it holds none"
    );
    let part = json!({"file": format!("{SESSION}.scratch.1.tar"), "bytes": 300, "sent": 0});
    assert_eq!(
        taken,
        json!({"Ok": {"BulkFared": {"parts": [part]}}}),
        "a send taken is answered otherwise than by its one part, nothing of it sent"
    );

    // Skiff keeps no way to tern, so the send is given up as its
    // first stream is dialled, which the next ask says once it is.
    let given_up = json!({"Ok": {"BulkFared": {"parts": [{
        "file": format!("{SESSION}.scratch.1.tar"),
        "bytes": 300,
        "sent": 0,
        "refused": unsent::no_way("tern"),
    }]}}});
    let said = async {
        while answers(&socket, ask("BulkFared", "tern")).await != given_up {
            tokio::task::yield_now().await;
        }
    };
    if tokio::time::timeout(PATIENCE, said).await.is_err() {
        assert_eq!(
            answers(&socket, ask("BulkFared", "tern")).await,
            given_up,
            "a minute on, a send to a machine no way reaches isn't said given up in words"
        );
    }
}

#[tokio::test]
async fn a_node_refuses_in_words_a_send_out_of_shape_unmarked_or_of_nothing_it_shares() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (_node, socket) = skiff(dir.path(), true);
    carried_to_tern(dir.path());

    for name in ["BulkSend", "BulkFared"] {
        let climbing = json!({name: {"quest": QUEST, "session": "../0193-ab", "to": "tern"}});
        assert_eq!(
            answers(&socket, climbing).await,
            json!({"Err": unsent::no_send_said("skiff")}),
            "a {name} whose session is no plain name is read as an ask"
        );
    }
    assert_eq!(
        answers(&socket, ask("BulkSend", "osprey")).await,
        json!({"Err": unsent::not_going(&host(), SESSION, "osprey")}),
        "a send to a machine its carry isn't marked as going to is taken"
    );

    let apart = tempfile::tempdir().expect("a temporary folder");
    let (_unsharing, socket) = skiff(apart.path(), false);
    assert_eq!(
        answers(&socket, ask("BulkSend", "tern")).await,
        json!({"Err": unsent::shares_none("skiff")}),
        "a node that shares no hyphae takes a send"
    );
}

// What says a machine holds nothing rests its links and may stop it,
// so a send in hand is one of the holds its node's record says.
#[tokio::test]
async fn a_send_in_hand_is_counted_among_the_holds_its_nodes_record_says() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (_node, socket) = skiff(dir.path(), true);
    let holds = |reply: Value| reply["Ok"]["Machine"]["holds"].clone();
    let before = holds(answers(&socket, json!("Machine")).await);
    let held = held_of(&socket);
    fs::create_dir_all(&held).expect("the folder of holds");

    let send = hold::in_hand::laid(&held).expect("a send is counted");
    let during = holds(answers(&socket, json!("Machine")).await);
    drop(send);
    let after = holds(answers(&socket, json!("Machine")).await);

    assert_eq!(
        (before, during, after),
        (json!(0), json!(1), json!(0)),
        "a node's record says other than one hold while a send is in hand, and none apart"
    );
}
