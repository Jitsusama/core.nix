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
//! - One is kept until a window joins it again, Joel forgets it, or the
//!   node's record of that very session says it ended on the machine it
//!   ran on, or runs here now (`ended`); never more than `SHUT_MOST`, the
//!   oldest let go. One the node says nothing of is only hidden, since a
//!   record may leave with a machine lost.
//! - It's offered by the words its record joins it by now and no others,
//!   and only while the node says its machine is in reach, whatever
//!   words the record has: Reopen would run words Go To refuses, so it
//!   waits unseen until the machine is back.
//! - A cut told before the node has said its sessions is held until it
//!   has (`Unplaced`): the daemon starts again at each switch, takes asks
//!   before the node answers, and placed against no sessions the cut was
//!   refused and the row never came (#9073's round).

use std::collections::{HashMap, HashSet};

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
    /// of any kept of its address, but for the words that join it, which
    /// are read from its record as it's offered and never kept. What Joel
    /// forgot stays forgotten, since
    /// any program may ask this: reopen.rs offers one whose window shut
    /// whatever he forgot of the file. It goes by pi's id for it where
    /// its presence says one, else by the node's.
    /// Its quest's title is kept beside its name, since its row has to
    /// say what it worked on to a man who no longer knows which it was
    /// (Joel, 2026-12-09: "i don't remember what they were"), and the
    /// record that said it may be out of reach by then.
    /// Whether it was kept: not one the node names no id, address or
    /// machine of.
    pub fn shut(&mut self, record: &Value, at: &str) -> bool {
        let session = Session(record);
        let (address, machine) = (session.address(), session.machine());
        let id = id_of(record);
        if id.is_empty() || address.is_empty() || machine.is_empty() {
            return false;
        }
        let one = json!({
            "id": id, "address": address, "machine": machine,
            "title": session.named().0, "quest": session.quest(), "cwd": "",
            "questTitle": session.quest_title(),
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

    /// Lets go each kept whose session the node's `records` say ended on
    /// the machine it ran on, or runs here now, and that no machine else
    /// runs: nothing is left to join, so it's kept no longer and can't
    /// come back when its address is said running elsewhere again. Only a
    /// record of the kept session itself, by its address and its id, says
    /// so, and one that says `here` in so many words: another session at
    /// its address, a record closed on a machine it was carried from, and
    /// one that says nothing of where it runs each leave it kept, since
    /// the record that ran it may have left with a machine lost. One said
    /// running on another machine than it was kept on is kept on that one
    /// from then. The addresses let go, or none where nothing kept moved.
    pub fn ended<'a>(&mut self, records: impl Iterator<Item = &'a Value>) -> Option<Vec<String>> {
        if self.shut.is_empty() {
            return None;
        }
        let (mut far, mut closed, mut here) = (HashMap::new(), HashSet::new(), HashSet::new());
        for one in records {
            let named = (Session(one).address(), id_of(one));
            if runs_elsewhere(one) {
                far.insert(named, Session(one).machine());
            } else if one["standing"] == "closed" {
                closed.insert((named, Session(one).machine()));
            } else if one["here"] == true {
                here.insert(named);
            }
        }
        let (mut gone, mut moved) = (Vec::new(), false);
        self.shut.retain_mut(|one| {
            let text = |field: &str| one[field].as_str().unwrap_or("").to_owned();
            let (address, id, ran) = (text("address"), text("id"), text("machine"));
            let named = (address.as_str(), id.as_str());
            if let Some(machine) = far.get(&named) {
                if !machine.is_empty() && *machine != ran {
                    one["machine"] = json!(machine);
                    moved = true;
                }
                return true;
            }
            let over = here.contains(&named) || closed.contains(&(named, ran.as_str()));
            if over {
                gone.push(address);
            }
            !over
        });
        (moved || !gone.is_empty()).then_some(gone)
    }

    /// What's kept, with only those whose window closed that still run on
    /// another machine, `far` the node's record of each that does, by its
    /// address: one that ended there has nothing left to join, one whose
    /// address another session has now is not the one kept, and one whose
    /// machine the node says is out of reach can't be joined yet, whatever
    /// words its record has. Each is given the machine and the words its
    /// record joins it by now, none where it has none, so Reopen runs
    /// what Go To would and never words kept from before.
    #[must_use]
    pub fn running(&self, far: &HashMap<&str, &Value>) -> Self {
        let mut kept = self.clone();
        kept.shut.retain_mut(|one| {
            let Some(record) = one["address"].as_str().and_then(|at| far.get(at)) else {
                return false;
            };
            if one["id"] != id_of(record) || !Session(record).reachable() {
                return false;
            }
            one["attach"] = joins_by(record);
            one["machine"] = json!(Session(record).machine());
            true
        });
        kept
    }
}

/// The cuts told before the node had said its sessions, each an address
/// and when, held until it has: never more than `SHUT_MOST`, nor an
/// address longer than `ADDRESS_MOST`, since any program may tell one.
#[derive(Default)]
pub struct Unplaced {
    heard: bool,
    held: Vec<(String, i64)>,
}

/// The longest address a cut is held by.
const ADDRESS_MOST: usize = 64;

impl Unplaced {
    /// Holds the cut at `address`, told at `now`, where the node hasn't
    /// yet said its sessions, in place of any held of that address.
    /// Whether it's held: not once the node has, when a cut that names no
    /// session running elsewhere names none.
    pub fn hold(&mut self, address: &str, now: i64) -> bool {
        if self.heard || address.is_empty() || address.len() > ADDRESS_MOST {
            return false;
        }
        self.joined(address);
        self.held.push((address.to_owned(), now));
        let over = self.held.len().saturating_sub(SHUT_MOST);
        self.held.drain(..over);
        true
    }

    /// A window joined the session at `address` again, so a cut held of
    /// it from before is no cut now.
    pub fn joined(&mut self, address: &str) {
        self.held.retain(|(held, _)| held != address);
    }

    /// The node has said its sessions: the cuts held, to place against
    /// them, the oldest first. None is held from here on.
    pub fn placed(&mut self) -> Vec<(String, i64)> {
        self.heard = true;
        std::mem::take(&mut self.held)
    }
}

/// Whether the session of `record`, kept, can be offered now: its machine
/// in reach and its record saying words that join it.
pub fn joinable(record: &Value) -> bool {
    Session(record).reachable() && !joins_by(record).is_null()
}

/// The id one is kept by: pi's for it where the presence of `record` says
/// one, else the node's.
fn id_of(record: &Value) -> &str {
    let keyed = record["key"]
        .as_str()
        .and_then(|key| key.strip_prefix("session:"));
    [Some(Session(record).id()), record["id"].as_str(), keyed]
        .into_iter()
        .flatten()
        .find(|id| !id.is_empty())
        .unwrap_or("")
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
                "title": "On SKIFF1", "quest": "QEST-REEF", "cwd": "", "questTitle": "",
                "attach": ["ssh", "-t", "harbour", "mycelium", "attach", "r-skiff"],
                "shut": {"from": "harbour", "at": "2026-12-09T01:24:07.000Z"}}),
            "as restore.json names one held elsewhere, by the node's own record"
        );
        // Its quest's title is kept as its record said it when the window shut.
        let mut titled = room("r-punt", "PUNT03");
        titled["presence"]["questInfo"]["title"] = json!("Reef Survey");
        let mut apart = Kept::default();
        assert!(
            apart.shut(&titled, "2026-12-09T01:24:11.000Z"),
            "one is kept"
        );
        assert_eq!(
            apart.shut[0]["questTitle"], "Reef Survey",
            "what it worked on is kept for its row to say"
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
        // One the last boot's file names too goes at the one press, the
        // file's row with it.
        let listed = json!({"boot": "the-last", "sessions": [{"id": "r-dory",
            "address": "DORY02", "machine": "harbour", "cwd": "",
            "attach": ["mycelium", "attach", "r-dory"]}]});
        assert!(kept.shut(&dory, "2026-12-09T01:30:00.000Z"), "shut again");
        let both = |kept: &Kept| {
            let running = kept.running(&far([&dory].into_iter()));
            offered(Some(&listed), "this-one", &running, &[])
        };
        assert_eq!(ids(&both(&kept)), ["r-dory"], "offered once, as the boot's");
        kept.forget("r-dory", Some(&listed));
        assert_eq!(
            ids(&both(&kept)),
            Vec::<&str>::new(),
            "one press forgets the one shut and the file's"
        );
        kept.forget("r-skiff", Some(&listed));
        assert_eq!(
            kept.forgotten,
            ["r-dory"],
            "only what the file names is held"
        );
        kept.forgotten.clear();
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
        // The node may say its words still while its machine is out of
        // reach (session.rs's fixture of what it sends): none to run yet.
        let mut worded = skiff.clone();
        worded["attach"] = json!("mycelium attach r-skiff");
        assert_eq!(
            (joinable(&worded), ids(&offered_of(&kept, &[&worded]))),
            (false, Vec::<&str>::new()),
            "out of reach it isn't offered, whatever words its record has"
        );
        let mut back = worded.clone();
        back["state"] = json!("running");
        assert!(joinable(&back), "in reach with words, it can be joined");
        assert_eq!(
            offered_of(&kept, &[&back])[0]["session"]["attach"],
            json!(["zsh", "-lic", "mycelium attach r-skiff"]),
            "one line is run by a login shell, as Go To runs it"
        );
        // The words it had as its window closed give way to its record's
        // now, on the machine that runs it now.
        let mut moved = back.clone();
        moved["attach"] = json!(["mycelium", "attach", "r-skiff"]);
        moved["machine"] = json!("quay");
        assert!(
            kept.shut(&back, "2026-12-09T01:26:00.000Z"),
            "kept again while it had words"
        );
        let now = offered_of(&kept, &[&moved]);
        assert_eq!(
            (&now[0]["session"]["attach"], &now[0]["session"]["machine"]),
            (&json!(["mycelium", "attach", "r-skiff"]), &json!("quay"))
        );
        // Out of reach since, its record has none: no words of before run.
        assert_eq!(
            ids(&offered_of(&kept, &[&skiff])),
            Vec::<&str>::new(),
            "words it had as its window closed are never run"
        );
        assert_eq!(kept.shut[0].get("attach"), None, "and none are kept");
        // Another session at its address is not the one kept.
        let other = room("r-other", "SKIFF1");
        assert_eq!(ids(&offered_of(&kept, &[&other])), Vec::<&str>::new());
    }

    #[test]
    fn one_that_ended_where_it_ran_is_kept_no_longer() {
        let mut kept = Kept::default();
        let skiff = room("r-skiff", "SKIFF1");
        let dory = room("r-dory", "DORY02");
        let punt = room("r-punt", "PUNT03");
        for one in [&skiff, &dory, &punt] {
            assert!(kept.shut(one, "2026-12-09T01:24:07.000Z"), "each is kept");
        }
        // Said as before, or not said at all, each stays: a record may
        // leave with a machine lost.
        assert_eq!(kept.ended([&skiff, &dory].into_iter()), None, "none ended");
        assert_eq!(kept.shut.len(), 3);
        // One closed where it ran goes, as does one that runs here now;
        // one carried, closed here while another machine runs it, stays.
        let mut closed = skiff.clone();
        closed["standing"] = json!("closed");
        let mut here = dory.clone();
        here["here"] = json!(true);
        let mut left = punt.clone();
        left["standing"] = json!("closed");
        left["here"] = json!(true);
        left["machine"] = json!("this-one");
        assert_eq!(
            kept.ended([&closed, &here, &left, &punt].into_iter()),
            Some(vec!["SKIFF1".to_owned(), "DORY02".to_owned()]),
            "two ended, and are named"
        );
        let still = |kept: &Kept| -> Vec<String> {
            let named = |one: &Value| one["id"].as_str().map(str::to_owned);
            kept.shut.iter().filter_map(named).collect()
        };
        assert_eq!(still(&kept), ["r-punt"]);
        // Its machine lost and its record gone with it, what's left says
        // nothing of the one kept: the record closed here it was carried
        // from, another session closed at its address, and a record that
        // says nothing of where it runs (#9073's round).
        let mut other = room("r-other", "PUNT03");
        other["standing"] = json!("closed");
        let mut unsaid = punt.clone();
        unsaid.as_object_mut().expect("a record").remove("here");
        for (one, what) in [
            (&left, "closed on the machine it left"),
            (&other, "another's"),
            (&unsaid, "here unsaid"),
        ] {
            assert_eq!(kept.ended([one].into_iter()), None, "{what}");
        }
        assert_eq!(still(&kept), ["r-punt"]);
        // Said running on another machine, it's kept on that one, so the
        // record closed where it ran before lets nothing go, and one
        // closed where it runs now does.
        let mut carried = punt.clone();
        carried["machine"] = json!("quay");
        assert_eq!(
            kept.ended([&carried].into_iter()),
            Some(Vec::new()),
            "kept on the machine that runs it now, none let go"
        );
        let mut before = punt.clone();
        before["standing"] = json!("closed");
        assert_eq!(
            kept.ended([&before].into_iter()),
            None,
            "closed where it was"
        );
        carried["standing"] = json!("closed");
        assert_eq!(
            kept.ended([&carried].into_iter()),
            Some(vec!["PUNT03".to_owned()]),
            "closed where it ran"
        );
        // Running elsewhere again at its address, it doesn't come back.
        assert_eq!(
            ids(&offered_of(&kept, &[&skiff, &dory, &punt])),
            Vec::<&str>::new()
        );
    }

    #[test]
    fn a_cut_told_before_the_node_says_its_sessions_is_held_until_it_has() {
        // The newest of an address, none after the node has said, and
        // none of a session joined again meanwhile.
        let mut unplaced = Unplaced::default();
        let long = "A".repeat(ADDRESS_MOST + 1);
        let held: Vec<bool> = ["SKIFF1", "", long.as_str(), "DORY02", "SKIFF1"]
            .into_iter()
            .zip(1..)
            .map(|(address, at)| unplaced.hold(address, at))
            .collect();
        assert_eq!(held, [true, false, false, true, true]);
        unplaced.joined("DORY02");
        assert_eq!(unplaced.placed(), [("SKIFF1".to_owned(), 5)]);
        assert!(!unplaced.hold("SKIFF1", 6), "none once the node has said");
        assert_eq!(unplaced.placed(), []);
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
