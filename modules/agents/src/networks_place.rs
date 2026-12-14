//! Networks, as Agents' second part lists them (the place `networks`):
//! every network under its shape's heading, the headings in one order,
//! and within one those with a cell that needs Joel first, then stuck,
//! then the most moving, then the one heard from last. Every network
//! with nothing moving is folded into one At Rest row of its heading,
//! which steps in to a place of its own (`networks/rest/<shape>`), so a
//! hundred networks at rest ride no answer until stepped in to. The
//! machines' network is Machines' part and is not listed.
//!
//! A network is counted by the cells its record names, each standing as
//! the one judgement says, never by the record's own counts. Nothing
//! here is kept by a network's name across makings: a network of cells
//! working together is named afresh by the node as its cells change.

use std::cmp::Reverse;

use ready_rows::time::{Form, at};
use serde_json::{Value, json};

use crate::network_repository;
use crate::page::{self, Glance, MOST_FOLDED, Row, kept, said};
use crate::ready::{self, Made};
use crate::said::Said;
use crate::spoken::Spoken;
use crate::standing::Standing;
use crate::survey::{self, Cell, Survey};
use crate::tally::{STRIP_MOST, Tally};

/// The place Networks is.
pub const PLACE: &str = "networks";

/// The shapes a heading stands for, as the node names them, in the
/// order the headings come, each with the thing of the vocabulary that
/// names its heading and the key Networks' `said` words one of it by.
pub const SHAPES: [(&str, &str, &str); 8] = [
    ("ties", "agents:working-together", "shape:ties"),
    ("repository", "agents:repositories", "shape:repository"),
    ("project", "agents:quests", "shape:quest"),
    ("tree", "agents:trees", "shape:tree"),
    ("files", "agents:files", "shape:file"),
    ("group", "agents:groups", "shape:group"),
    (
        "orchestration",
        "agents:orchestrations",
        "shape:orchestration",
    ),
    ("outside", "agents:outside", "shape:outside"),
];

/// The thing of the vocabulary that names and marks Networks.
const THING: &str = "agents:networks";

/// One network with how its cells stand.
pub struct Stood<'a> {
    pub network: &'a Value,
    pub tally: Tally,
    lead: Option<&'a str>,
}

impl<'a> Stood<'a> {
    /// The network with its cells counted.
    #[must_use]
    pub fn of(survey: &Survey<'a>, network: &'a Value) -> Self {
        let cells: Vec<&Cell> = survey.cells_of(network);
        let lead = network["lead"].as_str().and_then(|lead| {
            let found = survey
                .cells
                .iter()
                .find(|cell| cell.address.eq_ignore_ascii_case(lead));
            found.map(|cell| cell.name)
        });
        Self {
            network,
            tally: survey::tally(&cells),
            lead,
        }
    }

    fn name(&self) -> &'a str {
        survey::name_of(self.network)
    }

    fn shape(&self) -> &'a str {
        self.network["shape"].as_str().unwrap_or_default()
    }

    fn heard(&self) -> i64 {
        self.network["heard"].as_i64().unwrap_or(0)
    }

    /// Where it stands under its heading: a cell that needs Joel, then
    /// one stuck, then the most moving, then the one heard from last.
    fn rank(&self) -> (u8, Reverse<usize>, Reverse<i64>, &'a str) {
        let worst = if self.tally.count(Standing::Needs) > 0 {
            0
        } else if self.tally.count(Standing::Stuck) > 0 {
            1
        } else {
            2
        };
        let moving = self.tally.count(Standing::Moving);
        (worst, Reverse(moving), Reverse(self.heard()), self.name())
    }

    /// What its row is called: its title, else for cells working together
    /// the cell they gather around, else its short name, else its name.
    /// A title the node reckoned (`title_by` says from what; absent or
    /// "given" it was given) names only cells working together, whose
    /// own name nobody knows: a group reckoned its one cell's quest's
    /// title would read as the session beside it.
    #[must_use]
    pub fn called(&self) -> String {
        let text = |field: &str| {
            let said = self.network[field].as_str();
            said.filter(|said| !said.is_empty())
        };
        let given = text("title_by").is_none_or(|by| by == "given");
        if let Some(title) = text("title").filter(|_| given || self.shape() == "ties") {
            return title.to_owned();
        }
        if let ("ties", Some(lead)) = (self.shape(), self.lead) {
            return lead.to_owned();
        }
        text("short").unwrap_or(self.name()).to_owned()
    }
}

/// A heading's networks: those shown under it, most urgent first, and
/// those its fold holds, the ones that found no room first, then those at
/// rest.
struct Heading<'a> {
    shape: &'a str,
    shown: Vec<Stood<'a>>,
    folded: Vec<Stood<'a>>,
    /// Whether every network its fold holds is at rest.
    rests: bool,
}

/// The listed networks under their headings, the headings in their one
/// order and a shape with no heading of its own after them, by its own
/// word.
fn headings<'a>(survey: &Survey<'a>) -> Vec<Heading<'a>> {
    let mut stood: Vec<Stood> = survey
        .listed()
        .into_iter()
        .map(|network| Stood::of(survey, network))
        .collect();
    stood.sort_by(|one, other| one.rank().cmp(&other.rank()));
    let mut shapes: Vec<&str> = SHAPES.iter().map(|(shape, ..)| *shape).collect();
    for one in &stood {
        if !shapes.contains(&one.shape()) {
            shapes.push(one.shape());
        }
    }
    let mut headings: Vec<Heading> = shapes
        .into_iter()
        .map(|shape| Heading {
            shape,
            shown: Vec::new(),
            folded: Vec::new(),
            rests: true,
        })
        .collect();
    for one in stood {
        let Some(heading) = headings
            .iter_mut()
            .find(|heading| heading.shape == one.shape())
        else {
            continue;
        };
        if survey::rests(&one.tally) {
            heading.folded.push(one);
        } else {
            heading.shown.push(one);
        }
    }
    headings.retain(|heading| {
        let holds = !heading.shown.is_empty() || !heading.folded.is_empty();
        holds || !closed(survey, heading.shape).is_empty()
    });
    fit(&mut headings);
    headings
}

/// Holds the list to what one answer takes. Each heading costs its own
/// row and its fold's; the rows left are dealt a network a heading in
/// turn, most urgent first, and a network left without one goes to its
/// heading's fold, ahead of those at rest.
fn fit(headings: &mut [Heading]) {
    let mut room = MOST_FOLDED.saturating_sub(2 * headings.len());
    let mut takes = vec![0_usize; headings.len()];
    loop {
        let mut dealt = false;
        for (heading, take) in headings.iter().zip(&mut takes) {
            if room > 0 && *take < heading.shown.len() {
                *take += 1;
                room -= 1;
                dealt = true;
            }
        }
        if !dealt {
            break;
        }
    }
    for (heading, take) in headings.iter_mut().zip(takes) {
        if take < heading.shown.len() {
            let mut unshown = heading.shown.split_off(take);
            unshown.append(&mut heading.folded);
            heading.folded = unshown;
            heading.rests = false;
        }
    }
}

/// Networks: its headline and its rows.
#[must_use]
pub fn place(survey: &Survey) -> Made {
    let spoken = survey.spoken;
    let headings = headings(survey);
    let mut rows = Vec::new();
    for heading in &headings {
        rows.push(page::heading(PLACE, heading.shape, &heading_name(spoken, heading.shape)).made());
        for one in &heading.shown {
            rows.push(row(survey, PLACE, one).made());
        }
        let closed = closed(survey, heading.shape).len();
        if heading.folded.is_empty() && closed == 0 {
            continue;
        }
        let cells: usize = heading.folded.iter().map(|one| one.tally.live()).sum();
        let name = if heading.rests {
            spoken.name("agents:at-rest")
        } else {
            let count = spoken.whole(heading.folded.len() + closed);
            spoken.say("agents/moreCount", &[("count", &count)])
        };
        let to = ready::named(&[PLACE, "rest", heading.shape]);
        let id = format!("rest:{}", heading.shape);
        let mark = spoken.glyph(THING).unwrap_or_default();
        let fold = page::fold(PLACE, &id, &name, mark, &to).side(vec![
            said(spoken.count("networks", heading.folded.len() + closed)),
            said(spoken.count("cells", cells)),
        ]);
        rows.push(fold.made());
    }
    // The headings are dealt their room in `fit`; a node saying more
    // shapes than that deals for is still held to what one answer takes.
    let rows = page::bounded(PLACE, rows, spoken);
    page::headed(PLACE, &glance(survey), rows)
}

/// The closed orchestrators, which rest under Orchestrations and nowhere
/// else.
fn closed<'a>(survey: &Survey<'a>, shape: &str) -> &'a [Value] {
    if shape == "orchestration" {
        survey.closed
    } else {
        &[]
    }
}

/// A heading's name, a shape with none of its own by its own word.
fn heading_name(spoken: &Spoken, shape: &str) -> String {
    let known = SHAPES.iter().find(|(known, ..)| *known == shape);
    known.map_or_else(|| shape.to_owned(), |(_, thing, _)| spoken.name(thing))
}

/// What one network of a shape is, in words ("working together"); a
/// shape Networks has no word for by the node's own.
#[must_use]
pub fn shaped(spoken: &Spoken, shape: &str) -> String {
    let known = SHAPES.iter().find(|(known, ..)| *known == shape);
    let said = known.map(|(.., key)| spoken.word(&format!("{THING}/{key}")));
    said.filter(|said| !said.is_empty())
        .unwrap_or_else(|| shape.to_owned())
}

/// Networks at a glance, as Agents' top says it: how many have a cell
/// moving, of how many, and a strip of them, one stroke a network by the
/// worst any of its cells stands, the worst first.
#[must_use]
pub fn glance(survey: &Survey) -> Glance {
    let spoken = survey.spoken;
    let tallies: Vec<Tally> = survey
        .listed()
        .into_iter()
        .map(|network| survey::tally(&survey.cells_of(network)))
        .collect();
    let moving = tallies
        .iter()
        .filter(|tally| tally.count(Standing::Moving) > 0)
        .count();
    let (moving, all) = (spoken.whole(moving), spoken.whole(tallies.len()));
    let said = spoken.say("agents/movingOf", &[("count", &moving), ("all", &all)]);
    let mut worst: Vec<Option<Standing>> = tallies.iter().map(survey::worst).collect();
    // A network of no cells draws the least stroke, after every other.
    worst.sort_by_key(|worst| worst.map_or(usize::MAX, |standing| standing as usize));
    Glance {
        side: vec![page::said(said)],
        graph: strip_of(&worst),
        hue: None,
    }
}

/// A strip of networks, one stroke each by the worst any of its cells
/// stands, a network of no cells the least stroke; it warns while one
/// holds a cell that needs Joel, and there is none of no network.
fn strip_of(worst: &[Option<Standing>]) -> Option<Value> {
    if worst.is_empty() {
        return None;
    }
    let strokes: Vec<f64> = worst
        .iter()
        .map(|worst| worst.and_then(Standing::strip).unwrap_or(0.0))
        .collect();
    let values: Vec<f64> = if strokes.len() > STRIP_MOST {
        (0..STRIP_MOST)
            .map(|at| strokes[at * strokes.len() / STRIP_MOST])
            .collect()
    } else {
        strokes
    };
    let warn = worst.contains(&Some(Standing::Needs));
    Some(json!({"shape": "strip", "values": values, "warn": warn}))
}

/// What a heading's fold holds (`networks/rest/<shape>`): the networks
/// its list had no room for, then those at rest, the one heard from last
/// first, then under Orchestrations the closed orchestrators, each with
/// the acts it has today.
#[must_use]
pub fn rest(survey: &Survey, shape: &str) -> Made {
    let place = ready::named(&[PLACE, "rest", shape]);
    let headings = headings(survey);
    let folded = headings
        .iter()
        .find(|heading| heading.shape == shape)
        .map(|heading| heading.folded.as_slice())
        .unwrap_or_default();
    let mut rows: Vec<Value> = folded
        .iter()
        .map(|one| row(survey, &place, one).made())
        .collect();
    let closed = closed(survey, shape).iter();
    rows.extend(closed.map(|record| rested(survey.words, survey.spoken, &place, record)));
    Made {
        rows: page::bounded(&place, rows, survey.spoken),
        beside: Vec::new(),
    }
}

/// `networks`, each a row in `place`, in the order Networks keeps: by
/// its headings, and under each a cell that needs Joel first, then stuck,
/// then the most moving, then the one heard from last.
#[must_use]
pub fn listed<'a>(survey: &Survey<'a>, place: &str, networks: Vec<&'a Value>) -> Vec<Value> {
    let mut stood: Vec<Stood> = networks
        .into_iter()
        .map(|network| Stood::of(survey, network))
        .collect();
    // A shape Networks has no heading for comes after those it has.
    let heading = |one: &Stood| {
        let known = SHAPES.iter().position(|(shape, ..)| *shape == one.shape());
        known.unwrap_or(SHAPES.len())
    };
    stood.sort_by_key(|one| (heading(one), one.rank()));
    let rows = stood
        .iter()
        .map(|one| row(survey, place, one).made())
        .collect();
    page::bounded(place, rows, survey.spoken)
}

/// A closed orchestrator's row from its record (closed.rs), muted, as
/// today's Closed says it: its name, that it's closed and what its
/// quests spent, with its record as `held.closed`, which is what the
/// shell reopens it from. Reopening opens a window, so it lists no act
/// of the daemon's. It reads the words alone (Agents' own, and the
/// places'), so Cells' search makes one found by name without a survey
/// of the realm (`cells_search.rs`).
pub fn rested(words: &Said, spoken: &Spoken, place: &str, record: &Value) -> Value {
    let one = &record["closed"];
    let address = one["address"].as_str().unwrap_or_default();
    let spent = one["spent"].as_str().filter(|spent| !spent.is_empty());
    let spent = spent.map(|spent| kept(words.fill("allOf", &[("spent", spent)]), 3));
    let side = [Some(kept(words.word("closed"), 4)), spent];
    let name = one["name"].as_str().unwrap_or_default();
    let title = one["title"].as_str().filter(|title| !title.is_empty());
    Row::new(
        place,
        &format!("closed:{address}"),
        "closed-orchestrator",
        name,
    )
    .with("thing", format!("orchestrator:{address}"))
    .marked(spoken.glyph("agents:cells").unwrap_or_default(), "muted")
    .with_some("note", title.map(Value::from))
    .side(side.into_iter().flatten().collect())
    .acts(Vec::new())
    .with("held", json!({"address": address, "closed": one}))
    .made()
}

/// A network's row in `place`.
#[must_use]
pub fn row(survey: &Survey, place: &str, stood: &Stood) -> Row {
    let spoken = survey.spoken;
    let name = stood.name();
    let machines = stood.network["machines"].as_array().map_or(0, Vec::len);
    let side = if survey::rests(&stood.tally) {
        // One at rest says when it was last heard from, which is what it
        // is ordered by.
        Some(stood.heard())
            .filter(|heard| *heard > 0)
            .map(|heard| at(heard, Form::Came))
            .into_iter()
            .collect()
    } else {
        stood.tally.side(survey.words)
    };
    let hue = if survey::rests(&stood.tally) {
        "muted"
    } else {
        page::PROGRAM
    };
    let to = ready::named(&["network", name]);
    let mut acts = vec![page::step_to(&to), page::peek()];
    acts.extend(survey.map.map(|map| page::on_map(map, "network", name)));
    // Only a cell of the network leads it: what a record calls its lead
    // is acted on from this row, so one it doesn't hold is no lead.
    let cells = survey.cells_of(stood.network);
    let lead = stood.network["lead"].as_str().filter(|lead| {
        let mut held = cells.iter();
        held.any(|cell| cell.address.eq_ignore_ascii_case(lead))
    });
    if let ("orchestration", Some(lead)) = (stood.shape(), lead) {
        // Its lead's acts but the lead's own place on the map, since the
        // row is the network's and opens the network's.
        let acts_of = (survey.acts_of)(lead).into_iter();
        acts.extend(acts_of.filter(|act| act["key"] != "verb:agent:map"));
    }
    // A repository's network says which repository, by the key its
    // cells' trees say, so Code's row of it can find how its cells stand
    // here. The name's `repo.` is the whole gate: the node gives that
    // start to a repository's network alone (`Shape::of_group`).
    let mut held = json!({"name": name, "shape": stood.shape()});
    if let Some(key) = network_repository::key(name, &cells) {
        held["repository"] = json!(key);
    }
    Row::new(
        place,
        &format!("network:{name}"),
        "network",
        &stood.called(),
    )
    .with("thing", format!("network:{name}"))
    .with(
        "note",
        vec![
            said(spoken.count("cells", stood.tally.live())),
            said(spoken.count("machines", machines)),
        ],
    )
    .side(side)
    .with_some("graph", survey::strip(&stood.tally))
    .marked(spoken.glyph(THING).unwrap_or_default(), hue)
    .acts(acts)
    .with("drawer", format!("drawer:network:{name}"))
    .with("held", held)
}

#[cfg(test)]
mod tests {
    use std::collections::{HashMap, HashSet};

    use super::*;
    use crate::survey::fixture::{Read, names};

    #[test]
    fn a_repositorys_network_says_which_repository_it_is_of() {
        let read = Read::new();
        let trees = json!([{"repo": "github:joel/kelp", "branch": "tide-tables"}]);
        let cells: Vec<Cell> = (read.survey().cells.iter())
            .map(|cell| Cell {
                trees: &trees,
                ..*cell
            })
            .collect();
        let survey = Survey {
            cells: &cells,
            ..read.survey()
        };
        let held = |made: &Made, name: &str| {
            let row = made.rows.iter().find(|row| row["name"] == name);
            row.expect("the network is listed")["held"].clone()
        };
        assert_eq!(
            held(&place(&survey), "kelp"),
            json!({"name": "repo.kelp", "shape": "repository", "repository": "github:joel/kelp"}),
            "the key its cells' trees name, which is Code's for GitHub as commonly cloned"
        );
        assert_eq!(
            held(&rest(&survey, "repository"), "charts"),
            json!({"name": "repo.charts", "shape": "repository"}),
            "none of its cells works in a tree of charts, so it names none"
        );
    }

    #[test]
    fn a_headings_fold_is_a_place_of_its_own_listing_what_rests() {
        let read = Read::new();
        let survey = read.survey();
        let charts = rest(&survey, "repository");
        assert_eq!(
            names(&charts),
            ["charts"],
            "paused, quiet and dormant: nothing moves"
        );
        let row = &charts.rows[0];
        assert_eq!(
            row["key"],
            json!("row:networks/rest/repository:network:repo.charts")
        );
        assert_eq!(row["place"], json!("networks/rest/repository"));
        assert_eq!(
            row["side"],
            json!([{"as": "came", "at": 1_797_247_200_000_i64}]),
            "one at rest says when it was last heard from"
        );
        assert_eq!(row["hue"], json!("muted"));
        assert_eq!(
            row["graph"]["values"],
            json!([0.3, 0.2, 0.05]),
            "its strip still draws its cells"
        );
        assert_eq!(names(&rest(&survey, "outside")), ["mail"]);
        assert_eq!(names(&rest(&survey, "ties")), Vec::<&str>::new());
    }

    /// A network of one cell, `at` of many.
    fn network(shape: &str, at: usize) -> Value {
        json!({
            "name": format!("{shape}.n{at:04}"), "shape": shape, "short": format!("n{at:04}"),
            "title": null, "cells": [format!("C{at:05}")], "machines": ["heron"],
            "heard": 1_797_200_000_000_i64 + i64::try_from(at).expect("a small count"),
        })
    }

    #[test]
    fn five_thousand_cells_in_a_thousand_networks_fit_one_answer() {
        let read = Read::new();
        let addresses: Vec<String> = (0..5000).map(|at| format!("C{at:05}")).collect();
        let cells: Vec<Cell> = addresses
            .iter()
            .enumerate()
            .map(|(at, address)| Cell {
                address,
                name: "A Cell",
                session: "s-cell",
                machine: "heron",
                standing: if at % 5 == 0 {
                    Standing::Moving
                } else {
                    Standing::Quiet
                },
                trees: survey::NO_TREES,
            })
            .collect();
        let networks: Vec<Value> = (0..1000)
            .map(|at| network(["ties", "repository", "tree"][at % 3], at))
            .collect();
        let survey = Survey {
            networks: networks.iter().collect(),
            cells: &cells,
            ..read.survey()
        };
        let made = place(&survey);
        assert_eq!(
            made.rows.len(),
            MOST_FOLDED,
            "no answer holds more than 50 rows"
        );
        let folds: Vec<&Value> = made
            .rows
            .iter()
            .filter(|row| row["kind"] == "fold")
            .collect();
        assert_eq!(folds.len(), 3, "a fold a heading");
        assert_eq!(
            folds[0]["name"],
            json!("319 More"),
            "a fold holding networks that move doesn't say they rest"
        );
        assert_eq!(folds[0]["side"][0], json!({"said": "319 networks"}));
        let moving = rest(&survey, "ties");
        assert_eq!(moving.rows.len(), MOST_FOLDED);
        assert_eq!(
            moving.rows[49]["name"],
            json!("270 more \u{b7} type to find")
        );
        assert_eq!(
            moving.rows[0]["hue"],
            json!("program"),
            "those that found no room come before those at rest"
        );
    }

    #[test]
    fn cells_working_together_with_no_title_are_named_by_their_lead() {
        let read = Read::new();
        let ties = json!({
            "name": "ties.reef02", "shape": "ties", "short": "ties.reef02", "title": "",
            "lead": "reef02", "cells": ["REEF01", "REEF02"], "machines": ["heron", "osprey"],
        });
        let survey = Survey {
            networks: vec![&ties],
            ..read.survey()
        };
        let made = place(&survey);
        assert_eq!(names(&made), ["Working Together", "Reef Survey"]);
    }

    #[test]
    fn shapes_past_what_fifty_rows_hold_end_on_how_to_find_the_rest() {
        let read = Read::new();
        let shaped: Vec<Value> = (0..40)
            .map(|at| {
                json!({
                    "name": format!("made-up-{at}.one"), "shape": format!("made-up-{at}"),
                    "cells": ["REEF02"], "machines": ["heron"],
                })
            })
            .collect();
        let survey = Survey {
            networks: shaped.iter().collect(),
            ..read.survey()
        };
        let made = place(&survey);
        assert_eq!(
            made.rows.len(),
            50,
            "a heading and a network each, held to fifty"
        );
        assert_eq!(
            made.rows[49]["kind"], "heading",
            "the last says how to find the rest: {}",
            made.rows[49]
        );
    }

    #[test]
    fn a_title_the_node_reckoned_names_only_cells_working_together() {
        let read = Read::new();
        let survey = read.survey();
        let group = |by: Value, short: &str| {
            json!({
                "name": "group.harbour", "shape": "group", "short": short,
                "title": "Mend the Nets", "title_by": by, "cells": ["NETS01"],
            })
        };
        let ties = json!({
            "name": "ties.reef02", "shape": "ties", "short": "ties.reef02",
            "title": "Chart the Reef", "title_by": "quests", "lead": "reef02",
            "cells": ["REEF01", "REEF02"],
        });
        let networks = [
            (group(json!("given"), "#harbour"), "Mend the Nets"),
            (group(Value::Null, "#harbour"), "Mend the Nets"),
            (group(json!("quests"), "#harbour"), "#harbour"),
            (group(json!("repository"), ""), "group.harbour"),
            (ties, "Chart the Reef"),
        ];
        for (network, called) in &networks {
            assert_eq!(
                Stood::of(&survey, network).called(),
                *called,
                "a title by {} names a {}",
                network["title_by"],
                network["shape"]
            );
        }
    }

    /// One closed orchestrator's record, as closed.rs makes it.
    fn closed_orchestrators() -> Vec<Value> {
        let listed = [json!({
            "quest": "QEST-MOORNG", "address": "MOORNG", "title": "Winter Moorings",
            "short": "Moorings",
        })];
        let family = |_: &str| Some("$14.20".to_owned());
        let known = crate::closed::Known {
            family: &family,
            there: &|_| true,
        };
        crate::closed::closed(&listed, &HashMap::new(), &HashSet::new(), &known)
    }

    #[test]
    fn an_orchestration_keeps_its_acts_and_a_closed_one_rests_under_its_heading() {
        let read = Read::new();
        let acts = |lead: &str| {
            vec![
                json!({"key": "verb:agent:talk", "to": lead}),
                json!({"key": "verb:agent:map", "open": "its lead's own place"}),
            ]
        };
        let closed = closed_orchestrators();
        let survey = Survey {
            acts_of: &acts,
            closed: &closed,
            ..read.survey()
        };
        let made = place(&survey);
        let row = |key: &str| {
            let found = made.rows.iter().find(|row| row["key"] == key);
            found
                .unwrap_or_else(|| panic!("Networks holds {key}"))
                .clone()
        };
        assert_eq!(
            row("row:networks:network:orchestration.tide01")["acts"],
            json!([
                {"key": "verb:more", "step": "rows", "to": "network/orchestration.tide01"},
                {"key": "verb:details", "step": "drawer"},
                {"key": "verb:agent:map",
                 "open": "https://tide.example/map#network=orchestration.tide01"},
                {"key": "verb:agent:talk", "to": "TIDE01"},
            ]),
            "stepping in, Peek and its own place on the map, then what its lead does today"
        );
        let mut led = survey
            .network("orchestration.tide01")
            .expect("Tide Tables")
            .clone();
        led["lead"] = json!("LAMP01");
        let stood = Stood::of(&survey, &led);
        assert_eq!(
            super::row(&survey, PLACE, &stood).made()["acts"]
                .as_array()
                .map(Vec::len),
            Some(3),
            "a lead the network doesn't hold lends its row no act"
        );
        assert_eq!(
            row("row:networks:rest:orchestration")["side"],
            json!([{"said": "1 network"}, {"said": "0 cells"}]),
            "the closed orchestrator is what rests there"
        );
        let rested = rest(&survey, "orchestration");
        assert_eq!(
            rested.rows,
            vec![json!({
                "key": "row:networks/rest/orchestration:closed:MOORNG",
                "place": "networks/rest/orchestration", "kind": "closed-orchestrator",
                "thing": "orchestrator:MOORNG", "name": "Moorings", "note": "Winter Moorings",
                "glyph": "agent", "hue": "muted", "depth": 0,
                "side": [{"said": "closed", "keep": 4}, {"said": "$14.20 in all", "keep": 3}],
                "acts": [],
                "held": {"address": "MOORNG", "closed": closed[0]["closed"]},
            })],
            "said as today's Closed says it, with the record the shell reopens it from"
        );
    }

    #[test]
    fn closed_orchestrators_rest_under_their_heading_though_none_is_open() {
        let read = Read::new();
        let closed = closed_orchestrators();
        let mut survey = Survey {
            closed: &closed,
            ..read.survey()
        };
        survey
            .networks
            .retain(|network| network["shape"] != "orchestration");
        let made = place(&survey);
        let keys: Vec<&str> = made
            .rows
            .iter()
            .filter_map(|row| row["key"].as_str())
            .collect();
        assert!(
            keys.contains(&"row:networks:heading:orchestration"),
            "Orchestrations is headed for the closed alone: {keys:?}"
        );
        let fold = made
            .rows
            .iter()
            .find(|row| row["key"] == "row:networks:rest:orchestration");
        let fold = fold.expect("and its fold holds them");
        assert_eq!(fold["name"], "At Rest", "all of it rests");
        assert_eq!(
            fold["side"],
            json!([{"said": "1 network"}, {"said": "0 cells"}]),
            "counted as the one it is"
        );
    }
}
