//! The count as a person reads it in a terminal: whether the swarm is
//! well on the first line, each group of numbers on a line that names
//! it, and under them only the webs that hold what is wrong.

use serde_json::Value;

use crate::swarm::{BOLD, FAINT, GAP, Look, drawn_width, padded, unmarked};

/// How wide the rows' names are drawn, the longest of them and a gap.
const NAMED: usize = 11;

/// The most webs said to hold what is wrong before the rest are counted.
const MOST_WEBS: usize = 12;

/// `count`, as [`super::count`] makes it, drawn for a person as `look`
/// says.
#[must_use]
pub fn drawn(count: &Value, look: &Look) -> String {
    // A minute the node gave no count has no rows to draw.
    if count["unread"].is_string() {
        return format!("{}\n", head(count, look));
    }
    let mut lines = vec![head(count, look), String::new()];
    let rows = [
        ("cells", cells(&count["cells"])),
        ("ended", ended(&count["ended"])),
        ("necromass", necromass(&count["necromass"])),
        ("questions", questions(&count["questions"], &count["at"])),
        ("needs", unread_whole(&count["needs"])),
        ("overload", unread_whole(&count["overloaded"])),
        ("talk", talk(&count["talk"])),
        ("receptors", receptors(&count["receptors"])),
        ("for you", for_you(&count["for_you"])),
        ("landed", landed(&count["landed"])),
    ];
    for (name, said) in rows {
        let said = match said {
            Said::Read(said) => said,
            Said::Unread(why) => look.paint(FAINT, &why),
        };
        lines.push(format!("{}{said}", padded(name, NAMED)));
    }
    let ill = ill_webs(&count["woven"], look);
    if !ill.is_empty() {
        lines.push(String::new());
        lines.push("where".to_owned());
        lines.extend(ill);
    }
    lines.push(String::new());
    lines.join("\n")
}

/// What a row says: its numbers, or that none of them was read.
enum Said {
    Read(String),
    Unread(String),
}

/// The realm, whether it is well, what is wrong where it isn't, and
/// when it was read.
fn head(count: &Value, look: &Look) -> String {
    let realm = unmarked(count["realm"].as_str().unwrap_or_default());
    let state = match count["well"].as_bool() {
        Some(true) => "well".to_owned(),
        Some(false) => {
            let wrong = count["wrong"].as_array().map(Vec::as_slice);
            let wrong: Vec<String> = wrong.unwrap_or_default().iter().map(wrong_said).collect();
            format!("not well: {}", wrong.join(" · "))
        }
        None => format!("can't say: {}", unknown(count)),
    };
    let read = count["at"].as_str().and_then(|at| look.when(at));
    let read = read.map_or_else(String::new, |read| format!(" · read {read}"));
    format!("{} · {state}{read}", look.paint(BOLD, &realm))
}

/// One thing wrong, as a person says it.
fn wrong_said(wrong: &Value) -> String {
    let n = wrong["n"].as_u64().unwrap_or_default();
    match wrong["what"].as_str() {
        Some("stuck") => format!("{} stuck", figure(n)),
        Some("out_of_reach") => format!("{} out of reach", figure(n)),
        Some("receptors_failing") => counted(n, "receptor failing", "receptors failing"),
        other => format!("{} {}", figure(n), other.unwrap_or("wrong")),
    }
}

/// What wasn't read that could be wrong, so whether it is well can't
/// be said.
fn unknown(count: &Value) -> String {
    if let Some(why) = count["unread"].as_str() {
        return unmarked(why);
    }
    let mut unread = Vec::new();
    if count["cells"]["alive"].is_null() {
        unread.push("cells not read");
    } else if count["cells"]["stuck"].is_null() {
        unread.push("stuck cells not read");
    }
    if count["receptors"]["failing"].is_null() {
        unread.push("receptors not read");
    }
    unread.join(" · ")
}

/// `n` with a comma between its thousands.
pub(super) fn figure(n: u64) -> String {
    let digits = n.to_string();
    let mut figure = String::with_capacity(digits.len() + digits.len() / 3);
    for (at, digit) in digits.chars().enumerate() {
        if at > 0 && (digits.len() - at).is_multiple_of(3) {
            figure.push(',');
        }
        figure.push(digit);
    }
    figure
}

/// `n` as a figure with the words that agree with it.
fn counted(n: u64, one: &str, more: &str) -> String {
    format!("{} {}", figure(n), if n == 1 { one } else { more })
}

/// Each of `items` that is read and not none, as its figure and words.
fn items(group: &Value, items: &[(&str, &str)]) -> Vec<String> {
    items
        .iter()
        .filter_map(|(field, words)| {
            let n = group[*field].as_u64().filter(|n| *n > 0)?;
            Some(format!("{} {words}", figure(n)))
        })
        .collect()
}

/// `said` joined as a row, with why the rest isn't read where some of
/// the group's numbers aren't.
fn row(group: &Value, mut said: Vec<String>) -> Said {
    if let Some(why) = group["unread"].as_str() {
        said.push(format!("not all read: {}", unmarked(why)));
    }
    Said::Read(said.join(" · "))
}

/// A group none of whose numbers is read, with why.
fn unread_whole(group: &Value) -> Said {
    let why = group["unread"].as_str().unwrap_or("the node didn't say");
    Said::Unread(format!("not read: {}", unmarked(why)))
}

/// How the cells stand.
fn cells(group: &Value) -> Said {
    let Some(alive) = group["alive"].as_u64() else {
        return unread_whole(group);
    };
    let mut said = vec![format!("{} alive", figure(alive))];
    said.extend(items(group, STANDINGS));
    row(group, said)
}

/// Each way a cell stands, by its field and the glossary's words for it.
const STANDINGS: &[(&str, &str)] = &[
    ("moving", "moving"),
    ("quiet", "quiet"),
    ("dormant", "dormant"),
    ("paused", "paused"),
    ("needs_you", "needs you"),
    ("out_of_reach", "out of reach"),
    ("lately_out_of_reach", "lately out of reach"),
    ("stuck", "stuck"),
];

/// «in the last day on kestrel», as a count of this machine's alone
/// says where and when it is of.
fn in_the_day(group: &Value) -> String {
    let on = group["machine"].as_str();
    let on = on.map_or_else(String::new, |machine| format!(" on {}", unmarked(machine)));
    format!("in the last day{on}")
}

/// How many other machines hold cells this count says nothing of.
fn machines_unread(group: &Value) -> Option<String> {
    let n = group["machines_unread"].as_u64().filter(|n| *n > 0)?;
    Some(counted(n, "machine not read", "machines not read"))
}

/// The sessions that ended, by how.
fn ended(group: &Value) -> Said {
    let Some(n) = group["n"].as_u64() else {
        return unread_whole(group);
    };
    let mut said = vec![format!("{} {}", figure(n), in_the_day(group))];
    let hows = [
        ("asked", "asked"),
        ("exited", "exited"),
        ("failed", "failed"),
        ("killed", "killed"),
        ("unstarted", "never started"),
        ("unsaid", "not said"),
    ];
    said.extend(items(group, &hows));
    said.extend(machines_unread(group));
    row(group, said)
}

/// The sessions that ended across the realm, by how each ended in the
/// mycelium's words, as the humus says.
fn necromass(group: &Value) -> Said {
    let Some(n) = group["n"].as_u64() else {
        return unread_whole(group);
    };
    let machines = group["machines"].as_u64().unwrap_or_default();
    let on = counted(machines, "machine", "machines");
    let mut said = vec![format!("{} ended in the last day on {on}", figure(n))];
    let hows = [
        ("septum", "septum"),
        ("landed", "landed"),
        ("autolysis", "autolysis"),
        ("tended", "ended by tending"),
        ("lost", "lost"),
        ("dieback", "dieback"),
        ("other", "otherwise"),
        ("unsaid", "not said"),
    ];
    said.extend(items(group, &hows));
    let unread = group["lines_unread"].as_u64().filter(|n| *n > 0);
    said.extend(unread.map(|n| counted(n, "line not read", "lines not read")));
    row(group, said)
}

/// What landed.
fn landed(group: &Value) -> Said {
    let Some(n) = group["n"].as_u64() else {
        return unread_whole(group);
    };
    let mut said = vec![format!("{} {}", figure(n), in_the_day(group))];
    said.extend(machines_unread(group));
    row(group, said)
}

/// The questions unanswered, the holds standing, and how long the
/// oldest question has waited at `at`.
fn questions(group: &Value, at: &Value) -> Said {
    let Some(waiting) = group["waiting"].as_u64() else {
        return unread_whole(group);
    };
    let mut said = vec![format!("{} waiting", figure(waiting))];
    if let Some(holds) = group["holds"].as_u64().filter(|holds| *holds > 0) {
        said.push(counted(holds, "hold", "holds"));
    }
    let instant = |said: &Value| said.as_str()?.parse::<jiff::Timestamp>().ok();
    if let (Some(oldest), Some(at)) = (instant(&group["oldest"]), instant(at)) {
        said.push(format!("oldest {}", lasted(at.duration_since(oldest))));
    }
    row(group, said)
}

/// How long `span` is, in its largest two units.
fn lasted(span: jiff::SignedDuration) -> String {
    let minutes = span.as_mins().max(0);
    let (days, hours, minutes) = (minutes / 1440, minutes / 60 % 24, minutes % 60);
    match (days, hours, minutes) {
        (0, 0, 0) => "under a minute".to_owned(),
        (0, 0, minutes) => format!("{minutes} m"),
        (0, hours, 0) => format!("{hours} h"),
        (0, hours, minutes) => format!("{hours} h {minutes} m"),
        (days, 0, _) => format!("{days} d"),
        (days, hours, _) => format!("{days} d {hours} h"),
    }
}

/// The fewest cells talking before the busiest five's share says
/// anything: among five, they sent all of it.
const SHARED_AMONG: u64 = 6;

/// What the cells sent, and how much of the hour's the busiest five did.
fn talk(group: &Value) -> Said {
    let (Some(hour), Some(today)) = (group["hour"].as_u64(), group["today"].as_u64()) else {
        return unread_whole(group);
    };
    let mut said = vec![format!(
        "{} this hour",
        counted(hour, "message", "messages")
    )];
    let busiest = group["hour_busiest_five"].as_u64().unwrap_or_default();
    if hour > 0
        && group["cells"]
            .as_u64()
            .is_some_and(|cells| cells >= SHARED_AMONG)
    {
        said.push(format!("busiest five sent {}%", busiest * 100 / hour));
    }
    said.push(format!("{} today", figure(today)));
    row(group, said)
}

/// How the receptors stand.
fn receptors(group: &Value) -> Said {
    if group["failing"].is_null() {
        return unread_whole(group);
    }
    let states = [
        ("feeding", "feeding"),
        ("silent", "silent"),
        ("off", "off"),
        ("failing", "failing"),
    ];
    let mut said = items(group, &states);
    if said.is_empty() && group["unread"].is_null() {
        said.push("none".to_owned());
    }
    row(group, said)
}

/// What is for the person.
fn for_you(group: &Value) -> Said {
    let mut said = Vec::new();
    match group["cells"].as_u64() {
        Some(0) if !group["unread"].is_null() => said.push("no cell needs you".to_owned()),
        Some(0) | None => {}
        Some(cells) => said.push(counted(cells, "cell needs you", "cells need you")),
    }
    if let Some(to_dos) = group["to_dos"].as_u64().filter(|to_dos| *to_dos > 0) {
        said.push(counted(to_dos, "to-do", "to-dos"));
    }
    said.extend(items(group, &[("ready", "ready")]));
    if said.is_empty() && group["unread"].is_null() {
        said.push("nothing".to_owned());
    }
    row(group, said)
}

/// A row for each web holding a cell stuck or out of reach, the worst
/// first as the count has them: its name, what is wrong in it, and its
/// title. Past [`MOST_WEBS`] the rest are counted.
fn ill_webs(woven: &Value, look: &Look) -> Vec<String> {
    let wrong = &[("stuck", "stuck"), ("out_of_reach", "out of reach")][..];
    let ill: Vec<(String, String, String)> = woven
        .as_array()
        .map(Vec::as_slice)
        .unwrap_or_default()
        .iter()
        .filter_map(|web| {
            let wrong = items(web, wrong);
            if wrong.is_empty() {
                return None;
            }
            let alive = web["alive"].as_u64().unwrap_or_default();
            let said = format!("{} alive · {}", figure(alive), wrong.join(" · "));
            let name = unmarked(web["name"].as_str().unwrap_or_default());
            // The cells woven into no web have no name and no title.
            let title = match web["name"].as_str() {
                Some(_) => unmarked(web["title"].as_str().unwrap_or_default()),
                None => "on their own".to_owned(),
            };
            Some((name, said, title))
        })
        .collect();
    let shown = &ill[..ill.len().min(MOST_WEBS)];
    let widest = |of: fn(&(String, String, String)) -> &String| {
        let widths = shown.iter().map(|web| drawn_width(of(web)));
        widths.max().unwrap_or_default()
    };
    let (named, said_in) = (widest(|web| &web.0), widest(|web| &web.1));
    let left = look
        .width
        .saturating_sub(GAP.len() * 3 + named + said_in)
        .max(crate::swarm::NARROWEST);
    let mut rows: Vec<String> = shown
        .iter()
        .map(|(name, said, title)| {
            let lead = format!("{GAP}{}{GAP}{}", padded(name, named), padded(said, said_in));
            let title = look.fitted(title, left);
            format!("{lead}{GAP}{}", look.paint(FAINT, &title))
                .trim_end()
                .to_owned()
        })
        .collect();
    if ill.len() > shown.len() {
        let more = (ill.len() - shown.len()) as u64;
        rows.push(format!("{GAP}and {} more", figure(more)));
    }
    rows
}
