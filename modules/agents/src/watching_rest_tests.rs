//! The cases of the rest between makings (rested.rs), through the
//! places as the loop serves them and watches held on a socket as the
//! shell holds them: what is watched at a pace alone is made no oftener
//! than it is told, and nothing else rests. Each moment is handed in,
//! so no case waits on a clock.

use std::io::{BufRead, BufReader, Write};
use std::os::unix::net::UnixStream;
use std::sync::atomic::AtomicUsize;

use serde_json::Value;

use super::first_tests::loopless;
use super::tests::SOCKET;
use super::*;
use crate::ready::{self, Made};

/// How often each of four summaries was made, for a case to count.
static EBBED: AtomicUsize = AtomicUsize::new(0);
static SLACKED: AtomicUsize = AtomicUsize::new(0);
static FLOODED: AtomicUsize = AtomicUsize::new(0);
static NEAPED: AtomicUsize = AtomicUsize::new(0);

/// The summary of `place`, counting each making of it in `made`.
fn summed(made: &AtomicUsize, place: &str, rest: &str) -> Option<Value> {
    let nth = made.fetch_add(1, Ordering::AcqRel) + 1;
    rest.is_empty().then(
        || json!({"key": format!("summary:{place}"), "kind": "summary", "summary": {"said": nth}}),
    )
}

fn ebbed(_: &Realm, rest: &str) -> Option<Value> {
    summed(&EBBED, "ebbs", rest)
}

fn flooded(_: &Realm, rest: &str) -> Option<Value> {
    summed(&FLOODED, "floods", rest)
}

fn neaped(_: &Realm, rest: &str) -> Option<Value> {
    summed(&NEAPED, "neaps", rest)
}

fn slacked(_: &Realm, rest: &str) -> Option<Value> {
    summed(&SLACKED, "slacks", rest)
}

fn sprung(_: &Realm, rest: &str) -> Option<Value> {
    rest.is_empty()
        .then(|| json!({"key": "summary:springs", "kind": "summary", "summary": {}}))
}

fn floods(_: &Realm, rest: &[String]) -> Option<Made> {
    rest.is_empty().then(|| Made {
        rows: vec![json!({"key": ready::key("floods", "tide"), "name": "Tide"})],
        beside: Vec::new(),
    })
}

const RESTING: Makers = Makers {
    places: &[("floods", floods)],
    keyed: &[
        ("summary:ebbs", ebbed),
        ("summary:floods", flooded),
        ("summary:neaps", neaped),
        ("summary:slacks", slacked),
        ("summary:springs", sprung),
    ],
};

/// Home's watch of `place`'s summary as the shell asks it while the
/// launcher is shut: told ten seconds apart.
fn shut(place: &str) -> Value {
    json!({"id": "home", "ask": "watch", "kind": "summary", "place": place, "every": 10_000})
}

/// One connection to the socket in `folder` whose every ask is settled
/// before it returns: asks are answered in turn, so once the health
/// asked after it is, the daemon has heard all of a watch begun or
/// ended. Every line before that answer is read past, since a watch
/// held on the connection is told what moved between its answers.
fn settling(folder: &Path) -> impl FnMut(Value) {
    let mut asking = UnixStream::connect(folder.join(SOCKET)).expect("a connection is taken");
    let mut reading = BufReader::new(asking.try_clone().expect("the connection read too"));
    move |said: Value| {
        let settled = json!({"id": "settled", "ask": "health"});
        writeln!(asking, "{said}\n{settled}").expect("the asks are sent");
        let mut line = String::new();
        while !line.contains(r#""id":"settled""#) {
            line.clear();
            let read = reading.read_line(&mut line).expect("an answer");
            assert_ne!(read, 0, "the daemon hung up before it settled {said}");
        }
    }
}

#[test]
fn what_is_watched_at_a_pace_alone_is_made_no_oftener_than_it_is_told() {
    let (shared, mut places, _woken, folder) = loopless("rests", RESTING, Duration::ZERO);
    let inputs = places.holding(Inputs::default());
    let mut ask = settling(&folder);
    ask(shut("ebbs"));
    let made = || EBBED.load(Ordering::Acquire);
    let began = Instant::now();
    let on = |seconds: u64| began + Duration::from_secs(seconds);
    places.serve_at(&shared, &read(&inputs), began);
    assert_eq!(made(), 1, "a watch beginning is made for at once");
    assert_eq!(
        places.due(&read(&inputs), began),
        None,
        "and made, nothing is owed it"
    );
    places.serve_at(&shared, &read(&inputs), on(1));
    assert_eq!(
        made(),
        1,
        "a making of the rows a second on rests, its watch told nothing for nine more"
    );
    assert_eq!(
        places.due(&read(&inputs), on(1)),
        Some(Duration::from_secs(9)),
        "which the loop is to wake for, though nothing more is heard"
    );
    assert!(
        !places.serve_moved_at(&shared, &read(&inputs), on(9)),
        "a wake before its pace is up makes nothing"
    );
    assert!(
        places.serve_moved_at(&shared, &read(&inputs), on(10)),
        "and the wake its pace ends at makes what rested"
    );
    assert_eq!(
        (made(), places.due(&read(&inputs), on(10))),
        (2, None),
        "once, leaving nothing owed"
    );
    places.serve_at(&shared, &read(&inputs), on(19));
    assert_eq!(made(), 2, "the rest runs from the making it follows");
    places.serve_at(&shared, &read(&inputs), on(20));
    assert_eq!(
        made(),
        3,
        "and a making of the rows a pace on is made with them"
    );
    let _ = std::fs::remove_dir_all(&folder);
}

#[test]
fn a_rest_is_the_shortest_pace_watched_and_ends_as_what_the_places_read_moves() {
    let (shared, mut places, _woken, folder) = loopless("rests-least", RESTING, Duration::ZERO);
    let inputs = places.holding(Inputs::default());
    let mut ask = settling(&folder);
    ask(shut("neaps"));
    ask(
        json!({"id": "near", "ask": "watch", "kind": "summary", "place": "springs",
        "every": 4_000}),
    );
    let made = || NEAPED.load(Ordering::Acquire);
    let began = Instant::now();
    let on = |seconds: u64| began + Duration::from_secs(seconds);
    places.serve_at(&shared, &read(&inputs), began);
    // The node's machines told since, which rest ten seconds themselves.
    let told = crate::measured::Told::Machines(json!({"records": []}));
    written(&inputs).measured.hear(told, began);
    places.serve_at(&shared, &read(&inputs), on(3));
    assert_eq!(
        (made(), places.due(&read(&inputs), on(3))),
        (1, Some(Duration::from_secs(1))),
        "two records at two paces rest together for the shorter of the two, the loop woken \
         for whichever of its rests ends first"
    );
    places.serve_at(&shared, &read(&inputs), on(4));
    assert_eq!(made(), 2, "so the one told oftener is never made late");
    // As a watch ending does, or a favourite of his given or taken.
    places.watching.moves();
    assert!(
        places.serve_moved_at(&shared, &read(&inputs), on(5)),
        "something only the places read moving is served"
    );
    assert_eq!(made(), 3, "and made for at once, whatever rest was left");
    let _ = std::fs::remove_dir_all(&folder);
}

// No row reads a network, so one that moved makes no rows and the loop
// serves the places alone (sources.rs): 46 a minute on the laptop at
// rest, each by when it was last heard.
#[test]
fn a_network_that_moved_rests_at_a_pace_and_is_made_at_once_for_a_watch_told_at_once() {
    let (shared, mut places, _woken, folder) = loopless("rests-networks", RESTING, Duration::ZERO);
    let inputs = places.holding(Inputs::default());
    let mut ask = settling(&folder);
    ask(shut("slacks"));
    let made = || SLACKED.load(Ordering::Acquire);
    let began = Instant::now();
    let on = |seconds: u64| began + Duration::from_secs(seconds);
    places.serve_at(&shared, &read(&inputs), began);
    assert!(
        !places.serve_moved_at(&shared, &read(&inputs), on(1)),
        "no network having moved, a turn that made no rows serves nothing"
    );
    written(&inputs).networks_moved += 1;
    assert!(
        !places.serve_moved_at(&shared, &read(&inputs), on(2)),
        "one that moved while the launcher is shut rests, as after a making of the rows"
    );
    assert_eq!(
        (made(), places.due(&read(&inputs), on(2))),
        (1, Some(Duration::from_secs(8))),
        "owed at the pace its watch is told at"
    );
    assert!(
        places.serve_moved_at(&shared, &read(&inputs), on(10)),
        "and made as that pace ends"
    );
    assert!(
        !places.serve_moved_at(&shared, &read(&inputs), on(11)),
        "once: made for, it is owed nothing more"
    );
    // The launcher opening: the same watch asked again with no pace.
    ask(json!({"id": "home", "ask": "watch", "kind": "summary", "place": "slacks"}));
    places.serve_moved_at(&shared, &read(&inputs), on(12));
    let opened = made();
    written(&inputs).networks_moved += 1;
    assert!(
        places.serve_moved_at(&shared, &read(&inputs), on(13)),
        "one that moved while a watch is told at once is served in the turn it is heard"
    );
    assert_eq!(
        (opened, made()),
        (3, 4),
        "made once for the pace, once for the launcher opening and once for the network"
    );
    let _ = std::fs::remove_dir_all(&folder);
}

#[test]
fn a_rest_ends_as_the_launcher_opens_on_what_rested() {
    let (shared, mut places, _woken, folder) = loopless("rests-opened", RESTING, Duration::ZERO);
    let inputs = places.holding(Inputs::default());
    let mut ask = settling(&folder);
    ask(shut("springs"));
    let began = Instant::now();
    let on = |seconds: u64| began + Duration::from_secs(seconds);
    places.serve_at(&shared, &read(&inputs), began);
    places.serve_at(&shared, &read(&inputs), on(2));
    assert_eq!(
        places.due(&read(&inputs), on(2)),
        Some(Duration::from_secs(8)),
        "while the launcher is shut a making rests"
    );
    // The same watch asked again with no pace, as the launcher opening
    // asks it: heard as a watch beginning, though none began.
    ask(json!({"id": "home", "ask": "watch", "kind": "summary", "place": "springs"}));
    assert!(
        places.serve_moved_at(&shared, &read(&inputs), on(3)),
        "the launcher opening on what rested has it made at once"
    );
    assert_eq!(
        places.due(&read(&inputs), on(3)),
        None,
        "owing nothing more"
    );
    let _ = std::fs::remove_dir_all(&folder);
}

#[test]
fn nothing_rests_while_a_watch_is_told_at_once_or_a_place_is_watched() {
    let (shared, mut places, _woken, folder) = loopless("rests-open", RESTING, Duration::ZERO);
    let inputs = places.holding(Inputs::default());
    let (mut home, mut other) = (settling(&folder), settling(&folder));
    home(shut("floods"));
    let made = || FLOODED.load(Ordering::Acquire);
    let began = Instant::now();
    let mut turns = 0..;
    let mut turn = |places: &mut Places| {
        let seconds = turns.next().unwrap_or_default();
        places.serve_at(
            &shared,
            &read(&inputs),
            began + Duration::from_secs(seconds),
        );
        made()
    };
    assert_eq!(
        (turn(&mut places), turn(&mut places)),
        (1, 1),
        "watched at a pace alone it is made once and then rests"
    );
    // The launcher open: a watch of the same record told at once.
    other(json!({"id": "open", "ask": "watch", "kind": "summary", "place": "floods"}));
    assert_eq!(
        (turn(&mut places), turn(&mut places), turn(&mut places)),
        (2, 3, 4),
        "a watch of it told at once has it made at every making of the rows"
    );
    other(json!({"id": "open", "ask": "unwatch"}));
    assert_eq!(
        (turn(&mut places), turn(&mut places)),
        (5, 5),
        "that watch ended, it is made for the ending and rests again"
    );
    other(json!({"id": "key", "ask": "watch", "keys": ["summary:floods"]}));
    assert_eq!(
        (turn(&mut places), turn(&mut places)),
        (6, 7),
        "a watch that names it by its key is told at once, so it never rests"
    );
    other(json!({"id": "key", "ask": "unwatch"}));
    assert_eq!(
        (turn(&mut places), turn(&mut places)),
        (8, 8),
        "until it ends"
    );
    other(json!({"id": "page", "ask": "watch", "kind": ["row", "head"], "place": "floods"}));
    assert_eq!(
        (turn(&mut places), turn(&mut places)),
        (9, 10),
        "and a place on screen has all that is watched made with its rows"
    );
    let _ = std::fs::remove_dir_all(&folder);
}
