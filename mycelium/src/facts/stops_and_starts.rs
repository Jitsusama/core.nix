//! Which node stops and starts machines, judged of what each says of
//! itself: the word a node that does says in its machine's record,
//! how that word is read as another machine's node said it, what a
//! node keeps of each such word it has seen, and whether it is then
//! the one to act.
//!
//! No record is written by two nodes, and no machine's clock is held
//! against another's. A node that stops and starts machines says
//! when it last looked. A node that judges keeps, in memory alone,
//! when it saw each such word change, by its own steady clock: a
//! machine whose word it saw change inside [`HEARD_WITHIN`] looks
//! still; one whose word has stood that long is silent and passed
//! over; one met and not yet seen to change may be either, and
//! while any is so the node doesn't act. Else it acts where it is
//! first by name among itself and those that look still.
//!
//! A node says too whether root armed it to act or it only looks,
//! and one that only looks asks no machine anything. So a node that
//! says it is armed reads past each that says it only looks: it
//! stands down to none of them and waits on none, since one first
//! by name would else leave every machine up. One that says it only
//! looks stands down to any it hears that doesn't say so, whatever
//! their names. A node from before the word says nothing of arming
//! and may be armed, and a node whose own record says nothing of it
//! judges all by name.
//!
//! What it costs: a node sees a word only at a look of its own, and
//! only of a machine whose record its store holds, which is one its
//! own link reaches; so two that don't hear each other both act. A
//! node just started waits on each record it has met and not yet
//! judged, [`HEARD_WITHIN`] at the most, and one that hears no other
//! acts at its first look.
//!
//! A node that is armed says beside it the machines it cordons, each
//! one it means to empty ([`StopsAndStarts::cordons`]), so that every
//! node that hears it turns new work from them as it does: its word
//! is advice to placement, as the mark `cordoned` is, and a node
//! believes it only of a machine whose own record names the sayer as
//! its maker.
//!
//! Emptyings are read apart from stops and starts. A node that a
//! file of root's has empty machines says so beside the word
//! ([`StopsAndStarts::empties`]), and among those that say it the
//! one to empty is not the first by name: one on a machine some
//! machine made goes before one on a machine no machine made, which
//! is the person's own, and names order each kind. So an emptying
//! is run from a machine that is paid for by the hour while one is
//! heard, and the person's own machine need not be up for it. Who
//! stops and starts is read as before, whoever empties.

use std::collections::BTreeMap;
use std::time::Duration;

use jiff::Timestamp;
use serde::Serialize;
use tokio::time::Instant;

use super::Machine;
use crate::node::demand::names_a_machine;

/// How long a node's word of when it last looked may stand unchanged
/// before the node that judges takes it as silent.
pub const HEARD_WITHIN: Duration = Duration::from_secs(180);

/// How many machines a node's word says it cordons at the most, and
/// how many of them a reader takes.
const CORDONS_MOST: usize = 8;

/// What tells the log of the word said in a way that isn't read.
const WHAT: &str = "a machine's word that it stops and starts machines";

/// What tells the log of a word of arming that isn't read.
const WHETHER: &str = "whether a machine's node that looks is armed";

/// That a machine's node looks at what it would stop or start, as
/// it says in its machine's record: today a node a hand gave the
/// word `dry`, which acts on nothing, and to be one that holds its
/// provider's sign-in and has the stopping and starting of machines
/// on. The node lays it as it measures its own machine, and
/// measuring says none otherwise.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct StopsAndStarts {
    /// When it last looked, by its own clock: a reader's to show,
    /// and held against no clock by any node.
    pub looked: Timestamp,
    /// Whether root armed it to act on what it looks at, as it
    /// says itself: no while it only looks, and none said by a node
    /// from before the word, which may be armed.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub armed: Option<bool>,
    /// The machines it cordons, each one it means to empty and then
    /// stop, by name: left out where there is none. Said only by a
    /// node root armed.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub cordons: Vec<String>,
    /// The machines it asks to empty or is emptying, by name: said,
    /// with none in it too, only by a node that a file of root's
    /// has empty machines, and left out by every other. A machine
    /// named here takes one such node as its emptier
    /// ([`super::Machine::emptied_by`]).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub empties: Option<Vec<String>>,
}

impl StopsAndStarts {
    /// The word of a node that last looked at `looked` and cordons
    /// `cordons`, the first [`CORDONS_MOST`] of them, saying nothing
    /// of whether it is armed.
    #[must_use]
    pub fn cordoning(looked: Timestamp, mut cordons: Vec<String>) -> Self {
        cordons.truncate(CORDONS_MOST);
        Self {
            looked,
            armed: None,
            cordons,
            empties: None,
        }
    }

    /// The same word, saying it empties `empties`, the first
    /// [`CORDONS_MOST`] of them, or nothing of emptying where
    /// there is none to say.
    #[must_use]
    pub fn emptying(self, empties: Option<Vec<String>>) -> Self {
        let empties = empties.map(|mut names| {
            names.truncate(CORDONS_MOST);
            names
        });
        Self { empties, ..self }
    }
}

/// The machines `said`, another node's word, names under `cordons`:
/// each that is text and could be a machine's name, the first
/// [`CORDONS_MOST`] of them, and none where it says no list. What
/// could be no name is passed over, so a record passes on no words
/// a machine chose but a name.
fn cordons_said(said: &serde_json::Value) -> Vec<String> {
    names_said(said.get("cordons")).unwrap_or_default()
}

/// The machines `listed` names, where it is a list: each that is
/// text and could be a machine's name, the first [`CORDONS_MOST`]
/// of them. None where it is no list, which is how a node that
/// empties nothing says `empties`.
fn names_said(listed: Option<&serde_json::Value>) -> Option<Vec<String>> {
    let list = listed.and_then(serde_json::Value::as_array)?;
    let names = list.iter().filter_map(serde_json::Value::as_str);
    let names = names.filter(|name| names_a_machine(name));
    Some(names.take(CORDONS_MOST).map(str::to_owned).collect())
}

/// The word as its record says it: when it looked under one key,
/// whether it is armed under another and the machines it cordons
/// under a third, each left out by the record where there is none.
pub(super) fn serialize<S: serde::Serializer>(
    word: &impl Serialize,
    to: S,
) -> Result<S::Ok, S::Error> {
    word.serialize(to)
}

/// What another node said of stopping and starting machines, or none
/// where it names no instant it looked at: so a newer node's word
/// costs its record only this, never the whole machine, and the log
/// is told ([`super::known_here::misshapen`]). The instant is kept as
/// the instant it is, never as the text that said it, so a record
/// passes on no words a machine chose. The machines it says it
/// cordons are kept beside it ([`cordons_said`]). A word that can't
/// be read at all is none said too, where [`crate::heard::word`]
/// reads it apart. Whether it is armed is kept where it is a yes or
/// a no, and is unsaid otherwise, of which the log is told too.
pub(super) fn deserialize<'de, D: serde::Deserializer<'de>>(
    said: D,
) -> Result<Option<StopsAndStarts>, D::Error> {
    let said = crate::heard::misread::word("stops_and_starts", said)?;
    let looked = (said.get("looked"))
        .and_then(serde_json::Value::as_str)
        .and_then(|at| at.parse().ok());
    if looked.is_none() {
        crate::heard::misread::lost("stops_and_starts", &said);
        super::known_here::misshapen(WHAT, &said, "reads as none said");
    }
    let cordons = cordons_said(&said);
    Ok(looked.map(|looked| StopsAndStarts {
        looked,
        armed: armed(&said),
        cordons,
        empties: names_said(said.get("empties")),
    }))
}

/// Whether the node that `said` the word says it is armed: none
/// where it says nothing of it, and none, the log told, where what
/// it says is no yes or no.
fn armed(said: &serde_json::Value) -> Option<bool> {
    let armed = said.get("armed")?;
    if !armed.is_boolean() {
        super::known_here::misshapen(WHETHER, armed, "reads as unsaid");
    }
    armed.as_bool()
}

/// How another node that says it stops and starts machines stands to
/// the node that judges.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Seen {
    /// Its word was seen to change inside [`HEARD_WITHIN`].
    Heard,
    /// Its word has stood unchanged for [`HEARD_WITHIN`] or longer.
    Silent,
    /// Its word was met and not yet seen to change, [`HEARD_WITHIN`]
    /// not yet over.
    Unknown,
}

/// One machine's word as the node that judges last saw it.
#[derive(Debug)]
struct Met {
    /// When its node said it last looked.
    looked: Timestamp,
    /// Whether its node said it is armed, as its word last said.
    armed: Option<bool>,
    /// Whether its node said it empties machines, as its word last
    /// said.
    empties: bool,
    /// Whether its record said a machine made it, as it last said.
    made: bool,
    /// When the judging node first saw the machine say the word.
    first: Instant,
    /// When the judging node last saw the word change, where it has.
    changed: Option<Instant>,
    /// Whether its record said the word at the last look.
    says: bool,
    /// The last look at which the store held its record.
    held: Instant,
}

impl Met {
    /// How it stands at `now`: heard for [`HEARD_WITHIN`] from a
    /// change, unknown that long from being met where none was
    /// seen, and silent after either.
    fn seen(&self, now: Instant) -> Seen {
        let within = |then: Instant| now.saturating_duration_since(then) < HEARD_WITHIN;
        match self.changed {
            Some(changed) if within(changed) => Seen::Heard,
            None if within(self.first) => Seen::Unknown,
            Some(_) | None => Seen::Silent,
        }
    }
}

/// What a node has seen of each machine that has said it stops and
/// starts machines and whose record the node's store holds, or held
/// inside [`HEARD_WITHIN`], and when the node first looked; kept in
/// memory alone: a node that starts again begins anew and meets each
/// anew.
#[derive(Debug, Default)]
pub struct Looks {
    /// When it first took machines in.
    began: Option<Instant>,
    /// Each machine met, by its name.
    met: BTreeMap<String, Met>,
}

impl Looks {
    /// Takes in `machines`, as the node's store holds them at a look
    /// made at `now`. A word that differs from the one last seen,
    /// earlier or later, has changed at `now`; one met for the first
    /// time has not. A machine that says the word no more stays met
    /// as it was, with the word it last said: were it met anew when
    /// it says one again, a record that drops the word for a look
    /// would stand unknown look after look and hold every node that
    /// hears it from acting. One whose record the store holds no
    /// longer stays met so too, [`HEARD_WITHIN`] from the last look
    /// that held it, and is then forgotten: a record that comes and
    /// goes is no machine met anew at each return, and what is kept
    /// is bounded by the records held in that long.
    pub fn see(&mut self, machines: &[Machine], now: Instant) {
        self.began.get_or_insert(now);
        let mut before = std::mem::take(&mut self.met);
        for machine in machines {
            let made = machine.made_by.is_some();
            let said = (machine.stops_and_starts.as_ref())
                .map(|said| (said.looked, said.armed, said.empties.is_some()));
            let met = match (said, before.remove(&machine.name)) {
                (Some((looked, armed, empties)), Some(met)) => Met {
                    changed: if met.looked == looked {
                        met.changed
                    } else {
                        Some(now)
                    },
                    looked,
                    armed,
                    empties,
                    made,
                    says: true,
                    held: now,
                    ..met
                },
                (Some((looked, armed, empties)), None) => Met {
                    looked,
                    armed,
                    empties,
                    made,
                    first: now,
                    changed: None,
                    says: true,
                    held: now,
                },
                (None, Some(met)) => Met {
                    says: false,
                    held: now,
                    ..met
                },
                (None, None) => continue,
            };
            self.met.insert(machine.name.clone(), met);
        }
        before.retain(|_, gone| {
            gone.says = false;
            now.saturating_duration_since(gone.held) < HEARD_WITHIN
        });
        self.met.append(&mut before);
    }

    /// How each machine that said the word at the last look stands
    /// at `now`, in the order of their names.
    #[must_use]
    pub fn seen(&self, now: Instant) -> Vec<(String, Seen)> {
        (self.met.iter())
            .filter(|(_, met)| met.says)
            .map(|(name, met)| (name.clone(), met.seen(now)))
            .collect()
    }

    /// What the node on `own` reads at `now` of whether it is the
    /// one to act: the whole of it in one reading, so none asks who
    /// acts and leaves out that the node listens still. It reads
    /// whether it is armed itself from what `own`'s record says
    /// among those met: armed, it reads past each that says it only
    /// looks; only looking, it stands down to any it hears that
    /// doesn't say so; and where its own record says nothing of
    /// arming, or isn't met, it judges all by name.
    #[must_use]
    pub fn judged(&self, own: &str, now: Instant) -> Judged {
        let listens =
            (self.began).is_none_or(|began| now.saturating_duration_since(began) < HEARD_WITHIN);
        let said = |name: &str| self.met.get(name).filter(|met| met.says);
        let armed = said(own).and_then(|met| met.armed);
        let only_looks = |name: &str| said(name).is_some_and(|met| met.armed == Some(false));
        let mut seen = self.seen(now);
        if armed == Some(true) {
            seen.retain(|(name, _)| !only_looks(name));
        }
        let others = || seen.iter().filter(|(name, _)| name != own);
        let heard = || others().filter(|(_, seen)| *seen == Seen::Heard);
        let may_act = (armed == Some(false))
            .then(|| heard().find(|(name, _)| !only_looks(name)))
            .flatten();
        let before = heard().find(|(name, _)| name.as_str() < own);
        Judged {
            listens,
            acts: !listens && may_act.is_none() && acts(own, &seen),
            unknown: others()
                .filter(|(_, seen)| *seen == Seen::Unknown)
                .map(|(name, _)| name.clone())
                .collect(),
            yields_to: may_act.or(before).map(|(name, _)| name.clone()),
        }
    }

    /// What the node on `own` reads at `now` of whether it is the
    /// one to empty machines, which is read apart from who stops
    /// and starts them ([`Self::judged`]) and waits on the same
    /// things: it is the one for nothing while it listens or one it
    /// would not read past is unknown. Of the others it hears and
    /// doesn't read past, only those whose word says they empty are
    /// read, and its own beside them: a node that only looks stands
    /// down to any of them that doesn't say so, and otherwise one
    /// on a machine some machine made goes before one on a machine
    /// no machine made, and names order each kind, held byte
    /// against byte. A node that doesn't say it empties is never
    /// the one, and names the first of those that do.
    #[must_use]
    pub fn judged_to_empty(&self, own: &str, now: Instant) -> JudgedToEmpty {
        let waits = self.judged(own, now);
        let said = |name: &str| self.met.get(name).filter(|met| met.says);
        let empties = |name: &str| said(name).is_some_and(|met| met.empties);
        let order = |name: &str| (!said(name).is_some_and(|met| met.made), name.to_owned());
        let looks = |name: &str| said(name).is_some_and(|met| met.armed == Some(false));
        let heard = |(name, seen): &(String, Seen)| {
            let read = name != own && *seen == Seen::Heard && empties(name);
            read && (said(own).and_then(|met| met.armed) != Some(true) || !looks(name))
        };
        let mut others: Vec<String> = (self.seen(now).into_iter())
            .filter(heard)
            .map(|(name, _)| name)
            .collect();
        others.sort_by_key(|one| order(one));
        let may_empty = (looks(own))
            .then(|| others.iter().find(|one| !looks(one)))
            .flatten();
        let before = (others.first()).filter(|one| !empties(own) || order(one) < order(own));
        let yields_to = may_empty.or(before).cloned();
        let waits = waits.listens || !waits.unknown.is_empty();
        JudgedToEmpty {
            empties: empties(own) && yields_to.is_none() && !waits,
            yields_to,
        }
    }
}

/// What a node reads, at one look, of whether it is the one to
/// empty machines ([`Looks::judged_to_empty`]).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct JudgedToEmpty {
    /// Whether it is the one to empty machines, which it never is
    /// while it listens, while another is unknown, or where its own
    /// word doesn't say it empties.
    pub empties: bool,
    /// The machine it stands down to for emptyings: of those it
    /// hears that say they empty, the first on a machine some
    /// machine made, else the first by name, where that goes before
    /// its own; for a node that only looks, the first that may be
    /// armed; and for one that doesn't empty, the first of them.
    pub yields_to: Option<String>,
}

/// What a node that stops and starts machines reads, at one look,
/// of whether it is the one to act ([`Looks::judged`]).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Judged {
    /// Whether it began to look less than [`HEARD_WITHIN`] ago, or
    /// never: a link may not yet have spoken of a machine that
    /// looks, so it is the one to act on nothing whatever it has
    /// seen.
    pub listens: bool,
    /// Whether it is the one to act ([`acts`]), which it never is
    /// while it listens.
    pub acts: bool,
    /// Each other machine met and not yet seen to change, in the
    /// order of their names: any one keeps it from acting.
    pub unknown: Vec<String>,
    /// The machine it stands down to: the first by name that it
    /// hears and that is before its own, or for a node that only
    /// looks, the first it hears that may be armed.
    pub yields_to: Option<String>,
}

/// Whether the node on `own`, which stops and starts machines, is
/// the one to act, by what it has `seen` ([`Looks::seen`]): only
/// where no other is unknown, and none that is heard has a name
/// before its own, names held byte against byte. Its own name among
/// them is read past, and so is each that is silent. It says nothing
/// of whether the node listens still ([`Looks::judged`]).
#[must_use]
pub fn acts(own: &str, seen: &[(String, Seen)]) -> bool {
    let others = || seen.iter().filter(|(name, _)| name != own);
    let unknown = others().any(|(_, seen)| *seen == Seen::Unknown);
    let earlier = others().any(|(name, seen)| *seen == Seen::Heard && name.as_str() < own);
    !unknown && !earlier
}
