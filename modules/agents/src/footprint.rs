//! Footprint (the place `footprint`): what the whole takes of its
//! machines, as ten parts in one order: Processors, Memory, Disk,
//! Traffic, Heavy Work, Idle, By Machine, By Cell, What Holds Disk and
//! The Node Itself (`node_cost.rs`).
//! Every sum is over the machines the node reaches now, from their own
//! records, so it is what is taken now and never a lost machine's last
//! measure. The three that measure name, under them, the machines that
//! take the most; By Machine and What Holds Disk are places of their own
//! (`footprint/machines`, `footprint/disk`) and By Cell is a lens,
//! another module's.
//!
//! Traffic is what the machines that say any carry in a day together
//! (traffic.rs). What holds a disk beyond how full it is is what each
//! machine's node says holds it (`machine_uses.rs`). Disk says last
//! what the disks no machine uses cost an hour, where spend-watch's
//! rent says they cost anything (rent.rs): they hold nothing of his
//! and are paid for all the same.

use serde_json::{Value, json};

use crate::machines_place::{busy_said, cores_said};
use crate::node_cost;
use crate::page::{self, Glance, Row, figure, hued, kept, said};
use crate::ready::{self, Made};
use crate::rent;
use crate::spoken::Spoken;
use crate::survey::{self, Survey, share};
use crate::traffic;

/// The place Footprint is.
pub const PLACE: &str = "footprint";

/// The most machines a measuring part names under it.
const MOST_NAMED: usize = 3;

/// The most readings Processors' spark draws.
pub const READINGS: usize = 20;

/// What the machines the node reaches take together. A sum is none
/// while one of them says no measure of it, or the node reaches none:
/// one short of a machine is never said as the whole. The work in hand
/// is summed over the queues the node read (`survey::in_hand_among`).
struct Whole<'a> {
    reached: Vec<&'a Value>,
    /// The processors busy, the share of all that is, and how many.
    busy: Option<(f64, f64, u64)>,
    memory: Option<(u64, u64)>,
    held: Option<u64>,
    short: usize,
    in_hand: Option<(u64, u64)>,
    /// The bytes a day the machines that say any carry together.
    traffic: Option<u64>,
    idle: Vec<&'a Value>,
}

impl<'a> Whole<'a> {
    fn of(survey: &Survey<'a>) -> Self {
        let reached: Vec<&Value> = survey
            .machines
            .iter()
            .copied()
            .filter(|machine| survey::reached(machine))
            .collect();
        let sum = |each: fn(&Value) -> Option<(u64, u64)>| {
            let mut read = reached.iter().map(|machine| each(machine));
            let sum = read.try_fold((0, 0), |(part, whole), one| {
                let (its, all) = one?;
                Some((part + its, whole + all))
            })?;
            (!reached.is_empty()).then_some(sum)
        };
        let idle = reached
            .iter()
            .copied()
            .filter(|machine| machine["here"] != true)
            .filter(|machine| survey.held_by(survey::name_of(machine)).is_empty())
            .collect();
        Self {
            busy: survey.cores_busy(),
            memory: sum(survey::memory),
            held: sum(survey::disk).map(|(held, _)| held),
            short: reached.iter().filter(|machine| disk_short(machine)).count(),
            in_hand: survey::in_hand_among(reached.iter().copied()),
            traffic: traffic::among(reached.iter().copied()),
            idle,
            reached,
        }
    }

    /// "146 of 400 cores", or "…" while a machine is unmeasured.
    fn busy_of(&self, spoken: &Spoken, key: &str) -> String {
        let Some((busy, _, cores)) = self.busy else {
            return spoken.unread();
        };
        let cores = usize::try_from(cores).unwrap_or(usize::MAX);
        let (busy, cores) = (spoken.figure(busy), spoken.whole(cores));
        spoken.say(key, &[("busy", &busy), ("cores", &cores)])
    }

    /// "1.40 TB held", or "…" while a machine's disk is unmeasured.
    fn held_said(&self, spoken: &Spoken) -> String {
        let Some(held) = self.held else {
            return spoken.unread();
        };
        spoken.say("agents:footprint/held", &[("size", &spoken.bytes(held))])
    }
}

/// Whether a machine's disk is nearly full, as its guard bands it.
fn disk_short(machine: &Value) -> bool {
    matches!(
        machine["disk_band"].as_str(),
        Some("nearly-full" | "critically-full")
    )
}

/// Footprint at a glance, as Agents' top says it: the cores busy and
/// the disk held, with the busy share's last readings, and the traffic
/// a day last, where a machine says any.
#[must_use]
pub fn glance(survey: &Survey) -> Glance {
    glance_of(survey, &Whole::of(survey))
}

fn glance_of(survey: &Survey, whole: &Whole) -> Glance {
    let spoken = survey.spoken;
    let cores = whole.busy.map_or_else(
        || spoken.unread(),
        |(busy, ..)| spoken.say("agents:footprint/cores", &[("count", &spoken.figure(busy))]),
    );
    let carried = whole
        .traffic
        .map(|a_day| kept(traffic::said(spoken, Some(a_day)), 1));
    Glance {
        side: [kept(cores, 3), kept(whole.held_said(spoken), 2)]
            .into_iter()
            .chain(carried)
            .collect(),
        // No line of readings from before beside a figure unread now.
        graph: whole.busy.and_then(|_| spark(survey.busy_shares)),
        hue: None,
    }
}

/// The busy share of the whole's processors over its last readings, the
/// newest last, as a spark; none before there are two to draw.
fn spark(readings: &[f64]) -> Option<Value> {
    if readings.len() < 2 {
        return None;
    }
    let from = readings.len().saturating_sub(READINGS);
    let values: Vec<f64> = readings[from..]
        .iter()
        .map(|share| (share.clamp(0.0, 1.0) * 100.0).round() / 100.0)
        .collect();
    let warn = readings
        .last()
        .is_some_and(|last| *last >= page::BAR_WARNS_AT);
    Some(json!({"shape": "spark", "values": values, "warn": warn}))
}

/// Footprint: its headline and its rows.
#[must_use]
pub fn place(survey: &Survey) -> Made {
    let whole = Whole::of(survey);
    let mut rows = processors(survey, &whole);
    rows.extend(memory(survey, &whole));
    rows.extend(disk(survey, &whole));
    rows.extend(rest(survey, &whole));
    let node = named(survey.spoken, "node");
    rows.extend(node_cost::part(survey, &whole.reached, node));
    let rows = rows.into_iter().map(Row::made).collect();
    page::headed(PLACE, &glance_of(survey, &whole), rows)
}

/// One of Footprint's parts, named and marked by its thing of the
/// vocabulary: what is measured of machines in their hue, and the door
/// to the cells in the agents'.
fn named(spoken: &Spoken, id: &str) -> Row {
    let (thing, hue) = match id {
        "holds" => ("holds-disk", page::MACHINE),
        "by-cell" => (id, page::PROGRAM),
        _ => (id, page::MACHINE),
    };
    page::marked_part(
        spoken,
        PLACE,
        id,
        (&format!("agents:footprint:{thing}"), hue),
    )
}

/// The machines that take the most of something, each a figure under the
/// part that sums it, by what `taken` says of it and ordered by `weight`.
fn most<W: PartialOrd + Default>(
    (survey, whole): (&Survey, &Whole<'_>),
    parent: &str,
    weight: impl Fn(&Value) -> Option<W>,
    taken: impl Fn(&Value) -> Option<(String, f64)>,
) -> Vec<Row> {
    let mut weighed: Vec<(W, &Value)> = whole
        .reached
        .iter()
        .filter_map(|machine| Some((weight(machine)?, *machine)))
        .filter(|(weight, _)| *weight > W::default())
        .collect();
    weighed.sort_by(|one, other| {
        let by_weight = other.0.partial_cmp(&one.0);
        by_weight
            .unwrap_or(std::cmp::Ordering::Equal)
            .then_with(|| survey::name_of(one.1).cmp(survey::name_of(other.1)))
    });
    let key = ready::key(PLACE, parent);
    weighed
        .into_iter()
        .take(MOST_NAMED)
        .filter_map(|(_, machine)| {
            let (value, share) = taken(machine)?;
            // Keyed by its whole name and said as its node calls it.
            let name = survey::name_of(machine);
            let id = format!("{parent}:machine:{name}");
            let row = figure(PLACE, &id, survey.called(name), &value).under(&key);
            let found = survey.found_by(name).map(Value::from);
            Some(
                row.with("graph", page::bar(share))
                    .with_some("keywords", found),
            )
        })
        .collect()
}

fn processors(survey: &Survey, whole: &Whole) -> Vec<Row> {
    let spoken = survey.spoken;
    let busy = kept(whole.busy_of(spoken, "agents:footprint/busy"), 2);
    let share = whole.busy.map(|(_, share, _)| share);
    let side = [
        Some(busy),
        share.map(|share| kept(spoken.percent(share), 1)),
    ];
    // Unread, it draws nothing: its readings are from before the
    // machine that says no measure now.
    let graph = share.map(|share| spark(survey.busy_shares).unwrap_or_else(|| page::bar(share)));
    let row = named(spoken, "processors")
        .side(side.into_iter().flatten().collect())
        .with_some("graph", graph);
    let taken = |machine: &Value| {
        let said = busy_said(spoken, machine, None)?;
        Some((said["said"].as_str()?.to_owned(), survey::busy(machine)?))
    };
    let mut rows = vec![row];
    rows.extend(most(
        (survey, whole),
        "processors",
        survey::busy_cores,
        taken,
    ));
    rows
}

/// "71.0 GB of 384 GB", and that share.
fn of_bytes(spoken: &Spoken, (part, all): (u64, u64)) -> (String, f64) {
    let (used, whole) = (spoken.bytes(part), spoken.bytes(all));
    let of = spoken.say("agents:footprint/of", &[("used", &used), ("all", &whole)]);
    (of, share(part, all))
}

fn memory(survey: &Survey, whole: &Whole) -> Vec<Row> {
    let spoken = survey.spoken;
    let (of, bar) = whole.memory.map_or_else(
        || (spoken.unread(), None),
        |memory| {
            let (of, share) = of_bytes(spoken, memory);
            (of, Some(page::bar(share)))
        },
    );
    let row = named(spoken, "memory")
        .side(vec![said(of)])
        .with_some("graph", bar);
    let used = |machine: &Value| Some(survey::memory(machine)?.0);
    let taken = |machine: &Value| Some(of_bytes(spoken, survey::memory(machine)?));
    let mut rows = vec![row];
    rows.extend(most((survey, whole), "memory", used, taken));
    rows
}

/// "62% of 2.00 TB", and that share.
fn disk_of(spoken: &Spoken, machine: &Value) -> Option<(String, f64)> {
    let (held, total) = survey::disk(machine)?;
    let held = share(held, total);
    let (share, all) = (spoken.hundred(held), spoken.bytes(total));
    let of = spoken.say(
        "agents:footprint/shareOf",
        &[("share", &share), ("all", &all)],
    );
    Some((of, held))
}

fn disk(survey: &Survey, whole: &Whole) -> Vec<Row> {
    let spoken = survey.spoken;
    let short = if whole.short == 0 {
        kept(spoken.word("agents:footprint/noneShort"), 1)
    } else {
        hued(spoken.count("short", whole.short), "warning", Some(1))
    };
    let mut side = vec![kept(whole.held_said(spoken), 2), short];
    let loose = survey.rent.and_then(|rent| {
        // Short of a disk's kind the whole is marked, and which
        // figure it left short isn't said: a floor then, here too.
        let said = if rent.unpriced() {
            rent::at_least
        } else {
            rent::an_hour
        };
        said(spoken, rent.loose()?)
    });
    side.extend(
        loose.map(|rate| kept(spoken.say("agents:footprint/loose", &[("rate", &rate)]), 0)),
    );
    let row = named(spoken, "disk").side(side);
    // The fullest first, since a disk is short by its share, not its size.
    let fullness = |machine: &Value| {
        let (held, total) = survey::disk(machine)?;
        Some(share(held, total))
    };
    let taken = |machine: &Value| disk_of(spoken, machine);
    let mut rows = vec![row];
    rows.extend(most((survey, whole), "disk", fullness, taken));
    rows
}

/// Traffic, Queue, Idle and the three doors.
fn rest(survey: &Survey, whole: &Whole) -> Vec<Row> {
    let spoken = survey.spoken;
    let none = || vec![said(spoken.word("agents/none"))];
    let count = |key: &str, count: u64, keep: u8| {
        let count = usize::try_from(count).unwrap_or(usize::MAX);
        (count > 0).then(|| kept(spoken.say(key, &[("count", &spoken.whole(count))]), keep))
    };
    let in_hand = whole.in_hand.map_or_else(
        || vec![said(spoken.unread())],
        |(running, waiting)| {
            let counts = [
                count("agents/runningCount", running, 2),
                count("agents/waitingCount", waiting, 1),
            ];
            let in_hand: Vec<Value> = counts.into_iter().flatten().collect();
            if in_hand.is_empty() { none() } else { in_hand }
        },
    );
    let idle = if whole.idle.is_empty() {
        none()
    } else {
        let cores: u64 = whole
            .idle
            .iter()
            .map(|machine| survey::cores(machine))
            .sum();
        vec![
            kept(spoken.count("machines", whole.idle.len()), 2),
            kept(cores_said(spoken, cores), 1),
        ]
    };
    let door = |id: &str, to: &str| {
        named(spoken, id)
            .side(Vec::new())
            .acts(vec![page::step_to(to)])
    };
    let machines = ready::named(&[PLACE, "machines"]);
    let holds = ready::named(&[PLACE, "disk"]);
    vec![
        // Nothing stands under it, so it steps nowhere.
        named(spoken, "traffic")
            .side(vec![said(traffic::said(spoken, whole.traffic))])
            .acts(Vec::new()),
        named(spoken, "queue")
            .side(in_hand)
            .acts(vec![page::step_to("queue")]),
        named(spoken, "idle")
            .side(idle)
            .acts(vec![page::step_to("machines/idle")]),
        door("by-machine", &machines),
        door("by-cell", "lens/heaviest"),
        door("holds", &holds),
    ]
}

/// A machine's row in a list of what each takes, said as its node
/// calls it and still found by its whole name.
pub(crate) fn taking(survey: &Survey, place: &str, machine: &Value, side: Vec<Value>) -> Row {
    let spoken = survey.spoken;
    let name = survey::name_of(machine);
    let to = ready::named(&["machine", name]);
    Row::new(
        place,
        &format!("machine:{name}"),
        "machine",
        survey.called(name),
    )
    .with("thing", format!("machine:{name}"))
    .with_some("keywords", survey.found_by(name).map(Value::from))
    .marked(
        spoken.glyph("agents:machines").unwrap_or_default(),
        page::MACHINE,
    )
    .side(side)
    .acts(vec![page::step_to(&to)])
}

/// What each machine takes (`footprint/machines`): every machine the
/// node reaches, the one with the most processors busy first, by its
/// busy share, its memory and how full its disk is.
#[must_use]
pub fn machines(survey: &Survey) -> Made {
    let spoken = survey.spoken;
    let place = ready::named(&[PLACE, "machines"]);
    let whole = Whole::of(survey);
    let busy = |machine: &Value| survey::busy_cores(machine).unwrap_or(0.0);
    let mut reached = whole.reached.clone();
    reached.sort_by(|one, other| {
        let by_busy = busy(other).partial_cmp(&busy(one));
        by_busy
            .unwrap_or(std::cmp::Ordering::Equal)
            .then_with(|| survey::name_of(one).cmp(survey::name_of(other)))
    });
    let rows = reached
        .into_iter()
        .map(|machine| {
            let memory = survey::memory(machine).map(|memory| of_bytes(spoken, memory).0);
            let disk = survey::disk(machine).map(|(held, total)| {
                let held = spoken.hundred(share(held, total));
                spoken.say("agents:footprint/disk", &[("share", &held)])
            });
            let side = [
                busy_said(spoken, machine, Some(3)),
                memory.map(|memory| kept(memory, 2)),
                disk.map(|disk| kept(disk, 1)),
            ];
            let bar = survey::busy(machine).unwrap_or(0.0);
            let side = side.into_iter().flatten().collect();
            let row = taking(survey, &place, machine, side);
            row.with("graph", page::bar(bar)).made()
        })
        .collect();
    Made {
        rows: page::bounded(&place, rows, spoken),
        beside: Vec::new(),
    }
}

/// What holds disk (`footprint/disk`): every machine the node reaches
/// whose disk it measures, the fullest first, by how much it holds of
/// its size and, where its guard says it is filling, that. What on each
/// holds the most of it (its trees, its store, its logs) is said last,
/// where its node says it (`machine_uses.rs`), and the unread mark
/// where its node says none.
#[must_use]
pub fn holds(survey: &Survey) -> Made {
    let spoken = survey.spoken;
    let place = ready::named(&[PLACE, "disk"]);
    let whole = Whole::of(survey);
    let mut measured: Vec<(f64, &Value, (u64, u64))> = whole
        .reached
        .iter()
        .filter_map(|machine| {
            let disk = survey::disk(machine)?;
            Some((share(disk.0, disk.1), *machine, disk))
        })
        .collect();
    measured.sort_by(|one, other| {
        let by_share = other.0.partial_cmp(&one.0);
        by_share
            .unwrap_or(std::cmp::Ordering::Equal)
            .then_with(|| survey::name_of(one.1).cmp(survey::name_of(other.1)))
    });
    let rows = measured
        .into_iter()
        .map(|(held, machine, disk)| {
            let mut side = vec![kept(of_bytes(spoken, disk).0, 2)];
            let band = machine["disk_band"].as_str().unwrap_or("healthy");
            if band != "healthy" {
                let hue = if disk_short(machine) {
                    "alert"
                } else {
                    "warning"
                };
                let filling = spoken.word(&format!("machine:disk/{band}"));
                side.insert(0, hued(filling, hue, Some(3)));
            }
            // What holds the most of it, as its node last said it.
            let uses = crate::machine_uses::DiskUses::said(machine);
            let most = uses.and_then(|uses| uses.most(spoken));
            side.push(kept(most.unwrap_or_else(|| spoken.unread()), 1));
            let row = taking(survey, &place, machine, side);
            row.with("graph", page::bar(held)).made()
        })
        .collect();
    Made {
        rows: page::bounded(&place, rows, spoken),
        beside: Vec::new(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rent::Rent;
    use crate::survey::fixture::{NOW, Read};

    fn row<'a>(place: &'a Made, id: &str) -> &'a Value {
        let key = format!("row:footprint:{id}");
        let found = place.rows.iter().find(|row| row["key"] == key.as_str());
        found.unwrap_or_else(|| panic!("Footprint holds {key}"))
    }

    #[test]
    fn a_sum_is_over_the_machines_the_node_reaches_now() {
        let read = Read::new();
        let survey = read.survey();
        let made = place(&survey);
        assert_eq!(
            row(&made, "memory")["side"],
            json!([{"said": "212 GB of 1.17 TB"}]),
            "skiff's and dory's last measures are none of what is taken now"
        );
        assert_eq!(
            row(&made, "disk")["side"][0],
            json!({"said": "1.40 TB held", "keep": 2})
        );
        let mut tern = survey.machine("tern").expect("tern is listed").clone();
        tern["room"] = Value::Null;
        tern["cpu"]["busy"] = Value::Null;
        let machines = survey.machines.iter();
        let machines = machines.map(|one| if one["name"] == "tern" { &tern } else { *one });
        let unmeasured = Survey {
            machines: machines.collect(),
            ..read.survey()
        };
        let queue = row(&made, "queue")["side"].clone();
        let made = place(&unmeasured);
        assert_eq!(
            row(&made, "memory")["side"],
            json!([{"said": "\u{2026}"}]),
            "a sum short of a machine the node reaches is not said as the whole"
        );
        assert_eq!(
            row(&made, "processors")["side"],
            json!([{"said": "\u{2026}", "keep": 2}]),
            "nor are the processors busy"
        );
        assert_eq!(
            (
                &row(&made, "processors")["graph"],
                &made.beside[0]["head"]["graph"]
            ),
            (&Value::Null, &Value::Null),
            "nor is a line of readings from before drawn beside a figure unread"
        );
        assert_eq!(
            row(&made, "queue")["side"],
            queue,
            "the queues the node read are summed though tern keeps none"
        );
        assert_eq!(
            row(&made, "disk")["side"][0],
            json!({"said": "1.40 TB held", "keep": 2}),
            "what every machine measured is still said"
        );
    }

    #[test]
    fn with_one_reading_processors_draws_a_bar_and_with_many_the_last_twenty() {
        let read = Read::new();
        let survey = Survey {
            busy_shares: &[0.37],
            ..read.survey()
        };
        assert_eq!(
            row(&place(&survey), "processors")["graph"],
            json!({"shape": "bar", "values": [0.37], "warn": false}),
            "one reading is no line"
        );
        let readings: Vec<f64> = (0..30).map(|at| f64::from(at) / 30.0).collect();
        let survey = Survey {
            busy_shares: &readings,
            ..read.survey()
        };
        let made = place(&survey);
        let graph = &row(&made, "processors")["graph"];
        let values = graph["values"].as_array().expect("its readings");
        assert_eq!(values.len(), READINGS);
        assert_eq!(values[19], json!(0.97), "the newest last, to a hundredth");
        assert_eq!(graph["warn"], json!(true), "the newest is past 95%");
    }

    #[test]
    fn a_disk_nearly_full_is_counted_short_and_named_first() {
        let read = Read::new();
        let survey = read.survey();
        let mut tern = survey.machine("tern").expect("tern is listed").clone();
        tern["disk_band"] = json!("nearly-full");
        tern["disk_free"] = json!(100_000_000_000_u64);
        let machines: Vec<&Value> = survey
            .machines
            .iter()
            .map(|machine| {
                if machine["name"] == "tern" {
                    &tern
                } else {
                    *machine
                }
            })
            .collect();
        let survey = Survey {
            machines,
            ..read.survey()
        };
        let made = place(&survey);
        assert_eq!(
            row(&made, "disk")["side"][1],
            json!({"said": "1 short", "hue": "warning", "keep": 1})
        );
        assert_eq!(
            row(&made, "disk:machine:tern")["side"],
            json!([{"said": "95% of 2.00 TB"}]),
            "the fullest disk is named first under Disk"
        );
        let held = holds(&survey);
        assert_eq!(
            (&held.rows[0]["name"], &held.rows[0]["keywords"]),
            (&json!("petrel"), &json!("tern")),
            "named as its node calls it, and still found by its whole name"
        );
        assert_eq!(
            held.rows[0]["side"],
            json!([
                {"said": "nearly full", "hue": "alert", "keep": 3},
                {"said": "1.90 TB of 2.00 TB", "keep": 2},
                {"said": "\u{2026}", "keep": 1},
            ]),
            "a machine whose node says nothing of what holds its disk says the mark"
        );
    }

    #[test]
    fn disk_says_last_what_the_disks_no_machine_uses_cost_where_they_cost_anything() {
        let read = Read::new();
        assert_eq!(
            row(&place(&read.survey()), "disk")["side"],
            json!([
                {"said": "1.40 TB held", "keep": 2},
                {"said": "none short", "keep": 1},
                {"said": "loose disks about $0.80 an hour", "keep": 0},
            ]),
            "they hold nothing of his and are paid for, said last and first to give way"
        );
        let mut spend = read.spend().clone();
        spend["rent"]["unpriced"] = json!(true);
        let short = Survey {
            rent: Rent::read(Some(&spend), NOW),
            ..read.survey()
        };
        assert_eq!(
            row(&place(&short), "disk")["side"][2],
            json!({"said": "loose disks about $0.80+ an hour", "keep": 0}),
            "where spend-watch marks the whole short, a floor"
        );
        spend["rent"]["loose"] = json!(0.0);
        let none = Survey {
            rent: Rent::read(Some(&spend), NOW),
            ..read.survey()
        };
        assert_eq!(
            row(&place(&none), "disk")["side"],
            json!([{"said": "1.40 TB held", "keep": 2}, {"said": "none short", "keep": 1}]),
            "no loose disk is no line, never one of nothing"
        );
        let unread = Survey {
            rent: None,
            ..read.survey()
        };
        assert_eq!(
            row(&place(&unread), "disk")["side"]
                .as_array()
                .map(Vec::len),
            Some(2),
            "and where no rent is read nothing is said of them"
        );
    }

    #[test]
    fn by_machine_lists_the_reached_machines_the_busiest_first() {
        let read = Read::new();
        let made = machines(&read.survey());
        let names: Vec<&str> = made
            .rows
            .iter()
            .map(|row| row["name"].as_str().unwrap_or_default())
            .collect();
        assert_eq!(
            names,
            ["heron", "osprey", "petrel", "harbour", "lighthouse"],
            "each by the name its node calls it, tern as petrel"
        );
        assert_eq!(
            made.rows[0]["side"],
            json!([
                {"said": "100% of 96 cores", "hue": "warning", "keep": 3},
                {"said": "71.0 GB of 384 GB", "keep": 2},
                {"said": "disk 62%", "keep": 1},
            ])
        );
        assert_eq!(
            made.rows[0]["key"],
            json!("row:footprint/machines:machine:heron")
        );
        assert_eq!(
            made.rows[0]["acts"],
            json!([{"key": "verb:more", "step": "rows", "to": "machine/heron"}])
        );
    }

    #[test]
    fn a_realm_of_no_machine_says_nothing_it_wasnt_told() {
        let read = Read::new();
        let survey = Survey {
            machines: Vec::new(),
            cells: &[],
            ..read.survey()
        };
        let made = place(&survey);
        let unread = json!({"said": "\u{2026}"});
        assert_eq!(row(&made, "processors")["side"][0]["said"], unread["said"]);
        assert_eq!(
            row(&made, "processors")["graph"],
            Value::Null,
            "no bar of nothing"
        );
        assert_eq!(row(&made, "memory")["side"], json!([unread]));
        assert_eq!(row(&made, "disk")["side"][0]["said"], unread["said"]);
        assert_eq!(
            made.beside[0]["head"]["said"],
            json!("\u{2026} \u{b7} \u{2026}"),
            "nothing measured is not said as nothing taken"
        );
        assert_eq!(
            row(&made, "queue")["side"],
            json!([unread]),
            "no queue read is not no work in hand"
        );
        assert_eq!(row(&made, "idle")["side"], json!([{"said": "none"}]));
        assert_eq!(row(&made, "node")["side"], json!([unread]));
        assert_eq!(made.rows.len(), 10, "the ten parts hold their place");
        assert_eq!(machines(&survey).rows, Vec::<Value>::new());
    }
}
