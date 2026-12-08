//! The landings the daemon has seen in a session's presence, kept in a
//! file of its own, so one outlives the presence that said it.
//!
//! A presence keeps a session's newest five landings (the harness's
//! landings.ts), and the realm's node serves the landing records of this
//! machine's sessions only. So a landing by a session on another machine
//! reached Landed and To Try by its presence alone, and left both once
//! that session landed five more things: on 8 December 2026 a landing
//! asking Joel to try something, made on a cloud machine at 05:47Z, was in
//! neither by 08:16Z, its lander five landings on.
//!
//! Each landing a session's presence says is kept here as the node keeps
//! one, with its session's id, address, quest and machine. One a presence
//! takes back is let go: it's no longer among what the presence says
//! while an older one still is, which neither the five nor the presence's
//! day explains. A session started again says none at first, and then
//! only what it lands after, so what it said before is kept. Those a week
//! old go as a new one is kept, which is often enough to bound the file
//! and spares weighing every one's age each time a presence is written.

use std::collections::BTreeMap;
use std::fs;
use std::io;
use std::path::Path;

use serde_json::{Value, json};

use crate::clock;
use crate::session::Session;

/// The file they're kept in, beside what Joel has read of the landings.
pub const FILE: &str = "landings-seen.json";

/// How long a landing seen is kept, from when it landed, in ms: a week,
/// which Landed's days reach back past.
const KEPT_FOR_MS: i64 = 7 * 24 * 60 * 60 * 1000;

/// How many are kept at the most, the newest, so the file stays bounded
/// whatever the presences say.
const MOST: usize = 2000;

/// The landings seen, each by its session and what it says.
#[derive(Debug, Default, Clone, PartialEq)]
pub struct Seen {
    by: BTreeMap<String, Value>,
}

fn text(one: &Value, field: &str) -> String {
    one[field].as_str().unwrap_or_default().to_owned()
}

/// The name a landing of the session going `by` is kept under: who landed
/// it, what, and when, as Landed keys one (landed.rs).
fn key_of(by: &str, one: &Value) -> String {
    let at = match &one["at"] {
        Value::String(at) => at.clone(),
        other => other.to_string(),
    };
    format!("{by} {} {at}", text(one, "ref"))
}

impl Seen {
    /// What `path` keeps, or none seen when it isn't there or can't be
    /// read whole.
    #[must_use]
    pub fn read(path: &Path) -> Self {
        let by = fs::read(path)
            .ok()
            .and_then(|bytes| serde_json::from_slice::<Value>(&bytes).ok())
            .and_then(|said| said["seen"].as_object().cloned())
            .map(|seen| seen.into_iter().collect())
            .unwrap_or_default();
        Self { by }
    }

    /// Writes what's seen to `path` whole, renamed into place, so a daemon
    /// started again reads it as it was.
    ///
    /// # Errors
    ///
    /// When its folder can't be made or the file can't be written.
    pub fn write(&self, path: &Path) -> io::Result<()> {
        if let Some(folder) = path.parent() {
            fs::create_dir_all(folder)?;
        }
        let writing = path.with_extension("json.new");
        fs::write(&writing, json!({"seen": self.by}).to_string())?;
        fs::rename(&writing, path)
    }

    /// Each landing kept, as the node serves one of its own.
    pub fn records(&self) -> impl Iterator<Item = &Value> {
        self.by.values()
    }

    /// Takes what `session`'s presence says at `now`, in ms: keeps each
    /// landing of its not yet kept, lets go of one it took back, and says
    /// whether anything moved.
    pub fn take(&mut self, session: Session, now: i64) -> bool {
        let by = if session.id().is_empty() {
            session.address()
        } else {
            session.id()
        };
        let Some(landings) = session
            .presence()
            .and_then(|presence| presence["landings"].as_array())
            .filter(|landings| !landings.is_empty() && !by.is_empty())
        else {
            return false;
        };
        let said: Vec<String> = landings.iter().map(|one| key_of(by, one)).collect();
        let oldest = landings
            .iter()
            .filter_map(|one| clock::ms_of(&one["at"]))
            .min();
        let theirs = format!("{by} ");
        let taken_back: Vec<String> = self
            .by
            .range(theirs.clone()..)
            .take_while(|(key, _)| key.starts_with(&theirs))
            .filter(|(key, kept)| {
                !said.contains(key)
                    && oldest
                        .zip(clock::ms_of(&kept["at"]))
                        .is_some_and(|(oldest, at)| at > oldest)
            })
            .map(|(key, _)| key.clone())
            .collect();
        let mut changed = !taken_back.is_empty();
        for key in &taken_back {
            self.by.remove(key);
        }
        let mut kept_anew = false;
        for (key, one) in said.into_iter().zip(landings) {
            self.by.entry(key).or_insert_with(|| {
                kept_anew = true;
                let mut kept = one.clone();
                kept["session"] = json!(session.id());
                kept["address"] = json!(session.address());
                if kept["quest"].as_str().is_none_or(str::is_empty) {
                    kept["quest"] = json!(session.quest());
                }
                if kept["machine"].as_str().is_none_or(str::is_empty) {
                    kept["machine"] = json!(session.machine());
                }
                kept
            });
        }
        if kept_anew {
            self.bound(now);
            changed = true;
        }
        changed
    }

    /// Lets go of those a week old at `now`, and of the oldest past the
    /// most kept.
    fn bound(&mut self, now: i64) {
        self.by.retain(|_, kept| {
            clock::ms_of(&kept["at"]).is_some_and(|at| now.saturating_sub(at) < KEPT_FOR_MS)
        });
        if self.by.len() > MOST {
            let mut ages: Vec<i64> = self
                .by
                .values()
                .filter_map(|kept| clock::ms_of(&kept["at"]))
                .collect();
            ages.sort_unstable_by(|one, other| other.cmp(one));
            let newest_kept = ages[MOST - 1];
            self.by
                .retain(|_, kept| clock::ms_of(&kept["at"]).is_some_and(|at| at >= newest_kept));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Noon in UTC on 10 November 2026.
    const NOON: i64 = 1_794_312_000_000;

    fn landing(number: i64) -> Value {
        json!({"ref": format!("o#{number}"), "what": format!("Change {number}"),
            "person": "Try the bar.", "at": NOON + number * 60_000})
    }

    fn session(landings: &[Value]) -> Value {
        json!({"key": "session:p", "standing": "running", "here": false, "machine": "skiff",
            "presence": {"addresses": ["P"], "session": "s-p", "quest": "QEST-P",
                "landings": landings}})
    }

    fn refs(seen: &Seen) -> Vec<String> {
        let mut refs: Vec<String> = seen.records().map(|one| text(one, "ref")).collect();
        refs.sort();
        refs
    }

    #[test]
    fn a_landing_outlives_the_five_its_presence_keeps() {
        let mut seen = Seen::default();
        let first = session(&[landing(1)]);
        assert!(
            seen.take(Session(&first), NOON + 600_000),
            "a landing first said wasn't told as moving what's kept"
        );
        let later: Vec<Value> = (2..=6).rev().map(landing).collect();
        let five_on = session(&later);
        seen.take(Session(&five_on), NOON + 600_000);
        assert_eq!(
            refs(&seen),
            ["o#1", "o#2", "o#3", "o#4", "o#5", "o#6"],
            "the first landing left with the presence's five"
        );
        let kept = seen
            .records()
            .find(|one| one["ref"] == "o#1")
            .expect("the first landing kept");
        assert_eq!(
            [
                text(kept, "session"),
                text(kept, "address"),
                text(kept, "quest"),
                text(kept, "machine"),
                text(kept, "person")
            ],
            ["s-p", "P", "QEST-P", "skiff", "Try the bar."],
            "it's kept as the node keeps one, saying who landed it and where"
        );
        assert!(
            !seen.take(Session(&five_on), NOON + 600_000),
            "the same presence heard again moved what's kept"
        );
    }

    #[test]
    fn a_landing_its_presence_took_back_is_let_go() {
        let mut seen = Seen::default();
        let three = session(&[landing(3), landing(2), landing(1)]);
        seen.take(Session(&three), NOON + 600_000);
        let without = session(&[landing(3), landing(1)]);
        assert!(
            seen.take(Session(&without), NOON + 600_000),
            "taking one back moved nothing"
        );
        assert_eq!(
            refs(&seen),
            ["o#1", "o#3"],
            "one no longer said, though an older one still is, was kept"
        );
    }

    #[test]
    fn a_lander_started_again_keeps_what_it_said_before() {
        let mut seen = Seen::default();
        let before = session(&[landing(2), landing(1)]);
        seen.take(Session(&before), NOON + 600_000);
        let started_again = session(&[]);
        seen.take(Session(&started_again), NOON + 600_000);
        let lands_anew = session(&[landing(9)]);
        seen.take(Session(&lands_anew), NOON + 600_000);
        assert_eq!(
            refs(&seen),
            ["o#1", "o#2", "o#9"],
            "what it said before it started again went with its presence"
        );
    }

    #[test]
    fn a_landing_a_week_old_goes_as_a_new_one_is_kept_and_the_rest_read_back() {
        let mut seen = Seen::default();
        let two = session(&[landing(2), landing(1)]);
        seen.take(Session(&two), NOON + 600_000);
        let path = std::env::temp_dir()
            .join(format!("agents-seen-{}", std::process::id()))
            .join(FILE);
        seen.write(&path).expect("kept");
        let mut read = Seen::read(&path);
        let _ = fs::remove_dir_all(path.parent().expect("its folder"));
        assert_eq!(
            refs(&read),
            ["o#1", "o#2"],
            "what was written isn't read back"
        );
        let week_on = NOON + 60_000 + KEPT_FOR_MS;
        let mut newer = landing(9);
        newer["at"] = json!(week_on);
        read.take(Session(&session(&[newer])), week_on);
        assert_eq!(refs(&read), ["o#2", "o#9"], "one a week old was kept");
    }

    #[test]
    fn the_oldest_past_the_most_kept_go() {
        let mut seen = Seen::default();
        let past: Vec<Value> = (0..=i64::try_from(MOST).expect("a count"))
            .map(landing)
            .collect();
        seen.take(Session(&session(&past)), NOON + 600_000);
        assert_eq!(
            (
                seen.records().count(),
                refs(&seen).contains(&"o#0".to_owned())
            ),
            (MOST, false),
            "more than the most were kept, or the oldest stayed"
        );
    }
}
