//! The id a hypha had before it was renamed, asked of the index that
//! holds the hypha by the id it was given.

use std::time::Instant;

use super::super::{Holding, Hyphae};
use super::store::write;

const WAS: &str = "QEST-20261116-KESTRL";
const GIVEN: &str = "HYPH-20261116-KESTRL";

// A session, a README and a person's notes go on naming a hypha by
// the id it had. An index that held none by that id answered that
// the node holds no such hypha, the day after its rename.
#[test]
fn a_hypha_asked_for_by_the_id_it_had_is_answered_by_the_one_it_was_given() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = dir.path().to_owned();
    let readme = format!("---\nid: {GIVEN}\nstatus: active\n---\n# Renamed\n");
    write(&store, &format!("{GIVEN}/README.md"), &readme);
    let hyphae = Hyphae::at(Some(store));
    hyphae.ready(Instant::now());
    let found = |asked: &str| match hyphae.named(asked) {
        Holding::Held(record) => record.value()["id"].as_str().map(str::to_owned),
        _ => None,
    };
    assert_eq!(
        found(WAS).as_deref(),
        Some(GIVEN),
        "wanted the id it had to find the hypha held by the id it was given"
    );
    assert_eq!(
        found(GIVEN).as_deref(),
        Some(GIVEN),
        "wanted the id it was given to find it as before"
    );
    assert_eq!(
        found("QEST-20261116-OSPREY"),
        None,
        "wanted an id no hypha here had or was given to find none"
    );
}
