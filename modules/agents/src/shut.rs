//! The sessions other machines run whose window here shut under them,
//! kept so each is offered to reopen for as long as it still runs there
//! (reopen.rs). His laptop fell from wire to wifi, the two windows he had
//! on rooms' sessions shut, the sessions ran on, and nothing said which
//! they were (Joel, 2026-12-09: "i don't remember what they were and i
//! need to intract with them").
//!
//! - The shell says a join that ended by no key of his, and each join it
//!   opens (Sessions.qml's joinEnded and joined), naming only the
//!   session's address. What's kept is read from the node's own record of
//!   it, so no ask says the words Reopen runs.
//! - One is kept until a window joins it again, Joel forgets it, or it
//!   ends where it runs; never more than `SHUT_MOST`, the oldest let go.
//! - It's offered by the words its record joins it by now: its machine was
//!   likely out of reach as its window shut, when the record has none.

use std::collections::HashMap;

use serde_json::{Value, json};

use crate::reopen::Kept;
use crate::session::Session;

/// The way of one whose window here shut under it.
pub const SHUT: &str = "shut";

/// The most kept whose window shut, the oldest let go past it, so the
/// file never grows on a machine whose rooms never end their sessions.
const SHUT_MOST: usize = 32;

impl Kept {
    /// A window here on the session of `record`, the node's record of one
    /// another machine runs, shut under it at `at`: kept as an entry
    /// restore.json would name, by the fields a reopening reads, in place
    /// of any kept of its address. What Joel forgot stays forgotten, since
    /// any program may ask this: reopen.rs offers one whose window shut
    /// whatever he forgot of the file. It goes by pi's id for it where
    /// its presence says one, else by the node's.
    /// Whether it was kept: not one the node names no id, address or
    /// machine of.
    pub fn shut(&mut self, record: &Value, at: &str) -> bool {
        let session = Session(record);
        let (address, machine) = (session.address(), session.machine());
        let keyed = record["key"]
            .as_str()
            .and_then(|key| key.strip_prefix("session:"));
        let id = [Some(session.id()), record["id"].as_str(), keyed]
            .into_iter()
            .flatten()
            .find(|id| !id.is_empty())
            .unwrap_or("");
        if id.is_empty() || address.is_empty() || machine.is_empty() {
            return false;
        }
        let one = json!({
            "id": id, "address": address, "machine": machine,
            "title": session.named().0, "quest": session.quest(), "cwd": "",
            "attach": joins_by(record),
            SHUT: {"from": machine, "at": at},
        });
        self.shut.retain(|kept| kept["address"] != address);
        self.shut.push(one);
        let over = self.shut.len().saturating_sub(SHUT_MOST);
        self.shut.drain(..over);
        true
    }

    /// A window here joined the session at `address` again, so it's
    /// offered no more. Whether one was kept of it.
    pub fn joined(&mut self, address: &str) -> bool {
        let kept = self.shut.len();
        self.shut.retain(|one| one["address"] != address);
        self.shut.len() != kept
    }

    /// What's kept, with only those whose window closed that still run on
    /// another machine, `far` the node's record of each that does, by its
    /// address: one that ended there has nothing left to join. Each is
    /// given the words its record joins it by now, where it has them, so
    /// Reopen runs what Go To would.
    #[must_use]
    pub fn running(&self, far: &HashMap<&str, &Value>) -> Self {
        let mut kept = self.clone();
        kept.shut.retain_mut(|one| {
            let Some(record) = one["address"].as_str().and_then(|at| far.get(at)) else {
                return false;
            };
            let words = joins_by(record);
            if !words.is_null() {
                one["attach"] = words;
            }
            true
        });
        kept
    }
}

/// Whether the node's `record` of a session says another machine runs it.
pub fn runs_elsewhere(record: &Value) -> bool {
    !Session(record).here() && record["standing"] == "running"
}

/// The sessions other machines run, each the node's record of it by its
/// address, of `records`.
pub fn far<'a>(records: impl Iterator<Item = &'a Value>) -> HashMap<&'a str, &'a Value> {
    records
        .filter(|one| runs_elsewhere(one))
        .map(|one| (Session(one).address(), one))
        .filter(|(address, _)| !address.is_empty())
        .collect()
}

/// The words that join a session another machine runs, as its record says
/// them: a list as it is, or one line as a login shell runs it
/// (Sessions.qml's joinElsewhere); null where it says none.
fn joins_by(record: &Value) -> Value {
    match &record["attach"] {
        Value::Array(words) if !words.is_empty() && words.iter().all(Value::is_string) => {
            json!(words)
        }
        Value::String(line) if !line.is_empty() => json!(["zsh", "-lic", line]),
        _ => Value::Null,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::reopen::offered;

    /// The node's record of a session the room `harbour` runs.
    fn room(id: &str, address: &str) -> Value {
        json!({"machine": "harbour", "here": false, "standing": "running",
            "attach": ["ssh", "-t", "harbour", "mycelium", "attach", id],
            "presence": {"session": id, "addresses": [address],
                "title": format!("On {address}"), "questInfo": {"id": "QEST-REEF"}}})
    }

    fn ids(records: &[Value]) -> Vec<&str> {
        records
            .iter()
            .filter_map(|one| one["session"]["id"].as_str())
            .collect()
    }

    fn offered_of(kept: &Kept, records: &[&Value]) -> Vec<Value> {
        let running = kept.running(&far(records.iter().copied()));
        offered(None, "this-one", &running, &[])
    }

    #[test]
    fn one_whose_window_closed_is_offered_while_it_still_runs_elsewhere() {
        let mut kept = Kept::default();
        let skiff = room("r-skiff", "SKIFF1");
        let dory = room("r-dory", "DORY02");
        assert!(kept.shut(&skiff, "2026-12-09T01:24:07.000Z"), "one is kept");
        assert!(kept.shut(&dory, "2026-12-09T01:24:09.000Z"), "and another");
        let all = offered_of(&kept, &[&skiff, &dory]);
        assert_eq!(ids(&all), ["r-dory", "r-skiff"], "the newest first");
        assert_eq!(
            all[1]["session"],
            json!({"id": "r-skiff", "address": "SKIFF1", "machine": "harbour",
                "title": "On SKIFF1", "quest": "QEST-REEF", "cwd": "",
                "attach": ["ssh", "-t", "harbour", "mycelium", "attach", "r-skiff"],
                "shut": {"from": "harbour", "at": "2026-12-09T01:24:07.000Z"}}),
            "as restore.json names one held elsewhere, by the node's own record"
        );
        // One that ended there, or runs here now, is offered no more.
        let mut ended = skiff.clone();
        ended["standing"] = json!("closed");
        let mut here = skiff.clone();
        here["here"] = json!(true);
        assert_eq!(ids(&offered_of(&kept, &[&ended, &dory])), ["r-dory"]);
        assert_eq!(ids(&offered_of(&kept, &[&here, &dory])), ["r-dory"]);
        // One joined again is let go, once.
        assert_eq!(
            (kept.joined("DORY02"), kept.joined("DORY02")),
            (true, false)
        );
        assert_eq!(ids(&offered_of(&kept, &[&skiff, &dory])), ["r-skiff"]);
        // Forgotten, it goes, and its window closing again offers it again.
        kept.forget("r-skiff", None);
        assert_eq!((kept.shut.len(), kept.forgotten.len()), (0, 0));
        kept.forgotten.push("r-skiff".into());
        assert!(
            kept.shut(&skiff, "2026-12-09T02:00:00.000Z"),
            "one forgotten is kept when its window closes again"
        );
        assert_eq!(ids(&offered_of(&kept, &[&skiff, &dory])), ["r-skiff"]);
        assert_eq!(kept.forgotten, ["r-skiff"], "and no ask un-forgets");
    }

    #[test]
    fn one_closed_is_joined_by_the_words_its_record_has_now() {
        let mut kept = Kept::default();
        // Out of reach as its window closed, its record has no words: kept,
        // and offered only once its record has them again, by those.
        let mut skiff = room("r-skiff", "SKIFF1");
        skiff["attach"] = Value::Null;
        skiff["state"] = json!("unreachable");
        assert!(
            kept.shut(&skiff, "2026-12-09T01:24:07.000Z"),
            "one out of reach is kept with no words"
        );
        assert_eq!(
            ids(&offered_of(&kept, &[&skiff])),
            Vec::<&str>::new(),
            "no words to join it by, so none to run"
        );
        let mut back = skiff.clone();
        back["attach"] = json!("mycelium attach r-skiff");
        assert_eq!(
            offered_of(&kept, &[&back])[0]["session"]["attach"],
            json!(["zsh", "-lic", "mycelium attach r-skiff"]),
            "one line is run by a login shell, as Go To runs it"
        );
        // Words kept as its window closed give way to its record's now.
        let mut moved = back.clone();
        moved["attach"] = json!(["mycelium", "attach", "r-skiff"]);
        assert!(
            kept.shut(&back, "2026-12-09T01:26:00.000Z"),
            "kept again with the words it had then"
        );
        assert_eq!(
            offered_of(&kept, &[&moved])[0]["session"]["attach"],
            json!(["mycelium", "attach", "r-skiff"])
        );
    }

    #[test]
    fn none_is_kept_unnamed_or_twice_or_past_the_most() {
        let mut kept = Kept::default();
        for field in ["machine", "presence"] {
            let mut nameless = room("r-none", "NONE01");
            nameless[field] = json!("");
            assert!(
                !kept.shut(&nameless, "2026-12-09T01:25:00.000Z"),
                "no {field}"
            );
        }
        // One whose presence says no id of pi's goes by the node's for it.
        let mut unsaid = room("r-none", "NONE01");
        unsaid["presence"] = json!({"addresses": ["NONE01"]});
        assert!(!kept.shut(&unsaid, "2026-12-09T01:25:00.000Z"), "no id");
        unsaid["key"] = json!("session:r-keyed");
        assert!(
            kept.shut(&unsaid, "2026-12-09T01:25:00.000Z"),
            "kept by its key"
        );
        unsaid["id"] = json!("r-node");
        assert!(
            kept.shut(&unsaid, "2026-12-09T01:25:01.000Z"),
            "kept by the node's id"
        );
        assert_eq!(kept.shut[0]["id"], "r-node");
        kept.forget("r-node", None);
        let skiff = room("r-skiff", "SKIFF1");
        for at in ["2026-12-09T01:24:07.000Z", "2026-12-09T01:26:00.000Z"] {
            assert!(kept.shut(&skiff, at), "kept at {at}");
        }
        assert_eq!(kept.shut.len(), 1, "the newest of an address alone");
        assert_eq!(kept.shut[0]["shut"]["at"], "2026-12-09T01:26:00.000Z");
        for at in 0..=SHUT_MOST {
            let one = room(&format!("r-{at}"), &format!("ROOM{at:02}"));
            let when = format!("2026-12-09T03:00:{at:02}.000Z");
            assert!(kept.shut(&one, &when), "kept at {when}");
        }
        assert_eq!(kept.shut.len(), SHUT_MOST);
        assert_eq!(kept.shut[0]["id"], "r-1", "the oldest let go");
    }
}
