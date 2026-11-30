//! Live holds on the mesh with no dated fix to end them. On 24 November
//! holds stopped agents working all evening while nothing said when the
//! fix that ends each would land, and the hour saw none of it.
//!
//! A hold lives as the harness keeps it: until its holder answers or
//! replaces it, an answer ends it on the person's word, or two hours
//! pass. It's dated when the asks list's keeper names it by its short id
//! in an open ask's `hold` with an `expected` time still to come, each
//! ask's latest line deciding, since the keeper moves `hold` to a hold's
//! replacement. A date passed with the hold still on dates it no longer.
//!
//! A stop's hold, which the harness sends for the person's safe word, is
//! parked on his ruling rather than undated while its own stop stands:
//! only he resumes a stop, so no cell's fix can be dated to end it, and
//! the harness renews its hold every hundred minutes for as long as the
//! stop stands. Once its stop is resumed, one left live is the harness's
//! to end, so it counts as any other, whatever other stop stands.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::io;
use std::path::Path;

use jiff::Timestamp;
use serde_json::Value;

use super::cells::short_id;
use super::{Class, Measure, count, seconds, short};
use crate::mesh::{Mesh, Message, stamped_at};

/// The key the count of undated holds takes.
pub const KEY: &str = "holds-undated";

/// How long the harness keeps a hold no one ends or replaces.
const LASTS: i64 = 2 * 3600;

/// Who answers for the holds when none is undated, velocity, which sends
/// them, and for each undated one no cell can be asked of: one sent as
/// `STOPPED` or naming no sender.
const OWNER: &str = "1OGSE7";

/// What a safe word's hold says while its stops or notes couldn't all be
/// read, so it may be one a standing stop keeps.
const UNREAD: &str = ", counted since the safe word's stops couldn't all be read";

/// Who answers for a mesh cadence can't read: the measure's keeper.
const KEEPER: &str = crate::KEEPER;

/// The address the harness sends every stop's hold from, whichever
/// session sends it (its pineapple `HOLD_SENDER`): a hold only the
/// person ends.
const STOPPED: &str = "PINEAPPLE";

/// Where core's pineapple reader keeps each stop the safe word made, under
/// the state folder: one JSON file each, standing until it names when it
/// was `resumed`.
const STOPS: &str = "pineapple/stops";

/// Where the harness keeps, beside the mesh's messages, the hold it last
/// sent for each stop: one JSON note each, naming its `stop` and `hold`.
const KEPT: &str = "mesh-workflow/pineapple";

/// The measure, from the mesh's messages of the last two hours under
/// `state_home`'s harness folder and the asks list `asks`. With no
/// messages folder there, or one that can't be read, the measure is past
/// its target, rather than reading no holds as none undated.
#[must_use]
pub fn read(state_home: &Path, asks: &str, now: i64) -> Measure {
    let mesh = Mesh {
        root: state_home.join("pi/agentic-harness.pi"),
    };
    // One there that can't be read is read as one missing, not as no
    // holds, which would close every holder's ask (#7532's whole round,
    // F63). The line names no holder, so it closes none.
    if let Err(error) = fs::read_dir(mesh.root.join("mesh-workflow/messages")) {
        let why = if error.kind() == io::ErrorKind::NotFound {
            "no mesh messages folder here".to_owned()
        } else {
            let error = error.to_string().replace(char::is_control, " ");
            format!("the mesh messages folder couldn't be read, {error}")
        };
        return Measure {
            now: 1.0,
            owner: KEEPER.to_owned(),
            behind: vec![format!("{why}, so no hold could be read")],
            ..holds_while(&[], "", now, &BTreeSet::new())
        };
    }
    let (standing, stops_unread) = standing(&state_home.join(STOPS));
    let (parked, notes_unread) = kept_for(&mesh.root.join(KEPT), &standing);
    let sent = mesh.sent_since((now - LASTS) * 1000);
    holds_read(&sent, asks, now, &parked, stops_unread || notes_unread)
}

/// The JSON records in `folder`, each with its file's name less `.json`;
/// pineapple's `.new` and `.stopped` siblings aren't records, and whether
/// any went unread. A folder missing gives none; one or a record that
/// can't be read gives none of it, said why, so a stop's hold counts
/// rather than going unseen.
fn records(folder: &Path, what: &str) -> (Vec<(String, Value)>, bool) {
    let entries = match fs::read_dir(folder) {
        Ok(entries) => entries,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return (Vec::new(), false),
        Err(error) => {
            eprintln!(
                "cadence: couldn't read the safe word's {what} in {}: {error}, so a stop's \
                 hold counts as undated",
                folder.display()
            );
            return (Vec::new(), true);
        }
    };
    let mut read = Vec::new();
    let mut unread = false;
    for entry in entries {
        let path = match entry {
            Ok(entry) => entry.path(),
            Err(error) => {
                eprintln!(
                    "cadence: couldn't list one of the safe word's {what} in {}: {error}, so \
                     it parks no hold",
                    folder.display()
                );
                unread = true;
                continue;
            }
        };
        let Some(name) = path
            .file_name()
            .and_then(|name| name.to_str()?.strip_suffix(".json"))
        else {
            continue;
        };
        let text = fs::read_to_string(&path).map_err(|error| error.to_string());
        match text.and_then(|text| serde_json::from_str(&text).map_err(|error| error.to_string())) {
            Ok(record) => read.push((name.to_owned(), record)),
            Err(why) => {
                eprintln!(
                    "cadence: one of the safe word's {what}, {}, is unread, {why}, so it parks \
                     no hold",
                    path.display()
                );
                unread = true;
            }
        }
    }
    (read, unread)
}

/// The stops of the safe word standing in `folder`, by the id pineapple's
/// reader gives each: its record's `id`, or else its file's name. A stop
/// stands while enforced, as only one saying `shadow` is false is, and
/// naming no time `resumed`; a shadow stop sends no hold. With them,
/// whether any stop went unread.
fn standing(folder: &Path) -> (BTreeSet<String>, bool) {
    let (stops, unread) = records(folder, "stops");
    let standing = stops
        .into_iter()
        .filter(|(_, stop)| stop["resumed"].is_null() && stop["shadow"] == Value::Bool(false))
        .map(|(name, stop)| stop["id"].as_str().map_or(name, ToOwned::to_owned))
        .collect();
    (standing, unread)
}

/// The short ids of the holds the harness's notes in `folder` keep for a
/// stop in `standing`: only those wait on the person alone. A hold kept for
/// a resumed stop, or none, is no stop's, whoever sent it. With them,
/// whether any note went unread.
fn kept_for(folder: &Path, standing: &BTreeSet<String>) -> (BTreeSet<String>, bool) {
    let (notes, unread) = records(folder, "kept holds");
    let kept = notes
        .into_iter()
        .filter(|(_, note)| {
            note["stop"]
                .as_str()
                .is_some_and(|stop| standing.contains(stop))
        })
        .filter_map(|(_, note)| Some(short_id(note["hold"].as_str()?).to_owned()))
        .filter(|hold| !hold.is_empty())
        .collect();
    (kept, unread)
}

/// The holds in `sent` live at `now` that no ask in `asks` dates, with no
/// stop's hold parked, as `holds_while` reads them.
#[cfg(test)]
#[must_use]
pub fn holds(sent: &[Message], asks: &str, now: i64) -> Measure {
    holds_while(sent, asks, now, &BTreeSet::new())
}

/// The holds in `sent` still live at `now` that no ask in `asks` dates,
/// oldest first, each named by its short id, its opening words and its
/// holder, who is asked about it, as the oldest's is the measure's owner
/// (#7532's whole round, F75). Its holder ends a hold by answering or replacing it, and anyone by an
/// answer saying it ends it, as the harness reads each. While a stop of
/// the safe word stands, a hold sent as `STOPPED` that the harness keeps
/// for it, by its short id in `parked`, waits on the person alone, so it's
/// never undated; another sent as that address counts as any other.
#[must_use]
pub fn holds_while(sent: &[Message], asks: &str, now: i64, parked: &BTreeSet<String>) -> Measure {
    holds_read(sent, asks, now, parked, false)
}

/// The holds `holds_while` reads, each sent as `STOPPED` saying so in its
/// line while the safe word's stops or notes were `unread`: it may be one
/// a standing stop keeps, so its owner reads why it counts before chasing
/// it (#7532's whole round, F88).
fn holds_read(
    sent: &[Message],
    asks: &str,
    now: i64,
    parked: &BTreeSet<String>,
    unread: bool,
) -> Measure {
    let mut ended: BTreeSet<(&str, Option<&str>)> = BTreeSet::new();
    for m in sent {
        if let Some(re) = m.re.as_deref() {
            let by = (!m.ends_hold).then_some(m.from.as_str());
            ended.insert((short_id(re), by));
        }
        if let Some(replaced) = m.supersedes.as_deref() {
            ended.insert((short_id(replaced), Some(m.from.as_str())));
        }
    }
    let dated = dated(asks, now);
    let mut undated: Vec<(i64, &Message)> = sent
        .iter()
        .filter(|m| m.intent == "hold" && !(m.from == STOPPED && parked.contains(short_id(&m.id))))
        .filter(|m| {
            let id = short_id(&m.id);
            !ended.contains(&(id, None)) && !ended.contains(&(id, Some(m.from.as_str())))
        })
        .filter(|m| !dated.contains(short_id(&m.id)))
        .filter_map(|m| Some((sent_at(m)?, m)))
        .filter(|&(at, _)| at > now - LASTS && at <= now)
        .collect();
    undated.sort_by_key(|&(at, _)| at);
    let clean = |text: &str| text.replace(char::is_control, " ");
    // A hold sent as `STOPPED` that no standing stop keeps is the harness's
    // to end, and that address is no cell's, so the measure's owner answers
    // for it: asked of `STOPPED`, it would go to no live cell (#7532's
    // whole rounds, F52, F54, F93). So does one naming no sender, owed to
    // nobody otherwise (F76, F91).
    let holder = |m: &Message| {
        if m.from == STOPPED || clean(&m.from).trim().is_empty() {
            OWNER.to_owned()
        } else {
            clean(&m.from)
        }
    };
    Measure {
        key: KEY.to_owned(),
        class: Class::Slip,
        says: "live holds with no fix dated to end them".to_owned(),
        now: count(undated.len()),
        target: Some(0.0),
        owner: undated
            .first()
            .map_or_else(|| OWNER.to_owned(), |(_, m)| holder(m)),
        behind: undated
            .iter()
            .map(|(_, m)| {
                let (id, from) = (clean(short_id(&m.id)), holder(m));
                let why = if unread && m.from == STOPPED {
                    UNREAD
                } else {
                    ""
                };
                format!("[{id}] {}{why} · {from}", short(&clean(&m.text)))
            })
            .collect(),
    }
}

/// When a message was sent, in seconds: its `at`, or else its id's stamp.
fn sent_at(m: &Message) -> Option<i64> {
    m.at.parse::<Timestamp>()
        .ok()
        .map(Timestamp::as_second)
        .or_else(|| stamped_at(&m.id).map(|ms| ms / 1000))
}

/// The holds the asks list `text` dates at `now`, by short id: each named in
/// `hold` on an ask's latest line, keyed by when and what was asked,
/// that is neither landed nor closed and gives an `expected` time still
/// to come.
fn dated(text: &str, now: i64) -> BTreeSet<String> {
    let mut latest = BTreeMap::new();
    for ask in super::asks(text) {
        let asked = crate::tracking::asked(&ask);
        let open = ask["landed"].is_null() && ask["closed"].is_null();
        let due = seconds(&ask["expected"]).is_some_and(|expected| expected > now);
        let hold = ask["hold"]
            .as_str()
            .filter(|_| open && due)
            .map(|hold| short_id(hold).to_owned());
        latest.insert(asked, hold);
    }
    latest.into_values().flatten().collect()
}

#[cfg(test)]
mod tests;
