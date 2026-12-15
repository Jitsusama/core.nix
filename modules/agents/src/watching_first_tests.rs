//! The cases of a watch's first answer (watching.rs), in a file of
//! their own beside the rest of its cases: made by the watch's own
//! thread with no loop running, the one place it names, and left to the
//! loop while the loop holds its inputs to be written.

use std::io::{BufRead, BufReader, Write};
use std::os::unix::net::UnixStream;
use std::path::PathBuf;
use std::sync::atomic::AtomicUsize;
use std::sync::mpsc;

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
fn loopless(
    case: &str,
    makers: Makers,
    waits: Duration,
) -> (Arc<Shared>, Places, mpsc::Receiver<()>, PathBuf) {
    const DOMAIN: Domain = Domain {
        name: "tides",
        kinds: &["row", "head"],
        sole: &[],
        named_only: &[],
    };
    let folder = std::env::temp_dir().join(format!("agents-{case}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&folder);
    std::fs::create_dir_all(&folder).expect("a folder for the socket");
    let shared = Shared::new(DOMAIN, Box::new(|_| None));
    let watching = Arc::new(Watching::of(makers));
    let (wake, woken) = mpsc::channel();
    let his = move || {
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
    let _ = std::fs::remove_dir_all(&folder);
}

/// The loop holds the inputs to be written while it weighs what it
/// heard, which reads files and may ask git, so a watch beginning then
/// can't read them: it is answered in its moment with what is held and
/// told the rest once the loop makes it, as every watch was.
#[test]
fn a_watch_begun_while_the_loop_weighs_is_left_to_the_loop_and_told_as_it_makes() {
    let moment = Duration::from_millis(1);
    let (shared, mut places, _woken, folder) = loopless("left-to-the-loop", TIDES, moment);
    let inputs = places.holding(Inputs::default());
    let mut asking = UnixStream::connect(folder.join(SOCKET)).expect("a connection");
    let mut reading = BufReader::new(asking.try_clone().expect("the connection read too"));
    let mut said = || {
        let mut line = String::new();
        reading.read_line(&mut line).expect("a line told");
        serde_json::from_str::<Value>(&line).expect("a line in JSON")
    };
    let weighing = written(&inputs);
    writeln!(asking, "{}", watch_of("tides")).expect("the watch is asked");
    let first = said();
    assert!(
        keys_in(&first, "records").is_empty(),
        "the inputs were held to be written, so nothing was there to make from: {first}"
    );
    drop(weighing);
    places.serve(&shared, &read(&inputs));
    let told = said();
    assert_eq!(
        keys_in(&told, "changed"),
        ["head:tides", "row:tides:high"],
        "the loop's turn makes the place and its watch is told: {told}"
    );
    let _ = std::fs::remove_dir_all(&folder);
}
