//! The cases of watching.rs, in a file of their own so the two stay
//! short enough to read: what the watches name, what a claim on a place
//! outlasts, and a watch asked on a socket answered by the loop.

use std::io::{BufRead, BufReader, Write};
use std::os::unix::net::UnixStream;
use std::sync::mpsc;
use std::thread;

use daemon_serve::asks::Domain;
use daemon_serve::serve;
use serde_json::Value;

use super::*;
use crate::ready::{self, Made};

fn tides(_: &Realm, rest: &[String]) -> Option<Made> {
    rest.is_empty().then(|| Made {
        rows: vec![json!({"key": ready::key("tides", "high"), "name": "High"})],
        beside: vec![ready::head("tides", &json!({"said": "1 tide"}))],
    })
}

fn no_record(_: &Realm, _: &str) -> Option<serde_json::Value> {
    None
}

const TIDES: Makers = Makers {
    places: &[("tides", tides)],
    keyed: &[("drawer:tide:", no_record), ("summary:tides", no_record)],
};

fn owned(names: &[&str]) -> Vec<String> {
    names.iter().map(|name| (*name).to_owned()).collect()
}

/// A watch beginning on these kinds in these places.
fn asking(watching: &Watching, kinds: &[&str], places: &[&str], now: Instant) -> Vec<String> {
    let (kinds, places) = (owned(kinds), owned(places));
    let wanted = Wanted {
        kinds: &kinds,
        keys: None,
        places: Some(&places),
        watching: true,
    };
    watching.asked(&wanted, now)
}

/// The same watch held.
fn holding(watching: &Watching, kinds: &[&str], places: &[&str]) {
    let (kinds, places) = (owned(kinds), owned(places));
    watching.begun(&Wanted {
        kinds: &kinds,
        keys: None,
        places: Some(&places),
        watching: true,
    });
}

/// What is watched at `now`, daemon-serve holding watches of these
/// kinds and places and of these keys.
fn watched(
    watching: &Watching,
    held: &[(&str, &str)],
    keys: &[&str],
    now: Instant,
) -> (Vec<String>, Vec<String>) {
    let keys = owned(keys).into_iter().collect();
    let holds = |kind: &str, place: &str| held.contains(&(kind, place));
    let watched = watching.watched_by(holds, &keys, now);
    (
        watched.places.into_iter().collect(),
        watched.keys.into_iter().collect(),
    )
}

#[test]
fn a_place_shows_only_while_a_watch_names_its_rows_or_its_headline() {
    let watching = Watching::of(TIDES);
    let now = Instant::now();
    assert!(!watching.shows(), "nothing is watched yet");
    asking(&watching, &["summary"], &["tides"], now);
    assert!(
        !watching.shows(),
        "a summary is watched while the launcher is shut, so it shows no place"
    );
    asking(&watching, &["head"], &["tides"], now);
    assert!(watching.shows(), "a place's headline does");
    watched(
        &watching,
        &[("summary", "tides")],
        &[],
        now + ARRIVES_WITHIN,
    );
    assert!(
        !watching.shows(),
        "and no longer once its watch has ended and the loop let it go"
    );
}

#[test]
fn a_place_asked_for_is_made_before_its_watch_is_held_and_while_it_is() {
    let watching = Watching::of(TIDES);
    let now = Instant::now();
    let names = asking(&watching, &["row", "head"], &["tides/dory", "agents"], now);
    assert_eq!(
        names,
        ["tides/dory"],
        "only a place these make is asked of the loop, once for its rows and headline"
    );
    assert!(watching.moved(), "and the loop has something to make");
    assert!(!watching.moved(), "which it's told once");
    assert_eq!(
        watched(&watching, &[], &[], now),
        (owned(&["tides/dory"]), vec![]),
        "it's made while arriving, though no watch holds it yet"
    );
    holding(&watching, &["row", "head"], &["tides/dory"]);
    assert_eq!(
        watched(&watching, &[("row", "tides/dory")], &[], now),
        (owned(&["tides/dory"]), vec![]),
        "and while its watch holds it"
    );
    assert_eq!(
        watched(&watching, &[], &[], now),
        (vec![], vec![]),
        "and not once its watch has ended"
    );
    assert_eq!(
        watched(&watching, &[("row", "tides/dory")], &[], now),
        (vec![], vec![]),
        "a place let go is forgotten until a watch names it again"
    );
}

#[test]
fn a_watch_being_held_leaves_anothers_claim_on_the_same_place_standing() {
    let watching = Watching::of(TIDES);
    let now = Instant::now();
    asking(&watching, &["row"], &["tides"], now);
    asking(&watching, &["row"], &["tides"], now);
    holding(&watching, &["row"], &["tides"]);
    assert_eq!(
        watched(&watching, &[], &[], now),
        (owned(&["tides"]), vec![]),
        "the first's watch held and ended, and the second still arrives"
    );
    holding(&watching, &["row"], &["tides"]);
    assert_eq!(
        watched(&watching, &[("row", "tides")], &[], now),
        (owned(&["tides"]), vec![]),
        "so its place is still named once it's held"
    );
    assert_eq!(
        watched(&watching, &[], &[], now),
        (vec![], vec![]),
        "and let go once both have ended"
    );
}

/// The loop's part, on a thread of its own: at each wake it serves
/// what moved and says whether any place is still held.
fn looping(
    shared: &Arc<Shared>,
    watching: &Arc<Watching>,
) -> (mpsc::Receiver<bool>, mpsc::Receiver<()>) {
    let (wake, woken) = mpsc::channel();
    let (asked, his) = mpsc::channel();
    let stirred = wake.clone();
    // Far longer than production waits, so the case holds the order,
    // made and then answered, however busy the builder is.
    heard_by(
        shared,
        watching,
        Duration::from_secs(10),
        move || {
            let _ = asked.send(());
            let _ = wake.send(());
        },
        move || {
            let _ = stirred.send(());
        },
    );
    let mut places = Places {
        watching: Arc::clone(watching),
        ready: Ready::of(TIDES),
        asks: crate::asks::tests::asks("watching").0,
        typed: Typed::beside(Path::new("")),
        measures: Paced::default(),
    };
    let (holds, held) = mpsc::channel();
    let serving = Arc::clone(shared);
    thread::spawn(move || {
        let inputs = Inputs::default();
        for () in woken {
            places.serve_moved(&serving, &inputs);
            if holds.send(!places.ready.is_empty()).is_err() {
                return;
            }
        }
    });
    (held, his)
}

#[test]
fn a_watch_of_a_place_is_first_answered_with_its_rows_and_its_end_lets_them_go() {
    const DOMAIN: Domain = Domain {
        name: "tides",
        kinds: &["row", "head"],
        sole: &[],
        named_only: &[],
    };
    let folder = std::env::temp_dir().join(format!("agents-watching-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&folder);
    std::fs::create_dir_all(&folder).expect("a folder for the socket");
    let shared = Shared::new(DOMAIN, Box::new(|_| None));
    let (held, his) = looping(&shared, &Arc::new(Watching::of(TIDES)));
    let socket = folder.join("tides.sock");
    let listener = serve::listen(&socket).expect("the daemon's socket");
    serve::accept(Arc::clone(&shared), listener);
    let mut asking = UnixStream::connect(&socket).expect("the daemon takes a connection");
    let mut reading = BufReader::new(asking.try_clone().expect("the connection read too"));
    let watch = json!({"id": "page", "ask": "watch", "kind": ["row", "head"],
        "place": "tides"});
    writeln!(asking, "{watch}").expect("the watch is asked");
    let mut line = String::new();
    reading.read_line(&mut line).expect("an answer");
    let answer: Value = serde_json::from_str(&line).expect("an answer in JSON");
    let keys: Vec<&str> = answer["records"]
        .as_array()
        .map(|records| {
            records
                .iter()
                .filter_map(|one| one["key"].as_str())
                .collect()
        })
        .unwrap_or_default();
    assert_eq!(
        keys,
        ["row:tides:high", "head:tides"],
        "the place is made as its watch begins, so its first answer holds it: {line}"
    );
    // A watch of what these don't make, as a drawer coming ahead is.
    let other = json!({"id": "ahead", "ask": "watch", "kind": "row", "place": "agents"});
    writeln!(asking, "{other}").expect("another watch is asked");
    reading.read_line(&mut line).expect("its answer");
    drop((asking, reading));
    let let_go =
        std::iter::from_fn(|| held.recv_timeout(Duration::from_secs(10)).ok()).any(|holds| !holds);
    assert!(let_go, "the place is let go once its watch ends");
    assert_eq!(
        his.try_iter().count(),
        1,
        "only the place's watch beginning is heard as his, not another's nor an ending"
    );
    assert!(
        !shared.watches("row", "tides"),
        "and nothing watches it any more"
    );
    let _ = std::fs::remove_dir_all(&folder);
}

#[test]
fn machines_told_while_no_place_is_on_screen_are_made_from_once_and_then_rest() {
    const DOMAIN: Domain = Domain {
        name: "tides",
        kinds: &["row", "head", "summary"],
        sole: &[],
        named_only: &[],
    };
    let shared = Shared::new(DOMAIN, Box::new(|_| None));
    let watching = Arc::new(Watching::of(TIDES));
    let mut places = Places {
        watching: Arc::clone(&watching),
        ready: Ready::of(TIDES),
        asks: crate::asks::tests::asks("watching-rests").0,
        typed: Typed::beside(Path::new("")),
        measures: Paced::default(),
    };
    let mut inputs = Inputs::default();
    let tell = |inputs: &mut Inputs| {
        let told = crate::measured::Told::Machines(json!({"records": []}));
        inputs.measured.hear(told, Instant::now());
    };
    assert!(
        !places.serve_moved(&shared, &inputs),
        "nothing told and nothing watched makes nothing"
    );
    tell(&mut inputs);
    assert!(
        places.serve_moved(&shared, &inputs),
        "the node's first word of its machines is made from at once"
    );
    asking(&watching, &["summary"], &["tides"], Instant::now());
    assert!(
        places.serve_moved(&shared, &inputs),
        "as a watch beginning is"
    );
    tell(&mut inputs);
    assert!(
        !places.serve_moved(&shared, &inputs),
        "a second word a moment on rests while only the summary is watched"
    );
    let due = places.due(&inputs, Instant::now());
    assert!(
        due.is_some_and(|due| due > Duration::from_secs(1)),
        "and the loop is to wake for it when its ten seconds are up: {due:?}"
    );
    asking(&watching, &["head"], &["tides"], Instant::now());
    assert!(
        places.serve_moved(&shared, &inputs),
        "a place opening is made"
    );
    tell(&mut inputs);
    let due = places.due(&inputs, Instant::now());
    assert!(
        due.is_some_and(|due| due <= Duration::from_secs(1)),
        "and a word while a place is on screen is made within the second: {due:?}"
    );
}

#[test]
fn a_presence_says_when_he_last_wrote_in_its_session() {
    let inputs = crate::realm::tests::holding(&[
        (
            "s-tide01",
            json!({"presence": {"addresses": ["TIDE01"],
                "spoken_at": "2026-12-14T00:59:00Z"}}),
        ),
        ("s-reef02", json!({"presence": {"addresses": ["REEF02"]}})),
    ]);
    assert_eq!(
        spoken(&inputs),
        [("TIDE01".to_owned(), 1_797_209_940_000)],
        "only of a session whose presence says so"
    );
}

/// A daemon on a socket in a folder of `case`'s own, its loop on a
/// thread of its own taking each turn as main.rs does, the searches
/// answered and then what moved served, from the inputs `held` makes
/// there. Answers what asks it on one connection and reads the answer,
/// with the folder to take away after.
pub(crate) fn daemon(
    case: &str,
    held: impl FnOnce() -> Inputs + Send + 'static,
) -> (impl FnMut(Value) -> Value, std::path::PathBuf) {
    const DOMAIN: Domain = Domain {
        name: "agents",
        kinds: &["row", "head"],
        sole: &[],
        named_only: &[],
    };
    let folder = std::env::temp_dir().join(format!("agents-{case}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&folder);
    std::fs::create_dir_all(&folder).expect("a folder for the socket");
    let (to, heard) = mpsc::channel();
    let kept = folder.join("reopen.json");
    let (shared, asks) = crate::asks::shared(DOMAIN, Box::new(|_| None), (&kept, None), &to);
    let mut places = follow(&shared, to, asks, &folder.join("steer"));
    let serving = Arc::clone(&shared);
    thread::spawn(move || {
        let inputs = held();
        for _ in heard {
            places.answer(&inputs);
            places.serve_moved(&serving, &inputs);
        }
    });
    let socket = folder.join("agents.sock");
    let listener = serve::listen(&socket).expect("the daemon's socket");
    serve::accept(Arc::clone(&shared), listener);
    let mut asking = UnixStream::connect(&socket).expect("the daemon takes a connection");
    let mut reading = BufReader::new(asking.try_clone().expect("the connection read too"));
    let asked = move |ask: Value| -> Value {
        writeln!(asking, "{ask}").expect("the ask is sent");
        let mut line = String::new();
        reading.read_line(&mut line).expect("an answer");
        serde_json::from_str(&line).expect("an answer in JSON")
    };
    (asked, folder)
}

#[test]
fn a_star_and_a_search_asked_on_the_socket_are_answered_from_the_loops_realm() {
    let (mut asked, folder) = daemon("asked", crate::contract::inputs);
    let starred = asked(json!({"id": "star", "ask": "favourite", "address": "REEF02"}));
    assert_eq!(
        starred["favourite"], "REEF02",
        "the star is taken: {starred}"
    );
    let found = asked(json!({"id": "find", "ask": "search", "place": "cells",
        "words": "survey"}));
    assert_eq!(
        found["keys"],
        json!(["row:cells:cell:REEF02"]),
        "the loop answers the search from its realm: {found}"
    );
    assert_eq!(
        found["rows"]["row:cells:cell:REEF02"]["held"]["favourite"], true,
        "and the row it finds says the star just given: {found}"
    );
    let named = asked(json!({"id": "name", "ask": "named", "network": "repo.kelp"}));
    assert_eq!(
        (&named["network"], &named["place"]),
        (&json!("repo.kelp"), &json!("network/repo.kelp")),
        "and a network's name with the place of its page: {named}"
    );
    let unnamed = asked(json!({"id": "none", "ask": "named", "network": "no.such"}));
    assert_eq!(
        (unnamed.get("network"), unnamed.get("error")),
        (Some(&Value::Null), None),
        "a name no network goes by is answered as none, and as no error: {unnamed}"
    );
    let _ = std::fs::remove_dir_all(&folder);
}

#[test]
fn a_watch_that_never_came_to_be_held_stops_counting() {
    let watching = Watching::of(TIDES);
    let now = Instant::now();
    asking(&watching, &["row"], &["tides"], now);
    assert_eq!(
        watched(&watching, &[], &[], now + ARRIVES_WITHIN).0,
        Vec::<String>::new(),
        "a connection that hung up before its watch was held keeps nothing made"
    );
}

#[test]
fn keys_and_a_kind_of_one_record_are_watched_as_keys() {
    let watching = Watching::of(TIDES);
    let now = Instant::now();
    let names = asking(&watching, &["summary", "recent"], &["tides"], now);
    assert_eq!(
        names,
        ["summary:tides"],
        "a kind with one record in a place is made as that key"
    );
    let keys = owned(&["drawer:tide:dory", "drawer:agent:X"]);
    let by_key = Wanted {
        kinds: &[],
        keys: Some(&keys),
        places: None,
        watching: true,
    };
    assert_eq!(
        watching.asked(&by_key, now),
        ["drawer:tide:dory"],
        "a key watched is asked of the loop where these make it"
    );
    watching.begun(&by_key);
    holding(&watching, &["summary", "recent"], &["tides"]);
    assert_eq!(
        watched(
            &watching,
            &[("summary", "tides")],
            &["drawer:tide:dory", "drawer:agent:X"],
            now
        ),
        (vec![], owned(&["drawer:tide:dory", "summary:tides"])),
        "each is made while daemon-serve says it's watched"
    );
    let got = Wanted {
        kinds: &[],
        keys: Some(&keys),
        places: None,
        watching: false,
    };
    assert!(
        watching.asked(&got, now).is_empty(),
        "a get watches nothing, so nothing is made for it"
    );
}

#[test]
fn a_watch_beginning_waits_for_the_loop_to_make_what_it_names() {
    let watching = Arc::new(Watching::of(TIDES));
    let names = asking(&watching, &["row"], &["tides"], Instant::now());
    let began = Instant::now();
    watching.wait(&names, Duration::from_millis(20));
    assert!(
        began.elapsed() >= Duration::from_millis(20),
        "unmade, it waits its whole moment and no longer"
    );
    let loops = Arc::clone(&watching);
    let making = thread::spawn(move || {
        let watched = loops.watched_by(|_, _| false, &BTreeSet::new(), Instant::now());
        loops.made(&watched);
    });
    watching.wait(&names, Duration::from_secs(30));
    making.join().expect("the making ends");
    let began = Instant::now();
    watching.wait(&names, Duration::from_secs(30));
    assert!(
        began.elapsed() < Duration::from_secs(10),
        "once made, a watch of it is answered at once"
    );
}
