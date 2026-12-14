//! One machine's page (the place `machine/<name>`): the parts that apply
//! to a machine in the one order (Cells, Networks, Machines, Spend,
//! Footprint, Health, Landed), each a row whose figures stand under it,
//! then what names it, then its acts. Its cells are a lens, another
//! module's place; the networks it feeds and the machines it links to are
//! lists as long as the realm, so each is a place of its own
//! (`machine/<name>/networks`, `machine/<name>/machines`) and the page
//! itself stays small.
//!
//! A figure with no source yet says "…" and holds its place: traffic,
//! what holds its disk, the agents' slice of a machine other than this
//! one, and its rent until spend-watch serves one.

use ready_rows::money::dollars;
use ready_rows::time::{Form, at};
use serde_json::{Value, json};

use crate::machines_place::{self, busy_said, listed, short};
use crate::networks_place;
use crate::page::{self, Row, figure, hued, kept, part, said};
use crate::ready::{self, Made};
use crate::spoken::Spoken;
use crate::standing::Standing;
use crate::survey::{self, Cell, Survey, share};

/// The commit a machine runs, as short as a person reads one.
const SHORT_COMMIT: usize = 7;

/// What a machine's drawer is keyed by, before its name.
pub const DRAWER: &str = "drawer:machine:";

/// A machine's page, or none where the node lists no such machine.
#[must_use]
pub fn place(survey: &Survey, name: &str) -> Option<Made> {
    let page = Page::of(survey, name)?;
    let mut rows = vec![page.cells(), page.networks(), page.machines(), page.spend()];
    rows.extend(page.spent());
    rows.extend(page.footprint());
    rows.extend(page.health());
    rows.push(page.landed());
    rows.extend(page.names());
    rows.extend(page.acts());
    let side = machines_place::side_of(survey, page.machine);
    Some(Made {
        rows: rows.into_iter().map(Row::made).collect(),
        beside: vec![page::named_head(&page.place, page.name, &side)],
    })
}

/// A machine's drawer (`drawer:machine:<name>`): its page at a glance,
/// under the realm it is of, `realm`, where that has a name.
#[must_use]
pub fn drawer(survey: &Survey, name: &str, realm: &str) -> Option<Value> {
    let page = Page::of(survey, name)?;
    let eyebrow = if realm.is_empty() {
        String::new()
    } else {
        survey.spoken.say("machines/on", &[("realm", realm)])
    };
    let key = format!("{DRAWER}{}", page.name);
    let made = place(survey, name)?;
    Some(page::drawer(&key, page.name, &eyebrow, &made))
}

/// The networks a machine's cells are in (`machine/<name>/networks`).
#[must_use]
pub fn networks(survey: &Survey, name: &str) -> Option<Made> {
    let page = Page::of(survey, name)?;
    let place = ready::named(&["machine", name, "networks"]);
    Some(Made {
        rows: networks_place::listed(survey, &place, page.feeds()),
        beside: Vec::new(),
    })
}

/// The machines a machine links to (`machine/<name>/machines`), each as
/// Machines lists it, so one out of reach says so: that link is down.
#[must_use]
pub fn machines(survey: &Survey, name: &str) -> Option<Made> {
    let page = Page::of(survey, name)?;
    let place = ready::named(&["machine", name, "machines"]);
    Some(Made {
        rows: listed(survey, &place, &page.links()),
        beside: Vec::new(),
    })
}

/// One machine, with what its page is made from.
struct Page<'s, 'a> {
    survey: &'s Survey<'a>,
    spoken: &'a Spoken,
    machine: &'a Value,
    name: &'a str,
    place: String,
    cells: Vec<&'a Cell<'a>>,
}

impl<'s, 'a> Page<'s, 'a> {
    fn of(survey: &'s Survey<'a>, name: &str) -> Option<Self> {
        let machine = survey.machine(name)?;
        Some(Self {
            survey,
            spoken: survey.spoken,
            machine,
            name: survey::name_of(machine),
            place: ready::named(&["machine", name]),
            cells: survey.held_by(name),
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
        let spoken = self.spoken;
        let tally = survey::tally(&self.cells);
        let moving = tally.count(Standing::Moving);
        let side = if tally.live() == 0 {
            self.none()
        } else {
            let mut side = vec![kept(spoken.count("cells", tally.live()), 1)];
            // What is wrong is said after the count and kept longest.
            let wrong = [(Standing::Needs, 3), (Standing::Stuck, 2)];
            side.extend(wrong.into_iter().filter_map(|(stands, keep)| {
                let said = tally.counted(stands, self.survey.words)?;
                Some(hued(said, stands.hue()?, Some(keep)))
            }));
            side.extend((moving > 0).then(|| kept(spoken.count("moving", moving), 2)));
            side
        };
        let lens = ready::named(&["lens", "machine", self.name]);
        self.part("cells")
            .side(side)
            .with_some("graph", survey::strip(&tally))
            .acts(vec![page::step_to(&lens)])
    }

    /// The listed networks its cells are in.
    fn feeds(&self) -> Vec<&'a Value> {
        let listed = self.survey.listed().into_iter();
        listed
            .filter(|network| {
                let cells = self.survey.cells_of(network);
                cells.iter().any(|cell| cell.machine == self.name)
            })
            .collect()
    }

    fn networks(&self) -> Row {
        let feeds = self.feeds().len();
        let side = if feeds == 0 {
            self.none()
        } else {
            let count = self.spoken.whole(feeds);
            vec![said(
                self.spoken
                    .say("agents:networks/feeds", &[("count", &count)]),
            )]
        };
        let to = ready::named(&["machine", self.name, "networks"]);
        self.part("networks")
            .side(side)
            .acts(vec![page::step_to(&to)])
    }

    /// The machines it links to, by name.
    fn links(&self) -> Vec<&'a str> {
        let links = self.machine["links"].as_array();
        links
            .into_iter()
            .flatten()
            .filter_map(Value::as_str)
            .collect()
    }

    fn machines(&self) -> Row {
        let spoken = self.spoken;
        let links = self.links();
        let down = links
            .iter()
            .filter(|link| !self.survey.machine(link).is_some_and(survey::reached))
            .count();
        let side = if links.is_empty() {
            self.none()
        } else {
            let count = spoken.whole(links.len());
            let mut side = vec![kept(
                spoken.say("agents:machines/linksTo", &[("count", &count)]),
                2,
            )];
            if down > 0 {
                let count = spoken.whole(down);
                side.push(hued(
                    spoken.say("agents:machines/down", &[("count", &count)]),
                    "muted",
                    Some(1),
                ));
            }
            side
        };
        let to = ready::named(&["machine", self.name, "machines"]);
        self.part("machines")
            .side(side)
            .acts(vec![page::step_to(&to)])
    }

    /// What its cells spent today, where any did.
    fn cells_spent(&self) -> Option<String> {
        let each = self.cells.iter();
        let spent: f64 = each
            .filter_map(|cell| (self.survey.spent)(cell.session))
            .map(|(dollars, _)| dollars)
            .sum();
        (spent >= 0.005).then(|| dollars(spent))
    }

    /// What it is rented for, by the hour and today: none for a machine
    /// of Joel's own, and "…" for one lent whose rent spend-watch doesn't
    /// say yet.
    fn rent(&self) -> Option<(String, Option<String>)> {
        let spoken = self.spoken;
        match (self.survey.rent)(self.name) {
            Some(rent) => Some((
                spoken.say("agents:spend/anHour", &[("rate", &dollars(rent.rate))]),
                Some(dollars(rent.today)),
            )),
            None if survey::lent(self.machine) => Some((spoken.unread(), None)),
            None => None,
        }
    }

    fn spend(&self) -> Row {
        let spoken = self.spoken;
        let mut side = Vec::new();
        if let Some((rate, today)) = self.rent() {
            side.push(kept(rate, 3));
            side.extend(
                today.map(|today| kept(spoken.say("agents/today", &[("spent", &today)]), 2)),
            );
        }
        if let Some(spent) = self.cells_spent() {
            side.push(kept(
                spoken.say("agents:spend/itsCells", &[("spent", &spent)]),
                1,
            ));
        }
        if side.is_empty() {
            side = self.none();
        }
        self.part("spend").side(side)
    }

    /// AI Spend's figures: the costliest of its cells, each by what it
    /// spent today.
    fn spent(&self) -> Vec<Row> {
        page::spenders(&self.place, &self.survey.costliest(&self.cells))
    }

    /// What it uses of its memory, "71.0 GB of 384 GB", and that share.
    fn memory(&self) -> Option<(String, f64)> {
        let (used, total) = survey::memory(self.machine)?;
        let spoken = self.spoken;
        let (used_said, all) = (spoken.bytes(used), spoken.bytes(total));
        let of = spoken.say(
            "agents:footprint/of",
            &[("used", &used_said), ("all", &all)],
        );
        Some((of, share(used, total)))
    }

    /// How full its disk is, and its size.
    fn disk(&self) -> Option<(f64, u64)> {
        let (held, total) = survey::disk(self.machine)?;
        Some((share(held, total), total))
    }

    fn footprint(&self) -> Vec<Row> {
        let spoken = self.spoken;
        let machine = self.machine;
        let busy = survey::busy(machine);
        let memory = self.memory();
        let disk = self.disk();
        let mut side: Vec<Value> = busy_said(spoken, machine, Some(3)).into_iter().collect();
        side.extend(memory.iter().map(|(of, _)| kept(of.clone(), 2)));
        side.extend(disk.map(|(held, _)| {
            let share = spoken.hundred(held);
            kept(spoken.say("agents:footprint/disk", &[("share", &share)]), 1)
        }));
        if side.is_empty() {
            side = self.none();
        }
        let whole = self
            .part("footprint")
            .side(side)
            .with_some("graph", busy.map(page::bar));
        let name = |id: &str| spoken.name(&format!("agents:footprint:{id}"));
        let unread = || spoken.unread();
        let mut rows = vec![whole];
        if let Some(busy_said) = busy_said(spoken, machine, None) {
            let value = busy_said["said"].as_str().unwrap_or_default();
            let row = self
                .under("footprint", "processor", &name("processor"), value)
                .side(vec![busy_said.clone()])
                .with_some("graph", busy.map(page::bar));
            rows.push(row);
        }
        if let Some((of, share)) = memory {
            let row = self.under("footprint", "memory", &name("memory"), &of);
            rows.push(row.with("graph", page::bar(share)));
        }
        if let Some((held, total)) = disk {
            let (share, all) = (spoken.hundred(held), spoken.bytes(total));
            let of = spoken.say(
                "agents:footprint/shareOf",
                &[("share", &share), ("all", &all)],
            );
            let row = self.under("footprint", "disk", &name("disk"), &of);
            rows.push(row.with("graph", page::bar(held)));
        }
        let slice = self
            .survey
            .slices
            .get(self.name)
            .map_or_else(unread, |hold| {
                let (cores, memory) = (spoken.figure(hold.cores), spoken.bytes(hold.memory));
                spoken.say(
                    "agents:footprint/slice",
                    &[("cores", &cores), ("memory", &memory)],
                )
            });
        let heavy = survey::in_hand(machine).map_or_else(unread, |hand| heavy(spoken, hand));
        for (limit, value) in pressures(spoken, machine) {
            let (id, fact) = (
                format!("pressure:{limit}"),
                format!("machines:pressure:{limit}"),
            );
            rows.push(self.under("footprint", &id, &spoken.name(&fact), &value));
        }
        let rest = [
            ("slice", "slice", slice),
            ("traffic", "traffic", unread()),
            ("queue", "queue", heavy),
            ("holds", "holds-disk", unread()),
        ];
        let rest = rest.iter();
        rows.extend(
            rest.map(|(id, thing, value)| self.under("footprint", id, &name(thing), value)),
        );
        rows
    }

    fn health(&self) -> Vec<Row> {
        let spoken = self.spoken;
        let machine = self.machine;
        let lost = !survey::reached(machine);
        let (side, hue) = if lost {
            let hue = if self.cells.is_empty() {
                "muted"
            } else {
                "alert"
            };
            let state = spoken.word("machines/unreachable");
            (vec![hued(state, hue, None)], hue)
        } else if let Some(short) = short(spoken, machine) {
            (vec![hued(short, "warning", None)], "warning")
        } else {
            (vec![said(spoken.word("machines/ready"))], page::PROGRAM)
        };
        let mark = (hue != page::PROGRAM).then(|| Value::from(page::CAUTION));
        let health = self.part("health").side(side).with("hue", hue);
        let mut rows = vec![health.with_some("glyph", mark)];
        let key = ready::key(&self.place, "health");
        let timed = |id: &str, said_first: Option<String>, time: Value| {
            let name = spoken.name(&format!("machines:{id}"));
            let row = page::moment(&self.place, &format!("health:{id}"), &name, &time);
            let side: Vec<Value> = said_first.map(said).into_iter().chain([time]).collect();
            row.side(side).under(&key)
        };
        if let Some(measured) = survey::measured(machine) {
            rows.push(timed("measured", None, at(measured, Form::Moment)));
        }
        let updated = &machine["updated"];
        if let Some(when) = crate::clock::ms_of(&updated["at"]) {
            let step = updated["step"].as_str().map(str::to_owned);
            rows.push(timed("step", step, at(when, Form::Moment)));
        }
        let commits = [
            ("commit", &updated["commit"]),
            ("core", &updated["followed"]["core"]),
        ];
        for (id, commit) in commits {
            let short: String = commit
                .as_str()
                .unwrap_or_default()
                .chars()
                .take(SHORT_COMMIT)
                .collect();
            if !short.is_empty() {
                let name = spoken.name(&format!("machines:{id}"));
                rows.push(self.under("health", id, &name, &short));
            }
        }
        rows
    }

    fn landed(&self) -> Row {
        let landed: usize = self
            .cells
            .iter()
            .map(|cell| (self.survey.landed)(cell.address))
            .sum();
        let side = if landed == 0 {
            self.none()
        } else {
            let count = self.spoken.whole(landed);
            vec![said(
                self.spoken.say("agents/todayCount", &[("count", &count)]),
            )]
        };
        // Its landings are Landed's to list; nothing stands under this row.
        self.part("landed").side(side).acts(Vec::new())
    }

    /// What names it: its name whole and its system.
    fn names(&self) -> Vec<Row> {
        let spoken = self.spoken;
        let text = |field: &str| self.machine[field].as_str().unwrap_or_default().to_owned();
        let name = figure(&self.place, "name", &spoken.name("agents:name"), self.name)
            .after_a_gap()
            .with("identifies", true);
        let system = Spoken::dotted(&[text("os"), text("arch")]);
        let system_name = spoken.name("machines:system");
        let system =
            (!system.is_empty()).then(|| figure(&self.place, "system", &system_name, &system));
        std::iter::once(name).chain(system).collect()
    }

    /// Its acts as Machines has them: starting a session there and
    /// updating it while the node reaches it, and copying its name last.
    /// The shell does the first two itself, so each ask says only what
    /// is asked and of which machine. An update can't be taken back, so
    /// it asks first (`sure`), as it does today.
    fn acts(&self) -> Vec<Row> {
        let asked = |ask: &str| json!({"ask": {"ask": ask, "machine": self.name}});
        let reached = survey::reached(self.machine);
        let acts = [
            ("start", reached.then(|| asked("start"))),
            ("update", reached.then(|| asked("update"))),
            ("copy-name", Some(json!({"copy": self.name}))),
        ];
        let acts = acts.into_iter().filter_map(|(id, does)| Some((id, does?)));
        acts.enumerate()
            .map(|(at, (id, does))| {
                let verb = format!("verb:machines:{id}");
                let act = page::act(self.spoken, &self.place, id, (&verb, does));
                let act = if id == "update" {
                    act.with("sure", true)
                } else {
                    act
                };
                if at == 0 { act.after_a_gap() } else { act }
            })
            .collect()
    }
}

/// The heavy work a machine has in hand: "1 running · 2 waiting", or
/// none.
#[must_use]
pub fn heavy(spoken: &Spoken, (running, waiting): (u64, u64)) -> String {
    let said = |key: &str, count: u64| {
        let count = usize::try_from(count).unwrap_or(usize::MAX);
        (count > 0).then(|| spoken.say(key, &[("count", &spoken.whole(count))]))
    };
    let counts = [
        said("agents/runningCount", running),
        said("agents/waitingCount", waiting),
    ];
    let parts: Vec<String> = counts.into_iter().flatten().collect();
    if parts.is_empty() {
        spoken.word("agents/none")
    } else {
        Spoken::dotted(&parts)
    }
}

/// A machine's three pressures, each the share of the last ten seconds
/// some work waited on it, as a whole percent, and none for one at
/// nothing; no rows where its queue says none.
fn pressures(spoken: &Spoken, machine: &Value) -> Vec<(&'static str, String)> {
    let Some(pressure) = machine["room"]["pressure"].as_object() else {
        return Vec::new();
    };
    let each = ["cpu", "memory", "io"].into_iter().map(|limit| {
        let share = pressure.get(limit).and_then(Value::as_f64).unwrap_or(0.0);
        let said = if share > 0.0 {
            spoken.percent(share / 100.0)
        } else {
            spoken.none()
        };
        (limit, said)
    });
    each.collect()
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::survey::fixture::{Read, names};

    #[test]
    fn no_page_is_made_of_a_machine_the_node_doesnt_list() {
        let read = Read::new();
        assert_eq!(place(&read.survey(), "kestrel"), None);
        assert_eq!(networks(&read.survey(), "kestrel"), None);
        assert_eq!(machines(&read.survey(), "kestrel"), None);
    }

    #[test]
    fn its_networks_and_its_links_are_places_of_their_own() {
        let read = Read::new();
        let survey = read.survey();
        let feeds = networks(&survey, "heron").expect("heron is listed");
        assert_eq!(
            names(&feeds),
            ["Reef Survey", "kelp", "Tide Tables"],
            "the networks its three cells are in, in the order of Networks' headings"
        );
        assert_eq!(
            feeds.rows[0]["key"],
            json!("row:machine/heron/networks:network:ties.reef02")
        );
        let links = machines(&survey, "heron").expect("heron is listed");
        assert_eq!(names(&links), ["harbour", "osprey", "tern", "skiff"]);
        assert_eq!(
            links.rows[3]["side"][0],
            json!({"said": "out of reach", "hue": "muted", "keep": 3}),
            "a link to a machine out of reach is the one that is down"
        );
    }

    fn row<'a>(place: &'a Made, id: &str) -> &'a Value {
        let found = place.rows.iter().find(|row| {
            let key = row["key"].as_str().unwrap_or_default();
            key.rsplit_once(':').is_some_and(|(_, last)| last == id) || key.ends_with(id)
        });
        found.unwrap_or_else(|| panic!("the page holds {id}"))
    }

    #[test]
    fn a_machine_of_his_own_holding_nothing_says_none_and_keeps_every_part() {
        let read = Read::new();
        let machine = json!({"name": "kestrel", "state": "ready"});
        let survey = Survey {
            machines: vec![&machine],
            ..read.survey()
        };
        let made = place(&survey, "kestrel").expect("kestrel is listed");
        let parts: Vec<&str> = made
            .rows
            .iter()
            .filter(|row| row["kind"] == "part")
            .map(|row| row["name"].as_str().unwrap_or_default())
            .collect();
        assert_eq!(
            parts,
            [
                "Cells",
                "Networks",
                "Machines",
                "AI Spend",
                "Footprint",
                "Health",
                "Landed"
            ],
            "every part holds its place"
        );
        for part in [
            "cells",
            "networks",
            "machines",
            "spend",
            "footprint",
            "landed",
        ] {
            assert_eq!(
                row(&made, part)["side"],
                json!([{"said": "none"}]),
                "{part} has nothing to say"
            );
        }
        assert_eq!(
            row(&made, "footprint:traffic")["side"],
            json!([{"said": "\u{2026}"}]),
            "a figure with no source yet holds its place"
        );
    }

    #[test]
    fn a_lent_machine_whose_rent_isnt_served_yet_says_so() {
        let read = Read::new();
        let made = place(&read.survey(), "osprey").expect("osprey is listed");
        assert_eq!(
            row(&made, "spend")["side"],
            json!([{"said": "\u{2026}", "keep": 3}, {"said": "its cells $14", "keep": 1}]),
            "its rent has no source yet; its cells' spend has"
        );
    }

    #[test]
    fn a_machine_out_of_reach_holding_a_cell_is_ill_and_offers_only_its_name() {
        let read = Read::new();
        let made = place(&read.survey(), "dory").expect("dory is listed");
        let health = row(&made, "health");
        assert_eq!(
            health["side"],
            json!([{"said": "out of reach", "hue": "alert"}])
        );
        assert_eq!(health["hue"], json!("alert"));
        let acts: Vec<&str> = made
            .rows
            .iter()
            .filter(|row| row["kind"] == "act")
            .map(|row| row["name"].as_str().unwrap_or_default())
            .collect();
        assert_eq!(
            acts,
            ["Copy the Name"],
            "nothing can be started or updated there"
        );
    }
}
