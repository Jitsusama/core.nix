//! What each line of a guard's journal says as a row of the journal's
//! text, after when, whose and in what band, which `reads` sets out.

use crate::pace::Paced;
use crate::units::shown as size;
use crate::words::span;
use serde_json::Value;
use std::fmt::Write as _;

/// How long the walk `entry` took, `seconds`, how many places it spared
/// and how many it rested where it says, how many a fault left short
/// or with no size where any, and that a hold cut it short where one
/// did.
fn walked_for(entry: &Value, seconds: f64) -> String {
    let counted = |key: &str| {
        entry[key]
            .as_u64()
            .map_or_else(String::new, |count| format!(", {count} {key}"))
    };
    let cut = entry["cut_short"].as_bool() == Some(true);
    let cut = if cut { ", cut short by a hold" } else { "" };
    let (spared, rested) = (counted("spared"), counted("rested"));
    let short = entry["short"]
        .as_u64()
        .map_or_else(String::new, |count| format!(", {count} not sized whole"));
    format!("in {}{spared}{rested}{short}{cut}", span(seconds))
}

/// What one of a measure's costliest walks says. One place a measure
/// walked frees nothing, so its size is what the walk read, as a walk's
/// is, and what says its place, how long the walk took, how much the
/// place holds, and why no stamp keeps its size, where the line says.
fn sized(entry: &Value) -> [String; 4] {
    let why = match entry["unkept"].as_str() {
        Some("unstamped") => ", kept by no stamp: none was told",
        Some("unsettled") => ", kept by no stamp: its subvolume had just changed",
        Some("missed") => ", kept by no stamp: a fault hid part of it",
        Some("failed") => ", unsized: the walk failed",
        _ => "",
    };
    [
        "sized".to_owned(),
        "holders".to_owned(),
        entry["read"].as_u64().map_or_else(String::new, size),
        format!(
            "{} in {}, holding {}{why}",
            entry["path"].as_str().unwrap_or("?"),
            span(entry["seconds"].as_f64().unwrap_or(0.0)),
            size(entry["bytes"].as_u64().unwrap_or(0)),
        ),
    ]
}

/// What a survey's count of the quests a carry's marks hold says.
/// They free nothing, so the size is what the marks hold beside each
/// quest's `tmp/`, and what says how many quests, how many entries
/// there no survey has sized yet, how long ago the oldest mark was
/// written, where any says, and that a mark in any machine's folder
/// held, where this machine's names weren't told.
fn carried(entry: &Value) -> [String; 4] {
    let quests = match entry["quests"].as_u64().unwrap_or(0) {
        1 => "1 hypha".to_owned(),
        quests => format!("{quests} hyphae"),
    };
    let oldest = entry["oldest_seconds"]
        .as_f64()
        .map_or_else(String::new, |oldest| {
            format!(", the oldest mark written {} ago", span(oldest))
        });
    let unknown = entry["unsized"]
        .as_u64()
        .map_or_else(String::new, |unknown| format!(", {unknown} not yet sized"));
    let any = entry["any_folder"].as_bool() == Some(true);
    let any = if any {
        ", by a mark in any machine's folder"
    } else {
        ""
    };
    [
        "held".to_owned(),
        "carried".to_owned(),
        size(entry["bytes"].as_u64().unwrap_or(0)),
        format!("{quests}{unknown}{oldest}{any}"),
    ]
}

/// Where the seconds of the pass `entry` went beside its takes: how
/// long it rested, and how long it waited to settle and how many times,
/// once the two come to a second, since a row counts in seconds and a
/// pass in a hurry would say nothing twice. A journal from before
/// passes said so says nothing.
fn waited(entry: &Value) -> String {
    let (Some(rested), Some(settled)) = (entry["rested"].as_f64(), entry["settled"].as_f64())
    else {
        return String::new();
    };
    if rested + settled < 1.0 {
        return String::new();
    }
    // A routine pass settles once for many batches of takes, and one
    // ended before it measured settled never.
    let settling = match entry["batches"].as_u64().unwrap_or(0) {
        0 => String::new(),
        1 => format!(" and {} settling once", span(settled)),
        times => format!(" and {} settling {times} times", span(settled)),
    };
    // After the settling, which is short and was there first: a
    // terminal cuts a row at its end, and the pacer's words are long.
    let paced = match paced(entry, rested) {
        paced if paced.is_empty() => paced,
        paced => format!(", resting{paced}"),
    };
    format!(", {} resting{settling}{paced}", span(rested))
}

/// What the pacer of the pass `entry` did while it rested `rested`
/// seconds, in the words its line says it in. A journal from before
/// passes said so says nothing.
fn paced(entry: &Value, rested: f64) -> String {
    let counted = |key: &str| {
        entry[key]
            .as_u64()
            .and_then(|count| usize::try_from(count).ok())
    };
    let (Some(rests), Some(unlinks)) = (counted("rests"), counted("unlinks")) else {
        return String::new();
    };
    let paced = Paced {
        rested,
        strained: entry["strained"].as_f64().unwrap_or(0.0),
        rests,
        unlinks,
        synced: entry["sync_middle"]
            .as_f64()
            .zip(entry["sync_worst"].as_f64()),
    };
    paced.said(span)
}

/// What the pass `entry` left only for a session that lives, where
/// it left any: a pass with nothing to say of that, one that left
/// none, and a journal from before passes said so say nothing.
fn left(entry: &Value) -> String {
    let left = &entry["left_for_sessions"];
    let many = |key: &str| left[key].as_u64().unwrap_or(0);
    let counted = |count: u64, one: &str| match count {
        1 => format!("1 {one}"),
        count => format!("{count} {one}s"),
    };
    if many("builds").saturating_add(many("roots")) == 0 {
        return String::new();
    }
    format!(
        ", left {} of {} and {} only for sessions",
        counted(many("builds"), "build"),
        size(many("bytes")),
        counted(many("roots"), "store root"),
    )
}

/// How many of what its windows made due the pass `entry` never came
/// to, where its length cut it, so what waits reads off the rows. On 13
/// December a laptop's upkeep was offered 12,832 dead folders and judged
/// 434, and nothing said how many of the rest were due. What it was
/// offered is no measure of that: its windows leave much of it be. A
/// journal from before passes said what was due says nothing.
fn undone(entry: &Value) -> String {
    let counted = (entry["due"].as_u64(), entry["judged"].as_u64());
    match counted {
        (Some(due), Some(judged)) if entry["end"] == "unfinished" => {
            format!(" with {} of the {due} due left", due.saturating_sub(judged))
        }
        _ => String::new(),
    }
}

/// Which disk the pass `entry` ran on, said before how it ended: a
/// night's passes on two disks were told apart only by their bands.
/// Only what it took unmeasured is said ahead of it, which a narrow
/// terminal would cut after a disk's path. A journal from before
/// passes said so names none.
fn on_disk(entry: &Value) -> String {
    entry["disk"]
        .as_str()
        .map_or_else(String::new, |disk| format!("{disk}: "))
}

/// What the pass `entry` took and ended before measuring, said beside
/// what it freed, which is what it measured: before how it ended, since
/// a terminal cuts a row at its end, and a pass stopped as it settles
/// ends in more words than most rows have room for. In two words and
/// a stop, which fit the 24 cells a table leaves its last column
/// whatever the row's band: «650.3 MiB taken unmeasured;» was cut
/// again on a nearly full disk's row at eighty cells.
fn taken_unmeasured(entry: &Value) -> String {
    let taken = entry["unmeasured"].as_u64().filter(|taken| *taken > 0);
    taken.map_or_else(String::new, |taken| format!("{} unmeasured; ", size(taken)))
}

/// What a pass that ended for something else gave way to, said after
/// how it ended: a stopped pass otherwise reads as one the guard's own
/// stop cut. A journal from before passes said so says nothing, and
/// so does a status.
pub(super) fn gave_way(entry: &Value) -> String {
    entry["gave_way"]
        .as_str()
        .map_or_else(String::new, |to| format!(", giving way to {to}"))
}

/// What a journal line says after when, whose and in what band: what
/// was done, to what kind, how big, and what. A pass says its kind as
/// what set it going, how big as what it freed, and what as how it ended
/// and how long it took; its start says the same kind, and its disk as
/// what.
/// The row of a pain the account's guard said into the count of the
/// machine's own pains. It frees nothing, so its size is left empty;
/// its kind is the name the count keeps it by.
fn pain(entry: &Value) -> [String; 4] {
    [
        "said".to_owned(),
        entry["name"].as_str().unwrap_or("?").to_owned(),
        String::new(),
        entry["path"].as_str().unwrap_or("?").to_owned(),
    ]
}

pub(super) fn said(entry: &Value) -> [String; 4] {
    match entry["event"].as_str() {
        Some("action") => {
            let mut what = entry["path"].as_str().unwrap_or("?").to_owned();
            if let Some(reason) = entry["reason"].as_str() {
                // Writing to a String can't fail.
                _ = write!(what, " ({reason})");
            }
            [
                entry["outcome"].as_str().unwrap_or("?").to_owned(),
                entry["kind"].as_str().unwrap_or("?").to_owned(),
                size(entry["size"].as_u64().unwrap_or(0)),
                what,
            ]
        }
        Some("pass") => [
            "pass".to_owned(),
            // What set it going; a journal from before passes said so
            // leaves it empty.
            entry["why"].as_str().unwrap_or_default().to_owned(),
            size(entry["freed"].as_u64().unwrap_or(0)),
            format!(
                "{}{}{}{}{}{}{}{}",
                taken_unmeasured(entry),
                on_disk(entry),
                entry["end"].as_str().unwrap_or("?"),
                gave_way(entry),
                undone(entry),
                // A journal from before passes were timed says nothing.
                entry["seconds"]
                    .as_f64()
                    .map_or_else(String::new, |seconds| format!(" in {}", span(seconds))),
                waited(entry),
                left(entry),
            ),
        ],
        // A pass at work has freed nothing it can say yet.
        Some("start") => [
            "started".to_owned(),
            entry["why"].as_str().unwrap_or_default().to_owned(),
            String::new(),
            entry["path"].as_str().unwrap_or("?").to_owned(),
        ],
        // A walk frees nothing, so its size is what it read from disk, and
        // a walk that couldn't tell leaves it empty.
        Some("walk") => [
            "walked".to_owned(),
            entry["step"].as_str().unwrap_or("?").to_owned(),
            entry["read"].as_u64().map_or_else(String::new, size),
            entry["seconds"]
                .as_f64()
                .map_or_else(String::new, |seconds| walked_for(entry, seconds)),
        ],
        Some("sized") => sized(entry),
        Some("carried") => carried(entry),
        Some("pain") => pain(entry),
        // A survey frees nothing either, so its size is what it can tell
        // it read from disk, and its kind the source that read most.
        Some("survey") => {
            let sources = entry["reads"].as_object();
            let read = |(_, read): (&String, &Value)| read.as_u64().unwrap_or(0);
            let most = sources.and_then(|sources| sources.iter().max_by_key(|one| read(*one)));
            let walking = entry["walk_read"].as_u64().unwrap_or(0);
            let all = walking + sources.map_or(0, |sources| sources.iter().map(read).sum());
            [
                "surveyed".to_owned(),
                most.filter(|one| read(*one) > walking)
                    .map_or("walks", |(name, _)| name.as_str())
                    .to_owned(),
                if all > 0 { size(all) } else { String::new() },
                surveyed_how(entry),
            ]
        }
        // A rest frees nothing, so its size is left empty; its kind says
        // what it waits for.
        Some("rest") => [
            "rested".to_owned(),
            if entry["ripens"].as_bool().unwrap_or(false) {
                "ripening"
            } else {
                "nothing ripe"
            }
            .to_owned(),
            String::new(),
            format!(
                "{} for {}",
                entry["path"].as_str().unwrap_or("?"),
                span(entry["seconds"].as_f64().unwrap_or(0.0)),
            ),
        ],
        Some("replaced") => [
            "swept".to_owned(),
            "replaced".to_owned(),
            size(entry["bytes"].as_u64().unwrap_or(0)),
            match entry["count"].as_u64().unwrap_or(0) {
                1 => format!("1 build from {}", entry["target"].as_str().unwrap_or("?")),
                count => format!(
                    "{count} builds from {}",
                    entry["target"].as_str().unwrap_or("?")
                ),
            },
        ],
        other => [
            other.unwrap_or("?").to_owned(),
            String::new(),
            String::new(),
            entry.to_string(),
        ],
    }
}

/// How a survey went, as its row says: the roots it walked, the folders
/// it spared, those it couldn't read where there were any, the marks of
/// a carry over fourteen days old and the handovers it couldn't read,
/// each of which holds a quest's scratch, and, of a guard's first, what
/// it sized again that changed after the sizes it read were kept, which
/// the guard before may have sized and not kept.
fn surveyed_how(entry: &Value) -> String {
    let also = |key: &str, said: &str| {
        entry[key]
            .as_u64()
            .map_or_else(String::new, |count| format!(", {count} {said}"))
    };
    format!(
        "{} roots, {} folders spared{}{}{}{}",
        entry["walked"].as_u64().unwrap_or(0),
        entry["spared"].as_u64().unwrap_or(0),
        also("unread", "unread"),
        also("carried_old", "of a carry's marks over fourteen days old"),
        also("carried_untold", "unread of a carry's handovers"),
        also(
            "sized_unkept",
            "sized again that changed since the sizes were kept"
        ),
    )
}
