//! Whether a seat is on what it holds now, as the day reads it, for a
//! reader that asks of a few seats between days: the launcher's Asked For
//! (axes/asked.rs), read each minute while Joel looks. The rule is the
//! day's own (gone.rs's `at_work`, with a resuming host's sessions taken
//! as running, seats.rs), so a seat never reads on it in one place and off
//! it in the other. Only what it reads is narrower: a log is read for a
//! seat whose presence names no turn in the last half day, where the log
//! alone decides, and for no other session.
//!
//! The two differ once, on purpose: after a half day with no session at
//! work anywhere the day says nothing of anyone, since being quiet says
//! nothing of a seat leaving its work, while this reads every seat as
//! not on it, which is what a view of now is asked (#8227's light round,
//! F28).

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;

use super::{gone, seats};
use crate::hour::measures;
use crate::mesh::{self, Mesh, Presence, Rosters};

/// What says whether a seat is at work, read once.
pub struct Standing {
    presences: Vec<Presence>,
    logged: BTreeMap<String, i64>,
    here: String,
    boot: String,
    rosters: Rosters,
    resuming: BTreeSet<String>,
    now: i64,
}

impl Standing {
    /// Reads `mesh` at `now` for the seats `asked` of, and what their
    /// session logs under `logs` hold where a log decides. With no logs
    /// folder known, a seat reads by its presence alone.
    #[must_use]
    pub fn read(mesh: &Mesh, logs: Option<&Path>, asked: &BTreeSet<&str>, now: i64) -> Self {
        let presences = mesh.all();
        let since = now - gone::QUIET_AT_MOST;
        let logged = logs.map_or_else(BTreeMap::new, |logs| {
            mesh::logs_held_of(logs, since, &by_their_logs(asked, &presences, now)).worked
        });
        let boot = match fs::read_to_string("/proc/sys/kernel/random/boot_id") {
            Ok(boot) => boot.trim().to_owned(),
            Err(why) => {
                eprintln!(
                    "cadence: this boot's id couldn't be read, so a session here reads \
                     as not running by its process: {why}"
                );
                String::new()
            }
        };
        let hosts = measures::hosts_resumed(now);
        if hosts.is_none() {
            eprintln!(
                "cadence: the pi hosts here couldn't be listed, so a session whose host \
                 is resuming it reads as not running"
            );
        }
        Self {
            logged,
            here: terminal_kit::environment::machine(),
            boot,
            rosters: mesh.rostered(now),
            resuming: seats::resuming(&hosts.unwrap_or_default(), now),
            presences,
            now,
        }
    }

    /// Whether `address`'s seat is on what it holds, as the day reads it.
    #[must_use]
    pub fn on(&self, address: &str) -> bool {
        let by_pid = |p: &Presence| {
            mesh::running(p, &self.boot, &self.rosters, |pid| {
                Path::new(&format!("/proc/{pid}")).exists()
            })
        };
        let running =
            |p: &Presence| seats::runs(p, &self.here, &self.resuming, &self.rosters, &by_pid);
        let runs = |p: &Presence| gone::seated(p, &self.here, self.now, &running);
        gone::at_work(address, &self.presences, &self.logged, &runs, self.now)
    }
}

/// The sessions of the seats `asked` of whose logs decide whether they
/// work at `now`: each one's newest presence that names no turn ended in
/// the last half day, as midnight or its host's restart leaves it.
fn by_their_logs<'a>(
    asked: &BTreeSet<&str>,
    presences: &'a [Presence],
    now: i64,
) -> BTreeSet<&'a str> {
    let lately = |at: i64| (0..=gone::QUIET_AT_MOST).contains(&(now - at));
    asked
        .iter()
        .filter_map(|address| gone::newest(address, presences, now))
        .filter(|p| p.last_turn_ended().is_none_or(|at| !lately(at)))
        .map(|p| p.session.as_str())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::DAY;

    /// A session written at `now`, with its last turn's end.
    fn seat(address: &str, now: i64, turn: Option<i64>) -> Presence {
        let stamp = |at: i64| jiff::Timestamp::from_second(at).expect("a time in range");
        let usage = turn.map_or(serde_json::Value::Null, |turn| {
            serde_json::json!({"turns": {"last": {
                "at": stamp(turn).to_string(), "duration_ms": 0}}})
        });
        serde_json::from_value(serde_json::json!({
            "session": format!("s-{address}"),
            "addresses": [address],
            "state": "listening",
            "at": stamp(now).to_string(),
            "usage": usage,
        }))
        .expect("a presence is read from its record")
    }

    #[test]
    fn a_log_is_read_only_for_a_seat_asked_of_whose_presence_names_no_turn_lately() {
        let now = 10 * DAY;
        let presences = [
            seat("TURNED", now, Some(now - 3600)),
            seat("EDGE01", now, Some(now - gone::QUIET_AT_MOST)),
            seat("QUIET1", now, Some(now - gone::QUIET_AT_MOST - 1)),
            seat("CLEARD", now, None),
            seat("AHEAD1", now, Some(now + 3600)),
            seat("OTHER1", now, None),
        ];
        let asked = BTreeSet::from(["TURNED", "EDGE01", "quiet1", "CLEARD", "AHEAD1", "NONE01"]);
        assert_eq!(
            by_their_logs(&asked, &presences, now),
            BTreeSet::from(["s-AHEAD1", "s-CLEARD", "s-QUIET1"]),
            "a seat with a turn in the half day had its log read, one with none, an old \
             one or one dated ahead didn't, or a seat nobody asked of did"
        );
    }
}
