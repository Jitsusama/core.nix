//! The cells carried sessions arrive with. A session carried here from
//! another machine runs under a new address, so without what its cell
//! brought it would stand as a cell nobody has heard of, its ties and
//! its name left behind. The machine it left puts its cell beside its
//! done file in the quest's handover ([`crate::carry::cell`]), and its
//! node asks this one, over their link, to start the session here. This
//! node notes each carry it so starts, reads the cell left for that
//! session in the folder the carry names, once, keeps it for a day
//! after the session last ran here, so one resumed later stands as it
//! again, and makes the session stand as its cell again: named
//! by it in the networks, its new address an alias of it, and the ties
//! it brought kept beside those this node makes, each for a day from
//! when it was heard, as long as a tie is told of. What is kept is held
//! in memory alone, so a node that restarts forgets it, and a session
//! resumed after stands under its own address.
//!
//! The handover is its sessions' to write, so a file there proves no
//! carry: only a session a linked node asked this one to start as a
//! carry is read for.

use std::collections::{BTreeMap, HashMap};
use std::ffi::OsStr;
use std::fs;
use std::path::Path;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, PoisonError};

use serde_json::Value;

use super::tie;
use crate::carry::cell::{self, Brought};
use crate::carry::through;
use crate::daemon;
use crate::forage;
use crate::record::{Session, State};
use crate::state::Handed;

/// How long a tie a cell brought is kept from when it was heard, in
/// milliseconds: a day, as a tie is told of.
const KEPT: i64 = 24 * 60 * 60 * 1000;

/// How long a carry started here is waited on for its session to run
/// here, in milliseconds: an hour, well past any carry's arrival.
const WAITED: i64 = 60 * 60 * 1000;

/// How many carries started here are held at once, the earliest let go
/// first, so no linked node's starts grow what is held without bound.
const CARRIES_MOST: usize = 256;

/// How many cells sessions arrived with are kept at once, those whose
/// sessions ran here longest ago let go first, as carries are, and
/// never one whose session runs here.
const KEPT_MOST: usize = CARRIES_MOST;

/// The strength a brought tie may have where this node holds none: a
/// message's, heard as it arrived.
const STRONGEST_ALONE: f64 = 1.0;

/// A carry a linked node asked this one to start: the quest the session
/// was carried in, the folder of the quest's handover its machine left
/// it in, and when it was started, in milliseconds since the epoch.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Carried {
    /// The quest it was carried in.
    pub(super) quest: String,
    /// The handover folder the machine it left wrote, as the carry said.
    pub(super) from: String,
    /// When it was started.
    pub(super) at: i64,
}

/// A cell a session arrived with, and when its session last ran here,
/// in milliseconds since the epoch.
#[derive(Debug, Clone, PartialEq)]
struct Kept {
    /// The cell.
    brought: Brought,
    /// When its session last ran here.
    ran: i64,
    /// Whether its ties are held to [`bounded`]'s strength yet.
    bounded: bool,
    /// Whether it stands as its session's cell: one another session's
    /// name takes stands as none, but is kept as it is, so once it can
    /// stand again it keeps the bound it had rather than being read from
    /// its file and bounded anew.
    stands: bool,
    /// The machine its session arrived at.
    machine: String,
}

/// The cells that stand, by session id, each with the machine its
/// session arrived at.
struct Stood(BTreeMap<String, (String, String)>);

impl Stood {
    /// The cell `session` arrived with. A cell is a fact of its
    /// session on the machine it arrived at: one carried on is said
    /// by the next machine under the same id, and is no cell here,
    /// whatever address that machine says for it.
    fn of(&self, session: &Session) -> Option<&String> {
        let (machine, cell) = self.0.get(&session.id)?;
        (*machine == session.machine).then_some(cell)
    }
}

/// A carry started here, waited on for its session to run here, and
/// what came of it so far.
#[derive(Debug)]
struct Waited {
    /// The carry.
    carry: Carried,
    /// Whether its session has run here.
    ran: bool,
    /// Whether a cell has stood for it.
    stood: bool,
}

/// The cells sessions that ran here arrived with, by session id, and
/// the carries started here they may arrive by.
#[derive(Debug, Default)]
pub(super) struct Arrivals {
    /// The cell each session arrived with.
    kept: Mutex<BTreeMap<String, Kept>>,
    /// The carry each session was started here by.
    carries: Mutex<BTreeMap<String, Waited>>,
    /// How many carries were noted. One noted lets the cell its
    /// session arrived with go, and so the ties it brought, with no
    /// watch told until the cells are next read: what is kept of the
    /// ties is held to this beside what their watches were told.
    noted: AtomicU64,
    /// How many readings changed the cell some session goes by:
    /// with the carries noted, every change to what [`Self::named`]
    /// names, so what is kept of the sessions as they go by here is
    /// held to the two.
    arrived: AtomicU64,
}

impl Arrivals {
    /// Notes that a linked node asked this one to start the session
    /// `session` as `carry`, so its cell is read once it runs here, in
    /// place of any it arrived with before.
    pub(super) fn carried(&self, session: &str, carry: Carried) {
        self.noted(session, carry, false);
    }

    /// As [`Self::carried`], only where no cell is kept for `session`
    /// here, so one read for it is read no second time: a room
    /// beside's word of a carry, which a seat there can have its node
    /// say again, takes no cell from a session that has one, whether
    /// it stands as it or another goes by its name for now. A carry
    /// only waited on has had nothing read, so the newer word takes
    /// its place and its hour, as a carry taken again needs. Answers
    /// whether it was noted.
    pub(super) fn carried_anew(&self, session: &str, carry: Carried) -> bool {
        self.noted(session, carry, true)
    }

    /// Notes the carry `carry` of `session`, in place of any cell it
    /// arrived with before, or where `anew` says so only if it has
    /// none. Answers whether it was noted.
    fn noted(&self, session: &str, carry: Carried, anew: bool) -> bool {
        // Both held at once, in the order `read` takes them, so no read
        // between the two finds the old cell gone and its carry still
        // waited on, and keeps the old cell in place of the new.
        let mut carries = self.carries.lock().unwrap_or_else(PoisonError::into_inner);
        let mut kept = self.kept.lock().unwrap_or_else(PoisonError::into_inner);
        if anew && kept.contains_key(session) {
            return false;
        }
        kept.remove(session);
        // Counted once the cell is gone, so nothing kept at this count
        // holds it.
        self.noted.fetch_add(1, Ordering::SeqCst);
        drop(kept);
        let waited = Waited {
            carry,
            ran: false,
            stood: false,
        };
        carries.insert(session.to_owned(), waited);
        while carries.len() > CARRIES_MOST {
            let earliest = carries
                .iter()
                .min_by_key(|(_, waited)| waited.carry.at)
                .map(|(session, _)| session.clone());
            if let Some(earliest) = earliest {
                carries.remove(&earliest);
            }
        }
        true
    }

    /// How many carries were noted so far.
    pub(super) fn noted_so_far(&self) -> u64 {
        self.noted.load(Ordering::SeqCst)
    }

    /// How many readings changed the cell a session goes by, so far.
    pub(super) fn arrived_so_far(&self) -> u64 {
        self.arrived.load(Ordering::SeqCst)
    }

    /// Reads, once, the cell each of `sessions` running on `machine`
    /// that a carry started here arrived with, in the folder of its
    /// quest's handover in `scratch` the carry named, and forgets each
    /// whose session hasn't run here for a day. Each tie it brought said
    /// heard after its carry started, or after `now`, is kept as heard
    /// at the earlier. Answers whether what is kept changed.
    pub(super) fn read(
        &self,
        scratch: &Path,
        machine: &str,
        sessions: &[Session],
        now: i64,
    ) -> bool {
        let here: Vec<&Session> = sessions
            .iter()
            .filter(|session| session.machine == machine && session.state != State::Ended)
            .collect();
        let runs = |id: &str| here.iter().any(|session| session.id == id);
        let mut carries = self.carries.lock().unwrap_or_else(PoisonError::into_inner);
        let mut kept = self.kept.lock().unwrap_or_else(PoisonError::into_inner);
        carries.retain(|id, waited| {
            let running = runs(id);
            waited.ran |= running;
            let held = running || now.saturating_sub(waited.carry.at) < WAITED;
            // A leaving machine names its folder as its node goes by in
            // the realm, and this node reads the one its link names, so
            // where none stood there a carry's session runs without its
            // cell, and only this says so. Quoted, since a linked node said them.
            if !held && waited.ran && !waited.stood {
                let Carried { from, quest, .. } = &waited.carry;
                said!(
                    "session {id:?}, carried from {from:?} in {quest:?}, ran here as no cell: \
                     none stood in its handover's folder {:?} while it ran",
                    through::short_host(from)
                );
            }
            held
        });
        let before = cells_of(&kept);
        kept.retain(|id, one| runs(id) || now.saturating_sub(one.ran) < KEPT);
        let mut arrived = Vec::new();
        for session in &here {
            if let Some(one) = kept.get_mut(&session.id) {
                one.ran = now;
                continue;
            }
            let Some(waited) = carries.get_mut(&session.id) else {
                continue;
            };
            if let Some(brought) = left_for(scratch, &waited.carry, &session.id) {
                waited.stood = true;
                let brought = settled(brought, waited.carry.at.min(now));
                let one = Kept {
                    brought,
                    ran: now,
                    bounded: false,
                    stands: true,
                    machine: session.machine.clone(),
                };
                kept.insert(session.id.clone(), one);
                arrived.push((session.id.clone(), waited.carry.clone()));
            }
        }
        // Only a cell whose session no longer runs here is let go, so
        // none that runs is read again each minute; those running are
        // bounded by the starts a node takes. Its carry goes with it, so
        // it is never read from its file and bounded anew.
        while kept.len() > KEPT_MOST {
            let earliest = kept
                .iter()
                .filter(|(id, _)| !runs(id))
                .min_by_key(|(_, one)| one.ran)
                .map(|(id, _)| id.clone());
            let Some(earliest) = earliest else {
                break;
            };
            kept.remove(&earliest);
            carries.remove(&earliest);
        }
        drop(carries);
        // A cell that another live session goes by, or that two
        // sessions running here say, stands as none of them, so no
        // session takes the name, and the talk, of another cell; one
        // whose session ended never takes a live one's, and two that
        // ended stand as neither. A session of this machine's goes by
        // its address or any other it lists, and one elsewhere by its
        // own address alone: a presence lists what it likes, and one
        // that listed a cell's name would stand it down.
        let taken: Vec<String> = kept
            .iter()
            .map(|(id, one)| (id, &one.brought))
            .filter(|(id, brought)| {
                let goes_by = |other: &Session| {
                    if other.machine == machine {
                        other.goes_by(&brought.cell)
                    } else {
                        other.address.eq_ignore_ascii_case(&brought.cell)
                    }
                };
                let other_is = sessions
                    .iter()
                    .any(|other| other.id != **id && other.state != State::Ended && goes_by(other));
                let twice = kept.iter().any(|(other, said)| {
                    other != *id
                        && (runs(other) || !runs(id))
                        && said.brought.cell.eq_ignore_ascii_case(&brought.cell)
                });
                other_is || twice
            })
            .map(|(id, _)| id.clone())
            .collect();
        let read_before = |id: &str| arrived.iter().all(|(new, _)| new != id);
        sets_standing(&mut kept, &taken, |id| runs(id) && read_before(id));
        says_arrived(&kept, &arrived);
        let moved = cells_of(&kept) != before;
        if moved {
            // Counted while the cells are still held, once they
            // changed, so nothing kept at this count holds the cells
            // as they were.
            self.arrived.fetch_add(1, Ordering::SeqCst);
        }
        moved
    }

    /// How many carries started here are waited on.
    #[cfg(test)]
    pub(super) fn carrying(&self) -> usize {
        self.carries
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .len()
    }

    /// Each session's cell, by session id.
    #[cfg(test)]
    fn cells(&self) -> BTreeMap<String, String> {
        cells_of(&self.kept.lock().unwrap_or_else(PoisonError::into_inner))
    }

    /// The cells that stand, each with the machine it arrived at.
    fn stood(&self) -> Stood {
        let kept = self.kept.lock().unwrap_or_else(PoisonError::into_inner);
        let stood = kept.iter().filter(|(_, one)| one.stands);
        Stood(
            stood
                .map(|(id, one)| (id.clone(), (one.machine.clone(), one.brought.cell.clone())))
                .collect(),
        )
    }

    /// `sessions` as they stand as cells: each that arrived named by the
    /// cell it brought, its own address kept among its presence's, so
    /// the networks name it as before it was carried.
    pub(super) fn named(&self, sessions: &mut [impl Handed]) {
        self.named_where(sessions, |_, _| true);
    }

    /// `sessions` as [`Self::named`] names them, each but where `who`,
    /// as the node folds names, tells its address as another name: one
    /// the node keeps from its cell ([`Self::pin`]) is heard under its
    /// address, so it is seated by that, and not by a name no talk of
    /// its is told under. One going by no address `who` tells nothing
    /// of, and it is seated as its cell, as it stands.
    pub(super) fn heard_as(&self, sessions: &mut [impl Handed], who: &HashMap<String, String>) {
        self.named_where(sessions, |session, cell| {
            who.get(&session.address.to_ascii_uppercase())
                .is_none_or(|named| named.eq_ignore_ascii_case(cell))
        });
    }

    /// `sessions` as [`Self::named`] names them, each only where
    /// `names` says of it and the cell it arrived with.
    fn named_where(&self, sessions: &mut [impl Handed], names: impl Fn(&Session, &str) -> bool) {
        let cells = self.stood();
        for handed in sessions {
            let session = handed.read();
            let Some(cell) = cells.of(session) else {
                continue;
            };
            if !names(session, cell) || session.address.eq_ignore_ascii_case(cell) {
                continue;
            }
            let session = handed.to_change();
            let address = std::mem::replace(&mut session.address, cell.clone());
            let presence = Arc::make_mut(&mut session.presence);
            if !presence.is_object() {
                *presence = Value::Object(serde_json::Map::new());
            }
            if !presence["addresses"].is_array() {
                presence["addresses"] = Value::Array(Vec::new());
            }
            if let Some(addresses) = presence["addresses"].as_array_mut() {
                addresses.push(Value::String(address));
            }
        }
    }

    /// The address each of `sessions` that arrived under another cell
    /// goes by, by that cell in upper case, as its ties name it.
    pub(super) fn own<'a>(
        &self,
        sessions: impl IntoIterator<Item = &'a Session>,
    ) -> HashMap<String, String> {
        let cells = self.stood();
        sessions
            .into_iter()
            .filter_map(|session| {
                let cell = cells.of(session)?;
                (!session.address.eq_ignore_ascii_case(cell))
                    .then(|| (cell.to_ascii_uppercase(), session.address.clone()))
            })
            .collect()
    }

    /// `aliases`, as the tie kind names cells, with each session's
    /// address, and every alias of it, naming the cell it arrived with
    /// instead, as `sessions` say each session's address. One that
    /// another machine says under an arrived session's id is passed
    /// over ([`Stood::of`]), as it is where the sessions are named
    /// ([`Self::named`]) and said to go by ([`Self::own`]). A session
    /// whose address is none ([`forage::is_address`]) is passed over,
    /// as [`tie::aliases`] passes over it: one that lists no name
    /// that is an address goes by its id ([`crate::mesh::session`]),
    /// which is no name a cell's ties are told by. The address is
    /// given to the cell whoever else `aliases` gave it to, so the
    /// node passes no session whose address is another holder's own
    /// address here, whatever it holds, nor, holding no subject, one
    /// whose address is a holder's own elsewhere: among a subject's fits that
    /// address is the holder's, and its talk is counted by it. Such a
    /// session's cell still names itself ([`Self::pin`]), and it is
    /// seated by its address ([`Self::heard_as`]).
    pub(super) fn alias<'a>(
        &self,
        sessions: impl IntoIterator<Item = &'a Session>,
        aliases: &mut HashMap<String, String>,
    ) {
        let cells = self.stood();
        for session in sessions {
            let Some(cell) = cells.of(session) else {
                continue;
            };
            if !forage::is_address(&session.address) {
                continue;
            }
            let address = session.address.to_ascii_uppercase();
            for named in aliases.values_mut() {
                if *named == address {
                    named.clone_from(cell);
                }
            }
            aliases.insert(address, cell.clone());
            aliases.insert(cell.clone(), cell.clone());
        }
    }

    /// `aliases` with the cell each of `sessions` arrived with naming
    /// itself, and its session's address left whose it is: for the
    /// sessions the node keeps from [`Self::alias`]. A cell that
    /// stands is so no name of a session that lists it, a holder's
    /// elsewhere at its session's address too, whose machine's word
    /// would else take the address and the cell's name both. A session
    /// whose address is none is passed over, as [`Self::alias`] passes
    /// over it.
    pub(super) fn pin<'a>(
        &self,
        sessions: impl IntoIterator<Item = &'a Session>,
        aliases: &mut HashMap<String, String>,
    ) {
        let cells = self.stood();
        let pinned = sessions
            .into_iter()
            .filter(|session| forage::is_address(&session.address))
            .filter_map(|session| cells.of(session));
        for cell in pinned {
            aliases.insert(cell.clone(), cell.clone());
        }
    }

    /// `made`, the tie records this node makes, with each tie and talk
    /// the cells that arrived brought heard within a day of `now`,
    /// where this node holds none of it heard later, and each talk
    /// brought that counts a message where what this node holds of
    /// it, though heard later, counts none ([`counts`]); whether it
    /// laid any. A cell's file is its session's to write, so the ties
    /// each cell brought are held to [`bounded`]'s count and strength,
    /// once, the first time they are weighed here: from then on they
    /// fade from when each was heard, as every tie held here does, and
    /// say the same strength each time. Each says its hour's counts as
    /// brought, and no more than its day's, for an hour from when it
    /// was heard, and none after ([`counted_at`]).
    pub(super) fn ties(&self, made: &mut BTreeMap<String, daemon::Record>, now: i64) -> bool {
        let mut kept = self.kept.lock().unwrap_or_else(PoisonError::into_inner);
        if kept.is_empty() {
            return false;
        }
        let mut laid = false;
        let bar = median_held(made, now);
        let most = most_held_by_one(made);
        for one in kept.values_mut().filter(|one| one.stands && !one.bounded) {
            one.brought.ties = bounded(&one.brought.ties, bar, most, now);
            one.bounded = true;
        }
        let brought = kept.values().filter(|one| one.stands).flat_map(|one| {
            let Brought { ties, talk, .. } = &one.brought;
            ties.iter().chain(talk.iter()).cloned()
        });
        for record in brought {
            let (Some(key), Some(heard)) = (record["key"].as_str(), record["heard"].as_i64())
            else {
                continue;
            };
            if now.saturating_sub(heard) >= KEPT {
                continue;
            }
            let key = key.to_owned();
            // Only a talk brought that counts a message asks what this
            // node's own record counts, so no tie's record is parsed.
            let brings = record["today"].as_u64().is_some_and(|today| today != 0);
            let later = (made.get(&key))
                .is_some_and(|held| held.heard() >= heard && (!brings || counts(held)));
            if !later {
                made.insert(key, daemon::Record::from(counted_at(record, heard, now)));
                laid = true;
            }
        }
        laid
    }
}

/// Whether `held`, a record this node made of the day's messages,
/// counts any of them. A cell's own talk counts those the cell
/// sent, so one only talked to has a record that counts none, heard
/// at the last message to it: no talk of its own to set against
/// what it brought, where that counts some. A tie's record, or
/// one whose count can't be read, counts.
fn counts(held: &daemon::Record) -> bool {
    held.value()["today"].as_u64() != Some(0)
}

/// `record`, a tie or a talk a cell brought, heard at `heard`, with
/// its hour's counts as this node says them at `now`: as brought,
/// and no more than its day's, until an hour is past when it was
/// heard, and none from then. The tie kind counts in a record's
/// hour only messages sent by when it was heard, so an hour on none
/// of them is within the hour; until then the count may still say
/// some that have left it, since the file says no time for each.
/// As brought for the day its talk was kept, a cell busy as it left
/// was heard as busy a day on, an hour's talk weighing as
/// twenty-four times a day's ([`super::hub::heard`]), and a cell's
/// file, its session's to write, could say an hour past its day.
/// Its day's counts stand as the file says them while it is kept. A
/// count that reads as none a tie could say counts none, and a
/// record that says no hour is given none.
fn counted_at(mut record: Value, heard: i64, now: i64) -> Value {
    let past = now.saturating_sub(heard) >= tie::HOUR;
    let one = |hour: &Value, today: &Value| {
        let most = if past {
            0
        } else {
            today.as_u64().unwrap_or_default()
        };
        Value::from(hour.as_u64().unwrap_or_default().min(most))
    };
    let today = &record["today"];
    let drained = match record.get("hour") {
        None | Some(Value::Null) => None,
        Some(Value::Array(hour)) => {
            let each = hour.iter().enumerate();
            Some(Value::Array(
                each.map(|(end, hour)| one(hour, &today[end])).collect(),
            ))
        }
        Some(hour) => Some(one(hour, today)),
    };
    if let Some(drained) = drained {
        record["hour"] = drained;
    }
    record
}

/// Says of each of `arrived`, a session whose cell was read just
/// now and the carry it was started by, which cell it stands as and
/// where it was carried from, or that the cell it brought stands as
/// none for now: once, as its cell is read. The cell is named by a
/// file in the handover of the machine it left, which that
/// machine's sessions can write, so the log is where a person reads
/// what a carried session came to stand as. Quoted, since a linked
/// node and that file said them.
fn says_arrived(kept: &BTreeMap<String, Kept>, arrived: &[(String, Carried)]) {
    for (id, Carried { from, quest, .. }) in arrived {
        let Some(one) = kept.get(id) else {
            continue;
        };
        let cell = &one.brought.cell;
        if one.stands {
            said!(
                "session {id:?}, carried from {from:?} in {quest:?}, stands here as the cell \
                 {cell:?}, which a file in its handover names"
            );
        } else {
            said!(
                "session {id:?}, carried from {from:?} in {quest:?}, brought the cell \
                 {cell:?}, which a file in its handover names: another live session goes by \
                 it, or two brought it, so it stands as none for now"
            );
        }
    }
}

/// Sets whether the cell each of `kept` brought stands, as none of
/// `taken` does, and says of each `said_of` takes what it stands as
/// now, where that moved since the read before: a session that runs
/// here whose cell wasn't read just now, which [`says_arrived`]
/// speaks for. So while a cell is kept and its session runs here,
/// the log holds each time it came to stand or stood no longer. A
/// cell let go, by its day's end, by the bound on those kept or by
/// a carry noted again, is said by nothing here. Quoted, since a
/// linked node and a file in a handover said them.
fn sets_standing(
    kept: &mut BTreeMap<String, Kept>,
    taken: &[String],
    said_of: impl Fn(&str) -> bool,
) {
    for (id, one) in kept.iter_mut() {
        let stands = !taken.contains(id);
        let moved = one.stands != stands && said_of(id);
        one.stands = stands;
        let cell = &one.brought.cell;
        if moved && stands {
            said!(
                "session {id:?}, carried here, now stands as the cell {cell:?} it brought, \
                 which stood as none until now"
            );
        } else if moved {
            said!(
                "session {id:?}, carried here, no longer stands as the cell {cell:?} it \
                 brought: another live session goes by it, or two brought it, so it stands \
                 as none for now"
            );
        }
    }
}

/// Each session's cell in `kept` that stands, by session id: what
/// changes what the networks say, as when a session last ran doesn't.
fn cells_of(kept: &BTreeMap<String, Kept>) -> BTreeMap<String, String> {
    kept.iter()
        .filter(|(_, one)| one.stands)
        .map(|(session, one)| (session.clone(), one.brought.cell.clone()))
        .collect()
}

/// What strength `tie`, saying `strength` heard at `heard`, has at
/// `now`, faded as every reader of ties fades it.
fn at_now(strength: f64, heard: i64, now: i64) -> f64 {
    strength * tie::faded(now.saturating_sub(heard).max(0))
}

/// The strength at `now` of the middle tie between two cells in
/// `made`, the weaker of the middle two where they are even, or
/// [`STRONGEST_ALONE`] where it holds none.
fn median_held(made: &BTreeMap<String, daemon::Record>, now: i64) -> f64 {
    let mut held: Vec<f64> = made
        .iter()
        .filter(|(key, _)| key.contains('~'))
        .filter_map(|(_, record)| {
            cell::strength(&record.value()).map(|one| at_now(one, record.heard(), now))
        })
        .collect();
    held.sort_by(f64::total_cmp);
    held.get(held.len().saturating_sub(1) / 2)
        .copied()
        .unwrap_or(STRONGEST_ALONE)
}

/// The most ties between two cells in `made` that any one cell has, and
/// at least one, so a node holding none still takes a brought cell's
/// strongest.
fn most_held_by_one(made: &BTreeMap<String, daemon::Record>) -> usize {
    let mut held: HashMap<&str, usize> = HashMap::new();
    for key in made.keys() {
        let pair = key.split_once(':').map_or(key.as_str(), |(_, pair)| pair);
        let Some((one, other)) = pair.split_once('~') else {
            continue;
        };
        for named in [one, other] {
            *held.entry(named).or_default() += 1;
        }
    }
    held.into_values().max().unwrap_or_default().max(1)
}

/// `ties`, the ties a cell brought: the `most` strongest at `now`, each
/// saying a strength no tie could have saying none, and each stronger
/// at `now` than `bar` made as strong as `bar`. A file can then bring
/// no more ties than a cell here holds, none stronger, as read at any
/// time, than the middle tie held here, and so put its cell first among
/// the ties of no cell that holds one stronger than the middle.
fn bounded(ties: &[Value], bar: f64, most: usize, now: i64) -> Vec<Value> {
    let strength_now = |tie: &Value| {
        tie["heard"]
            .as_i64()
            .zip(cell::strength(tie))
            .map_or(0.0, |(heard, strength)| at_now(strength, heard, now))
    };
    let mut ranked: Vec<&Value> = ties.iter().collect();
    ranked.sort_by(|one, other| strength_now(other).total_cmp(&strength_now(one)));
    ranked
        .into_iter()
        .take(most)
        .map(|tie| {
            let mut tie = tie.clone();
            if tie.get("strength").is_some() {
                let (strength, then) =
                    (cell::strength(&tie).unwrap_or_default(), strength_now(&tie));
                // Scaled by the ratio, under one, so the strongest a file
                // may say can't overflow to a strength JSON can't hold.
                let held = if then > bar {
                    strength * (bar / then)
                } else {
                    strength
                };
                tie["strength"] = held.into();
            }
            tie
        })
        .collect()
}

/// `brought` with each tie and its talk said heard after `then`, when
/// its carry started or it arrived, whichever was earlier, heard `then`
/// instead, once, so no time a file says makes a brought tie fade from
/// later than it left, nor puts it past this node's own for good.
fn settled(mut brought: Brought, then: i64) -> Brought {
    for record in brought.ties.iter_mut().chain(brought.talk.as_mut()) {
        if record["heard"].as_i64().is_some_and(|heard| heard > then) {
            record["heard"] = then.into();
        }
    }
    brought
}

/// The cell the session `id` arrived with by `carried`, as the file its
/// machine left in the handover says, or none: in the folder of the
/// machine the carry names, by its short name, as a leaving machine
/// names its folder. The handover is its sessions' to write, so no
/// folder of it is read through a link, nor any name that would leave
/// the folder it names. A cell whose name is no address
/// ([`forage::is_address`]) is none: a cell's file may name it with
/// `-` or `_`, and a session named so would hold no subject's hub
/// ([`super::hub::one_each`]) while the names it lists were folded to
/// it as a holder's.
fn left_for(scratch: &Path, carried: &Carried, id: &str) -> Option<Brought> {
    let machine = through::short_host(&carried.from);
    if ![carried.quest.as_str(), machine, id]
        .into_iter()
        .all(one_name)
    {
        return None;
    }
    let quest = scratch.join(&carried.quest);
    let handover = quest.join("handover");
    let from = handover.join(machine);
    if ![&quest, &handover, &from]
        .into_iter()
        .all(|path| folder(path))
    {
        return None;
    }
    cell::arrived(&from.join(format!("{id}{}", cell::FILE)), id)
        .filter(|brought| forage::is_address(&brought.cell))
}

/// Whether `path` is a folder itself, never a link to one.
fn folder(path: &Path) -> bool {
    fs::symlink_metadata(path).is_ok_and(|met| met.is_dir())
}

/// Whether `name` names one entry of a folder, never a path.
fn one_name(name: &str) -> bool {
    Path::new(name).file_name() == Some(OsStr::new(name))
}

#[cfg(test)]
mod tests {
    use std::collections::{BTreeMap, HashMap};
    use std::fs;
    use std::path::Path;
    use std::sync::Arc;

    use serde_json::{Value, json};

    use super::{Arrivals, CARRIES_MOST, Carried, KEPT, KEPT_MOST, WAITED};
    use crate::daemon;
    use crate::record::{Session, State};

    const QUEST: &str = "QEST-20261112-HARBOR";
    const NOW: i64 = 1_763_400_000_000;

    /// The session `id` going by `address` on `machine`, in [`QUEST`].
    fn session(id: &str, address: &str, machine: &str) -> Session {
        let mut session: Session = serde_json::from_value(json!({
            "id": id, "address": address, "machine": machine, "groups": [],
            "state": "busy",
            "at": "2026-11-17T17:20:00Z",
        }))
        .expect("a session");
        session.quest = Some(QUEST.to_owned());
        session
    }

    /// A carry of [`QUEST`] from `from`'s folder, started at [`NOW`].
    fn from(from: &str) -> Carried {
        Carried {
            quest: QUEST.to_owned(),
            from: from.to_owned(),
            at: NOW,
        }
    }

    /// Puts `said` as the cell `session` brought in `from`'s handover.
    fn left(scratch: &Path, from: &str, session: &str, said: &Value) {
        let handover = scratch.join(QUEST).join("handover").join(from);
        fs::create_dir_all(&handover).expect("a handover");
        let path = handover.join(format!("{session}.cell.json"));
        fs::write(&path, serde_json::to_vec(said).expect("said")).expect("written");
    }

    fn harbour() -> Value {
        json!({
            "session": "s-harbour",
            "cell": "HARBOR",
            "ties": [{"key": "tie:HARBOR~KELP01", "kind": "tie", "heard": NOW - 60_000,
                      "strength": 2.0}],
            "talk": {"key": "tie:HARBOR", "kind": "tie", "heard": NOW - KEPT, "ties": 1},
        })
    }

    #[test]
    fn only_a_session_a_carry_started_here_arrives_and_only_from_its_folder() {
        let scratch = tempfile::tempdir().expect("a scratch folder");
        left(scratch.path(), "tern", "s-harbour", &harbour());
        // Left as if carried, but no carry started it here.
        left(
            scratch.path(),
            "tern",
            "s-kelp",
            &json!({"session": "s-kelp", "cell": "KELP01"}),
        );
        // Carried from osprey, its file in tern's folder.
        left(
            scratch.path(),
            "tern",
            "s-astray",
            &json!({"session": "s-astray", "cell": "ASTRAY"}),
        );
        // Carried here, but running on tern.
        left(
            scratch.path(),
            "osprey",
            "s-elsewhere",
            &json!({"session": "s-elsewhere", "cell": "FARAWY"}),
        );
        let arrivals = Arrivals::default();
        // A Mac's machine leaves its folder by its short name.
        arrivals.carried("s-harbour", from("tern.local"));
        arrivals.carried("s-astray", from("osprey"));
        arrivals.carried("s-elsewhere", from("osprey"));
        let mut sessions = [
            session("s-harbour", "stand1", "skiff"),
            session("s-kelp", "kelp01", "skiff"),
            session("s-astray", "astray", "skiff"),
            session("s-elsewhere", "far001", "tern"),
        ];
        assert!(arrivals.read(scratch.path(), "skiff", &sessions, NOW));
        assert_eq!(
            arrivals.cells(),
            BTreeMap::from([("s-harbour".to_owned(), "HARBOR".to_owned())]),
            "only what the folder its carry named holds, for a session running here"
        );
        left(
            scratch.path(),
            "tern",
            "s-harbour",
            &json!({"session": "s-harbour", "cell": "LATER1"}),
        );
        assert!(
            !arrivals.read(scratch.path(), "skiff", &sessions, NOW),
            "its cell is read once, so a file written since changes nothing"
        );
        fs::remove_dir_all(scratch.path().join(QUEST)).expect("taken away");
        assert!(!arrivals.read(scratch.path(), "skiff", &sessions, NOW));
        assert_eq!(arrivals.cells().len(), 1, "kept once its file is gone");
        sessions[0].state = State::Ended;
        let later = NOW + KEPT - 1;
        assert!(!arrivals.read(scratch.path(), "skiff", &sessions, later));
        assert_eq!(arrivals.cells().len(), 1, "kept for a day after it ended");
        sessions[0].state = State::Idle;
        assert!(!arrivals.read(scratch.path(), "skiff", &sessions, later));
        assert_eq!(
            arrivals.cells().len(),
            1,
            "resumed within the day, it stands as its cell again"
        );
        sessions[0].state = State::Ended;
        assert!(!arrivals.read(scratch.path(), "skiff", &sessions, later + KEPT - 1));
        assert!(arrivals.read(scratch.path(), "skiff", &sessions, later + KEPT));
        assert!(
            arrivals.cells().is_empty(),
            "let go a day after its session last ran here"
        );
    }

    #[test]
    fn a_carry_whose_session_never_runs_here_is_let_go() {
        let scratch = tempfile::tempdir().expect("a scratch folder");
        let arrivals = Arrivals::default();
        arrivals.carried("s-harbour", from("tern"));
        arrivals.read(scratch.path(), "skiff", &[], NOW + WAITED);
        left(scratch.path(), "tern", "s-harbour", &harbour());
        let sessions = [session("s-harbour", "stand1", "skiff")];
        assert!(
            !arrivals.read(scratch.path(), "skiff", &sessions, NOW + WAITED),
            "an hour on, its carry is forgotten"
        );

        let arrivals = Arrivals::default();
        for at in 0..=CARRIES_MOST {
            let mut carried = from("tern");
            carried.at = NOW + i64::try_from(at).expect("a small count");
            arrivals.carried(&format!("s-{at}"), carried);
        }
        let mut latest = from("tern");
        latest.at = NOW + 1_000;
        arrivals.carried("s-harbour", latest);
        assert!(
            arrivals.read(scratch.path(), "skiff", &sessions, NOW),
            "the earliest carry goes first once too many are held"
        );
        let carries = arrivals.carries.lock().expect("held");
        assert_eq!(carries.len(), CARRIES_MOST);
        assert!(!carries.contains_key("s-0") && !carries.contains_key("s-1"));
    }

    #[test]
    fn a_cell_another_live_session_goes_by_or_two_say_stands_as_none() {
        let scratch = tempfile::tempdir().expect("a scratch folder");
        left(scratch.path(), "tern", "s-harbour", &harbour());
        left(
            scratch.path(),
            "tern",
            "s-kelp",
            &json!({"session": "s-kelp", "cell": "REEF01"}),
        );
        left(
            scratch.path(),
            "tern",
            "s-twin",
            &json!({"session": "s-twin", "cell": "REEF01"}),
        );
        left(
            scratch.path(),
            "tern",
            "s-alias",
            &json!({"session": "s-alias", "cell": "OTHER2"}),
        );
        let arrivals = Arrivals::default();
        for carried in ["s-harbour", "s-kelp", "s-twin", "s-alias"] {
            arrivals.carried(carried, from("tern"));
        }
        let mut other = session("s-other", "other1", "skiff");
        Arc::make_mut(&mut other.presence)["addresses"] = json!(["other2"]);
        let mut sessions = [
            session("s-harbour", "stand1", "skiff"),
            session("s-kelp", "kelp01", "skiff"),
            session("s-twin", "twin01", "skiff"),
            session("s-alias", "alias1", "skiff"),
            session("s-real", "harbor", "tern"),
            other,
        ];
        arrivals.read(scratch.path(), "skiff", &sessions, NOW);
        assert!(
            arrivals.cells().is_empty(),
            "a live session's own name or another it goes by, in any case, and a name two \
             say, are taken by none"
        );
        sessions[4].state = State::Ended;
        assert!(arrivals.read(scratch.path(), "skiff", &sessions, NOW));
        assert_eq!(
            arrivals.cells(),
            BTreeMap::from([("s-harbour".to_owned(), "HARBOR".to_owned())]),
            "once the cell's own session has ended, it arrives"
        );
        sessions[1].state = State::Ended;
        sessions[2].state = State::Ended;
        arrivals.read(scratch.path(), "skiff", &sessions, NOW + 1);
        assert_eq!(
            arrivals.cells(),
            BTreeMap::from([("s-harbour".to_owned(), "HARBOR".to_owned())]),
            "two that said one name stand as neither once both have ended"
        );
    }

    // A session elsewhere that only listed a brought cell's name stood
    // that cell down, and then took the name (our round 000062 F5): a
    // presence lists what it likes. Its own address still does.
    #[test]
    fn a_cell_a_session_elsewhere_only_lists_stands_all_the_same() {
        let scratch = tempfile::tempdir().expect("a scratch folder");
        left(scratch.path(), "tern", "s-harbour", &harbour());
        let arrivals = Arrivals::default();
        arrivals.carried("s-harbour", from("tern"));
        let mut lister = session("s-lister", "other1", "tern");
        Arc::make_mut(&mut lister.presence)["addresses"] = json!(["other1", "harbor"]);
        let mut sessions = vec![session("s-harbour", "stand1", "skiff"), lister];
        arrivals.read(scratch.path(), "skiff", &sessions, NOW);
        assert_eq!(
            arrivals.cells(),
            BTreeMap::from([("s-harbour".to_owned(), "HARBOR".to_owned())]),
            "a name a session elsewhere lists is no cell's it goes by here"
        );
        sessions.push(session("s-real", "harbor", "tern"));
        arrivals.read(scratch.path(), "skiff", &sessions, NOW);
        assert!(
            arrivals.cells().is_empty(),
            "a live session elsewhere whose own address it is still takes it"
        );
    }

    // A cell is kept a day after its session last ran here, and each
    // reader picked it by the session's id alone (our round 000062 F1,
    // F13, F18): a session carried on is said by the next machine
    // under that id, and was named the cell brought here, which was
    // said to go by whatever address that machine gave it.
    #[test]
    fn a_session_another_machine_says_under_a_kept_cells_id_is_no_cell_here() {
        let scratch = tempfile::tempdir().expect("a scratch folder");
        left(scratch.path(), "tern", "s-harbour", &harbour());
        let arrivals = Arrivals::default();
        arrivals.carried("s-harbour", from("tern"));
        let here = [session("s-harbour", "stand1", "skiff")];
        arrivals.read(scratch.path(), "skiff", &here, NOW);
        let mut gone = vec![session("s-harbour", "reef01", "kestrel")];
        arrivals.read(scratch.path(), "skiff", &gone, NOW + 1);
        assert_eq!(
            arrivals.own(&gone),
            HashMap::new(),
            "the cell brought goes by no address another machine says"
        );
        arrivals.named(&mut gone);
        assert_eq!(gone[0].address, "reef01", "and names no session of its");
        let mut aliases = HashMap::new();
        arrivals.alias(&gone, &mut aliases);
        assert_eq!(aliases, HashMap::new(), "nor any name in the fold");
    }

    // A cell's file may name it with `-` and `_`, where a holder goes
    // by an address alone (our round 000063 F1): a session named such
    // a cell was no holder to the hubs, while the fold, asked before
    // the naming, had given the names it lists away as a holder's.
    #[test]
    fn a_cell_whose_name_is_no_address_is_never_kept() {
        let scratch = tempfile::tempdir().expect("a scratch folder");
        let said = json!({"session": "s-harbour", "cell": "HAR_BOR"});
        left(scratch.path(), "tern", "s-harbour", &said);
        let arrivals = Arrivals::default();
        arrivals.carried("s-harbour", from("tern"));
        let sessions = [session("s-harbour", "stand1", "skiff")];
        arrivals.read(scratch.path(), "skiff", &sessions, NOW);
        assert!(
            arrivals.cells().is_empty(),
            "a name that is no address is no cell's a session stands as"
        );
    }

    // Each case above reads every cell kept, and the node reads only
    // those that stand (our round 000063 F11): nothing failed where a
    // cell stood down still named its session.
    #[test]
    fn a_cell_stood_down_names_no_session_and_goes_by_no_address() {
        let scratch = tempfile::tempdir().expect("a scratch folder");
        left(scratch.path(), "tern", "s-harbour", &harbour());
        let arrivals = Arrivals::default();
        arrivals.carried("s-harbour", from("tern"));
        let mut sessions = vec![session("s-harbour", "stand1", "skiff")];
        arrivals.read(scratch.path(), "skiff", &sessions, NOW);
        assert_eq!(
            arrivals.own(&sessions),
            HashMap::from([("HARBOR".to_owned(), "stand1".to_owned())]),
            "while it stands, its cell goes by its session's address"
        );
        sessions.push(session("s-real", "harbor", "tern"));
        arrivals.read(scratch.path(), "skiff", &sessions, NOW + 1);
        assert_eq!(
            arrivals.own(&sessions),
            HashMap::new(),
            "stood down, it goes by none"
        );
        arrivals.named(&mut sessions);
        assert_eq!(sessions[0].address, "stand1", "and names no session");
        let mut aliases = HashMap::new();
        arrivals.alias(&sessions, &mut aliases);
        assert_eq!(aliases, HashMap::new(), "nor any name in the fold");
    }

    #[test]
    fn a_cell_kept_past_its_session_gives_way_to_a_live_one_and_a_new_carry() {
        let scratch = tempfile::tempdir().expect("a scratch folder");
        left(scratch.path(), "tern", "s-harbour", &harbour());
        left(
            scratch.path(),
            "tern",
            "s-twin",
            &json!({"session": "s-twin", "cell": "HARBOR"}),
        );
        let arrivals = Arrivals::default();
        arrivals.carried("s-harbour", from("tern"));
        let mut sessions = vec![session("s-harbour", "stand1", "skiff")];
        assert!(arrivals.read(scratch.path(), "skiff", &sessions, NOW));
        left(
            scratch.path(),
            "tern",
            "s-harbour",
            &json!({"session": "s-harbour", "cell": "LATER1"}),
        );
        arrivals.carried("s-harbour", from("tern"));
        assert!(arrivals.read(scratch.path(), "skiff", &sessions, NOW + 1));
        assert_eq!(
            arrivals.cells(),
            BTreeMap::from([("s-harbour".to_owned(), "LATER1".to_owned())]),
            "carried here again while its cell is kept, it arrives with the cell it brings now"
        );
        sessions[0].state = State::Ended;
        left(
            scratch.path(),
            "tern",
            "s-twin",
            &json!({"session": "s-twin", "cell": "LATER1"}),
        );
        arrivals.carried("s-twin", from("tern"));
        sessions.push(session("s-twin", "twin01", "skiff"));
        assert!(arrivals.read(scratch.path(), "skiff", &sessions, NOW + 2));
        assert_eq!(
            arrivals.cells(),
            BTreeMap::from([("s-twin".to_owned(), "LATER1".to_owned())]),
            "a cell kept for an ended session gives way to a live session's"
        );
    }

    #[test]
    fn past_as_many_as_are_kept_the_cell_whose_session_ran_longest_ago_goes() {
        let scratch = tempfile::tempdir().expect("a scratch folder");
        let arrivals = Arrivals::default();
        let mut sessions = Vec::new();
        for at in 0..=KEPT_MOST {
            let id = format!("s-{at}");
            left(
                scratch.path(),
                "tern",
                &id,
                &json!({"session": id, "cell": format!("C{at:05}")}),
            );
            let when = NOW + i64::try_from(at).expect("a small count");
            let mut carried = from("tern");
            carried.at = when;
            arrivals.carried(&id, carried);
            sessions.push(session(&id, &format!("a{at:05}"), "skiff"));
            arrivals.read(scratch.path(), "skiff", &sessions, when);
            // Each ends once it stands, but the first runs on.
            if at > 0 {
                sessions[at].state = State::Ended;
            }
        }
        let cells = arrivals.cells();
        assert_eq!(cells.len(), KEPT_MOST, "at most {KEPT_MOST}");
        assert!(
            cells.contains_key("s-0"),
            "one whose session runs is never let go, however long ago it was read"
        );
        assert!(
            !cells.contains_key("s-1"),
            "the one whose session ran here longest ago goes"
        );
        // Its session back within the hour its carry is waited on: the
        // carry went with the cell, so its file is never read again.
        sessions[1].state = State::Idle;
        let later = NOW + i64::try_from(KEPT_MOST).expect("a small count") + 1;
        arrivals.read(scratch.path(), "skiff", &sessions, later);
        assert!(
            !arrivals.cells().contains_key("s-1"),
            "a cell let go takes its carry with it"
        );
    }

    #[test]
    fn past_as_many_as_are_kept_none_whose_session_runs_is_let_go() {
        let scratch = tempfile::tempdir().expect("a scratch folder");
        let arrivals = Arrivals::default();
        let mut sessions = Vec::new();
        for at in 0..=KEPT_MOST {
            let id = format!("s-{at}");
            left(
                scratch.path(),
                "tern",
                &id,
                &json!({"session": id, "cell": format!("C{at:05}")}),
            );
            // The first stand before the last are carried, so the
            // carries waited on, as many as are kept too, let go only
            // those already standing.
            let mut carried = from("tern");
            carried.at = if at < KEPT_MOST { NOW - 1 } else { NOW };
            arrivals.carried(&id, carried);
            sessions.push(session(&id, &format!("a{at:05}"), "skiff"));
            if at + 1 == KEPT_MOST {
                arrivals.read(scratch.path(), "skiff", &sessions, NOW - 1);
            }
        }
        // Every one runs, so a cell is let go only for want of one
        // whose session has stopped.
        arrivals.read(scratch.path(), "skiff", &sessions, NOW);
        assert_eq!(
            arrivals.cells().len(),
            KEPT_MOST + 1,
            "none whose session runs is let go, past {KEPT_MOST} too"
        );
    }

    #[test]
    fn a_folder_reached_through_a_link_is_never_read() {
        let scratch = tempfile::tempdir().expect("a scratch folder");
        let elsewhere = tempfile::tempdir().expect("another folder");
        left(elsewhere.path(), "tern", "s-harbour", &harbour());
        let handover = scratch.path().join(QUEST).join("handover");
        fs::create_dir_all(&handover).expect("a handover");
        std::os::unix::fs::symlink(
            elsewhere.path().join(QUEST).join("handover").join("tern"),
            handover.join("tern"),
        )
        .expect("linked");
        let arrivals = Arrivals::default();
        arrivals.carried("s-harbour", from("tern"));
        let sessions = [session("s-harbour", "stand1", "skiff")];
        assert!(
            !arrivals.read(scratch.path(), "skiff", &sessions, NOW),
            "a machine's folder that is a link is never read through"
        );

        let linked = tempfile::tempdir().expect("a scratch folder");
        std::os::unix::fs::symlink(elsewhere.path().join(QUEST), linked.path().join(QUEST))
            .expect("linked");
        assert!(
            !arrivals.read(linked.path(), "skiff", &sessions, NOW),
            "nor a quest's folder that is a link"
        );
    }

    #[test]
    fn only_a_session_that_arrived_as_another_cell_is_named_back() {
        let scratch = tempfile::tempdir().expect("a scratch folder");
        left(scratch.path(), "tern", "s-harbour", &harbour());
        let mut gull = harbour();
        gull["session"] = json!("s-gull");
        gull["cell"] = json!("GULL01");
        left(scratch.path(), "tern", "s-gull", &gull);
        let arrivals = Arrivals::default();
        arrivals.carried("s-harbour", from("tern"));
        arrivals.carried("s-gull", from("tern"));
        let sessions = vec![
            session("s-harbour", "stand1", "skiff"),
            // Arrived as the cell its address names.
            session("s-gull", "GULL01", "skiff"),
            // Never carried.
            session("s-kelp", "kelp01", "skiff"),
        ];
        arrivals.read(scratch.path(), "skiff", &sessions, NOW);
        assert!(
            arrivals.cells().contains_key("s-gull"),
            "gull arrived as its cell"
        );
        assert_eq!(
            arrivals.own(&sessions),
            HashMap::from([("HARBOR".to_owned(), "stand1".to_owned())]),
            "neither a session named as its cell nor one that never arrived"
        );
    }

    // HBZALA's ask, 8 December 2026: a session carried here stands
    // as the cell a file in its handover names, which the sessions
    // of the machine it left can write, and nothing in the log said
    // which cell a session came to stand as, or from where.
    #[test]
    fn a_carried_session_that_stands_as_a_cell_is_said_with_its_cell_and_where_from() {
        let scratch = tempfile::tempdir().expect("a scratch folder");
        left(scratch.path(), "tern", "s-harbour", &harbour());
        let arrivals = Arrivals::default();
        arrivals.carried("s-harbour", from("tern"));
        let sessions = vec![session("s-harbour", "stand1", "skiff")];
        arrivals.read(scratch.path(), "skiff", &sessions, NOW);
        let stands = format!(
            "session \"s-harbour\", carried from \"tern\" in {QUEST:?}, stands here as the \
             cell \"HARBOR\", which a file in its handover names"
        );
        let said = crate::lines::said();
        assert!(
            said.contains(&stands),
            "the log says which cell it stands as, and where it came from: {said:?}"
        );
        // Read again, it is said no second time.
        arrivals.read(scratch.path(), "skiff", &sessions, NOW + 60_000);
        let said = crate::lines::said();
        assert_eq!(
            said.iter().filter(|line| **line == stands).count(),
            1,
            "once, as its cell is read: {said:?}"
        );
    }

    // Council 000111, 8 December 2026: the line for a cell that
    // stands as none said another session "here" went by it, of one
    // that may live on any machine, and nothing said the later
    // moment the cell came to stand, or stood no longer.
    #[test]
    fn a_cell_that_stands_as_none_is_said_so_and_said_again_each_time_that_moves() {
        let scratch = tempfile::tempdir().expect("a scratch folder");
        left(scratch.path(), "tern", "s-harbour", &harbour());
        let arrivals = Arrivals::default();
        arrivals.carried("s-harbour", from("tern"));
        let mut sessions = [
            session("s-harbour", "stand1", "skiff"),
            session("s-real", "harbor", "tern"),
        ];
        let told = |words: &str| {
            let said = crate::lines::said();
            said.iter().filter(|line| line.contains(words)).count()
        };
        arrivals.read(scratch.path(), "skiff", &sessions, NOW);
        assert_eq!(
            told(
                "brought the cell \"HARBOR\", which a file in its handover names: another live \
                  session goes by it, or two brought it, so it stands as none for now"
            ),
            1,
            "a live session on another machine goes by it, and the log says so"
        );
        let stands = "session \"s-harbour\", carried here, now stands as the cell \"HARBOR\"";
        let no_longer = "session \"s-harbour\", carried here, no longer stands as the cell";
        sessions[1].state = State::Ended;
        arrivals.read(scratch.path(), "skiff", &sessions, NOW + 60_000);
        arrivals.read(scratch.path(), "skiff", &sessions, NOW + 120_000);
        assert_eq!(told(stands), 1, "once that one ends it stands, said once");
        sessions[1].state = State::Busy;
        arrivals.read(scratch.path(), "skiff", &sessions, NOW + 180_000);
        arrivals.read(scratch.path(), "skiff", &sessions, NOW + 240_000);
        assert_eq!(
            (told(no_longer), told(stands)),
            (1, 1),
            "and once one goes by it again it stands as none, said once"
        );
    }

    // A session's own address is the first name its presence says. One
    // that arrived by a carry and then said a receptor's name first had
    // that name told as the cell it brought, so the receptor's ties
    // read as that cell's (our round on #1925, 000056 F1, F14, F19).
    #[test]
    fn an_arrived_session_whose_address_is_no_address_names_no_cell() {
        let scratch = tempfile::tempdir().expect("a scratch folder");
        left(scratch.path(), "tern", "s-harbour", &harbour());
        let arrivals = Arrivals::default();
        arrivals.carried("s-harbour", from("tern"));
        let mut sessions = vec![session("s-harbour", "stand1", "skiff")];
        arrivals.read(scratch.path(), "skiff", &sessions, NOW);
        sessions[0].address = "slack@skiff".to_owned();

        let kelp = || HashMap::from([("KELP01".to_owned(), "KELP01".to_owned())]);
        let mut aliases = kelp();
        arrivals.alias(&sessions, &mut aliases);
        assert_eq!(
            aliases,
            kelp(),
            "a receptor's name is told as no cell a session brought"
        );
    }

    // A session the node keeps from its cell had the cell's name pinned
    // whatever it went by, where one that stands and goes by no
    // address names no cell (our round 000067, the keepers' rider).
    #[test]
    fn a_session_kept_from_its_cell_whose_address_is_none_pins_no_cell() {
        let scratch = tempfile::tempdir().expect("a scratch folder");
        left(scratch.path(), "tern", "s-harbour", &harbour());
        let arrivals = Arrivals::default();
        arrivals.carried("s-harbour", from("tern"));
        let mut sessions = vec![session("s-harbour", "stand1", "skiff")];
        arrivals.read(scratch.path(), "skiff", &sessions, NOW);
        sessions[0].address = "slack@skiff".to_owned();

        let mut aliases = HashMap::new();
        arrivals.pin(&sessions, &mut aliases);
        assert_eq!(
            aliases,
            HashMap::new(),
            "a receptor's name pins no cell a session brought"
        );
        sessions[0].address = "stand1".to_owned();
        arrivals.pin(&sessions, &mut aliases);
        assert_eq!(
            aliases,
            HashMap::from([("HARBOR".to_owned(), "HARBOR".to_owned())]),
            "a session at an address pins its cell to itself"
        );
    }

    #[test]
    fn an_arrived_session_stands_as_its_cell_and_its_address_names_it() {
        let scratch = tempfile::tempdir().expect("a scratch folder");
        left(scratch.path(), "tern", "s-harbour", &harbour());
        let arrivals = Arrivals::default();
        arrivals.carried("s-harbour", from("tern"));
        let mut sessions = vec![session("s-harbour", "stand1", "skiff")];
        Arc::make_mut(&mut sessions[0].presence)["addresses"] = json!(["STAND2"]);
        arrivals.read(scratch.path(), "skiff", &sessions, NOW);

        let mut aliases = HashMap::from([
            ("STAND1".to_owned(), "STAND1".to_owned()),
            ("STAND2".to_owned(), "STAND1".to_owned()),
            ("KELP01".to_owned(), "KELP01".to_owned()),
        ]);
        arrivals.alias(&sessions, &mut aliases);
        assert_eq!(
            aliases,
            HashMap::from([
                ("STAND1".to_owned(), "HARBOR".to_owned()),
                ("STAND2".to_owned(), "HARBOR".to_owned()),
                ("HARBOR".to_owned(), "HARBOR".to_owned()),
                ("KELP01".to_owned(), "KELP01".to_owned()),
            ]),
            "its address and every alias of it name its cell"
        );
        assert_eq!(
            arrivals.own(&sessions),
            HashMap::from([("HARBOR".to_owned(), "stand1".to_owned())]),
            "and its cell names its own address back"
        );

        arrivals.named(&mut sessions);
        assert_eq!(sessions[0].address, "HARBOR");
        assert_eq!(
            sessions[0].presence["addresses"],
            json!(["STAND2", "stand1"]),
            "its own address kept among its others"
        );
    }

    #[test]
    fn the_ties_a_cell_brought_stand_until_a_day_past_or_heard_later_here() {
        let scratch = tempfile::tempdir().expect("a scratch folder");
        left(scratch.path(), "tern", "s-harbour", &harbour());
        let arrivals = Arrivals::default();
        arrivals.carried("s-harbour", from("tern"));
        let sessions = [session("s-harbour", "stand1", "skiff")];
        arrivals.read(scratch.path(), "skiff", &sessions, NOW);
        let tie = |heard: i64| {
            daemon::Record::from(json!({"key": "tie:HARBOR~KELP01", "kind": "tie",
                                        "heard": heard, "strength": 0.5}))
        };
        // As every reader of ties reads them: faded to now.
        let brought_now = |made: &BTreeMap<String, daemon::Record>| {
            let record = &made["tie:HARBOR~KELP01"];
            let strength = record.value()["strength"].as_f64().expect("a strength");
            super::at_now(strength, record.heard(), NOW)
        };

        let mut made = BTreeMap::new();
        arrivals.ties(&mut made, NOW);
        assert_eq!(
            made.keys().collect::<Vec<_>>(),
            ["tie:HARBOR~KELP01"],
            "its tie, and not its talk heard a day ago"
        );
        assert!(
            (brought_now(&made) - 1.0).abs() < 1e-9,
            "as strong now as a message, since this node holds none stronger: {}",
            brought_now(&made)
        );

        let mut made = BTreeMap::from([("tie:HARBOR~KELP01".to_owned(), tie(NOW))]);
        arrivals.ties(&mut made, NOW);
        assert_eq!(
            made["tie:HARBOR~KELP01"].value()["strength"],
            json!(0.5),
            "this node's, heard later, stands"
        );

        let mut made = BTreeMap::from([("tie:HARBOR~KELP01".to_owned(), tie(NOW - KEPT))]);
        arrivals.ties(&mut made, NOW);
        assert!(
            (brought_now(&made) - 1.0).abs() < 1e-9,
            "the one brought, heard later, stands: {}",
            brought_now(&made)
        );
    }

    /// How much the cell HARBOR was heard lately, as a hub reads its
    /// talk, and the `ties` that talk says, once it arrived with a
    /// talk of `(hour, today)` and seven ties and `messages` were
    /// sent here after it.
    fn harbour_after(talk: (u64, u64), messages: &[Value]) -> Option<(f64, u64)> {
        let scratch = tempfile::tempdir().expect("a scratch folder");
        let mut brought = harbour();
        brought["talk"] = json!({"key": "tie:HARBOR", "kind": "tie", "heard": NOW - 60_000,
                                 "hour": talk.0, "today": talk.1, "ties": 7});
        left(scratch.path(), "tern", "s-harbour", &brought);
        let arrivals = Arrivals::default();
        arrivals.carried("s-harbour", from("tern"));
        let sessions = [session("s-harbour", "stand1", "skiff")];
        arrivals.read(scratch.path(), "skiff", &sessions, NOW);
        let at = jiff::Timestamp::from_millisecond(NOW - 30_000).expect("a time");
        let messages: Vec<crate::record::Message> = (messages.iter())
            .map(|said| {
                let mut said = said.clone();
                said["at"] = json!(at.to_string());
                said["text"] = json!("said");
                serde_json::from_value(said).expect("a message")
            })
            .collect();
        // As the node makes its own records of the day's messages.
        let mut made = super::tie::records(super::tie::talk(&messages, &HashMap::new(), NOW));
        arrivals.ties(&mut made, NOW);
        let record = made.get("tie:HARBOR")?.value();
        let (_, heard) = crate::node::hub::heard(&record)?;
        Some((heard, record["ties"].as_u64()?))
    }

    // A council on the need route (000053, F12): a message sent TO a
    // carried cell moves this node's own record of that cell's talk
    // forward and counts nothing in it, so that empty record was the
    // later one, the talk the cell brought was dropped, and a busy
    // carried cell ranked among a subject's hubs as one never heard.
    #[test]
    fn the_talk_a_cell_brought_outlasts_a_message_sent_to_it_here() {
        let to_it = [json!({"id": "m1", "from": "KELP01", "groups": ["peer.harbor"]})];
        let by_it = [json!({"id": "m2", "from": "HARBOR", "groups": ["peer.kelp01"]})];
        assert_eq!(
            (
                harbour_after((5, 50), &to_it),
                harbour_after((5, 50), &by_it)
            ),
            (Some((5.0 + 50.0 / 24.0, 7)), Some((1.0 + 1.0 / 24.0, 1))),
            "what it brought stands past a message to it; its own talk here, one message \
             of it, is the later word and stands in its place"
        );
        // A talk brought that counts nothing has nothing to set
        // against the record made here, which is the later one.
        assert_eq!(
            harbour_after((0, 0), &to_it),
            Some((0.0, 1)),
            "a cell that brought no talk of its own is read by the record this node made \
             at the message to it"
        );
    }

    /// An hour, as a tie counts its last.
    const HOUR: i64 = 60 * 60 * 1000;

    /// The cells kept once HARBOR arrived, read at [`NOW`], its talk
    /// and its tie each heard a minute before and saying `talk` and
    /// `tie` as their `hour` and `today`; a null says none.
    fn harbour_counting(talk: (Value, Value), tie: (Value, Value)) -> Arrivals {
        let scratch = tempfile::tempdir().expect("a scratch folder");
        let mut brought = harbour();
        brought["talk"] = json!({"key": "tie:HARBOR", "kind": "tie", "heard": NOW - 60_000,
                                 "ties": 7});
        brought["talk"]["hour"] = talk.0;
        brought["talk"]["today"] = talk.1;
        brought["ties"][0]["hour"] = tie.0;
        brought["ties"][0]["today"] = tie.1;
        left(scratch.path(), "tern", "s-harbour", &brought);
        let arrivals = Arrivals::default();
        arrivals.carried("s-harbour", from("tern"));
        let sessions = [session("s-harbour", "stand1", "skiff")];
        arrivals.read(scratch.path(), "skiff", &sessions, NOW);
        arrivals
    }

    /// The ties made at `at` of what `arrivals` keeps and nothing
    /// else.
    fn made_at(arrivals: &Arrivals, at: i64) -> BTreeMap<String, daemon::Record> {
        let mut made = BTreeMap::new();
        arrivals.ties(&mut made, at);
        made
    }

    /// The `hour` HARBOR's talk and its tie say in the ties made at
    /// `at`.
    fn hours_at(arrivals: &Arrivals, at: i64) -> (Value, Value) {
        let made = made_at(arrivals, at);
        let hour = |key: &str| made[key].value()["hour"].clone();
        (hour("tie:HARBOR"), hour("tie:HARBOR~KELP01"))
    }

    // Our council on the talk a cell brings (000002) and on this
    // change (000016): what a cell brought said its hour's counts as
    // its file had them for the day it was kept. So a cell busy as
    // it left was heard as busy a day on, late among a subject's
    // fits, though no message that hour counted was under an hour
    // old by then. One kept cell is asked as time passes, so a
    // count drained once, as it is read, would not pass.
    #[test]
    fn the_hour_a_cell_brought_is_none_an_hour_past_when_it_was_heard() {
        let arrivals = harbour_counting((json!(5), json!(50)), (json!([5, 1]), json!([50, 4])));
        let heard = NOW - 60_000;
        let brought = (json!(5), json!([5, 1]));
        assert_eq!(
            hours_at(&arrivals, heard + HOUR - 1),
            brought,
            "within the hour of when it was heard, its hour stands as brought"
        );
        assert_eq!(
            hours_at(&arrivals, heard + HOUR),
            (json!(0), json!([0, 0])),
            "an hour on, no message its hour counted is within the hour"
        );
        assert_eq!(
            hours_at(&arrivals, heard + HOUR - 1),
            brought,
            "what is kept is as brought: each making says it for its own time"
        );
        let made = made_at(&arrivals, heard + HOUR);
        assert_eq!(
            crate::node::hub::heard(&made["tie:HARBOR"].value()),
            Some(("HARBOR".to_owned(), 50.0 / 24.0)),
            "so a hub hears it by its day alone, the hour still a number"
        );
    }

    // The security register's row on that talk: a cell's file, its
    // session's to write, could say more in its hour than in its
    // day, and was heard by its hour. Each count is held to its own
    // day's, one whose day can't be read to none, and a record that
    // says no hour is given none.
    #[test]
    fn the_hour_a_cell_brought_is_never_past_its_day() {
        let forged = harbour_counting((json!(5), json!(3)), (json!([5, 6]), json!([3, 4])));
        assert_eq!(
            hours_at(&forged, NOW),
            (json!(3), json!([3, 4])),
            "an hour is of its day, so each counts no more than its own day does"
        );
        let unsaid = harbour_counting((json!(5), Value::Null), (json!([5, 1]), json!([-1, 4])));
        assert_eq!(
            hours_at(&unsaid, NOW),
            (json!(0), json!([0, 0])),
            "a day that says nothing a count could be counts none"
        );
        let silent = harbour_counting((Value::Null, json!(3)), (Value::Null, Value::Null));
        let made = made_at(&silent, NOW);
        for key in ["tie:HARBOR", "tie:HARBOR~KELP01"] {
            assert_eq!(
                made[key].value().get("hour"),
                None,
                "{key} said no hour and is given none"
            );
        }
    }

    #[test]
    fn no_tie_a_cell_brought_is_stronger_than_the_middle_held_here() {
        let scratch = tempfile::tempdir().expect("a scratch folder");
        let tie = |other: &str, strength: f64| {
            json!({"key": format!("tie:HARBOR~{other}"), "kind": "tie",
                   "heard": NOW - 60_000, "strength": strength})
        };
        let mut boasting = harbour();
        boasting["ties"] = json!([tie("KELP01", 1e9), tie("REEF01", 5e8), tie("TIDE01", -4.0)]);
        left(scratch.path(), "tern", "s-harbour", &boasting);
        let arrivals = Arrivals::default();
        arrivals.carried("s-harbour", from("tern"));
        let sessions = [session("s-harbour", "stand1", "skiff")];
        arrivals.read(scratch.path(), "skiff", &sessions, NOW);

        // Its middle tie is 1.0, and OSPREY holds the most, three.
        let mut made = held_ties(&[
            ("OSPREY~TERN01", 8.0),
            ("KELP01~OSPREY", 2.0),
            ("KELP01~TERN01", 1.0),
            ("OSPREY~REEF01", 0.5),
        ]);
        arrivals.ties(&mut made, NOW);
        let at_now = |key: &str| strength_now(&made, key);
        assert!(
            (at_now("tie:HARBOR~KELP01") - 1.0).abs() < 1e-9,
            "its strongest is as strong now as the middle tie here: {}",
            at_now("tie:HARBOR~KELP01")
        );
        assert!(
            (at_now("tie:HARBOR~REEF01") - 1.0).abs() < 1e-9,
            "and so is each past it, not only the strongest: {}",
            at_now("tie:HARBOR~REEF01")
        );
        assert_eq!(
            made["tie:HARBOR~TIDE01"].value().get("strength"),
            None,
            "one saying a strength no tie could have says none"
        );
    }

    /// What `made` holds as ties heard [`NOW`], one for each of `pairs`
    /// at its strength.
    fn held_ties(pairs: &[(&str, f64)]) -> BTreeMap<String, daemon::Record> {
        pairs
            .iter()
            .map(|(pair, strength)| {
                let key = format!("tie:{pair}");
                let tie = json!({"key": key, "kind": "tie", "heard": NOW,
                                 "strength": strength});
                (key, daemon::Record::from(tie))
            })
            .collect()
    }

    /// The strength the tie `key` in `made` has at [`NOW`], faded as
    /// every reader of ties fades it.
    fn strength_now(made: &BTreeMap<String, daemon::Record>, key: &str) -> f64 {
        let record = &made[key];
        record.value()["strength"].as_f64().unwrap_or_default()
            * super::tie::faded(NOW - record.heard())
    }

    #[test]
    fn a_forged_handover_of_equal_ties_brings_none_above_the_middle() {
        let scratch = tempfile::tempdir().expect("a scratch folder");
        // As many ties as a cell may bring, each as strong as a strength
        // can be and heard just before the carry started.
        let named =
            std::iter::once("KELP01".to_owned()).chain((1..128).map(|at| format!("Z{at:05}")));
        let ties: Vec<Value> = named
            .map(|other| {
                json!({"key": format!("tie:HARBOR~{other}"), "kind": "tie",
                       "heard": NOW - 1, "strength": f64::MAX})
            })
            .collect();
        let mut forged = harbour();
        forged["ties"] = Value::from(ties);
        left(scratch.path(), "tern", "s-harbour", &forged);
        let arrivals = Arrivals::default();
        arrivals.carried("s-harbour", from("tern"));
        let sessions = [session("s-harbour", "stand1", "skiff")];
        arrivals.read(scratch.path(), "skiff", &sessions, NOW);

        // KELP01's ties run 4.0, 2.0 and 1.0, the middle held here is
        // 2.0, and KELP01 holds the most, three.
        let mut made = held_ties(&[
            ("A00001~KELP01", 4.0),
            ("B00001~KELP01", 2.0),
            ("C00001~KELP01", 1.0),
            ("OSPREY~TERN01", 3.0),
        ]);
        arrivals.ties(&mut made, NOW);
        let brought: Vec<&String> = made.keys().filter(|key| key.contains("HARBOR")).collect();
        assert_eq!(
            brought.len(),
            3,
            "no more than the most any cell here holds: {brought:?}"
        );
        assert!(
            brought
                .iter()
                .all(|key| strength_now(&made, key) <= 2.0 + 1e-9),
            "none stronger than the middle tie here"
        );
        assert!(
            brought.iter().all(|key| made[*key].value()["strength"]
                .as_f64()
                .is_some_and(f64::is_finite)),
            "each saying a strength: {brought:?}"
        );
        let first = made
            .keys()
            .filter(|key| key.contains("KELP01"))
            .max_by(|one, other| strength_now(&made, one).total_cmp(&strength_now(&made, other)));
        assert_eq!(
            first.map(String::as_str),
            Some("tie:A00001~KELP01"),
            "so KELP01's strongest tie is still its own"
        );
        assert!(
            made.contains_key("tie:HARBOR~KELP01"),
            "though the tie to it came"
        );
    }

    #[test]
    fn no_tie_a_cell_brought_is_stronger_now_than_one_held_here_since_faded() {
        let scratch = tempfile::tempdir().expect("a scratch folder");
        let mut fresh = harbour();
        fresh["ties"] = json!([{"key": "tie:HARBOR~KELP01", "kind": "tie",
                                "heard": NOW, "strength": 8.0}]);
        left(scratch.path(), "tern", "s-harbour", &fresh);
        let arrivals = Arrivals::default();
        arrivals.carried("s-harbour", from("tern"));
        let sessions = [session("s-harbour", "stand1", "skiff")];
        arrivals.read(scratch.path(), "skiff", &sessions, NOW);

        // As strong as heard, but heard two half-lives ago, so a quarter
        // as strong now.
        let held = json!({"key": "tie:OSPREY~TERN01", "kind": "tie",
                          "heard": NOW - 2 * super::tie::HALF_LIFE, "strength": 8.0});
        let mut made =
            BTreeMap::from([("tie:OSPREY~TERN01".to_owned(), daemon::Record::from(held))]);
        arrivals.ties(&mut made, NOW);
        assert_eq!(
            made["tie:HARBOR~KELP01"].value()["strength"],
            json!(2.0),
            "weighed as it stands now, as the strongest here does"
        );

        // Weighed again two half-lives on, with nothing held stronger
        // than a message: bounded once, it says the same and so fades,
        // as a quarter of what it was.
        let later = NOW + 2 * super::tie::HALF_LIFE;
        let mut made = BTreeMap::new();
        arrivals.ties(&mut made, later);
        let record = &made["tie:HARBOR~KELP01"];
        assert_eq!(
            record.value()["strength"],
            json!(2.0),
            "bounded when first weighed, never again"
        );
        let faded = 2.0 * super::tie::faded(later - record.heard());
        assert!(
            (faded - 0.5).abs() < 1e-9,
            "so it fades as any tie held here: {faded}"
        );
    }

    #[test]
    fn a_cell_whose_name_was_taken_a_while_brings_no_tie_then_and_keeps_its_bound() {
        let scratch = tempfile::tempdir().expect("a scratch folder");
        let mut fresh = harbour();
        fresh["ties"] = json!([{"key": "tie:HARBOR~KELP01", "kind": "tie",
                                "heard": NOW, "strength": 8.0}]);
        left(scratch.path(), "tern", "s-harbour", &fresh);
        let arrivals = Arrivals::default();
        arrivals.carried("s-harbour", from("tern"));
        let mut sessions = vec![session("s-harbour", "stand1", "skiff")];
        arrivals.read(scratch.path(), "skiff", &sessions, NOW);
        let held = |strength: f64| {
            let tie = json!({"key": "tie:OSPREY~TERN01", "kind": "tie", "heard": NOW,
                             "strength": strength});
            BTreeMap::from([("tie:OSPREY~TERN01".to_owned(), daemon::Record::from(tie))])
        };
        let mut made = held(2.0);
        arrivals.ties(&mut made, NOW);
        assert_eq!(
            made["tie:HARBOR~KELP01"].value()["strength"],
            json!(2.0),
            "bounded by the strongest held here when first weighed"
        );

        sessions.push(session("s-real", "harbor", "tern"));
        arrivals.read(scratch.path(), "skiff", &sessions, NOW);
        assert!(arrivals.cells().is_empty(), "its name is taken");
        let mut made = held(2.0);
        arrivals.ties(&mut made, NOW);
        assert!(
            !made.contains_key("tie:HARBOR~KELP01"),
            "while its name is another's, it brings none of its ties"
        );

        sessions[1].state = State::Ended;
        assert!(arrivals.read(scratch.path(), "skiff", &sessions, NOW));
        assert_eq!(arrivals.cells().len(), 1, "it stands again");
        let mut made = held(8.0);
        arrivals.ties(&mut made, NOW);
        assert_eq!(
            made["tie:HARBOR~KELP01"].value()["strength"],
            json!(2.0),
            "free again, it keeps the bound it had, never read and bounded anew"
        );
    }

    #[test]
    fn a_tie_said_heard_later_than_its_arrival_is_heard_then_and_ages_from_it() {
        let scratch = tempfile::tempdir().expect("a scratch folder");
        left(scratch.path(), "tern", "s-harbour", &harbour());
        let arrivals = Arrivals::default();
        arrivals.carried("s-harbour", from("tern"));
        let sessions = [session("s-harbour", "stand1", "skiff")];
        let arrived = NOW - 120_000;
        arrivals.read(scratch.path(), "skiff", &sessions, arrived);

        let mut made = BTreeMap::new();
        arrivals.ties(&mut made, NOW);
        assert_eq!(
            made["tie:HARBOR~KELP01"].heard(),
            arrived,
            "one said heard after it arrived counts as heard as it arrived"
        );
        let mut made = BTreeMap::from([(
            "tie:HARBOR~KELP01".to_owned(),
            daemon::Record::from(json!({"key": "tie:HARBOR~KELP01", "kind": "tie",
                                        "heard": NOW, "strength": 0.5})),
        )]);
        arrivals.ties(&mut made, NOW);
        assert_eq!(
            made["tie:HARBOR~KELP01"].value()["strength"],
            json!(0.5),
            "so this node's, heard since, stands"
        );
        let mut made = BTreeMap::new();
        arrivals.ties(&mut made, arrived + KEPT);
        assert!(made.is_empty(), "and it ages out a day after it arrived");
    }

    #[test]
    fn a_session_quest_or_folder_naming_a_path_is_never_read_for() {
        let scratch = tempfile::tempdir().expect("a scratch folder");
        left(scratch.path(), "tern", "s-harbour", &harbour());
        left(
            scratch.path(),
            "tern",
            "s-wander",
            &json!({"session": "../tern/s-wander", "cell": "WANDER"}),
        );
        fs::create_dir_all(scratch.path().join(QUEST).join("handover").join("osprey"))
            .expect("osprey's folder");
        let arrivals = Arrivals::default();
        arrivals.carried("../tern/s-wander", from("osprey"));
        arrivals.carried("s-harbour", from("osprey/../tern"));
        let mut pathed = from("tern");
        pathed.quest = format!("{QUEST}/handover/..");
        arrivals.carried("s-pathed", pathed);
        left(
            scratch.path(),
            "tern",
            "s-pathed",
            &json!({"session": "s-pathed", "cell": "PATHED"}),
        );
        let sessions = [
            session("../tern/s-wander", "stand1", "skiff"),
            session("s-harbour", "stand2", "skiff"),
            session("s-pathed", "stand3", "skiff"),
        ];
        assert!(!arrivals.read(scratch.path(), "skiff", &sessions, NOW));
    }
}
