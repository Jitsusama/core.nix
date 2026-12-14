//! What of a session's is truly Joel's: who has something he can do now
//! (`JoelCan`), and whether the one want its presence leads with is his to
//! answer (`asks_joel`), which the row and how a session stands read
//! through `Session::asks`, and the want records read bare; and whether that
//! want only shows him something (`only_shows`). Ported from the shell's
//! Waiting.js, whose cases these tests carry; apart from session.rs since
//! the rule changes with the kinds of want, not with a session's record.

use std::collections::{HashMap, HashSet};

use serde_json::Value;

use crate::address::{capitals, shaped};
use crate::session::{Session, is_set};

/// Who has something Joel can do now, by every name a session's presence
/// might give them: a quest, or a session's own address (Waiting.standing);
/// apart from those, the addresses of the sessions on other machines that
/// say a to-do now (`sayers`), which only an address a presence goes by
/// is matched to, since a folder or a quest may bear the same letters and
/// be another's, and the quests those sessions keep (`kept`), which only
/// the quest a presence has loaded is matched to; and the instant that
/// is judged at, which a want riding out its machine's
/// redial is weighed by (`Session::rides`), with the sessions elsewhere he
/// could join before their machines went out of reach (`joined_still`)
/// and when each was last heard in reach (ride.rs's `reached_still`).
#[derive(Debug, Default)]
pub struct JoelCan {
    names: HashSet<String>,
    sayers: HashSet<String>,
    kept: HashSet<String>,
    at: i64,
    joined: HashSet<String>,
    reached: HashMap<String, i64>,
}

impl JoelCan {
    pub fn contains(&self, name: &str) -> bool {
        self.names.contains(name)
    }

    /// Whether the session that goes by `address` says a to-do now on
    /// another machine.
    pub fn said_by(&self, address: &str) -> bool {
        self.sayers.contains(address)
    }

    /// Whether a session on another machine says a to-do now on `quest`,
    /// which it keeps. No quest at all is kept by nobody.
    pub fn kept_elsewhere(&self, quest: &str) -> bool {
        !quest.is_empty() && self.kept.contains(quest)
    }

    /// The same, judged at `now_ms`, in milliseconds since 1970. One never
    /// given an instant is judged at none, where no want rides anything.
    #[must_use]
    pub fn at(mut self, now_ms: i64) -> Self {
        self.at = now_ms;
        self
    }

    /// The instant it's judged at, or 0 where it was given none.
    pub fn now(&self) -> i64 {
        self.at
    }

    /// The same, knowing the sessions elsewhere that could be joined from
    /// here before their machines went out of reach, by address.
    #[must_use]
    pub fn joining(mut self, joined: &HashSet<String>) -> Self {
        self.joined.clone_from(joined);
        self
    }

    /// Whether the session at `address` could be joined from here before
    /// its machine went out of reach.
    pub fn joined(&self, address: &str) -> bool {
        self.joined.contains(address)
    }

    /// The same, knowing when each session elsewhere was last heard in
    /// reach, by address, in milliseconds since 1970.
    #[must_use]
    pub fn reaching(mut self, reached: &HashMap<String, i64>) -> Self {
        self.reached.clone_from(reached);
        self
    }

    /// When the session at `address` was last heard in reach, or none
    /// where it never was while this daemon ran.
    pub fn reached(&self, address: &str) -> Option<i64> {
        self.reached.get(address).copied()
    }

    /// Who has something Joel can do now, from the to-do daemon's
    /// records (modules/to-do), which judge each to-do `now`, `later` or
    /// `done`: each one now names its quest, the address the harness
    /// keeps its file by (the quest's id's last part), and its owner's.
    ///
    /// A to-do a session on another machine says (`far`, and `of`, who
    /// says it: its address, a slash and its name, where the daemon
    /// could name one) bears a quest and an owner in that session's own
    /// words. Counted as the folder's, a far session that named another
    /// quest made every session of that quest read as waiting on him
    /// (0AC8C136, 2026-12-14). Such a record counts only for its
    /// sayer, by the address it goes by, and for its quest where the
    /// sayer keeps it (`quest_of`); one nobody can be named for counts
    /// for nothing, and so does one whose sayer goes by no address's
    /// shape, a quest's name among them. The sayer is kept apart from
    /// the names (`sayers`): among them, every session that owned a
    /// folder or a quest of the sayer's letters read as waiting on him
    /// too (a council, 2026-12-14). Its address is taken as said: a
    /// presence's addresses are matched to it letter for letter
    /// (`asks_joel`), so one in small letters keeps no quest that
    /// capitals name. The quest it keeps is kept apart as well (`kept`),
    /// and matched only to the quest a presence has loaded: a quest
    /// minted bare is spelt as its keeper's address, so among the names
    /// those letters reached every session that owned a folder so
    /// named, the same fault by another road (a later council, that
    /// day).
    ///
    /// Both words weighed for a far record are its sayer's own, the
    /// address it goes by and the quest it names, so a session
    /// elsewhere that says another keeper's letters for its address
    /// counts for that keeper's quest. Nothing here can tell: the node
    /// takes an address from a presence as said.
    pub fn from_to_dos<'a>(records: impl IntoIterator<Item = &'a Value>) -> Self {
        let mut names = HashSet::new();
        let mut sayers = HashSet::new();
        let mut kept = HashSet::new();
        for record in records {
            if record.get("state").and_then(Value::as_str) != Some("now") {
                continue;
            }
            let quest = quest_of(record);
            if far(record) {
                sayers.extend(sayer(record).map(str::to_owned));
                kept.extend(quest.map(str::to_owned));
                continue;
            }
            names.extend(quest.map(str::to_owned));
            names.extend(quest.map(kept_by));
            let owner = record
                .pointer("/item/owner/address")
                .and_then(Value::as_str);
            names.extend(owner.map(str::to_owned));
        }
        Self {
            names,
            sayers,
            kept,
            at: 0,
            joined: HashSet::new(),
            reached: HashMap::new(),
        }
    }
}

/// Whether a session on another machine said a to-do record: one bearing
/// `of`, who says it, or a `far` that isn't false. The to-do daemon lays
/// both on each such record and neither on the folder's own, and one
/// from before it laid `far` wrote `of` alone. Either in a shape nobody
/// reads (an `of` that is no text, a `far` that is no yes or no) still
/// marks the record: taken for the folder's own, it would count for
/// every session of the quest it names, the reading that counts for
/// most, on the word of a record nobody could read. A mark that is
/// null is one not laid, as a field left out is written by some: read
/// as laid, it dropped a folder's own to-do from every count, with
/// nothing said (a council, 2026-12-14).
fn far(record: &Value) -> bool {
    let laid = |mark: &str| record.get(mark).filter(|mark| !mark.is_null());
    laid("of").is_some() || laid("far").is_some_and(|far| far != false)
}

/// The address of the session on another machine that said a to-do: what
/// `of` holds before its first slash (its address, a slash and its name),
/// where that has an address's shape.
fn sayer(record: &Value) -> Option<&str> {
    let of = record.get("of").and_then(Value::as_str)?;
    of.split('/').next().filter(|sayer| shaped(sayer))
}

/// The address the harness keeps a quest's file by: its id's last part,
/// in the capitals addresses are matched by.
fn kept_by(quest: &str) -> String {
    capitals(quest.rsplit('-').next().unwrap_or(quest))
}

/// The quest a to-do record counts for: the one it names, and where a
/// session on another machine said it (`far`), only where that session
/// keeps the quest, since the quest on such a record is the sayer's own
/// word. Whether a session reads as waiting on Joel and what a quest's
/// drawer and its Close count both ask this, so the two can't disagree
/// on whose a to-do is.
pub fn quest_of(record: &Value) -> Option<&str> {
    let quest = record.pointer("/item/quest").and_then(Value::as_str)?;
    let its_own = !far(record) || sayer(record).is_some_and(|sayer| sayer == kept_by(quest));
    (its_own && !quest.is_empty()).then_some(quest)
}

/// The sessions elsewhere that can be joined from here, by address: each
/// the node gives words to attach to while its machine is in reach, and
/// each `earlier` held whose machine is out of reach now, when the node
/// gives none (mycelium says how to attach only while a link reaches the
/// machine). One no longer among `sessions` is held no more. The shell
/// keeps the same (Rides.js's joinedStill), so a want rides a redial in
/// the Agents row exactly where it rides in For You.
pub fn joined_still<'a, S: std::hash::BuildHasher>(
    earlier: &HashSet<String, S>,
    sessions: impl IntoIterator<Item = Session<'a>>,
) -> HashSet<String> {
    sessions
        .into_iter()
        .filter(|one| !one.here() && !one.address().is_empty())
        .filter(|one| {
            if one.reachable() {
                one.windowed()
            } else {
                earlier.contains(one.address())
            }
        })
        .map(|one| one.address().to_owned())
        .collect()
}

/// The kind of want a secret ask is, as the harness says it and mycelium's
/// node reads it. A miss falls to the kinds that are Joel's, and the want
/// would be served whole, the item it names and the command it's for drawn
/// in Needs You, a shared screen included. So a check holds this line, the
/// shell's and the locked node's to one spelling (checks.nix).
const SECRET_ASK: &str = "secret-ask";

/// Whether a want asks for a secret. Its whole ask is then no words of
/// its session's but what the node reads to release it, the item it
/// names and the command it's for, so nothing that draws a want's
/// whole ask may draw this one's (drawer.rs).
pub fn asks_a_secret(wants: &Value) -> bool {
    wants.get("kind").and_then(Value::as_str) == Some(SECRET_ASK)
}

/// Whether a session's want is truly on Joel (the shell's Waiting.asksJoel). A yes it
/// waits for, or a run stuck without him, only his keys answer. An action
/// stands only while its quest, or the session itself, has something he
/// can do now (`joel_can`), since a presence mirrors every item it keeps,
/// ready or not: by a name it owns or an address it goes by, or, for a
/// to-do it says on another machine, by an address it goes by alone,
/// never by a name it owns, and for one the keeper of its quest says
/// there, by the quest it has loaded alone (`loaded`). A question is
/// his whoever carries its session: the
/// harness keeps in the one want a presence leads with only what it marks
/// his (`forPerson`, its lib/mesh/want.ts), so one standing there is
/// already its verdict, and the rule on who orchestrates a session that
/// once stood here too put every such question to its orchestrator
/// alone (Joel, 2026-12-10: "we should have those cells speaking to us
/// instead of you"). The mark is the harness's alone to set: this
/// reads none on the want a presence leads with, so a presence written
/// by a harness older than it that leads with a question is asked of
/// him too. What a presence lists beside its lead (`wanting`) is taken
/// by the mark alone (wants.rs's `also`), since that list holds what
/// is its orchestrator's and what it waits on from outside as well,
/// and the harness that writes the list marks each entry of it (its
/// lib/mesh/peer.ts), so a listed want with no mark isn't his. A
/// secret a session
/// asks for is never his as a want: the ask itself is put to him where his
/// yes releases it, a session here's as one of For You's things to do
/// (modules/secret-asks' Asks.qml) and one on another machine's by a node
/// given a command for it (mycelium's `--secret-asks-with`, which this
/// tree passes to no node yet). Its want beside that would ask him twice,
/// with no answer here that releases anything; where neither is set up,
/// the session's drawer alone says what it waits for. The harness keeps
/// the kind out of the one want a presence leads with; were one to lead
/// with it, what else the session asks would wait unseen behind it.
pub fn asks_joel(presence: Option<&Value>, joel_can: &JoelCan) -> bool {
    let Some(presence) = presence else {
        return false;
    };
    let Some(wants) = presence.get("wants").filter(|wants| is_set(wants)) else {
        return false;
    };
    let names = |field| {
        presence
            .get(field)
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
            .filter_map(Value::as_str)
    };
    match wants.get("kind").and_then(Value::as_str) {
        Some("action") => {
            names("owns").any(|name| joel_can.contains(name))
                || names("addresses")
                    .filter(|name| shaped(name))
                    .any(|name| joel_can.contains(name) || joel_can.said_by(name))
                || joel_can.kept_elsewhere(loaded(presence))
        }
        Some(SECRET_ASK) => false,
        _ => true,
    }
}

/// The quest a presence says it has loaded, as a session's own is read
/// (`Session::quest`, which a case holds this to): its questInfo's id,
/// else the older `quest`, and never one of its `owns`, which also
/// names its folder, its repositories and its groups.
fn loaded(presence: &Value) -> &str {
    presence
        .pointer("/questInfo/id")
        .and_then(Value::as_str)
        .or_else(|| presence.get("quest")?.as_str())
        .unwrap_or("")
}

/// The one answer a look asking nothing back offers, saying it was seen
/// (the harness's look-want.ts `SEEN`, the shell's Shows.js).
const SEEN: &str = "seen";

/// Whether a want only shows Joel something: a look, which a session on a
/// machine whose looks no launcher reads raises as an approval so that it
/// reaches his at all (the harness's look-want.ts), offering no choice but
/// that it was seen and taking no words of his. It is a thing to read, which
/// the shell lists among his looks (LookWants.js), so its session stands as
/// it would wanting nothing and counts among none that need him, and its
/// want rings no bell (WCJQSG's reading, 2026-12-08, of Joel's word that
/// the top level is for what's important: a review he asked for, posted,
/// read "needs your yes" and counted in "2 need you"). Its want record is
/// still served, since opening the look answers it as seen by that record.
/// A look with choices of its own, or one taking his words, asks him. The
/// shell says the same once (its launcher/Shows.js), and both are held to
/// the one table of cases in tests/only-shows.json.
pub fn only_shows(wants: &Value) -> bool {
    let ask = &wants["ask"];
    let seen_alone = ask["choices"]
        .as_array()
        .is_some_and(|choices| choices.len() == 1 && choices[0]["value"] == SEEN);
    wants["kind"] == "approval" && seen_alone && ask["allowOther"] != true
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    fn can(names: &[&str]) -> JoelCan {
        JoelCan {
            names: names.iter().map(|name| (*name).to_owned()).collect(),
            ..JoelCan::default()
        }
    }

    #[test]
    fn a_session_elsewhere_stays_joined_through_its_machines_redial_and_no_longer() {
        let far = |address: &str, state: &str, attach: Value| {
            json!({"here": false, "state": state, "attach": attach,
                "presence": {"addresses": [address]}})
        };
        let words = || json!(["mycelium", "attach", "s"]);
        let held = |earlier: &[&str], records: &[Value]| {
            let earlier: HashSet<String> = earlier.iter().map(|one| (*one).to_owned()).collect();
            let mut still: Vec<String> = joined_still(&earlier, records.iter().map(Session))
                .into_iter()
                .collect();
            still.sort();
            still.join(" ")
        };
        let reached = [
            far("JOIN", "running", words()),
            far("BARE", "running", Value::Null),
            json!({"here": true, "presence": {"addresses": ["HOME"]}}),
        ];
        assert_eq!(
            held(&[], &reached),
            "JOIN",
            "in reach, each elsewhere the node gives words to attach to; none here"
        );
        let lost = [
            far("JOIN", "unreachable", Value::Null),
            far("BARE", "unreachable", Value::Null),
        ];
        assert_eq!(
            held(&["JOIN"], &lost),
            "JOIN",
            "out of reach, the node giving no words, one held before is held still"
        );
        assert_eq!(
            held(&[], &lost),
            "",
            "one never held, as after the daemon started mid-redial, is not"
        );
        assert_eq!(
            held(&["JOIN", "GONE"], &[far("JOIN", "running", Value::Null)]),
            "",
            "back in reach with no words it is held no more, nor is one heard no longer"
        );
    }

    #[test]
    fn an_action_is_joels_only_while_he_can_do_it_now() {
        let presence = json!({"wants": {"kind": "action"}, "owns": ["QEST-A"], "addresses": ["P"]});
        assert!(
            asks_joel(Some(&presence), &can(&["QEST-A"])),
            "its quest has his item"
        );
        assert!(
            asks_joel(Some(&presence), &can(&["P"])),
            "the session itself has"
        );
        assert!(
            !asks_joel(Some(&presence), &can(&["QEST-B"])),
            "another's isn't his"
        );
        let odd = json!({"wants": {"kind": "action"}, "addresses": ["A-B"]});
        assert!(
            !asks_joel(Some(&odd), &can(&["A-B"])),
            "nor one for a name that's no address"
        );
    }

    #[test]
    fn joel_can_act_for_each_to_do_now_by_its_quest_and_owner() {
        let records = [
            json!({"state": "now", "item": {"quest": "QEST-20261106-reef01"}}),
            json!({"state": "now", "item": {"quest": "slack", "owner": {"address": "P"}}}),
            json!({"state": "later", "item": {"quest": "QEST-B"}}),
            json!({"kind": "look", "state": "waiting"}),
        ];
        let can = JoelCan::from_to_dos(&records);
        for name in ["QEST-20261106-reef01", "REEF01", "slack", "SLACK", "P"] {
            assert!(can.contains(name), "{name} has something now");
        }
        assert!(!can.contains("QEST-B"), "one for later isn't now");
    }

    /// A to-do a session on another machine says now, as the to-do
    /// daemon serves one.
    fn said_elsewhere(quest: &str, sayer: &str, owner: &str) -> Value {
        json!({"state": "now", "far": true, "of": sayer,
            "item": {"quest": quest, "owner": {"address": owner, "session": "s"}}})
    }

    /// Whether a session wanting an action reads as waiting on Joel, as
    /// the rows ask it. Asked of the set of names alone, a sayer's
    /// address read as counting for its sayer and nobody else, where
    /// every session that owned a folder or a quest of those letters
    /// was his too (a council, 2026-12-14).
    fn waits(can: &JoelCan, owns: &[&str], addresses: &[&str]) -> bool {
        let presence = json!({"wants": {"kind": "action"}, "owns": owns, "addresses": addresses});
        asks_joel(Some(&presence), can)
    }

    /// Whether a session wanting an action, that has `quest` loaded,
    /// owns nothing and goes by an address nobody counts for, reads as
    /// waiting on Joel.
    fn waits_on(can: &JoelCan, quest: &str) -> bool {
        let presence = json!({"wants": {"kind": "action"}, "addresses": ["P"],
            "questInfo": {"id": quest}});
        asks_joel(Some(&presence), can)
    }

    #[test]
    fn a_to_do_said_elsewhere_counts_for_its_sayer_by_address_and_the_quest_it_keeps_as_loaded() {
        let records = [
            said_elsewhere("REEF02", "REEF02/s", "REEF02"),
            said_elsewhere("QEST-20261106-reef01", "REEF01/s", "REEF01"),
            said_elsewhere("QEST-20261107-HARBOR", "SKIFF1/s", "SKIFF1"),
            said_elsewhere("QEST-20261108-KELP01", "TERN01/s", "OSPREY"),
            said_elsewhere("QEST-20261110-SHOAL1", "SHOAL1", "SHOAL1"),
            said_elsewhere("QEST-20261119-PIER01", "SKIFF2/a/b", "SKIFF2"),
        ];
        let can = JoelCan::from_to_dos(&records);
        let owning = |name: &str| waits(&can, &[name], &["P"]);
        let going_by = |name: &str| waits(&can, &[], &[name]);
        let loading = |quest: &str| waits_on(&can, quest);
        for name in ["REEF01", "REEF02", "SKIFF1", "TERN01", "SHOAL1", "SKIFF2"] {
            assert!(
                going_by(name),
                "a session that goes by {name}, who says a to-do elsewhere, has something now"
            );
            assert!(
                !owning(name),
                "a session that owns a folder or a quest named {name}, and goes by another \
                 address, has nothing of the to-do a session elsewhere says by that address"
            );
        }
        for quest in ["QEST-20261106-reef01", "QEST-20261110-SHOAL1", "REEF02"] {
            assert!(
                loading(quest),
                "a session that has {quest} loaded has something now, its keeper having said \
                 the to-do"
            );
            assert!(
                !owning(quest),
                "a session that owns a name spelt {quest}, a folder's as it may be, and has \
                 that quest not loaded has nothing of a to-do its keeper says elsewhere"
            );
        }
        for name in [
            "QEST-20261107-HARBOR",
            "HARBOR",
            "QEST-20261108-KELP01",
            "KELP01",
            "QEST-20261119-PIER01",
            "PIER01",
        ] {
            assert!(
                !owning(name) && !going_by(name) && !loading(name),
                "{name} is a quest a session elsewhere named that isn't its own, and has nothing"
            );
        }
        assert!(
            !owning("OSPREY") && !going_by("OSPREY"),
            "an owner's address the sayer doesn't go by has nothing: its sayer alone is counted"
        );
    }

    #[test]
    fn a_quest_kept_elsewhere_counts_by_the_quest_a_session_reads_as_loaded() {
        let quest = "QEST-20261122-BARN01";
        let can = JoelCan::from_to_dos(&[said_elsewhere(quest, "BARN01/s", "BARN01")]);
        let other = "QEST-20261122-OTHER1";
        let presences = [
            (json!({"questInfo": {"id": quest}}), true),
            (json!({"quest": quest}), true),
            (json!({"questInfo": {"id": quest}, "quest": other}), true),
            (json!({"questInfo": {"id": other}, "quest": quest}), false),
            (json!({"questInfo": {"id": 7}, "quest": quest}), true),
            (
                json!({"questInfo": {"id": other}, "owns": [quest, "BARN01"]}),
                false,
            ),
            (json!({"owns": [quest, "BARN01"]}), false),
            (json!({"questInfo": {"id": ""}}), false),
        ];
        for (mut presence, wanted) in presences {
            presence["wants"] = json!({"kind": "action"});
            presence["addresses"] = json!(["P"]);
            let record = json!({"presence": presence});
            let presence = &record["presence"];
            assert_eq!(
                Session(&record).quest() == quest,
                wanted,
                "the case itself: whether {presence} reads as having {quest} loaded"
            );
            assert_eq!(
                asks_joel(Some(presence), &can),
                wanted,
                "a quest its keeper says a to-do on elsewhere counts for a session exactly \
                 where that session reads as having it loaded, which {presence} was weighed \
                 otherwise than"
            );
        }
    }

    #[test]
    fn a_quests_keeper_is_folded_as_addresses_are() {
        let quest = "QEST-20261125-\u{17f}KIFF3";
        let folders = JoelCan::from_to_dos(&[json!({"state": "now", "item": {"quest": quest}})]);
        assert!(
            !waits(&folders, &[], &["SKIFF3"]) && !waits(&folders, &["SKIFF3"], &["P"]),
            "a quest whose last part bears a long s isn't kept by SKIFF3, which only \
             capitals beyond an address's own letters make of it, so a session of that \
             name has nothing of the folder's to-do"
        );
        let said = JoelCan::from_to_dos(&[said_elsewhere(quest, "SKIFF3/s", "SKIFF3")]);
        assert!(
            !waits_on(&said, quest) && !waits(&said, &[quest], &["P"]),
            "a sayer that goes by SKIFF3 doesn't keep a quest whose last part bears a long \
             s, so no session of that quest has anything of the to-do it says"
        );
    }

    #[test]
    fn a_to_do_said_elsewhere_counts_for_no_quest_its_sayer_doesnt_keep() {
        let records = [
            json!({"state": "now", "far": true,
                "item": {"quest": "QEST-20261111-DULSE1", "owner": {"address": "DULSE1"}}}),
            said_elsewhere("QEST-20261109-WRACK1", "/s", ""),
            said_elsewhere("QEST-20261113-KELP02", "kelp02/s", "kelp02"),
            said_elsewhere("QEST-20261114-ROCK01", "QEST-20261107-HARBOR/s", "ROCK01"),
            said_elsewhere("QEST-20261115-EBB001", "DRIFT1/", "DRIFT1"),
            said_elsewhere("QEST-20261120-A_B", "A_B/s", "A_B"),
        ];
        let can = JoelCan::from_to_dos(&records);
        let owning = |name: &str| waits(&can, &[name], &["P"]);
        let going_by = |name: &str| waits(&can, &[], &[name]);
        for name in ["kelp02", "DRIFT1"] {
            assert!(
                going_by(name) && !owning(name),
                "a session that goes by {name} has something now by the to-do it says \
                 elsewhere, and one that only owns a name of those letters has nothing"
            );
        }
        for name in ["QEST-20261120-A_B", "A_B"] {
            assert!(
                !owning(name) && !going_by(name),
                "{name} has nothing of a to-do whose sayer's letters match its quest's last \
                 part and are in no address's shape: such a sayer keeps nothing"
            );
        }
        for name in ["QEST-20261109-WRACK1", "WRACK1", ""] {
            assert!(
                !owning(name) && !going_by(name),
                "{name:?} was said by a session that gives no address, and has nothing"
            );
        }
        for name in ["QEST-20261111-DULSE1", "DULSE1"] {
            assert!(
                !owning(name) && !going_by(name),
                "{name} was said elsewhere by a session nobody can name, and has nothing"
            );
        }
        for name in ["QEST-20261113-KELP02", "KELP02"] {
            assert!(
                !owning(name) && !going_by(name),
                "{name} is kept by an address in capitals, which a sayer in small letters \
                 doesn't go by, and has nothing"
            );
        }
        for name in ["QEST-20261114-ROCK01", "ROCK01", "QEST-20261107-HARBOR"] {
            assert!(
                !owning(name) && !going_by(name),
                "{name} has nothing of a to-do whose sayer gave a quest's name for an address"
            );
        }
        for name in ["QEST-20261115-EBB001", "EBB001"] {
            assert!(
                !owning(name) && !going_by(name),
                "{name} is a quest its sayer doesn't keep, said with no name after the \
                 address, and has nothing"
            );
        }
    }

    #[test]
    fn a_to_do_is_said_elsewhere_by_either_mark_in_whatever_shape() {
        let records = [
            json!({"state": "now", "of": "LAVER1/s",
                "item": {"quest": "QEST-20261112-NORI01", "owner": {"address": "LAVER1"}}}),
            json!({"state": "now", "far": false,
                "item": {"quest": "QEST-20261116-TIDE01", "owner": {"address": "GULL01"}}}),
            json!({"state": "now", "of": 7,
                "item": {"quest": "QEST-20261117-CRAB01", "owner": {"address": "CRAB01"}}}),
            json!({"state": "now", "far": "true",
                "item": {"quest": "QEST-20261118-MOLE01", "owner": {"address": "MOLE01"}}}),
            json!({"state": "now", "item": {"quest": ""}}),
            json!({"state": "now", "of": null,
                "item": {"quest": "QEST-20261123-WHELK1", "owner": {"address": "CONCH1"}}}),
            json!({"state": "now", "far": null,
                "item": {"quest": "QEST-20261124-LIMPET", "owner": {"address": "MUSSEL"}}}),
            json!({"state": "now", "far": null, "of": "COCKLE/s",
                "item": {"quest": "QEST-20261126-PRAWN1", "owner": {"address": "PRAWN1"}}}),
        ];
        let can = JoelCan::from_to_dos(&records);
        let owning = |name: &str| waits(&can, &[name], &["P"]);
        let going_by = |name: &str| waits(&can, &[], &[name]);
        assert!(
            going_by("LAVER1") && !owning("LAVER1"),
            "a session that goes by LAVER1 has something now by a record that names it as \
             sayer and bears no other mark, and one that only owns that name has nothing"
        );
        for name in ["QEST-20261112-NORI01", "NORI01"] {
            assert!(
                !owning(name) && !going_by(name),
                "{name} isn't its sayer's own on a record that names a sayer and bears no mark \
                 of being said elsewhere, as a to-do daemon before that mark writes, and has \
                 nothing"
            );
        }
        assert!(
            !owning(""),
            "a to-do of the folder's that names no quest counts for no name, and a session \
             that owns a name of no letters has nothing"
        );
        for name in ["QEST-20261116-TIDE01", "TIDE01", "GULL01"] {
            assert!(
                owning(name),
                "a session that owns {name} has something now by a record marked as not said \
                 elsewhere, which is the folder's own"
            );
        }
        for name in ["TIDE01", "GULL01"] {
            assert!(
                going_by(name),
                "a session that goes by {name} has something now by a record marked as not \
                 said elsewhere, whose quest's keeper and whose owner both count"
            );
        }
        for name in [
            "QEST-20261123-WHELK1",
            "WHELK1",
            "CONCH1",
            "QEST-20261124-LIMPET",
            "LIMPET",
            "MUSSEL",
        ] {
            assert!(
                owning(name),
                "a session that owns {name} has something now by a record whose mark of \
                 being said elsewhere is null, which is a mark not laid: the folder's own"
            );
        }
        assert!(
            going_by("COCKLE") && !owning("QEST-20261126-PRAWN1") && !going_by("PRAWN1"),
            "a record that names COCKLE as its sayer beside a mark that is null is said \
             elsewhere all the same: it counts for its sayer, and not for a quest that \
             sayer doesn't keep or for its owner"
        );
        for name in [
            "QEST-20261117-CRAB01",
            "CRAB01",
            "QEST-20261118-MOLE01",
            "MOLE01",
        ] {
            assert!(
                !owning(name) && !going_by(name),
                "{name} has nothing by a record whose mark of being said elsewhere is in no \
                 shape that is read: it names no sayer, and isn't taken for the folder's own"
            );
        }
    }

    #[test]
    fn a_question_is_joels_whoever_carries_its_session() {
        let asked = |orchestrator: Value| {
            let presence = json!({"wants": {"kind": "question"}, "addresses": ["P"],
                "orchestratedBy": orchestrator});
            asks_joel(Some(&presence), &can(&[]))
        };
        assert!(asked(Value::Null), "an orchestrator's own");
        assert!(asked(json!("P")), "one orchestrating itself");
        assert!(
            asked(json!("O")),
            "one another orchestrates, its question his all the same"
        );
    }

    #[test]
    fn a_yes_or_a_stuck_run_is_always_joels_and_no_want_never() {
        let yes = json!({"wants": {"kind": "approval"}, "orchestratedBy": "O"});
        assert!(asks_joel(Some(&yes), &can(&[])), "a yes is always Joel's");
        let stuck = json!({"wants": {"kind": "blocked"}, "orchestratedBy": "O"});
        assert!(asks_joel(Some(&stuck), &can(&[])), "as is a run stuck");
        assert!(
            !asks_joel(Some(&json!({"wants": null})), &can(&[])),
            "no want asks nothing"
        );
        assert!(!asks_joel(None, &can(&["P"])), "no record asks nothing");
    }

    #[test]
    fn a_look_asking_nothing_back_only_shows_joel_something() {
        // The shell's cases too (its tests/session-row.qml), so neither
        // reading parts from the other unseen.
        let cases: Vec<Value> = serde_json::from_str(include_str!("../tests/only-shows.json"))
            .expect("the table of cases reads as JSON");
        assert!(
            cases.len() >= 8 && cases.iter().any(|case| case["shows"] == true),
            "the table holds its cases: {}",
            cases.len()
        );
        for case in &cases {
            assert_eq!(
                Value::Bool(only_shows(&case["wants"])),
                case["shows"],
                "{}",
                case["why"]
            );
        }
    }

    #[test]
    fn a_secret_asked_for_is_never_joels_here_whoever_asks_it() {
        // The want as mycelium's node reads it (src/node/secret_asks.rs).
        let wants = json!({"kind": "secret-ask", "id": "secret-ask@2026-12-04T21:00:00Z",
            "since": "2026-12-04T21:00:00Z", "said": "a secret for gh",
            "asked": r#"{"kind":"secret-ask","item":"op://v/i/f","argv":["gh"]}"#});
        let own = json!({"wants": wants, "addresses": ["P"], "owns": ["QEST-A"]});
        assert!(
            !asks_joel(Some(&own), &can(&["P", "QEST-A"])),
            "an orchestrator's own, with something he can do now, still isn't asked here"
        );
        let led = json!({"wants": wants, "addresses": ["P"], "orchestratedBy": "O"});
        assert!(
            !asks_joel(Some(&led), &can(&["P"])),
            "nor is one another leads, with something of its own he can do now"
        );
        let unknown = json!({"wants": {"kind": "secret_ask"}, "addresses": ["P"]});
        assert!(
            asks_joel(Some(&unknown), &can(&[])),
            "a kind named nowhere here, this one misspelt, is still his"
        );
    }
}
