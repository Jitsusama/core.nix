//! The node's own cost: what the mycelium node itself takes of each
//! machine, as the machine's record says it under `node`: a share of one
//! processor, the bytes a minute it reads and writes at storage, its
//! memory, what its links sent in the last hour and what its state holds on
//! disk. It is the node's part of what Joel asked on 14 December, "how
//! much network traffic, disk space and general resource usage this stuff
//! takes up", said three ways from the one reading: a part of Footprint
//! that sums it, a place of its own (`footprint/node`) with a row a
//! machine, and one row on a machine's own page.
//!
//! A node at rest is held to the bar that rides in its record, for its
//! processor, its reading and its writing; one with a session busy is
//! held to none. A key the record leaves out wasn't read, and says the
//! unread mark: never nought. Each sum is of the machines whose node
//! says that figure, and wears the daemon's plus as a floor while
//! that's fewer than the node reaches. What a node's links sent is a
//! least by the node's own word, so it wears the plus wherever said.

use std::cmp::Ordering;

use serde_json::{Value, json};

use crate::footprint;
use crate::page::{self, Row, figure, hued, kept, said};
use crate::ready::{self, Made};
use crate::spoken::Spoken;
use crate::survey::{self, Survey};

/// The place the list of every machine's node is.
pub const PLACE: [&str; 2] = [footprint::PLACE, "node"];

/// The most machines over their bar the part names under it.
const MOST_NAMED: usize = 3;

/// The figures a node at rest is held to a bar for, as its record keys
/// them, each with what a rate of it says.
const BARRED: [(&str, &str); 3] = [
    ("processor", "agents:footprint/nodeCore"),
    ("read", "agents:footprint/nodeRead"),
    ("written", "agents:footprint/nodeWritten"),
];

/// The figures a machine's row says, the first kept longest, each with
/// what it says; the sum says the same four.
const ROW: [(&str, &str); 4] = [
    ("processor", "agents:footprint/nodeCore"),
    ("memory", "agents:footprint/nodeMemory"),
    ("sent", "agents:footprint/nodeSent"),
    ("disk", "agents:footprint/nodeDisk"),
];

/// What one machine's record says its node takes.
#[derive(Clone, Copy)]
struct Cost<'a> {
    machine: &'a Value,
    node: &'a Value,
}

impl<'a> Cost<'a> {
    fn of(machine: &'a Value) -> Option<Self> {
        let node = &machine["node"];
        node.is_object().then_some(Self { machine, node })
    }

    /// How many times its bar a figure is, where the node is at rest and
    /// the record says both: a node with a session busy, or one that
    /// doesn't say how many are, is held to no bar.
    fn times(&self, key: &str) -> Option<f64> {
        if self.node["busy_sessions"].as_u64() != Some(0) {
            return None;
        }
        let bar = amount(&self.node["bar"], key).filter(|bar| *bar > 0.0)?;
        Some(amount(self.node, key)? / bar)
    }

    /// The figure nearest its bar or furthest over it, with what a rate
    /// of it says and how many times its bar it is.
    fn furthest(&self) -> Option<(&'static str, &'static str, f64)> {
        let held = BARRED
            .iter()
            .filter_map(|(key, word)| Some((*key, *word, self.times(key)?)));
        held.max_by(|one, other| one.2.total_cmp(&other.2))
    }

    /// The figure furthest over its bar, where one is over: the bar is
    /// the most a node at rest may take, so one at its bar isn't over.
    fn over(&self) -> Option<(&'static str, &'static str)> {
        let furthest = self.furthest().filter(|(.., times)| *times > 1.0);
        furthest.map(|(key, word, _)| (key, word))
    }

    /// What its row leads with while a figure is over its bar: "10.7 MB
    /// written a minute, over its 1.00 MB at rest".
    fn over_said(&self, spoken: &Spoken) -> Option<String> {
        let (key, word) = self.over()?;
        let figure = told(spoken, self.node, (key, word))?;
        let bar = &self.node["bar"];
        let bar = if key == "processor" {
            let share = spoken.figure(amount(bar, key)? * 100.0);
            spoken.say("agents:footprint/share", &[("share", &share)])
        } else {
            spoken.bytes(bar[key].as_u64()?)
        };
        let parts = [("figure", figure.as_str()), ("bar", bar.as_str())];
        Some(spoken.say("agents:footprint/nodeOver", &parts))
    }

    /// Its row's side: what is over its bar first, in warning, then its
    /// four figures, the unread mark for one its record leaves out.
    fn side(&self, spoken: &Spoken) -> Vec<Value> {
        let over = self.over().map(|(key, _)| key);
        let lead = self.over_said(spoken);
        let mut side: Vec<Value> = lead
            .map(|lead| hued(lead, "warning", Some(5)))
            .into_iter()
            .collect();
        let rest = ROW.iter().filter(|(key, _)| Some(*key) != over);
        side.extend(rest.zip((1..=4).rev()).map(|(figure, keep)| {
            let told = told(spoken, self.node, *figure);
            kept(told.unwrap_or_else(|| spoken.unread()), keep)
        }));
        side
    }

    /// Every figure of it, under `title`: what the row hasn't room for,
    /// the bar it's held to at rest, and how long the rates span.
    fn drawer(&self, spoken: &Spoken, title: &str) -> Value {
        let node = self.node;
        let count = |key: &str| {
            let count = usize::try_from(node[key].as_u64()?).unwrap_or(usize::MAX);
            Some(spoken.whole(count))
        };
        let size = |key: &str| Some(size_said(spoken, key, node[key].as_u64()?));
        let rate = |key: &str, word: &str| Some(spoken.say(word, &[("size", &size(key)?)]));
        let (a_minute, an_hour) = ("agents:footprint/aMinute", "agents:footprint/lastHour");
        let calls = count("read_calls")
            .zip(size("read_calls_bytes"))
            .map(|(count, size)| {
                let parts = [("count", count.as_str()), ("size", size.as_str())];
                spoken.say("agents:footprint/nodeCalls", &parts)
            });
        let span = count("seconds")
            .map(|count| spoken.say("agents:footprint/nodeSpan", &[("count", &count)]));
        let bars: Vec<String> = BARRED
            .iter()
            .filter_map(|barred| told(spoken, &node["bar"], *barred))
            .collect();
        let bar = (!bars.is_empty()).then(|| Spoken::dotted(&bars));
        let facts = [
            ("processor", told(spoken, node, ROW[0])),
            ("memory", size("memory")),
            ("node-read", rate("read", a_minute)),
            ("node-written", rate("written", a_minute)),
            ("node-calls", calls),
            ("node-sent", rate("sent", an_hour)),
            ("node-received", rate("received", an_hour)),
            ("disk", size("disk")),
            ("node-busy", count("busy_sessions")),
            ("node-span", span),
            ("node-bar", bar),
        ];
        let facts: Vec<Value> = facts
            .into_iter()
            .map(|(thing, said)| {
                let name = spoken.name(&format!("agents:footprint:{thing}"));
                json!({"name": name, "said": said.unwrap_or_else(|| spoken.unread())})
            })
            .collect();
        json!({"title": title, "facts": facts})
    }
}

/// One figure `from` a node's record, or from its bar, as a number to
/// weigh: the processor's share where it's no less than nought, and a
/// count of bytes where it's a whole one, so nothing is weighed that
/// couldn't be said.
fn amount(from: &Value, key: &str) -> Option<f64> {
    let figure = &from[key];
    if key == "processor" {
        return figure.as_f64().filter(|share| *share >= 0.0);
    }
    figure.as_u64().and(figure.as_f64())
}

/// A size as it's said, what a node's links sent or took in as the
/// least it is.
fn size_said(spoken: &Spoken, key: &str, bytes: u64) -> String {
    let size = spoken.bytes(bytes);
    if matches!(key, "sent" | "received") {
        floor(&size)
    } else {
        size
    }
}

/// One figure `from` a node's record, or from its bar, as `word` says
/// it: the processor as so many of a hundred of one core, the rest as a
/// size; none where the record leaves it out.
fn told(spoken: &Spoken, from: &Value, (key, word): (&str, &str)) -> Option<String> {
    if key == "processor" {
        let share = spoken.figure(amount(from, key)? * 100.0);
        return Some(spoken.say(word, &[("share", &share)]));
    }
    let size = size_said(spoken, key, from[key].as_u64()?);
    Some(spoken.say(word, &[("size", &size)]))
}

/// The nodes in the order the list holds them: one held to a bar ahead
/// of one held to none, the furthest over its bar first, then by name.
/// One with a session busy, or that says no rate yet, isn't under its
/// bar, so it's never ranked among those that are.
fn in_order(mut costs: Vec<Cost<'_>>) -> Vec<Cost<'_>> {
    let times = |cost: &Cost| cost.furthest().map(|(.., times)| times);
    costs.sort_by(|one, other| {
        let by_bar = match (times(one), times(other)) {
            (Some(one), Some(other)) => other.total_cmp(&one),
            (Some(_), None) => Ordering::Less,
            (None, Some(_)) => Ordering::Greater,
            (None, None) => Ordering::Equal,
        };
        by_bar.then_with(|| survey::name_of(one.machine).cmp(survey::name_of(other.machine)))
    });
    costs
}

/// A figure as a floor, "1.40+ GB": the plus is this daemon's sign, as
/// rent's and spend's floors wear it, and stands by the number.
fn floor(figure: &str) -> String {
    match figure.split_once(' ') {
        Some((number, unit)) => format!("{number}+ {unit}"),
        None => format!("{figure}+"),
    }
}

/// What the nodes take together, of the `reached` machines the node
/// reaches: each of the four figures summed over the nodes that say it,
/// as a floor while those are fewer than the machines reached, and the
/// unread mark where none says it; then how many machines were read,
/// while some reached say no `node`. A Mac's node says no memory, so
/// its other three figures are still summed.
fn summed(spoken: &Spoken, costs: &[Cost], reached: usize) -> Vec<Value> {
    let least = |figure: String, read: usize| {
        if read < reached {
            floor(&figure)
        } else {
            figure
        }
    };
    let shares = costs
        .iter()
        .filter_map(|cost| amount(cost.node, "processor"));
    let shares: Vec<f64> = shares.collect();
    let cores = if shares.is_empty() {
        spoken.unread()
    } else {
        let cores = least(spoken.figure(shares.iter().sum()), shares.len());
        spoken.say("agents:footprint/cores", &[("count", &cores)])
    };
    let mut side = vec![kept(cores, 4)];
    let sizes = ROW.iter().skip(1).zip((1..=3).rev());
    side.extend(sizes.map(|((key, word), keep)| {
        let said = costs.iter().filter_map(|cost| cost.node[*key].as_u64());
        let said: Vec<u64> = said.collect();
        if said.is_empty() {
            return kept(spoken.unread(), keep);
        }
        // One machine's outsized word stops at the most there is, and
        // never wraps the whole round to a small one.
        let sum = said
            .iter()
            .fold(0_u64, |sum, size| sum.saturating_add(*size));
        let bytes = spoken.bytes(sum);
        let taken = if *key == "sent" {
            floor(&bytes)
        } else {
            least(bytes, said.len())
        };
        kept(spoken.say(word, &[("size", &taken)]), keep)
    }));
    if costs.len() < reached {
        let (read, all) = (spoken.whole(costs.len()), spoken.whole(reached));
        let parts = [("read", read.as_str()), ("all", all.as_str())];
        side.push(kept(spoken.say("agents:footprint/nodesRead", &parts), 0));
    }
    side
}

/// Footprint's part for the node itself, `part` being the row Footprint
/// names it by: what the nodes of the `reached` machines take together,
/// led in warning by how many are over their bar at rest, with the
/// three furthest over named under it. It steps to the list of them
/// all; where no machine's record says `node` it says the unread mark
/// and steps nowhere.
#[must_use]
pub fn part(spoken: &Spoken, reached: &[&Value], part: Row) -> Vec<Row> {
    let costs: Vec<Cost> = reached
        .iter()
        .filter_map(|machine| Cost::of(machine))
        .collect();
    if costs.is_empty() {
        return vec![part.side(vec![said(spoken.unread())]).acts(Vec::new())];
    }
    let over = costs.iter().filter(|cost| cost.over().is_some()).count();
    let mut side: Vec<Value> = Vec::new();
    if over > 0 {
        let count = spoken.whole(over);
        let over = spoken.say("agents:footprint/nodesOver", &[("count", &count)]);
        side.push(hued(over, "warning", Some(5)));
    }
    side.extend(summed(spoken, &costs, reached.len()));
    let key = ready::key(footprint::PLACE, PLACE[1]);
    let mut rows = vec![
        part.side(side)
            .acts(vec![page::step_to(&ready::named(&PLACE))]),
    ];
    let named = in_order(costs).into_iter().take(MOST_NAMED);
    rows.extend(named.filter_map(|cost| {
        let name = survey::name_of(cost.machine);
        let id = format!("{}:machine:{name}", PLACE[1]);
        Some(figure(footprint::PLACE, &id, name, &cost.over_said(spoken)?).under(&key))
    }));
    rows
}

/// The node itself by machine (`footprint/node`): every machine the node
/// reaches whose record says `node`, the furthest over its bar first, by
/// what its node takes, with every figure of it in the row's drawer.
#[must_use]
pub fn place(survey: &Survey) -> Made {
    let spoken = survey.spoken;
    let place = ready::named(&PLACE);
    let reached = survey.machines.iter().copied();
    let reached = reached.filter(|machine| survey::reached(machine));
    let costs = in_order(reached.filter_map(Cost::of).collect());
    let rows = costs
        .into_iter()
        .map(|cost| {
            let name = survey::name_of(cost.machine);
            let to = ready::named(&["machine", name]);
            footprint::taking(spoken, &place, cost.machine, cost.side(spoken))
                .acts(vec![page::step_to(&to), page::peek()])
                .with("drawer", cost.drawer(spoken, name))
                .made()
        })
        .collect();
    Made {
        rows: page::bounded(&place, rows, spoken),
        beside: Vec::new(),
    }
}

/// A machine's own page's row for its node, from the `row` the page
/// names it by: the same side and drawer its row in the list has, or
/// the row as it came, saying the unread mark, where the machine's
/// record says no `node` or the node doesn't reach the machine: what a
/// machine out of reach last said isn't what its node takes now.
#[must_use]
pub fn on_page(spoken: &Spoken, machine: &Value, row: Row) -> Row {
    let reached = Cost::of(machine).filter(|_| survey::reached(machine));
    let Some(cost) = reached else {
        return row;
    };
    let title = spoken.name("agents:footprint:node");
    row.side(cost.side(spoken))
        .acts(vec![page::peek()])
        .with("drawer", cost.drawer(spoken, &title))
}

#[cfg(test)]
#[path = "node_cost_tests.rs"]
mod tests;
