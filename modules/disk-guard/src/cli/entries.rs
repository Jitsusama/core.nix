//! What each line of a guard's journal says as a row of the journal's
//! text, after when, whose and in what band, which `reads` sets out.

use crate::units::shown as size;
use crate::words::span;
use serde_json::Value;
use std::fmt::Write as _;

/// How long the walk `entry` took, `seconds`, how many places it spared
/// where it says, and that a hold cut it short where one did.
fn walked_for(entry: &Value, seconds: f64) -> String {
    let spared = entry["spared"]
        .as_u64()
        .map_or_else(String::new, |spared| format!(", {spared} spared"));
    let cut = entry["cut_short"].as_bool() == Some(true);
    let cut = if cut { ", cut short by a hold" } else { "" };
    format!("in {}{spared}{cut}", span(seconds))
}

/// What a journal line says after when, whose and in what band: what
/// was done, to what kind, how big, and what. A pass says its kind as
/// what set it going, how big as what it freed, and what as how it ended
/// and how long it took; its start says the same kind, and its disk as
/// what.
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
                "{}{}",
                entry["end"].as_str().unwrap_or("?"),
                // A journal from before passes were timed says nothing.
                entry["seconds"]
                    .as_f64()
                    .map_or_else(String::new, |seconds| format!(" in {}", span(seconds))),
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
                format!(
                    "{} roots, {} folders spared{}",
                    entry["walked"].as_u64().unwrap_or(0),
                    entry["spared"].as_u64().unwrap_or(0),
                    entry["unread"]
                        .as_u64()
                        .map_or_else(String::new, |unread| format!(", {unread} unread")),
                ),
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
