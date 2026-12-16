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
//! unread mark: never nought. A sum is of the machines whose node says
//! every figure summed, and wears the daemon's plus as a floor, beside
//! how many were read, while that's fewer than the node reaches.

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
        let bar = self.node["bar"][key].as_f64().filter(|bar| *bar > 0.0)?;
        Some(self.node[key].as_f64()? / bar)
    }

    /// The figure nearest its bar or furthest over it, with what a rate
    /// of it says and how many times its bar it is.
    fn furthest(&self) -> Option<(&'static str, &'static str, f64)> {
        let held = BARRED
            .iter()
            .filter_map(|(key, word)| Some((*key, *word, self.times(key)?)));
        held.max_by(|one, other| one.2.total_cmp(&other.2))
    }

    /// The figure furthest over its bar, where one is over.
    fn over(&self) -> Option<(&'static str, &'static str)> {
        let furthest = self.furthest().filter(|(.., times)| *times > 1.0);
        furthest.map(|(key, word, _)| (key, word))
    }

    /// What its row leads with while a figure is over its bar: "10.7 MB
    /// written a minute, over its 1.00 MB at rest".
    fn over_said(&self, spoken: &Spoken) -> Option<String> {
        let (key, word) = self.over()?;
        let figure = told(spoken, self.node, (key, word))?;
        let bar = &self.node["bar"][key];
        let bar = if key == "processor" {
            spoken.percent(bar.as_f64()?)
        } else {
            spoken.bytes(bar.as_u64()?)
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
        let size = |key: &str| Some(spoken.bytes(node[key].as_u64()?));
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

/// One figure `from` a node's record, or from its bar, as `word` says
/// it: the processor as so many of a hundred of one core, the rest as a
/// size; none where the record leaves it out.
fn told(spoken: &Spoken, from: &Value, (key, word): (&str, &str)) -> Option<String> {
    if key == "processor" {
        let share = spoken.figure(from[key].as_f64()? * 100.0);
        return Some(spoken.say(word, &[("share", &share)]));
    }
    let size = spoken.bytes(from[key].as_u64()?);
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
/// reaches: the four figures summed over the machines that say all
/// four, as floors beside how many were read while that's fewer than
/// all, and the unread mark alone where none says all four.
fn summed(spoken: &Spoken, costs: &[Cost], reached: usize) -> Vec<Value> {
    let whole: Vec<(f64, [u64; 3])> = costs
        .iter()
        .filter_map(|cost| {
            let bytes = |key: &str| cost.node[key].as_u64();
            let sizes = [bytes("memory")?, bytes("sent")?, bytes("disk")?];
            Some((cost.node["processor"].as_f64()?, sizes))
        })
        .collect();
    let short = whole.len() < reached;
    let floored = |figure: String| if short { floor(&figure) } else { figure };
    let mut side = if whole.is_empty() {
        vec![kept(spoken.unread(), 4)]
    } else {
        let cores: f64 = whole.iter().map(|(cores, _)| cores).sum();
        let cores = floored(spoken.figure(cores));
        let mut side = vec![kept(
            spoken.say("agents:footprint/cores", &[("count", &cores)]),
            4,
        )];
        side.extend(ROW.iter().skip(1).zip((1..=3).rev()).enumerate().map(
            |(at, ((_, word), keep))| {
                let sum: u64 = whole.iter().map(|(_, sizes)| sizes[at]).sum();
                let taken = floored(spoken.bytes(sum));
                kept(spoken.say(word, &[("size", &taken)]), keep)
            },
        ));
        side
    };
    if short {
        let (read, all) = (spoken.whole(whole.len()), spoken.whole(reached));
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
/// record says no `node`.
#[must_use]
pub fn on_page(spoken: &Spoken, machine: &Value, row: Row) -> Row {
    let Some(cost) = Cost::of(machine) else {
        return row;
    };
    let title = spoken.name("agents:footprint:node");
    row.side(cost.side(spoken))
        .acts(vec![page::peek()])
        .with("drawer", cost.drawer(spoken, &title))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::survey::fixture::Read;

    /// A node's record: at rest unless `busy`, with the bar it's held to.
    fn node(processor: f64, written: u64, busy: u64) -> Value {
        json!({
            "since": 1_797_240_000_u64, "seconds": 600, "processor": processor,
            "read": 2_404_352, "written": written, "read_calls": 99,
            "read_calls_bytes": 26_192, "memory": 56_782_848, "sent": 3_200_000,
            "disk": 16_384_000, "busy_sessions": busy,
            "bar": {"processor": 0.05, "read": 10_000_000, "written": 1_000_000},
        })
    }

    /// The fixture's machines, each named in `nodes` saying that node and
    /// the rest saying none.
    fn machines(read: &Read, nodes: &[(&str, Value)]) -> Vec<Value> {
        let machines = read.survey().machines.into_iter().cloned();
        let with = |mut machine: Value| {
            let named = nodes.iter().find(|(name, _)| machine["name"] == *name);
            let node = named.map_or(Value::Null, |(_, node)| node.clone());
            machine["node"] = node;
            machine
        };
        machines.map(with).collect()
    }

    fn surveyed<'a>(read: &'a Read, machines: &'a [Value]) -> Survey<'a> {
        Survey {
            machines: machines.iter().collect(),
            ..read.survey()
        }
    }

    fn row<'a>(made: &'a Made, key: &str) -> &'a Value {
        let found = made.rows.iter().find(|row| row["key"] == key);
        found.unwrap_or_else(|| panic!("{key} is made"))
    }

    fn saids(row: &Value) -> Vec<&str> {
        let side = row["side"].as_array().expect("a row's side");
        side.iter()
            .filter_map(|item| item["said"].as_str())
            .collect()
    }

    const REACHED: [&str; 5] = ["harbour", "heron", "osprey", "tern", "lighthouse"];

    #[test]
    fn with_no_node_read_the_part_says_unread_and_steps_nowhere() {
        let read = Read::new();
        let machines = machines(&read, &[]);
        let survey = surveyed(&read, &machines);
        let made = footprint::place(&survey);
        let part = row(&made, "row:footprint:node");
        assert_eq!(
            (&part["name"], &part["side"], &part["acts"]),
            (
                &json!("The Node Itself"),
                &json!([{"said": "\u{2026}"}]),
                &json!([])
            ),
            "no machine says what its node takes, which is never nought"
        );
        assert_eq!(
            made.rows.last().map(|row| &row["key"]),
            Some(&json!("row:footprint:node")),
            "it is Footprint's last part, with nothing under it"
        );
        assert!(
            place(&survey).rows.is_empty(),
            "and its list holds no machine"
        );
    }

    #[test]
    fn the_part_sums_the_nodes_read_whole_and_steps_to_their_list() {
        let read = Read::new();
        let all: Vec<(&str, Value)> = REACHED
            .iter()
            .map(|name| (*name, node(0.004, 40_000, 0)))
            .collect();
        let machines = machines(&read, &all);
        let survey = surveyed(&read, &machines);
        let made = footprint::place(&survey);
        let part = row(&made, "row:footprint:node");
        assert_eq!(
            saids(part),
            [
                "0.0200 cores",
                "284 MB memory",
                "16.0 MB sent in the last hour",
                "81.9 MB on disk"
            ],
            "five nodes at rest under their bars: one quiet line, of all five"
        );
        assert_eq!(
            part["acts"],
            json!([{"key": "verb:more", "step": "rows", "to": "footprint/node"}]),
            "it steps to the list of them"
        );
        assert_eq!(
            made.rows.last().map(|row| &row["key"]),
            Some(&json!("row:footprint:node")),
            "and names no machine under it while none is over its bar"
        );
        let short = machines
            .iter()
            .filter(|machine| machine["name"] != "tern")
            .cloned();
        let mut short: Vec<Value> = short.collect();
        let lighthouse = short.iter_mut().find(|one| one["name"] == "lighthouse");
        let lighthouse = lighthouse.expect("lighthouse is listed");
        lighthouse["node"]
            .as_object_mut()
            .expect("its node")
            .remove("processor");
        let made = footprint::place(&surveyed(&read, &short));
        assert_eq!(
            saids(row(&made, "row:footprint:node")),
            [
                "0.0120+ cores",
                "170+ MB memory",
                "9.60+ MB sent in the last hour",
                "49.2+ MB on disk",
                "3 of 4 machines read"
            ],
            "a node that says no processor yet is in no sum, so each is a floor of the three \
             read whole"
        );
    }

    #[test]
    fn a_node_at_rest_over_its_bar_leads_with_what_is_furthest_over() {
        let read = Read::new();
        let nodes = [
            ("harbour", node(0.012, 10_700_000, 0)),
            ("heron", node(0.12, 40_000, 0)),
            ("osprey", node(0.9, 40_000_000, 2)),
            ("tern", node(0.004, 40_000, 0)),
            ("skiff", node(0.9, 40_000, 0)),
        ];
        let machines = machines(&read, &nodes);
        let survey = surveyed(&read, &machines);
        let made = footprint::place(&survey);
        let part = row(&made, "row:footprint:node");
        assert_eq!(
            (&part["side"][0], saids(part)[5]),
            (
                &json!({"said": "2 over at rest", "hue": "warning", "keep": 5}),
                "4 of 5 machines read"
            ),
            "two are over at rest; the busy one is held to no bar, lighthouse says none, and \
             skiff, out of reach, is no part of what is taken now"
        );
        let under: Vec<(&str, &str)> = made
            .rows
            .iter()
            .filter(|row| row["parent"] == "row:footprint:node")
            .map(|row| {
                let said = row["side"][0]["said"].as_str();
                (row["name"].as_str().unwrap_or(""), said.unwrap_or(""))
            })
            .collect();
        assert_eq!(
            under,
            [
                (
                    "harbour",
                    "10.7 MB written a minute, over its 1.00 MB at rest"
                ),
                ("heron", "12.0% of a core, over its 5% at rest"),
            ],
            "the part names those over, the furthest first, by what is over"
        );
        let list = place(&survey);
        let names: Vec<&str> = list
            .rows
            .iter()
            .filter_map(|row| row["name"].as_str())
            .collect();
        assert_eq!(
            names,
            ["harbour", "heron", "tern", "osprey"],
            "the list: furthest over first, then those under, then the one held to no bar"
        );
        assert_eq!(
            (saids(&list.rows[0]), &list.rows[0]["side"][0]["hue"]),
            (
                vec![
                    "10.7 MB written a minute, over its 1.00 MB at rest",
                    "1.20% of a core",
                    "56.8 MB memory",
                    "3.20 MB sent in the last hour",
                    "16.4 MB on disk"
                ],
                &json!("warning")
            ),
            "a row over on its writing leads with that, then its four figures"
        );
        assert_eq!(
            saids(&list.rows[1]),
            [
                "12.0% of a core, over its 5% at rest",
                "56.8 MB memory",
                "3.20 MB sent in the last hour",
                "16.4 MB on disk"
            ],
            "one over on its processor says that once"
        );
        assert_eq!(
            (saids(&list.rows[3])[0], &list.rows[3]["side"][0]["hue"]),
            ("90.0% of a core", &Value::Null),
            "a node with sessions busy says what it takes and is held to no bar"
        );
    }

    #[test]
    fn a_key_the_record_leaves_out_says_unread_and_never_nought() {
        let read = Read::new();
        let first = json!({"since": 1_797_249_560_u64, "seconds": 40, "memory": 41_000_000,
            "sent": 0, "disk": 16_384});
        let mut barless = node(0.5, 40_000, 0);
        barless["bar"]["processor"] = json!(0.0);
        let nodes = [
            ("tern", first),
            ("heron", node(0.004, 40_000, 0)),
            ("osprey", barless),
        ];
        let machines = machines(&read, &nodes);
        let survey = surveyed(&read, &machines);
        let list = place(&survey);
        assert_eq!(
            (&list.rows[1]["name"], &list.rows[1]["side"][0]),
            (
                &json!("osprey"),
                &json!({"said": "50.0% of a core", "keep": 4})
            ),
            "a bar of nought holds a figure to nothing: it is said, and never as over"
        );
        let tern = &list.rows[2];
        assert_eq!(
            (&tern["name"], saids(tern)),
            (
                &json!("tern"),
                vec![
                    "\u{2026}",
                    "41.0 MB memory",
                    "0 B sent in the last hour",
                    "16.4 kB on disk"
                ]
            ),
            "a node in its first minute says no rate, listed after the one held to its bar; \
             what it does say, nothing sent among it, is said"
        );
        let facts = tern["drawer"]["facts"].as_array().expect("its drawer");
        let fact = |name: &str| {
            let found = facts.iter().find(|fact| fact["name"] == name);
            found.and_then(|fact| fact["said"].as_str())
        };
        assert_eq!(
            [
                fact("Processor"),
                fact("Read"),
                fact("Written"),
                fact("Read Calls"),
                fact("Received"),
                fact("Busy Sessions"),
                fact("Bar at Rest"),
                fact("Measured Over"),
            ],
            [
                Some("\u{2026}"),
                Some("\u{2026}"),
                Some("\u{2026}"),
                Some("\u{2026}"),
                Some("\u{2026}"),
                Some("\u{2026}"),
                Some("\u{2026}"),
                Some("the last 40 seconds"),
            ],
            "its drawer says each figure unread too, and how long it has measured"
        );
    }

    #[test]
    fn a_nodes_drawer_and_a_machines_page_say_every_figure_of_it() {
        let read = Read::new();
        let machines = machines(&read, &[("heron", node(0.004, 40_000, 0))]);
        let survey = surveyed(&read, &machines);
        let list = place(&survey);
        let heron = &list.rows[0];
        let peek = json!({"key": "verb:details", "step": "drawer"});
        assert_eq!(
            heron["acts"],
            json!([{"key": "verb:more", "step": "rows", "to": "machine/heron"}, peek]),
            "a row steps to its machine's page and opens its drawer"
        );
        assert_eq!(
            heron["drawer"],
            json!({"title": "heron", "facts": [
                {"name": "Processor", "said": "0.400% of a core"},
                {"name": "Memory", "said": "56.8 MB"},
                {"name": "Read", "said": "2.40 MB a minute"},
                {"name": "Written", "said": "40.0 kB a minute"},
                {"name": "Read Calls", "said": "99 a minute \u{b7} 26.2 kB"},
                {"name": "Sent", "said": "3.20 MB in the last hour"},
                {"name": "Received", "said": "\u{2026}"},
                {"name": "Disk", "said": "16.4 MB"},
                {"name": "Busy Sessions", "said": "0"},
                {"name": "Measured Over", "said": "the last 600 seconds"},
                {"name": "Bar at Rest", "said": "5.00% of a core \u{b7} 10.0 MB read a minute \
                    \u{b7} 1.00 MB written a minute"},
            ]}),
            "the drawer says what the row hasn't room for, what was received as not yet \
             counted, and the bar"
        );
        let spoken = survey.spoken;
        let named = || {
            figure(
                "machine/heron",
                "footprint:node",
                "The Node Itself",
                "\u{2026}",
            )
        };
        let paged = on_page(spoken, survey.machine("heron").expect("heron"), named()).made();
        assert_eq!(
            (&paged["side"], &paged["acts"], &paged["drawer"]["facts"]),
            (&heron["side"], &json!([peek]), &heron["drawer"]["facts"]),
            "the machine's own page says the same figures, under the part's name"
        );
        assert_eq!(paged["drawer"]["title"], "The Node Itself");
        let unsaid = on_page(spoken, survey.machine("tern").expect("tern"), named()).made();
        assert_eq!(
            (&unsaid["side"], &unsaid["drawer"]),
            (&json!([{"said": "\u{2026}"}]), &Value::Null),
            "a machine that says no node holds the row's place, unread"
        );
    }

    #[test]
    fn the_list_holds_fifty_rows_at_most_however_many_machines_say_a_node() {
        let read = Read::new();
        let many: Vec<Value> = (0..120)
            .map(|at| {
                json!({"name": format!("m{at:03}"), "state": "ready",
                "node": node(f64::from(at) / 1000.0, 40_000, 0)})
            })
            .collect();
        let survey = surveyed(&read, &many);
        let list = place(&survey);
        assert_eq!(list.rows.len(), 50, "no list runs past fifty rows");
        assert_eq!(
            (&list.rows[0]["name"], &list.rows[49]["kind"]),
            (&json!("m119"), &json!("heading")),
            "the furthest over its bar leads, and the last row says how many more there are"
        );
    }
}
