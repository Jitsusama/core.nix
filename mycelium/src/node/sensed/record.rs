//! One sense's record: how the sense stands, taken or refused, and
//! what its cell was last told of each unit beneath it. A record is
//! told of a change only where its sense takes it, cut to the fields
//! the sense is shown, and is read as its cell reads it or, by a
//! reader only named, as any cell may.

use std::collections::{BTreeMap, BTreeSet};

use serde_json::{Value, json};

use super::source::{shown, told_of};
use super::whole::Beneath;
use super::{Kept, MOST_TOLD, fenced};
use crate::declared::Kind;
use crate::node::asker::Proof;
use crate::sense::changes::Fields;
use crate::sense::{Event, Refused, Sense, Unit};

/// How a sense stands: taken, as the sense it is, or refused, and why,
/// as its cell reads it and as a reader only named does.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum Stands {
    Taken(Sense),
    Refused(Refused),
}

/// What a cell was told of one unit, last.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Told {
    /// The count it was told at.
    seq: u64,
    /// When, to the second.
    at: String,
    /// The fields that moved, none where it is how the unit stood as
    /// the sense was taken.
    changed: BTreeSet<String>,
    /// What the unit holds, as much as this sense is shown.
    fields: Fields,
}

/// One sense's record: what its cell is told.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Record {
    /// The cell's address, as its presence says it.
    pub(super) cell: String,
    /// The sense as its cell said it, or nothing where it couldn't be
    /// read as one.
    said: String,
    pub(super) stands: Stands,
    /// Whether the very change it is of is over.
    ended: bool,
    /// The count it last moved at.
    pub(super) seq: u64,
    /// The count it last moved at by a saying that may wake its cell
    /// ([`Self::take`]), nought where none has since it was taken.
    roused: u64,
    told: BTreeMap<Unit, Told>,
    /// Each unit beneath its sense it was told nothing of as it was
    /// taken, since the unit lay unsensed then, and each a line of
    /// which was kept from its cell, held stricter than the line was
    /// asked for ([`super::fenced`]): of each it is told how it
    /// stands as a line its cell may be told next says it
    /// ([`Self::stood`]), and of no other, so a record that stands
    /// again is told nothing it wasn't told before.
    awaits: BTreeSet<Unit>,
    /// How far its cell's own session has read it since it last
    /// moved.
    read: Read,
}

/// How far a cell's own session has read a record since it last
/// moved. A reader asks for what moved after the highest count it
/// was shown, so an ask by a count at or past a record's own is its
/// word that it has what it was shown there.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Read {
    /// No read showed it.
    No,
    /// A read showed it, and no ask has come since by a count at or
    /// past its own: the answer may never have reached its reader.
    Shown,
    /// An ask came by a count at or past the one it was shown at.
    Had,
}

/// What an answer to an ask for what moved after the count `after`
/// shows of `records`, each under its session and the id its want
/// goes by, and whether what rests of them moved. Each its asker
/// `may` be shown takes the ask in ([`Record::asked`]). The answer
/// passes over one it may not, and the count the answer gives, the
/// highest it shows, is then no word of that record: where the ask
/// is from beneath it and the count is at or past it, one shown
/// before is unread again, as one set aside is
/// ([`Record::asked_aside`]). An answer that shows none at or past a
/// record gives no count that could be spent on it, and leaves it.
/// The count its asker holds already is the one the ask came `by`,
/// which is past `after` where that was past the node's own count
/// and so read as nought: it is at or past every record then.
pub(super) fn answered<'a>(
    records: impl Iterator<Item = (&'a (String, String), &'a mut Record)>,
    (after, by): (u64, u64),
    proof: Proof,
    may: impl Fn(&Record) -> bool,
) -> (Vec<Value>, bool) {
    let (mut answer, mut passed) = (Vec::new(), Vec::new());
    let (mut given, mut moved) = (by, false);
    for ((_, want), record) in records {
        if !may(record) {
            passed.push(record);
            continue;
        }
        let shows = record.seq > after;
        moved |= record.asked(after, shows);
        if shows {
            given = given.max(record.seq);
            answer.push(record.shown(want, proof));
        }
    }
    for record in passed {
        if record.seq > after && record.seq <= given {
            record.asked_aside(after);
        }
    }
    (answer, moved)
}

impl Record {
    /// A sense newly taken at `seq`, told how each of `units` beneath
    /// it stands `at` that time; but nothing of one that lay unsensed
    /// ([`super::unsensed`]), whose source may have moved since it
    /// was read, nor of one told only to cells held looser than its
    /// cell's `fence` ([`super::fenced`]): that one it awaits, and is
    /// told of once a line its cell may be told says it again
    /// ([`Self::stood`]). Of one that holds a name, as `named` says,
    /// it is told only where it is the sense's very unit.
    pub(super) fn taken(
        cell: &str,
        sense: &Sense,
        (units, fence): (&BTreeMap<Unit, Kept>, Kind),
        seq: u64,
        at: &str,
        named: &dyn Fn(&Unit) -> bool,
    ) -> Self {
        let mut record = Self {
            cell: cell.to_owned(),
            said: sense.said().to_owned(),
            stands: Stands::Taken(sense.clone()),
            ended: false,
            seq,
            roused: 0,
            told: BTreeMap::new(),
            awaits: BTreeSet::new(),
            read: Read::No,
        };
        for (unit, kept) in units {
            if !sense.unit().holds(unit) || (unit != sense.unit() && named(unit)) {
                continue;
            }
            if kept.unsensed || !fenced::tells(fence, kept.told_to) {
                record.awaits.insert(unit.clone());
                continue;
            }
            if record.told.len() >= MOST_TOLD {
                continue;
            }
            if let Some(fields) = standing(sense, unit, &kept.fields) {
                let told = Told {
                    seq,
                    at: at.to_owned(),
                    changed: BTreeSet::new(),
                    fields,
                };
                record.told.insert(unit.clone(), told);
            }
            record.ended |= kept.ended && unit == sense.unit();
        }
        record
    }

    /// Tells this record how `unit` stands `at` that time, holding
    /// `fields` and ended or not as `ends` says, as a sense newly
    /// taken is told ([`Self::taken`]): where it awaits the unit,
    /// which it then does no longer, and its terms take what the
    /// unit holds. A receptor has then said again a unit that lay
    /// unsensed as the sense was taken ([`super::unsensed`]), or a
    /// line its cell may be told has said one kept from it
    /// ([`Self::kept_from`]). Whether the record moved, which it then
    /// did at `seq`, and by a saying that may wake its cell where it
    /// `rouses`.
    pub(super) fn stood(
        &mut self,
        unit: &Unit,
        (fields, ends): (&Fields, bool),
        at: &str,
        seq: u64,
        rouses: bool,
    ) -> bool {
        let Stands::Taken(sense) = &self.stands else {
            return false;
        };
        if !self.awaits.remove(unit) {
            return false;
        }
        let (stands, own) = (standing(sense, unit, fields), sense.unit() == unit);
        let mut moved = false;
        if let Some(fields) = stands {
            let told = Told {
                seq,
                at: at.to_owned(),
                changed: BTreeSet::new(),
                fields,
            };
            self.tell(unit, told);
            moved = true;
        }
        self.settled(moved, (own, ends), seq, rouses)
    }

    /// Has this record await `unit`, where its sense is of it or of
    /// one above it: a line of it is kept from its cell, which is
    /// held stricter than the line was asked for ([`super::fenced`]),
    /// so it is told how the unit stands once a line its cell may
    /// be told says it ([`Self::stood`]).
    pub(super) fn kept_from(&mut self, unit: &Unit) {
        if self.senses(unit) {
            self.awaits.insert(unit.clone());
        }
    }

    /// Ends the record as `ends` says where what it was told of is
    /// its sense's `own` unit, and counts it moved at `seq`, by a
    /// saying that may wake its cell where it `rouses`, where that or
    /// what it was told `moved` it; whether it moved.
    fn settled(&mut self, moved: bool, (own, ends): (bool, bool), seq: u64, rouses: bool) -> bool {
        let ended = own && self.ended != ends;
        if ended {
            self.ended = ends;
        }
        if moved || ended {
            self.moved_at(seq, rouses);
        }
        moved || ended
    }

    /// Holds `told` as what its cell was last told of `unit`, the
    /// unit told longest ago going where that is more than a record
    /// tells of. Told of it, the record awaits it no longer.
    fn tell(&mut self, unit: &Unit, told: Told) {
        self.awaits.remove(unit);
        self.told.insert(unit.clone(), told);
        if self.told.len() > MOST_TOLD {
            let oldest = self.told.iter().min_by_key(|(_, told)| told.seq);
            if let Some(oldest) = oldest.map(|(unit, _)| unit.clone()) {
                self.told.remove(&oldest);
            }
        }
    }

    /// Marks this record as moved at `seq`, unread by its cell, and
    /// by a saying that may wake its cell where it `rouses`.
    fn moved_at(&mut self, seq: u64, rouses: bool) {
        self.seq = seq;
        self.read = Read::No;
        if rouses {
            self.roused = seq;
        }
    }

    /// A sense `refused` at `seq`.
    pub(super) fn refused(cell: &str, refused: &Refused, seq: u64) -> Self {
        Self {
            cell: cell.to_owned(),
            said: String::new(),
            stands: Stands::Refused(refused.clone()),
            ended: false,
            seq,
            roused: 0,
            told: BTreeMap::new(),
            awaits: BTreeSet::new(),
            read: Read::No,
        }
    }

    /// Takes in an ask of its cell's own session for what moved
    /// after the count `after`, which shows it this record where
    /// `shows`: one shown is marked so, and one shown before is read
    /// once the ask is by a count at or past its own. Whether what
    /// rests of it moved.
    pub(super) fn asked(&mut self, after: u64, shows: bool) -> bool {
        let had = self.read == Read::Shown && self.seq <= after;
        if had {
            self.read = Read::Had;
        } else if shows && self.read == Read::No {
            self.read = Read::Shown;
        }
        had
    }

    /// Takes in such an ask while this record is set aside, where no
    /// answer shows it: one shown before is read where the ask is by
    /// a count at or past its own, and unread where it is not, its
    /// reader then holding no count that says the answer reached it.
    pub(super) fn asked_aside(&mut self, after: u64) {
        if self.read == Read::Shown {
            self.read = if self.seq <= after {
                Read::Had
            } else {
                Read::No
            };
        }
    }

    /// This record, newly taken, told against `before`, if any, the
    /// record its sense held as a look set it aside: each unit
    /// `before` was told of is marked with the fields it is shown
    /// that differ from what it was told then, so a move made while
    /// the sense waited is told as one ([`super::aside`]). Where its
    /// cell hadn't read `before`, the fields `before` marked are
    /// marked too, so a move it was told and never read isn't lost.
    /// A unit it wasn't told of is told as it stands, as to any sense
    /// newly taken.
    pub(super) fn marked_since(mut self, before: Option<&Self>) -> Self {
        let Some(before) = before else {
            return self;
        };
        let unread = !before.was_read();
        for (unit, told) in &mut self.told {
            let Some(was) = before.told.get(unit) else {
                continue;
            };
            let differs = |name: &&String| {
                told.fields.get(*name) != was.fields.get(*name)
                    || (unread && was.changed.contains(*name))
            };
            told.changed = told.fields.keys().filter(differs).cloned().collect();
        }
        self
    }

    /// The count the node had reached as `rested`, a record of the
    /// cell at `cell` and its `sense`, rested, where it counts as a
    /// node up to `count` would; none where it is another's.
    pub(super) fn reached_as_rested(
        cell: &str,
        sense: &Sense,
        rested: &Value,
        count: u64,
    ) -> Option<u64> {
        counted(rested, cell, &[sense.said()], count).map(|(_, reached)| reached)
    }

    /// This record, newly taken where one rested to the count
    /// `reached`, if any, and was believed in nothing: each unit it
    /// tells of that moved past that count is marked with every field
    /// it is shown, since what rested names the fields it was told and not
    /// what they held. A cell that waits for a word is so told a
    /// move made while its record waited its turn as one, which errs
    /// toward telling a field that never moved.
    pub(super) fn marked_past(
        mut self,
        units: &BTreeMap<Unit, Kept>,
        reached: Option<u64>,
    ) -> Self {
        let Some(reached) = reached else {
            return self;
        };
        for (unit, told) in &mut self.told {
            if units.get(unit).is_some_and(|kept| kept.moved > reached) {
                told.changed = told.fields.keys().cloned().collect();
            }
        }
        self
    }

    /// Whether its cell's own session read it since it last moved:
    /// was shown it, and asked on by a count at or past its own.
    pub(super) fn was_read(&self) -> bool {
        self.read == Read::Had
    }

    /// This record as it stands again, `next` being the node's next
    /// count: as it stood where its cell read it, and at `next`,
    /// told as it was, where it did not. A reader goes on from the
    /// highest count it was shown, which may be past the count a
    /// record it has not read last moved at, so at that count it
    /// would never be read.
    pub(super) fn standing_again(mut self, next: u64) -> Self {
        if self.read != Read::Had {
            (self.seq, self.read) = (next, Read::No);
        }
        self
    }

    /// Each unit this sense taken was told of after the count `after`;
    /// none where it is a refusal.
    pub(super) fn told_after(&self, after: u64) -> Option<Vec<String>> {
        let Stands::Taken(_) = &self.stands else {
            return None;
        };
        let told = self.told.iter().filter(|(_, told)| told.seq > after);
        Some(told.map(|(unit, _)| unit.to_string()).collect())
    }

    /// Whether it moved after the count `after` by a saying that may
    /// wake its cell.
    pub(super) fn roused_after(&self, after: u64) -> bool {
        self.roused > after
    }

    /// The count it last moved at, where that move was by a saying
    /// that may wake its cell and no read has shown it since; none
    /// where its last move was by no such saying or a read showed it.
    pub(super) fn roused_unshown(&self) -> Option<u64> {
        let unshown = self.roused > 0 && self.roused == self.seq && self.read == Read::No;
        unshown.then_some(self.roused)
    }

    /// Marks this record as moved by a saying that may wake its cell
    /// where such a saying finds `unit` as a lane alone left it: where
    /// it senses `unit` and moved since it last was so marked, the
    /// unit among what it moved by. Whether it was marked.
    pub(super) fn rouse_for(&mut self, unit: &Unit) -> bool {
        let rouses = self.seq > self.roused && self.senses(unit);
        if rouses {
            self.roused = self.seq;
        }
        rouses
    }

    /// Whether this is a sense taken of `unit`, or of one above it.
    pub(super) fn senses(&self, unit: &Unit) -> bool {
        matches!(&self.stands, Stands::Taken(sense) if sense.unit().holds(unit))
    }

    /// Whether this is a sense taken of a unit `within` takes.
    pub(super) fn senses_by(&self, within: &dyn Fn(&Unit) -> bool) -> bool {
        matches!(&self.stands, Stands::Taken(sense) if within(sense.unit()))
    }

    /// Whether this is a sense taken of `unit` itself, which alone is
    /// told a unit that holds a name.
    pub(super) fn names(&self, unit: &Unit) -> bool {
        matches!(&self.stands, Stands::Taken(sense) if sense.unit() == unit)
    }

    /// Tells this record of `event`, a change that moved, and whether
    /// it `ends`, where its sense takes it; whether the record moved,
    /// which it then did at `seq`, and by a saying that may wake its
    /// cell where it `rouses`.
    pub(super) fn take(
        &mut self,
        event: &Event,
        ends: bool,
        at: &str,
        seq: u64,
        rouses: bool,
    ) -> bool {
        let (Stands::Taken(sense), Some(unit)) = (&self.stands, &event.unit) else {
            return false;
        };
        if !sense.unit().holds(unit) {
            return false;
        }
        let own = sense.unit() == unit;
        let mut moved = false;
        // What a cell is told changed is cut to the fields it is shown,
        // so a change of names it isn't shown is no word to it.
        let fields = told_of(unit, &event.fields, sense);
        let changed: BTreeSet<String> = event
            .changed
            .iter()
            .filter(|field| fields.contains_key(*field))
            .cloned()
            .collect();
        if !changed.is_empty() && sense.takes(event) {
            let told = Told {
                seq,
                at: at.to_owned(),
                changed,
                fields,
            };
            self.tell(unit, told);
            moved = true;
        }
        self.settled(moved, (own, ends), seq, rouses)
    }

    /// The record as its cell reads it, the sense going by `want`; or,
    /// where `proof` is only a name or a hold, as any reader may: a
    /// refusal then says no row of the table its cell alone may read. A refusal
    /// of a sound sense whose unit is shut to its cell says `shut`:
    /// it passes once the unit is open, so its cell keeps it said.
    pub(super) fn shown(&self, want: &str, proof: Proof) -> Value {
        let (state, why) = match (&self.stands, self.ended) {
            (Stands::Refused(refused), _) => {
                let named = refused.named.as_ref().filter(|_| proof != Proof::Alone);
                ("refused", Some(named.unwrap_or(&refused.why)))
            }
            (Stands::Taken(_), true) => ("ended", None),
            (Stands::Taken(_), false) => ("taken", None),
        };
        let told: Vec<Value> = self
            .told
            .iter()
            .map(|(unit, told)| {
                json!({
                    "unit": unit.to_string(),
                    "seq": told.seq,
                    "at": told.at,
                    "changed": told.changed,
                    "fields": shown(unit, &told.fields),
                })
            })
            .collect();
        let mut shown = json!({
            "cell": self.cell,
            "want": want,
            "said": self.said,
            "state": state,
            "why": why,
            "seq": self.seq,
            "told": told,
        });
        if matches!(&self.stands, Stands::Refused(refused) if refused.shut) {
            shown["shut"] = json!(true);
        }
        shown
    }

    /// What rests of this record, the sense of `session` going by
    /// `want`, in a node that has counted to `reached`: that count,
    /// the count the record moved at, and of each unit it told the
    /// unit, the count, when and the names of the fields that moved,
    /// and whether its cell read it since it last moved (`read`),
    /// all in plain beside the session and the want, with each unit
    /// it awaits where it awaits any (`awaits`). Its cell's
    /// address and its sense's words rest only within a digest of
    /// whose it is ([`ours`]), which hides neither from one who can
    /// guess them; what a unit holds rests once, with the unit.
    pub(super) fn resting(&self, session: &str, want: &str, reached: u64) -> Value {
        let ours = match &self.stands {
            Stands::Taken(sense) => ours(&self.cell, &[sense.said()]),
            Stands::Refused(refused) => refusal(&self.cell, refused),
        };
        let told: Vec<Value> = self
            .told
            .iter()
            .map(|(unit, told)| {
                json!({
                    "unit": unit.to_string(),
                    "seq": told.seq,
                    "at": told.at,
                    "changed": told.changed,
                })
            })
            .collect();
        let mut resting = json!({
            "session": session,
            "want": want,
            "ours": ours,
            "seq": self.seq,
            "as": reached,
            "told": told,
            "read": self.read == Read::Had,
        });
        if !self.awaits.is_empty() {
            resting["awaits"] = self.awaits.iter().map(Unit::to_string).collect();
        }
        resting
    }

    /// The record of `sense`, a sense of the cell at `cell`, taken up
    /// again as `rested` says it stood before this node started,
    /// where the node has counted to `count`: at the count it moved
    /// at, told of each unit it was told of that `held` still holds,
    /// at the count and time it was, with what the unit holds now,
    /// which is what it was told but for a field that moved since
    /// that the sense takes no word of. It is told of no unit it
    /// wasn't told of before, and awaits each it awaited that
    /// `units` still holds. None where `rested` is of another cell
    /// or sense, counts past the node, or says of a unit what no
    /// record is told, as of one that holds a name and isn't the
    /// sense's own; and none where a unit `held` that the sense
    /// takes moved after the count the record last rested live at,
    /// as one does that another sense or an agents' machine held while this
    /// one waited its turn: the record was told nothing of that move, so
    /// taking it up would keep the move from its cell for good. The
    /// sense is then newly taken, and told how things stand.
    pub(super) fn taken_again(
        cell: &str,
        sense: &Sense,
        held: Beneath<'_>,
        rested: &Value,
        count: u64,
    ) -> Option<Self> {
        let (seq, reached) = counted(rested, cell, &[sense.said()], count)?;
        if held.moved(sense, reached) {
            return None;
        }
        let units = held.units;
        let mut told = BTreeMap::new();
        for said in rested.get("told")?.as_array()?.iter().take(MOST_TOLD + 1) {
            let unit = Unit::parse(said.get("unit")?.as_str()?).ok()?;
            let at = said.get("at")?.as_str()?;
            let stamped: jiff::Timestamp = at.parse().ok()?;
            let whole = stamped.subsec_nanosecond() == 0 && stamped.to_string() == at;
            let moved = said.get("changed")?.as_array()?.iter();
            let changed: Option<BTreeSet<String>> = moved
                .map(|field| field.as_str().map(str::to_owned))
                .collect();
            let one = Told {
                seq: said
                    .get("seq")?
                    .as_u64()
                    .filter(|count| (1..=seq).contains(count))?,
                at: at.to_owned(),
                changed: changed?,
                fields: Fields::new(),
            };
            if !whole || !held.tells(sense, &unit) || told.len() >= MOST_TOLD {
                return None;
            }
            // One let go since is told no longer, as nothing says it.
            let Some(kept) = units.get(&unit) else {
                continue;
            };
            let fields = told_of(&unit, &kept.fields, sense);
            if !one.changed.iter().all(|field| fields.contains_key(field)) {
                return None;
            }
            told.insert(unit, Told { fields, ..one });
        }
        Some(Self {
            cell: cell.to_owned(),
            said: sense.said().to_owned(),
            stands: Stands::Taken(sense.clone()),
            ended: units.get(sense.unit()).is_some_and(|kept| kept.ended),
            seq,
            roused: 0,
            told,
            awaits: awaited(rested, sense, units),
            read: read_as(rested),
        })
    }

    /// The record of a sense `refused` the cell at `cell`, taken up
    /// again at the count `rested` says it was refused at, where the
    /// node has counted to `count`; none where `rested` is of another
    /// cell or says another refusal.
    pub(super) fn refused_again(
        cell: &str,
        refused: &Refused,
        rested: &Value,
        count: u64,
    ) -> Option<Self> {
        let named = refused.named.as_deref().unwrap_or_default();
        let (seq, _) = counted(rested, cell, &[&refused.why, named], count)?;
        let read = read_as(rested);
        Some(Self {
            read,
            ..Self::refused(cell, refused, seq)
        })
    }
}

/// Each unit `rested` says its record awaited that `sense` is of or
/// above and `units` still holds; none where it says none, as a
/// record a node built before these rested does.
fn awaited(rested: &Value, sense: &Sense, units: &BTreeMap<Unit, Kept>) -> BTreeSet<Unit> {
    let said = rested.get("awaits").and_then(Value::as_array);
    let said = said.into_iter().flatten().filter_map(Value::as_str);
    said.filter_map(|unit| Unit::parse(unit).ok())
        .filter(|unit| sense.unit().holds(unit) && units.contains_key(unit))
        .collect()
}

/// What a sense newly told of `unit`, which holds `fields`, is told
/// it holds, where the sense takes it: how a unit stands is judged
/// by the sense's terms for what it holds alone, since `on` asks
/// what moves, and nothing has.
fn standing(sense: &Sense, unit: &Unit, fields: &Fields) -> Option<Fields> {
    let stood = Event {
        unit: Some(unit.clone()),
        changed: sense.fields().map(str::to_owned).collect(),
        fields: fields.clone(),
        before: Fields::new(),
    };
    sense.takes(&stood).then(|| told_of(unit, fields, sense))
}

/// How far `rested` says its record was read: read where it says so
/// and where it says nothing, as one a node built before records
/// said so rested, which that node took up at its count whoever read
/// it; and unread where it says anything else, a word that is no
/// yes or no among them.
fn read_as(rested: &Value) -> Read {
    match rested.get("read").map(Value::as_bool) {
        None | Some(Some(true)) => Read::Had,
        Some(_) => Read::No,
    }
}

/// Whose a record is, as it rests: a digest of its cell's address and
/// each of `said`, the sense as said or why it was refused, each
/// counted so no two tell alike.
fn ours(cell: &str, said: &[&str]) -> String {
    let mut whose = blake3::Hasher::new();
    for part in std::iter::once(&cell).chain(said) {
        whose.update(&(part.len() as u64).to_le_bytes());
        whose.update(part.as_bytes());
    }
    whose.finalize().to_hex().to_string()
}

/// Whose a record of a sense `refused` the cell at `cell` is.
fn refusal(cell: &str, refused: &Refused) -> String {
    let named = refused.named.as_deref().unwrap_or_default();
    ours(cell, &[&refused.why, named])
}

/// The count `rested` says its record moved at, and the count the
/// node that last held it live had reached as it rested, where it
/// is the record of `cell` and `said` and the counts are ones this
/// node, at `count`, has reached, the first no later than the
/// second.
fn counted(rested: &Value, cell: &str, said: &[&str], count: u64) -> Option<(u64, u64)> {
    let whose = rested.get("ours")?.as_str()?;
    let seq = rested.get("seq")?.as_u64()?;
    let reached = rested.get("as")?.as_u64()?;
    let counts = (1..=reached).contains(&seq) && reached <= count;
    (whose == ours(cell, said) && counts).then_some((seq, reached))
}
