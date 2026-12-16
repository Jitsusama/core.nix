//! The hubs of the realm's subjects, as the daemon interface holds them: a
//! record for each subject a cell declares, naming the cells a need on it
//! goes to first. A router finds a need's fit through them in a hop where
//! ties alone take several.
//!
//! A hub is made by the node's own count and grants nothing: it is where
//! a need is sent first, never a cell that may do more than another, so a
//! cell gains no power by declaring a subject or being made its hub.
//!
//! Each subject has a hub for every [`HOLDERS_A_HUB`] cells that declare
//! it, and each hub names at most [`MOST_FITS`] of them as its fits, the
//! least heard lately first, since a cell talking least has the most room
//! for a need. A cell hubs one subject, the rarest first, so a subject
//! only a few hold still gets one of them: where too few of its holders
//! are free, those hubbing fewest hub it too, since a subject with no
//! hub loses the needs only a hub would find, and one with a hub short
//! sends all its needs to fewer cells than its holders could share them
//! among.

use std::borrow::Cow;
use std::collections::hash_map::Entry;
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::hash::BuildHasher;

use serde_json::json;

use crate::record::{Session, State};
use crate::{daemon, facts, forage, networks};

/// The kind of a subject's hubs' record.
pub const KIND: &str = "hub";

#[cfg(test)]
thread_local! {
    /// How many records this thread asked [`heard`] of, for the test
    /// that holds a fold to the cells' own.
    pub static HEARD_ASKED: std::cell::Cell<u32> = const { std::cell::Cell::new(0) };
}

/// The fields of a subject's hubs that change while it lives.
pub const LIVE: [&str; 3] = ["hub", "fits", "hubs"];

/// How many cells declaring a subject make it one more hub.
const HOLDERS_A_HUB: usize = 10;

/// The most fits a hub names.
const MOST_FITS: usize = 5;

/// How much a cell's own record of talk, a `tie:<cell>` record, says it
/// was heard lately: its messages in the last hour, and each of the day's
/// as a 24th of one, so an hour's talk outweighs a day's of the same; by
/// its cell. None for a tie between two, or a record it can't read.
#[must_use]
pub fn heard(talk: &serde_json::Value) -> Option<(String, f64)> {
    #[cfg(test)]
    HEARD_ASKED.set(HEARD_ASKED.get() + 1);
    let cell = talk["key"].as_str()?.strip_prefix("tie:")?;
    if cell.contains('~') {
        return None;
    }
    let (hour, today) = (talk["hour"].as_u64()?, talk["today"].as_u64()?);
    let (hour, today) = (u32::try_from(hour).ok()?, u32::try_from(today).ok()?);
    Some((cell.to_owned(), f64::from(hour) + f64::from(today) / 24.0))
}

/// A cell that declares subjects, and how much it was heard lately.
#[derive(Debug, Clone, PartialEq)]
pub struct Holder {
    /// Its address.
    pub address: String,
    /// The subjects it declares.
    pub subjects: Vec<String>,
    /// How much it talked lately, as [`heard`] tells it: the less, the
    /// more room it has.
    pub heard: f64,
}

/// The holders among `sessions`, as the node reads them: each running
/// and named by an address, saying a subject, and heard as `heard` says
/// of its address in upper case, as tie records are keyed. It takes the
/// sessions whole, as the node clones them out of what it holds, so each
/// address moves into its holder rather than being copied. The fold of
/// the ties that makes `heard` is the caller's, outside it.
#[must_use]
pub fn holders<S: BuildHasher>(
    sessions: Vec<Session>,
    heard: &HashMap<String, f64, S>,
) -> Vec<Holder> {
    holders_by(sessions, |session| {
        // Tie records are keyed in upper case.
        heard
            .get(&session.address.to_ascii_uppercase())
            .copied()
            .unwrap_or_default()
    })
}

/// [`holders`], each heard as `heard` says of its session whole: an
/// address alone doesn't tell a cell of this machine's from a session
/// another machine says at the same one, so a node that counts by
/// more than its own fold says which count is whose.
#[must_use]
pub fn holders_by(sessions: Vec<Session>, heard: impl Fn(&Session) -> f64) -> Vec<Holder> {
    sessions
        .into_iter()
        .filter_map(|session| {
            let subjects = held(&session)?;
            Some(Holder {
                heard: heard(&session),
                subjects,
                address: session.address,
            })
        })
        .collect()
}

/// The subjects `session` takes a need for, which make it a holder:
/// those it declares, where it runs and goes by an address. None of
/// one that declares none.
fn held(session: &Session) -> Option<Vec<String>> {
    // One ended, or out of reach, takes no need.
    if !matches!(session.state, State::Busy | State::Idle) {
        return None;
    }
    if !forage::is_address(&session.address) {
        return None;
    }
    let subjects = networks::subjects(&session.presence["subjects"]);
    Some(subjects).filter(|subjects| !subjects.is_empty())
}

/// Whether `session` is a holder ([`held`]): what a node's fold of
/// names asks, so the fold and the hubs give a name to the same cell.
#[must_use]
pub fn holds(session: &Session) -> bool {
    held(session).is_some()
}

/// `sessions` with one holder for a name, in whatever case, of those
/// living elsewhere than `here`. A fit is an address and no more, so
/// a need sent to one reaches whichever cell answers to it. Only a
/// session that would be a holder ([`held`]) keeps a name, this
/// machine's own first: one living elsewhere stands by no name a
/// holder of this machine's lists, its own address or another, else
/// a machine's word would stand a cell of this machine's among a
/// subject's fits with other subjects or another count. Of the
/// holders elsewhere that go by one address the one kept is the
/// first by its machine and then by its id. So one that declares
/// nothing, or has ended, unseats none, here or elsewhere: lanes of
/// one quest on two machines share the quest's code, and the lane
/// elsewhere stands by it where the session here holds no subject.
/// Each of this machine's own is kept, and where none lives
/// elsewhere nothing is looked at.
#[must_use]
pub fn one_each(mut sessions: Vec<Session>, here: &str) -> Vec<Session> {
    if sessions.iter().all(|session| session.machine == here) {
        return sessions;
    }
    // Every name a holder of this machine's answers to, in capitals.
    let mut own: HashSet<String> = HashSet::new();
    for session in &sessions {
        if session.machine != here || held(session).is_none() {
            continue;
        }
        own.insert(session.address.to_ascii_uppercase());
        let more = session.presence["addresses"].as_array();
        let more = more.into_iter().flatten().filter_map(|name| name.as_str());
        own.extend(more.map(str::to_ascii_uppercase));
    }
    // By address in capitals, where the holder elsewhere that keeps it
    // stands.
    let mut keeps: HashMap<String, usize> = HashMap::new();
    for (at, session) in sessions.iter().enumerate() {
        let address = session.address.to_ascii_uppercase();
        if session.machine == here || own.contains(&address) || held(session).is_none() {
            continue;
        }
        match keeps.entry(address) {
            Entry::Vacant(free) => {
                free.insert(at);
            }
            Entry::Occupied(mut taken) => {
                let kept = &sessions[*taken.get()];
                if (&session.machine, &session.id) < (&kept.machine, &kept.id) {
                    taken.insert(at);
                }
            }
        }
    }
    let mut at = 0;
    sessions.retain(|session| {
        at += 1;
        session.machine == here
            || keeps.get(&session.address.to_ascii_uppercase()) == Some(&(at - 1))
    });
    sessions
}

/// How much each of `own` talked, as its machine says it with its
/// facts ([`facts::Machine::talked`]): each a session of the machine
/// given as the address it is reached at and as it stands as a cell,
/// under whose name its talk is heard, and counted as a holder is
/// ([`holders`]), so one holding no subject is left out. It is said by
/// the address in capitals, no more than [`facts::MOST_TALKED`] of
/// them, the first by address; none where no cell holds a subject.
#[must_use]
pub fn talked<S: BuildHasher>(
    own: Vec<(String, Session)>,
    heard: &HashMap<String, f64, S>,
) -> Option<BTreeMap<String, f64>> {
    let mut talked: BTreeMap<String, f64> = own
        .into_iter()
        .filter(|(reached, _)| forage::is_address(reached))
        .filter_map(|(reached, cell)| {
            let holder = holders(vec![cell], heard).pop()?;
            Some((reached.to_ascii_uppercase(), holder.heard))
        })
        .collect();
    while talked.len() > facts::MOST_TALKED {
        talked.pop_last();
    }
    Some(talked).filter(|talked| !talked.is_empty())
}

/// A quest more than one living session works on at once, as the
/// sessions a node holds say ([`doubles`]).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Doubled {
    /// The living sessions working on it, by id, the least first.
    pub ids: Vec<String>,
    /// The one of them that holds it, by id: its forage alone says the
    /// quest's purpose.
    pub holder: String,
    /// The one that holds it, by its address, which the others' forages
    /// name as whose purpose they borrow.
    pub holder_address: String,
}

impl Doubled {
    /// The others of `id`'s double, by id, the least first.
    #[must_use]
    pub fn others(&self, id: &str) -> Vec<String> {
        self.ids
            .iter()
            .filter(|each| *each != id)
            .cloned()
            .collect()
    }
}

/// A living session that works on a quest, as [`doubles`] reads it:
/// all it reads of one, so whoever keeps what it answered knows what
/// that was made of. A session lives while it runs, busy or idle, and
/// its presence doesn't say it parked ([`crate::state::lives`]).
#[derive(Debug, Clone, Copy)]
pub struct Working<'a> {
    /// The quest it works on, by id.
    pub quest: &'a str,
    /// The machine it runs on.
    pub machine: &'a str,
    /// Its id.
    pub id: &'a str,
    /// Its address.
    pub address: &'a str,
    /// Whether the node's own book started it.
    pub booked: bool,
    /// Whether it is a holder, as [`holds`] reads.
    pub holds: bool,
}

/// The quests among `working`, the living sessions that work on one,
/// by id, that more than one of them works on: each is flagged, and
/// none refused.
/// One id is one session wherever it runs, so the two places of a carry
/// make no double. Its holder is one the node's own book
/// started, since a quest is a presence's own word and any session may
/// say another's (a security read of 10 December 2026); then one that
/// declares a subject, as [`holds`] reads, else any; of several, the
/// least by its machine and then its id, as [`one_each`] keeps one of a
/// name. Each node judges by the sessions it holds, so a room that
/// hears no room beside it says fewer doubles than home, and two nodes
/// may name different holders.
#[must_use]
pub fn doubles<'a>(working: impl IntoIterator<Item = Working<'a>>) -> HashMap<String, Doubled> {
    let mut living: HashMap<&str, Vec<Working<'a>>> = HashMap::new();
    for session in working {
        living.entry(session.quest).or_default().push(session);
    }
    living
        .into_iter()
        .filter(|(_, sessions)| sessions.len() > 1)
        .filter_map(|(quest, sessions)| {
            let holder = sessions
                .iter()
                .min_by_key(|one| (!one.booked, !one.holds, one.machine, one.id))?;
            let mut ids: Vec<String> = sessions.iter().map(|one| one.id.to_owned()).collect();
            ids.sort();
            let doubled = Doubled {
                ids,
                holder: holder.id.to_owned(),
                holder_address: holder.address.to_owned(),
            };
            Some((quest.to_owned(), doubled))
        })
        .collect()
}

/// Each declared subject's hubs, by key, a subject read by
/// [`networks::subject_key`] so two cells saying it differently hold the
/// same one, as the cap counts it. Holders at one address, in any case,
/// are one holder, the first of them, of every subject any of them
/// says, since a need sent to the address reaches whichever answers to
/// it: the address is one fit of a subject and hubs one subject as a
/// cell does. Each is held as its bytes as soon as it is made, so the
/// kind is never held whole as values too.
#[must_use]
pub fn records(holders: &[Holder]) -> BTreeMap<String, daemon::Record> {
    let mut held: BTreeMap<String, BTreeSet<usize>> = BTreeMap::new();
    {
        // The first holder at each address in capitals, which stands
        // for every holder there; an address already in capitals is
        // borrowed, so the realm's addresses are not copied, and the
        // map is gone before any record is made.
        let mut first: HashMap<Cow<'_, str>, usize> = HashMap::new();
        for (at, holder) in holders.iter().enumerate() {
            let address = if holder.address.bytes().any(|b| b.is_ascii_lowercase()) {
                Cow::Owned(holder.address.to_ascii_uppercase())
            } else {
                Cow::Borrowed(holder.address.as_str())
            };
            let at = *first.entry(address).or_insert(at);
            for subject in &holder.subjects {
                held.entry(networks::subject_key(subject))
                    .or_default()
                    .insert(at);
            }
        }
    }
    // Each subject's holders, least heard first, the rarest subject first.
    let mut subjects: Vec<(String, Vec<usize>)> = held
        .into_iter()
        .map(|(subject, at)| {
            let mut at: Vec<usize> = at.into_iter().collect();
            at.sort_by(|one, other| quieter(&holders[*one], &holders[*other]));
            (subject, at)
        })
        .collect();
    // Stable, and `held` gave the subjects in key order, so those held
    // alike stay in key order with no subject compared.
    subjects.sort_by_key(|(_, at)| at.len());
    let mut hubbing = vec![0_usize; holders.len()];
    subjects
        .into_iter()
        .map(|(subject, at)| {
            let hubs = hubs_of(&at, &mut hubbing);
            let listed: Vec<serde_json::Value> = hubs
                .iter()
                .enumerate()
                .map(|(nth, hub)| {
                    let fits: Vec<&str> = at
                        .iter()
                        .skip(nth)
                        .step_by(hubs.len())
                        .take(MOST_FITS)
                        .map(|fit| holders[*fit].address.as_str())
                        .collect();
                    json!({"hub": holders[*hub].address, "fits": fits})
                })
                .collect();
            // The first hub stands alone too, for a reader of one hub.
            let fields = json!({
                "subject": subject,
                "hub": listed[0]["hub"],
                "fits": listed[0]["fits"],
                "hubs": listed,
            });
            let key = daemon::key(KIND, &subject);
            let record = daemon::Record::from(daemon::record(KIND, &subject, 0, fields));
            (key, record)
        })
        .collect()
}

/// The hubs of a subject held by `at`, least heard first: one for every
/// [`HOLDERS_A_HUB`] of them, of those hubbing nothing yet, and where
/// too few are, the rest of them hubbing fewest, so every subject has as
/// many as its holders make.
fn hubs_of(at: &[usize], hubbing: &mut [usize]) -> Vec<usize> {
    let wanted = at.len().div_ceil(HOLDERS_A_HUB);
    let mut hubs: Vec<usize> = at
        .iter()
        .copied()
        .filter(|one| hubbing[*one] == 0)
        .take(wanted)
        .collect();
    if hubs.len() < wanted {
        let mut busy: Vec<usize> = at.iter().copied().filter(|one| hubbing[*one] > 0).collect();
        // Stable, so the least heard of those hubbing alike comes first.
        busy.sort_by_key(|one| hubbing[*one]);
        hubs.extend(busy.into_iter().take(wanted - hubs.len()));
    }
    for hub in &hubs {
        hubbing[*hub] += 1;
    }
    hubs
}

/// Which of two cells was heard less lately, the address settling a tie.
fn quieter(one: &Holder, other: &Holder) -> std::cmp::Ordering {
    one.heard
        .total_cmp(&other.heard)
        .then_with(|| one.address.cmp(&other.address))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn holder(address: &str, subjects: &[&str], heard: f64) -> Holder {
        Holder {
            address: address.to_owned(),
            subjects: subjects.iter().map(|&one| one.to_owned()).collect(),
            heard,
        }
    }

    /// The records `holders` make, each read back from its bytes.
    fn read_back(holders: &[Holder]) -> BTreeMap<String, serde_json::Value> {
        records(holders)
            .into_iter()
            .map(|(key, record)| {
                let read = serde_json::from_str(record.as_str()).expect("a record reads back");
                (key, read)
            })
            .collect()
    }

    fn hubs(records: &BTreeMap<String, serde_json::Value>, subject: &str) -> Vec<String> {
        records[&daemon::key(KIND, subject)]["hubs"]
            .as_array()
            .expect("a subject lists its hubs")
            .iter()
            .map(|hub| hub["hub"].as_str().expect("a hub is an address").to_owned())
            .collect()
    }

    #[test]
    fn a_subjects_hub_is_its_least_heard_holder_and_names_its_fits() {
        let made = read_back(&[
            holder("KESTRL", &["mycelium:hubs"], 3.0),
            holder("OSPREY", &["Mycelium:Hubs"], 0.5),
            holder("TERNSS", &["mycelium:hubs"], 1.0),
        ]);
        let record = &made["hub:mycelium:hubs"];
        assert_eq!(
            record["hub"], "OSPREY",
            "the quietest holder hubs it: {record}"
        );
        assert_eq!(
            record["fits"],
            json!(["OSPREY", "TERNSS", "KESTRL"]),
            "its fits are its holders, quietest first, the case it was said in aside"
        );
        assert_eq!(
            record["hubs"][0],
            json!({"hub": "OSPREY", "fits": record["fits"]})
        );
        assert_eq!(record["kind"], KIND);
    }

    #[test]
    fn holders_at_one_address_are_one_fit_of_a_subject_they_both_say() {
        let made = read_back(&[
            holder("WADE01", &["harbour:tides", "harbour:kelp"], 1.0),
            holder("OSPREY", &["harbour:tides"], 2.0),
            holder("wade01", &["Harbour:Tides"], 1.0),
        ]);
        assert_eq!(
            made["hub:harbour:tides"]["fits"],
            json!(["WADE01", "OSPREY"]),
            "an address takes one fit of a subject, however many hold it there"
        );
        assert_eq!(made["hub:harbour:kelp"]["fits"], json!(["WADE01"]));
    }

    #[test]
    fn an_address_hubbing_one_subject_hubs_no_other_a_free_holder_can() {
        let made = read_back(&[
            holder("WADE01", &["harbour:tides"], 1.0),
            holder("OSPREY", &["harbour:tides"], 2.0),
            holder("wade01", &["harbour:kelp"], 1.0),
        ]);
        assert_eq!(
            made["hub:harbour:tides"]["hub"], "OSPREY",
            "an address hubbing the rarer subject leaves the other to a holder hubbing none"
        );
        assert_eq!(
            made["hub:harbour:kelp"]["hub"], "WADE01",
            "a subject only a later holder at an address says is hubbed by the address, \
             as its first holder spells it"
        );
    }

    #[test]
    fn an_address_first_said_in_lower_case_is_one_fit_as_its_first_holder_spells_it() {
        let made = read_back(&[
            holder("wade01", &["harbour:tides"], 1.0),
            holder("OSPREY", &["harbour:tides"], 2.0),
            holder("WADE01", &["harbour:tides", "harbour:kelp"], 1.0),
        ]);
        assert_eq!(
            made["hub:harbour:tides"]["fits"],
            json!(["wade01", "OSPREY"]),
            "an address in any case is one fit, named as its first holder names it"
        );
        assert_eq!(made["hub:harbour:kelp"]["fits"], json!(["wade01"]));
    }

    #[test]
    fn cells_saying_a_subject_in_any_case_share_its_hub_as_the_cap_folds_it() {
        // Each cell's subjects pass the cap alone, as the node's do, so
        // only the hub's own fold can join what two cells say.
        let cell = |address: &str, said: serde_json::Value, heard: f64| Holder {
            address: address.to_owned(),
            subjects: networks::subjects(&said),
            heard,
        };
        let made = read_back(&[
            cell("KESTRL", json!(["école", "Straße"]), 0.0),
            cell("OSPREY", json!(["ÉCOLE", "STRASSE"]), 1.0),
        ]);
        assert_eq!(
            made.keys().cloned().collect::<Vec<_>>(),
            ["hub:strasse", "hub:straße", "hub:école"],
            "an accented subject in two cases is one hub, and two the cap keeps apart are two"
        );
        assert_eq!(
            made["hub:école"]["fits"],
            json!(["KESTRL", "OSPREY"]),
            "both cells fit the one they said in different cases"
        );
    }

    #[test]
    fn a_cell_hubs_the_rarest_of_its_subjects_and_a_lone_holder_hubs_each() {
        let made = read_back(&[
            holder("KESTRL", &["common", "rare"], 0.0),
            holder("OSPREY", &["common"], 1.0),
            holder("SKIFFS", &["lone", "lonely"], 0.0),
        ]);
        assert_eq!(
            hubs(&made, "rare"),
            ["KESTRL"],
            "the rarest is hubbed first"
        );
        assert_eq!(
            hubs(&made, "common"),
            ["OSPREY"],
            "a cell hubs one subject while another holder is free"
        );
        assert_eq!(hubs(&made, "lone"), ["SKIFFS"]);
        assert_eq!(
            hubs(&made, "lonely"),
            ["SKIFFS"],
            "a subject whose every holder hubs another still has a hub"
        );
    }

    #[test]
    fn subjects_held_alike_are_hubbed_in_the_order_of_their_keys() {
        // Said in the other order, so only the keys' order can put them.
        let made = read_back(&[
            holder("KESTRL", &["beta", "alpha"], 0.0),
            holder("OSPREY", &["beta", "alpha"], 1.0),
        ]);
        assert_eq!(
            hubs(&made, "alpha"),
            ["KESTRL"],
            "the first in key order takes the quietest holder"
        );
        assert_eq!(
            hubs(&made, "beta"),
            ["OSPREY"],
            "the next takes who is free"
        );
    }

    #[test]
    fn a_subject_has_a_hub_for_every_ten_holders_each_with_at_most_five_fits() {
        let many: Vec<Holder> = (0..21)
            .map(|n| holder(&format!("K{n:05}"), &["busy"], f64::from(n)))
            .collect();
        let made = read_back(&many);
        assert_eq!(hubs(&made, "busy"), ["K00000", "K00001", "K00002"]);
        let record = &made["hub:busy"];
        for hub in record["hubs"].as_array().expect("its hubs") {
            let fits = hub["fits"].as_array().expect("its fits");
            assert_eq!(fits.len(), MOST_FITS, "{hub}");
        }
        assert_eq!(
            record["hubs"][1]["fits"],
            json!(["K00001", "K00004", "K00007", "K00010", "K00013"]),
            "the holders are shared out among the hubs, so no two name the same fit"
        );
    }

    #[test]
    fn a_subject_whose_holders_each_hub_a_rarer_one_keeps_a_hub_for_every_ten() {
        // Each of 21 holders also says a subject of its own, which it hubs
        // first, so none is free when the shared one's turn comes.
        let many: Vec<Holder> = (0..21)
            .map(|n| {
                let own = format!("own {n}");
                holder(&format!("K{n:05}"), &["busy", &own], f64::from(n))
            })
            .collect();
        let made = read_back(&many);
        assert_eq!(
            hubs(&made, "busy"),
            ["K00000", "K00001", "K00002"],
            "the least heard of those hubbing fewest make up its three"
        );
        let fits: usize = made["hub:busy"]["hubs"]
            .as_array()
            .expect("its hubs")
            .iter()
            .map(|hub| hub["fits"].as_array().expect("its fits").len())
            .sum();
        assert_eq!(fits, 15, "three hubs name five fits each");
        // Two free of the three it wants: the third is one hubbing already.
        let mut some = many.clone();
        some[20].subjects = vec!["busy".to_owned()];
        some[19].subjects = vec!["busy".to_owned()];
        assert_eq!(
            hubs(&read_back(&some), "busy"),
            ["K00019", "K00020", "K00000"],
            "the free come first, then the least heard of those hubbing already"
        );
    }

    #[test]
    fn a_holder_hubbing_more_is_passed_over_for_one_hubbing_fewer() {
        // Each of 21 holders hubs a subject of its own first, and K00001
        // hubs a second, so when the shared one's turn comes it hubs two
        // while every other holder hubs one.
        let many: Vec<Holder> = (0..21)
            .map(|n| {
                let own = format!("own {n}");
                let mut says = vec!["busy", own.as_str()];
                if n == 1 {
                    says.push("own more");
                }
                holder(&format!("K{n:05}"), &says, f64::from(n))
            })
            .collect();
        assert_eq!(
            hubs(&read_back(&many), "busy"),
            ["K00000", "K00002", "K00003"],
            "K00001 is heard less than K00002, but hubs two to their one"
        );
    }

    #[test]
    fn a_cell_is_heard_by_its_own_talk_an_hours_outweighing_a_days() {
        // As `tie::records` makes a cell's own record.
        let cell = json!({"key": "tie:KESTRL", "kind": "tie", "hour": 2, "today": 48});
        assert_eq!(heard(&cell), Some(("KESTRL".to_owned(), 4.0)));
        let quiet = json!({"key": "tie:OSPREY", "kind": "tie", "hour": 0, "today": 47});
        assert!(heard(&quiet).expect("read").1 < heard(&cell).expect("read").1);
        let tie = json!({"key": "tie:KESTRL~OSPREY", "kind": "tie", "hour": [1, 0]});
        assert_eq!(heard(&tie), None, "a tie between two is no cell's own talk");
    }

    #[test]
    fn a_realm_declaring_nothing_has_no_hubs() {
        assert!(records(&[holder("KESTRL", &[], 0.0)]).is_empty());
    }
}
