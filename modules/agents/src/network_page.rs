//! One network's page (the place `network/<name>`): the parts that apply
//! to a network in the one order (Cells, Networks, Machines, Spend,
//! Footprint, Health, Landed), each a row whose figures stand under it,
//! then what names it, then its acts. Its cells are a lens, another
//! module's place; the networks it bridges to and the machines it runs
//! on are lists as long as the realm, so each is a place of its own
//! (`network/<name>/networks`, `network/<name>/machines`). Landed lists
//! its cells' landings, each a door to its row in Landed.
//!
//! What a network spends and holds is its cells' sum, each cell once.
//! What it holds is said only when every cell has a reading: one
//! missing makes it "…", never a smaller figure that reads as the whole.
//! What it spent is summed by the same care (`spend_spans.rs`): a sum
//! short of a cell is a floor, and one over no cell read is unread.

use ready_rows::time::{Form, at};
use serde_json::{Value, json};

use crate::its_landings::Its;
use crate::machines_place;
use crate::networks_place::{self, Stood};
use crate::page::{self, Row, figure, hued, kept, part, said};
use crate::ready::{self, Made};
use crate::spend_spans;
use crate::spoken::Spoken;
use crate::standing::Standing;
use crate::survey::{self, Cell, SpendSeen, Survey};

/// What a network's drawer is keyed by, before its name.
pub const DRAWER: &str = "drawer:network:";

/// A network's page, or none where the node lists no such network.
#[must_use]
pub fn place(survey: &Survey, name: &str) -> Option<Made> {
    let page = Page::of(survey, name)?;
    let mut rows = vec![page.cells(), page.networks(), page.machines(), page.spend()];
    rows.extend(spend_spans::rows(
        survey,
        &page.place,
        &page.cells,
        page.seen(),
    ));
    rows.extend(page.spenders());
    rows.extend(page.footprint());
    rows.push(page.health());
    rows.extend(page.landed());
    rows.extend(page.names());
    rows.extend(page.map());
    let side = page.stood.tally.side(survey.words);
    Some(Made {
        rows: rows.into_iter().map(Row::made).collect(),
        beside: vec![page::named_head(&page.place, &page.stood.called(), &side)],
    })
}

/// A network's drawer (`drawer:network:<name>`): its page at a glance,
/// under what its shape is called.
#[must_use]
pub fn drawer(survey: &Survey, name: &str) -> Option<Value> {
    let page = Page::of(survey, name)?;
    let shape = page.stood.network["shape"].as_str().unwrap_or_default();
    let eyebrow = networks_place::shaped(survey.spoken, shape);
    let key = format!("{DRAWER}{}", page.name);
    let made = place(survey, name)?;
    Some(page::drawer(&key, &page.stood.called(), &eyebrow, &made))
}

/// The networks a network bridges to (`network/<name>/networks`): every
/// other one a cell of its is in.
#[must_use]
pub fn networks(survey: &Survey, name: &str) -> Option<Made> {
    let page = Page::of(survey, name)?;
    let place = ready::named(&["network", name, "networks"]);
    Some(Made {
        rows: networks_place::listed(survey, &place, page.bridges()),
        beside: Vec::new(),
    })
}

/// The machines a network runs on (`network/<name>/machines`), each as
/// Machines lists it.
#[must_use]
pub fn machines(survey: &Survey, name: &str) -> Option<Made> {
    let page = Page::of(survey, name)?;
    let place = ready::named(&["network", name, "machines"]);
    Some(Made {
        rows: machines_place::listed(survey, &place, &page.runs_on()),
        beside: Vec::new(),
    })
}

/// One network, with what its page is made from.
struct Page<'s, 'a> {
    survey: &'s Survey<'a>,
    spoken: &'a Spoken,
    stood: Stood<'a>,
    name: &'a str,
    place: String,
    cells: Vec<&'a Cell<'a>>,
}

impl<'s, 'a> Page<'s, 'a> {
    fn of(survey: &'s Survey<'a>, name: &str) -> Option<Self> {
        let network = survey.network(name)?;
        Some(Self {
            survey,
            spoken: survey.spoken,
            stood: Stood::of(survey, network),
            name: survey::name_of(network),
            place: ready::named(&["network", name]),
            cells: survey.cells_of(network),
        })
    }

    fn part(&self, id: &str) -> Row {
        part(self.spoken, &self.place, id)
    }

    fn none(&self) -> Vec<Value> {
        vec![said(self.spoken.word("agents/none"))]
    }

    /// A figure under one of the page's parts.
    fn under(&self, parent: &str, id: &str, name: &str, value: &str) -> Row {
        let key = ready::key(&self.place, parent);
        figure(&self.place, &format!("{parent}:{id}"), name, value).under(&key)
    }

    fn cells(&self) -> Row {
        let tally = &self.stood.tally;
        let side = if tally.live() == 0 {
            self.none()
        } else {
            tally.side(self.survey.words)
        };
        let lens = ready::named(&["lens", "network", self.name]);
        self.part("cells")
            .side(side)
            .with_some("graph", survey::strip(tally))
            .acts(vec![page::step_to(&lens)])
    }

    /// Every other listed network a cell of this one is in.
    fn bridges(&self) -> Vec<&'a Value> {
        let listed = self.survey.listed().into_iter();
        listed
            .filter(|network| survey::name_of(network) != self.name)
            .filter(|network| {
                let cells = self.survey.cells_of(network);
                cells
                    .iter()
                    .any(|cell| self.cells.iter().any(|mine| mine.address == cell.address))
            })
            .collect()
    }

    fn networks(&self) -> Row {
        let bridges = self.bridges().len();
        let side = if bridges == 0 {
            self.none()
        } else {
            let count = self.spoken.whole(bridges);
            vec![said(
                self.spoken
                    .say("agents:networks/bridges", &[("count", &count)]),
            )]
        };
        let to = ready::named(&["network", self.name, "networks"]);
        self.part("networks")
            .side(side)
            .acts(vec![page::step_to(&to)])
    }

    /// The machines its record says it runs on, by name.
    fn runs_on(&self) -> Vec<&'a str> {
        let machines = self.stood.network["machines"].as_array();
        machines
            .into_iter()
            .flatten()
            .filter_map(Value::as_str)
            .collect()
    }

    fn machines(&self) -> Row {
        let machines = self.runs_on().len();
        let side = if machines == 0 {
            self.none()
        } else {
            let key = if machines == 1 {
                "onMachine"
            } else {
                "onMachines"
            };
            let count = self.spoken.whole(machines);
            let on = format!("agents:networks/{key}");
            vec![said(self.spoken.say(&on, &[("count", &count)]))]
        };
        let to = ready::named(&["network", self.name, "machines"]);
        self.part("machines")
            .side(side)
            .acts(vec![page::step_to(&to)])
    }

    /// What each of its cells spent today, the costliest first.
    fn spent(&self) -> Vec<(&'a Cell<'a>, f64, bool)> {
        self.survey.costliest(&self.cells)
    }

    /// How spend-watch's collection stands for its AI Spend: a sum over
    /// no cells is none whatever was read, as its Footprint is, since
    /// unread is said of cells whose spend is.
    fn seen(&self) -> SpendSeen {
        match self.survey.spend_seen {
            SpendSeen::Unread if self.cells.is_empty() => SpendSeen::Read,
            seen => seen,
        }
    }

    fn spend(&self) -> Row {
        let seen = self.seen();
        // A shared screen is told no amount, nor a mark in one's place,
        // and a collection that read no day says none of the figures
        // it holds, as the spans under it: only what its cells say
        // their own calls cost.
        let sum = spend_spans::told(self.survey, &self.cells, "today", seen);
        let spoken = self.spoken;
        let no_reading = || spoken.word("agents:spend/noReading");
        // A mark says why in the part's drawer, as the spans under it.
        let (side, why) = match sum.map(|sum| (sum.amount(), sum.whole(), sum.why(spoken))) {
            // A floor says what it is short of, as a mark does.
            Some((Some(spent), _, why)) => {
                let today = spoken.say("agents/today", &[("spent", &spent)]);
                (vec![said(today)], why)
            }
            // Short of a cell, with no amount to say as a floor.
            Some((None, false, why)) => {
                let side = page::unspent(spoken, SpendSeen::Unread);
                (side, Some(why.unwrap_or_else(no_reading)))
            }
            _ => {
                let why = (seen == SpendSeen::Unread).then(no_reading);
                (page::unspent(spoken, seen), why)
            }
        };
        let part = self.part("spend").side(side);
        match why {
            Some(why) => part.caused(&why),
            None => part,
        }
    }

    /// Spend's figures: its costliest cells, each by what it spent today.
    fn spenders(&self) -> Vec<Row> {
        page::spenders(&self.place, &self.spent(), &self.survey.spans)
    }

    /// What its cells hold together, processors as cores and memory in
    /// bytes, where every one of them has a reading.
    fn held(&self) -> Option<(f64, u64)> {
        if self.cells.is_empty() {
            return None;
        }
        self.cells
            .iter()
            .try_fold((0.0, 0), |(cores, memory), cell| {
                let hold = self.survey.holds.get(cell.session)?;
                // A count another machine said is that machine's word,
                // and is held to what a sum holds.
                Some((cores + hold.cores, hold.memory.saturating_add(memory)))
            })
    }

    fn footprint(&self) -> Vec<Row> {
        let spoken = self.spoken;
        if self.cells.is_empty() {
            return vec![self.part("footprint").side(self.none())];
        }
        let name = |id: &str| spoken.name(&format!("agents:footprint:{id}"));
        let Some((cores, memory)) = self.held() else {
            // A sum is of every cell: short of one it waits, and says
            // how many it has, each of the rest saying why on its own
            // page.
            let holds = &self.survey.holds;
            let read = self
                .cells
                .iter()
                .filter(|cell| holds.contains_key(cell.session));
            let (read, all) = (spoken.whole(read.count()), spoken.whole(self.cells.len()));
            let why = spoken.say(
                "agents:footprint/cellsSay",
                &[("read", &read), ("all", &all)],
            );
            let key = ready::key(&self.place, "footprint");
            let waits = |id: &str| {
                let (id, name) = (format!("footprint:{id}"), name(id));
                page::waiting(spoken, &self.place, &id, &name, &why).under(&key)
            };
            let part = self.part("footprint").side(vec![said(spoken.unread())]);
            return vec![part.caused(&why), waits("processor"), waits("memory")];
        };
        let cores = spoken.figure(cores);
        let cores = spoken.say("agents:footprint/cores", &[("count", &cores)]);
        let memory = spoken.bytes(memory);
        vec![
            self.part("footprint")
                .side(vec![kept(cores.clone(), 2), kept(memory.clone(), 1)]),
            self.under("footprint", "processor", &name("processor"), &cores),
            self.under("footprint", "memory", &name("memory"), &memory),
        ]
    }

    /// What is wrong in it: cells stuck, in warning, and machines it runs
    /// on that are out of reach, in alert; else that all is well.
    fn health(&self) -> Row {
        let spoken = self.spoken;
        let stuck = self.stood.tally.count(Standing::Stuck);
        let runs_on = self.runs_on();
        let away = runs_on
            .iter()
            .filter(|name| !self.survey.machine(name).is_none_or(survey::reached))
            .count();
        let mut side = Vec::new();
        if away > 0 {
            side.push(hued(spoken.count("away", away), "alert", None));
        }
        if stuck > 0 {
            side.push(hued(spoken.count("stuck", stuck), "warning", None));
        }
        let (mark, hue) = match (away, stuck) {
            (0, 0) => (None, page::PROGRAM),
            (0, _) => (Some(page::CAUTION), "warning"),
            _ => (Some(page::CAUTION), "alert"),
        };
        let mut waits = None;
        if side.is_empty() {
            // A node yet to say a machine has ruled none of these out of
            // reach. While it is away the rows keep what it last said and
            // the head says it isn't answering, where Health's own
            // headline says nothing at all. Its cells are the node's
            // list by a watch of its own, as Health's Cells reads it
            // (health.rs): where the network names any and that watch
            // has yet to answer, or is away beside a node that answers,
            // none it names is ruled out stuck. Only that list tells a
            // cell it names from a receptor. With the node away the
            // list counts as read where it was a reading as its watch
            // went (surveyed.rs), so a list never answered has no last
            // word to keep.
            let named = self.stood.network["cells"]
                .as_array()
                .is_some_and(|cells| !cells.is_empty());
            let unlisted = named && !self.survey.signs.cells_read;
            let unsaid = !runs_on.is_empty() && self.survey.machines.is_empty();
            // The node's silence of its machines is said ahead of its
            // cells' watch's: the first leaves more unruled.
            waits = match (unsaid, unlisted) {
                (true, _) => Some("agents:health/machinesUnsaid"),
                (false, true) => Some("agents:health/cellsUnlisted"),
                (false, false) => None,
            };
            side.push(said(if waits.is_some() {
                spoken.unread()
            } else {
                spoken.word("agents:health/allWell")
            }));
        }
        // What it says is the whole of it: nothing stands under this row.
        let health = self.part("health").side(side);
        let health = health.with("hue", hue).acts(Vec::new());
        let health = health.with_some("glyph", mark.map(Value::from));
        match waits {
            Some(why) => health.caused(&spoken.word(why)),
            None => health,
        }
    }

    /// Landed: how many of its cells' landings landed today, and under
    /// it each of them, a door to its row in Landed (`its_landings.rs`).
    fn landed(&self) -> Vec<Row> {
        let records = (self.survey.landings)();
        let its = Its::of_cells(&records, self.survey.now, &self.cells);
        let today = its.today_said(self.spoken);
        let side = today.map_or_else(|| self.none(), |count| vec![said(count)]);
        its.under(self.spoken, &self.place, self.part("landed").side(side))
    }

    /// What names it: its name as the mesh writes it, its shape, the
    /// network it grew from and when it last changed.
    fn names(&self) -> Vec<Row> {
        let spoken = self.spoken;
        let network = self.stood.network;
        let name = figure(&self.place, "name", &spoken.name("agents:name"), self.name)
            .after_a_gap()
            .with("identifies", true);
        let shape = network["shape"].as_str().unwrap_or_default();
        let shaped = networks_place::shaped(spoken, shape);
        let mut rows = vec![
            name,
            figure(&self.place, "shape", &spoken.name("agents:shape"), &shaped),
        ];
        if let Some(within) = network["within"]
            .as_str()
            .filter(|within| !within.is_empty())
        {
            let grew = self.survey.network(within);
            let called = grew.map_or_else(
                || within.to_owned(),
                |grew| Stood::of(self.survey, grew).called(),
            );
            let branched = spoken.name("agents:branched");
            rows.push(figure(&self.place, "branched", &branched, &called));
        }
        if let Some(heard) = network["heard"].as_i64().filter(|heard| *heard > 0) {
            let name = spoken.name("agents:last-changed");
            let heard = at(heard, Form::Moment);
            rows.push(page::moment(&self.place, "last-changed", &name, &heard));
        }
        rows
    }

    /// Its place on the realm's map, where the daemon is told of one.
    fn map(&self) -> Option<Row> {
        let open = page::on_map(self.survey.map?, "network", self.name)["open"].take();
        let does = json!({ "open": open });
        let act = page::act(self.spoken, &self.place, "map", ("verb:agent:map", does));
        Some(act.after_a_gap())
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::survey::SpendSeen;
    use crate::survey::fixture::{Read, names};

    #[test]
    fn no_page_is_made_of_a_network_the_node_doesnt_list() {
        let read = Read::new();
        assert_eq!(place(&read.survey(), "ties.gone"), None);
        assert_eq!(networks(&read.survey(), "ties.gone"), None);
        assert_eq!(machines(&read.survey(), "ties.gone"), None);
        assert_eq!(drawer(&read.survey(), "ties.gone"), None);
    }

    fn side<'a>(place: &'a Made, id: &str) -> &'a Value {
        let key = format!(
            "row:{}:{id}",
            place.rows[0]["place"].as_str().unwrap_or_default()
        );
        let found = place.rows.iter().find(|row| row["key"] == key.as_str());
        &found.unwrap_or_else(|| panic!("the page holds {key}"))["side"]
    }

    /// What the drawer of the row `id` of `place` says first, where an
    /// act of its opens it.
    fn cause(place: &Made, id: &str) -> Option<String> {
        let key = format!(
            "row:{}:{id}",
            place.rows[0]["place"].as_str().unwrap_or_default()
        );
        let row = place.rows.iter().find(|row| row["key"] == key.as_str())?;
        let opens = row["acts"].as_array().and_then(|acts| acts.last()) == Some(&page::peek());
        let said = row["drawer"]["facts"][0]["said"].as_str();
        said.filter(|_| opens).map(str::to_owned)
    }

    // A day's sum and the spans under it read how the collection
    // stands by one rule.
    #[test]
    fn todays_sum_follows_how_the_collection_stands_as_the_spans_under_it_do() {
        let read = Read::new();
        let unread = Survey {
            spend_seen: SpendSeen::Unread,
            ..read.survey()
        };
        let spent = place(&unread, "ties.reef02").expect("the network is listed");
        assert_eq!(
            json!([side(&spent, "spend"), side(&spent, "spend:week")]),
            json!([[{"said": "\u{2026}"}], [{"said": "\u{2026}"}]]),
            "a collection that read no day says each unread, whatever figures it holds"
        );
        assert_eq!(
            cause(&spent, "spend").as_deref(),
            Some("the spend watch has no reading now"),
            "and the part says why, a peek away, as each span under it does"
        );
        crate::contract::marks_caused(&spent.rows);
        let bookless = Survey {
            spans: spend_spans::Book::bare(None),
            ..read.survey()
        };
        let mail = place(&bookless, "outside.mail").expect("the mail's network is listed");
        assert_eq!(
            json!([side(&mail, "spend"), side(&mail, "spend:week")]),
            json!([[{"said": "none"}], [{"said": "none"}]]),
            "and a network of no cells spent none over every span, with no book held"
        );
    }

    // Unknown is never said as nothing: a network the watch reads no
    // cell of said none today.
    #[test]
    fn ai_spend_today_is_a_floor_or_unread_where_the_watch_has_not_read_every_cell() {
        let read = Read::new();
        let today = |spend: &Value| {
            let survey = Survey {
                spans: spend_spans::Book::bare(Some(spend)),
                ..read.survey()
            };
            let made = place(&survey, "ties.reef02").expect("the network is listed");
            side(&made, "spend").clone()
        };
        let mut short = read.spend().clone();
        short["sessionsOver"]["s-reef02"] = Value::Null;
        // A figure under nothing is none the watch counted.
        let mut under = read.spend().clone();
        under["sessionsOver"]["s-reef02"]["today"]["dollars"] = json!(-5.0);
        let mut cheap = short.clone();
        for (_, spans) in cheap["sessionsOver"].as_object_mut().into_iter().flatten() {
            spans["today"]["dollars"] = json!(0.001);
        }
        assert_eq!(
            [
                today(read.spend()),
                today(&short),
                today(&under),
                today(&cheap),
                today(&json!({"sessionsOver": {}}))
            ],
            [
                json!([{"said": "$37 today"}]),
                json!([{"said": "$25+ today"}]),
                json!([{"said": "$25+ today"}]),
                json!([{"said": "\u{2026}"}]),
                json!([{"said": "\u{2026}"}])
            ],
            "every cell read is the amount; one unread, or said to have spent less than \
             nothing, makes it a floor; a floor under \
             a cent is no amount to say, and with no cell read it is unread, never none"
        );
    }

    #[test]
    fn its_bridges_and_its_machines_are_places_of_their_own() {
        let read = Read::new();
        let survey = read.survey();
        let bridges = networks(&survey, "ties.reef02").expect("the network is listed");
        assert_eq!(
            names(&bridges),
            ["kelp", "Tide Tables"],
            "the two other networks its cells are in"
        );
        assert_eq!(
            bridges.rows[0]["key"],
            json!("row:network/ties.reef02/networks:network:repo.kelp")
        );
        let runs_on = machines(&survey, "ties.reef02").expect("the network is listed");
        assert_eq!(names(&runs_on), ["osprey", "heron"]);
    }

    #[test]
    fn a_networks_name_holding_a_colon_and_a_slash_is_escaped_in_its_place() {
        let read = Read::new();
        let tree = json!({
            "name": "tree.kelp:jitsusama/tides", "shape": "tree", "short": "tides",
            "cells": ["TIDE01"], "machines": ["heron"], "within": "repo.kelp",
        });
        let survey = read.survey();
        let mut networks = survey.networks.clone();
        networks.push(&tree);
        let survey = Survey {
            networks,
            ..read.survey()
        };
        let made = place(&survey, "tree.kelp:jitsusama/tides").expect("the tree is listed");
        let row = &made.rows[0];
        assert_eq!(row["place"], json!("network/tree.kelp%3Ajitsusama%2Ftides"));
        assert_eq!(
            row["key"],
            json!("row:network/tree.kelp%3Ajitsusama%2Ftides:cells")
        );
        assert_eq!(
            row["acts"],
            json!([{"key": "verb:more", "step": "rows",
                "to": "lens/network/tree.kelp%3Ajitsusama%2Ftides"}])
        );
        assert_eq!(
            side(&made, "name"),
            &json!([{"said": "tree.kelp:jitsusama/tides"}]),
            "its name is said and copied whole, as the mesh writes it"
        );
        assert_eq!(side(&made, "branched"), &json!([{"said": "kelp"}]));
    }

    #[test]
    fn a_sum_missing_a_cells_reading_is_not_said_as_the_whole() {
        let read = Read::new();
        let mut holds = read.holds.clone();
        holds.remove("s-nets01");
        let survey = Survey {
            holds: &holds,
            ..read.survey()
        };
        let made = place(&survey, "ties.reef02").expect("the network is listed");
        assert_eq!(side(&made, "footprint"), &json!([{"said": "\u{2026}"}]));
        assert_eq!(
            side(&made, "footprint:memory"),
            &json!([{"said": "\u{2026}"}])
        );
        // Each mark says how many of its cells say what they use, in a
        // drawer of its own that an act of its opens.
        let rest = " of its cells say what they use, and each of the rest says why on its own page";
        for id in ["footprint", "footprint:processor", "footprint:memory"] {
            let key = format!("row:network/ties.reef02:{id}");
            let row = made.rows.iter().find(|row| row["key"] == key.as_str());
            let row = row.expect("the row is made");
            let why = row["drawer"]["facts"][0]["said"]
                .as_str()
                .unwrap_or_default();
            let mut counts = why.split(' ').filter_map(|word| word.parse::<usize>().ok());
            let (read, all) = (counts.next(), counts.next());
            assert!(
                why.ends_with(rest) && read.is_some() && read < all,
                "{id} says how many of its cells are read, short of them all: {why}"
            );
            let acts = row["acts"].as_array().expect("its acts");
            assert_eq!(acts.last(), Some(&page::peek()), "and {id} opens it");
        }
        crate::contract::marks_caused(&made.rows);
    }

    // A network's Health judges the node's list of sessions, as Health's
    // Cells does: none stuck is said only of a list that watch answered.
    #[test]
    fn a_networks_health_says_all_well_only_of_cells_their_watch_has_answered() {
        let read = Read::new();
        let health = |cells_read: bool| {
            let signs = crate::health::Signs {
                cells_read,
                ..Default::default()
            };
            let survey = Survey {
                signs: &signs,
                ..read.survey()
            };
            let mail = place(&survey, "outside.mail").expect("the mail's network is listed");
            let row = mail
                .rows
                .iter()
                .find(|row| row["key"] == "row:network/outside.mail:health");
            let why = row.map(|row| row["drawer"]["facts"][0]["said"].clone());
            [
                side(&mail, "health")[0]["said"].clone(),
                why.unwrap_or_default(),
            ]
        };
        assert_eq!(
            [health(false), health(true)],
            [
                [
                    json!("\u{2026}"),
                    json!("the watch of its cells hasn't answered yet")
                ],
                [json!("all well"), Value::Null]
            ],
            "the sessions' list not counted read, what the network names is not ruled \
             out stuck; counted read, it names a receptor and no cell, so none is. What \
             counts it read through a node away is surveyed.rs's to hold"
        );
    }

    // The node's silence of its machines is said, and ahead of its
    // cells' watch's where both are so: the first leaves more unruled.
    #[test]
    fn a_health_that_waits_on_the_nodes_machines_says_so_ahead_of_its_cells_watch() {
        let read = Read::new();
        let health = |cells_read: bool| {
            let signs = crate::health::Signs {
                cells_read,
                ..Default::default()
            };
            let survey = Survey {
                machines: Vec::new(),
                signs: &signs,
                ..read.survey()
            };
            let charts = place(&survey, "repo.charts").expect("charts is listed");
            crate::contract::marks_caused(&charts.rows);
            cause(&charts, "health")
        };
        let no_machine = Some("the node has said no machine yet".to_owned());
        assert_eq!(
            [health(true), health(false)],
            [no_machine.clone(), no_machine],
            "it says the node has said no machine, whether or not its cells are listed"
        );
    }

    #[test]
    fn a_network_of_no_cells_says_none_and_one_on_a_lost_machine_says_so() {
        let read = Read::new();
        let survey = read.survey();
        let mail = place(&survey, "outside.mail").expect("the mail's network is listed");
        for part in ["cells", "networks", "spend", "footprint", "landed"] {
            assert_eq!(side(&mail, part), &json!([{"said": "none"}]), "{part}");
        }

        let kelp = place(&survey, "repo.kelp").expect("kelp is listed");
        assert_eq!(
            side(&kelp, "health"),
            &json!([
                {"said": "1 out of reach", "hue": "alert"},
                {"said": "1 stuck", "hue": "warning"},
            ]),
            "dory, which it runs on, is out of reach"
        );
        let unsaid = Survey {
            machines: Vec::new(),
            ..read.survey()
        };
        let listed = crate::health::Signs {
            cells_read: true,
            ..Default::default()
        };
        let unsaid = Survey {
            signs: &listed,
            ..unsaid
        };
        let charts = place(&unsaid, "repo.charts").expect("charts is listed");
        assert_eq!(
            side(&charts, "health"),
            &json!([{"said": "\u{2026}"}]),
            "a node yet to say a machine has ruled none it runs on out of reach"
        );
        let unread = Survey {
            spend_seen: SpendSeen::Unread,
            ..read.survey()
        };
        let charts = place(&unread, "repo.charts").expect("charts is listed");
        assert_eq!(
            side(&charts, "spend"),
            &json!([{"said": "\u{2026}"}]),
            "with spend-watch unread what its cells spent is unread, never none"
        );
        crate::contract::marks_caused(&charts.rows);
        let shared = Survey {
            spend_seen: SpendSeen::Hidden,
            ..read.survey()
        };
        let charts = place(&shared, "repo.charts").expect("charts is listed");
        assert_eq!(
            side(&charts, "spend"),
            &json!([]),
            "on a shared screen it says nothing: none is an amount, a false one there"
        );
        let adrift = json!({"name": "outside.post", "shape": "outside", "short": "post",
            "cells": [], "machines": []});
        let unsaid = Survey {
            machines: Vec::new(),
            networks: vec![&adrift],
            ..read.survey()
        };
        let post = place(&unsaid, "outside.post").expect("the post's network is listed");
        assert_eq!(
            side(&post, "health"),
            &json!([{"said": "all well"}]),
            "one that runs on no machine waits on none to be said"
        );
        let seen = |spend_seen| {
            let empty = Survey {
                networks: vec![&adrift],
                spend_seen,
                ..read.survey()
            };
            let post = place(&empty, "outside.post").expect("the post's network is listed");
            json!([side(&post, "spend"), side(&post, "spend:week")])
        };
        assert_eq!(
            [seen(SpendSeen::Unread), seen(SpendSeen::Hidden)],
            [
                json!([[{"said": "none"}], [{"said": "none"}]]),
                json!([[], []])
            ],
            "one with no cell spent none, today and over a week, whatever spend-watch \
             read, and shared says nothing"
        );
    }
}
