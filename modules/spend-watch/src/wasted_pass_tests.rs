//! What a pass says with all the last one kept is what a pass that kept
//! nothing says at the same instant, byte for byte, over a history that
//! moves between them.

use super::tests::{history, turn};
use crate::config::Config;
use crate::daemon::{Steps, Told, pass};
use crate::history::History;
use crate::interface::Hub;
use crate::notices::Quiet;
use crate::picture::Kept;
use crate::status::Writer;
use crate::time::{DAY, HOUR};
use rusqlite::types::Value;

const NOW: f64 = 1_791_988_200.0; // 2026-10-14T14:30:00Z

/// A watch over a history of its own, writing to a folder of its own.
struct Watch {
    dir: tempfile::TempDir,
    history: History,
    writer: Writer,
}

impl Watch {
    /// One over forty days of turns, the old ones let go as a history
    /// that ran those days holds them: hours and no turns.
    fn new() -> Watch {
        let history = history();
        crate::aged::let_go(&history, NOW).expect("old turns go");
        Watch {
            dir: tempfile::tempdir().expect("a folder is made"),
            history,
            writer: Writer::new(),
        }
    }

    /// Its config: a zone half an hour off the hours, so a day starts
    /// inside one, and a budget with an allowance to stand against.
    fn config(&self) -> Config {
        let dir = self.dir.path();
        serde_json::from_value(serde_json::json!({
            "state": dir, "runtime": dir.join("runtime"), "zone": "Asia/Kolkata",
            "sessions": dir.join("sessions"), "runs": dir.join("runs"),
            "registry": dir.join("registry"), "quests": dir.join("quests"),
            "budgets": [{"name": "proxy", "label": "A cap", "kind": "cap", "whose": "employer",
                "default": true, "allowances": [{"name": "week", "allowance": 20,
                "windowHours": 168, "warn": 0.5}]}],
            "notices": {"enable": false, "perWeek": 0, "daily": false}, "weeklyReport": false,
        }))
        .expect("the config reads")
    }

    /// A pass at `now` with `kept`, and all it said, each by its name:
    /// the status but for its heartbeat, which the wall's clock stamps,
    /// the collection and the budgets as they were written, and the
    /// findings as the history keeps them.
    fn pass(&mut self, kept: &mut Kept, now: f64) -> Vec<(&'static str, String)> {
        let (config, mut desk, hub) = (self.config(), Quiet, Hub::new(0));
        let told = Told {
            writer: &mut self.writer,
            desk: &mut desk,
            hub: &hub,
        };
        let mut status = pass(&self.history, &config, told, kept, now, &mut Steps::begun())
            .expect("the pass ends");
        status.heartbeat = 0.0;
        let written = |name: &str| {
            let path = self.dir.path().join("runtime").join(name);
            let text = std::fs::read_to_string(path).expect("the file is written");
            text.replace(&self.dir.path().display().to_string(), "the folder")
        };
        let mut findings = self
            .history
            .db
            .prepare("SELECT * FROM findings ORDER BY key")
            .expect("the findings read");
        let columns = findings.column_count();
        let findings: Vec<Vec<Value>> = findings
            .query_map([], |row| (0..columns).map(|at| row.get(at)).collect())
            .expect("the findings read")
            .collect::<Result<_, _>>()
            .expect("the findings read");
        vec![
            ("status", serde_json::to_string(&status).expect("a status")),
            ("collection", written("collection.json")),
            ("budgets", written("budgets.json")),
            ("findings", format!("{findings:?}")),
        ]
    }
}

/// What moves a history before a pass at an instant, by its name.
type Move = (&'static str, f64, fn(&History));

// Two histories fed alike, one watched by a daemon that carries what it
// kept from pass to pass and one read whole each time: after a turn into
// the hour under way, turns late for hours gone with a session forgotten,
// an hour ending, and two days on with the old turns let go, the two say
// the same status, collection, budgets and findings to the byte.
#[test]
fn a_pass_that_kept_says_what_a_pass_that_kept_nothing_says_to_the_byte() {
    let moves: [Move; 5] = [
        ("nothing", NOW, |_| ()),
        ("a turn into the hour under way", NOW + 300.0, |history| {
            turn(history, "s1", NOW + 10.0, 0.37, 1);
        }),
        (
            "turns late and a session forgotten",
            NOW + 600.0,
            |history| {
                turn(history, "s2", NOW - 3.0 * HOUR, 0.41, 2);
                turn(history, "late", NOW - 50.0 * HOUR, 9.43, 1);
                turn(history, "later", NOW - 20.0 * DAY, 0.39, 1);
                let forgotten = history.forget_copied("s3", NOW - HOUR);
                forgotten.expect("a session is forgotten");
            },
        ),
        ("an hour ending", NOW + HOUR + 300.0, |history| {
            turn(history, "s4", NOW + HOUR + 5.0, 0.47, 4);
        }),
        ("two days on", NOW + 2.0 * DAY + 300.0, |history| {
            crate::aged::let_go(history, NOW + 2.0 * DAY).expect("old turns go");
            turn(history, "s5", NOW + 2.0 * DAY, 0.53, 6);
        }),
    ];
    let (mut keeps, mut whole, mut kept) = (Watch::new(), Watch::new(), Kept::default());
    let mut found = 0;
    for (moved, now, feed) in moves {
        feed(&keeps.history);
        feed(&whole.history);
        let said = keeps.pass(&mut kept, now);
        let fresh = whole.pass(&mut Kept::default(), now);
        for ((name, kept), (_, whole)) in said.iter().zip(&fresh) {
            assert_eq!(kept, whole, "the {name} after {moved}");
        }
        found = said[3].1.matches("Text").count();
    }
    assert!(found > 0, "no finding was kept to tell the two apart by");
}
