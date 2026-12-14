//! A pass takes in the machines' samples and writes their rent with the
//! collection.

use super::{Steps, Told, pass};
use crate::config::Config;
use crate::history::History;
use crate::interface::Hub;
use crate::notices::Desk;
use crate::status::Writer;
use serde_json::{Value, json};

const NOW: f64 = 1_791_988_200.0; // 2026-10-14T14:30:00Z

/// A desktop no notice is given to.
struct Quiet;

impl Desk for Quiet {
    fn show(&mut self, _: &str, _: &str, _: bool) -> Result<u32, String> {
        Ok(0)
    }
    fn close(&mut self, _: u32) -> Result<(), String> {
        Ok(())
    }
    fn unlocked(&mut self) -> bool {
        false
    }
}

// Two samples a quarter of an hour apart, of one machine running at two
// dollars an hour: the pass that reads them writes fifty cents of rent
// today into the collection, and a config that names no samples writes
// no rent at all.
#[test]
fn a_pass_writes_the_machines_rent_with_the_collection() {
    let dir = tempfile::tempdir().expect("a folder is made");
    let samples = dir.path().join("samples.jsonl");
    let listed = |at: &str| {
        json!({"at": at, "machines": [
            {"name": "rent-a", "state": "RUNNING", "shape": "big", "disks": []},
        ]})
        .to_string()
    };
    let lines = [
        listed("2026-10-14T14:05:00Z"),
        listed("2026-10-14T14:20:00Z"),
    ];
    std::fs::write(&samples, lines.join("\n") + "\n").expect("the samples are written");
    let written = |rent: Value| -> Value {
        let mut config = json!({
            "sessions": dir.path().join("sessions"), "runs": dir.path().join("runs"),
            "registry": dir.path().join("registry"), "quests": dir.path().join("quests"),
            "state": dir.path(), "runtime": dir.path().join("runtime"), "zone": "UTC",
            "notices": {"enable": false, "perWeek": 0, "daily": false}, "weeklyReport": false,
        });
        if !rent.is_null() {
            config["rent"] = rent;
        }
        let config: Config = serde_json::from_value(config).expect("the config reads");
        let (mut writer, mut desk, hub) = (Writer::new(), Quiet, Hub::new(0));
        let told = Told {
            writer: &mut writer,
            desk: &mut desk,
            hub: &hub,
        };
        let history = History::memory();
        let mut kept = crate::picture::Kept::default();
        pass(&history, &config, told, &mut kept, NOW, &mut Steps::begun()).expect("the pass ends");
        let text = std::fs::read_to_string(dir.path().join("runtime/collection.json"))
            .expect("the collection is written");
        serde_json::from_str::<Value>(&text).expect("the collection is JSON")["rent"].take()
    };
    assert_eq!(
        written(Value::Null),
        Value::Null,
        "a config naming no samples wrote rent"
    );
    let rent = written(json!({"samples": samples, "shapes": {"big": 2.0}}));
    assert_eq!(
        (
            &rent["said"]["today"],
            &rent["said"]["rate"],
            &rent["machines"]["rent-a"]["askedBy"]
        ),
        (
            &json!("about $0.50"),
            &json!("about $2.00 an hour"),
            &json!("")
        ),
        "a pass didn't write the machines' rent with the collection: {rent}"
    );
}
