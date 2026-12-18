//! The places of Networks, Machines, Health and Footprint as the daemon
//! serves them: each is made from the realm (realm.rs) by reading it
//! once into the plain view their makers take (survey.rs), so a place
//! is worked out when its watch asks and never kept past it (ready.rs).
//!
//! A place is named by its parts: `networks` and a heading's fold
//! `networks/rest/<shape>`; `network/<name>` with its two lists;
//! `machines` with its folds; `machine/<name>` with its two lists;
//! `health`; `footprint` with its two lists.
//!
//! Long because more than half of it is its cases, which make each
//! place of the contract's realm as the daemon serves it, sources and
//! all, and so can stand in no maker's own file.

use std::cell::OnceCell;
use std::collections::HashMap;

use serde_json::{Value, json};

use crate::health::{self, Signs};
use crate::mycelium::Part;
use crate::page::{self, Glance};
use crate::ready::Made;
use crate::realm::Realm;
use crate::rent::{self, Rent};
use crate::session::Session;
use crate::survey::{Cell, Hold, NO_TREES, NO_USAGE, Slice, SpendSeen, Survey};
use crate::{
    causes, cell_row, clock, footprint, machine_page, machines_place, network_page, networks_place,
    node_cost, signs, spend_spans,
};

/// A cell's name, as its row is named everywhere: what the harness
/// lists an orchestrator as, else its quest's title.
fn named(realm: &Realm, session: Session) -> String {
    let listed = (realm.known.listed)(session.address());
    let short = listed
        .map(|(short, _)| short)
        .filter(|short| !short.is_empty());
    short.unwrap_or_else(|| session.named().0)
}

/// How spend-watch's collection stands for a thing it says no figure
/// of. Shared, nothing is said whatever was read. A collection that
/// isn't there read no day, and neither did the one a watch on hold
/// writes, which parses and holds no session: none said of either
/// would be a figure made up, where the top's AI Spend says "…". Nor
/// is a file whose cut by session is no object a day read here,
/// whatever total it holds for the top: that cut is where a cell's
/// figure is looked for and spend-watch writes it always, empty too,
/// so without it none here would say of every cell what nothing read.
pub(crate) fn spend_seen(spend: Option<&Value>, sharing: bool) -> SpendSeen {
    let read = |spend: &&Value| spend["sessionsOver"].is_object() && !rent::on_hold(spend);
    match spend.filter(read) {
        _ if sharing => SpendSeen::Hidden,
        Some(_) => SpendSeen::Read,
        None => SpendSeen::Unread,
    }
}

/// The acts an orchestration's row keeps of its lead's: every one that
/// does something, since stepping in and Peek are the row's own.
fn acts_of(realm: &Realm, lead: &str) -> Vec<Value> {
    let acts = realm.cell(lead).map(|cell| cell_row::acts_of(realm, cell));
    let acts = acts.unwrap_or_default().into_iter();
    acts.filter(|act| act.get("step").is_none()).collect()
}

/// How many landings each address made on the day of `now_ms`, by the
/// address in capitals: counted once a survey, however many cells ask.
fn landed_today(realm: &Realm) -> HashMap<String, usize> {
    let today = clock::date_of(realm.now_ms);
    let mut landed = HashMap::new();
    for (_, landing) in realm.inputs.landings.records() {
        let on_the_day = clock::ms_of(&landing["at"]).is_some_and(|at| clock::date_of(at) == today);
        if let Some(by) = landing["address"].as_str().filter(|_| on_the_day) {
            *landed.entry(by.to_ascii_uppercase()).or_default() += 1;
        }
    }
    landed
}

/// What Health reads of Spec and of Asked For now.
struct Counted {
    spec: Option<health::Reading>,
    asked: signs::Asked,
    /// Whether a well is unsure for them (`Signs::unsure`).
    unsure: bool,
    /// Why each can't be said whole, for its drawer (causes.rs).
    spec_why: Vec<Value>,
    asked_why: Vec<Value>,
}

/// What Health reads of Spec and of Asked For now, by cadence's two
/// headlines and open work's count. Why one is short of a source is
/// said only past cadence's wait, when it is no longer about to be
/// read, and only of a source that is on this machine.
fn asked_and_spec(realm: &Realm) -> Counted {
    let measured = &realm.inputs.measured;
    let spoken = &realm.inputs.words.places;
    let open_work = signs::open_work(measured.open_work.as_ref(), realm.now_ms);
    let open_work = signs::Half::of(measured.open_work_here(), open_work);
    // A headline cadence stopped renewing is no reading of now, its
    // watch still held: judged at each making, by this daemon's clock.
    let told = [&measured.spec, &measured.asked].map(Option::as_ref);
    let [spec, asked] = told.map(|told| told.and_then(|told| told.of_now(realm.now_ms)));
    let off = signs::counted(asked, "off");
    // Only both headlines read end a wait: cadence answers a new watch
    // at once with what it holds, unread too, and reads after.
    let both = signs::counted(spec, "out").is_some() && off.is_some();
    let awaited = measured.awaits_cadence(both, std::time::Instant::now());
    // Past the wait too, a cadence that is on this machine and hasn't
    // said both may yet say an ill: a read slower than the wait would
    // else show all well between the unread mark and its count.
    let short = measured.cadence_here() && !both;
    let cadence = signs::Half::of(measured.cadence_here(), off);
    let spec = signs::spec(spoken, spec);
    let why = |short: bool, place: usize| {
        let said = || causes::cadence(spoken, told[place], measured.lapsed[place], realm.now_ms);
        (short && !awaited).then(said).unwrap_or_default()
    };
    let spec_why = why(measured.cadence_here() && spec.is_none(), 0);
    let mut asked_why = why(cadence == signs::Half::Unread, 1);
    if !awaited && open_work == signs::Half::Unread {
        let count = measured.open_work.as_ref();
        asked_why.extend(causes::open_work(spoken, count, realm.now_ms));
    }
    let asked = signs::asked(spoken, cadence, open_work, awaited);
    Counted {
        unsure: short || asked.unsure,
        spec,
        asked,
        spec_why,
        asked_why,
    }
}

/// Reads the realm once as the places take it and hands it to `read`,
/// with no closed orchestrator: of the places, only Networks lists
/// those.
fn surveying<R>(realm: &Realm, read: impl FnOnce(&Survey) -> R) -> R {
    surveying_with(realm, &[], read)
}

/// The same, with the `closed` orchestrators' records.
fn surveying_with<R>(realm: &Realm, closed: &[Value], read: impl FnOnce(&Survey) -> R) -> R {
    let inputs = realm.inputs;
    let measured = &inputs.measured;
    let here = measured.here().and_then(|machine| machine["name"].as_str());
    let names: Vec<String> = realm
        .cells()
        .iter()
        .map(|cell| named(realm, cell.session))
        .collect();
    let cells: Vec<Cell> = realm
        .cells()
        .iter()
        .zip(&names)
        .map(|(cell, name)| Cell {
            address: cell.session.address(),
            name,
            session: cell.session.id(),
            machine: cell.session.machine(),
            standing: cell.stands,
            trees: (cell.session.presence()).map_or(NO_TREES, |presence| &presence["trees"]),
            usage: (cell.session.presence()).map_or(NO_USAGE, |presence| &presence["usage"]),
        })
        .collect();
    let held = realm.cells().iter();
    let held = held.filter_map(|cell| Some((cell.session.id().to_owned(), realm.hold(cell)?)));
    let holds: HashMap<String, Hold> = held.collect();
    // A machine's node says its slice in its record; this machine's own
    // reader, fresher while a place shows it, says it over that.
    let mut slices: HashMap<String, Slice> = measured.far_slices.said().collect();
    let told = measured.told_slices.iter();
    slices.extend(told.map(|(name, hold)| (name.clone(), Slice::from(*hold))));
    let own = here.zip(measured.slice());
    slices.extend(own.map(|(here, slice)| (here.to_owned(), slice.into())));
    let spend = inputs.spend.as_ref().filter(|_| !inputs.sharing);
    // What a spend-watch that has stopped left: no figure of it is one
    // of now, but the rent it held is rent unread, never no rent.
    let left = inputs.spend_watch.left().filter(|_| !inputs.sharing);
    // Counted when a place first asks, since most ask of no landing.
    let landings = OnceCell::new();
    let landed = |address: &str| {
        let landed = landings.get_or_init(|| landed_today(realm));
        let made = landed.get(&address.to_ascii_uppercase());
        made.copied().unwrap_or(0)
    };
    let carries: Vec<Value> = inputs
        .carries
        .records()
        .map(|(_, one)| one.clone())
        .collect();
    let spoken = &inputs.words.places;
    // What a node away last said of its receptors is no reading of now.
    let receptors = measured
        .receptors
        .as_ref()
        .filter(|_| measured.away.is_none());
    let receptors = receptors
        .and_then(|held| signs::receptors(spoken, held.records().map(|(_, receptor)| receptor)));
    let budgets = inputs.budgets.as_ref();
    let budgets =
        budgets.and_then(|said| signs::budgets(spoken, said, inputs.sharing, realm.now_ms));
    let counted = asked_and_spec(realm);
    // The node's receptors are a list by a watch of its own too: until
    // it answers, a receptor failing is not ruled out. Once it has, a
    // node that says no receptor leaves the check unread and holds
    // nothing back.
    let unsure = counted.unsure || measured.receptors.is_none();
    let signs = Signs {
        node_away: measured.away.is_some(),
        starts_stopped: crate::starts_stopped::said(inputs).map(|stood| stood.stopped),
        // While the node is away its places keep what they last said,
        // and of its sessions that is the list as its watch left it,
        // where that was a reading; Health's own Cells reads nothing of
        // a node away whatever this says (health.rs).
        cells_read: inputs.answered.sessions
            || (measured.away.is_some() && inputs.answered.sessions_left),
        carries: inputs.answered.carries.then_some(&carries),
        receptors,
        budgets,
        spec: counted.spec,
        asked: counted.asked.reading,
        unsure,
        spec_why: counted.spec_why,
        asked_why: counted.asked_why,
    };
    let survey = Survey {
        spoken,
        words: &inputs.words.agents,
        machines: measured
            .machines
            .records()
            .map(|(_, machine)| machine)
            .collect(),
        networks: inputs
            .networks
            .records()
            .map(|(_, network)| network)
            .collect(),
        cells: &cells,
        holds: &holds,
        slices: &slices,
        rent: Rent::read(spend, realm.now_ms),
        rent_lapsed: Rent::lapsed(spend, realm.now_ms).or_else(|| Rent::left(left)),
        rent_listed: rent::listed(spend.or(left)),
        spend_seen: spend_seen(inputs.spend.as_ref(), inputs.sharing),
        spans: spend_spans::Book::of(realm, spend),
        landed: &landed,
        acts_of: &|lead| acts_of(realm, lead),
        closed,
        busy_shares: &measured.busy_shares,
        stopped: &measured.stopped,
        signs: &signs,
        map: inputs.map.as_deref(),
        now: realm.now_ms,
        found: OnceCell::new(),
    };
    read(&survey)
}

/// The parts of a place's name after its first, as words to match.
fn parts(rest: &[String]) -> Vec<&str> {
    rest.iter().map(String::as_str).collect()
}

/// `networks`, and `networks/rest/<shape>`.
#[must_use]
pub fn networks(realm: &Realm, rest: &[String]) -> Option<Made> {
    // Looked for as the place is made: each closed orchestrator's
    // folder is asked of the disk as its record is made. Cells' search
    // makes its own, of those it finds alone.
    let closed = realm.inputs.closed();
    surveying_with(realm, &closed, |survey| match parts(rest).as_slice() {
        [] => Some(networks_place::place(survey)),
        ["rest", shape] => Some(networks_place::rest(survey, shape)),
        _ => None,
    })
}

/// `network/<name>`, and the networks it bridges to and the machines it
/// runs on, each a list of its own. Its page shows what its cells hold
/// of this machine, so the agents' slice is read while it is watched.
#[must_use]
pub fn network(realm: &Realm, rest: &[String]) -> Option<Made> {
    surveying(realm, |survey| match parts(rest).as_slice() {
        [name] => {
            realm.inputs.measured.wants_holds();
            network_page::place(survey, name)
        }
        [name, "networks"] => network_page::networks(survey, name),
        [name, "machines"] => network_page::machines(survey, name),
        _ => None,
    })
}

/// `machines`, and its folds.
#[must_use]
pub fn machines(realm: &Realm, rest: &[String]) -> Option<Made> {
    surveying(realm, |survey| match parts(rest).as_slice() {
        [] => Some(machines_place::place(survey)),
        ["idle"] => Some(machines_place::idle(survey)),
        ["away"] => Some(machines_place::away(survey)),
        ["holding"] => Some(machines_place::holding(survey)),
        _ => None,
    })
}

/// `machine/<name>`, and the networks it feeds and the machines it
/// links to, each a list of its own. Its page shows what the agents'
/// slice takes of it, so the slice is read while it is watched.
#[must_use]
pub fn machine(realm: &Realm, rest: &[String]) -> Option<Made> {
    surveying(realm, |survey| match parts(rest).as_slice() {
        [name] => {
            realm.inputs.measured.wants_holds();
            machine_page::place(survey, name)
        }
        [name, "networks"] => machine_page::networks(survey, name),
        [name, "machines"] => machine_page::machines(survey, name),
        _ => None,
    })
}

/// The drawer of the network `name`, what Details opens on its row. It
/// says what its page's Footprint does, so the slice is read for it too.
#[must_use]
pub fn network_drawer(realm: &Realm, name: &str) -> Option<Value> {
    realm.inputs.measured.wants_holds();
    surveying(realm, |survey| network_page::drawer(survey, name))
}

/// The drawer of the machine `name`, what Details opens on its row,
/// for which the slice is read as for its page.
#[must_use]
pub fn machine_drawer(realm: &Realm, name: &str) -> Option<Value> {
    realm.inputs.measured.wants_holds();
    surveying(realm, |survey| {
        machine_page::drawer(survey, name, realm.named)
    })
}

/// `health`, which has no place under it. It is on screen while it is
/// made, so cadence's headlines are watched on (heads.rs).
#[must_use]
pub fn health(realm: &Realm, rest: &[String]) -> Option<Made> {
    if !rest.is_empty() {
        return None;
    }
    realm.inputs.measured.shows_health();
    surveying(realm, |survey| Some(health::place(survey)))
}

/// Agents' top (the place `mycelium`), whose Health part says the
/// worst of the checks: on screen while it is made, as Health is, where
/// the whole's summary, made while the launcher is shut, is not. A
/// name under it makes no place, and asks no watch of cadence.
#[must_use]
pub fn top(realm: &Realm, rest: &[String]) -> Option<Made> {
    let made = crate::mycelium::made(realm, rest)?;
    realm.inputs.measured.shows_health();
    Some(made)
}

/// `footprint`, and what each machine takes and holds on disk, all of
/// it from the node's machine records: what each cell holds is a lens's
/// to show (`lens/heaviest`), so nothing here has the slice read.
#[must_use]
pub fn footprint(realm: &Realm, rest: &[String]) -> Option<Made> {
    surveying(realm, |survey| match parts(rest).as_slice() {
        [] => Some(footprint::place(survey)),
        ["machines"] => Some(footprint::machines(survey)),
        ["disk"] => Some(footprint::holds(survey)),
        ["node"] => Some(node_cost::place(survey)),
        _ => None,
    })
}

/// The networks holding the cell at `address`, each its row in `place`
/// under the row at `parent`, in the order a heading of Networks keeps
/// (a cell's page, `cell_page.rs`), and how many hold it, which the
/// rows fall short of past what one list takes.
#[must_use]
pub fn networks_of(realm: &Realm, address: &str, place: &str, parent: &str) -> (Vec<Value>, usize) {
    surveying(realm, |survey| {
        let cell = survey.cells.iter().find(|cell| cell.address == address);
        let holding = cell.map_or_else(Vec::new, |cell| survey.networks_of(cell));
        let count = holding.len();
        let mut rows = networks_place::listed(survey, place, holding);
        for row in &mut rows {
            row["parent"] = json!(parent);
            row["depth"] = json!(1);
        }
        (rows, count)
    })
}

/// A place at a glance as the top's row of it says it (mycelium.rs):
/// its side and graph, the mark and role of something wrong where its
/// glance says one, its own mark muted where the glance isn't read,
/// and that line as the fact it gives the drawers.
fn part(realm: &Realm, word: &str, glance: Glance) -> Part {
    let name = realm.inputs.words.names.word(word);
    let mut fact = json!({"name": name, "said": glance.said()});
    let wrong = glance.hue.filter(|hue| *hue != page::MUTED);
    if let Some(hue) = wrong {
        fact["hue"] = json!(hue);
    }
    Part {
        side: glance.side,
        graph: glance.graph,
        glyph: wrong.map(|_| page::CAUTION),
        hue: glance.hue,
        facts: vec![fact],
        ..Part::default()
    }
}

/// Networks, on the top.
#[must_use]
pub fn networks_part(realm: &Realm) -> Part {
    surveying(realm, |survey| {
        part(realm, "networks", networks_place::glance(survey))
    })
}

/// Machines, on the top. Where spend-watch says rent, its row and so
/// Home's say what the machines cost an hour, and its own drawer says
/// today's rent and this month's after, each in spend-watch's own
/// words, and folds away the notes of what those figures leave out.
/// Where the rent it holds is no reading of now, Rent is a fact that
/// says so, Home's too, and its own drawer folds the same notes under
/// it, which say why while spend-watch still runs (B3QV1X's ruling,
/// 2026-12-14: an ill known is said where he looks for it).
#[must_use]
pub fn machines_part(realm: &Realm) -> Part {
    surveying(realm, |survey| {
        let mut part = part(realm, "machines", machines_place::glance(survey));
        let spoken = survey.spoken;
        let name = |thing: &str| spoken.name(&format!("agents:spend:{thing}"));
        let left_out = if let Some(rent) = survey.rent {
            let fact = |thing: &str, figure: &str| {
                Some(json!({"name": name(thing), "said": rent.said(figure)?}))
            };
            let more = [fact("rent-today", "today"), fact("rent-month", "month")];
            part.drawn = more.into_iter().flatten().collect();
            rent.notes()
        } else if let Some(notes) = &survey.rent_lapsed {
            let unread = json!({"name": name("rent"), "said": spoken.unread()});
            part.facts.push(unread);
            notes.clone()
        } else {
            return part;
        };
        let note = name("rent-note");
        let folded = |said: String| json!({"name": note, "said": said, "words": true});
        part.nerd = left_out.into_iter().map(folded).collect();
        part
    })
}

/// Footprint, on the top.
#[must_use]
pub fn footprint_part(realm: &Realm) -> Part {
    surveying(realm, |survey| {
        part(realm, "footprint", footprint::glance(survey))
    })
}

/// Health, on the top.
#[must_use]
pub fn health_part(realm: &Realm) -> Part {
    surveying(realm, |survey| {
        part(realm, "health", health::glance(survey))
    })
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;
    use std::sync::Arc;
    use std::time::Instant;

    use daemon_serve::watch::{Held, Stood};
    use serde_json::{Value, json};

    use crate::contract;
    use crate::heads::{Headline, Said, Stands};
    use crate::holds::Wanted;
    use crate::measured::{SHOWN, Told};
    use crate::ready::{Ready, Watched};
    use crate::realm::Realm;

    /// Every record of the places and drawers `names` name, as the
    /// daemon makes them of the contract's realm from `inputs`.
    fn made(inputs: &crate::inputs::Inputs, names: &[&str]) -> Vec<Value> {
        let mut watched = Watched::default();
        for name in names {
            watched.add((*name).to_owned());
        }
        let tide = contract::named();
        let moved = inputs.knowing(0, |known| {
            let realm = Realm::of(inputs, known, contract::now_ms()).named(&tide);
            Ready::default().take(&realm, &watched)
        });
        assert!(
            moved.changed.len() >= names.len(),
            "each of {names:?} is made"
        );
        // Held where rows are made, over every realm a case here makes
        // them of: the contract's file holds the rows of its one.
        let rows = moved.changed.iter().filter(|one| one["kind"] == "row");
        let bare: Vec<&Value> = rows
            .filter(|one| !one["row"]["acts"].is_array())
            .map(|one| &one["key"])
            .collect();
        assert!(
            bare.is_empty(),
            "a row with no act serves an empty list, never no `acts` at all: {bare:?}"
        );
        moved.changed
    }

    /// The same, as the text served.
    fn said(inputs: &crate::inputs::Inputs, names: &[&str]) -> String {
        serde_json::to_string(&made(inputs, names)).expect("records are JSON")
    }

    #[test]
    fn a_node_away_is_said_beside_each_head_and_its_last_figures_stand() {
        const SINCE: i64 = 1_797_209_400_000;
        let by_key = |records: Vec<Value>| -> BTreeMap<String, Value> {
            let keyed = |record: Value| (record["key"].as_str().unwrap_or("").to_owned(), record);
            records.into_iter().map(keyed).collect()
        };
        let mut inputs = contract::inputs();
        // Health reads a node away in its checks too, so its rows move.
        let places = ["networks", "machines", "footprint"];
        let mut answering = by_key(made(&inputs, &places));
        let away = Told::Stands(Stood::Away("ended: the daemon hung up".to_owned()), SINCE);
        inputs.measured.hear(away, Instant::now());
        let side = json!([
            {"said": "tide not answering", "hue": "warning", "keep": 2},
            {"as": "lasted", "at": SINCE},
        ]);
        for place in places {
            let head = answering.get_mut(&format!("head:{place}"));
            head.expect("each place has a headline")["head"]["side"] = side.clone();
        }
        assert_eq!(
            by_key(made(&inputs, &places)),
            answering,
            "only the heads move, by a side that says their figures are old"
        );
        let pages = ["health", "network/ties.reef02", "machine/heron"];
        let stepped_in = by_key(made(&inputs, &pages));
        for place in pages {
            assert_eq!(
                stepped_in[&format!("head:{place}")]["head"]["side"],
                side,
                "{place}'s head says it as the others do"
            );
        }
        assert_eq!(
            stepped_in["row:health:machines"]["row"]["held"],
            json!({"health": "unread"}),
            "Health is told the node is away, and reads its machines no more"
        );
        assert_eq!(
            stepped_in["row:health:receptors"]["row"]["held"],
            json!({"health": "unread"}),
            "nor its receptors: how each stood when it went is no reading of now"
        );
    }

    // A place keeps its last rows while the node is away, and of a
    // network's Health that is what the sessions' list last read: one
    // never answered said nothing to keep.
    #[test]
    fn a_node_away_keeps_a_networks_health_only_of_cells_read_as_their_watch_went() {
        let mut inputs = contract::inputs();
        let health = |inputs: &mut crate::inputs::Inputs, sessions: bool, left: bool| {
            inputs.answered.sessions = sessions;
            inputs.answered.sessions_left = left;
            let records = made(inputs, &["network/outside.mail"]);
            let row = keyed(&records, "row:network/outside.mail:health");
            row["row"]["side"][0]["said"].clone()
        };
        assert_eq!(
            health(&mut inputs, false, true),
            json!("\u{2026}"),
            "a list kept as its own watch went is no last word beside a node that \
             answers: only the node's going keeps it"
        );
        let away = Told::Stands(Stood::Away("ended: the daemon hung up".to_owned()), 0);
        inputs.measured.hear(away, Instant::now());
        assert_eq!(
            [
                health(&mut inputs, false, true),
                health(&mut inputs, false, false),
                health(&mut inputs, true, false)
            ],
            [json!("all well"), json!("\u{2026}"), json!("all well")],
            "read as its watch went, the row keeps all well; never read, there is no \
             last word; and a watch that still answers beside a node away is read"
        );
    }

    #[test]
    fn receptors_and_budgets_are_unread_until_their_sources_speak() {
        let held = |inputs: &crate::inputs::Inputs, id: &str| {
            let records = made(inputs, &["health"]);
            let key = format!("row:health:{id}");
            let row = records.iter().find(|record| record["key"] == key.as_str());
            row.expect("the check has its row")["row"]["held"]["health"].clone()
        };
        let mut inputs = contract::inputs();
        assert_eq!(
            (held(&inputs, "receptors"), held(&inputs, "budgets")),
            (json!("good"), json!("watch")),
            "the contract's receptors take in, and its plan is past its warning"
        );
        let said = |inputs: &crate::inputs::Inputs| {
            let records = made(inputs, &["health"]);
            let row = records
                .iter()
                .find(|row| row["key"] == "row:health:budgets");
            row.expect("Budgets has its row")["row"]["side"][0]["said"].clone()
        };
        inputs.sharing = true;
        assert_eq!(
            said(&inputs),
            json!("Your plan \u{b7} warned"),
            "a shared screen is told which budget and not how it stands"
        );
        inputs.sharing = false;
        let now = Instant::now();
        let away = Stood::Away("ended: the daemon hung up".to_owned());
        inputs.measured.hear(Told::ReceptorsStand(away), now);
        assert_eq!(
            held(&inputs, "receptors"),
            json!("unread"),
            "what its receptors' watch held as it went is no reading of now, though the \
             machines' watch still answers"
        );
        inputs.budgets = None;
        assert_eq!(
            (held(&inputs, "receptors"), held(&inputs, "budgets")),
            (json!("unread"), json!("unread")),
            "a watch yet to answer again and a machine with no spend-watch say nothing"
        );
        let none = json!({"records": []});
        inputs.measured.hear(Told::Receptors(none), Instant::now());
        assert_eq!(
            held(&inputs, "receptors"),
            json!("unread"),
            "a node that answers with no receptor says the same where it couldn't read them"
        );
    }

    #[test]
    fn a_headline_is_read_only_within_the_seconds_cadence_says_its_reading_stands() {
        let mut inputs = contract::inputs();
        // Open work says none, so Asked For says what cadence counts.
        let secs = contract::now_ms() / 1000 - 60;
        let count = json!({"heartbeat": secs, "items": 111, "active": 0, "stopped": false});
        inputs.measured.open_work = Some(count);
        let said = |inputs: &crate::inputs::Inputs| {
            let records = made(inputs, &["health"]);
            ["spec", "asked"].map(|check| {
                let key = format!("row:health:{check}");
                let mut rows = records.iter();
                let row = rows.find(|record| record["key"] == key.as_str());
                row.expect("the check has its row")["row"]["side"][0]["said"].clone()
            })
        };
        let this_second = u64::try_from(contract::now_ms() / 1000);
        let this_second = this_second.expect("the realm's moment is past the epoch");
        let span = |made: u64, until: u64| Stands::Span { made, until };
        let heads = [
            (
                "spec",
                json!({"key": "head:spec", "said": "2 out", "out": 2, "unread": false}),
            ),
            (
                "asked",
                json!({"key": "head:asked", "open": 7, "off": 4, "unread": false}),
            ),
        ];
        let read = ["2 out of spec", "4 with no one on it"];
        for (stands, reads, why) in [
            (span(this_second - 60, this_second), true, "its last second"),
            (
                span(this_second, this_second + 60),
                true,
                "its first second",
            ),
            (
                span(this_second - 60, this_second - 1),
                false,
                "a second past",
            ),
            (span(this_second + 1, this_second + 60), false, "made ahead"),
            (Stands::Never, false, "served with no reading"),
            (Stands::Watched, true, "an older cadence's"),
        ] {
            for (place, head) in &heads {
                let head = head.clone();
                let told = Said::Head(place, Some(Headline { head, stands }));
                inputs.measured.hear(Told::Cadence(told), Instant::now());
            }
            assert_eq!(
                said(&inputs),
                read.map(|read| json!(if reads { read } else { "\u{2026}" })),
                "a headline is a reading of now, its watch held, only from the second its \
                 reading was made through the second it stands until, Spec's and Asked \
                 For's alike: {why}"
            );
        }
    }

    #[test]
    fn what_is_heard_of_receptors_cadence_and_open_work_is_what_health_reads() {
        let side = |inputs: &crate::inputs::Inputs, id: &str| {
            let records = made(inputs, &["health"]);
            let key = format!("row:health:{id}");
            let row = records.iter().find(|record| record["key"] == key.as_str());
            row.expect("the check has its row")["row"]["side"][0]["said"].clone()
        };
        let mut inputs = contract::inputs();
        let measured = &mut inputs.measured;
        (measured.receptors, measured.spec, measured.asked) = (None, None, None);
        measured.open_work = None;
        assert_eq!(
            ["receptors", "spec", "asked"].map(|id| side(&inputs, id)),
            [json!("\u{2026}"), json!("\u{2026}"), json!("\u{2026}")],
            "nothing heard of any of them yet"
        );
        let now = Instant::now();
        let mut hear = |told: Told| inputs.measured.hear(told, now);
        let mail = json!({"key": "receptor:mail", "kind": "receptor", "state": "failing"});
        hear(Told::Receptors(json!({"records": [mail]})));
        // Each as an older cadence's, read for as long as it is held.
        let stands = Stands::Watched;
        let spec = json!({"key": "head:spec", "said": "2 out", "out": 2, "unread": false});
        let spec = Headline { head: spec, stands };
        hear(Told::Cadence(Said::Head("spec", Some(spec))));
        let asked = json!({"key": "head:asked", "open": 7, "off": 1, "unread": false});
        let asked = Headline {
            head: asked,
            stands,
        };
        hear(Told::Cadence(Said::Head("asked", Some(asked))));
        let secs = contract::now_ms() / 1000 - 60;
        let count = json!({"heartbeat": secs, "items": 111, "active": 19, "stopped": false});
        hear(Told::OpenWork(Some(count)));
        assert_eq!(
            ["receptors", "spec", "asked"].map(|id| side(&inputs, id)),
            [
                json!("1 not taking in"),
                json!("2 out of spec"),
                json!("20 with no one on it")
            ],
            "each as its own program counts it, cadence's and open work's in the one count"
        );
        let now = Instant::now();
        let turned = json!({"changed": [{"key": "receptor:mail", "state": "reading"}]});
        inputs.measured.hear(Told::Receptors(turned), now);
        assert_eq!(
            side(&inputs, "receptors"),
            json!("all taking in"),
            "a state that moves mends the receptor held"
        );
        let away = Stood::Away("ended: the daemon hung up".to_owned());
        inputs.measured.hear(Told::ReceptorsStand(away), now);
        let back = json!({"key": "receptor:mail", "kind": "receptor", "state": "off"});
        inputs
            .measured
            .hear(Told::Receptors(json!({"records": [back]})), now);
        assert_eq!(
            side(&inputs, "receptors"),
            json!("1 not taking in"),
            "a watch that went and answers again is read again"
        );
        inputs
            .measured
            .hear(Told::Cadence(Said::Head("asked", None)), now);
        inputs
            .measured
            .hear(Told::Cadence(Said::Head("spec", None)), now);
        assert_eq!(
            ["spec", "asked"].map(|id| side(&inputs, id)),
            [json!("\u{2026}"), json!("\u{2026}")],
            "a watch let go takes cadence's back, and with nothing watching it open work's \
             19 alone is said neither as the sum nor yet as a floor"
        );
        let asked = json!({"key": "head:asked", "open": 7, "off": 1, "unread": false});
        let asked = Headline {
            head: asked,
            stands,
        };
        inputs
            .measured
            .hear(Told::Cadence(Said::Head("asked", Some(asked))), now);
        inputs.measured.hear(Told::OpenWork(None), now);
        assert_eq!(
            side(&inputs, "asked"),
            json!("\u{2026}"),
            "its file gone and Spec's headline not in hand, so cadence still awaited, \
             cadence's 1 alone is said neither as the sum nor yet as a floor"
        );
    }

    /// What the summary among `records` gives Home's drawer as Health.
    fn summarys_health(records: &[Value]) -> String {
        let facts = &keyed(records, "summary:mycelium")["summary"]["drawer"]["facts"];
        let mut facts = facts.as_array().into_iter().flatten();
        let fact = facts.find(|fact| fact["name"] == "Health");
        let said = fact.expect("Health is a fact of the summary")["said"].as_str();
        said.unwrap_or_default().to_owned()
    }

    /// What Health says in each place it is said from one making: on the
    /// top's row with its role, on its own head, and to Home's drawer.
    /// A row that says unread wears the part's own mark and gives the
    /// drawer's fact no hue, which is held here for every such making.
    fn healths_lines(inputs: &crate::inputs::Inputs) -> ([String; 3], Value) {
        let records = made(inputs, &["mycelium", "health", "summary:mycelium"]);
        let top = &keyed(&records, "row:mycelium:health")["row"];
        if top["hue"] == "muted" {
            let facts = &keyed(&records, "summary:mycelium")["summary"]["drawer"]["facts"];
            let mut facts = facts.as_array().into_iter().flatten();
            let fact = facts.find(|fact| fact["name"] == "Health");
            let worn = (&top["glyph"], fact.map(|fact| &fact["hue"]));
            let own = json!(inputs.words.places.glyph("agents:health"));
            assert_eq!(
                worn,
                (&own, Some(&Value::Null)),
                "unread, the row wears Health's own mark and the fact no hue"
            );
        }
        let said = |items: &Value| -> Vec<String> {
            let items = items.as_array().into_iter().flatten();
            let said = items.filter_map(|item| item["said"].as_str());
            said.map(str::to_owned).collect()
        };
        let head = &keyed(&records, "head:health")["head"]["said"];
        let lines = [
            said(&top["side"]).join(" \u{b7} "),
            head.as_str().unwrap_or_default().to_owned(),
            summarys_health(&records),
        ];
        (lines, top["hue"].clone())
    }

    /// The contract's realm with no ill in it but what cadence and open
    /// work count, and neither headline of cadence's in hand: one idle
    /// machine that is well, no cell and no budget.
    fn well_but_for_cadence() -> crate::inputs::Inputs {
        let mut inputs = contract::inputs_but(|realm| {
            let machines = realm["machine"].as_object_mut().expect("machines");
            machines.retain(|name, _| name == "lighthouse");
            realm["session"] = json!({});
        });
        inputs.budgets = None;
        (inputs.measured.spec, inputs.measured.asked) = (None, None);
        inputs
    }

    /// Hears cadence's two headlines, Spec's with none out and Asked
    /// For's with `off`, each read or as cadence serves one unread.
    fn heads(inputs: &mut crate::inputs::Inputs, off: u64, unread: bool) {
        let stands = Stands::Watched;
        for (place, count) in [("spec", "out"), ("asked", "off")] {
            let mut head = json!({"key": format!("head:{place}"), "unread": unread});
            head[count] = json!(if place == "asked" { off } else { 0 });
            let told = Said::Head(place, Some(Headline { head, stands }));
            inputs.measured.hear(Told::Cadence(told), Instant::now());
        }
    }

    /// Hears open work's count with `active` no one is on, or its file
    /// gone where none: as its follower tells it.
    fn open_work(inputs: &mut crate::inputs::Inputs, active: Option<u64>) {
        let secs = contract::now_ms() / 1000 - 60;
        let count = active.map(
            |active| json!({"heartbeat": secs, "items": 111, "active": active, "stopped": false}),
        );
        inputs.measured.hear(Told::OpenWork(count), Instant::now());
    }

    /// Has cadence's watch asked `ago` seconds before now and wanted
    /// still, by a maker that showed Health then and again now.
    fn asked_cadence(inputs: &mut crate::inputs::Inputs, ago: u64) -> Arc<Wanted> {
        let now = Instant::now();
        let asked = now.checked_sub(std::time::Duration::from_secs(ago));
        let shown = Arc::new(Wanted::default());
        inputs
            .measured
            .hear(Told::Shows(Arc::clone(&shown), true), now);
        shown.want(asked.expect("a clock that has run that long"));
        shown.want(now);
        shown
    }

    #[test]
    fn healths_top_and_head_say_one_line_and_no_count_short_of_cadence() {
        let unread = (["\u{2026}"; 3].map(str::to_owned), json!("muted"));
        let ill = |said: &str| ([said; 3].map(str::to_owned), json!("warning"));
        let mut inputs = well_but_for_cadence();
        open_work(&mut inputs, Some(2));
        asked_cadence(&mut inputs, 0);
        assert_eq!(
            healths_lines(&inputs),
            unread,
            "cadence asked and not yet in hand, open work's 2 is no count of Asked For, \
             and nothing ill read is not all well: unread, muted, in all three"
        );
        heads(&mut inputs, 238, true);
        assert_eq!(
            healths_lines(&inputs),
            unread,
            "cadence answers a new watch at once with the stale headlines it holds, \
             unread, and reads after: that ends no wait, and nothing is said well"
        );
        for place in crate::heads::PLACES {
            let none = Told::Cadence(Said::Head(place, None));
            inputs.measured.hear(none, Instant::now());
        }
        assert_eq!(
            healths_lines(&inputs),
            unread,
            "nor does a headline taken back inside the wait"
        );
        heads(&mut inputs, 238, false);
        assert_eq!(
            healths_lines(&inputs),
            ill("Asked For 240 with no one on it"),
            "cadence's 238 and open work's 2 in the one count, the same in all three"
        );
        open_work(&mut inputs, None);
        assert_eq!(
            healths_lines(&inputs),
            ill("Asked For 238+ with no one on it"),
            "open work's file gone, cadence's 238 is said as the floor it is, in its hue: \
             an ill known is not hidden, nor said as the sum"
        );
        heads(&mut inputs, 0, false);
        assert_eq!(
            healths_lines(&inputs),
            unread,
            "cadence counting none beside open work unread is no well known"
        );
        open_work(&mut inputs, Some(0));
        assert_eq!(
            healths_lines(&inputs).0,
            ["all well"; 3].map(str::to_owned),
            "both read and both counting none, all is well"
        );
    }

    // A watch let go took both headlines with it, so the first answer
    // after a rest said Health unread until cadence answered again.
    #[test]
    fn a_headline_read_by_cadences_span_is_said_through_it_with_the_watch_let_go() {
        let unread = (["\u{2026}"; 3].map(str::to_owned), json!("muted"));
        let now = u64::try_from(contract::now_ms() / 1000).expect("a clock past 1970");
        let hears = |inputs: &mut crate::inputs::Inputs, stands: Option<Stands>| {
            for (place, count) in [("spec", "out"), ("asked", "off")] {
                let head = json!({"key": format!("head:{place}"), "unread": false, count: 3});
                let head = stands.map(|stands| Headline { head, stands });
                let told = Told::Cadence(Said::Head(place, head));
                inputs.measured.hear(told, Instant::now());
            }
        };
        let (made, until) = (now - 60, now + 320);
        let mut inputs = well_but_for_cadence();
        open_work(&mut inputs, Some(2));
        hears(&mut inputs, Some(Stands::Span { made, until }));
        let watched = healths_lines(&inputs);
        assert_ne!(watched, unread, "both headlines read, Health says them");
        hears(&mut inputs, None);
        assert_eq!(
            healths_lines(&inputs),
            watched,
            "the watch let go, the next ask's first answer says what the last watch's did"
        );
        let (made, until) = (now - 400, now - 20);
        hears(&mut inputs, Some(Stands::Span { made, until }));
        hears(&mut inputs, None);
        assert_eq!(
            healths_lines(&inputs),
            unread,
            "past the second cadence let its reading stand until, it is no reading"
        );
        hears(&mut inputs, Some(Stands::Watched));
        assert_ne!(
            healths_lines(&inputs),
            unread,
            "one with no span is read while watched"
        );
        hears(&mut inputs, None);
        assert_eq!(
            healths_lines(&inputs),
            unread,
            "and is no reading once its watch is let go, having stood only by it"
        );
    }

    #[test]
    fn past_the_wait_a_cadence_unread_leaves_open_works_count_a_floor() {
        let mut inputs = well_but_for_cadence();
        open_work(&mut inputs, Some(19));
        let shown = asked_cadence(&mut inputs, 11);
        let (now, read) = (Instant::now(), false);
        assert!(
            shown.wanted_at(now) && !inputs.measured.awaits_cadence(read, now),
            "asked past the two paces a watch may go unanswered, and watched still"
        );
        assert_eq!(
            healths_lines(&inputs),
            (
                ["Asked For 19+ with no one on it"; 3].map(str::to_owned),
                json!("warning")
            ),
            "cadence here and unread past the wait, open work's 19 is the floor, and leads"
        );
        heads(&mut inputs, 4, true);
        assert_eq!(
            healths_lines(&inputs).0[0],
            "Asked For 19+ with no one on it",
            "a headline cadence serves unread past the wait counts for nothing still"
        );
        let unread = (["\u{2026}"; 3].map(str::to_owned), json!("muted"));
        open_work(&mut inputs, Some(0));
        assert_eq!(
            healths_lines(&inputs),
            unread,
            "open work counting none beside cadence unread is no well known"
        );
        // Asked For's headline read, Spec's still not: a read slower than the wait.
        let stands = Stands::Watched;
        let head = json!({"key": "head:asked", "off": 0, "unread": false});
        let told = Said::Head("asked", Some(Headline { head, stands }));
        inputs.measured.hear(Told::Cadence(told), Instant::now());
        assert_eq!(
            healths_lines(&inputs),
            unread,
            "all with someone on it and Spec unread past the wait: cadence is here and may \
             yet say an ill, so no all well shows between the unread mark and its count"
        );
        let mut bare = well_but_for_cadence();
        bare.measured.open_work = None;
        asked_cadence(&mut bare, 11);
        assert_eq!(
            healths_lines(&bare),
            unread,
            "cadence here and unread past the wait with no open work on this machine: \
             knowing less never reads better than knowing one half is none"
        );
    }

    #[test]
    fn past_the_wait_spec_and_asked_for_say_in_a_drawer_which_source_is_short() {
        let drawers = |inputs: &crate::inputs::Inputs| {
            let records = made(inputs, &["health"]);
            ["spec", "asked"].map(|id| {
                let row = &keyed(&records, &format!("row:health:{id}"))["row"];
                row["drawer"]["facts"].clone()
            })
        };
        let mut awaited = well_but_for_cadence();
        open_work(&mut awaited, Some(19));
        open_work(&mut awaited, None);
        asked_cadence(&mut awaited, 1);
        assert_eq!(
            drawers(&awaited),
            [Value::Null, Value::Null],
            "within the wait a headline is about to be read, and no cause is said, of \
             open work's file gone either"
        );
        let mut bare = well_but_for_cadence();
        bare.measured.open_work = None;
        assert_eq!(
            drawers(&bare),
            [Value::Null, Value::Null],
            "nor is one said of a source that isn't on this machine"
        );
        let mut inputs = well_but_for_cadence();
        open_work(&mut inputs, Some(19));
        asked_cadence(&mut inputs, 11);
        let silent = json!([{"name": "Cadence", "said": "not answering"}]);
        assert_eq!(
            drawers(&inputs),
            [silent.clone(), silent],
            "past it with no headline in hand, Spec unread and Asked For's floor each \
             say cadence isn't answering"
        );
        heads(&mut inputs, 4, true);
        open_work(&mut inputs, None);
        let unread = json!({"name": "Cadence", "said": "not read yet"});
        let gone = json!({"name": "Open Work", "said": "count stopped coming"});
        assert_eq!(
            drawers(&inputs),
            [json!([unread]), json!([unread, gone])],
            "cadence answering with its places unread is not read yet, and open work's \
             file gone is said beside it on the check that sums the two"
        );
        heads(&mut inputs, 0, false);
        open_work(&mut inputs, Some(0));
        assert_eq!(
            drawers(&inputs),
            [Value::Null, Value::Null],
            "both read whole, neither check has a drawer: it would say no more than its row"
        );
    }

    #[test]
    fn each_checks_drawer_says_its_own_headlines_cause_in_cadences_words_and_since_when() {
        let drawers = |inputs: &crate::inputs::Inputs| {
            let records = made(inputs, &["health"]);
            ["spec", "asked"].map(|id| {
                let row = &keyed(&records, &format!("row:health:{id}"))["row"];
                (
                    row["side"][0]["said"].clone(),
                    row["drawer"]["facts"].clone(),
                )
            })
        };
        let hear = |inputs: &mut crate::inputs::Inputs, place, head: Value, stands| {
            let told = Said::Head(place, Some(Headline { head, stands }));
            inputs.measured.hear(Told::Cadence(told), Instant::now());
        };
        let mut inputs = well_but_for_cadence();
        open_work(&mut inputs, Some(0));
        asked_cadence(&mut inputs, 11);
        let unread = json!("\u{2026}");
        let none = json!("all with someone on it");
        // Spec unread for a why of cadence's, Asked For read.
        let failed = json!({"unread": true, "why": "failed"});
        hear(&mut inputs, "spec", failed, Stands::Watched);
        let read = json!({"unread": false, "off": 0});
        hear(&mut inputs, "asked", read, Stands::Watched);
        let why = json!([{"name": "Cadence", "said": "not read yet \u{b7} failed"}]);
        assert_eq!(
            drawers(&inputs),
            [(unread.clone(), why), (none.clone(), Value::Null)],
            "each check reads its own headline: Spec's why is Spec's alone"
        );
        // Cadence read Spec, and one of his readings' sources failed.
        let short = json!({"unread": false, "out": 0, "read": 4, "of": 5,
            "said": "4 of 5 read, none out"});
        hear(&mut inputs, "spec", short, Stands::Watched);
        let phrase = json!([{"name": "Cadence", "said": "4 of 5 read, none out"}]);
        assert_eq!(
            drawers(&inputs)[0],
            (unread.clone(), phrase),
            "a place cadence read short of a source says cadence's own phrase, never \
             that it is not read yet"
        );
        // A reading that ran out, as the follower tells it: served with
        // its span, then again with none once that is found passed.
        let until = u64::try_from(contract::now_ms() / 1000).unwrap_or_default() - 90;
        let spent = json!({"unread": false, "out": 0, "read": 5, "of": 5});
        let made = until - 60;
        hear(
            &mut inputs,
            "spec",
            spent.clone(),
            Stands::Span { made, until },
        );
        hear(&mut inputs, "spec", spent, Stands::Never);
        let since = i64::try_from(until).unwrap_or_default() * 1000;
        let lapsed = json!([
            {"name": "Cadence", "said": "not read yet"},
            {"name": "Since", "as": "moment", "at": since},
        ]);
        assert_eq!(
            drawers(&inputs)[0],
            (unread, lapsed),
            "and one whose reading ran out says since when for as long as it has none"
        );
        // An `uncounted` that is no count is no word that all is in spec.
        let odd = json!({"unread": false, "out": 0, "read": 5, "of": 5, "uncounted": "3"});
        hear(&mut inputs, "spec", odd, Stands::Watched);
        assert_eq!(
            drawers(&inputs)[0].0,
            json!("\u{2026}"),
            "nor a count of none"
        );
        let uncounted = json!({"unread": false, "out": 0, "read": 5, "of": 5, "uncounted": 3});
        hear(&mut inputs, "spec", uncounted, Stands::Watched);
        assert_eq!(
            (
                drawers(&inputs)[0].0.clone(),
                healths_lines(&inputs).0[0].as_str()
            ),
            (json!("3 not counted yet"), "all well"),
            "and readings nothing counts yet are no worry: all else well, all is well"
        );
    }

    #[test]
    fn cadence_is_awaited_only_where_it_is_on_this_machine_and_at_each_opening() {
        let mut inputs = well_but_for_cadence();
        let started = Instant::now();
        let after = |seconds: u64| started + std::time::Duration::from_secs(seconds);
        let shown = Arc::new(Wanted::default());
        inputs
            .measured
            .hear(Told::Shows(Arc::clone(&shown), false), started);
        shown.want(started);
        assert!(
            !inputs.measured.awaits_cadence(false, after(1)),
            "its socket not there as the daemon began and no headline ever served, cadence \
             isn't on this machine: nothing is waited for, asked or not"
        );
        inputs
            .measured
            .hear(Told::Shows(Arc::clone(&shown), true), started);
        let awaits = |inputs: &crate::inputs::Inputs, seconds: &[u64]| -> Vec<bool> {
            let awaits = |seconds: &u64| inputs.measured.awaits_cadence(false, after(*seconds));
            seconds.iter().map(awaits).collect()
        };
        assert_eq!(
            awaits(&inputs, &[1, 10, 13]),
            [true, false, true],
            "awaited from the asking; unread for a cause of cadence's once the two paces a \
             watch may go unanswered have passed; awaited again once nothing watches it"
        );
        // A second opening, after the watch rested.
        shown.want(after(30));
        assert_eq!(
            awaits(&inputs, &[31, 40]),
            [true, false],
            "an opening after a rest is awaited from its own asking, not the first's"
        );
        assert!(
            !inputs.measured.awaits_cadence(true, after(31)),
            "and both headlines read end any wait"
        );
    }

    #[test]
    fn the_summary_made_with_the_launcher_shut_says_no_all_well_over_cadence_unwatched() {
        let mut inputs = well_but_for_cadence();
        let fact = |inputs: &crate::inputs::Inputs| {
            json!(summarys_health(&made(inputs, &["summary:mycelium"])))
        };
        assert_eq!(
            fact(&inputs),
            json!("Asked For 2 with no one on it"),
            "on a machine with no cadence, open work's count is the whole of Asked For"
        );
        open_work(&mut inputs, Some(0));
        let shown = Arc::new(Wanted::default());
        inputs
            .measured
            .hear(Told::Shows(Arc::clone(&shown), false), Instant::now());
        assert_eq!(
            fact(&inputs),
            json!("all well"),
            "and with none counted all is well, its follower begun and its socket not \
             there: a source not on this machine holds nothing back"
        );
        let stood = inputs.stood.take();
        assert_eq!(
            fact(&inputs),
            json!("\u{2026}"),
            "the node no longer saying how its starts stand, a stop is not ruled out, \
             and nothing ill is not all well"
        );
        inputs.stood = stood;
        assert_eq!(
            fact(&inputs),
            json!("all well"),
            "and said again, all is well again"
        );
        let receptors = inputs.measured.receptors.take();
        assert_eq!(
            fact(&inputs),
            json!("\u{2026}"),
            "the node's watch of its receptors yet to answer, one failing is not ruled out"
        );
        let mut hear = |records: Value| {
            let told = Told::Receptors(records);
            inputs.measured.hear(told, Instant::now());
            fact(&inputs)
        };
        let keyless = json!({"records": [{"key": "receptor:mail"}, {"state": "failing"}]});
        assert_eq!(
            [hear(json!({"changed": []})), hear(keyless)],
            [json!("\u{2026}"), json!("\u{2026}")],
            "nor is it by an answer that says no records, or records that don't each say \
             a key: neither is a reading of the list"
        );
        assert_eq!(
            hear(json!({"records": []})),
            json!("all well"),
            "answered with no receptor, Receptors is unread and holds nothing back"
        );
        let mail = json!({"key": "receptor:mail", "kind": "receptor", "state": "reading"});
        assert_eq!(
            [
                hear(json!({"records": [mail]})),
                hear(json!({"records": [{"state": "off"}]}))
            ],
            [json!("all well"), json!("\u{2026}")],
            "and a list read is no reading once keyless records empty it"
        );
        inputs.measured.receptors = receptors;
        inputs
            .measured
            .hear(Told::Shows(shown, true), Instant::now());
        open_work(&mut inputs, Some(2));
        assert_eq!(
            fact(&inputs),
            json!("\u{2026}"),
            "where cadence is here and nothing watches it, the launcher shut, Spec and \
             Asked For may hold an ill: neither open work's 2 as a count or a floor, nor \
             all well"
        );
    }

    #[test]
    fn cadence_is_watched_while_health_or_the_top_shows_and_not_for_the_summary() {
        let mut inputs = contract::inputs();
        let shown = Arc::new(Wanted::default());
        let started = Instant::now();
        inputs
            .measured
            .hear(Told::Shows(Arc::clone(&shown), true), started);
        let before = inputs.measured.tellings();
        inputs.measured.hear(Told::Cadence(Said::Still), started);
        assert_ne!(
            inputs.measured.tellings(),
            before,
            "a watch that still stands is counted, so the places on screen are made again \
             and say they still show"
        );
        made(
            &inputs,
            &["summary:mycelium", "machines", "footprint", "networks"],
        );
        assert!(
            !shown.wanted_at(Instant::now()),
            "the summary is made while the launcher is shut, and no other place shows Health"
        );
        let tide = contract::named();
        let under = inputs.knowing(0, |known| {
            let realm = Realm::of(&inputs, known, contract::now_ms()).named(&tide);
            super::top(&realm, &["nowhere".to_owned()]).is_none()
        });
        assert!(
            under && !shown.wanted_at(Instant::now()),
            "a name under the top makes no place, and asks no watch of cadence"
        );
        made(&inputs, &["mycelium"]);
        assert!(
            shown.wanted_at(Instant::now()),
            "the top shows Health's worst"
        );
        let shown = Arc::new(Wanted::default());
        inputs
            .measured
            .hear(Told::Shows(Arc::clone(&shown), true), started);
        made(&inputs, &["health"]);
        assert!(shown.wanted_at(Instant::now()), "Health shows its checks");
    }

    #[test]
    fn the_watch_names_every_field_of_a_machine_that_a_place_reads() {
        // What says which machine it is, and when it was measured, which
        // moves at every measure and so rides with what else moved:
        // named, every measure would be told.
        const RIDES: [&str; 4] = ["key", "kind", "name", "measured_at"];
        let places = [
            "machines",
            "machines/idle",
            "machines/away",
            "machine/heron",
            "machine/heron/machines",
            "network/ties.reef02/machines",
            "footprint",
            "footprint/machines",
            "footprint/disk",
            "footprint/node",
            "health",
            "drawer:machine:heron",
        ];
        let mut inputs = contract::inputs();
        let whole = made(&inputs, &places);
        let machines = inputs.measured.machines.records();
        let told: Vec<Value> = machines
            .map(|(_, machine)| {
                let fields = machine.as_object().into_iter().flatten();
                let named = fields.filter(|(field, _)| {
                    let field = field.as_str();
                    SHOWN.contains(&field) || RIDES.contains(&field)
                });
                Value::Object(
                    named
                        .map(|(field, said)| (field.clone(), said.clone()))
                        .collect(),
                )
            })
            .collect();
        inputs.measured.machines = Held::default();
        inputs.measured.machines.took(&json!({ "records": told }));
        assert_eq!(
            made(&inputs, &places),
            whole,
            "a field a place reads that the watch doesn't name would show stale: its moving \
             alone is never told"
        );
    }

    #[test]
    fn the_slice_is_read_only_for_a_page_or_a_drawer_that_shows_a_hold() {
        let mut inputs = contract::inputs();
        let wanted = Arc::new(Wanted::default());
        inputs
            .measured
            .hear(Told::Reads(Arc::clone(&wanted)), Instant::now());
        let lists = [
            "networks",
            "machines",
            "health",
            "footprint",
            "footprint/machines",
            "network/ties.reef02/networks",
            "machine/heron/machines",
        ];
        said(&inputs, &lists);
        assert!(
            !wanted.wanted_at(Instant::now()),
            "no list shows what a cell or the agents' slice holds"
        );
        for shows in [
            "network/ties.reef02",
            "machine/heron",
            "drawer:network:ties.reef02",
            "drawer:machine:heron",
        ] {
            let wanted = Arc::new(Wanted::default());
            inputs
                .measured
                .hear(Told::Reads(Arc::clone(&wanted)), Instant::now());
            said(&inputs, &[shows]);
            assert!(wanted.wanted_at(Instant::now()), "{shows} shows a hold");
        }
    }

    #[test]
    fn a_shared_screen_says_no_amount_on_a_networks_or_a_machines_page() {
        let mut inputs = contract::inputs();
        let pages = [
            "network/ties.reef02",
            "machine/heron",
            "drawer:network:ties.reef02",
            "drawer:machine:heron",
        ];
        assert!(
            said(&inputs, &pages).contains('$'),
            "unshared, each says what was spent"
        );
        inputs.sharing = true;
        let shared = said(&inputs, &pages);
        assert!(
            !shared.contains('$'),
            "shared, none says an amount: {shared}"
        );
    }

    #[test]
    fn healths_spec_says_what_cadence_counted_none_of_with_its_phrase_in_a_drawer() {
        let whole = "all counted in spec, 3 not counted yet";
        let inputs = contract::inputs_but(|realm| {
            realm["cadence"]["spec"]["uncounted"] = json!(3);
            realm["cadence"]["spec"]["said"] = json!(whole);
        });
        let records = made(&inputs, &["health"]);
        let spec = &keyed(&records, "row:health:spec")["row"];
        assert_eq!(
            [
                &spec["side"],
                &spec["glyph"],
                &spec["hue"],
                &spec["drawer"]["facts"]
            ],
            [
                &json!([{"said": "3 not counted yet"}]),
                &json!("pending"),
                &json!("muted"),
                &json!([{"name": "Spec", "said": whole}])
            ],
            "read from cadence's headline as the daemon holds it, where the fixture's own \
             says all in spec under the tick"
        );
    }

    #[test]
    fn every_row_the_contract_writes_serves_its_acts_as_a_list_though_it_has_none() {
        let written = include_str!("../contract/places.json");
        let written: Vec<Value> = serde_json::from_str(written).expect("the contract's places");
        let rows = written.iter().filter(|record| record["kind"] == "row");
        let (listed, bare): (Vec<&Value>, Vec<&Value>) =
            rows.partition(|record| record["row"]["acts"].is_array());
        let bare: Vec<&Value> = bare.iter().map(|record| &record["key"]).collect();
        assert!(
            bare.is_empty(),
            "a row with no act serves an empty list, never no `acts` at all: {bare:?}"
        );
        let empty = |record: &&&Value| record["row"]["acts"] == json!([]);
        assert!(
            listed.iter().any(|record| empty(&record)),
            "and the contract writes a row whose list is empty"
        );
    }

    /// What a check of Health's says, and the hue it wears.
    fn check_says(inputs: &crate::inputs::Inputs, id: &str) -> [Value; 2] {
        let records = made(inputs, &["health"]);
        let row = &keyed(&records, &format!("row:health:{id}"))["row"];
        [row["side"][0]["said"].clone(), row["hue"].clone()]
    }

    #[test]
    fn cells_and_carried_say_none_only_of_a_list_their_own_watch_has_answered() {
        // Made as the daemon makes Health, from what each watch has
        // said: the machines' answers throughout.
        let unread = [json!("\u{2026}"), json!("muted")];
        let stuck = [json!("1 stuck"), json!("warning")];
        let carried = [json!("3 from here today"), json!("program")];
        let mut inputs = contract::inputs();
        assert_eq!(
            [check_says(&inputs, "cells"), check_says(&inputs, "carries")],
            [stuck.clone(), carried.clone()],
            "each watch answered, its list is read"
        );
        inputs.answered.sessions = false;
        assert_eq!(
            [check_says(&inputs, "cells"), check_says(&inputs, "carries")],
            [unread.clone(), carried],
            "the sessions' watch yet to answer, or away, Cells judges no list though the \
             machines' watch answers; Carried is its own watch's"
        );
        let mut inputs = contract::inputs();
        inputs.answered.carries = false;
        assert_eq!(
            [check_says(&inputs, "cells"), check_says(&inputs, "carries")],
            [stuck, unread],
            "and the carries' watch yet to answer, Carried judges none of what it held"
        );
    }

    #[test]
    fn a_stop_last_heard_is_not_said_of_a_node_away_nor_stepped_in_to() {
        let mut inputs = contract::inputs();
        inputs.stood = Some(crate::starts_stopped::Stood {
            stopped: true,
            newest: Vec::new(),
        });
        let mut starts = |away: Option<i64>| {
            inputs.measured.away = away;
            let drawer = crate::starts_stopped::DRAWER;
            let records = made(&inputs, &["health", drawer]);
            let under = |record: &Value| record["row"]["parent"] == "row:health:starts";
            let drawn = |record: &Value| record["key"] == drawer;
            let row = &keyed(&records, "row:health:starts")["row"];
            let said = row["side"][0]["said"].clone();
            let beside = [records.iter().any(under), records.iter().any(drawn)];
            (said, row["acts"].clone(), beside)
        };
        let step = json!([{"key": "verb:more", "step": "rows"}]);
        assert_eq!(
            [starts(None), starts(Some(1)), starts(None)],
            [
                (json!("stopped"), step.clone(), [true, true]),
                (json!("\u{2026}"), json!([]), [false, false]),
                (json!("stopped"), step, [true, true])
            ],
            "a stop last heard is not a stop known: the node away, Starts is unread with \
             no step, no row under it and no drawer of that row, and says the stop again \
             once the node answers"
        );
    }

    #[test]
    fn healths_starts_steps_in_exactly_while_the_row_that_lifts_a_stop_is_under_it() {
        let mut inputs = contract::inputs();
        let mut both = |stopped: Option<bool>| {
            inputs.stood = stopped.map(|stopped| crate::starts_stopped::Stood {
                stopped,
                newest: Vec::new(),
            });
            let records = made(&inputs, &["health"]);
            // Told as the step finds it: by the row it is under.
            let under = |record: &Value| record["row"]["parent"] == "row:health:starts";
            let acts = keyed(&records, "row:health:starts")["row"]["acts"].clone();
            (acts, records.iter().any(under))
        };
        let step = json!([{"key": "verb:more", "step": "rows"}]);
        assert_eq!(
            [both(Some(true)), both(Some(false)), both(None)],
            [(step, true), (json!([]), false), (json!([]), false)],
            "Health made from the node's one word of how starts stand: the step and the \
             row it lands on come and go together, though two files read that word"
        );
    }

    #[test]
    fn ai_spend_with_no_figure_says_none_only_of_a_day_spend_watch_read() {
        // Harbour is Joel's own: a lent machine's rent has a word of
        // its own to say where it is unread.
        const PARTS: [&str; 2] = ["row:network/ties.reef02:spend", "row:machine/harbour:spend"];
        let sides = |inputs: &crate::inputs::Inputs| {
            let records = made(inputs, &["network/ties.reef02", "machine/harbour"]);
            PARTS.map(|key| keyed(&records, key)["row"]["side"].clone())
        };
        // The collection as spend-watch writes it with nothing spent
        // and no machine rented, each cell named at nought; one that
        // names none of them, with nothing to vouch that it left them
        // out for having spent nothing; and a file that parses and
        // holds no cut by session.
        let nought = json!({"dollars": 0.0, "said": "$0.00", "estimated": false});
        let spans = json!({"hour": nought, "today": nought, "week": nought, "month": nought});
        let sessions = contract::realm()["session"].as_object().cloned();
        let named: serde_json::Map<String, Value> = sessions
            .into_iter()
            .flatten()
            .map(|(id, _)| (id, spans.clone()))
            .collect();
        let quiet = json!({"today": "$0", "findings": [], "sessionsOver": named});
        let unnamed = json!({"today": "$0", "findings": [], "sessionsOver": {}});
        // One on hold: as spend-watch's own examples write it whole, as
        // a build from before the key wrote it, and by the key alone.
        let older = json!({
            "findings": [{"key": "held", "name": "Watch on hold"}], "sessionsOver": {},
        });
        let by_key = json!({"hold": true, "findings": [], "sessionsOver": {}});
        let unread = json!([{"said": "\u{2026}"}]);
        // The network's TIDE01 says what its own calls cost today, which
        // stands as a floor wherever the watch says nothing of it.
        let floor = json!([{"said": "about $6.42+ today"}]);
        // A hold that doesn't say it rents nothing says nothing of which
        // machines are rented, so his own isn't ruled out: its rent is
        // the figure unread there, a word of rent's own.
        let rent_unread = json!([{"said": "\u{2026}", "keep": 3}]);
        let held = [
            (written(HOLD_RENTING), &rent_unread),
            (written(HOLD_RENTING_NOTHING), &unread),
            (older, &rent_unread),
            (by_key, &rent_unread),
        ];
        let shapeless = json!({"today": "$0", "findings": []});
        let null = json!({"today": "$0", "findings": [], "sessionsOver": null});
        let listed = json!({"today": "$0", "findings": [], "sessionsOver": []});
        let mut inputs = contract::inputs();
        inputs.spend = Some(quiet.clone());
        assert_eq!(
            sides(&inputs),
            [json!([{"said": "none"}]), json!([{"said": "none"}])],
            "read and saying no figure of them, they spent none"
        );
        let unseen = [
            (
                Some(unnamed),
                "nor is none said of cells the cut doesn't name, with nothing to vouch \
                 that it left them out",
            ),
            (
                Some(shapeless),
                "nor did a file with no cut by session, where a figure is read",
            ),
            (
                Some(null),
                "nor one whose cut is null, as an older watch wrote it",
            ),
            (
                Some(listed),
                "nor one whose cut is a list: only an object is one",
            ),
            (None, "nor did one whose collection isn't there"),
        ];
        for (spend, machines) in &held {
            inputs.spend = Some(spend.clone());
            assert_eq!(
                sides(&inputs),
                [floor.clone(), (*machines).clone()],
                "a watch on hold read no day, so none would be a figure made up: the \
                 network says what its one cell's harness does, as a floor"
            );
        }
        for (spend, why) in &unseen {
            inputs.spend.clone_from(spend);
            assert_eq!(sides(&inputs), [floor.clone(), unread.clone()], "{why}");
        }
        let held = held.into_iter().map(|(spend, _)| (Some(spend), ""));
        let unseen: Vec<_> = held.chain(unseen).collect();
        inputs.sharing = true;
        for (spend, _) in unseen.into_iter().chain([(Some(quiet), "")]) {
            inputs.spend = spend;
            assert_eq!(
                sides(&inputs),
                [json!([]), json!([])],
                "shared, nothing is said whatever was read, of {:?}: none is an amount \
                 and unread is no less a word, and the row says as little of each",
                inputs.spend
            );
        }
    }

    /// What a spend-watch on hold writes, whole, as its own cases hold
    /// it to its turn (modules/spend-watch/contract/collection): over a
    /// config that rents, and over one that rents nothing.
    const HOLD_RENTING: &str =
        include_str!("../../spend-watch/contract/collection/hold-renting.json");
    const HOLD_RENTING_NOTHING: &str =
        include_str!("../../spend-watch/contract/collection/hold-renting-nothing.json");

    /// One of spend-watch's examples, read.
    fn written(example: &str) -> Value {
        serde_json::from_str(example).expect("spend-watch's example is JSON")
    }

    #[test]
    fn a_hold_that_says_not_whether_it_rents_leaves_rent_unread_and_never_none() {
        let drawer = |spend: Value| {
            let inputs = contract::inputs_but(|realm| realm["spend"] = spend.clone());
            let records = made(&inputs, &["mycelium", "drawer:mycelium:machines"]);
            let found = records
                .iter()
                .find(|one| one["key"] == "drawer:mycelium:machines");
            found.map(|record| record["drawer"].clone())
        };
        // A build from before `rents` wrote no rent on hold whatever it
        // rented: its one finding says it holds, and nothing says more.
        let older = json!({
            "findings": [{"key": "held", "name": "Watch on hold"}], "sessionsOver": {},
        });
        let unread = json!({"name": "Rent", "said": "\u{2026}"});
        let older = drawer(older).expect("rent unread earns Machines its drawer");
        assert_eq!(
            [older["facts"][1].clone(), older["nerd"].clone()],
            [unread.clone(), Value::Null],
            "whether it rents isn't known, so rent is unread, with no note to fold: {older}"
        );
        let renting = drawer(written(HOLD_RENTING)).expect("its note earns the drawer");
        assert_eq!(
            [
                renting["facts"][1].clone(),
                json!(renting["nerd"].as_array().map(Vec::len))
            ],
            [unread, json!(1)],
            "a hold that rents says rent unread over its own note: {renting}"
        );
        assert_eq!(
            drawer(written(HOLD_RENTING_NOTHING)),
            None,
            "and one that says it rents nothing has no rent to say unread"
        );
    }

    /// The record `key` among `records`.
    fn keyed<'a>(records: &'a [Value], key: &str) -> &'a Value {
        let found = records.iter().find(|record| record["key"] == key);
        found.unwrap_or_else(|| panic!("{key} is made"))
    }

    #[test]
    fn notes_alone_earn_machines_its_drawer_on_the_top() {
        let inputs = contract::inputs_but(|realm| {
            realm["spend"]["rent"]["said"] = json!({"rate": "", "today": "", "month": ""});
        });
        let records = made(&inputs, &["mycelium", "drawer:mycelium:machines"]);
        let row = &keyed(&records, "row:mycelium:machines")["row"];
        assert_eq!(
            row["drawer"],
            json!("drawer:mycelium:machines"),
            "with no figure said, what spend-watch says of its figures is still more than the row"
        );
        let drawer = &keyed(&records, "drawer:mycelium:machines")["drawer"];
        assert_eq!(
            drawer["facts"],
            json!([{"name": "Machines", "said": "5 hold cells \u{b7} 37% of 400 cores"}]),
            "its one fact says the row again"
        );
        assert_eq!(
            drawer["nerd"].as_array().map(Vec::len),
            Some(2),
            "and the notes are folded under it"
        );
    }

    #[test]
    fn rent_held_that_is_no_reading_of_now_says_so_over_its_notes() {
        // As spend-watch writes it once its sampler has been quiet an hour: no rate of the
        // whole, and a last note of when the machines were listed.
        const LAST: &str = "The machines were last listed at 10:59, \
                            so what they cost an hour now isn't said.";
        let stale = contract::inputs_but(|realm| {
            let rent = &mut realm["spend"]["rent"];
            rent["seen"] = json!("2026-12-14T10:59:59Z");
            rent["rate"] = Value::Null;
            rent["said"]["rate"] = json!("");
            if let Some(notes) = rent["notes"].as_array_mut() {
                notes.push(json!(LAST));
            }
        });
        let records = made(&stale, &["mycelium", "drawer:mycelium:machines"]);
        let row = &keyed(&records, "row:mycelium:machines")["row"];
        assert_eq!(
            (row["side"].as_array().map(Vec::len), &row["side"][2]),
            (Some(3), &json!({"said": "\u{2026}", "keep": 0})),
            "the row says no rate spend-watch no longer stands by, and the mark for one \
             that can't be said in its place"
        );
        assert_eq!(row["drawer"], json!("drawer:mycelium:machines"));
        let drawer = &keyed(&records, "drawer:mycelium:machines")["drawer"];
        let head = "5 hold cells \u{b7} 37% of 400 cores \u{b7} \u{2026}";
        assert_eq!(
            drawer["facts"],
            json!([
                {"name": "Machines", "said": head},
                {"name": "Rent", "said": "\u{2026}"},
            ]),
            "its drawer says rent is unread, where he looks for it"
        );
        assert_eq!(
            drawer["nerd"].as_array().map(Vec::len),
            Some(3),
            "over spend-watch's notes, each of them: {drawer}"
        );
        assert_eq!(
            drawer["nerd"][2],
            json!({"name": "Note", "said": LAST, "words": true}),
            "the last of which says why, as spend-watch wrote it"
        );
        let homes = made(&stale, &["summary:mycelium"]);
        let home = &keyed(&homes, "summary:mycelium")["summary"]["drawer"];
        let rent = json!({"name": "Rent", "said": "\u{2026}"});
        assert!(
            home["facts"]
                .as_array()
                .is_some_and(|facts| facts.contains(&rent)),
            "and Home's says the same fact: {home}"
        );
        assert!(
            home.get("nerd").is_none(),
            "the notes are Machines' drawer's alone: {home}"
        );
    }

    /// Hears the files of `inputs`' spend-watch as one that stopped
    /// left them: the collection, and beside it a status whose
    /// heartbeat was stamped long before this daemon first read it.
    /// Says whether the collection shown moved by it.
    fn stop_spend_watch(inputs: &mut crate::inputs::Inputs) -> bool {
        let now = Instant::now();
        let collection = inputs.spend.clone();
        inputs.spend_watch.collected(collection);
        let long_ago = json!({"heartbeat": contract::now_ms() / 1000 - 3_600});
        inputs
            .spend_watch
            .beat(Some(&long_ago), true, (now, contract::now_ms()));
        inputs.spend_watch.show(&mut inputs.spend, now)
    }

    // Held back at the source, a stopped watch's collection read as
    // one never written, and Rent left Machines as on an account that
    // rents nothing, at the moment the rent was least watched.
    #[test]
    fn what_a_stopped_spend_watch_left_is_rent_unread_and_never_no_rent() {
        let mut inputs = contract::inputs();
        let machines = |inputs: &crate::inputs::Inputs| {
            let records = made(inputs, &["mycelium", "drawer:mycelium:machines"]);
            let found = records
                .iter()
                .find(|one| one["key"] == "drawer:mycelium:machines");
            let drawer = found.map(|record| record["drawer"].clone());
            let drawer = drawer.unwrap_or_default();
            let notes = drawer["nerd"].as_array().map(Vec::len);
            let spend = keyed(&records, "row:mycelium:spend")["row"]["side"][0]["said"].clone();
            (drawer["facts"][1].clone(), notes, spend)
        };
        let running = machines(&inputs);
        assert!(
            stop_spend_watch(&mut inputs) && inputs.spend.is_none(),
            "the watch stopped, its collection is held back"
        );
        let unread = json!("\u{2026}");
        assert_eq!(
            [running.2.clone() == unread, running.0["said"] == unread],
            [false, false],
            "while the watch runs the fixture says a day's spend and a rate of rent"
        );
        assert_eq!(
            machines(&inputs),
            (
                json!({"name": "Rent", "said": "\u{2026}"}),
                running.1,
                unread
            ),
            "stopped, AI Spend is unread, and Rent is unread over the notes it left: \
             never gone, as it is on an account that rents nothing"
        );
        inputs.sharing = true;
        assert_eq!(
            machines(&inputs).0,
            Value::Null,
            "and on a shared screen nothing of rent is said, as of a watch that runs"
        );
    }

    // Made as the daemon makes it: what rent last listed reaches Idle
    // from the collection itself, where each place's own cases hand a
    // survey the list ready made.
    #[test]
    fn idle_reads_what_rent_last_listed_from_the_collection_itself() {
        let idle = |listed: bool, stopped: bool| {
            let mut inputs = contract::inputs_but(|realm| {
                let machines = realm["machine"].as_object_mut().expect("machines");
                machines.retain(|name, _| name == "harbour");
                let own = json!({"name": "shag", "state": "ready", "worker": false,
                    "cpu": {"cores": 8, "busy": 0.0}});
                machines.insert("shag".to_owned(), own);
                if !stopped {
                    realm["spend"]["rent"]["seen"] = json!("2026-12-14T10:59:59Z");
                }
                if listed {
                    realm["spend"]["rent"]["machines"]["shag"] = json!({"rate": 0.02});
                }
            });
            // Rent sampled lately, left by a watch that has stopped.
            if stopped {
                stop_spend_watch(&mut inputs);
            }
            let records = made(&inputs, &["machines"]);
            keyed(&records, "row:machines:fold:idle")["row"]["side"][2].clone()
        };
        assert_eq!(
            [idle(true, false), idle(false, false)],
            [json!({"said": "\u{2026}", "keep": 0}), Value::Null],
            "rent gone stale, a machine of his own by the node's word that rent last \
             listed costs what can't be said; one it never listed costs none to say"
        );
        assert_eq!(
            [idle(true, true), idle(false, true)],
            [json!({"said": "\u{2026}", "keep": 0}), Value::Null],
            "and the same of what a stopped watch left, whose list is the one held back"
        );
    }

    // Idle's sum was withheld over a machine rent last saw stopped that
    // the node reaches, while that machine's own row and page went on
    // saying its disks' rate as what it costs.
    #[test]
    fn a_machine_rent_saw_stopped_that_the_node_reaches_says_no_rate_in_any_place() {
        let rate_of = |running: bool, unpriced: bool| {
            let inputs = contract::inputs_but(|realm| {
                let machines = realm["machine"].as_object_mut().expect("machines");
                machines.retain(|name, _| name == "harbour");
                let own = json!({"name": "shag", "state": "ready", "worker": true,
                    "cpu": {"cores": 8, "busy": 0.0}});
                machines.insert("shag".to_owned(), own);
                realm["spend"]["rent"]["machines"]["shag"] = json!({"rate": 0.04,
                    "today": 0.96, "running": running, "unpriced": unpriced});
            });
            let records = made(&inputs, &["machines", "machines/idle", "machine/shag"]);
            let side = |key: &str| keyed(&records, key)["row"]["side"].clone();
            let said = |part: &Value| part["said"].clone();
            let row = side("row:machines/idle:machine:shag");
            let page = side("row:machine/shag:spend");
            let under = &keyed(&records, "row:machine/shag:spend:rent")["row"];
            let note = "row:machine/shag:spend:rent-note";
            assert!(
                !records.iter().any(|record| record["key"] == note),
                "a rate withheld wears no plus, so no Note says why it would"
            );
            [
                said(&side("row:machines:fold:idle")[2]),
                row.as_array()
                    .and_then(|row| row.last())
                    .map_or(Value::Null, said),
                said(&page[0]),
                said(&under["side"][0]),
                said(&page[1]),
                page[0]["keep"].clone(),
            ]
        };
        let unread = json!("\u{2026}");
        let rate = json!("about $0.04 an hour");
        let today = json!("about $0.96 today");
        let first = json!(0);
        let withheld = [&unread, &unread, &unread, &unread, &today, &first].map(Value::clone);
        assert_eq!(
            [
                rate_of(false, true),
                rate_of(false, false),
                rate_of(true, false)
            ],
            [
                withheld.clone(),
                withheld,
                [
                    rate.clone(),
                    rate.clone(),
                    rate.clone(),
                    rate,
                    today,
                    json!(3)
                ],
            ],
            "one reading, one word: Idle's sum, the machine's row, its page and its Rent \
             say no rate where rent saw it stopped and the node reaches it, its day \
             as rent says it; and each says the rate where the two agree"
        );
    }

    // The same rule the other way: the node says a machine is stopped
    // and rent's last sample, taken before the daemon heard of the stop,
    // saw it running, so the rate listed is a running machine's. Once
    // rent has sampled since and still sees it running, it is a machine
    // that goes on costing after it was let go, and rent's rate is said.
    #[test]
    fn a_machine_the_node_stopped_says_no_rate_until_rent_samples_after_the_stop() {
        let seen = crate::clock::ms_of(&json!("2026-12-14T11:48:10Z")).expect("rent's sample");
        let said_of = |state: &str, running: bool, heard: Option<i64>| {
            let mut inputs = contract::inputs_but(|realm| {
                let machines = realm["machine"].as_object_mut().expect("machines");
                machines.retain(|name, _| name == "harbour");
                let own = json!({"name": "shag", "state": state, "worker": true,
                    "cpu": {"cores": 8, "busy": 0.0}});
                machines.insert("shag".to_owned(), own);
                realm["spend"]["rent"]["machines"]["shag"] =
                    json!({"rate": 2.05, "today": 0.96, "running": running});
            });
            assert_eq!(
                inputs.spend.as_ref().map(|spend| &spend["rent"]["seen"]),
                Some(&json!("2026-12-14T11:48:10Z")),
                "the sample the hearing is weighed against is the realm's own"
            );
            // When the daemon first heard the node say so, against the
            // sample the realm's rent was taken at.
            inputs.measured.stopped = heard
                .map(|heard| ("shag".to_owned(), seen + heard))
                .into_iter()
                .collect();
            let records = made(&inputs, &["machines", "machines/away", "machine/shag"]);
            let listed = |record: &&Value| {
                let key = record["key"].as_str().unwrap_or_default();
                key.starts_with("row:machines") && key.ends_with(":machine:shag")
            };
            let row = records.iter().find(listed).expect("its row in Machines");
            let last = row["row"]["side"].as_array().and_then(|side| side.last());
            let page = &keyed(&records, "row:machine/shag:spend")["row"]["side"];
            let under = &keyed(&records, "row:machine/shag:spend:rent")["row"]["side"];
            [
                last.cloned().unwrap_or_default(),
                page[0].clone(),
                under[0].clone(),
            ]
            .map(|part| part["said"].clone())
        };
        let unread = json!("\u{2026}");
        let rate = json!("about $2.05 an hour");
        let withheld = [&unread, &unread, &unread].map(Value::clone);
        let rated = [&rate, &rate, &rate].map(Value::clone);
        assert_eq!(
            [
                said_of("stopped", true, Some(1)),
                said_of("released", true, Some(1)),
                said_of("stopped", true, Some(0)),
                said_of("stopped", true, None),
            ],
            [&withheld, &withheld, &withheld, &withheld].map(Clone::clone),
            "stopped or released by the node's word, first heard after rent's last \
             sample or in its very millisecond, or at no moment known, and running \
             by rent's: no place says the running rate"
        );
        assert_eq!(
            [
                said_of("stopped", true, Some(-1)),
                said_of("released", true, Some(-60_000)),
                said_of("unreachable", true, Some(1)),
                said_of("stopped", false, Some(1)),
                said_of("stopped", false, Some(-1)),
            ],
            [&rated, &rated, &rated, &rated, &rated].map(Clone::clone),
            "sampled since the stop was heard and still running by rent's word, each \
             place says rent's rate again: it goes on costing; out of reach the node \
             says neither, so rent's word stands; and stopped by both, sampled since \
             or not, the rate is its disks'"
        );
    }

    // A reading in every place, one word: a machine rent lists running
    // at a rate too small to say withholds Idle's sum, and its own row
    // and page say the same mark for its rate beside a day that is said.
    #[test]
    fn a_running_rate_too_small_to_say_is_unread_in_idles_sum_its_row_and_its_page() {
        let inputs = contract::inputs_but(|realm| {
            let machines = realm["machine"].as_object_mut().expect("machines");
            machines.retain(|name, _| name == "harbour");
            let own = json!({"name": "shag", "state": "ready", "worker": true,
                "cpu": {"cores": 8, "busy": 0.0}});
            machines.insert("shag".to_owned(), own);
            realm["spend"]["rent"]["machines"]["shag"] =
                json!({"rate": 0.004, "today": 0.96, "running": true});
        });
        let records = made(&inputs, &["machines", "machines/idle", "machine/shag"]);
        let side = |key: &str| keyed(&records, key)["row"]["side"].clone();
        let last = |side: Value| side.as_array().and_then(|side| side.last().cloned());
        let unread = |keep: u8| json!({"said": "\u{2026}", "keep": keep});
        assert_eq!(
            [
                last(side("row:machines:fold:idle")),
                last(side("row:machines/idle:machine:shag")),
                Some(side("row:machine/shag:spend")[0].clone()),
            ],
            [Some(unread(0)), Some(unread(0)), Some(unread(0))],
            "the sum, its row and its page say the one mark, the first shed: \
             {records:?}"
        );
        assert_eq!(
            [
                side("row:machine/shag:spend")[1]["said"].clone(),
                side("row:machine/shag:spend:rent")[0]["said"].clone(),
            ],
            [json!("about $0.96 today"), json!("\u{2026}")],
            "beside the day it has cost, and under it its Rent says the mark too"
        );
    }

    #[test]
    fn rent_that_is_stale_absent_or_on_a_shared_screen_says_no_figure_anywhere() {
        fn aged(realm: &mut Value) {
            realm["spend"]["rent"]["seen"] = json!("2026-12-14T10:59:59Z");
        }
        // As spend-watch writes its collection on hold where its config
        // rents.
        fn on_hold(realm: &mut Value) {
            realm["spend"] = written(HOLD_RENTING);
        }
        let places = [
            "mycelium",
            "summary:mycelium",
            "machines",
            "machines/idle",
            "machines/away",
            "machine/heron",
            "drawer:machine:heron",
            "footprint",
        ];
        let stale = contract::inputs_but(aged);
        let (mut shared_stale, mut shared_on_hold) =
            (contract::inputs_but(aged), contract::inputs_but(on_hold));
        (shared_stale.sharing, shared_on_hold.sharing) = (true, true);
        let absent = contract::inputs_but(|realm| {
            realm["spend"]
                .as_object_mut()
                .map(|spend| spend.remove("rent"));
        });
        // A watch on hold over a config that rents nothing: no rent at
        // all, and its own word that it rents none.
        let held_bare =
            contract::inputs_but(|realm| realm["spend"] = written(HOLD_RENTING_NOTHING));
        let mut shared = contract::inputs();
        shared.sharing = true;
        // Stale, Machines' drawer is made, and is where a figure would hide.
        let whole = [&places[..], &["drawer:mycelium:machines"]].concat();
        let fresh = said(&contract::inputs(), &whole);
        // Each made alone first, as the cases below are, so a silence
        // is a place that says nothing and not one left unmade.
        for place in &whole {
            made(&stale, &[place]);
        }
        let lapsed = said(&stale, &whole);
        assert!(
            said(&contract::inputs_but(on_hold), &whole).contains("on hold"),
            "unshared, a hold's own note is said, which the shared cases below must not"
        );
        let figures = [
            "about $",
            "an hour",
            "Rent Today",
            "Rent This Month",
            "Rented Since",
            "loose disks",
            "Made For",
        ];
        for figure in figures {
            assert!(
                fresh.contains(figure),
                "read now, {figure} is said: {fresh}"
            );
            assert!(
                !lapsed.contains(figure),
                "stale, nothing says {figure}: {lapsed}"
            );
        }
        // A lent machine's own row says its cost unread, never its cells'
        // spend alone, which would read as a machine that costs nothing.
        for (why, inputs) in [("stale", &stale), ("absent", &absent)] {
            let page = made(inputs, &["machine/heron"]);
            assert_eq!(
                keyed(&page, "row:machine/heron:spend")["row"]["side"][0],
                json!({"said": "\u{2026}", "keep": 3}),
                "{why}, a lent machine's rent reads unread"
            );
        }
        // Shared, rent that is no reading of now is no word either: its
        // unread fact and spend-watch's notes would say what is rented.
        // Unshared with no rent, AI Spend's own amounts still stand;
        // a hold read no day, so only a cell's own floor is said.
        let cases = [
            ("absent", &absent, true),
            ("on hold and renting nothing", &held_bare, true),
            ("shared", &shared, false),
            ("shared and stale", &shared_stale, false),
            ("shared and on hold", &shared_on_hold, false),
        ];
        for (why, inputs, amounts) in cases {
            // Each place is made when asked for alone, so a silence
            // below is a place that says nothing, not one left unmade.
            for place in places {
                made(inputs, &[place]);
            }
            let said = said(inputs, &whole);
            assert_eq!(
                said.contains('$'),
                amounts,
                "{why}, an amount is said only where AI Spend's own stand: {said}"
            );
            let words = [
                "an hour",
                "Rent",
                "on hold",
                "loose disks",
                "Made For",
                "drawer:mycelium:machines",
            ];
            for word in words {
                assert!(!said.contains(word), "{why}, nothing says {word}: {said}");
            }
        }
    }

    #[test]
    fn networks_reads_as_the_contract_writes_it() {
        contract::holds("networks", &[]);
    }

    #[test]
    fn a_headings_fold_reads_as_the_contract_writes_it() {
        contract::holds("networks/rest/repository", &[]);
    }

    #[test]
    fn a_networks_page_reads_as_the_contract_writes_it() {
        contract::holds("network/ties.reef02", &["drawer:network:ties.reef02"]);
    }

    #[test]
    fn machines_reads_as_the_contract_writes_it() {
        contract::holds("machines", &[]);
    }

    #[test]
    fn a_machines_page_reads_as_the_contract_writes_it() {
        contract::holds("machine/heron", &["drawer:machine:heron"]);
    }

    #[test]
    fn health_reads_as_the_contract_writes_it() {
        contract::holds("health", &[]);
    }

    #[test]
    fn the_node_itself_by_machine_is_a_place_under_footprint() {
        let list = made(&contract::inputs(), &["footprint/node"]);
        let names = list.iter().filter_map(|row| row["row"]["name"].as_str());
        assert_eq!(
            names.collect::<Vec<_>>(),
            ["harbour", "heron", "osprey", "tern"],
            "a row for each reached machine that says a node, as their keys order them; \
             the one that says none and the two out of reach have no row"
        );
    }

    #[test]
    fn footprint_reads_as_the_contract_writes_it() {
        contract::holds("footprint", &[]);
    }
}
