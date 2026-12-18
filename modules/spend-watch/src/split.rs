//! The top of AI Spend as three rows of today's, where the account
//! rents machines: what the model calls cost, what the machines cost,
//! and the two together. Rent stood beside AI Spend and never in it
//! (B3QV1X's audit of 18 December), so the place's top said a day's
//! cost that left the machines out.
//!
//! Today's own row is served as it was, key, drawer and cuts behind it,
//! under the name «Model Calls», its side saying «today» since its name
//! no longer does, and found by that word still (`keywords`). Straight after what's behind it come «Machines»,
//! rent's today and month in the watch's own words, each a floor where
//! rent says its span short, and «All Told», the two days summed, a
//! floor where rent's is one. Machines says no idle figure: idle is the
//! agents daemon's one reading, so the row bears a door to its place
//! (`held.place`) instead, lest two places say different things of it.
//!
//! The rows are made from the collection as it is written, so a watch
//! serving only what was written (`daemon::serve`) serves them too.
//! They stand only where the collection says `rent` and a pass made
//! it: an account that rents nothing keeps its one row of today, a
//! watch on hold its one row of the hold, and the list shown while the
//! screen is shared has none, each being an amount.

use crate::money::{dollars, maybe_about};
use serde_json::{Value, json};

/// The key of today's row, which the split serves as «Model Calls».
pub const CALLS: &str = "row:spend:period:today";
/// The key of the machines' row.
pub const MACHINES: &str = "row:spend:rent";
/// The key of the row that sums the two.
pub const ALL_TOLD: &str = "row:spend:all-told";

/// What today's row is named where the split stands.
const CALLED: &str = "Model Calls";
/// The word today's row is still found by, which its name said.
const FOUND_BY: &str = "today";
/// The launcher's place Machines opens: the agents daemon's, which
/// alone says what idles.
const DOOR: &str = "agents:machines";
/// How many machines Machines' drawer names before the rest are one
/// fact, as a cut shows twelve rows.
const MOST: usize = 12;
/// The least a machine's day is said from, as every figure is.
const LEAST: f64 = 0.005;
/// What a figure that wasn't read says, never nought.
const UNREAD: &str = "\u{2026}";

/// Serves today's row among `rows`, the shown place's, as «Model
/// Calls» and lays Machines and All Told after what's behind it, from
/// the collection `whole`.
pub fn split(rows: &mut Vec<Value>, whole: &Value) {
    let rent = &whole["rent"];
    if whole["hold"] == true || !rent.is_object() {
        return;
    }
    let top = |row: &Value| row["key"] == CALLS && row.get("parent").is_none();
    let Some(at) = rows.iter().position(top) else {
        return;
    };
    rows[at]["name"] = json!(CALLED);
    if let Some(today) = whole["today"].as_str().filter(|said| !said.is_empty()) {
        rows[at]["side"] = json!([{"said": today}]);
    }
    rows[at]["keywords"] = json!([FOUND_BY]);
    renamed(&mut rows[at]);
    let behind = rows[at + 1..].iter().take_while(|row| under(row)).count();
    let after = at + 1 + behind;
    let made = [Some(machines(rent)), all_told(&whole["todaySpent"], rent)];
    rows.splice(after..after, made.into_iter().flatten());
}

/// Says the row's new name wherever it said its old one: in what it
/// copies and at the head of its drawer. Left as they were, a pasted
/// «Today: about $960» beside All Told's larger figure would read as
/// the day's whole, which the split is there to stop.
fn renamed(row: &mut Value) {
    for act in row["acts"].as_array_mut().into_iter().flatten() {
        let copy = act["copy"]
            .as_str()
            .and_then(|copy| copy.strip_prefix("Today:"));
        if let Some(copy) = copy.map(|rest| format!("{CALLED} today:{rest}")) {
            act["copy"] = json!(copy);
        }
    }
    let titled = row.get("drawer").and_then(|drawer| drawer.get("title"));
    if titled.is_some_and(|title| title == "Today") {
        row["drawer"]["title"] = json!(CALLED);
    }
}

/// Whether a row is behind another of the place, and not behind an
/// answer, which no row is (`ready::rows`).
fn under(row: &Value) -> bool {
    row["parent"]
        .as_str()
        .is_some_and(|parent| !parent.starts_with("row:spend:answer:"))
}

/// Whether rent wasn't read: marked so, or saying no hour, which rent
/// that is read never does (the guide's Rent).
fn unread(rent: &Value) -> bool {
    rent["unread"] == true || rent["hours"].as_array().is_none_or(Vec::is_empty)
}

/// A span of rent in the watch's own words, which end in `+` where the
/// span is short, and whether it's a floor. A span that counted under
/// half a cent is said in no words there, so it is said here as
/// nought, a floor unless a list within the hour speaks of now and no
/// minute of it went uncounted.
fn span(rent: &Value, of: &str) -> (String, bool) {
    let said = rent["said"][of].as_str().unwrap_or_default();
    if !said.is_empty() {
        return (said.to_owned(), said.ends_with('+'));
    }
    let whole = rent["rate"].is_number() && rent["uncounted"][of].as_i64() == Some(0);
    let floor = if whole { "" } else { "+" };
    (format!("{}{floor}", dollars(0.0)), !whole)
}

/// A row of the split's own, at the place's top level.
fn row(key: &str, name: &str, glyph: &str, side: &Value, copy: &str) -> Value {
    let id = key.trim_start_matches("row:spend:");
    json!({
        "key": key, "thing": format!("spend:{id}"), "place": crate::ready::PLACE,
        "kind": id, "name": name, "glyph": glyph, "hue": "muted", "depth": 0,
        "side": side, "acts": [{"key": "verb:copy", "copy": copy}],
        "held": {"marked": true},
    })
}

/// The machines' row: rent's today and its month, with a door to the
/// agents daemon's Machines and, in its drawer, each machine's day.
/// Rent unread says the unread mark with why, and no figure.
fn machines(rent: &Value) -> Value {
    let name = "Machines";
    let mut made = if unread(rent) {
        let why = rent["notes"][0].as_str().unwrap_or_default();
        let copy = format!("{name}: rent unread. {why}");
        let mut made = row(
            MACHINES,
            name,
            "computer",
            &json!([{"said": UNREAD}]),
            copy.trim(),
        );
        if !why.is_empty() {
            made["note"] = json!(why);
        }
        made
    } else {
        let (today, floor) = span(rent, "today");
        let (month, _) = span(rent, "month");
        let side = json!([{"said": format!("{today} today")},
            {"said": format!("{month} this month")}]);
        let copy = format!("{name}: {today} today, {month} this month");
        let mut made = row(MACHINES, name, "computer", &side, &copy);
        let rate = rent["said"]["rate"].as_str().unwrap_or_default();
        if !rate.is_empty() {
            made["note"] = json!(rate);
        }
        let facts = days(rent, floor);
        if !facts.is_empty() {
            made["drawer"] = json!({"eyebrow": "today \u{b7} rent", "title": name,
                "facts": facts, "body": ""});
        }
        made
    };
    made["held"]["place"] = json!(DOOR);
    made
}

/// Each machine rent lists that cost half a cent or more today, as a
/// drawer's fact, largest first and by name where two cost alike: the
/// twelve that cost most, the rest as one fact that counts them and
/// sums their day, a floor where any of theirs is. A day is a floor
/// where rent's is, or where the machine's rate is short of something
/// the table has no rate for.
fn days(rent: &Value, floor: bool) -> Vec<Value> {
    let mut each: Vec<(&str, f64, bool)> = rent["machines"]
        .as_object()
        .into_iter()
        .flatten()
        .map(|(name, machine)| {
            let today = machine["today"].as_f64().unwrap_or_default();
            (name.as_str(), today, floor || machine["unpriced"] == true)
        })
        .filter(|(_, today, _)| *today >= LEAST)
        .collect();
    each.sort_by(|one, other| other.1.total_cmp(&one.1).then_with(|| one.0.cmp(other.0)));
    let said = |spent: f64, floor: bool| {
        let floor = if floor { "+" } else { "" };
        format!("{}{floor}", maybe_about(dollars(spent), true))
    };
    let beyond = each.split_off(each.len().min(MOST));
    let mut facts: Vec<Value> = each
        .iter()
        .map(|(name, today, floor)| json!({"name": name, "said": said(*today, *floor)}))
        .collect();
    if !beyond.is_empty() {
        let sum: f64 = beyond.iter().map(|(_, today, _)| today).sum();
        let short = beyond.iter().any(|(_, _, floor)| *floor);
        facts.push(json!({"name": format!("{} more", beyond.len()), "said": said(sum, short)}));
    }
    facts
}

/// The row that sums the day's model calls, `calls` as the collection
/// says them (`todaySpent`), and the machines' day: a floor where
/// rent's day is one, and the model calls alone as a floor where rent
/// is unread. None where the collection says no such figure, as one an
/// older watch wrote.
fn all_told(calls: &Value, rent: &Value) -> Option<Value> {
    let spent = calls["dollars"].as_f64()?;
    let estimated = calls["estimated"] == true;
    let (sum, about, floor, note) = if unread(rent) {
        (
            spent,
            estimated,
            true,
            "model calls alone: the machines' rent is unread",
        )
    } else {
        let rented = rent["today"].as_f64().unwrap_or_default();
        let (_, floor) = span(rent, "today");
        // Rent is priced by a table and read from no bill, so a sum that
        // holds any of it is about.
        (
            spent + rented,
            estimated || rented >= LEAST,
            floor,
            "model calls and machines",
        )
    };
    let floor = if floor { "+" } else { "" };
    let said = format!("{}{floor} today", maybe_about(dollars(sum), about));
    let name = "All Told";
    let copy = format!("{name}: {said}");
    let mut made = row(ALL_TOLD, name, "cost", &json!([{"said": said}]), &copy);
    made["note"] = json!(note);
    Some(made)
}

#[cfg(test)]
#[path = "split_tests.rs"]
mod tests;
