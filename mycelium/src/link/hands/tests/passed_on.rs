//! Proves what a worker passes on to a machine beside it: the tokens its
//! own lender fed it, each as it was fed, only to a machine that lender
//! says it would feed and only while its hand is fresh; and what a
//! lender says of the machines it would feed. Each hand is read off
//! the wire as an end from before this would say it, so every case
//! stands on what crosses a link.

use serde_json::{Value, json};

use super::*;

/// A token no line of the log may hold.
const TOKEN: &str = "passed-on-token-5e1f";

/// How long a handing is heard for, by a clock the test holds: two
/// looks and more.
const HEARD_FOR: Duration = Duration::from_secs(150);

/// The paces a worker's handing looks and feeds again at.
const PACES: (Duration, Duration) = (Duration::from_secs(60), Duration::from_secs(600));

/// The forge's token as a lender feeds it, never running out.
fn forge() -> Value {
    json!([{"name": "forge", "token": TOKEN, "until": i64::MAX}])
}

/// A hand that feeds [`forge`] and hands no lend, saying `on` of the
/// machines its lender would feed, with `lend` as its lend.
fn hand(lend: &Value, on: Option<Value>) -> Hands {
    let mut hand = json!({"lend": lend, "key": "", "feeds": forge()});
    if let Some(on) = on {
        hand["would_feed"] = on;
    }
    serde_json::from_value(hand).expect("a hand")
}

/// What a lender hands a worker it feeds and hands no budget.
fn lenders(on: Option<Value>) -> Hands {
    hand(&json!({"vms": [], "budgets": {}}), on)
}

/// A worker that lends what it is handed, keeping its cuts in `dir`.
fn worker(dir: &tempfile::TempDir) -> Arc<Lender> {
    let folder = dir.path().join("handed");
    Arc::new(Lender::handed_in(folder, dir.path().to_owned(), None))
}

/// A worker its lender fed [`forge`], saying `on`.
fn fed(dir: &tempfile::TempDir, on: Value) -> Arc<Lender> {
    let worker = worker(dir);
    worker.heard(lenders(Some(on)));
    worker
}

/// What `worker`'s handing says to `machine`, a machine beside it,
/// within [`HEARD_FOR`] of its start, as it crosses the link; none
/// where it says nothing.
async fn passed_on(worker: &Arc<Lender>, machine: &str) -> Option<Value> {
    let (saying, mut said) = mpsc::unbounded_channel();
    let named = (machine.to_owned(), false);
    let _handing = Handing::start_paced(Arc::clone(worker), named, saying, false, PACES);
    let said = tokio::time::timeout(HEARD_FOR, said.recv()).await.ok()?;
    let Some(RunSaid::Hands(hands)) = said else {
        panic!("a handing says only a hand");
    };
    Some(serde_json::to_value(hands).expect("a hand as it crosses"))
}

#[tokio::test(start_paused = true)]
async fn a_worker_passes_on_to_a_machine_beside_it_what_its_lender_fed_it_unchanged() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let worker = fed(&dir, json!({"prefix": ["tern"]}));
    let said = passed_on(&worker, "tern-2")
        .await
        .expect("tern-2 is passed it on");
    assert_eq!(
        said["feeds"],
        forge(),
        "its name, token and end are the lender's, each as it was fed"
    );
    assert_eq!(
        said["lend"],
        json!({"vms": [], "budgets": {}, "passed_on": true}),
        "with no lend, and marked as what a machine beside passes on"
    );
    assert_eq!(said["key"], "", "and no key");
    assert_eq!(
        said.get("would_feed"),
        None,
        "nor whom its lender would feed"
    );
    let log = crate::lines::said();
    assert!(
        log.iter()
            .any(|line| line.contains("tern-2") && line.contains("forge")),
        "the log names the machine and the feed: {log:?}"
    );
    assert!(
        log.iter().all(|line| !line.contains(TOKEN)),
        "and no line of it holds the token"
    );
}

#[tokio::test(start_paused = true)]
async fn a_machine_its_lender_cut_off_is_passed_nothing_on() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let worker = fed(&dir, json!({"prefix": ["tern"], "cut": ["tern-3"]}));
    assert!(
        passed_on(&worker, "tern-2").await.is_some(),
        "a machine the lender feeds has it passed on"
    );
    assert_eq!(
        passed_on(&worker, "tern-3").await,
        None,
        "and the one it cut off is fed nothing"
    );
    let dir = tempfile::tempdir().expect("a temporary folder");
    let every = fed(&dir, json!({"prefix": ["tern"], "cut": ["*"]}));
    assert_eq!(
        passed_on(&every, "tern-2").await,
        None,
        "as is each machine of a lender that cut every one off"
    );
}

#[tokio::test(start_paused = true)]
async fn a_machine_no_lend_of_its_lenders_names_is_passed_nothing_on() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let worker = fed(
        &dir,
        json!({"prefix": ["tern"], "not_prefix": ["tern-old"]}),
    );
    assert!(
        passed_on(&worker, "tern-2").await.is_some(),
        "a machine one lend's prefix starts has it passed on"
    );
    assert_eq!(
        passed_on(&worker, "wren-1").await,
        None,
        "one no prefix starts is fed nothing"
    );
    assert_eq!(
        passed_on(&worker, "tern-old-4").await,
        None,
        "nor one whose longest prefix more than one lend says"
    );
}

// A loan is never lent on: of three machines, the second feeds the
// third only what its own lender handed it, never what the first fed
// it, whatever that hand says of whom to feed.
#[tokio::test(start_paused = true)]
async fn what_a_machine_beside_passed_on_is_never_passed_on_again() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let second = worker(&dir);
    let beside = json!({"vms": [], "budgets": {}, "passed_on": true});
    second.heard(hand(&beside, Some(json!({"prefix": ["tern"]}))));
    assert_eq!(
        passed_on(&second, "tern-3").await,
        None,
        "what the first fed the second is fed no further"
    );
    second.heard(lenders(Some(json!({"prefix": ["tern"]}))));
    assert!(
        passed_on(&second, "tern-3").await.is_some(),
        "what its own lender handed it is"
    );
}

#[tokio::test(start_paused = true)]
async fn a_lender_that_says_no_machines_or_none_that_read_passes_nothing_on() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let older = worker(&dir);
    older.heard(lenders(None));
    assert_eq!(
        passed_on(&older, "tern-2").await,
        None,
        "a lender from before this says none, so nothing is passed on"
    );
    let unread = worker(&dir);
    for _ in 0..2 {
        unread.heard(lenders(Some(json!({"prefix": "tern", "more": TOKEN}))));
    }
    assert_eq!(
        passed_on(&unread, "tern-2").await,
        None,
        "what can't be read whole passes nothing on"
    );
    let log = crate::lines::said();
    let why =
        |line: &&String| line.contains("couldn't be read") && line.contains("passes nothing on");
    assert_eq!(
        log.iter().filter(why).count(),
        1,
        "and the log says why once: {log:?}"
    );
    assert!(
        log.iter().all(|line| !line.contains(TOKEN)),
        "never what it held"
    );
    unread.heard(lenders(Some(json!({"prefix": ["tern"]}))));
    assert!(
        passed_on(&unread, "tern-2").await.is_some(),
        "one that reads passes on again"
    );
}

#[tokio::test(start_paused = true)]
async fn a_worker_whose_lender_fell_silent_passes_nothing_on() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let worker = fed(&dir, json!({"prefix": ["tern"]}));
    assert!(
        passed_on(&worker, "tern-2").await.is_some(),
        "a worker handed within two of its lender's paces passes on"
    );
    tokio::time::advance(2 * EVERY + Duration::from_secs(1)).await;
    assert_eq!(
        passed_on(&worker, "tern-2").await,
        None,
        "one whose lender's last hand is older passes nothing on"
    );
    worker.heard(lenders(Some(json!({"prefix": ["tern"]}))));
    assert!(
        passed_on(&worker, "tern-2").await.is_some(),
        "and passes on again once its lender hands it again"
    );
}

/// A lender whose lend file lends to `tern` machines, feeding one
/// token, and the folder it keeps its cuts in.
fn feeding_tern(dir: &std::path::Path) -> Lender {
    use crate::lend::lender::feeds::Feeds;

    let file = dir.join("feeds.json");
    let shell = std::env::var("BASH").unwrap_or_else(|_| "/bin/sh".to_owned());
    let feeds = json!({"atoll": {"command": [shell, "-c", "printf 'e30.e30.signed\\n'"],
                                 "every_s": 3600}});
    std::fs::write(&file, feeds.to_string()).expect("the feeds written");
    let declarers = vec![0, 65534, rustix::process::getuid().as_raw()];
    super::super::super::tests::handing_tern(dir).feeding(Some(Feeds::new(file, declarers)))
}

/// The next hand a lender's handing says within thirty seconds, as
/// it crosses the link: the wait ends as a hand is said, and a
/// lender runs a command for its feed, which a busy machine starts
/// slowly.
async fn handed_next(said: &mut mpsc::UnboundedReceiver<RunSaid>) -> Value {
    let said = tokio::time::timeout(Duration::from_secs(30), said.recv()).await;
    let Ok(Some(RunSaid::Hands(hands))) = said else {
        panic!("a hand is said in time");
    };
    serde_json::to_value(hands).expect("a hand as it crosses")
}

#[tokio::test]
async fn a_lender_says_the_machines_it_would_feed_to_each_worker_it_feeds() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let lender = Arc::new(feeding_tern(dir.path()));
    let paces = (Duration::from_millis(5), Duration::from_secs(3600));
    let handing = |feeding: bool| {
        let (saying, said) = mpsc::unbounded_channel();
        let named = ("tern-1".to_owned(), true);
        let handing = Handing::start_paced(Arc::clone(&lender), named, saying, feeding, paces);
        (handing, said)
    };
    let (_handing, mut said) = handing(true);
    let first = handed_next(&mut said).await;
    assert_eq!(
        first["would_feed"],
        json!({"prefix": ["tern"]}),
        "a worker fed is told the prefixes its lender lends by"
    );
    let (_handing, mut said) = handing(false);
    let unfed = handed_next(&mut said).await;
    assert_eq!(
        unfed.get("would_feed"),
        None,
        "and an end that is fed nothing is told none"
    );
}

#[tokio::test]
async fn a_cut_of_another_machine_is_said_to_a_worker_at_the_next_look() {
    use crate::lend::lender::{Cut, cut};

    let dir = tempfile::tempdir().expect("a temporary folder");
    let lender = Arc::new(feeding_tern(dir.path()));
    let (saying, mut said) = mpsc::unbounded_channel();
    let paces = (Duration::from_millis(5), Duration::from_secs(3600));
    let named = ("tern-1".to_owned(), true);
    let _handing = Handing::start_paced(lender, named, saying, true, paces);
    let first = handed_next(&mut said).await;
    assert_eq!(
        first["feeds"].as_array().map(Vec::len),
        Some(1),
        "tern-1 is fed one token"
    );
    cut(&dir.path().join("lend"), &Cut::Machine("tern-9".to_owned())).expect("tern-9 is cut off");
    let anew = handed_next(&mut said).await;
    assert_eq!(
        anew["would_feed"],
        json!({"prefix": ["tern"], "cut": ["tern-9"]}),
        "a worker is handed again within a look of the cut, and told of it"
    );
    assert_eq!(
        anew["feeds"], first["feeds"],
        "with the tokens it was fed, none minted for it"
    );
}
