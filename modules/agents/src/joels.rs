//! What of a session's is truly Joel's: who has something he can do now
//! (`JoelCan`), and whether the one want its presence leads with is his to
//! answer (`asks_joel`), which the row and how a session stands read
//! through `Session::asks`, and the want records read bare; and whether that
//! want only shows him something (`only_shows`). Ported from the shell's
//! Waiting.js, whose cases these tests carry; apart from session.rs since
//! the rule changes with the kinds of want, not with a session's record.

use std::collections::{HashMap, HashSet};

use serde_json::Value;

use crate::address::{capitals, entries, listed, shaped};
use crate::session::{Session, is_set};

/// Who has something Joel can do now, by every name a session's presence
/// might give them: a quest, or a session's own address (Waiting.standing);
/// apart from those, the addresses of the sessions on other machines that
/// say a to-do now (`sayers`), which only a presence's own address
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

    /// Whether the session whose own address is `address` says a to-do
    /// now on another machine.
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
    /// sayer, by its own address, and for its quest where the
    /// sayer keeps it (`quest_of`); one nobody can be named for counts
    /// for nothing, and so does one whose sayer goes by no address's
    /// shape, a quest's name among them. The sayer is kept apart from
    /// the names (`sayers`): among them, every session that owned a
    /// folder or a quest of the sayer's letters read as waiting on him
    /// too (a council, 2026-12-14). Its address is taken as said: a
    /// presence's own address is matched to it letter for letter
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
/// to-do it says on another machine, by its own address alone (`own`),
/// never by a name it owns, and for one the keeper of its quest says
/// there, by the quest it has loaded alone (`loaded`). The folder's own
/// to-dos keep counting by any address listed: their names are this
/// machine's own record, not a far session's word. A question is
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
                    .any(|name| joel_can.contains(name))
                || joel_can.said_by(own(presence))
                || joel_can.kept_elsewhere(loaded(presence))
        }
        Some(SECRET_ASK) => false,
        _ => true,
    }
}

/// The address a presence goes by as its own, by the two readings a
/// session's is made of (`Session::address`, which a case holds this
/// to over every shape it lists): the first entry of its `addresses`
/// where that is a list and the entry an address, or none. One it
/// lists after is a weaker claim and may be another session's own, so
/// a to-do that session says elsewhere counted for a session here that
/// said nothing (a council, 2026-12-14). Read by a pointer, a record's
/// key "0" was taken for a first entry, which no other reader of a
/// presence takes (the next council, that day).
fn own(presence: &Value) -> &str {
    let session = presence
        .get("session")
        .and_then(Value::as_str)
        .unwrap_or("");
    entries(session, presence.get("addresses"))
        .first()
        .and_then(|entry| listed(session, entry))
        .unwrap_or("")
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
mod tests;
