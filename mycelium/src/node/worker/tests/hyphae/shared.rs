//! Whether its node still shares a hypha, as a worker machine's
//! session reads it through the worker socket: the folder its node
//! keeps its ledgers in is the node's account's alone there, so the
//! hypha's record says it, in a page of the index and alone, as the
//! node's folder of ledgers stood at the look the record was made in.

use std::fs;
use std::os::unix::fs::PermissionsExt as _;
use std::path::Path;
use std::time::{Duration, Instant};

use serde_json::{Value, json};
use tokio::sync::mpsc;

use super::super::super::super::Shared;
use super::super::worker_within;
use super::{answered, quest};
use crate::link::membership::{Membership as _, Realm};
use crate::node::tests::P4242;
use crate::share::exchange::Places;
use crate::store::memory::Memory;

/// A hypha skiff shares.
const GANNET: &str = "QEST-20261201-GANNET";

/// One it holds and never shared.
const PETREL: &str = "QEST-20261202-PETREL";

/// The folders skiff's node shares its hyphae from, under `dir`.
fn shares(dir: &Path) -> Places {
    let under = dir.join("shares");
    Places {
        quests: under.join("quests"),
        scratch: under.join("scratch"),
        home: under.join("home"),
        state: under.join("state"),
    }
}

/// Skiff, a worker machine whose node was started sharing [`shares`],
/// as its flags start one, so the index it answers from is the one a
/// node makes for itself, holding both hyphae; the asking process
/// runs in a hold that node started fenced.
fn started_sharing(dir: &Path) -> Shared<Memory> {
    let mut given = worker_within(dir, Some(P4242));
    given.sharing = Some(shares(dir));
    // A build's sandbox shows the folders above the fence as
    // nobody's, 65534, whose word of a fence a node takes only where
    // it is told to.
    given.runs.declarers = vec![0, 65534];
    let fenced = given.held.join("5e551011.fenced");
    fs::write(&fenced, "\"fence\"").expect("wanted its fence said");
    // Each as a node leaves it, whatever this run's mask.
    for (path, mode) in [(&fenced, 0o600), (&given.held, 0o700)] {
        fs::set_permissions(path, fs::Permissions::from_mode(mode)).expect("wanted its mode set");
    }
    let skiff = Realm {
        name: "work".to_owned(),
        machine: "skiff".to_owned(),
    };
    let (to_dial, _) = mpsc::unbounded_channel();
    let at = (skiff.hello(), dir.join("node.sock"));
    let (mut node, _) = Shared::of(Memory::default(), at, given, to_dial);
    node.starts_apart = true;
    node.read_sessions();
    for (id, title) in [(GANNET, "Gannets Plunge"), (PETREL, "Petrels Skim")] {
        quest(&shares(dir).quests, id, title);
    }
    node
}

/// What each record of `records` says of its node's ledger, by its
/// hypha's id: null where it says nothing.
fn said_shared(records: &Value) -> Vec<(&str, &Value)> {
    let records = records.as_array().into_iter().flatten();
    records
        .filter_map(|record| Some((record["id"].as_str()?, &record["shared"])))
        .collect()
}

/// What skiff's own index holds each hypha's record as saying of its
/// ledger, once a look is made as if asked `looks` looks from now, so
/// it is a look of its own.
fn looked(skiff: &Shared<Memory>, looks: u64) -> Vec<(String, Value)> {
    skiff
        .hyphae
        .ready(Instant::now() + Duration::from_secs(3 * looks));
    let held = skiff.hyphae.records();
    held.values()
        .map(|record| {
            let record = record.value();
            let id = record["id"].as_str().unwrap_or_default().to_owned();
            (id, record["shared"].clone())
        })
        .collect()
}

// A session on a worker machine can't read the folder its node keeps
// its ledgers in, so whether an ended hypha was still shared there
// was read by hand, as root, before its record could be renamed. The
// node says it in the hypha's record, which the session reads.
#[tokio::test]
async fn a_session_reads_in_a_hyphas_record_whether_its_node_keeps_a_ledger_of_it() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = started_sharing(dir.path());
    shares(dir.path())
        .offer(GANNET, &[])
        .expect("wanted gannet's hypha shared");

    let page = answered(&skiff, json!({"Hyphae": {}})).await;
    assert_eq!(
        said_shared(&page["Ok"]["Hyphae"]["records"]),
        [(GANNET, &json!(true)), (PETREL, &json!(false))],
        "wanted each record of the page to say whether a ledger of it stands: {page}"
    );
    for (id, shared) in [(GANNET, true), (PETREL, false)] {
        let one = answered(&skiff, json!({"Hyphae": {"quest": id}})).await;
        assert_eq!(
            one["Ok"]["Hypha"]["record"]["shared"],
            json!(shared),
            "wanted the record read alone to say it as the page does: {one}"
        );
    }
}

// A record is made anew at each look, so what it says follows the
// ledger and nothing else: a hypha ended on this machine alone keeps
// its ledger until every machine sharing it has ended it, and is
// shared until then whatever its README says.
#[tokio::test]
async fn a_record_follows_its_ledger_from_look_to_look_whatever_its_readme_says() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = started_sharing(dir.path());
    let shares = shares(dir.path());
    let said = |gannet: bool, petrel: bool| {
        [
            (GANNET.to_owned(), json!(gannet)),
            (PETREL.to_owned(), json!(petrel)),
        ]
    };
    assert_eq!(
        looked(&skiff, 1),
        said(false, false),
        "wanted a node that shares neither to say so of each"
    );
    shares
        .offer(GANNET, &[])
        .expect("wanted gannet's hypha shared");
    assert_eq!(
        looked(&skiff, 2),
        said(true, false),
        "wanted the look after a share to say the hypha is shared"
    );
    let readme = shares.quests.join(GANNET).join("README.md");
    fs::write(readme, "---\nstatus: concluded\n---\n# Gannets Plunged\n")
        .expect("wanted its README ended");
    assert_eq!(
        looked(&skiff, 3),
        said(true, false),
        "wanted a hypha ended here, its ledger standing, said as shared still"
    );
    let held = skiff.hyphae.records();
    let gannet = held.get(&format!("hypha:{GANNET}"));
    assert_eq!(
        gannet.map(|record| record.value()["status"].clone()),
        Some(json!("concluded")),
        "wanted that said of the record its README ended"
    );
    shares
        .ledgers()
        .stop(GANNET)
        .expect("wanted its sharing stopped");
    assert_eq!(
        looked(&skiff, 4),
        said(false, false),
        "wanted a hypha whose ledger went said as shared no longer"
    );
}

// A look that can't list the ledgers can't tell, and says nothing of
// any hypha sooner than a no: a reader takes a record that says
// nothing as one that may be shared, as it takes the record of a node
// from before the word.
#[tokio::test]
async fn a_record_says_nothing_of_its_ledger_where_the_ledgers_cant_be_listed() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = started_sharing(dir.path());
    let unsaid = |looks: u64| -> Vec<(String, Value)> {
        let said = looked(&skiff, looks).into_iter();
        said.filter(|(_, shared)| !shared.is_null()).collect()
    };
    assert_eq!(
        unsaid(1).len(),
        2,
        "wanted each record to say it while the ledgers can be listed"
    );
    // A file where the folder of ledgers stands lists none.
    let state = shares(dir.path()).state;
    fs::create_dir_all(&state).expect("wanted the node's own folder made");
    fs::write(state.join("shared"), "no folder\n").expect("wanted a file laid in its place");
    let said = unsaid(2);
    assert!(
        said.is_empty(),
        "wanted no record to say it where the ledgers can't be listed: {said:?}"
    );
}
