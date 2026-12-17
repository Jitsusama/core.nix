//! The cases of a watch's first answer (watching.rs), in a file of
//! their own beside the rest of its cases: made by the watch's own
//! thread with no loop running, the one place it names, while a turn
//! of the loop's is mid-making, and left to the loop while the loop
//! holds its inputs to be written.

use std::io::{BufRead, BufReader, Write};
use std::os::unix::net::UnixStream;
use std::path::PathBuf;
use std::sync::atomic::AtomicUsize;
use std::sync::mpsc;
use std::thread;

use daemon_serve::asks::Domain;
use daemon_serve::serve;
use serde_json::Value;

use super::tests::{SOCKET, TIDES, asker, places_of};
use super::*;
use crate::ready::{self, Made};

/// How often each of two places was made, for a case to count.
static EBBS: AtomicUsize = AtomicUsize::new(0);
static FLOODS: AtomicUsize = AtomicUsize::new(0);

/// A place of one row, counting each making of it in `made`.
fn counted(made: &AtomicUsize, place: &str, rest: &[String]) -> Option<Made> {
    made.fetch_add(1, Ordering::AcqRel);
    rest.is_empty().then(|| Made {
        rows: vec![json!({"key": ready::key(place, "tide"), "name": "Tide"})],
        beside: Vec::new(),
    })
}

fn ebbs(_: &Realm, rest: &[String]) -> Option<Made> {
    counted(&EBBS, "ebbs", rest)
}

fn floods(_: &Realm, rest: &[String]) -> Option<Made> {
    counted(&FLOODS, "floods", rest)
}

/// Whether the place `neaps` is held back from being made, and whether
/// a making of it has begun since it was: for a case to keep a turn of
/// the loop's mid-making.
static HELD_BACK: (Mutex<(bool, bool)>, Condvar) = (Mutex::new((false, false)), Condvar::new());
static NEAPS: AtomicUsize = AtomicUsize::new(0);
static SPRINGS: AtomicUsize = AtomicUsize::new(0);

fn neaps(_: &Realm, rest: &[String]) -> Option<Made> {
    let (state, moved) = &HELD_BACK;
    let mut held = state.lock().unwrap_or_else(PoisonError::into_inner);
    held.1 = held.0;
    moved.notify_all();
    let waited = moved.wait_while(held, |held| held.0);
    drop(waited.unwrap_or_else(PoisonError::into_inner));
    counted(&NEAPS, "neaps", rest)
}

fn springs(_: &Realm, rest: &[String]) -> Option<Made> {
    counted(&SPRINGS, "springs", rest)
}

/// Holds every making of `neaps` back from here on, or lets them go.
fn hold_back(back: bool) {
    let (state, moved) = &HELD_BACK;
    state.lock().unwrap_or_else(PoisonError::into_inner).0 = back;
    moved.notify_all();
}

/// How long a case waits for what only a fault keeps from coming, so
/// it fails and says so where it would hang.
const NEVER: Duration = Duration::from_secs(30);

/// What `asked` answers on a thread of its own, the case failing where
/// nothing comes of `what`.
fn answered<T: Send + 'static>(what: &str, asked: impl FnOnce() -> T + Send + 'static) -> T {
    let (tell, told) = mpsc::channel();
    thread::spawn(move || {
        let _ = tell.send(asked());
    });
    let answer = told.recv_timeout(NEVER);
    answer.unwrap_or_else(|_| panic!("{what} was never answered"))
}

const SLOW: Makers = Makers {
    places: &[("neaps", neaps), ("springs", springs)],
    keyed: &[],
};

const COUNTED: Makers = Makers {
    places: &[("ebbs", ebbs), ("floods", floods)],
    keyed: &[],
};

/// The keys an answer's records or changes hold, in its order.
fn keys_in<'a>(answer: &'a Value, of: &str) -> Vec<&'a str> {
    let records = answer[of].as_array().map(Vec::as_slice).unwrap_or_default();
    records
        .iter()
        .filter_map(|one| one["key"].as_str())
        .collect()
}

/// A daemon of `makers` on a socket in a folder of `case`'s own with
/// no loop running, its inputs held shared as the loop holds them, a
/// watch beginning waiting `waits` at the most and counted on the
/// channel as it wakes the loop.
pub(super) fn loopless(
    case: &str,
    makers: Makers,
    waits: Duration,
) -> (Arc<Shared>, Places, mpsc::Receiver<()>, PathBuf) {
    const DOMAIN: Domain = Domain {
        name: "tides",
        kinds: &["row", "head", "summary"],
        sole: &[],
        named_only: &[],
    };
    let folder = std::env::temp_dir().join(format!("agents-{case}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&folder);
    std::fs::create_dir_all(&folder).expect("a folder for the socket");
    let shared = Shared::new(DOMAIN, Box::new(|_| None));
    let watching = Arc::new(Watching::of(makers));
    let (wake, woken) = mpsc::channel();
    let his = move |_: &[String]| {
        let _ = wake.send(());
    };
    heard_by(&shared, &watching, waits, his, || {});
    let places = places_of(makers, &watching, &shared, case);
    let listener = serve::listen(&folder.join(SOCKET)).expect("the daemon's socket");
    serve::accept(Arc::clone(&shared), listener);
    (shared, places, woken, folder)
}

/// A watch of the rows and headline of `place`, as the shell asks one.
fn watch_of(place: &str) -> Value {
    json!({"id": place, "ask": "watch", "kind": ["row", "head"], "place": place})
}

/// No loop runs here at all, so whatever a watch's first answer holds
/// its own thread made: a turn of the loop's makes every place watched
/// and the old rows first where they are owed, 27.9 ms with eight
/// pages held and 6.1 ms at 161 made-up cells, home's size. Made
/// beside the loop a first answer costs one realm and the one place,
/// 0.26 and 3.0 ms of a cell's page there (measured 2026-12-15).
#[test]
fn a_watch_is_first_answered_by_its_own_thread_which_makes_the_one_place_it_names() {
    let wait = Duration::from_secs(10);
    let (shared, mut places, woken, folder) = loopless("first-answer", COUNTED, wait);
    let inputs = places.holding(Inputs::default());
    let mut ask = asker(&folder);
    let made = || (EBBS.load(Ordering::Acquire), FLOODS.load(Ordering::Acquire));
    let first = ask(watch_of("ebbs"));
    assert_eq!(
        keys_in(&first, "records"),
        ["row:ebbs:tide"],
        "no loop ran, so the watch's own thread makes what its first answer holds: {first}"
    );
    assert_eq!(made(), (1, 0), "the place named is made, once");
    let second = ask(watch_of("floods"));
    assert_eq!(keys_in(&second, "records"), ["row:floods:tide"], "{second}");
    assert_eq!(
        made(),
        (1, 1),
        "a watch beginning makes the place it names and none of those held already"
    );
    assert_eq!(
        woken.try_iter().count(),
        2,
        "each still wakes the loop as his, so what is heard just after is made at once"
    );
    places.serve(&shared, &read(&inputs));
    assert_eq!(
        made(),
        (2, 2),
        "a turn of the loop's makes every place watched, as it did"
    );
    let names = ["floods".to_owned(), "drawer:ebb:low".to_owned()];
    assert_eq!(
        places.watching.first(&names, wait),
        ["drawer:ebb:low"],
        "a record watched by its key is left to the loop"
    );
    assert_eq!(made(), (2, 2), "and a place held already is not made again");
    let late = ["ebbs/deep".to_owned()];
    assert_eq!(
        places.watching.first(&late, Duration::ZERO),
        late,
        "a place not reached in the watch's moment is left to the loop"
    );
    assert_eq!(
        made(),
        (2, 2),
        "unmade, so the inputs are held read no longer"
    );
    let _ = std::fs::remove_dir_all(&folder);
}

/// A turn of the loop's is kept mid-making of one place, as it is for
/// 28 ms with eight pages held, and a watch begins on another: it is
/// answered with its rows while the turn still makes, since the loop
/// makes with nothing of the keeping held. Answered by the loop it
/// waited the turn out, and the next.
#[test]
fn a_watch_begun_while_a_turn_of_the_loops_is_mid_making_is_answered_with_its_rows() {
    let wait = Duration::from_secs(10);
    let (shared, mut places, _woken, folder) = loopless("mid-making", SLOW, wait);
    let inputs = places.holding(Inputs::default());
    let mut ask = asker(&folder);
    let held = ask(watch_of("neaps"));
    assert_eq!(keys_in(&held, "records"), ["row:neaps:tide"], "{held}");
    hold_back(true);
    let turn = thread::spawn(move || places.serve(&shared, &read(&inputs)));
    let (state, moved) = &HELD_BACK;
    let making = state.lock().unwrap_or_else(PoisonError::into_inner);
    let (making, late) = moved
        .wait_timeout_while(making, NEVER, |held| !held.1)
        .unwrap_or_else(PoisonError::into_inner);
    assert!(
        !late.timed_out(),
        "the loop's turn never came to make neaps"
    );
    drop(making);
    let first = answered("a watch begun mid-making", move || ask(watch_of("springs")));
    assert_eq!(
        keys_in(&first, "records"),
        ["row:springs:tide"],
        "the loop's turn was still making, and the watch is answered with its rows: {first}"
    );
    hold_back(false);
    turn.join()
        .expect("the loop's turn ends once its making is let go");
    let _ = std::fs::remove_dir_all(&folder);
}

/// The loop holds the inputs to be written while it weighs what it
/// heard, which reads files and may ask git, so a watch beginning then
/// can't read them: it is answered in its moment with what is held and
/// told the rest once the loop makes it, as every watch was. This holds
/// of the code before a watch's thread made anything too: what it
/// guards is that thread waiting the weighing out, which fails here
/// where it would hang.
#[test]
fn a_watch_begun_while_the_loop_weighs_is_left_to_the_loop_and_told_as_it_makes() {
    let moment = Duration::from_millis(1);
    let (shared, mut places, _woken, folder) = loopless("left-to-the-loop", TIDES, moment);
    let inputs = places.holding(Inputs::default());
    let mut asking = UnixStream::connect(folder.join(SOCKET)).expect("a connection");
    let reading = BufReader::new(asking.try_clone().expect("the connection read too"));
    let said = |mut reading: BufReader<UnixStream>| {
        let mut line = String::new();
        reading.read_line(&mut line).expect("a line told");
        let said: Value = serde_json::from_str(&line).expect("a line in JSON");
        (said, reading)
    };
    let weighing = written(&inputs);
    writeln!(asking, "{}", watch_of("tides")).expect("the watch is asked");
    let (first, reading) = answered("a watch begun while the loop weighs", move || said(reading));
    assert!(
        keys_in(&first, "records").is_empty(),
        "the inputs were held to be written, so nothing was there to make from: {first}"
    );
    drop(weighing);
    places.serve(&shared, &read(&inputs));
    let (told, _) = said(reading);
    assert_eq!(
        keys_in(&told, "changed"),
        ["head:tides", "row:tides:high"],
        "the loop's turn makes the place and its watch is told: {told}"
    );
    let _ = std::fs::remove_dir_all(&folder);
}
