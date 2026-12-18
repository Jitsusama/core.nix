//! The top of Agents, the place `mycelium`: the whole answering as one
//! thing. Eight rows that never grow or change their order, seven parts
//! (Cells, Networks, Machines, AI Spend, Footprint, Health, Landed) and
//! Start New Work, each part saying how it stands in a few words and a
//! small graph and stepping in to its own place. No row here is a
//! cell's, however many cells there are.
//!
//! Beside the rows it makes what's watched by key: Home's row for the
//! whole (`summary:mycelium`), the only thing made while the launcher
//! is shut, and each part's drawer (`drawer:mycelium:<part>`).
//!
//! A part is made by the module that knows it (`PARTS`). One with
//! nothing read of it yet says "…", the kit's word for not read yet,
//! so its row keeps its place and the eight stay eight.
//!
//! The seven are made once a realm (`parts`), of one reading of it
//! (surveyed.rs's `surveying`), so Home's row, made every few seconds
//! while the launcher is shut, reads the realm once for all of them.

use serde_json::{Value, json};

use crate::ready::{self, Made};
use crate::realm::{Cell, Realm};
use crate::said::fill;
use crate::standing::Standing;
use crate::survey::Survey;
use crate::tally::Tally;
use crate::{cell_row, cells_place, clock, surveyed};

/// The place's name.
pub const PLACE: &str = "mycelium";

/// The start of the key of what's watched of the whole beside its rows:
/// `summary:mycelium`, and `drawer:mycelium:<part>`.
pub const SUMMARY: &str = "summary:mycelium";
pub const DRAWER: &str = "drawer:mycelium:";

/// How many days of landings Landed's spark draws.
const LANDED_DAYS: i64 = 20;

/// How many cells each of the Cells drawer's two lists names.
const DRAWN_MOST: usize = 3;

/// The share of a cap from which it warns, and from which it's spent.
const CAP_WARNS: f64 = 0.8;
const CAP_SPENT: f64 = 1.0;

const DAY_MS: i64 = 86_400_000;

/// How one part stands: what its row says at its right, the graph it
/// draws, and the facts it gives its own drawer and Home's. A mark or a
/// role here is said only where it isn't the part's usual one, as
/// Health's are while something is wrong.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Part {
    pub side: Vec<Value>,
    pub graph: Option<Value>,
    pub glyph: Option<&'static str>,
    pub hue: Option<&'static str>,
    pub facts: Vec<Value>,
    /// Facts only its own drawer says, after `facts`, and the detail
    /// that drawer folds away: neither is Home's.
    pub drawn: Vec<Value>,
    pub nerd: Vec<Value>,
}

/// A part as the top lists it: its row's id, the vocabulary's id of its
/// name and mark under `agents`, the place it steps in to, its usual
/// role, and what makes it of the realm and the seven's one reading.
struct Listed {
    id: &'static str,
    word: &'static str,
    to: &'static str,
    hue: &'static str,
    of: fn(&Realm, &Survey) -> Part,
}

/// The seven parts, in the one order every level of the mycelium keeps.
const PARTS: [Listed; 7] = [
    Listed {
        id: "cells",
        word: "cells",
        to: cells_place::PLACE,
        hue: "program",
        of: |realm, _| cells(realm),
    },
    Listed {
        id: "networks",
        word: "networks",
        to: "networks",
        hue: "program",
        of: surveyed::networks_part,
    },
    Listed {
        id: "machines",
        word: "machines",
        to: "machines",
        hue: "machine",
        of: surveyed::machines_part,
    },
    Listed {
        id: "spend",
        word: "spend",
        to: "spend",
        hue: "program",
        of: |realm, _| spend(realm),
    },
    Listed {
        id: "footprint",
        word: "footprint",
        to: "footprint",
        hue: "machine",
        of: surveyed::footprint_part,
    },
    Listed {
        id: "health",
        word: "health",
        to: "health",
        hue: "program",
        of: surveyed::health_part,
    },
    Listed {
        id: "landed",
        word: "landed",
        to: "landed",
        hue: "program",
        of: |realm, _| landed(realm),
    },
];

/// The seven parts as `realm` has them, in the order of `PARTS`: made
/// when first asked for and kept while the realm stands (realm.rs).
fn parts<'a>(realm: &'a Realm) -> &'a [Part] {
    let made = |survey: &Survey| PARTS.iter().map(|part| (part.of)(realm, survey)).collect();
    realm.top(|| surveyed::surveying(realm, made))
}

/// Start New Work, the eighth row: an act, so it says nothing at its
/// right and only steps in.
const START: (&str, &str) = ("start", "start-new-work");

/// A part nothing reads yet: its row says so and keeps its place.
fn unread(realm: &Realm) -> Part {
    Part {
        side: vec![json!({"said": realm.inputs.words.agents.word("unread")})],
        ..Part::default()
    }
}

/// Cells: how many need him, are moving and live, as Cells' own
/// headline says it, over a strip of how each live cell stands.
fn cells(realm: &Realm) -> Part {
    let words = &realm.inputs.words;
    let tally = Tally::of(realm.cells());
    let live = Tally::of(realm.live());
    Part {
        side: cells_place::side(&tally, realm),
        graph: Some(tally.strip()),
        facts: vec![json!({
            "name": words.names.word("cells"),
            "said": Tally::said(&live.each(&words.agents)),
        })],
        ..Part::default()
    }
}

/// The share a cap's line says, "84%" as 0.84, or none where it says
/// dollars for want of an allowance.
fn share(line: &Value) -> Option<f64> {
    let percent = line["side"].as_str()?.strip_suffix('%')?;
    Some(percent.trim().parse::<f64>().ok()? / 100.0)
}

/// The role a cap's share is said in, none while it has room.
fn cap_hue(share: f64) -> Option<&'static str> {
    if share >= CAP_SPENT {
        Some("alert")
    } else if share >= CAP_WARNS {
        Some("warning")
    } else {
        None
    }
}

/// AI Spend, as spend-watch says it of everything, not the cells'
/// alone: today's dollars and how that is against a usual day, then the
/// fullest cap by its own name. While the screen is shared it says no
/// amount, only how the day stands, as spend-watch's quiet lines do.
fn spend(realm: &Realm) -> Part {
    let words = &realm.inputs.words;
    let Some(watch) = realm.inputs.spend.as_ref() else {
        return unread(realm);
    };
    let against = |word: &str| match word {
        "usual" => words.spend.word("asUsual").to_owned(),
        other => other.to_owned(),
    };
    let today = watch["today"].as_str().unwrap_or("");
    let (dollars, stands) = today.split_once(" \u{b7} ").unwrap_or((today, ""));
    let (dollars, stands) = if realm.inputs.sharing {
        // The day's own line among the quiet ones, which a finding that
        // wants a look comes ahead of.
        let quiet = watch["quiet"].as_array().into_iter().flatten();
        let day = quiet.into_iter().find(|line| line["key"] == "quiet:today");
        ("", day.and_then(|line| line["side"].as_str()).unwrap_or(""))
    } else {
        (dollars, stands)
    };
    let stands = against(stands);
    let cap = watch["now"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|line| {
            line["key"]
                .as_str()
                .is_some_and(|key| key.starts_with("cap:"))
        })
        .filter_map(|line| Some((share(line)?, line)))
        .max_by(|one, other| one.0.total_cmp(&other.0));
    let mut side = Vec::new();
    if !dollars.is_empty() {
        side.push(json!({"said": dollars, "keep": 3}));
    }
    if !stands.is_empty() {
        side.push(json!({"said": stands, "keep": 1}));
    }
    let said: Vec<&str> = [dollars, &stands]
        .into_iter()
        .filter(|part| !part.is_empty())
        .collect();
    let mut facts = vec![json!({
        "name": words.names.word("spend"),
        "said": if said.is_empty() { words.agents.word("unread").to_owned() }
            else { said.join(" \u{b7} ") },
    })];
    if let Some((share, line)) = cap {
        let (name, percent) = (text(line, "name"), text(line, "side"));
        let mut item = json!({"said": format!("{name} {percent}"), "keep": 2});
        let mut fact = json!({"name": name, "said": percent, "figure":
            {"shape": "stroke", "values": [share.min(1.0)], "warn": share >= CAP_WARNS}});
        if let Some(hue) = cap_hue(share) {
            item["hue"] = json!(hue);
            fact["hue"] = json!(hue);
        }
        side.push(item);
        facts.push(fact);
    }
    if side.is_empty() {
        return unread(realm);
    }
    Part {
        side,
        facts,
        ..Part::default()
    }
}

/// A record's text at `field`, "" where it has none.
fn text<'a>(record: &'a Value, field: &str) -> &'a str {
    record[field].as_str().unwrap_or("")
}

/// Landed: how many landed today, over how many did each of the last
/// twenty days, as the daemon's own count of landings by day has them.
fn landed(realm: &Realm) -> Part {
    let words = &realm.inputs.words;
    let (records, _) = realm.inputs.landed();
    let days = records
        .iter()
        .rev()
        .find(|record| record["kind"] == "landed-days")
        .map_or(&Value::Null, |record| &record["days"]);
    // More in a day than a u32 holds is drawn as that many.
    let counts: Vec<u32> = (0..LANDED_DAYS)
        .rev()
        .map(|ago| clock::date_of(realm.now_ms - ago * DAY_MS))
        .map(|day| days[day.as_str()].as_u64().unwrap_or(0))
        .map(|count| u32::try_from(count).unwrap_or(u32::MAX))
        .collect();
    let today = counts.last().copied().unwrap_or(0);
    let most = counts.iter().copied().max().unwrap_or(0).max(1);
    let said = if today == 0 {
        words.agents.word("noneToday").to_owned()
    } else {
        words
            .agents
            .fill("todayCount", &[("count", &today.to_string())])
    };
    let values: Vec<f64> = counts
        .iter()
        .map(|count| f64::from(*count) / f64::from(most))
        .collect();
    Part {
        side: vec![json!({ "said": said })],
        graph: Some(json!({"shape": "spark", "values": values, "warn": false})),
        facts: vec![json!({"name": words.names.word("landed"), "said": said})],
        ..Part::default()
    }
}

/// The row of the part `listed`, as `part` has it.
fn row(realm: &Realm, listed: &Listed, part: &Part) -> Value {
    let words = &realm.inputs.words;
    let mut row = json!({
        "key": ready::key(PLACE, listed.id),
        "place": PLACE,
        "kind": "part",
        "name": words.names.word(listed.word),
        "depth": 0,
        "glyph": part.glyph.unwrap_or_else(|| words.part_glyphs.word(listed.word)),
        "hue": part.hue.unwrap_or(listed.hue),
        "side": part.side,
        "acts": [cells_place::step(listed.to)],
    });
    // A drawer only where it says more than the row does.
    if drawn(realm, listed, part).is_some() {
        row["drawer"] = json!(format!("{DRAWER}{}", listed.id));
        if let Some(acts) = row["acts"].as_array_mut() {
            acts.push(json!({"key": "verb:details", "step": "drawer"}));
        }
    }
    if let Some(graph) = &part.graph {
        row["graph"] = graph.clone();
    }
    row
}

/// How the whole says it stands: how many of its live cells are moving,
/// over the strip of how each stands.
fn head(realm: &Realm) -> Value {
    let tally = Tally::of(realm.cells());
    json!({
        "said": tally.moving_of(&realm.inputs.words.agents),
        "graph": tally.strip(),
    })
}

/// The place's eight rows and its headline.
pub fn made(realm: &Realm, rest: &[String]) -> Option<Made> {
    if !rest.is_empty() {
        return None;
    }
    let words = &realm.inputs.words;
    let mut rows: Vec<Value> = PARTS
        .iter()
        .zip(parts(realm))
        .map(|(listed, part)| row(realm, listed, part))
        .collect();
    let (id, word) = START;
    rows.push(json!({
        "key": ready::key(PLACE, id),
        "place": PLACE,
        "kind": "part",
        "name": words.names.word(word),
        "depth": 0,
        "glyph": words.part_glyphs.word(word),
        "hue": "action",
        "side": [],
        "acts": [cells_place::step(id)],
    }));
    Some(Made {
        rows,
        beside: vec![ready::head(PLACE, &head(realm))],
    })
}

/// Home's row for the whole: how many are moving and what the agents
/// spent today,
/// whether anything waits on him, Map where the realm has one, and a
/// drawer of every part's facts, which is titled by its row's own name,
/// as a drawer that says no title is.
pub fn summary(realm: &Realm, rest: &str) -> Option<Value> {
    if !rest.is_empty() {
        return None;
    }
    let words = &realm.inputs.words;
    let tally = Tally::of(realm.cells());
    let moving = tally.moving_of(&words.agents);
    // Today's dollars are the agents' own, every pi session's together
    // as spend-watch sums them (`agentsToday`), and never the day's
    // whole AI spend, which AI Spend's row says inside: beside how many
    // are moving, on a row named Agents, the whole would read as theirs.
    // None while the screen is shared, and none while spend-watch says
    // none of it or is unread, when the whole never stands in.
    let watch = realm.inputs.spend.as_ref();
    let spent = watch
        .filter(|_| !realm.inputs.sharing)
        .and_then(|watch| watch["agentsToday"].as_str())
        .filter(|spent| !spent.is_empty())
        .map(|spent| words.agents.fill("today", &[("spent", spent)]));
    // The answers he hasn't read lead, as Home says them today: they
    // are his to read, and a cell that answered asks nothing.
    let unread = realm.unread_all().len();
    let answers = match unread {
        0 => None,
        1 => Some(words.agents.fill("answerCount", &[("count", "1")])),
        many => Some(
            words
                .agents
                .fill("answersCount", &[("count", &many.to_string())]),
        ),
    };
    let mut side: Vec<Value> = answers
        .map(|said| json!({"said": said, "keep": 3}))
        .into_iter()
        .collect();
    side.push(json!({"said": moving, "keep": 1}));
    side.extend(spent.map(|spent| json!({"said": spent, "keep": 2})));
    let facts = parts(realm).iter().flat_map(|part| part.facts.iter());
    let facts: Vec<Value> = facts.cloned().collect();
    // Its line is what it last said; while the node doesn't answer its
    // side leads with that, so Home says first that the rest is old.
    let said = Tally::said(&side);
    let away = crate::page::away(realm).into_iter().flatten();
    let side: Vec<Value> = away.chain(side).collect();
    let mut summary = json!({
        "said": said,
        "side": side,
        "waits": tally.count(Standing::Needs) > 0,
        "graph": tally.strip(),
        "drawer": {"facts": facts},
    });
    // Home's row opens the whole on the realm's map, where there is one.
    if let Some(map) = &realm.inputs.map {
        summary["acts"] = json!([{"key": "verb:agent:map", "open": map}]);
    }
    Some(json!({"key": SUMMARY, "kind": "summary", "summary": summary}))
}

/// A cell's name as its row says it, and its row.
fn named(realm: &Realm, cell: &Cell) -> (String, Value) {
    let row = cell_row::row(realm, cell, PLACE, None);
    (text(&row, "name").to_owned(), row)
}

/// The facts of Cells' drawer: the cells that need him, the longest
/// wait first, each with what it asks, then those he was with last.
fn cells_drawn(realm: &Realm) -> Vec<Value> {
    let words = &realm.inputs.words;
    let mut needing: Vec<&Cell> = realm.standing(Standing::Needs).collect();
    cell_row::in_order(&mut needing, realm);
    let mut facts = Vec::new();
    for (at, cell) in needing.into_iter().take(DRAWN_MOST).enumerate() {
        if at == 0 {
            facts.push(json!({"heading": words.names.word("cells:need-you")}));
        }
        let (name, row) = named(realm, cell);
        let asks = Tally::said(row["note"].as_array().map_or(&[], Vec::as_slice));
        facts.push(json!({"name": name, "said": asks, "words": true, "hue": "alert"}));
    }
    let lately = realm
        .desk
        .lately(realm.now_ms)
        .filter_map(|(address, at)| Some((realm.cell(address)?, at)))
        .filter(|(cell, _)| cell.stands.lives())
        .take(DRAWN_MOST);
    for (at, (cell, when)) in lately.enumerate() {
        if at == 0 {
            facts.push(json!({"heading": words.names.word("cells:lately")}));
        }
        facts.push(json!({"name": named(realm, cell).0, "as": "ago", "at": when}));
    }
    facts
}

/// Whether the part `listed`'s drawer, holding `facts`, says more than
/// its row: Cells' while it names anyone, and any other's while it
/// holds a fact beyond the one named as the part, which only says its
/// row's side again (B3QV1X's ruling, 2026-12-14).
fn says_more(realm: &Realm, listed: &Listed, facts: &[Value]) -> bool {
    if listed.id == "cells" {
        return !facts.is_empty();
    }
    let name = realm.inputs.words.names.word(listed.word);
    facts.iter().any(|fact| fact["name"] != name)
}

/// The facts the drawer of the part `listed` holds, `part` being what
/// it says now: Cells' name who needs him and whom he was with; any
/// other's are those its part gives Home's, then those only its own
/// drawer says. None for a part whose drawer would only say its row
/// again, having no detail folded away either.
fn drawn(realm: &Realm, listed: &Listed, part: &Part) -> Option<Vec<Value>> {
    let mut facts = if listed.id == "cells" {
        cells_drawn(realm)
    } else {
        part.facts.clone()
    };
    facts.extend(part.drawn.iter().cloned());
    (says_more(realm, listed, &facts) || !part.nerd.is_empty()).then_some(facts)
}

/// The drawer of the part `id`, where it says more than its row.
pub fn drawer(realm: &Realm, id: &str) -> Option<Value> {
    let words = &realm.inputs.words;
    let at = PARTS.iter().position(|listed| listed.id == id)?;
    let (listed, part) = (&PARTS[at], parts(realm).get(at)?);
    let facts = drawn(realm, listed, part)?;
    let mut drawer = json!({"title": words.names.word(listed.word), "facts": facts});
    if !part.nerd.is_empty() {
        drawer["nerd"] = json!(part.nerd);
    }
    // Only Cells has words for what it's of; a realm with no name, as on
    // a machine with no node, has none to say either.
    let eyebrow = words.cells.word("eyebrow");
    if id == "cells" && !realm.named.is_empty() && !eyebrow.is_empty() {
        drawer["eyebrow"] = json!(fill(eyebrow, &[("realm", realm.named)]));
    }
    Some(json!({"key": format!("{DRAWER}{id}"), "kind": "drawer", "drawer": drawer}))
}

#[cfg(test)]
#[path = "mycelium_once_tests.rs"]
mod once_tests;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::contract;

    #[test]
    fn the_top_is_made_as_the_contract_writes_it() {
        let drawers = [
            SUMMARY,
            "drawer:mycelium:cells",
            "drawer:mycelium:machines",
            "drawer:mycelium:spend",
        ];
        contract::holds(PLACE, &drawers);
    }

    #[test]
    fn home_counts_the_answers_he_hasnt_read_ahead_of_all_else() {
        let said = |inputs: &crate::inputs::Inputs| {
            contract::made_of(inputs, PLACE, &[SUMMARY])[SUMMARY]["summary"]["said"].clone()
        };
        let talk = |realm: &mut Value, address: &str, lines: &[Value]| {
            realm["talk"][format!("{address}/talk-1797249100000")] = json!({"kind": "talk",
                "address": address, "id": "talk-1797249100000", "lines": lines});
        };
        let asked = json!({"stage": "delivered", "from": "joel",
            "at": "2026-12-14T11:51:40.000Z", "text": "is the skiff bailed?"});
        let replied = json!({"stage": "replied", "at": "2026-12-14T11:53:00.000Z",
            "text": "Dry as a bone."});
        let two = contract::inputs_but(|realm| {
            talk(realm, "SKIF01", &[asked.clone(), replied.clone()]);
        });
        assert_eq!(
            said(&two),
            "2 answers \u{b7} 3 of 12 moving \u{b7} $214 today",
            "each cell's unread answer is counted"
        );
        let read = json!({"stage": "read", "by": "joel", "at": "2026-12-14T11:54:00.000Z"});
        let one = contract::inputs_but(|realm| {
            talk(
                realm,
                "SKIF01",
                &[asked.clone(), replied.clone(), read.clone()],
            );
        });
        assert_eq!(
            said(&one),
            "1 answer \u{b7} 3 of 12 moving \u{b7} $214 today",
            "one he read is counted no more"
        );
        let none = contract::inputs_but(|realm| realm["talk"] = json!({}));
        assert_eq!(
            said(&none),
            "3 of 12 moving \u{b7} $214 today",
            "and with none unread the count is left out"
        );
        // Lately leads with them newest first: SKIF01 answered a minute
        // after KELP01, LAMP02's answer says a time a year ahead, which
        // leads until he reads it, and REEF02's says none, so it comes last.
        let ahead = json!({"stage": "replied", "at": "2027-12-14T12:00:00.000Z", "text": "Lit."});
        let untimed = json!({"stage": "replied", "text": "Counted."});
        let four = contract::inputs_but(|realm| {
            talk(realm, "SKIF01", &[asked.clone(), replied.clone()]);
            talk(realm, "LAMP02", &[asked.clone(), ahead.clone()]);
            talk(realm, "REEF02", &[asked.clone(), untimed.clone()]);
        });
        let cells = contract::made_of(&four, "cells", &[]);
        let mut answered: Vec<(i64, &str)> = cells
            .values()
            .map(|record| &record["row"])
            .filter(|row| {
                let side = row["side"].as_array();
                side.is_some_and(|side| side.iter().any(|item| item["said"] == "answered"))
            })
            .filter_map(|row| Some((row["order"].as_i64()?, row["held"]["address"].as_str()?)))
            .collect();
        answered.sort_unstable();
        assert_eq!(
            answered
                .iter()
                .map(|(_, address)| *address)
                .collect::<Vec<_>>(),
            ["LAMP02", "SKIF01", "KELP01", "REEF02"],
            "the newest answer first by its session's own word, one with no time last"
        );
    }

    #[test]
    fn a_part_whose_drawer_would_only_say_its_row_again_has_none() {
        let drawers = [
            "drawer:mycelium:cells",
            "drawer:mycelium:networks",
            "drawer:mycelium:spend",
            "drawer:mycelium:landed",
        ];
        let made = contract::made(PLACE, &drawers);
        for part in ["cells", "spend"] {
            let row = &made[&format!("row:mycelium:{part}")]["row"];
            assert!(
                made.contains_key(&format!("drawer:mycelium:{part}"))
                    && row["drawer"] == format!("drawer:mycelium:{part}")
                    && row["acts"][1]["key"] == "verb:details",
                "{part}'s drawer says more than its row, so it is served and peeked at: {row}"
            );
        }
        for part in ["networks", "landed"] {
            let row = &made[&format!("row:mycelium:{part}")]["row"];
            assert!(
                !made.contains_key(&format!("drawer:mycelium:{part}"))
                    && row.get("drawer").is_none()
                    && row["acts"].as_array().map(Vec::len) == Some(1),
                "{part}'s drawer would say its side again, so there is none to peek at: {row}"
            );
        }
    }

    #[test]
    fn the_top_is_eight_rows_however_many_cells_there_are() {
        let inputs = contract::inputs();
        let now = contract::now_ms();
        let rows = inputs.knowing(0, |known| {
            made(&Realm::of(&inputs, known, now), &[])
                .expect("the top is made")
                .rows
        });
        let ids: Vec<&str> = rows
            .iter()
            .filter_map(|row| row["key"].as_str()?.rsplit(':').next())
            .collect();
        assert_eq!(
            ids,
            [
                "cells",
                "networks",
                "machines",
                "spend",
                "footprint",
                "health",
                "landed",
                "start"
            ]
        );
        assert!(
            rows.iter().all(|row| row["kind"] == "part"),
            "none of them is a cell's row"
        );
    }

    #[test]
    fn a_node_away_is_said_beside_every_headline_and_leads_homes_row() {
        let mut inputs = contract::inputs();
        let answering = contract::made_of(&inputs, "cells", &["summary:mycelium"]);
        inputs.measured.away = Some(contract::now_ms() - 90_000);
        let away = json!([
            {"said": "tide not answering", "hue": "warning", "keep": 2},
            {"as": "lasted", "at": contract::now_ms() - 90_000},
        ]);
        let watched = ["summary:mycelium"];
        for place in ["mycelium", "cells", "lens/standing/moving", "cell/TIDE01"] {
            let made = contract::made_of(&inputs, place, &watched);
            let head = &made[&format!("head:{place}")]["head"];
            assert_eq!(
                head["side"], away,
                "{place}'s headline says its node is away"
            );
        }
        let made = contract::made_of(&inputs, "cells", &watched);
        let home = |made: &std::collections::BTreeMap<String, Value>| {
            made["summary:mycelium"]["summary"].clone()
        };
        let (was, is) = (home(&answering), home(&made));
        let items = |side: &Value| side.as_array().cloned().unwrap_or_default();
        let led: Vec<Value> = [items(&away), items(&was["side"])].concat();
        assert_eq!(
            items(&is["side"]),
            led,
            "Home's row leads with it, ahead of what its side said"
        );
        assert_eq!(
            (&is["said"], &is["graph"]),
            (&was["said"], &was["graph"]),
            "and what it last said stands as it stood"
        );
        let rows = |made: &std::collections::BTreeMap<String, Value>| -> Vec<Value> {
            let rows = made.iter().filter(|(key, _)| key.starts_with("row:"));
            rows.map(|(_, record)| record.clone()).collect()
        };
        assert_eq!(rows(&made), rows(&answering), "no row moves for it");
        assert!(
            answering["head:cells"]["head"].get("side").is_none(),
            "and a headline has no side while the node answers"
        );
    }

    #[test]
    fn home_says_what_the_agents_spent_today_and_never_the_whole_days_ai_spend() {
        // The seam's day: $612 of AI spend in all, $214 of it the agents'.
        let home = |change: &dyn Fn(&mut Value)| {
            let inputs = contract::inputs_but(|realm| change(&mut realm["spend"]));
            contract::made_of(&inputs, PLACE, &[SUMMARY])[SUMMARY]["summary"].clone()
        };
        let whole = json!({"name": "AI Spend", "said": "$612 today \u{b7} as usual"});
        let said = home(&|_| {});
        assert_eq!(
            (&said["said"], &said["side"][2], &said["drawer"]["facts"][3]),
            (
                &json!("1 answer \u{b7} 3 of 12 moving \u{b7} $214 today"),
                &json!({"said": "$214 today", "keep": 2}),
                &whole
            ),
            "Home's row says what every session together spent, and the day's whole AI spend \
             only under AI Spend's name in its drawer"
        );
        for unsaid in [json!(""), Value::Null, json!(214)] {
            let said = home(&|spend| spend["agentsToday"] = unsaid.clone());
            assert_eq!(
                (&said["said"], &said["drawer"]["facts"][3]),
                (&json!("1 answer \u{b7} 3 of 12 moving"), &whole),
                "with the agents' spend unsaid ({unsaid}) Home's row says no dollars: the \
                 whole day's never stand in for it, and it never reads as zero"
            );
        }
        let unread = contract::inputs_but(|realm| realm["spend"] = Value::Null);
        let said = contract::made_of(&unread, PLACE, &[SUMMARY])[SUMMARY]["summary"].clone();
        assert_eq!(
            said["said"], "1 answer \u{b7} 3 of 12 moving",
            "and none while spend-watch is unread"
        );
    }

    #[test]
    fn a_shared_screen_says_no_amount_and_no_watch_says_not_read_yet() {
        let mut inputs = contract::inputs();
        let now = contract::now_ms();
        inputs.sharing = true;
        if let Some(quiet) = inputs.spend.as_mut().map(|watch| &mut watch["quiet"]) {
            let finding = json!({"key": "quiet:finding:burn", "name": "Burn", "side": "91%"});
            *quiet = json!([finding, quiet[0]]);
        }
        inputs.knowing(0, |known| {
            let realm = Realm::of(&inputs, known, now);
            let said = Tally::said(&spend(&realm).side);
            assert!(!said.contains('$'), "no dollars while shared: {said}");
            assert!(
                said.starts_with("as usual"),
                "how the day stands, not a finding that leads the quiet lines: {said}"
            );
            let home = summary(&realm, "").expect("Home's row");
            assert_eq!(
                home["summary"]["side"].as_array().map(Vec::len),
                Some(2),
                "nor on Home's row, which says the answer unread and how many move: {home}"
            );
        });
        // Every place that says an amount, whole: no served word holds one.
        let watched = ["drawer:cell:TIDE01", "summary:mycelium"];
        for place in ["cell/TIDE01", "lens/costliest", "cells", "mycelium"] {
            for (key, record) in contract::made_of(&inputs, place, &watched) {
                assert!(
                    !record.to_string().contains('$'),
                    "{key} says an amount while the screen is shared: {record}"
                );
            }
        }
        let costliest = contract::made_of(&inputs, "lens/costliest", &[]);
        let first = costliest
            .values()
            .min_by_key(|record| record["row"]["order"].as_i64().unwrap_or(i64::MAX));
        assert_eq!(
            first.map(|record| &record["row"]["held"]["standing"]),
            Some(&json!("needs")),
            "nor are the costliest ordered by what none may see"
        );
        inputs.spend = None;
        inputs.knowing(0, |known| {
            let realm = Realm::of(&inputs, known, now);
            assert_eq!(Tally::said(&spend(&realm).side), "\u{2026}");
        });
    }
}
