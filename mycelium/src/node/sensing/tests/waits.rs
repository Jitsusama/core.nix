//! The node's waits on what a cell senses, each a case of `super`:
//! how many a session or the person may hold at once, and what
//! answers one, moved here whole from `../../sensing.rs`.

use super::*;

#[tokio::test(start_paused = true)]
async fn the_persons_waits_on_a_cells_tray_are_counted_apart_from_the_cells_own() {
    use crate::wire::Response;
    let dir = tempfile::tempdir().expect("a temporary folder");
    let mut shared = sensing_node(dir.path());
    let (open, _) = Open::read(shared.sensing.file.as_deref(), &shared.runs.declarers);
    let one = (58, 500);
    runs_pi(dir.path(), one, "aaaaaa", "HOME=/home/jsama\0");
    runs_in(dir.path(), 70, TERMINAL);
    let mine = format!("{TERN}/12");
    let store = &shared.store;
    store.start_here("aaaaaa", presence("AAAAAA", Some(one), &[&mine]), true);
    shared.gather_senses_once(&open).await;
    let read = shared.sensing.tray.seq();
    let wait = |shared: &Shared<Memory>| {
        let shared = shared.clone();
        tokio::spawn(async move { shared.sensed_within("AAAAAA".to_owned(), read, 30).await })
    };
    // A realm other than a fixture's, so the call names the node's.
    shared.realm = "other".to_owned();
    let mut person = shared.clone();
    (person.client, person.client_started) = (Some(70), None);
    (shared.client, shared.client_started) = (Some(one.0), Some(one.1));
    let mut waits: Vec<_> = (0..4).map(|_| wait(&person)).collect();
    settled().await;
    assert!(
        waits.iter().all(|waiting| !waiting.is_finished()),
        "the person's look waits for the cell's record to move, as the cell's own does"
    );
    let fifth = tokio::time::timeout(Duration::from_secs(1), wait(&person)).await;
    let Ok(Ok(Err(why))) = fifth else {
        panic!("one ask more than the person may wait by on a cell is refused: {fifth:?}");
    };
    assert!(why.contains("the person's own login wait already"), "{why}");
    assert!(
        why.contains("`mycelium --realm other sensed --cell AAAAAA`, reads at once"),
        "and it names the read that answers at once, in the node's realm: {why}"
    );
    waits.push(wait(&shared));
    settled().await;
    assert!(
        waits.iter().all(|waiting| !waiting.is_finished()),
        "and the person's waits take none of the places the cell waits by"
    );
    let line = json!({"unit": mine, "fields": {"draft": "no"}});
    let found = shared.sensing.tray.found("changes", &[line], 2_000);
    assert_eq!(found.map(|found| found.moved), Ok(1));
    for waiting in waits {
        let answered = tokio::time::timeout(Duration::from_secs(1), waiting).await;
        let Ok(Ok(Ok(Response::Sensed(moved)))) = answered else {
            panic!("each wait is answered as the record moves: {answered:?}");
        };
        assert_eq!(moved[0]["told"][0]["unit"], json!(mine));
    }
}

// In a running node the ask that says a reader has what it was
// shown is a wait that finds nothing past its count and sits: its
// look as it arrives is what marks the record read.
#[tokio::test(start_paused = true)]
async fn a_wait_that_finds_nothing_says_its_cell_has_what_it_was_shown() {
    use crate::wire::Response;
    let dir = tempfile::tempdir().expect("a temporary folder");
    let receptors = Some(dir.path().join("receptors"));
    let mut shared = sensing_node_keeping(dir.path(), receptors);
    let (open, why) = Open::read(shared.sensing.file.as_deref(), &shared.runs.declarers);
    assert_eq!(why, None, "the node's table is taken");
    let one = (58, 500);
    runs_pi(dir.path(), one, "aaaaaa", "HOME=/home/jsama\0");
    let mine = format!("{TERN}/12");
    let store = &shared.store;
    store.start_here("aaaaaa", presence("AAAAAA", Some(one), &[&mine]), true);
    shared.gather_senses_once(&open).await;
    (shared.client, shared.client_started) = (Some(one.0), Some(one.1));
    let read = shared.sensed("AAAAAA".to_owned(), 0).await;
    let Ok(Response::Sensed(records)) = read else {
        panic!("the cell reads its senses: {read:?}");
    };
    let after = records[0]["seq"].as_u64().expect("a count");
    let rests_read = || {
        shared.sensing.tray.rest().expect("it rests");
        let rested = fs::read(dir.path().join("receptors/sensed.json")).expect("read");
        let rested: Value = serde_json::from_slice(&rested).expect("an object");
        rested["records"][0]["read"].clone()
    };
    assert_eq!(
        rests_read(),
        json!(false),
        "what rests holds the record as one shown and not yet read"
    );
    let waiting = {
        let shared = shared.clone();
        tokio::spawn(async move { shared.sensed_within("AAAAAA".to_owned(), after, 30).await })
    };
    settled().await;
    assert!(!waiting.is_finished(), "nothing moved past its count");
    assert_eq!(
        rests_read(),
        json!(true),
        "the wait's look as it came marked the record read, which then rests so"
    );
    waiting.abort();
}

#[tokio::test(start_paused = true)]
async fn a_cell_that_waits_is_answered_once_a_record_of_its_own_moves() {
    use crate::wire::Response;
    let dir = tempfile::tempdir().expect("a temporary folder");
    let mut shared = sensing_node(dir.path());
    let (open, why) = Open::read(shared.sensing.file.as_deref(), &shared.runs.declarers);
    assert_eq!(why, None, "the node's table is taken");
    let (one, other) = ((58, 500), (62, 900));
    runs_pi(dir.path(), one, "aaaaaa", "HOME=/home/jsama\0");
    runs_pi(dir.path(), other, "bbbbbb", "HOME=/home/jsama\0");
    let (mine, theirs) = (format!("{TERN}/12"), format!("{TERN}/13"));
    let store = &shared.store;
    store.start_here("aaaaaa", presence("AAAAAA", Some(one), &[&mine]), true);
    store.start_here("bbbbbb", presence("BBBBBB", Some(other), &[&theirs]), true);
    shared.gather_senses_once(&open).await;
    (shared.client, shared.client_started) = (Some(one.0), Some(one.1));
    let read = shared.sensed("AAAAAA".to_owned(), 0).await;
    let Ok(Response::Sensed(records)) = read else {
        panic!("the cell reads its senses: {read:?}");
    };
    let after = records[0]["seq"].as_u64().expect("a count");
    let says = |unit: &str, at: i64| {
        let line = json!({"unit": unit, "fields": {"draft": "no"}});
        let found = shared.sensing.tray.found("changes", &[line], at);
        assert_eq!(found.map(|found| found.moved), Ok(1));
    };
    let waiting = {
        let shared = shared.clone();
        tokio::spawn(async move { shared.sensed_within("AAAAAA".to_owned(), after, 30).await })
    };
    settled().await;
    // Another cell's record moves while it waits, which wakes it to
    // look and tells it nothing.
    says(&theirs, 2_000);
    settled().await;
    assert!(
        !waiting.is_finished(),
        "a wait isn't answered by another cell's record moving"
    );
    says(&mine, 3_000);
    let within = Duration::from_secs(20);
    let answered = tokio::time::timeout(within, waiting).await;
    let Ok(Ok(Ok(Response::Sensed(moved)))) = answered else {
        panic!("the wait is answered as its own record moves: {answered:?}");
    };
    assert_eq!(moved.len(), 1);
    assert_eq!(moved[0]["told"][0]["unit"], json!(mine));
    let after = moved[0]["seq"].as_u64().expect("a count");
    for (asked, waited) in [(1, 1), (u32::MAX, 60 * 60)] {
        let began = tokio::time::Instant::now();
        assert_eq!(
            shared
                .sensed_within("AAAAAA".to_owned(), after, asked)
                .await,
            Ok(Response::Sensed(Vec::new())),
            "a wait nothing ends is answered with none"
        );
        assert_eq!(
            began.elapsed().as_secs(),
            waited,
            "once the time it asked for has passed, or an hour where it asked for more"
        );
    }
    let unheld = shared.sensed_within("BBBBBB".to_owned(), 0, 30).await;
    assert!(
        matches!(unheld, Ok(Response::Unheld(_))),
        "an asker that isn't the cell is told so at once: {unheld:?}"
    );
}

// A row of 11 December 2026: a room's cell was told its sense was
// taken, the machine that made the room shut its unit a second
// on, and the cell, waiting, heard nothing of it.
#[tokio::test(start_paused = true)]
async fn a_wait_is_answered_once_the_maker_shuts_a_unit_it_took() {
    use crate::wire::Response;
    let dir = tempfile::tempdir().expect("a temporary folder");
    let mut shared = sensing_node(dir.path());
    let (open, why) = Open::read(shared.sensing.file.as_deref(), &shared.runs.declarers);
    assert_eq!(why, None, "the node's table is taken");
    let one = (58, 500);
    runs_pi(dir.path(), one, "aaaaaa", "HOME=/home/jsama\0");
    let mine = format!("{TERN}/12");
    let store = &shared.store;
    store.start_here("aaaaaa", presence("AAAAAA", Some(one), &[&mine]), true);
    shared.gather_senses_once(&open).await;
    (shared.client, shared.client_started) = (Some(one.0), Some(one.1));
    let read = shared.sensed("AAAAAA".to_owned(), 0).await;
    let Ok(Response::Sensed(records)) = read else {
        panic!("the cell reads its senses: {read:?}");
    };
    assert_eq!(records.len(), 1, "it reads its one sense: {records:?}");
    assert_eq!(records[0]["state"], json!("taken"), "it is told taken");
    let after = records[0]["seq"].as_u64().expect("a count");
    let waiting = {
        let shared = shared.clone();
        tokio::spawn(async move { shared.sensed_within("AAAAAA".to_owned(), after, 30).await })
    };
    settled().await;
    assert!(!waiting.is_finished(), "nothing moved past its count");

    let loosest = BTreeMap::from([(mine.clone(), Kind::None)]);
    let shut = std::slice::from_ref(&mine);
    assert!(
        shared.sensing.shut_by_maker("osprey", shut, &loosest),
        "the maker's word is kept"
    );
    settled().await;
    assert!(
        !waiting.is_finished(),
        "the maker's word is the node's to judge at its next gathering"
    );
    shared.gather_senses_once(&open).await;

    // The 20 s bound sits inside the wait's own 30, so a wait that
    // ends with no word is cut here and said as this panic.
    let answered = tokio::time::timeout(Duration::from_secs(20), waiting).await;
    let Ok(Ok(Ok(Response::Sensed(moved)))) = answered else {
        panic!("the wait is answered as its sense is refused: {answered:?}");
    };
    // The whole list is held, so a wait that also said the taken
    // record again, or anything more of the sense, would fail.
    let states: Vec<&Value> = moved.iter().map(|record| &record["state"]).collect();
    assert_eq!(
        states,
        [&json!("refused")],
        "a sense told taken and then refused is said refused to the cell that waits"
    );
    assert_eq!(
        moved[0]["shut"],
        json!(true),
        "as shut, since its maker may yet open it"
    );
}

// A row of 10 December 2026: a cell's senses were let go and
// taken again in one second while it waited, and its wait heard
// nothing of what moved in the hour after.
#[tokio::test(start_paused = true)]
async fn a_wait_hears_what_moves_after_its_cells_senses_are_taken_again() {
    use crate::wire::Response;
    let dir = tempfile::tempdir().expect("a temporary folder");
    let mut shared = sensing_node(dir.path());
    let (open, _) = Open::read(shared.sensing.file.as_deref(), &shared.runs.declarers);
    let one = (58, 500);
    runs_pi(dir.path(), one, "aaaaaa", "HOME=/home/jsama\0");
    let mine = format!("{TERN}/12");
    let store = &shared.store;
    store.start_here("aaaaaa", presence("AAAAAA", Some(one), &[&mine]), true);
    shared.gather_senses_once(&open).await;
    (shared.client, shared.client_started) = (Some(one.0), Some(one.1));
    let read = shared.sensed("AAAAAA".to_owned(), 0).await;
    let Ok(Response::Sensed(records)) = read else {
        panic!("the cell reads its senses: {read:?}");
    };
    let after = records[0]["seq"].as_u64().expect("a count");
    let wait = |after: u64| {
        let shared = shared.clone();
        tokio::spawn(async move { shared.sensed_within("AAAAAA".to_owned(), after, 3600).await })
    };
    let mut waiting = wait(after);
    settled().await;
    store.start_here("aaaaaa", presence("AAAAAA", Some(one), &[]), true);
    shared.gather_senses_once(&open).await;
    store.start_here("aaaaaa", presence("AAAAAA", Some(one), &[&mine]), true);
    shared.gather_senses_once(&open).await;
    settled().await;
    if waiting.is_finished() {
        // Its record taken anew may answer it, telling nothing
        // moved; its cell then waits again past it, as a cell does.
        let answered = waiting.await.expect("the wait ran");
        let Ok(Response::Sensed(anew)) = answered else {
            panic!("the wait is answered with records: {answered:?}");
        };
        let seqs = anew.iter().filter_map(|record| record["seq"].as_u64());
        waiting = wait(seqs.max().unwrap_or(after));
        settled().await;
    }
    assert!(!waiting.is_finished(), "nothing has moved yet");
    let line = json!({"unit": mine, "fields": {"draft": "no"}});
    let found = shared.sensing.tray.found("changes", &[line], 2_000);
    assert_eq!(found.map(|found| found.moved), Ok(1));
    let answered = tokio::time::timeout(Duration::from_secs(20), waiting).await;
    let Ok(Ok(Ok(Response::Sensed(moved)))) = answered else {
        panic!("the wait is answered as its record moves: {answered:?}");
    };
    assert_eq!(moved[0]["told"][0]["unit"], json!(mine));
}

#[tokio::test(start_paused = true)]
async fn a_wait_open_as_a_node_starts_again_is_answered_only_past_its_count() {
    use crate::wire::Response;
    let dir = tempfile::tempdir().expect("a temporary folder");
    let receptors = dir.path().join("receptors");
    let (one, mine) = ((58, 500), format!("{TERN}/12"));
    runs_pi(dir.path(), one, "aaaaaa", "HOME=/home/jsama\0");
    let started = || {
        let shared = sensing_node_keeping(dir.path(), Some(receptors.clone()));
        let store = &shared.store;
        store.start_here("aaaaaa", presence("AAAAAA", Some(one), &[&mine]), true);
        shared
    };
    let shared = started();
    let (open, _) = Open::read(shared.sensing.file.as_deref(), &shared.runs.declarers);
    shared.gather_senses_once(&open).await;
    let before = shared.sensing.tray.seq();
    let line = json!({"unit": mine, "fields": {"draft": "no"}});
    // Said as of now, as a gathering reads the clock, so the
    // change is still held when the node that starts gathers.
    let now = jiff::Timestamp::now().as_millisecond();
    let found = shared.sensing.tray.found("changes", &[line], now);
    assert_eq!(found.map(|found| found.moved), Ok(1));
    let told = shared.sensing.tray.seq();
    assert!(told > before, "the cell's record moved");
    let read = shared
        .sensing
        .tray
        .of("aaaaaa", "AAAAAA", before, Proof::Alone);
    assert_eq!(read.len(), 1, "which the cell read");
    let on = shared
        .sensing
        .tray
        .of("aaaaaa", "AAAAAA", told, Proof::Alone);
    assert_eq!(on, [json!(null); 0], "and it asked on past it");
    shared.sensing.tray.rest().expect("it rests");

    // The node starts again, and the cell asks before its sense
    // is gathered: once having read the move, and once behind it.
    let mut again = started();
    (again.client, again.client_started) = (Some(one.0), Some(one.1));
    let wait = |after: u64| {
        let shared = again.clone();
        tokio::spawn(async move { shared.sensed_within("AAAAAA".to_owned(), after, 30).await })
    };
    let (behind, read) = (wait(before), wait(told));
    settled().await;
    assert!(
        !behind.is_finished() && !read.is_finished(),
        "no sense of the cell's is held yet, so both wait"
    );
    again.gather_senses_once(&open).await;
    let answered = tokio::time::timeout(Duration::from_secs(1), behind).await;
    let Ok(Ok(Ok(Response::Sensed(moved)))) = answered else {
        panic!("a wait behind its record is answered as the record is held: {answered:?}");
    };
    assert_eq!(
        (&moved[0]["seq"], &moved[0]["told"][0]["unit"]),
        (&json!(told), &json!(mine)),
        "at the count it moved at, told of its change as it was: {moved:?}"
    );
    settled().await;
    assert!(
        !read.is_finished(),
        "and a wait that read the record is told nothing by the node's start"
    );
}

#[tokio::test(start_paused = true)]
async fn a_session_waits_by_a_few_asks_at_once_and_a_wait_left_is_counted_no_longer() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let mut shared = sensing_node(dir.path());
    let (open, _) = Open::read(shared.sensing.file.as_deref(), &shared.runs.declarers);
    let (one, other) = ((58, 500), (62, 900));
    runs_pi(dir.path(), one, "aaaaaa", "HOME=/home/jsama\0");
    runs_pi(dir.path(), other, "bbbbbb", "HOME=/home/jsama\0");
    let (mine, theirs) = (format!("{TERN}/12"), format!("{TERN}/13"));
    let store = &shared.store;
    store.start_here("aaaaaa", presence("AAAAAA", Some(one), &[&mine]), true);
    store.start_here("bbbbbb", presence("BBBBBB", Some(other), &[&theirs]), true);
    shared.gather_senses_once(&open).await;
    (shared.client, shared.client_started) = (Some(one.0), Some(one.1));
    // A realm other than a fixture's, so the call names the node's.
    shared.realm = "other".to_owned();
    // It has read all there is, so each of its asks waits.
    let read = shared.sensing.tray.seq();
    let wait = |shared: &Shared<Memory>, cell: &'static str| {
        let shared = shared.clone();
        tokio::spawn(async move { shared.sensed_within(cell.to_owned(), read, 30).await })
    };
    let refused = |fifth: tokio::task::JoinHandle<crate::wire::Reply>| async {
        match tokio::time::timeout(Duration::from_secs(1), fifth).await {
            Ok(Ok(Err(why))) => why,
            other => panic!("one ask more than a session may wait by is refused: {other:?}"),
        }
    };
    let mut waits: Vec<_> = (0..4).map(|_| wait(&shared, "AAAAAA")).collect();
    settled().await;
    assert!(
        waits.iter().all(|waiting| !waiting.is_finished()),
        "four asks of one session wait at once"
    );
    let why = refused(wait(&shared, "AAAAAA")).await;
    assert!(why.contains("this session wait already"), "{why}");
    assert!(
        why.contains("`mycelium --realm other sensed --cell AAAAAA`, reads at once"),
        "and it names the read that answers at once, in the node's realm: {why}"
    );
    let mut theirs = shared.clone();
    (theirs.client, theirs.client_started) = (Some(other.0), Some(other.1));
    let another = wait(&theirs, "BBBBBB");
    settled().await;
    assert!(
        !another.is_finished(),
        "the count is each session's own, so another's ask still waits"
    );
    // One asker leaves, which gives back its one place and no more.
    waits.pop().expect("a wait").abort();
    settled().await;
    waits.push(wait(&shared, "AAAAAA"));
    settled().await;
    assert!(
        waits.iter().all(|waiting| !waiting.is_finished()),
        "a wait whose asker left is counted no longer"
    );
    let why = refused(wait(&shared, "AAAAAA")).await;
    assert!(why.contains("wait already"), "{why}");
}

#[tokio::test(start_paused = true)]
async fn a_wait_is_told_nothing_of_a_cell_that_takes_its_address_after_it() {
    use crate::wire::Response;
    let dir = tempfile::tempdir().expect("a temporary folder");
    let mut shared = sensing_node(dir.path());
    let (open, _) = Open::read(shared.sensing.file.as_deref(), &shared.runs.declarers);
    let (one, other) = ((58, 500), (62, 900));
    runs_pi(dir.path(), one, "aaaaaa", "HOME=/home/jsama\0");
    runs_pi(dir.path(), other, "cccccc", "HOME=/home/jsama\0");
    let mine = format!("{TERN}/12");
    let store = &shared.store;
    store.start_here("aaaaaa", presence("AAAAAA", Some(one), &[&mine]), true);
    shared.gather_senses_once(&open).await;
    (shared.client, shared.client_started) = (Some(one.0), Some(one.1));
    let read = shared.sensing.tray.seq();
    let waiting = {
        let shared = shared.clone();
        tokio::spawn(async move { shared.sensed_within("AAAAAA".to_owned(), read, 30).await })
    };
    settled().await;
    // Its session ends, and another's takes the address and senses
    // the same change, which then moves.
    let mut taken = presence("AAAAAA", Some(other), &[&mine]);
    taken["session"] = json!("cccccc");
    store.start_here("aaaaaa", presence("AAAAAA", Some(one), &[&mine]), false);
    store.start_here("cccccc", taken, true);
    shared.gather_senses_once(&open).await;
    let line = json!({"unit": mine, "fields": {"draft": "no"}});
    let found = shared.sensing.tray.found("changes", &[line], 2_000);
    assert_eq!(found.map(|found| found.moved), Ok(1));
    let mut theirs = shared.clone();
    (theirs.client, theirs.client_started) = (Some(other.0), Some(other.1));
    let told = theirs.sensed("AAAAAA".to_owned(), read).await;
    let Ok(Response::Sensed(told)) = told else {
        panic!("the cell that took the address reads its own: {told:?}");
    };
    assert_eq!(told.len(), 1, "which is told the change moved");
    settled().await;
    assert!(
        !waiting.is_finished(),
        "the wait was proved for the session before, so it is told nothing of it"
    );
    let answered = tokio::time::timeout(Duration::from_secs(31), waiting).await;
    assert!(
        matches!(&answered, Ok(Ok(Ok(Response::Sensed(none)))) if none.is_empty()),
        "and ends with none once its time has passed: {answered:?}"
    );
}

#[tokio::test(start_paused = true)]
async fn a_node_holds_a_wait_open_until_a_record_moves_or_its_asker_hangs_up() {
    use tokio::io::{AsyncBufReadExt as _, AsyncWriteExt as _, BufReader};
    use tokio::net::UnixStream;
    let dir = tempfile::tempdir().expect("a temporary folder");
    let shared = sensing_node(dir.path());
    let (open, _) = Open::read(shared.sensing.file.as_deref(), &shared.runs.declarers);
    // The node is told who asks by the socket, which here is this
    // test's own process.
    let me = (i32::try_from(std::process::id()).expect("a process"), 500);
    runs_pi(dir.path(), me, "aaaaaa", "HOME=/home/jsama\0");
    let mine = format!("{TERN}/12");
    let store = &shared.store;
    store.start_here("aaaaaa", presence("AAAAAA", Some(me), &[&mine]), true);
    shared.gather_senses_once(&open).await;
    let asked = |after: u64| {
        let (ours, nodes) = UnixStream::pair().expect("a pair of sockets");
        let served = tokio::spawn(crate::node::serve(nodes, shared.clone()));
        let (reading, mut writing) = ours.into_split();
        let ask = json!({"SensedWithin": {"cell": "AAAAAA", "after": after, "within": 30}});
        async move {
            let ask = format!("{ask}\n");
            writing.write_all(ask.as_bytes()).await.expect("it asks");
            (BufReader::new(reading).lines(), writing, served)
        }
    };
    let soon = Duration::from_secs(1);
    let read = shared.sensing.tray.seq();
    let (mut answers, asking, served) = asked(read).await;
    let early = tokio::time::timeout(soon, answers.next_line()).await;
    assert!(
        early.is_err(),
        "nothing is answered while nothing moved: {early:?}"
    );
    let line = json!({"unit": mine, "fields": {"draft": "no"}});
    let found = shared.sensing.tray.found("changes", &[line], 2_000);
    assert_eq!(found.map(|found| found.moved), Ok(1));
    let answer = tokio::time::timeout(soon, answers.next_line()).await;
    let Ok(Ok(Some(answer))) = answer else {
        panic!("the wait is answered as the record moves: {answer:?}");
    };
    let answer: Value = serde_json::from_str(&answer).expect("an answer");
    let record = &answer["Ok"]["Sensed"][0];
    assert_eq!(record["told"][0]["unit"], json!(mine));
    let read = record["seq"].as_u64().expect("a count");
    let (answers_again, asking_again, served_again) = asked(read).await;
    settled().await;
    assert!(
        !served_again.is_finished(),
        "an ask after that count waits as the first did"
    );
    // Its asker hangs up long before the time it asked for.
    drop((answers, asking, answers_again, asking_again));
    for served in [served, served_again] {
        let ended = tokio::time::timeout(soon, served).await;
        assert!(
            matches!(ended, Ok(Ok(()))),
            "an asker that is answered or hangs up is served no longer: {ended:?}"
        );
    }
}
