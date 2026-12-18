//! Where a kept to-do that no session says stands, by what the node
//! holds of the session that said it: which record is that session's,
//! whether it names the to-do among those it still holds, and whether
//! it is in a state to say anything of it.
//!
//! A session is known by its name and its address, which a carry keeps
//! as it moves the session to another machine. But a carry brings along
//! only the to-dos of the hypha the session has loaded, sixteen at
//! most, and the rest stay in the file of the machine it left. So a
//! record of that name and address on another machine than the to-do
//! was last said from says nothing of the to-do by what it names or
//! says there, and nothing it does takes the to-do back, there or back
//! on the first machine, until it says the to-do or names it as held
//! (DM2UB0 5debcf15). Where two records bear the name and address, the
//! one on the to-do's own machine is its session's; but one of them
//! that runs on another machine says the session was carried there as
//! surely as one record whose machine changed does, and the to-do is
//! then read by the record that runs, so his done goes to a session
//! that is live. A record there that has ended or is parked says no
//! such thing: it is what a carry leaves behind, and it stands on long
//! after the to-do is said where the session arrived.
//!
//! The node's records are laid by that name and address once for each
//! reading of the to-dos ([`Sessions`]), so finding a to-do's session
//! costs nothing more for each session a realm holds: with hundreds of
//! sessions and hundreds of to-dos kept, looking through every record
//! for each to-do was most of what a reading cost.

use std::collections::HashMap;

use serde_json::Value;

use super::super::{MOST, NAME_MOST, ended, loaded, names, shaped, text_at};
use super::PLAIN_MOST;

/// The most to-dos a presence may name as held: one naming more can't
/// say, as the harness has it.
const HELD_MOST: usize = 64;

/// Where a to-do no session says stands.
pub(super) enum Stands<'a> {
    /// Its own session runs, in reach, with its hypha loaded, and says
    /// it no longer: the record of that session's key, and when its
    /// process began where a saying of its may be counted.
    Without(&'a str, Option<&'a str>),
    /// Its own session names the to-dos it holds, and not this one.
    Settled,
    /// Its own session has ended.
    Ended,
    /// Its own session is heard and in reach, but in no state to say
    /// whether it waits, and why.
    Silent(Quiet),
    /// The node holds no record of its own session, or says it out of
    /// reach.
    Unheard,
}

/// Why a session heard and in reach says nothing of a to-do of its own.
pub(super) enum Quiet {
    /// It is parked.
    Parked,
    /// It has another hypha loaded than the to-do's.
    Elsewhere,
    /// It says as many to-dos as a presence holds, and may hold more.
    Full,
    /// It was carried to another machine than it said the to-do from.
    Carried,
}

/// What is read of the session that said a to-do.
pub(super) struct Read<'a> {
    /// Where the to-do stands.
    pub stands: Stands<'a>,
    /// Whether nothing its session said without it counts: the session
    /// names it as held, or was carried.
    pub uncounted: bool,
    /// Whether its session has been seen on another machine than it
    /// said the to-do from, and hasn't said or named it since.
    pub carried: bool,
}

/// The machine `session` runs on, where the node names one.
fn machine(session: &Value) -> &str {
    Some(text_at(session, "/machine"))
        .filter(|name| names(name, NAME_MOST))
        .unwrap_or_default()
}

/// The node's records of the sessions on other machines than this,
/// each by its key, under the name its presence says and the address it
/// goes by, none where that has no address's shape: what a to-do's
/// owner names its session by. Those of one name and address stand in
/// the order the node's records do.
pub(in crate::far) struct Sessions<'a> {
    named: HashMap<(&'a str, &'a str), Vec<(&'a str, &'a Value)>>,
}

impl<'a> Sessions<'a> {
    /// `sessions`, the node's records each by its key, laid by name
    /// and address.
    pub(in crate::far) fn of(sessions: &[(&'a str, &'a Value)]) -> Self {
        let mut named: HashMap<_, Vec<_>> = HashMap::new();
        let far = |(_, session): &&(&str, &Value)| session.get("here") == Some(&Value::Bool(false));
        for &(key, session) in sessions.iter().filter(far) {
            let goes_by = Some(text_at(session, "/address")).filter(|one| shaped(one));
            let name = text_at(session, "/presence/session");
            let its = named.entry((name, goes_by.unwrap_or_default()));
            its.or_default().push((key, session));
        }
        Self { named }
    }
}

/// The records of the session that said the to-do `item`, each by its
/// key: those on other machines than this of its owner's name and
/// address, the one on the machine the to-do was said from first.
fn records<'a>(item: &Value, sessions: &Sessions<'a>) -> Vec<(&'a str, &'a Value)> {
    let owner = |name: &str| item["owner"][name].as_str().unwrap_or_default();
    let (name, address) = (owner("session"), owner("address"));
    if name.is_empty() {
        return Vec::new();
    }
    let mut records = sessions.named.get(&(name, address)).cloned();
    if let Some(records) = &mut records {
        records.sort_by_key(|(_, session)| machine(session) != owner("machine"));
    }
    records.unwrap_or_default()
}

/// Whether `session` is parked: its process ended with the session
/// kept, or it says so itself.
fn parked(session: &Value) -> bool {
    text_at(session, "/state") == "ended" || text_at(session, "/presence/state") == "parked"
}

/// Whether `session` runs: it has neither ended nor parked.
fn runs(session: &Value) -> bool {
    !ended(session) && !parked(session)
}

/// The record of the session that said the to-do `item`, by its key.
pub(super) fn own<'a>(item: &Value, sessions: &Sessions<'a>) -> Option<(&'a str, &'a Value)> {
    records(item, sessions).first().copied()
}

/// When the process of `session` began, as its presence says it: none
/// where it says none, or more than a time holds.
pub(super) fn began(session: &Value) -> Option<&str> {
    Some(text_at(session, "/presence/began"))
        .filter(|began| !began.is_empty() && began.len() <= PLAIN_MOST)
}

/// Whether `session` names the to-do `item` among those it still
/// holds: none where its presence names none it holds, as one from a
/// harness before the naming, one that hasn't read what it keeps, or
/// one that holds more than it may name.
fn holds(session: &Value, item: &Value) -> Option<bool> {
    let held = session.pointer("/presence/toDosHeld")?.as_array()?;
    if held.len() > HELD_MOST {
        return None;
    }
    let key = format!("{}:{}", item["quest"].as_str()?, item["id"].as_str()?);
    Some(held.iter().any(|one| one.as_str() == Some(&key)))
}

/// The machine on which the session that said the to-do `item` names
/// it as held now, where it names it on any: the to-do is that
/// machine's from then, as one said there is.
pub(super) fn named_on<'a>(item: &Value, sessions: &Sessions<'a>) -> Option<&'a str> {
    let records = records(item, sessions);
    let named = (records.iter()).find(|(_, session)| holds(session, item) == Some(true));
    named.map(|(_, session)| machine(session))
}

/// Where the to-do `item`, which no session says now, stands by what
/// the node holds of the session that said it, `carried` saying
/// whether that session was seen on another machine before.
pub(super) fn read<'a>(item: &Value, carried: bool, sessions: &Sessions<'a>) -> Read<'a> {
    let read = |stands, uncounted, carried| Read {
        stands,
        uncounted,
        carried,
    };
    let records = records(item, sessions);
    let Some(&(key, session)) = records.first() else {
        return read(Stands::Unheard, false, carried);
    };
    let at = item["owner"]["machine"].as_str().unwrap_or_default();
    let away = |(_, session): &(&str, &Value)| machine(session) != at && runs(session);
    if carried || machine(session) != at || records.iter().any(away) {
        let live = records.iter().find(|(_, session)| runs(session));
        let session = live.map_or(session, |(_, session)| *session);
        let unheard = text_at(session, "/state") == "unreachable";
        let stands = match (ended(session), unheard) {
            (true, _) => Stands::Ended,
            (false, true) => Stands::Unheard,
            (false, false) => Stands::Silent(Quiet::Carried),
        };
        return read(stands, true, true);
    }
    let unheard = text_at(session, "/state") == "unreachable";
    let holds = holds(session, item);
    let named = holds == Some(true);
    if holds == Some(false) {
        return read(Stands::Settled, named, false);
    }
    if ended(session) {
        return read(Stands::Ended, named, false);
    }
    if unheard {
        return read(Stands::Unheard, named, false);
    }
    if parked(session) {
        return read(Stands::Silent(Quiet::Parked), named, false);
    }
    if Some(loaded(session)) != item["quest"].as_str() {
        return read(Stands::Silent(Quiet::Elsewhere), named, false);
    }
    let says = session.pointer("/presence/toDos").and_then(Value::as_array);
    if says.is_some_and(|says| says.len() >= MOST) {
        return read(Stands::Silent(Quiet::Full), named, false);
    }
    // Named as held, it is kept by that state, and no saying counts.
    let began = began(session).filter(|_| !named);
    read(Stands::Without(key, began), named, false)
}
