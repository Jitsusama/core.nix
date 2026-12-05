//! Where the realm's sessions run, machine by machine, from each realm's
//! `mycelium sessions` answer: how many are busy and how many listen on
//! each, with the busy ones on this machine, the one Joel works at,
//! first. On 23 November he found 30 sessions busy here and none on the
//! cloud machines, the morning after he asked for load to be spread off
//! it ("WE NEED TO FOCUS ON SPREADING LOAD NOW!", 22 November), and
//! nothing had said so. It is shown, never judged: at 17:52 that day he
//! took back the most it was held to ("i want to distribute load until
//! we have the cloud ready"), so no count here is out of spec.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write;

use serde_json::Value;

use super::{Class, Measure, count};

/// Who moves sessions between machines and sets the order work starts in
/// (WCJQSG, 23 November).
const OWNER: &str = "1OGSE7";

/// The key the hour shows the busy World cells on this machine under.
pub const WORLD_HERE: &str = "world-here";

/// One machine's sessions, as the nodes list them.
#[derive(Default)]
struct Carried {
    busy: usize,
    listening: usize,
}

/// How a listing says a session stands, least lively first. Idle is the
/// node's word for a session between turns, and only one whose presence
/// listens is woken by a message; parked and ended ones hold no room.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Lively {
    Resting,
    Listening,
    Busy,
}

impl Lively {
    fn of(session: &Value) -> Self {
        match (
            session["state"].as_str(),
            session["presence"]["state"].as_str(),
        ) {
            (Some("busy"), _) => Self::Busy,
            (Some("idle"), Some("listening")) => Self::Listening,
            _ => Self::Resting,
        }
    }
}

/// One session as the realms list it: how lively, and on which machine,
/// none where it names none.
struct Listing {
    lively: Lively,
    machine: String,
    /// Whether its groups hold World's repository.
    world: bool,
}

/// The measure, from each realm's `sessions` answer beside its name and
/// each realm's `machines` answer, on `here`, the machine the hour runs
/// on: its busy sessions, unjudged, with each machine's busy and
/// listening behind, busiest first. A machine a realm names but no session
/// runs on is named too, so an idle cloud machine shows, and sessions
/// naming no machine are a row of their own among them.
///
/// Whatever may leave the count here short is said: a realm's node didn't
/// answer, no node names this machine, or busy sessions name no machine.
#[must_use]
pub fn carried(sessions: &[(String, String)], machines: &[String], here: &str) -> Measure {
    let answered: Vec<Vec<Value>> = machines
        .iter()
        .filter_map(|answer| crate::elsewhere::machines(answer))
        .collect();
    let machines_read = !answered.is_empty();
    let mut each: BTreeMap<String, Carried> = answered
        .into_iter()
        .flatten()
        .filter_map(|machine| machine["name"].as_str().map(str::to_owned))
        .map(|name| (name, Carried::default()))
        .collect();
    let (listed, unread) = listings(sessions, here);
    let named_here = each.contains_key(here) || listed.iter().any(|l| l.machine == here);
    each.entry(here.to_owned()).or_default();
    let shown = each.len();
    let mut unplaced = Carried::default();
    for listing in listed {
        let one = if listing.machine.is_empty() {
            &mut unplaced
        } else {
            each.entry(listing.machine).or_default()
        };
        match listing.lively {
            Lively::Busy => one.busy += 1,
            Lively::Listening => one.listening += 1,
            Lively::Resting => {}
        }
    }
    let busy = each.values().map(|one| one.busy).sum::<usize>();
    let mine = each.get(here).map_or(0, |one| one.busy);
    let mut unsure = Vec::new();
    if sessions.is_empty() {
        unsure.push("no realm was asked".to_owned());
    }
    unsure.extend(silent(&unread));
    if !sessions.is_empty() && !named_here {
        let unnamed = if machines_read {
            format!("no node names this machine, {here}")
        } else {
            format!("no machines read, nor a session naming this machine, {here}")
        };
        unsure.push(unnamed);
    }
    if unplaced.busy > 0 {
        unsure.push(format!("{} busy naming no machine", unplaced.busy));
    }
    let why = if unsure.is_empty() {
        String::new()
    } else {
        format!(" ({})", unsure.join("; "))
    };
    let says = format!("sessions busy on this machine, of {busy} busy on {shown} machines{why}");
    Measure {
        key: "sessions-here".to_owned(),
        class: Class::Apps,
        says,
        now: count(mine),
        target: None,
        owner: OWNER.to_owned(),
        behind: rows(each, unplaced),
    }
}

/// The group a session working in World's repository is in.
const WORLD: &str = "repo.world";

/// The busy World cells on `here` against those off it, from the same
/// answers as [`carried`], shown and never judged: those on the World
/// nodes that are live, each a worker of the realm (one its node reached
/// as a worker, or one that costs money or leaves) whose node says it's
/// ready, and those elsewhere. On 27 November 30 World cells were busy
/// here all evening and none on the World node, and nothing said so
/// (WCJQSG, 764e2e74). It was held to none here while a node was live
/// until 5 December, which nobody could reach: the busy World cells here
/// are Joel's own attended windows and the sessions that must run here,
/// none of which moves to a room, so its line asked each hour for what
/// couldn't be done. What it stood for, heavy work started here, is
/// [`super::heavy`]'s to hold to none. Whatever may leave the count
/// here short is said, as [`carried`] says it.
#[must_use]
pub fn world_here(sessions: &[(String, String)], machines: &[String], here: &str) -> Measure {
    // A node each realm lists is one node, so a set.
    let nodes: BTreeSet<String> = machines
        .iter()
        .filter_map(|answer| crate::elsewhere::machines(answer))
        .flatten()
        .filter(|m| m["state"] == "ready" && worker(m))
        .filter_map(|m| m["name"].as_str().map(str::to_owned))
        .filter(|name| name != here)
        .collect();
    let (listed, unread) = listings(sessions, here);
    // One no node nor listing names may have its cells listed under
    // another name, so the count here may be short, as `carried` says.
    let named_here = listed.iter().any(|l| l.machine == here)
        || machines
            .iter()
            .filter_map(|answer| crate::elsewhere::machines(answer))
            .flatten()
            .any(|m| m["name"].as_str() == Some(here));
    let mut each: BTreeMap<String, usize> = BTreeMap::new();
    for listing in listed
        .into_iter()
        .filter(|l| l.world && l.lively == Lively::Busy)
    {
        *each.entry(listing.machine).or_default() += 1;
    }
    let mine = each.remove(here).unwrap_or_default();
    // One naming no machine may be busy here, so the count may be short.
    let unplaced = each.get("").copied().unwrap_or_default();
    let (on_nodes, elsewhere) = each.iter().fold((0, 0), |(on, off), (name, busy)| {
        if nodes.contains(name) {
            (on + busy, off)
        } else {
            (on, off + busy)
        }
    });
    let live = !nodes.is_empty();
    let machines_read = machines
        .iter()
        .any(|answer| crate::elsewhere::machines(answer).is_some());
    let mut against = Vec::new();
    if live {
        against.push(format!("{on_nodes} on World nodes"));
    }
    against.push(format!("{elsewhere} elsewhere"));
    let mut unsure = if live {
        String::new()
    } else if machines_read {
        " (no World node is live)".to_owned()
    } else {
        " (no node's machines could be read)".to_owned()
    };
    // A realm unread may hold cells busy here, so the count may be short.
    if let Some(why) = silent(&unread) {
        let _ = write!(unsure, " ({why})");
    }
    if unplaced > 0 {
        let _ = write!(unsure, " ({unplaced} naming no machine)");
    }
    if machines_read && !named_here {
        let _ = write!(unsure, " (no node names this machine, {here})");
    }
    let mut behind = vec![format!("{here}: {mine} busy World cells")];
    behind.extend(
        nodes
            .iter()
            .map(|n| format!("{n} (World node): {}", each.remove(n).unwrap_or_default())),
    );
    let mut rest: Vec<(String, usize)> = each.into_iter().collect();
    rest.sort_by(|(a, x), (b, y)| y.cmp(x).then(a.cmp(b)));
    behind.extend(rest.into_iter().map(|(name, busy)| {
        let name = if name.is_empty() {
            "no machine named"
        } else {
            &name
        };
        format!("{name}: {busy}")
    }));
    Measure {
        key: WORLD_HERE.to_owned(),
        class: Class::Apps,
        says: format!(
            "busy World cells on this machine, against {}{unsure}",
            against.join(" and ")
        ),
        now: count(mine),
        target: None,
        owner: OWNER.to_owned(),
        behind,
    }
}

/// Whether the machines answer makes `machine` a worker, lent or paid
/// for, not one of Joel's own: its node reached it as one, which mycelium
/// marks `worker` and never takes from the machine's own word, or it
/// declares a cost or a time it leaves. The network a work node reaches is
/// left to mycelium's mark, since core names nothing built on it.
fn worker(machine: &Value) -> bool {
    let declared = &machine["declared"];
    machine["worker"] == true || declared["costs_money"] == true || !declared["leaves_at"].is_null()
}

/// Each session the realms list, as its liveliest listing says it stands
/// and where it runs, so an ended copy one realm still lists can't hide
/// the busy one another does, as `cells` prefers a live listing; and the
/// realms whose answer couldn't be read. Sessions are matched by id, or by
/// address where a listing gives no id. Of two listings as lively, one on
/// `here` wins, then one naming any machine, so a copy elsewhere or on
/// none can't hide a busy session here. A session listed with neither id
/// nor address can't be matched across realms, so each listing counts.
fn listings<'a>(sessions: &'a [(String, String)], here: &str) -> (Vec<Listing>, Vec<&'a str>) {
    let key = |l: &Listing| (l.lively, l.machine == here, !l.machine.is_empty());
    let mut matched: BTreeMap<String, Listing> = BTreeMap::new();
    let mut each = Vec::new();
    let mut unread = Vec::new();
    for (realm, answer) in sessions {
        let read: Value = serde_json::from_str(answer).unwrap_or_default();
        let Some(all) = read["Ok"]["Sessions"].as_array() else {
            unread.push(realm.as_str());
            continue;
        };
        for session in all {
            let listing = Listing {
                lively: Lively::of(session),
                machine: session["machine"].as_str().unwrap_or_default().to_owned(),
                world: session["groups"]
                    .as_array()
                    .is_some_and(|groups| groups.iter().any(|g| g == WORLD)),
            };
            let id = ["id", "address"]
                .into_iter()
                .find_map(|key| session[key].as_str().filter(|id| !id.is_empty()));
            match id {
                None => each.push(listing),
                Some(id) if matched.get(id).is_none_or(|was| key(was) < key(&listing)) => {
                    matched.insert(id.to_owned(), listing);
                }
                Some(_) => {}
            }
        }
    }
    each.extend(matched.into_values());
    (each, unread)
}

/// The card's rows, busiest first: each machine's busy and listening, with
/// the sessions naming no machine among them, so a card showing only its
/// first few rows keeps the busiest, whichever they are.
fn rows(machines: BTreeMap<String, Carried>, unplaced: Carried) -> Vec<String> {
    let mut rows: Vec<(Option<String>, Carried)> = machines
        .into_iter()
        .map(|(name, one)| (Some(name), one))
        .collect();
    if unplaced.busy + unplaced.listening > 0 {
        rows.push((None, unplaced));
    }
    rows.sort_by(|(a, x), (b, y)| {
        y.busy
            .cmp(&x.busy)
            .then(y.listening.cmp(&x.listening))
            .then(a.cmp(b))
    });
    rows.into_iter()
        .map(|(name, one)| {
            let name = name.as_deref().unwrap_or("no machine named");
            format!("{name}: {} busy, {} listening", one.busy, one.listening)
        })
        .collect()
}

/// Why the realms in `unread` leave the count short, if any are.
fn silent(unread: &[&str]) -> Option<String> {
    match unread {
        [] => None,
        [one] => Some(format!("the {one} realm's node didn't answer")),
        many => Some(format!(
            "the {} realms' nodes didn't answer",
            many.join(" and ")
        )),
    }
}

#[cfg(test)]
mod tests;
