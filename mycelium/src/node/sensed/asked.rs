//! What a place that is no cell senses of what the node reads of
//! itself ([`crate::sense::kept`]), asked at the node's socket
//! (`Sense`): how each unit beneath its senses stands, then a line as
//! one moves, for as long as it stays.
//!
//! The page that shows the person his agents is such a place: it
//! would otherwise ask the node for every session and machine again
//! and again to learn that one went idle. A place's senses hold units
//! in the tray as a cell's do, so what no cell senses is kept for it
//! too; each place holds a connection and a look at the tray a move,
//! so [`MOST_ASKING`] of them sense the node at once through each
//! socket. A session on a worker machine reaches only the worker
//! socket, and asks there ([`Through::Worker`]); its places are its
//! own, so however many sessions sense the node, the person's page
//! still finds one free at the node's own. What the node says of its
//! cells names each session's title and quest on every machine, so a
//! session the realm's reads hold to its own machine is told only its
//! own machine's units here too ([`Reads::Here`]).

use std::collections::{BTreeMap, BTreeSet};

use serde_json::{Value, json};
use tokio::io::{BufReader, Lines};
use tokio::net::unix::{OwnedReadHalf, OwnedWriteHalf};

use super::source::{shown, told_of};
use super::{Kept, Tray};
use crate::node::{Shared, WATCH_PATIENCE, write};
use crate::sense::changes::Fields;
use crate::sense::kept::{self, CELLS, MACHINES, SOURCES};
use crate::sense::{self, Event, Sense, Unit};
use crate::store::Store;
use crate::wire::{Reply, Response};

/// The most places that sense this node at once through each socket.
const MOST_ASKING: usize = 16;

/// Which socket a place asks through, each holding its own places.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(in crate::node) enum Through {
    /// The node's own socket, which only the node's account opens.
    Own,
    /// The worker socket, which the workers' sessions open.
    Worker,
}

/// What a place is told of the units beneath its senses.
pub(in crate::node) enum Reads<'judge> {
    /// Each of them, for as long as its asker still may: where it may
    /// no longer, why ends what it senses.
    Realm(&'judge (dyn Fn() -> Result<(), Reply> + Sync)),
    /// Only those of the node's own machine.
    Here,
}

/// The senses of each place that senses this node now, and the
/// socket it asked through.
#[derive(Debug, Default)]
pub(super) struct Asking {
    /// The id the next place is held by.
    next: u64,
    senses: BTreeMap<u64, (Through, Vec<Sense>)>,
}

impl Asking {
    /// Whether some place's sense is of `unit` or of one above it.
    pub(super) fn senses(&self, unit: &Unit) -> bool {
        let mut senses = self.senses.values().flat_map(|(_, senses)| senses);
        senses.any(|sense| sense.unit().holds(unit))
    }

    /// Whether some place's sense is of a unit `within` takes.
    pub(super) fn senses_by(&self, within: &dyn Fn(&Unit) -> bool) -> bool {
        let mut senses = self.senses.values().flat_map(|(_, senses)| senses);
        senses.any(|sense| within(sense.unit()))
    }
}

/// One place that senses this node, whose senses the tray holds until
/// it is dropped.
struct Place<'tray> {
    tray: &'tray Tray,
    id: u64,
    senses: Vec<Sense>,
    /// The one machine whose units it is told, where it is held to one.
    here: Option<String>,
}

impl Drop for Place<'_> {
    fn drop(&mut self) {
        self.tray.lock().asking.senses.remove(&self.id);
    }
}

/// Each of `said`, what a place asks the node `here` to sense.
///
/// # Errors
///
/// Where it names none, or more than a cell may; and naming the sense
/// where one isn't a sense, is of no source this node reads of
/// itself, is of another node, or could never be answered.
fn read(here: &str, said: &[String]) -> Result<Vec<Sense>, String> {
    if said.is_empty() {
        let named = "a Sense names at least one sense, as a cell says one";
        return Err(format!("{named}: such as cells/{here} on=state"));
    }
    if said.len() > sense::MOST {
        return Err(format!("a Sense names at most {} senses", sense::MOST));
    }
    let one = |said: &String| {
        let sense = Sense::parse(said)?;
        let unit = sense.unit();
        if !SOURCES.contains(&unit.source()) {
            return Err(format!(
                "an ask senses only what this node reads of itself, {CELLS} and {MACHINES}; \
                 any other source is sensed by a cell"
            ));
        }
        if unit.parts().first().map(String::as_str) != Some(here) {
            return Err(format!(
                "this node keeps {CELLS}/{here} and {MACHINES}/{here} alone; a unit of another \
                 node is asked of that node"
            ));
        }
        kept::answers(&sense)?;
        Ok(sense)
    };
    let read = said
        .iter()
        .map(|said| one(said).map_err(|why| format!("{said}: {why}")));
    read.collect()
}

/// What changed of `fields` since `was`, what a place last saw of the
/// unit: every field where it saw none.
fn changed(was: Option<&Fields>, fields: &Fields) -> BTreeSet<String> {
    let Some(was) = was else {
        return fields.keys().cloned().collect();
    };
    let moved = fields
        .iter()
        .filter(|(field, held)| was.get(*field) != Some(held));
    let gone = was.keys().filter(|field| !fields.contains_key(*field));
    moved.map(|(field, _)| field).chain(gone).cloned().collect()
}

/// What a place is told of `unit`, which `kept` holds, where `sense`
/// takes `changed`, from what `was` held; none where it doesn't, or
/// no field it is shown changed. `whole` tells how it stands, as a
/// cell's sense is told first, with nothing changed.
fn told(
    sense: &Sense,
    unit: &Unit,
    kept: &Kept,
    (changed, was): (&BTreeSet<String>, Option<&Fields>),
) -> Option<Value> {
    let whole = changed.is_empty();
    let fields = told_of(unit, &kept.fields, sense);
    let changed: BTreeSet<String> = if whole {
        sense.fields().map(str::to_owned).collect()
    } else {
        let shown = changed.iter().filter(|field| fields.contains_key(*field));
        shown.cloned().collect()
    };
    let event = Event {
        unit: Some(unit.clone()),
        before: sense::before(was.filter(|_| !whole), &changed),
        changed,
        fields: kept.fields.clone(),
    };
    if (!whole && event.changed.is_empty()) || !sense.takes(&event) {
        return None;
    }
    let changed = if whole {
        BTreeSet::new()
    } else {
        event.changed
    };
    Some(json!({
        "sense": sense.said(), "unit": unit.to_string(), "seq": kept.moved,
        "changed": changed, "fields": shown(unit, &fields),
    }))
}

impl Tray {
    /// Holds `senses` for a place asking `through` a socket, while it
    /// stays, told only the units of the machine `here` where it names
    /// one.
    ///
    /// # Errors
    ///
    /// Where [`MOST_ASKING`] places sense the node through that socket
    /// already.
    fn ask(
        &self,
        through: Through,
        senses: Vec<Sense>,
        here: Option<String>,
    ) -> Result<Place<'_>, String> {
        let mut held = self.lock();
        let asking = &mut held.asking;
        let places = asking.senses.values().filter(|(by, _)| *by == through);
        if places.count() >= MOST_ASKING {
            let socket = match through {
                Through::Own => "",
                Through::Worker => " through its worker socket",
            };
            return Err(format!(
                "{MOST_ASKING} places sense this node{socket} already: one more is taken once \
                 one hangs up"
            ));
        }
        let id = asking.next;
        asking.next += 1;
        asking.senses.insert(id, (through, senses.clone()));
        Ok(Place {
            tray: self,
            id,
            senses,
            here,
        })
    }

    /// The line that tells `place` what moved after `after`, or how
    /// each unit beneath its senses stands where it is `whole`; and
    /// the count it is read up to. Each unit it now reads is put in
    /// `seen`, so the next tells what changed since; none where
    /// nothing it is told moved, unless `whole`.
    fn look(
        &self,
        place: &Place,
        after: u64,
        seen: &mut BTreeMap<Unit, Fields>,
        whole: bool,
    ) -> (u64, Option<Value>) {
        let held = self.lock();
        let after = if after > held.seq { 0 } else { after };
        let mut said = Vec::new();
        for (unit, kept) in &held.units {
            // A machine's unit names it after the node, a cell's too.
            let elsewhere = |here: &String| unit.parts().get(1) != Some(here);
            if place.here.as_ref().is_some_and(elsewhere) {
                continue;
            }
            let beneath = place.senses.iter().filter(|sense| sense.unit().holds(unit));
            let senses: Vec<&Sense> = beneath.collect();
            if senses.is_empty() {
                continue;
            }
            let was = seen.insert(unit.clone(), kept.fields.clone());
            if kept.moved <= after {
                continue;
            }
            let changed = if whole {
                BTreeSet::new()
            } else {
                changed(was.as_ref(), &kept.fields)
            };
            if !whole && changed.is_empty() {
                continue;
            }
            said.extend(
                senses
                    .iter()
                    .filter_map(|sense| told(sense, unit, kept, (&changed, was.as_ref()))),
            );
        }
        let line = (whole || !said.is_empty()).then(|| json!({"seq": held.seq, "told": said}));
        (held.seq, line)
    }
}

impl<S: Store + Clone + Send + Sync + 'static> Shared<S> {
    /// Tells a place at the node's own socket how each unit beneath
    /// `senses` stands, as [`Self::keep_sensing_through`] does.
    pub(in crate::node) async fn keep_sensing(
        &self,
        asked: (Vec<String>, u64),
        lines: Lines<BufReader<OwnedReadHalf>>,
        writing: OwnedWriteHalf,
    ) {
        let reads = Reads::Realm(&|| Ok(()));
        self.keep_sensing_through(asked, (Through::Own, reads), (lines, writing))
            .await;
    }

    /// Tells a place asking `through` a socket how each unit beneath
    /// `senses` that it `reads` stands, after the count `after`, then a
    /// line as one moves, until it says anything more, hangs up, falls
    /// too far behind or may read no more; or why it can't sense them,
    /// before hanging up.
    pub(in crate::node) async fn keep_sensing_through(
        &self,
        (senses, after): (Vec<String>, u64),
        (through, reads): (Through, Reads<'_>),
        (mut lines, mut writing): (Lines<BufReader<OwnedReadHalf>>, OwnedWriteHalf),
    ) {
        let tray = &self.sensing.tray;
        let here = matches!(reads, Reads::Here).then(|| self.machine.clone());
        let place = read(&self.machine, &senses).and_then(|senses| tray.ask(through, senses, here));
        let place = match place {
            Ok(place) => place,
            Err(why) => {
                let _ = write(&mut writing, &Reply::Err(why)).await;
                return;
            }
        };
        if write(&mut writing, &Reply::Ok(Response::Sensing))
            .await
            .is_err()
        {
            return;
        }
        let mut wakes = tray.told.subscribe();
        // Said now, so the first line holds how things stand, though
        // the minute's saying is yet to come; one for any place ended
        // within the second stands for it, so a loop of asks is paced.
        self.say_kept_for_one_asking().await;
        let mut seen = BTreeMap::new();
        let (mut read_to, mut line) = tray.look(&place, after, &mut seen, true);
        loop {
            if let Some(line) = line.take() {
                let written = tokio::time::timeout(WATCH_PATIENCE, write(&mut writing, &line));
                if !matches!(written.await, Ok(Ok(()))) {
                    return;
                }
            }
            tokio::select! {
                woke = wakes.changed() => if woke.is_err() { return },
                // A place says nothing more; anything it does send, or
                // its hanging up, ends what it senses.
                _ = lines.next_line() => return,
            }
            if let Reads::Realm(still) = reads
                && let Err(why) = still()
            {
                let _ = write(&mut writing, &why).await;
                return;
            }
            (read_to, line) = tray.look(&place, read_to, &mut seen, false);
        }
    }
}
