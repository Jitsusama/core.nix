//! The node's parked cells, each a case of `super`: what a cell parked
//! by its pi host keeps of its senses, at which fence, and when what it
//! senses wakes it, the first six moved here whole from
//! `../../sensing.rs`.

use super::*;

mod late;
mod made_by_another;

/// Past the longest a wake is put off by its draw, by one turn of the
/// gathering.
const PAST_A_DRAW: Duration = rousing::DRAWN_WITHIN.saturating_add(GATHERED_EVERY);

/// With [`PAST_A_DRAW`] before it, past the least time between two
/// wakes of a cell, by one turn of the gathering.
const PAST_WOKEN_APART_AFTER_A_DRAW: Duration =
    rousing::WOKEN_APART.saturating_sub(rousing::DRAWN_WITHIN);

/// Past the least time between two wakes and the longest draw, by one
/// turn of the gathering.
const PAST_A_SECOND_WAKE: Duration = rousing::WOKEN_APART.saturating_add(PAST_A_DRAW);

/// A case's gathering, let go however the case ends.
struct Gathering(tokio::task::JoinHandle<()>);

impl Drop for Gathering {
    fn drop(&mut self) {
        self.0.abort();
    }
}

/// The presence of CCCCCC running in `host`, the pi host keyed
/// `work-background`, with no fence of its own said, sensing `said`.
fn running_under_the_host(host: (i32, u64), said: &[&str]) -> Value {
    let mut running = presence("CCCCCC", Some(host), said);
    running["owner"]["host"] = json!("work-background");
    running["fence"] = json!("none");
    running
}

/// The presence of the cell `address` parked by the pi host keyed
/// `key`, as the harness rewrites one at its park: its process,
/// `owner`, gone, its senses `said` kept, and its wake file the
/// one the host keeps for it under `dir`, as the park's marker
/// in the node's folder of them says. The wake file.
fn parked_by_host(dir: &Path, address: &str, key: &str, said: &[&str]) -> (Value, PathBuf) {
    let session = address.to_ascii_lowercase();
    let mut folder = dir.to_owned();
    for part in ["host-engine", key, &session] {
        folder.push(part);
        fs::create_dir_all(&folder).expect("its folder is made");
        fs::set_permissions(&folder, fs::Permissions::from_mode(0o700)).expect("its own");
    }
    let wake = folder.join("wake");
    let parked = dir.join("parked");
    fs::create_dir_all(&parked).expect("the parks' folder is made");
    fs::set_permissions(&parked, fs::Permissions::from_mode(0o700)).expect("its own");
    let marker = json!({"session": session, "addresses": [address], "wake": wake});
    fs::write(parked.join(format!("{session}.json")), marker.to_string())
        .expect("its marker is written");
    let mut body = presence(address, Some((73, 730)), said);
    body["owner"]["host"] = json!(key);
    body["fence"] = json!("none");
    body["state"] = json!("parked");
    body["wake"] = json!(wake);
    (body, wake)
}

/// A sensing node in `dir` with its table taken, and the cell CCCCCC
/// running under the pi host keyed `work-background` with no fence
/// below it, gathered once and so judged unfenced. The node, its
/// table and the two senses the cell says.
pub(super) async fn an_unfenced_cell(dir: &Path) -> (Shared<Memory>, Open, [String; 2]) {
    let shared = sensing_node(dir);
    let (open, why) = Open::read(shared.sensing.file.as_deref(), &shared.runs.declarers);
    assert_eq!(why, None, "the node's table is taken");
    let both = [format!("{TERN}/12"), format!("{SKIFF}/3")];
    let host = (70, 700);
    hosts_above_a_bubblewrap(dir, host, "work-background", "cccccc", 71);
    fs::remove_dir_all(dir.join("proc").join("71")).expect("no fence runs below it");
    let running = running_under_the_host(host, &both.each_ref().map(String::as_str));
    shared.store.start_here("cccccc", running, true);
    shared.gather_senses_once(&open).await;
    assert_eq!(
        covered(&shared.sensing),
        [format!("wanted:{SKIFF}/3"), format!("wanted:{TERN}/12")],
        "running, it is judged unfenced"
    );
    (shared, open, both)
}

// A cell a pi host parked between its turns let go of every sense
// as its process ended, and took them again as it woke, so no
// record could wake it and it polled by its timer instead.
#[tokio::test]
async fn a_parked_cell_keeps_its_senses_at_its_fence_while_its_host_runs() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let dir = fs::canonicalize(dir.path()).expect("its real path");
    let dir = dir.as_path();
    let shared = sensing_node(dir);
    let (open, why) = Open::read(shared.sensing.file.as_deref(), &shared.runs.declarers);
    assert_eq!(why, None, "the node's table is taken");
    let both = [&format!("{TERN}/12")[..], &format!("{SKIFF}/3")];
    let host = (70, 700);
    hosts_above_a_bubblewrap(dir, host, "work-background", "cccccc", 71);
    let running = running_under_the_host(host, &both);
    shared.store.start_here("cccccc", running, true);
    shared.gather_senses_once(&open).await;
    let fenced = [format!("wanted:{TERN}/12")];
    assert_eq!(
        covered(&shared.sensing),
        fenced,
        "running, it is seen fenced"
    );

    let (parked, _) = parked_by_host(dir, "CCCCCC", "work-background", &both);
    shared.store.start_here("cccccc", parked, false);
    // Parked under the same host, but never seen running here.
    let (unseen, _) = parked_by_host(dir, "DDDDDD", "work-background", &[TERN]);
    shared.store.start_here("dddddd", unseen, false);
    shared.gather_senses_once(&open).await;
    assert_eq!(
        covered(&shared.sensing),
        fenced,
        "parked while its host runs, it senses what it did at the fence it was seen \
             in, and one never seen running senses nothing"
    );
    let untold = "mycelium: the look at this machine's processes didn't tell the fence of \
                      CCCCCC";
    assert!(
        !crate::lines::said()
            .iter()
            .any(|line| line.starts_with(untold)),
        "no look is waited on for a cell with no process: {:?}",
        crate::lines::said()
    );

    fs::remove_dir_all(dir.join("proc").join("70")).expect("its host ends");
    shared.gather_senses_once(&open).await;
    assert_eq!(
        covered(&shared.sensing),
        [""; 0],
        "once its host is gone, nothing it said stands"
    );
}

// A fence seen of a cell after the gathering that last judged it
// must still hold it once it parks: its process is gone, so no look
// tells its fence again, and the looser one it was judged at would
// let it sense what that fence refuses. Two places keep it: the
// park's hold (`parked_held`) and the judging by the strictest seen
// (`fenced`). Drop either alone and this case still passes; it fails
// only once both are gone.
#[tokio::test]
async fn a_parked_cell_is_held_at_a_fence_seen_after_it_was_last_judged() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let dir = fs::canonicalize(dir.path()).expect("its real path");
    let dir = dir.as_path();
    let (shared, open, both) = an_unfenced_cell(dir).await;
    let both = both.each_ref().map(String::as_str);
    shared
        .fences
        .raise(&BTreeMap::from([("cccccc".to_owned(), Kind::Fence)]));
    let (parked, _) = parked_by_host(dir, "CCCCCC", "work-background", &both);
    shared.store.start_here("cccccc", parked, false);
    shared.gather_senses_once(&open).await;
    assert_eq!(
        covered(&shared.sensing),
        [format!("wanted:{TERN}/12")],
        "parked, it is held at the fence seen of it since, not the looser one it \
         was judged at"
    );
}

// A pi host waking a parked cell rewrites its presence as listening,
// with no owner, before the new pi writes its own: held only while
// its presence says it ended, it would be held by nothing for those
// seconds and no look could tell its fence, so nothing would be told
// of it.
#[tokio::test]
async fn a_waking_cell_is_held_at_its_fence_while_its_marker_stands() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let dir = fs::canonicalize(dir.path()).expect("its real path");
    let dir = dir.as_path();
    let (shared, open, both) = an_unfenced_cell(dir).await;
    let both = both.each_ref().map(String::as_str);
    let both_wanted = [format!("wanted:{SKIFF}/3"), format!("wanted:{TERN}/12")];
    let (parked, _) = parked_by_host(dir, "CCCCCC", "work-background", &both);
    shared.store.start_here("cccccc", parked, false);
    shared.gather_senses_once(&open).await;

    let mut woken = presence("CCCCCC", None, &both);
    woken["fence"] = json!("none");
    woken["state"] = json!("listening");
    shared.store.start_here("cccccc", woken, true);
    shared.gather_senses_once(&open).await;
    assert_eq!(
        covered(&shared.sensing),
        both_wanted,
        "woken with its marker standing and no owner to look at, it senses what it \
         did at the fence it was seen in"
    );
    let untold = "mycelium: the look at this machine's processes didn't tell the fence of \
                  CCCCCC";
    let waits = || (crate::lines::said().iter()).any(|line| line.starts_with(untold));
    assert!(!waits(), "no look is waited on while its marker stands");

    fs::remove_file(dir.join("parked").join("cccccc.json")).expect("its marker goes");
    shared.gather_senses_once(&open).await;
    assert!(waits(), "once its marker is gone, it waits on a look");
}

// A parked cell kept its senses, but nothing woke it as a record
// of one moved, so it still polled by its timer.
#[tokio::test(start_paused = true)]
async fn a_parked_cell_is_woken_once_a_while_for_what_it_senses() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let dir = fs::canonicalize(dir.path()).expect("its real path");
    let dir = dir.as_path();
    let shared = sensing_node(dir);
    let (open, why) = Open::read(shared.sensing.file.as_deref(), &shared.runs.declarers);
    assert_eq!(why, None, "the node's table is taken");
    let mine = format!("{TERN}/12");
    let host = (70, 700);
    hosts_above_a_bubblewrap(dir, host, "work-background", "cccccc", 71);
    let running = running_under_the_host(host, &[&mine]);
    shared.store.start_here("cccccc", running, true);
    shared.gather_senses_once(&open).await;
    let (parked, wake) = parked_by_host(dir, "CCCCCC", "work-background", &[&mine]);
    shared.store.start_here("cccccc", parked, false);
    shared.gather_senses_once(&open).await;
    let _gathering = Gathering(tokio::spawn(shared.clone().gather_senses()));
    tokio::time::sleep(GATHERED_EVERY).await;
    let asked = |shared: &Shared<Memory>| -> Vec<(String, Value)> {
        let store = &shared.store;
        let ids = store.message_ids(0).into_iter();
        ids.map(|id| (id.clone(), store.message(&id).expect("it is in the store")))
            .filter(|(_, said)| said["intent"] == "question" && said["to"][0] == "@CCCCCC")
            .collect()
    };
    assert_eq!(asked(&shared).len(), 0, "nothing moved, nothing asks");

    let moved = |draft: &str| json!({"unit": mine, "fields": {"draft": draft}});
    let found = shared.sensing.tray.found("changes", &[moved("no")], 2_000);
    assert_eq!(found.map(|found| found.moved), Ok(1));
    tokio::time::sleep(PAST_A_DRAW).await;
    let first = asked(&shared);
    assert_eq!(first.len(), 1, "a record of its own moving asks it once");
    let (id, first) = &first[0];
    assert!(
        (first["from"].as_str()).is_some_and(|from| from.starts_with("mycelium@")),
        "from the node itself: {first}"
    );
    assert!(
        (first["text"].as_str()).is_some_and(|text| text.contains(&mine)),
        "naming what moved: {first}"
    );
    let said: Value =
        serde_json::from_slice(&fs::read(&wake).expect("it is woken")).expect("a wake");
    assert_eq!(said["session"], "cccccc");
    assert_eq!(said["messageId"], json!(id), "for that question");

    let found = shared
        .sensing
        .tray
        .found("changes", &[moved("yes")], 40_000);
    assert_eq!(found.map(|found| found.moved), Ok(1));
    tokio::time::sleep(PAST_A_DRAW).await;
    assert_eq!(
        asked(&shared).len(),
        1,
        "no cell is woken twice in two minutes"
    );
    tokio::time::sleep(PAST_WOKEN_APART_AFTER_A_DRAW).await;
    assert_eq!(
        asked(&shared).len(),
        2,
        "what moved since is asked once the two minutes are out"
    );
}

/// The node under `dir` gathering the senses of the cell `CCCCCC`,
/// parked under its running host while it senses tern's 12: the
/// gathering, which runs until it is let go, and the cell's wake
/// file. `addresses` are what its park's marker says it answers
/// to.
async fn gathering_for_a_parked_cell(
    dir: &Path,
    shared: &Shared<Memory>,
    addresses: &[&str],
) -> (Gathering, PathBuf) {
    let mine = format!("{TERN}/12");
    gathering_for_a_cell_parked_sensing(dir, shared, addresses, &[&mine]).await
}

/// As [`gathering_for_a_parked_cell`], the cell sensing each of
/// `senses` in their order.
async fn gathering_for_a_cell_parked_sensing(
    dir: &Path,
    shared: &Shared<Memory>,
    addresses: &[&str],
    senses: &[&str],
) -> (Gathering, PathBuf) {
    let (open, why) = Open::read(shared.sensing.file.as_deref(), &shared.runs.declarers);
    assert_eq!(why, None, "the node's table is taken");
    let host = (70, 700);
    hosts_above_a_bubblewrap(dir, host, "work-background", "cccccc", 71);
    let running = running_under_the_host(host, senses);
    shared.store.start_here("cccccc", running, true);
    shared.gather_senses_once(&open).await;
    let (parked, wake) = parked_by_host(dir, "CCCCCC", "work-background", senses);
    let marker = json!({"session": "cccccc", "addresses": addresses, "wake": wake});
    fs::write(dir.join("parked").join("cccccc.json"), marker.to_string())
        .expect("its marker is written");
    shared.store.start_here("cccccc", parked, false);
    shared.gather_senses_once(&open).await;
    let gathering = Gathering(tokio::spawn(shared.clone().gather_senses()));
    tokio::time::sleep(GATHERED_EVERY).await;
    (gathering, wake)
}

/// Each question `shared`'s store holds to `to`, by its id.
fn questions_to(shared: &Shared<Memory>, to: &str) -> Vec<(String, Value)> {
    let store = &shared.store;
    let ids = store.message_ids(0).into_iter();
    ids.map(|id| (id.clone(), store.message(&id).expect("it is in the store")))
        .filter(|(_, said)| said["intent"] == "question" && said["to"][0] == to)
        .collect()
}

// A record an agents' machine's lane moved woke a parked cell sensing it,
// and a wake is a turn, though any lane may say what a change holds.
#[tokio::test(start_paused = true)]
async fn a_parked_cell_is_woken_by_no_move_a_lane_said() {
    use crate::wire::Response;

    let dir = tempfile::tempdir().expect("a temporary folder");
    let dir = fs::canonicalize(dir.path()).expect("its real path");
    let dir = dir.as_path();
    let shared = sensing_node(dir);
    let (_gathering, wake) = gathering_for_a_parked_cell(dir, &shared, &["CCCCCC"]).await;
    let moved = |draft: &str| json!({"unit": format!("{TERN}/12"), "fields": {"draft": draft}});

    let said = shared
        .lanes_found("changes".to_owned(), vec![moved("no")])
        .await;
    assert!(
        matches!(said, Ok(Response::Found { moved: 1, .. })),
        "the lane's word moves the record: {said:?}"
    );
    tokio::time::sleep(PAST_A_DRAW).await;
    assert_eq!(
        questions_to(&shared, "@CCCCCC").len(),
        0,
        "a move a lane said asks nothing"
    );
    assert!(!wake.exists(), "and wakes nothing");

    let found = shared.sensing.tray.found("changes", &[moved("yes")], 2_000);
    assert_eq!(
        found.map(|found| found.moved),
        Ok(1),
        "the node's own word moves it again"
    );
    tokio::time::sleep(PAST_A_DRAW).await;
    assert_eq!(
        questions_to(&shared, "@CCCCCC").len(),
        1,
        "a move the node's own reader said asks it once"
    );
    assert!(wake.exists(), "and wakes it");
}

// The node asked the address the cell's presence said, while it woke
// the park, so a presence naming another cell's address had that
// other cell asked of what this one senses.
#[tokio::test(start_paused = true)]
async fn a_parked_cell_is_asked_only_at_an_address_its_park_answers_to() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let dir = fs::canonicalize(dir.path()).expect("its real path");
    let dir = dir.as_path();
    let shared = sensing_node(dir);
    let (_gathering, wake) = gathering_for_a_parked_cell(dir, &shared, &["EEEEEE"]).await;
    let moved = json!({"unit": format!("{TERN}/12"), "fields": {"draft": "no"}});

    let found = shared.sensing.tray.found("changes", &[moved], 2_000);
    assert_eq!(found.map(|found| found.moved), Ok(1), "its record moves");
    tokio::time::sleep(PAST_A_DRAW).await;
    assert_eq!(
        questions_to(&shared, "@CCCCCC").len(),
        0,
        "the address its presence says, which its park doesn't answer to, \
             is asked nothing"
    );
    let asked = questions_to(&shared, "@EEEEEE");
    assert_eq!(asked.len(), 1, "the address its park answers to is asked");
    let said: Value =
        serde_json::from_slice(&fs::read(&wake).expect("it is woken")).expect("a wake");
    assert_eq!(said["messageId"], json!(asked[0].0), "for that question");
}

// Where an agents' machine's lane said a move first, the node's own reader
// saying the same found nothing moved, so the parked cell sensing
// it was never woken for that move at all.
#[tokio::test(start_paused = true)]
async fn a_parked_cell_is_woken_once_its_own_reader_says_what_a_lane_said() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let dir = fs::canonicalize(dir.path()).expect("its real path");
    let dir = dir.as_path();
    let shared = sensing_node(dir);
    let (_gathering, wake) = gathering_for_a_parked_cell(dir, &shared, &["CCCCCC"]).await;
    let moved = json!({"unit": format!("{TERN}/12"), "fields": {"draft": "no"}});

    let said = shared
        .lanes_found("changes".to_owned(), vec![moved.clone()])
        .await;
    assert!(said.is_ok(), "the lane's word is taken: {said:?}");
    tokio::time::sleep(PAST_A_DRAW).await;
    let unasked = questions_to(&shared, "@CCCCCC");
    assert!(
        unasked.is_empty(),
        "a lane's word alone asked it: {unasked:?}"
    );

    let found = shared.sensing.tray.found("changes", &[moved], 2_000);
    assert_eq!(
        found.map(|found| found.same),
        Ok(1),
        "the node's own reader finds what the lane said"
    );
    tokio::time::sleep(PAST_A_DRAW).await;
    let asked = questions_to(&shared, "@CCCCCC");
    assert_eq!(
        asked.len(),
        1,
        "the node's own word of the lane's move asked it {} times",
        asked.len()
    );
    assert!(wake.exists(), "the node's own word of it woke nothing");
}

// The node's own word finding a unit as it stood roused a record
// that moved since by a lane alone, where another of the node's
// records took that unit's last move after it.
#[tokio::test(start_paused = true)]
async fn a_unit_the_node_finds_unmoved_wakes_nothing_a_lane_moved() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let dir = fs::canonicalize(dir.path()).expect("its real path");
    let dir = dir.as_path();
    let shared = sensing_node(dir);
    let mine = format!("{TERN}/12");
    let senses = [TERN, mine.as_str()];
    let (_gathering, _) =
        gathering_for_a_cell_parked_sensing(dir, &shared, &["CCCCCC"], &senses).await;
    let said = |pull: u32| json!({"unit": format!("{TERN}/{pull}"), "fields": {"draft": "no"}});
    let tray = &shared.sensing.tray;
    // Said now, as a lane's word is: one said long before it is let
    // go as the lane's word is taken.
    let now = || jiff::Timestamp::now().as_millisecond();

    let found = tray.found("changes", &[said(12)], now());
    assert_eq!(
        found.map(|found| found.moved),
        Ok(1),
        "its own word moves it"
    );
    tokio::time::sleep(PAST_A_DRAW).await;
    assert_eq!(
        questions_to(&shared, "@CCCCCC").len(),
        1,
        "and asks it once"
    );

    let lane = shared
        .lanes_found("changes".to_owned(), vec![said(13)])
        .await;
    assert!(lane.is_ok(), "a lane moves another unit: {lane:?}");
    let found = tray.found("changes", &[said(12)], now());
    assert_eq!(found.map(|found| found.same), Ok(1), "the first stands");
    tokio::time::sleep(PAST_A_SECOND_WAKE).await;
    let asked = questions_to(&shared, "@CCCCCC");
    assert_eq!(
        asked.len(),
        1,
        "a lane's move alone asked it again: {asked:?}"
    );
}

// A cell its host is waking hears what it senses by its own wait, so
// a question asked of it too, at its park, is a turn spent for
// nothing.
#[tokio::test(start_paused = true)]
async fn a_cell_already_waking_is_woken_by_no_move() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let dir = fs::canonicalize(dir.path()).expect("its real path");
    let dir = dir.as_path();
    let shared = sensing_node(dir);
    let (open, why) = Open::read(shared.sensing.file.as_deref(), &shared.runs.declarers);
    assert_eq!(why, None, "the node's table is taken");
    let mine = format!("{TERN}/12");
    let host = (70, 700);
    hosts_above_a_bubblewrap(dir, host, "work-background", "cccccc", 71);
    let running = running_under_the_host(host, &[&mine]);
    shared.store.start_here("cccccc", running, true);
    shared.gather_senses_once(&open).await;
    let (parked, wake) = parked_by_host(dir, "CCCCCC", "work-background", &[&mine]);
    shared.store.start_here("cccccc", parked, false);
    shared.gather_senses_once(&open).await;
    let mut waking = presence("CCCCCC", None, &[&mine]);
    waking["fence"] = json!("none");
    waking["state"] = json!("listening");
    shared.store.start_here("cccccc", waking, true);
    shared.gather_senses_once(&open).await;
    assert_eq!(
        covered(&shared.sensing),
        [format!("wanted:{mine}")],
        "waking with its marker standing, it is held"
    );
    let _gathering = Gathering(tokio::spawn(shared.clone().gather_senses()));
    // The gathering takes its first turn, so what moves next comes after it.
    tokio::time::sleep(GATHERED_EVERY).await;

    let moved = json!({"unit": mine, "fields": {"draft": "no"}});
    let found = shared.sensing.tray.found("changes", &[moved], 2_000);
    assert_eq!(
        found.map(|found| found.moved),
        Ok(1),
        "what it senses moves"
    );
    tokio::time::sleep(PAST_A_DRAW).await;
    assert_eq!(
        questions_to(&shared, "@CCCCCC").len(),
        0,
        "one already waking is woken by none"
    );
    assert!(!wake.exists(), "nor is its wake file written");
}
