//! What the tests of the daemon's verdicts share: a daemon running, a
//! quest's to-dos written as `mesh_wait` writes them, and its verdicts
//! read once they say what a test waits for. How the daemon is started
//! is `started`'s, which each test beside this takes too.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Child;
use std::thread;
use std::time::{Duration, Instant};

use serde_json::{Value, json};

use crate::started::written;

/// A daemon running, and the file of verdicts a test reads of it.
pub struct Running {
    pub child: Child,
    pub verdicts: PathBuf,
}

impl Drop for Running {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

/// Writes `quest`'s file of `items`, each owned by a session outside
/// every sandbox, as `mesh_wait` says one, unless it names its own owner.
pub fn to_dos(dir: &Path, quest: &str, items: &str) {
    let mut items: Vec<Value> = serde_json::from_str(&format!("[{items}]")).unwrap();
    for item in &mut items {
        if item.get("owner").is_none() {
            item["owner"] = json!({"sandbox": "none"});
        }
    }
    let file = dir.join("waiting").join(format!("{quest}.json"));
    written(
        &file,
        &json!({"v": 2, "quest": quest, "items": items}).to_string(),
    );
}

/// The verdicts once `wanted` holds of them, within five seconds.
pub fn until(running: &Running, wanted: impl Fn(&Value) -> bool) -> Value {
    let deadline = Instant::now() + Duration::from_secs(5);
    loop {
        let read = fs::read_to_string(&running.verdicts)
            .ok()
            .and_then(|text| serde_json::from_str::<Value>(&text).ok());
        if let Some(read) = read.as_ref().filter(|r| wanted(r)) {
            return read.clone();
        }
        assert!(Instant::now() < deadline, "never so: {read:?}");
        thread::sleep(Duration::from_millis(50));
    }
}

pub fn state<'a>(verdicts: &'a Value, key: &str) -> Option<&'a str> {
    verdicts["items"][key]["state"].as_str()
}
