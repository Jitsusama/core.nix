//! The sessions held here that another machine's link says live
//! there, as the node's record of each says them.
//!
//! A lead's word of 9 December 2026: a session parked or living here
//! that a far machine's word keeps saying lives there is one session
//! held twice, and nothing said so. Each link's end says the sessions
//! it holds so ([`crate::link::carried`]), and the node's record of
//! each names the far machines, least first. What a link said goes
//! with it, as where another link takes its place. Time stands still
//! in each but for what the test waits on.

use super::carried::{carried, node, said};
use super::*;

/// The machines the node's record of each session here says hold it
/// twice, by session, of those that say any, after a judgement begun
/// now.
async fn held_twice(shared: &Shared<Memory>) -> BTreeMap<String, Value> {
    loop {
        if let Some(judging) = shared.judge_sessions_apart() {
            judging.await.expect("the judgement ends");
            break;
        }
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
    on_record(shared)
}

/// The machines the node's record of each session here says hold it
/// twice, by session, of those that say any, as it stands now.
fn on_record(shared: &Shared<Memory>) -> BTreeMap<String, Value> {
    let sessions = shared.lock().state.sessions();
    (sessions.iter())
        .map(|session| serde_json::to_value(session).expect("a session is written"))
        .filter_map(|record| {
            let twice = record.get("twice")?.clone();
            Some((record["id"].as_str()?.to_owned(), twice))
        })
        .collect()
}

/// Waits, judging again each tenth of a second, until the node's
/// record says `wanted` held twice, for as long as `within`: what it
/// said last.
async fn held_twice_comes_to(
    shared: &Shared<Memory>,
    wanted: &BTreeMap<String, Value>,
    within: Duration,
) -> BTreeMap<String, Value> {
    let until = tokio::time::Instant::now() + within;
    loop {
        let held = held_twice(shared).await;
        if held == *wanted || tokio::time::Instant::now() >= until {
            return held;
        }
        tokio::time::sleep(Duration::from_millis(100)).await;
    }
}

/// Waits, asking no judgement, until the node's record says `wanted`
/// held twice, for as long as [`PATIENCE`]: what it said last.
async fn on_record_comes_to(
    shared: &Shared<Memory>,
    wanted: &BTreeMap<String, Value>,
) -> BTreeMap<String, Value> {
    let until = tokio::time::Instant::now() + PATIENCE;
    loop {
        let held = on_record(shared);
        if held == *wanted || tokio::time::Instant::now() >= until {
            return held;
        }
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
}

/// Skiff's node, on realm `work`, holding two sessions living here,
/// `lane-7` and `lane-8`.
fn skiff_holding(dir: &Path) -> Shared<Memory> {
    let shared = node(dir);
    for (id, address) in [("lane-7", "LANE7"), ("lane-8", "LANE8")] {
        let body = json!({"session": id, "addresses": [address], "groups": [],
                          "busy": false, "state": "listening",
                          "at": jiff::Timestamp::now().to_string()});
        shared.store.start_here(id, body, true);
    }
    shared
}

/// The machine the node's record says holds session `id`, if it
/// holds one by that id.
fn held_on(shared: &Shared<Memory>, id: &str) -> Option<String> {
    (shared.lock().state.sessions().iter())
        .find(|session| session.id == id)
        .map(|session| session.machine.clone())
}

/// Each of `ids` held twice by the machines `machines` names.
fn twice_by(ids: &[&str], machines: &[&str]) -> BTreeMap<String, Value> {
    (ids.iter())
        .map(|id| ((*id).to_owned(), json!(machines)))
        .collect()
}

/// A link skiff's node keeps in its own process to kestrel, whose far
/// end, played here, says `lane` lives there. Dropped, it ends.
fn kept_link_saying(
    shared: &Shared<Memory>,
    dir: &Path,
    lane: &str,
) -> tokio::task::JoinHandle<()> {
    let there: link::starts::There = Arc::new(|_: &str, words: &[String]| words.to_vec());
    let starting = Starting {
        asking: Some(Asking::Kept(shared.asks.clone(), there)),
        ..starting_in(dir)
    };
    let (near, far) = tokio::io::duplex(1 << 16);
    let store = shared.store.clone();
    let near_end = tokio::spawn(async move {
        let skiff = Realm {
            name: "work".to_owned(),
            machine: "skiff".to_owned(),
        };
        let _ = link::run(store, &skiff, piped(near), None, Some(starting)).await;
    });
    let lane = lane.to_owned();
    tokio::spawn(async move {
        let _near_end = AbortOnDrop(near_end);
        let (reading, mut writing) = tokio::io::split(far);
        let kestrel = Realm {
            name: "work".to_owned(),
            machine: "kestrel".to_owned(),
        };
        let words = [
            link::Frame::Hello(kestrel.hello()),
            link::Frame::Have {
                messages: Vec::new(),
                living: None,
            },
            link::Frame::Presence {
                session: lane.clone(),
                body: json!({"session": lane}),
                leases: None,
                held: None,
                started_by: None,
                held_before: Vec::new(),
                returning: None,
            },
        ];
        for word in words {
            let mut framed = serde_json::to_vec(&word).expect("a frame is written");
            framed.push(b'\n');
            writing
                .write_all(&framed)
                .await
                .expect("skiff's end reads it");
        }
        // Kestrel's end takes all it is sent and says nothing more.
        let mut lines = BufReader::new(reading).lines();
        while let Ok(Some(_)) = lines.next_line().await {}
    })
}

/// Ends the task it holds as it is dropped.
struct AbortOnDrop(tokio::task::JoinHandle<()>);

impl Drop for AbortOnDrop {
    fn drop(&mut self) {
        self.0.abort();
    }
}

// A test lead's row of 10 December 2026: what a link says held twice
// wakes a judgement of its own, as the node runs, with nothing else
// to wake one and nobody asking.
#[tokio::test(start_paused = true)]
async fn what_a_link_says_held_twice_the_record_says_with_nothing_else_to_wake_it() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let shared = skiff_holding(dir.path());
    let _judging = AbortOnDrop(tokio::spawn(shared.clone().judge_on_twice()));
    let carry = json!({"Carry": {"machine": "kestrel", "reopens": true}});
    let (_lines, mut writing) = carried(&shared, &carry).await;
    said(&mut writing, &json!({"twice": ["lane-7"]})).await;

    let seven = twice_by(&["lane-7"], &["kestrel"]);
    let held = on_record_comes_to(&shared, &seven).await;
    assert_eq!(held, seven, "lane-7 held twice by kestrel");
}

// A test lead's row of 10 December 2026: what a link no longer says
// held twice leaves the record by the same judging, with nothing
// else to wake one and nobody asking.
#[tokio::test(start_paused = true)]
async fn what_a_link_no_longer_says_held_twice_leaves_the_record_with_nothing_else_to_wake_it() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let shared = skiff_holding(dir.path());
    let _judging = AbortOnDrop(tokio::spawn(shared.clone().judge_on_twice()));
    let carry = json!({"Carry": {"machine": "kestrel", "reopens": true}});
    let (_lines, mut writing) = carried(&shared, &carry).await;
    said(&mut writing, &json!({"twice": ["lane-7", "lane-8"]})).await;
    let both = twice_by(&["lane-7", "lane-8"], &["kestrel"]);
    let held = on_record_comes_to(&shared, &both).await;
    assert_eq!(held, both, "lane-7 and lane-8 held twice by kestrel");

    said(&mut writing, &json!({"twice": ["lane-8"]})).await;
    let eight = twice_by(&["lane-8"], &["kestrel"]);
    let held = on_record_comes_to(&shared, &eight).await;
    assert_eq!(held, eight, "lane-7 no longer held twice, lane-8 still");
}

// A test lead's row of 10 December 2026: the node's judging of twice
// watches from the moment it is made, as the node's loop did from
// before it began, so a word a link says before that judging first
// runs is judged all the same.
#[tokio::test(start_paused = true)]
async fn what_a_link_says_held_twice_before_the_judging_first_runs_the_record_says() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let shared = skiff_holding(dir.path());
    let judging = shared.clone().judge_on_twice();
    let carry = json!({"Carry": {"machine": "kestrel", "reopens": true}});
    let (_lines, mut writing) = carried(&shared, &carry).await;
    said(&mut writing, &json!({"twice": ["lane-7"]})).await;
    let until = tokio::time::Instant::now() + PATIENCE;
    while !shared.asks.twice().contains_key("lane-7") && tokio::time::Instant::now() < until {
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
    assert!(
        shared.asks.twice().contains_key("lane-7"),
        "kestrel's link says lane-7 held twice before the judging runs"
    );

    let _judging = AbortOnDrop(tokio::spawn(judging));
    let seven = twice_by(&["lane-7"], &["kestrel"]);
    let held = on_record_comes_to(&shared, &seven).await;
    assert_eq!(held, seven, "lane-7 held twice by kestrel, said first");
}

// A test lead's row of 10 December 2026, on the case before: two words
// a link says before the judging first runs, the second taking back
// half of the first, are judged as the last alone.
#[tokio::test(start_paused = true)]
async fn two_words_said_before_the_judging_first_runs_are_judged_as_the_last() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let shared = skiff_holding(dir.path());
    let judging = shared.clone().judge_on_twice();
    let carry = json!({"Carry": {"machine": "kestrel", "reopens": true}});
    let (_lines, mut writing) = carried(&shared, &carry).await;
    said(&mut writing, &json!({"twice": ["lane-7", "lane-8"]})).await;
    said(&mut writing, &json!({"twice": ["lane-8"]})).await;
    let said_now = || shared.asks.twice().into_keys().collect::<Vec<String>>();
    let until = tokio::time::Instant::now() + PATIENCE;
    while said_now() != ["lane-8"] && tokio::time::Instant::now() < until {
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
    let said_last = said_now();
    assert_eq!(said_last, ["lane-8"], "kestrel's link says lane-8 alone");
    assert!(on_record(&shared).is_empty(), "nothing judged it yet");

    let _judging = AbortOnDrop(tokio::spawn(judging));
    let eight = twice_by(&["lane-8"], &["kestrel"]);
    let held = on_record_comes_to(&shared, &eight).await;
    assert_eq!(held, eight, "lane-8 held twice by kestrel, lane-7 not");
}

#[tokio::test(start_paused = true)]
async fn what_a_dialled_link_says_held_twice_the_record_says_until_the_link_goes() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let shared = skiff_holding(dir.path());
    let carry = json!({"Carry": {"machine": "kestrel", "reopens": true}});
    let (lines, mut writing) = carried(&shared, &carry).await;
    said(&mut writing, &json!({"twice": ["lane-7", "lane-8"]})).await;

    let both = twice_by(&["lane-7", "lane-8"], &["kestrel"]);
    let held = held_twice_comes_to(&shared, &both, PATIENCE).await;
    assert_eq!(
        held, both,
        "each session the link said, held twice by kestrel"
    );

    said(&mut writing, &json!({"twice": ["lane-8"]})).await;
    let one = twice_by(&["lane-8"], &["kestrel"]);
    let held = held_twice_comes_to(&shared, &one, PATIENCE).await;
    assert_eq!(
        held, one,
        "the set said last stands in place of the one before"
    );

    drop((lines, writing));
    let none = BTreeMap::new();
    let held = held_twice_comes_to(&shared, &none, PATIENCE).await;
    assert_eq!(held, none, "what the link said goes with it");
}

// A test lead's row of 10 December 2026: a link's word names what
// it likes, and the record says it only of sessions held here.
#[tokio::test(start_paused = true)]
async fn a_session_a_link_says_held_twice_that_isnt_held_here_is_on_no_record() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let shared = skiff_holding(dir.path());
    let carry = json!({"Carry": {"machine": "kestrel", "reopens": true}});
    let (_lines, mut writing) = carried(&shared, &carry).await;
    said(&mut writing, &json!({"twice": ["lane-7", "lane-9"]})).await;

    let seven = twice_by(&["lane-7"], &["kestrel"]);
    let held = held_twice_comes_to(&shared, &seven, PATIENCE).await;
    assert_eq!(held, seven, "lane-7 alone, since skiff holds no lane-9");
    assert_eq!(
        shared.asks.twice().remove("lane-9"),
        Some(vec!["kestrel".to_owned()]),
        "though the link's word of it is kept as it was said"
    );
}

// A test lead's row of 10 December 2026, beside the case before: a
// session this node holds by another machine's word alone isn't held
// here, so a link's word of it is on no record either.
#[tokio::test(start_paused = true)]
async fn a_session_held_here_by_another_machines_word_alone_is_on_no_record() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let shared = skiff_holding(dir.path());
    let wren = json!({"session": "lane-9", "addresses": ["LANE9"], "groups": [],
                      "busy": false, "state": "listening",
                      "at": jiff::Timestamp::now().to_string()});
    shared.store.start_elsewhere("lane-9", "wren", wren);
    let carry = json!({"Carry": {"machine": "kestrel", "reopens": true}});
    let (_lines, mut writing) = carried(&shared, &carry).await;
    said(&mut writing, &json!({"twice": ["lane-7", "lane-9"]})).await;

    let seven = twice_by(&["lane-7"], &["kestrel"]);
    let held = held_twice_comes_to(&shared, &seven, PATIENCE).await;
    assert_eq!(held, seven, "lane-7 alone, since lane-9 is wren's");
    assert_eq!(
        held_on(&shared, "lane-9").as_deref(),
        Some("wren"),
        "though skiff's record holds lane-9, as wren's"
    );
}

// A test lead's row of 10 December 2026, on the case before: a
// session held here and twice that comes to be another machine's
// leaves the record at the next judgement.
#[tokio::test(start_paused = true)]
async fn a_session_held_twice_that_comes_to_be_another_machines_leaves_the_record() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let shared = skiff_holding(dir.path());
    let carry = json!({"Carry": {"machine": "kestrel", "reopens": true}});
    let (_lines, mut writing) = carried(&shared, &carry).await;
    said(&mut writing, &json!({"twice": ["lane-7"]})).await;
    let seven = twice_by(&["lane-7"], &["kestrel"]);
    let held = held_twice_comes_to(&shared, &seven, PATIENCE).await;
    assert_eq!(held, seven, "lane-7 held here, and twice by kestrel");

    let wren = json!({"session": "lane-7", "addresses": ["LANE7"], "groups": [],
                      "busy": false, "state": "listening",
                      "at": jiff::Timestamp::now().to_string()});
    shared.store.start_elsewhere("lane-7", "wren", wren);
    let none = BTreeMap::new();
    let held = held_twice_comes_to(&shared, &none, PATIENCE).await;
    assert_eq!(held, none, "lane-7 is wren's now, so held twice nowhere");
    assert_eq!(
        held_on(&shared, "lane-7").as_deref(),
        Some("wren"),
        "for the record still holds lane-7, and as wren's"
    );
    assert_eq!(
        shared.asks.twice().remove("lane-7"),
        Some(vec!["kestrel".to_owned()]),
        "though the link's word of it stands as it was said"
    );
}

#[tokio::test(start_paused = true)]
async fn a_link_that_takes_the_place_of_another_to_its_machine_takes_its_word_with_it() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let shared = skiff_holding(dir.path());
    let first = kept_link_saying(&shared, dir.path(), "lane-7");

    // Past the while a link waits on a far word moving between machines.
    let seven = twice_by(&["lane-7"], &["kestrel"]);
    let held = held_twice_comes_to(&shared, &seven, Duration::from_secs(120)).await;
    assert_eq!(held, seven, "the first link's word, once its while is past");

    let second = kept_link_saying(&shared, dir.path(), "lane-8");
    let eight = twice_by(&["lane-8"], &["kestrel"]);
    let held = held_twice_comes_to(&shared, &eight, Duration::from_secs(120)).await;
    assert_eq!(
        held, eight,
        "the link that took the first's place says its own word, and the first's went"
    );
    drop((first, second));
}
