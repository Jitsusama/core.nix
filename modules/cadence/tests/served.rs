//! `cadence axes --served WORDS` over a stand-in account: health's day file
//! holding one of Joel's readings out, and the quest owning it, read as
//! cadence-spec reads it for the launcher's Spec.

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;
use std::process::{Command, Output};

use jiff::Timestamp;
use jiff::tz::TimeZone;
use serde_json::{Value, json};

const WORDS: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/words.json");

/// `cadence axes --served` run over the account in `folder`, with nothing
/// it reads by command able to run, so only the files there count.
fn served(folder: &Path) -> Output {
    Command::new(env!("CARGO_BIN_EXE_cadence"))
        .args(["axes", "--served", WORDS])
        .env("HOME", folder)
        .env("XDG_STATE_HOME", folder.join("state"))
        .env("XDG_DATA_HOME", folder.join("data"))
        .env("PATH", "")
        .output()
        .expect("cadence runs")
}

#[test]
fn spec_is_made_from_the_axes_with_its_headline_and_owners_named() {
    let account = tempfile::tempdir().expect("a stand-in account");
    let folder = account.path();
    let today = Timestamp::now()
        .to_zoned(TimeZone::system())
        .strftime("%Y-%m-%d")
        .to_string();
    fs::create_dir_all(folder.join("state/health")).expect("a health folder");
    fs::write(
        folder.join(format!("state/health/{today}.json")),
        json!({"figures": {"crashes.his": 2.0, "agents.died": 0.0}}).to_string(),
    )
    .expect("a day file");
    let quest =
        folder.join("data/pi/agentic-harness.pi/quest-workflow/quests/QEST-20261111-80ECO2");
    fs::create_dir_all(&quest).expect("a hypha folder");
    fs::write(
        quest.join("README.md"),
        "---\nid: QEST-20261111-80ECO2\n---\n\n# The Cadence\n",
    )
    .expect("its README");

    let ran = served(folder);
    let said = String::from_utf8_lossy(&ran.stderr);
    assert!(ran.status.success(), "cadence failed: {said}");
    // The processor time is read from /proc, which only Linux has; the rest
    // of the read holds everywhere.
    assert!(
        !cfg!(target_os = "linux") || said.contains("s of processor"),
        "the read says its cost: {said}"
    );
    let made: Value = serde_json::from_slice(&ran.stdout).expect("one line of JSON");
    assert_eq!(made["head"]["said"], "1 reading out of spec", "{made}");
    assert_eq!(made["head"]["glyph"], "failed");
    assert_eq!(
        (&made["head"]["out"], &made["head"]["unread"]),
        (&json!(1), &json!(false)),
        "the headline cadence prints didn't say its count, and that it was read, as data"
    );
    let (read, of) = (made["head"]["read"].as_u64(), made["head"]["of"].as_u64());
    assert!(
        read.is_some_and(|read| read > 0) && read <= of,
        "the headline didn't say how many of his were read, of how many, as data: {made}"
    );
    let rows: BTreeMap<&str, &Value> = made["rows"]
        .as_array()
        .expect("rows")
        .iter()
        .map(|row| (row["key"].as_str().unwrap_or(""), row))
        .collect();
    // Of his readings as the rows show them, those nothing counts yet
    // are the ones left out of how many could be read; and the readings
    // cadence ships still hold one so marked, or this holds nothing.
    let his: Vec<&&Value> = rows
        .values()
        .filter(|row| {
            let facts = row["drawer"]["facts"].as_array();
            facts.into_iter().flatten().any(|fact| {
                (&fact["name"], &fact["said"]) == (&json!("Read On"), &json!("your own use"))
            })
        })
        .collect();
    let uncounted = his
        .iter()
        .filter(|row| {
            row["drawer"]["body"]
                .as_str()
                .is_some_and(|body| body.starts_with("nothing counts this yet"))
        })
        .count();
    let could = his.len().checked_sub(uncounted);
    assert_eq!(
        (uncounted > 0, of),
        (true, could.and_then(|could| u64::try_from(could).ok())),
        "the readings nothing counts yet weren't the ones left out of how many could be \
         read, or none is so marked now: {uncounted} of {}",
        his.len()
    );
    let quality = rows["row:spec:quality"];
    assert_eq!(quality["side"], json!([{"said": "1 out"}]), "{quality}");
    assert_eq!(quality["glyph"], "failed");
    let crashes = rows
        .values()
        .find(|row| {
            row["name"]
                .as_str()
                .is_some_and(|n| n.starts_with("2 crashes of his"))
        })
        .unwrap_or_else(|| panic!("no row for his crashes among {rows:?}"));
    assert_eq!(crashes["parent"], "row:spec:quality");
    assert_eq!(crashes["owner"], "80ECO2");
    assert_eq!(crashes["note"], "The Cadence");
    let at = |key: &str| {
        made["rows"]
            .as_array()
            .and_then(|all| all.iter().position(|r| r["key"] == key))
    };
    let orders: Vec<Option<usize>> = ["row:spec:resources", "row:spec:quality", "row:spec:stress"]
        .iter()
        .map(|key| at(key))
        .collect();
    assert!(
        orders.iter().all(Option::is_some) && orders.is_sorted(),
        "the axes in cadence's order: {orders:?}"
    );
}
