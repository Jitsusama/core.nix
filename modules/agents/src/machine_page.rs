//! One machine's page (the place `machine/<name>`): the parts that apply
//! to a machine in the one order (Cells, Networks, Machines, Spend,
//! Footprint, Health, Landed), each a row whose figures stand under it,
//! then what names it, then its acts. Landed lists its cells' landings,
//! each a door to its row in Landed, and the page of the machine he is
//! at has a door to the launcher's own Machine. Its cells are a lens, another
//! module's place; the networks it feeds and the machines it links to are
//! lists as long as the realm, so each is a place of its own
//! (`machine/<name>/networks`, `machine/<name>/machines`) and the page
//! itself stays small.
//!
//! A figure with no source yet says "…" and holds its place: what
//! holds its disk, the agents' slice of a machine other than this
//! one, and the rent of a lent machine spend-watch doesn't list. Rent
//! (rent.rs) stands under AI Spend: what it costs an hour, as its row
//! in Machines says it, today and this month, since when it is rented
//! and the cell it was made for, which is a door to that cell.
//!
//! Long because a machine's page holds seven parts, each with the
//! figures under it, and its cases are a third of it.

use ready_rows::time::{Form, at};
use serde_json::{Value, json};

use crate::its_landings::Its;
use crate::machine_uses::DiskUses;
use crate::machines_place::{self, busy_said, listed, short};
use crate::networks_place;
use crate::node_cost;
use crate::page::{self, Row, figure, hued, kept, part, said};
use crate::ready::{self, Made};
use crate::rent::{self, Rented};
use crate::spend_spans;
use crate::spoken::Spoken;
use crate::standing::Standing;
use crate::survey::{self, Cell, SpendSeen, Survey, share};
use crate::traffic;

/// The commit a machine runs, as short as a person reads one.
const SHORT_COMMIT: usize = 7;

/// The launcher's own Machine, the place of the machine he is at, by
/// the id its vocabulary names it and the shell knows the place by.
const COMPUTER: &str = "computer";

/// What a machine's drawer is keyed by, before its name.
pub const DRAWER: &str = "drawer:machine:";

/// A machine's page, or none where the node lists no such machine.
#[must_use]
pub fn place(survey: &Survey, name: &str) -> Option<Made> {
    let page = Page::of(survey, name)?;
    let mut rows = vec![page.cells(), page.networks(), page.machines(), page.spend()];
    rows.extend(page.rented());
    let seen = survey.spend_seen;
    rows.extend(spend_spans::rows(survey, &page.place, &page.cells, seen));
    rows.extend(page.spent());
    rows.extend(page.footprint());
    rows.extend(page.health());
    rows.extend(page.landed());
    rows.extend(page.computer());
    rows.extend(page.names());
    rows.extend(page.acts());
    let side = machines_place::side_of(survey, page.machine);
    Some(Made {
        rows: rows.into_iter().map(Row::made).collect(),
        beside: vec![page::named_head(&page.place, page.said(), &side)],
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
    // Titled as its row is named; its whole name is the fact Name,
    // folded with what names it, as on its page.
    let drawer = page::drawer(&key, page.said(), &eyebrow, &made);
    Some(first(drawer, &survey.spoken.name(CALLED)))
}

/// The word for what a machine is called, where its page says it.
const CALLED: &str = "agents:called";

/// `drawer` with the fact `name` of what names its thing moved to the
/// first of its facts. What a machine is called, where that isn't its
/// title, is why the title is a name nobody reads: it is what he opened
/// the drawer to learn, so it isn't folded away with the rest.
fn first(mut drawer: Value, name: &str) -> Value {
    let drawn = &mut drawer["drawer"];
    let found = drawn["nerd"].as_array_mut().and_then(|folded| {
        let at = folded.iter().position(|fact| fact["name"] == name)?;
        Some(folded.remove(at))
    });
    if let (Some(fact), Some(facts)) = (found, drawn["facts"].as_array_mut()) {
        facts.insert(0, fact);
    }
    drawer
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

    /// What the machine is said as: the name its node says a person
    /// can say, where that names it alone, else its whole name.
    fn said(&self) -> &'s str {
        self.survey.called(self.name)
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

    /// The same of a figure that may wait: what it says, or the unread
    /// mark with the word that says why, by its key, in its drawer.
    fn read_or(&self, parent: &str, id: &str, name: &str, value: Result<String, String>) -> Row {
        let why = match value {
            Ok(value) => return self.under(parent, id, name, &value),
            Err(why) => self.spoken.word(&why),
        };
        let key = ready::key(&self.place, parent);
        let id = format!("{parent}:{id}");
        page::waiting(self.spoken, &self.place, &id, name, &why).under(&key)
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

    /// What its cells spent today as `seen` stands, where there is
    /// anything to say of it, and why that is short of them, where it
    /// is: an amount, a floor where the watch has read only some of
    /// them or a cell says what its own calls cost, and the mark of a
    /// figure unread where none read spent and one is unread. None
    /// where each is read and none spent, and on a shared screen, which
    /// is told no amount nor a mark in one's place. A collection that
    /// read no day says its cells unread, whatever figures it holds,
    /// as the spans under it, but for what they say themselves.
    fn cells_spent(&self, seen: SpendSeen) -> Option<(String, Option<String>)> {
        let spoken = self.spoken;
        match spend_spans::told(self.survey, &self.cells, "today", seen) {
            Some(sum) => (!sum.whole() || sum.amount().is_some())
                .then(|| (sum.said(spoken), sum.why(spoken))),
            None if seen == SpendSeen::Unread && !self.cells.is_empty() => {
                Some((spoken.unread(), Some(spoken.word("agents:spend/noReading"))))
            }
            None => None,
        }
    }

    /// Its rent, where spend-watch lists it by this name.
    fn rent(&self) -> Option<Rented<'a>> {
        self.survey.rent?.machine(self.name)
    }

    /// What it is rented for, by the hour and today: none for a machine
    /// of Joel's own, and "…" for one lent that spend-watch doesn't
    /// list, or lists nothing of now, and for one it lists with no
    /// figure to say, whatever the node's record says of it.
    fn rent_said(&self) -> Vec<Value> {
        let spoken = self.spoken;
        let said = self.rent().into_iter().flat_map(|rent| {
            // A rate withheld or too small to say gives way first where
            // the row is short of room, as Idle's does, beside a day
            // that is said: there its mark alone would read as the part
            // unread. With no day to say the part is unread, and its
            // mark is kept as any part's is.
            let runs = rent::node_runs(self.survey, self.machine);
            let today = rent::at_least_about(rent.today, self.short("today"))
                .map(|today| kept(spoken.say("agents/today", &[("spent", &today)]), 2));
            let lone = today.is_none();
            let keep = if rent.marked(runs) && !lone { 0 } else { 3 };
            let rate = rent.an_hour(spoken, runs).map(|rate| kept(rate, keep));
            rate.into_iter().chain(today)
        });
        let said: Vec<Value> = said.collect();
        // One listed at amounts too small to say is unread too: a lent
        // machine costs something, and "none" would be a zero said. So
        // would it be of one rent lists, or last listed, that the node
        // doesn't flag, and of any machine where rent says nothing of
        // which are rented: the one rule Idle reads its fold by
        // (survey.rs's `rentable`).
        if said.is_empty() && self.survey.rentable(self.machine) {
            return vec![kept(spoken.unread(), 3)];
        }
        said
    }

    /// The word for why its rent says the unread mark, where it does
    /// (`rent_said`, `Rented::an_hour`): the node and rent disagree on
    /// whether it runs, rent lists a rate too small to say, or rent
    /// says nothing of a lent machine.
    fn rent_waits(&self) -> &'static str {
        let runs = rent::node_runs(self.survey, self.machine);
        match self.rent() {
            Some(rent) if rent.withheld(runs) => "agents:spend/rentWithheld",
            Some(rent) if rent.unsaid() => "agents:spend/rentSmall",
            _ => "agents:spend/rentUnsaid",
        }
    }

    /// Whether rent counted `span` short of some of its minutes, so
    /// what this machine cost over it is said as a floor.
    fn short(&self, span: &str) -> bool {
        let rent = self.survey.rent.as_ref();
        rent.is_some_and(|rent| rent.short(span))
    }

    /// Rent's figures under AI Spend, each where spend-watch says it:
    /// its rate as its row in Machines says it, a floor where it leaves
    /// something out with a note under it saying so, what it cost today and
    /// this month, since when it is rented and whom it was made for.
    fn rented(&self) -> Vec<Row> {
        let Some(rent) = self.rent() else {
            return Vec::new();
        };
        let spoken = self.spoken;
        let runs = rent::node_runs(self.survey, self.machine);
        let name = |id: &str| spoken.name(&format!("agents:spend:{id}"));
        let figure = |id: &str, value: Option<String>| {
            let value = value?;
            Some(self.under("spend", id, &name(id), &value))
        };
        let since = rent.since.map(|since| {
            let since = at(since, Form::Moment);
            let id = "spend:rented-since";
            page::moment(&self.place, id, &name("rented-since"), &since)
                .under(&ready::key(&self.place, "spend"))
        });
        // A rate that says the mark says why, and copies nothing.
        let rate = rent.an_hour(spoken, runs).map(|rate| {
            let waits = rent.marked(runs).then(|| self.rent_waits().to_owned());
            self.read_or("spend", "rent", &name("rent"), waits.map_or(Ok(rate), Err))
        });
        let figures = [
            rate,
            // Why its rate wears a plus, where spend-watch marks it and
            // the rate is said, or is too small to say, where the note
            // is all that says why: one withheld wears none to explain.
            figure(
                "rent-note",
                (rent.unpriced && !rent.withheld(runs))
                    .then(|| spoken.word("agents:spend:rent/short")),
            ),
            figure(
                "rent-today",
                rent::at_least_about(rent.today, self.short("today")),
            ),
            figure(
                "rent-month",
                rent::at_least_about(rent.month, self.short("month")),
            ),
            since,
            self.made_for(rent.made_for, &name("made-for")),
        ];
        figures.into_iter().flatten().collect()
    }

    /// The cell a machine was made for, as a door to it: a figure whose
    /// Return steps to the cell's own page. Its name says only a word,
    /// so there is a row only where the realm holds a cell going by it.
    fn made_for(&self, address: &str, name: &str) -> Option<Row> {
        let cells = self.survey.cells.iter();
        let cell = cells
            .filter(|_| !address.is_empty())
            .find(|cell| cell.address.eq_ignore_ascii_case(address))?;
        let to = crate::cell_row::page(cell.address);
        let acts = vec![
            page::step_to(&to),
            json!({"key": "verb:copy", "copy": cell.address}),
        ];
        let door = self
            .under("spend", "made-for", name, cell.name)
            .with("thing", format!("cell:{}", cell.address))
            .acts(acts);
        Some(door)
    }

    fn spend(&self) -> Row {
        let spoken = self.spoken;
        let seen = self.survey.spend_seen;
        // On a shared screen no amount is said, a lent machine's unread
        // rent neither: the row keeps its place and says nothing.
        let mut side = match seen {
            SpendSeen::Hidden => Vec::new(),
            _ => self.rent_said(),
        };
        let unread = spoken.unread();
        let marks = |side: &[Value]| side.iter().all(|item| item["said"] == unread.as_str());
        // Why each mark waits, for the part's drawer: rent's, alone or
        // beside a day that is said, then what stands between its
        // cells and a sum.
        let no_reading = || spoken.word("agents:spend/noReading");
        let marked = side.iter().any(|item| item["said"] == unread.as_str());
        let rent = marked.then(|| spoken.word(self.rent_waits()));
        let mut causes: Vec<String> = rent.into_iter().collect();
        match self.cells_spent(seen) {
            // Unread beside nothing, or beside rent unread, is the one
            // mark that says the part unread.
            Some((spent, short)) if spent == unread && marks(&side) => {
                causes.push(short.unwrap_or_else(no_reading));
                if side.is_empty() {
                    side = page::unspent(spoken, SpendSeen::Unread);
                }
            }
            // A floor says what it is short of, as a mark does.
            Some((spent, short)) => {
                causes.extend(short);
                side.push(kept(
                    spoken.say("agents:spend/itsCells", &[("spent", &spent)]),
                    1,
                ));
            }
            None => {}
        }
        if side.is_empty() {
            side = page::unspent(spoken, seen);
            // A page of no cells whose watch read no day says the mark.
            if seen == SpendSeen::Unread {
                causes.push(no_reading());
            }
        }
        let part = self.part("spend").side(side);
        if causes.is_empty() {
            part
        } else {
            part.caused(&Spoken::dotted(&causes))
        }
    }

    /// AI Spend's figures: the costliest of its cells, each by what it
    /// spent today.
    fn spent(&self) -> Vec<Row> {
        let spent = self.survey.costliest(&self.cells);
        page::spenders(&self.place, &spent, &self.survey.spans)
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
        for (limit, value) in pressures(spoken, machine) {
            let (id, fact) = (
                format!("pressure:{limit}"),
                format!("machines:pressure:{limit}"),
            );
            rows.push(self.under("footprint", &id, &spoken.name(&fact), &value));
        }
        rows.extend(self.measured());
        rows
    }

    /// Footprint's figures that a node or this machine's own reader
    /// says: the agents' slice, its traffic, its queue, what holds its
    /// disk, its node and when it booted. One that isn't read says the
    /// unread mark, and in its drawer what it waits on.
    fn measured(&self) -> Vec<Row> {
        const PART: &str = "footprint";
        let (spoken, machine) = (self.spoken, self.machine);
        let name = |id: &str| spoken.name(&format!("agents:footprint:{id}"));
        // This machine's slice is read while a place shows it, and
        // another's is what its own node says in its record: its
        // memory from the first reading, and its cores from two, the
        // mark standing where they will until then.
        let here = machine["here"] == true;
        let slice = self.survey.slices.get(self.name).map(|slice| {
            let cores = slice.cores.map(|cores| spoken.figure(cores));
            let waits = cores.is_none();
            let cores = cores.unwrap_or_else(|| spoken.unread());
            let memory = spoken.bytes(slice.memory);
            let said = if waits {
                Spoken::dotted(&[cores, memory])
            } else {
                spoken.say(
                    "agents:footprint/slice",
                    &[("cores", &cores), ("memory", &memory)],
                )
            };
            (said, waits)
        });
        let heavy = survey::in_hand(machine).map(|hand| heavy(spoken, hand));
        let traffic = traffic::a_day(machine).map(|a_day| traffic::said(spoken, Some(a_day)));
        // What a machine out of reach last said isn't of now.
        let unreached = |why: &'static str| {
            if survey::reached(machine) {
                why
            } else {
                "unreached"
            }
        };
        let unsliced = match (here, survey::reached(machine)) {
            (true, _) => "sliceHere",
            (false, true) => "sliceElsewhere",
            (false, false) => "unreached",
        };
        let word = |key: &str| spoken.word(&format!("agents:footprint/{key}"));
        let slice = match slice {
            Some((said, true)) => {
                let row = self.under(PART, "slice", &name("slice"), &said);
                row.caused(&word("sliceOnce"))
            }
            Some((said, false)) => self.under(PART, "slice", &name("slice"), &said),
            None => {
                let why = format!("agents:footprint/{unsliced}");
                self.read_or(PART, "slice", &name("slice"), Err(why))
            }
        };
        // What holds its disk, as its node last said it: a measure
        // cut short says floors, and its drawer that it does.
        let held = DiskUses::said(machine).filter(|_| survey::reached(machine));
        let holds = if let Some(uses) = held {
            let said = Spoken::dotted(&uses.worded(spoken));
            let row = self.under(PART, "holds", &name("holds-disk"), &said);
            if uses.whole {
                row
            } else {
                row.caused(&word("holdsCut"))
            }
        } else {
            // One its node says in a shape not read here is no older
            // node's silence.
            let misread = !machine["disk_uses"].is_null();
            let cause = if misread {
                "usesMisread"
            } else {
                "figureOlder"
            };
            let why = format!("agents:footprint/{}", unreached(cause));
            self.read_or(PART, "holds", &name("holds-disk"), Err(why))
        };
        let rest = [
            (
                "traffic",
                "traffic",
                traffic.ok_or_else(|| traffic::why(machine)),
            ),
            ("queue", "queue", heavy.ok_or(unreached("queueUnsaid"))),
        ];
        let figure = |id: &str, thing: &str, value: Result<String, &str>| {
            let value = value.map_err(|why| format!("agents:footprint/{why}"));
            self.read_or(PART, id, &name(thing), value)
        };
        let rest = rest
            .into_iter()
            .map(|(id, thing, value)| figure(id, thing, value));
        let mut rows: Vec<Row> = std::iter::once(slice).chain(rest).collect();
        rows.push(holds);
        let node = figure("node", "node", Err(unreached("nodeUnsaid")));
        rows.push(node_cost::on_page(self.survey, machine, node));
        // When it booted, as a time the shell words: what Traffic's day
        // is a mean since.
        rows.push(match traffic::booted(machine) {
            Some(at) => {
                let time = json!({"as": "moment", "at": at});
                page::moment(&self.place, "footprint:up-since", &name("up-since"), &time)
                    .under(&ready::key(&self.place, PART))
            }
            None => figure("up-since", "up-since", Err(traffic::unbooted(machine))),
        });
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
        // The node's own word of its link with this machine, which it
        // says of every machine but its own: unread from a node of
        // before that word.
        if machine["here"] != true {
            let link = &machine["link"];
            let drops = link["dropped_last_day"].as_u64();
            let drops = drops.map(|drops| usize::try_from(drops).unwrap_or(usize::MAX));
            let drops = match drops {
                None => Err("agents:health/dropsUnsaid".to_owned()),
                Some(0) => Ok(spoken.word("agents/none")),
                Some(drops) => {
                    let count = spoken.whole(drops);
                    Ok(spoken.say("agents/todayCount", &[("count", &count)]))
                }
            };
            let name = spoken.name("machines:link-drops");
            rows.push(self.read_or("health", "link-drops", &name, drops));
            let refused = &link["refused"];
            match crate::clock::ms_of(&refused["at"]) {
                Some(when) => rows.push(timed("link-refused", None, at(when, Form::Moment))),
                // A refusal that stands with no moment kept of it.
                None if refused.is_object() => {
                    let name = spoken.name("machines:link-refused");
                    let untimed = Err("agents:health/refusalUntimed".to_owned());
                    rows.push(self.read_or("health", "link-refused", &name, untimed));
                }
                None => {}
            }
        }
        rows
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

    /// On the page of the machine he is at, the launcher's own Machine:
    /// what this machine is set to and how its parts stand is there, and
    /// nothing of another machine is, so no other page has the row.
    fn computer(&self) -> Option<Row> {
        let here = self.machine["here"] == true;
        let mark = (COMPUTER, page::MACHINE);
        let row = page::marked_part(self.spoken, &self.place, COMPUTER, mark);
        here.then(|| row.acts(vec![page::step_to(COMPUTER)]))
    }

    /// What names it: its name whole, what it is called where another
    /// goes by that too and so it is said whole, and its system.
    fn names(&self) -> Vec<Row> {
        let spoken = self.spoken;
        let text = |field: &str| self.machine[field].as_str().unwrap_or_default().to_owned();
        let name = figure(&self.place, "name", &spoken.name("agents:name"), self.name)
            .after_a_gap()
            .with("identifies", true);
        let called = self.survey.shared(self.name).map(|called| {
            let why = spoken.word("agents:called/shared");
            Row::new(&self.place, "called", "figure", &spoken.name(CALLED))
                .side(vec![said(called), said(&why)])
                .acts(vec![json!({"key": "verb:copy", "copy": called})])
        });
        let system = Spoken::dotted(&[text("os"), text("arch")]);
        let system_name = spoken.name("machines:system");
        let system =
            (!system.is_empty()).then(|| figure(&self.place, "system", &system_name, &system));
        std::iter::once(name).chain(called).chain(system).collect()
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
    use crate::rent::Rent;
    use crate::survey::fixture::{NOW, Read, names};

    // What this machine is set to and how its parts stand is the
    // launcher's Machine, which its page in Agents never led to.
    #[test]
    fn only_the_page_of_the_machine_he_is_at_leads_to_the_launchers_machine() {
        let door = |name: &str| {
            let place = format!("machine/{name}");
            let made = crate::contract::made(&place, &[]);
            made.get(&format!("row:{place}:computer"))
                .map(|record| record["row"].clone())
        };
        let here = door("harbour").expect("this machine's page has the row");
        assert_eq!(
            (&here["name"], &here["kind"], &here["glyph"], &here["acts"]),
            (
                &json!("Machine"),
                &json!("part"),
                &json!("computer"),
                &json!([{"key": "verb:more", "step": "rows", "to": "computer"}]),
            ),
            "named and marked as the launcher's own place, and a step in to it"
        );
        assert_eq!(
            (door("heron"), door("skiff")),
            (None, None),
            "another machine's page has no such row: that place says nothing of it"
        );
    }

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
        assert_eq!(
            names(&links),
            ["harbour", "osprey", "petrel", "skiff"],
            "each link by the name its node calls it, tern as petrel"
        );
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
            "a machine that says no boot says no traffic and holds its place"
        );
        assert_eq!(
            row(&made, "footprint:up-since")["side"],
            json!([{"said": "\u{2026}"}]),
            "nor since when it has been up"
        );
    }

    #[test]
    fn a_lent_machine_whose_rent_isnt_served_yet_says_so() {
        let read = Read::new();
        let made = place(&read.survey(), "osprey").expect("osprey is listed");
        assert_eq!(
            row(&made, "spend")["side"],
            json!([{"said": "\u{2026}", "keep": 3}, {"said": "its cells $14", "keep": 1}]),
            "rent doesn't list it, so its rent is unread and never a zero; its cells' spend is"
        );
        let rented: Vec<&str> = names(&made)
            .into_iter()
            .filter(|name| name.contains("Rent") || *name == "Made For")
            .collect();
        assert_eq!(rented, Vec::<&str>::new(), "and no figure of rent is made");
        // Harbour is Joel's own by the node's record; rent that lists
        // it all the same, gone stale, says no figure of it.
        let mut aged = read.spend().clone();
        aged["rent"]["machines"]["harbour"] = json!({"rate": 0.02, "running": true});
        aged["rent"]["seen"] = json!("2026-12-14T10:59:00Z");
        let nothing = json!({"sessionsOver": {}});
        let stale = Survey {
            rent: Rent::read(Some(&aged), NOW),
            rent_lapsed: Rent::lapsed(Some(&aged), NOW),
            rent_listed: rent::listed(Some(&aged)),
            spans: spend_spans::Book::unspent(&nothing, read.survey().cells),
            ..read.survey()
        };
        let made = place(&stale, "harbour").expect("harbour is listed");
        assert_eq!(
            (stale.rent.is_none(), &row(&made, "spend")["side"]),
            (true, &json!([{"said": "\u{2026}", "keep": 3}])),
            "one rent last listed is rented though the node doesn't flag it: unread, \
             never none"
        );
    }

    // Idle's amount and a machine's own page read one rule
    // (survey.rs's `rentable`): where Idle withholds its sum over a
    // machine, that machine's page says no "none".
    #[test]
    fn a_machine_rent_cant_rule_out_or_lists_with_no_figure_says_its_rent_unread() {
        let read = Read::new();
        let nothing = json!({"sessionsOver": {}});
        let side = |spend: &Value| {
            let survey = Survey {
                rent: Rent::read(Some(spend), NOW),
                rent_lapsed: Rent::lapsed(Some(spend), NOW),
                rent_listed: rent::listed(Some(spend)),
                spans: spend_spans::Book::unspent(&nothing, read.survey().cells),
                ..read.survey()
            };
            let made = place(&survey, "harbour").expect("harbour is listed");
            let listed = survey
                .rent_listed
                .as_ref()
                .map(|listed| listed.contains(&"harbour"));
            (
                survey.rent.is_some(),
                listed,
                row(&made, "spend")["side"].clone(),
            )
        };
        let unread = json!([{"said": "\u{2026}", "keep": 3}]);
        // As a watch on hold writes it: unread, and no machine listed.
        let mut held = read.spend().clone();
        held["rent"] = json!({"unread": true, "machines": {}, "seen": "", "notes": []});
        assert_eq!(
            side(&held),
            (false, None, unread.clone()),
            "rent that says nothing of which machines are rented rules out none, his own \
             too: unread, as Idle's amount is over it"
        );
        // Listed now, with a rate that is no amount.
        let mut blank = read.spend().clone();
        blank["rent"]["machines"]["harbour"] = json!({"rate": null, "today": 0.3});
        assert_eq!(
            side(&blank),
            (true, Some(true), unread),
            "one rent lists now with no figure to say is rented all the same: unread"
        );
        assert_eq!(
            side(read.spend()),
            (true, Some(false), json!([{"said": "none"}])),
            "and his own, which rent read whole doesn't list, has none"
        );
    }

    /// The rows under AI Spend that say rent, by the last part of each key.
    fn rent_rows(made: &Made) -> Vec<(&str, &Value)> {
        let ids = [
            "rent",
            "rent-note",
            "rent-today",
            "rent-month",
            "rented-since",
            "made-for",
        ];
        let rows = made.rows.iter().filter_map(|row| {
            let (_, id) = row["key"].as_str()?.rsplit_once(':')?;
            ids.contains(&id).then_some((id, row))
        });
        rows.collect()
    }

    #[test]
    fn a_machine_whose_rate_leaves_something_out_says_a_floor_and_why_under_it() {
        let read = Read::new();
        let mut spend = read.spend().clone();
        spend["rent"]["machines"]["heron"]["unpriced"] = json!(true);
        let short = Survey {
            rent: Rent::read(Some(&spend), NOW),
            ..read.survey()
        };
        let made = place(&short, "heron").expect("heron is listed");
        assert_eq!(
            row(&made, "spend")["side"][0],
            json!({"said": "about $2.05+ an hour", "keep": 3}),
            "a rate spend-watch marks short is a floor, never the bare figure"
        );
        let rows = rent_rows(&made);
        let said: Vec<(&str, &Value, &Value)> = rows
            .iter()
            .take(2)
            .map(|(id, row)| (*id, &row["name"], &row["side"]))
            .collect();
        assert_eq!(
            said,
            [
                (
                    "rent",
                    &json!("Rent"),
                    &json!([{"said": "about $2.05+ an hour"}])
                ),
                (
                    "rent-note",
                    &json!("Note"),
                    &json!([{"said": "some of it has no rate"}])
                ),
            ],
            "and the figure under it says why, in the launcher's word"
        );
        let whole = place(&read.survey(), "heron").expect("heron is listed");
        let noted = rent_rows(&whole).iter().any(|(id, _)| *id == "rent-note");
        assert!(!noted, "a rate not marked has no note");
    }

    #[test]
    fn a_rented_machine_says_its_rent_under_ai_spend_before_its_cells() {
        let read = Read::new();
        let made = place(&read.survey(), "heron").expect("heron is listed");
        assert_eq!(
            row(&made, "spend")["side"],
            json!([
                {"said": "about $2.05 an hour", "keep": 3},
                {"said": "about $41 today", "keep": 2},
                {"said": "its cells $31", "keep": 1},
            ]),
            "every amount of rent is about, being priced by a table"
        );
        let rows = rent_rows(&made);
        let said: Vec<(&str, &Value)> = rows.iter().map(|(id, row)| (*id, &row["side"])).collect();
        assert_eq!(
            said,
            [
                ("rent", &json!([{"said": "about $2.05 an hour"}])),
                ("rent-today", &json!([{"said": "about $41"}])),
                ("rent-month", &json!([{"said": "about $311"}])),
                (
                    "rented-since",
                    &json!([{"as": "moment", "at": 1_796_977_800_000_i64}])
                ),
                ("made-for", &json!([{"said": "Tide Tables"}])),
            ],
            "rent's figures in their order, the time left for the shell to word"
        );
        let names: Vec<&Value> = rows.iter().map(|(_, row)| &row["name"]).collect();
        assert_eq!(
            names,
            [
                "Rent",
                "Rent Today",
                "Rent This Month",
                "Rented Since",
                "Made For"
            ],
            "each by the vocabulary's name"
        );
        let spend = &row(&made, "spend")["key"];
        for (id, row) in &rows {
            assert_eq!(&row["parent"], spend, "{id} lies under AI Spend");
        }
        let at = |id: &str| made.rows.iter().position(|one| one == row(&made, id));
        assert!(
            at("spend") < at("spend:rent") && at("spend:made-for") < at("spend:cell:REEF02"),
            "rent comes first under AI Spend, before its cells' spend"
        );
    }

    #[test]
    fn made_for_is_a_door_to_the_cell_only_where_the_realm_holds_it() {
        let read = Read::new();
        let made = place(&read.survey(), "heron").expect("heron is listed");
        let door = row(&made, "spend:made-for");
        assert_eq!(
            door["thing"],
            json!("cell:TIDE01"),
            "it is the cell's own thing"
        );
        assert_eq!(
            door["acts"],
            json!([
                {"key": "verb:more", "step": "rows", "to": "cell/TIDE01"},
                {"key": "verb:copy", "copy": "TIDE01"},
            ]),
            "Return steps to the cell's page, and its address can be copied"
        );
        let asked_by = |word: &str| {
            let mut spend = read.spend().clone();
            spend["rent"]["machines"]["heron"]["askedBy"] = json!(word);
            let survey = Survey {
                rent: Rent::read(Some(&spend), NOW),
                ..read.survey()
            };
            let made = place(&survey, "heron").expect("heron is listed");
            let rows = rent_rows(&made).into_iter();
            let mut things = rows.map(|(id, row)| (id.to_owned(), row["thing"].clone()));
            things.next_back()
        };
        assert_eq!(
            asked_by("WRACK9"),
            Some(("rented-since".to_owned(), Value::Null)),
            "a word in a machine's name is no cell until the realm holds one going by it"
        );
        assert_eq!(
            asked_by("tide01"),
            Some(("made-for".to_owned(), json!("cell:TIDE01"))),
            "a name's letters are small where an address's are capitals: the door is the cell's"
        );
    }

    // A machine's page said its links by the machines they reach and
    // nothing of how they held.
    #[test]
    fn its_link_with_the_node_says_what_dropped_and_when_it_was_last_refused() {
        let read = Read::new();
        let health = |machine: Value| {
            let survey = Survey {
                machines: vec![&machine],
                ..read.survey()
            };
            let made = place(&survey, "kestrel").expect("kestrel is listed");
            let said = |id: &str| {
                let key = format!("row:machine/kestrel:health:{id}");
                let row = made.rows.iter().find(|row| row["key"] == key.as_str());
                row.map(|row| row["side"].clone())
            };
            [said("link-drops"), said("link-refused")]
        };
        let kestrel = |link: Value| json!({"name": "kestrel", "state": "ready", "link": link});
        let said = |said: &str| Some(json!([{"said": said}]));
        let at = "2026-12-14T09:15:00Z";
        let when = crate::clock::ms_of(&json!(at));
        assert_eq!(
            [
                health(kestrel(
                    json!({"dropped_last_day": 2, "refused": {"at": at}})
                )),
                health(kestrel(json!({"dropped_last_day": 0, "refused": {}}))),
                health(kestrel(json!({"dropped_last_day": 0}))),
                health(kestrel(Value::Null)),
                health(json!({"name": "kestrel", "state": "ready", "here": true})),
            ],
            [
                [said("2 today"), Some(json!([{"as": "moment", "at": when}]))],
                [said("none"), said("\u{2026}")],
                [said("none"), None],
                [said("\u{2026}"), None],
                [None, None],
            ],
            "what dropped in the last day and the moment of a refusal that stands; a \
             refusal with no moment kept is unread, one from a node before the word \
             says nothing of its drops, and the node says none of its own machine"
        );
    }

    #[test]
    fn a_stopped_machine_says_what_its_disks_still_cost() {
        let read = Read::new();
        let made = place(&read.survey(), "skiff").expect("skiff is listed");
        assert_eq!(
            row(&made, "spend")["side"],
            json!([
                {"said": "about $0.04 an hour", "keep": 3},
                {"said": "about $0.96 today", "keep": 2},
            ]),
            "out of reach, it is paid for all the same"
        );
        // Marked as leaving something out: of one out of reach the node
        // says nothing of whether it runs, so the floor and its Note
        // stand.
        let mut spend = read.spend().clone();
        spend["rent"]["machines"]["skiff"]["unpriced"] = json!(true);
        let survey = Survey {
            rent: Rent::read(Some(&spend), NOW),
            ..read.survey()
        };
        let made = place(&survey, "skiff").expect("skiff is listed");
        let rows = rent_rows(&made);
        let said = |id: &str| {
            rows.iter()
                .find(|(one, _)| *one == id)
                .map(|(_, row)| row["side"].clone())
        };
        assert_eq!(
            [said("rent"), said("rent-note")],
            [
                Some(json!([{"said": "about $0.04+ an hour"}])),
                Some(json!([{"said": "some of it has no rate"}]))
            ],
            "a floor said of a stopped machine out of reach wears its Note too"
        );
    }

    // B3QV1X, 15 December: most of it is known and some is not, so a
    // floor, unless spend-watch says under a minute of the span went
    // uncounted.
    #[test]
    fn rent_over_a_span_short_of_minutes_is_said_as_a_floor() {
        let read = Read::new();
        let said = |uncounted: Value| {
            let mut spend = read.spend().clone();
            spend["rent"]["uncounted"] = uncounted;
            let survey = Survey {
                rent: Rent::read(Some(&spend), NOW),
                ..read.survey()
            };
            let made = place(&survey, "heron").expect("heron is listed");
            let under = |id: &str| row(&made, id)["side"][0]["said"].clone();
            let part = row(&made, "spend")["side"][1]["said"].clone();
            [under("spend:rent-today"), under("spend:rent-month"), part]
        };
        let bare = [
            json!("about $41"),
            json!("about $311"),
            json!("about $41 today"),
        ];
        let floors = [
            json!("about $41+"),
            json!("about $311+"),
            json!("about $41+ today"),
        ];
        for (why, uncounted) in [
            ("a watch from before the key", Value::Null),
            (
                "minutes that are no count",
                json!({"today": "0", "month": []}),
            ),
            ("a count that names neither span", json!(0)),
        ] {
            assert_eq!(said(uncounted), floors, "{why} says a floor of both");
        }
        for whole in [
            json!({"today": 0, "month": 0}),
            json!({"today": 0.9, "month": 0.0}),
        ] {
            assert_eq!(said(whole), bare, "under a minute uncounted is whole");
        }
        assert_eq!(
            said(json!({"today": 1.0, "month": 0.0})),
            [
                json!("about $41+"),
                json!("about $311"),
                json!("about $41+ today")
            ],
            "a day short of a minute is a floor on its row and on the part, the month bare"
        );
        assert_eq!(
            said(json!({"today": 0.0, "month": 4_000.0})),
            [
                json!("about $41"),
                json!("about $311+"),
                json!("about $41 today")
            ],
            "and a month short of any is a floor, the day bare"
        );
    }

    #[test]
    fn rent_of_under_half_a_cent_is_not_said() {
        let read = Read::new();
        let mut spend = read.spend().clone();
        let heron = &mut spend["rent"]["machines"]["heron"];
        heron["today"] = json!(0.004);
        heron["month"] = json!(0.0);
        heron["since"] = json!("some day");
        let survey = Survey {
            rent: Rent::read(Some(&spend), NOW),
            ..read.survey()
        };
        let made = place(&survey, "heron").expect("heron is listed");
        let ids: Vec<&str> = rent_rows(&made).into_iter().map(|(id, _)| id).collect();
        assert_eq!(
            ids,
            ["rent", "made-for"],
            "no amount is said as $0.00, and a making time that doesn't read is no time"
        );
        assert_eq!(
            row(&made, "spend")["side"][1],
            json!({"said": "its cells $31", "keep": 1}),
            "nor does its part say a today of nothing"
        );
        spend["rent"]["machines"]["heron"]["rate"] = json!(0.0);
        let survey = Survey {
            rent: Rent::read(Some(&spend), NOW),
            ..read.survey()
        };
        let made = place(&survey, "heron").expect("heron is listed");
        assert_eq!(
            row(&made, "spend")["side"][0],
            json!({"said": "\u{2026}", "keep": 3}),
            "a lent machine listed at nothing sayable is unread, never none"
        );
        let small = "the spend watch lists a rate too small to say, of a machine that costs \
                     something";
        assert_eq!(
            [why(&made, "spend:rent"), drawn(&made, "spend")],
            [Some(small), Some(small)],
            "its rate says why and copies no mark, and the part over it says the same"
        );
        crate::contract::marks_caused(&made.rows);
        let said = |made: &Made| -> Vec<(String, Value)> {
            let said = |(id, row): (&str, &Value)| (id.to_owned(), row["side"][0]["said"].clone());
            rent_rows(made).into_iter().map(said).collect()
        };
        let unread = ("rent".to_owned(), json!("\u{2026}"));
        let made_for = ("made-for".to_owned(), json!("Tide Tables"));
        assert_eq!(
            said(&made),
            [unread.clone(), made_for.clone()],
            "and under it its rate says unread, as its row in Machines does, beside \
             whom it was made for alone"
        );
        // A shape the table doesn't price, its disks' rate too small to say.
        spend["rent"]["machines"]["heron"]["rate"] = json!(0.003);
        spend["rent"]["machines"]["heron"]["unpriced"] = json!(true);
        let survey = Survey {
            rent: Rent::read(Some(&spend), NOW),
            ..read.survey()
        };
        let note = ("rent-note".to_owned(), json!("some of it has no rate"));
        assert_eq!(
            said(&place(&survey, "heron").expect("heron is listed")),
            [unread, note, made_for],
            "a rate marked short and too small to say keeps its Note, all that says why"
        );
        // Stopped by rent's word and reached by the node: its rate is withheld.
        spend["rent"]["machines"]["heron"] = json!({"rate": 2.05, "today": 0.0, "running": false});
        let survey = Survey {
            rent: Rent::read(Some(&spend), NOW),
            ..read.survey()
        };
        let withheld = place(&survey, "heron").expect("heron is listed");
        assert_eq!(
            row(&withheld, "spend")["side"][0],
            json!({"said": "\u{2026}", "keep": 3}),
            "a rate withheld with no day to say is the part unread, kept as any is"
        );
        let disagree = "its node and the spend watch disagree on whether it runs, so no rate \
                        is said of it";
        assert_eq!(
            [why(&withheld, "spend:rent"), drawn(&withheld, "spend")],
            [Some(disagree), Some(disagree)],
            "and says the node and rent disagree, never that rent lists nothing of it"
        );
        crate::contract::marks_caused(&withheld.rows);
    }

    /// Skiff is out of reach and stopped by rent's word, so no running
    /// rate stands there and none is withheld.
    #[test]
    fn a_stopped_machines_small_rate_is_marked_only_where_it_is_short() {
        let read = Read::new();
        let mut spend = read.spend().clone();
        spend["rent"]["machines"]["skiff"]["rate"] = json!(0.004);
        let page = |spend: &Value| -> (Vec<String>, Value) {
            let survey = Survey {
                rent: Rent::read(Some(spend), NOW),
                ..read.survey()
            };
            let made = place(&survey, "skiff").expect("skiff is listed");
            // A mark beside a day that is said says why all the same.
            crate::contract::marks_caused(&made.rows);
            let ids = rent_rows(&made).into_iter().map(|(id, _)| id.to_owned());
            (ids.collect(), row(&made, "spend")["side"][0].clone())
        };
        let day = json!({"said": "about $0.96 today", "keep": 2});
        assert_eq!(
            page(&spend),
            (
                vec![
                    "rent-today".to_owned(),
                    "rent-month".to_owned(),
                    "rented-since".to_owned()
                ],
                day
            ),
            "priced whole, a rate too small to say is not said, nor marked: its disks \
             may cost that little"
        );
        spend["rent"]["machines"]["skiff"]["unpriced"] = json!(true);
        let (ids, side) = page(&spend);
        assert_eq!(
            (ids[..2].to_vec(), side),
            (
                vec!["rent".to_owned(), "rent-note".to_owned()],
                json!({"said": "\u{2026}", "keep": 0})
            ),
            "marked short, its floor too small to say is unread over the Note that \
             says why, never a Note under no rate"
        );
    }

    // Unknown is never said as nothing: a machine the watch read no
    // cell of said nothing of its cells, which read as none.
    #[test]
    fn its_cells_today_is_a_floor_or_unread_where_the_watch_has_not_read_each() {
        let read = Read::new();
        let nothing = json!({"sessionsOver": {}});
        let spend = |survey: &Survey, machine: &str| {
            let made = place(survey, machine).expect("the machine is listed");
            row(&made, "spend")["side"].clone()
        };
        assert_eq!(
            spend(&read.survey(), "harbour"),
            json!([{"said": "its cells $4.50+", "keep": 1}]),
            "a book that names only some of its cells says what those spent as a floor"
        );
        let unnamed = Survey {
            spans: spend_spans::Book::bare(Some(&nothing)),
            ..read.survey()
        };
        assert_eq!(
            ["harbour", "osprey"].map(|machine| spend(&unnamed, machine)),
            [
                json!([{"said": "\u{2026}"}]),
                json!([{"said": "\u{2026}", "keep": 3}])
            ],
            "one that names none of them is unread, never none: his own by the part's \
             one mark, and a lent machine's rent unread says it for both"
        );
        assert_eq!(
            spend(&unnamed, "heron")
                .as_array()
                .and_then(|side| side.last()),
            Some(&json!({"said": "its cells \u{2026}", "keep": 1})),
            "and beside rent that is said, its cells are said unread"
        );
        let held = Survey {
            spend_seen: SpendSeen::Unread,
            ..read.survey()
        };
        assert_eq!(
            ["harbour", "heron"].map(|machine| {
                let side = spend(&held, machine);
                side.as_array().and_then(|side| side.last()).cloned()
            }),
            [
                Some(json!({"said": "\u{2026}"})),
                Some(json!({"said": "its cells \u{2026}", "keep": 1}))
            ],
            "a collection that read no day says its cells unread whatever figures it \
             holds: by the one mark, and beside rent that is said"
        );
        // Kestrel holds no cell, and is rented as heron is.
        let kestrel = json!({"name": "kestrel", "state": "ready"});
        let mut rented = read.spend().clone();
        rented["rent"]["machines"]["kestrel"] = rented["rent"]["machines"]["heron"].clone();
        let empty = Survey {
            machines: vec![&kestrel],
            rent: Rent::read(Some(&rented), NOW),
            rent_listed: rent::listed(Some(&rented)),
            ..held
        };
        let side = spend(&empty, "kestrel");
        assert_eq!(
            side.as_array().and_then(|side| side.last()),
            Some(&json!({"said": "about $41 today", "keep": 2})),
            "and of a machine that holds no cell it says rent alone"
        );
    }

    #[test]
    fn ai_spend_is_unread_where_spend_watch_was_not_read_and_none_where_it_says_none() {
        let read = Read::new();
        let nothing = json!({"sessionsOver": {}});
        let quiet = Survey {
            rent: None,
            spans: spend_spans::Book::unspent(&nothing, read.survey().cells),
            ..read.survey()
        };
        // Harbour is Joel's own, so no rent is owed a word either way.
        let made = place(&quiet, "harbour").expect("harbour is listed");
        assert_eq!(
            row(&made, "spend")["side"],
            json!([{"said": "none"}]),
            "a day spend-watch was read for, with nothing spent, is none"
        );
        let unread = Survey {
            spend_seen: SpendSeen::Unread,
            ..quiet
        };
        let made = place(&unread, "harbour").expect("harbour is listed");
        assert_eq!(
            row(&made, "spend")["side"],
            json!([{"said": "\u{2026}"}]),
            "none is a figure: with spend-watch unread the row says so, as the top's does"
        );
        assert_eq!(
            row(&made, "spend:week")["side"],
            json!([{"said": "\u{2026}"}]),
            "and so does each span under it"
        );
        let drawer = drawer(&unread, "harbour", "tide").expect("harbour has a drawer");
        let facts = drawer["drawer"]["facts"].as_array().expect("its facts");
        let spend = facts.iter().find(|fact| fact["name"] == "AI Spend");
        assert_eq!(
            spend.map(|fact| &fact["said"]),
            Some(&json!("\u{2026}")),
            "and its drawer, made of its rows, says it unread too: {drawer}"
        );
        // Heron is lent, so its rent unread would say a mark of its own.
        for name in ["harbour", "heron"] {
            let shared = Survey {
                spend_seen: SpendSeen::Hidden,
                rent: None,
                ..read.survey()
            };
            let made = place(&shared, name).expect("the machine is listed");
            assert_eq!(
                row(&made, "spend")["side"],
                json!([]),
                "on a shared screen {name}'s row keeps its place and says nothing"
            );
            let drawer = super::drawer(&shared, name, "tide").expect("it has a drawer");
            let facts = drawer["drawer"]["facts"].as_array().expect("its facts");
            assert!(
                facts.iter().all(|fact| fact["name"] != "AI Spend"),
                "and its drawer leaves the fact out: {drawer}"
            );
        }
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

    /// Why the row `id` of `made` says the unread mark: what its drawer
    /// says, where its side is the mark and its last act opens it.
    fn why<'a>(made: &'a Made, id: &str) -> Option<&'a str> {
        let row = row(made, id);
        let marks = row["side"] == json!([{"said": "\u{2026}"}]);
        let opens = row["acts"].as_array().and_then(|acts| acts.last()) == Some(&page::peek());
        let said = row["drawer"]["facts"][0]["said"].as_str();
        said.filter(|_| marks && opens)
    }

    /// What the drawer of the row `id` of `made` says first, where an
    /// act of its opens it.
    fn drawn<'a>(made: &'a Made, id: &str) -> Option<&'a str> {
        let row = row(made, id);
        let opens = row["acts"].as_array().and_then(|acts| acts.last()) == Some(&page::peek());
        row["drawer"]["facts"][0]["said"].as_str().filter(|_| opens)
    }

    #[test]
    fn another_machines_slice_and_disk_are_said_as_its_record_says_them() {
        let said = |inputs, id: &str| {
            let page = crate::contract::made_of(inputs, "machine/osprey", &[]);
            let row = &page[&format!("row:machine/osprey:footprint:{id}")]["row"];
            let sides = row["side"].as_array().into_iter().flatten();
            let side: Vec<Value> = sides.map(|side| side["said"].clone()).collect();
            (side, row["drawer"]["facts"][0]["said"].clone())
        };
        let read = crate::contract::inputs();
        assert_eq!(
            said(&read, "slice"),
            (
                vec![json!("\u{2026} \u{b7} 14.2 GB")],
                json!(
                    "a rate takes two readings close together, and its node has said no such two"
                )
            ),
            "one reading says the memory it holds, and why it says no rate"
        );
        assert_eq!(
            said(&read, "holds"),
            (
                vec![json!(
                    "work trees 12.0+ GB \u{b7} the store 9.00+ GB \u{b7} session logs \
                     1.00+ GB \u{b7} the rest 8.00 GB"
                )],
                json!(
                    "its machine's measure was cut short, so a part may hold more than is said \
                     and the rest less"
                )
            ),
            "a measure cut short says floors, and its drawer that it does"
        );
        let misread = crate::contract::inputs_but(|realm| {
            realm["machine"]["osprey"]["disk_uses"] = json!({"parts": "many"});
        });
        assert_eq!(
            said(&misread, "holds"),
            (
                vec![json!("\u{2026}")],
                json!("its machine's node says it in a shape that isn't read here")
            ),
            "what its node says in a shape not read here is never said as an older node"
        );
    }

    #[test]
    fn each_mark_of_a_machines_page_says_what_it_waits_on() {
        let read = Read::new();
        let page = |machine: &Value| {
            let survey = Survey {
                machines: vec![machine],
                ..read.survey()
            };
            place(&survey, "kestrel").expect("kestrel is listed")
        };
        let bare = page(&json!({"name": "kestrel", "state": "ready"}));
        let said = |made: &Made, ids: &[&str]| -> Vec<Option<String>> {
            let each = ids.iter().map(|id| why(made, id).map(str::to_owned));
            each.collect()
        };
        let figures = [
            "footprint:slice",
            "footprint:traffic",
            "footprint:queue",
            "footprint:holds",
            "footprint:node",
            "footprint:up-since",
            "health:link-drops",
        ];
        let causes = |causes: [&str; 7]| causes.map(|cause| Some(cause.to_owned())).to_vec();
        let unreached = "its node doesn't reach it now, and what it last said isn't of now";
        let elsewhere = "its node says no agents' slice that is of now: it is older than \
                         this figure, its machine keeps none, or what it says is old or in a \
                         shape that isn't read here";
        let older = "its machine's node is older than this figure";
        let drops = "the node says no count of its link's drops, as one from before it counted \
                     them does";
        assert_eq!(
            said(&bare, &figures),
            causes([
                elsewhere,
                "its node says no count of what its network carried",
                "its node says nothing of heavy work in hand on it",
                older,
                "its record says nothing of what its node takes",
                "its node says no time it booted that is read here",
                drops,
            ]),
            "a machine elsewhere whose record says none of them says why of each"
        );
        let lost = page(&json!({"name": "kestrel", "state": "unreachable"}));
        assert_eq!(
            said(&lost, &figures),
            causes([
                unreached, unreached, unreached, unreached, unreached, unreached, drops
            ]),
            "one out of reach says that of what its node would say of it"
        );
        let young = page(&json!({
            "name": "kestrel", "state": "ready", "here": true,
            "measured_at": "2026-12-14T12:00:00Z",
            "booted": {"at": "2026-12-14T02:00:00Z", "received": 5, "sent": 5},
            "link": {"refused": {}},
        }));
        assert_eq!(
            said(&young, &["footprint:slice", "footprint:traffic"]),
            [
                Some(
                    "its reader has said none yet: it reads while a place shows it, a rate \
                     takes two readings, and a machine that keeps no such slice has none to \
                     read"
                        .to_owned()
                ),
                Some("it has been up under a day, and traffic is said as a day's".to_owned()),
            ],
            "this machine's slice waits on its own reader, and a day's traffic on a day up"
        );
        let untimed = page(&json!({"name": "kestrel", "state": "ready",
            "link": {"dropped_last_day": 0, "refused": {}}}));
        assert_eq!(
            why(&untimed, "health:link-refused"),
            Some("the node keeps no moment of the refusal"),
            "a refusal with no moment kept says so"
        );
        // The rule itself, of every part and figure of each page.
        for made in [&bare, &lost, &young, &untimed] {
            crate::contract::marks_caused(&made.rows);
        }
    }

    #[test]
    fn a_spend_part_that_says_a_mark_says_what_each_mark_waits_on() {
        let read = Read::new();
        let cause = |survey: &Survey, machine: &str| {
            let made = place(survey, machine).expect("the machine is listed");
            crate::contract::marks_caused(&made.rows);
            let row = row(&made, "spend");
            let opens = row["acts"].as_array().and_then(|acts| acts.last()) == Some(&page::peek());
            assert!(opens, "{machine}'s AI Spend opens why it says a mark");
            row["drawer"]["facts"][0]["said"]
                .as_str()
                .map(str::to_owned)
        };
        let rent = "the spend watch says no rent of it now, and a lent machine costs something";
        assert_eq!(
            cause(&read.survey(), "osprey").as_deref(),
            Some(rent),
            "rent unread beside its cells' spend says why rent is"
        );
        let held = Survey {
            spend_seen: SpendSeen::Unread,
            ..read.survey()
        };
        let no_reading = "the spend watch has no reading now";
        assert_eq!(
            ["harbour", "heron"].map(|machine| cause(&held, machine)),
            [Some(no_reading.to_owned()), Some(no_reading.to_owned())],
            "a collection that read no day says so of its cells, beside rent or alone"
        );
        let nothing = json!({"sessionsOver": {}});
        let unnamed = Survey {
            spans: spend_spans::Book::bare(Some(&nothing)),
            ..read.survey()
        };
        let short = cause(&unnamed, "osprey").unwrap_or_default();
        assert!(
            short.starts_with(rent) && short.contains("the spend watch has read 0 of "),
            "rent unread and cells unread say both causes, rent's first: {short}"
        );
    }
}
