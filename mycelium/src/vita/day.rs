//! A day of the counts a follower kept, counted: how many of its
//! minutes were read, how the swarm stood in them and in how many the
//! node gave no count, how long a count
//! took and the node took to serve one, whether the node served the
//! count last kept, and which of the count's numbers no record said all
//! day. It is the count of the count, read from the lines alone, so no
//! cell keeps it.

use jiff::civil::Date;
use jiff::{Timestamp, tz::TimeZone};
use serde_json::{Value, json};

use super::drawn::figure;
use super::followed::day_of;
use crate::swarm::{BOLD, Look, padded, unmarked};

/// The schema a day's count is said in.
pub const DAY_SCHEMA: &str = "mycelium.vita.day/1";

/// How long a person waits on a glance before it is no glance, in
/// milliseconds: what a count and a node's answer are held against.
pub const BOUND_MS: u64 = 2_000;

/// The count's groups of numbers, each by its name in the count and
/// the name of its row.
const NUMBERS: [(&str, &str); 10] = [
    ("cells", "cells"),
    ("ended", "ended"),
    ("necromass", "necromass"),
    ("questions", "questions"),
    ("needs", "needs"),
    ("overloaded", "overload"),
    ("talk", "talk"),
    ("receptors", "receptors"),
    ("for_you", "for you"),
    ("landed", "landed"),
];

/// How wide the rows' names are drawn, the longest of them and a gap.
const NAMED: usize = 11;

/// The day `day` of `realm` counted at `now` from `lines`, each a count
/// a follower kept; a line of another realm or day counts for nothing.
#[must_use]
pub fn day(realm: &str, day: Date, now: Timestamp, lines: &[Value]) -> Value {
    let mut read: Vec<&Value> = lines
        .iter()
        .filter(|line| line["realm"] == realm && day_of(line) == Some(day))
        .collect();
    read.sort_by_key(|line| line["at"].as_str());
    let answered = |line: &&&Value| line["unread"].is_null();
    let stood = |well: Option<bool>| {
        let so = read.iter().filter(answered);
        so.filter(|line| line["well"].as_bool() == well).count()
    };
    let took: Vec<u64> = (read.iter())
        .filter_map(|line| line["followed"]["took_ms"].as_u64())
        .collect();
    let unread: Vec<&str> = NUMBERS
        .iter()
        .filter(|(group, _)| read.iter().any(|line| !line[group]["unread"].is_null()))
        .map(|(group, _)| *group)
        .collect();
    json!({
        "schema": DAY_SCHEMA,
        "realm": realm,
        "day": day.to_string(),
        "minutes": minutes(day, now),
        "readings": read.len(),
        "well": stood(Some(true)),
        "not_well": stood(Some(false)),
        "cant_say": stood(None),
        "no_answer": read.len() - read.iter().filter(answered).count(),
        "counted": spans(&took),
        "served": served(&read),
        "numbers": {
            "of": NUMBERS.len(),
            "read": NUMBERS.len() - unread.len(),
            "unread": unread,
        },
    })
}

/// How many minutes of `day` had passed by `now`, by the clock every
/// machine shares: all of a day gone by, none of one to come.
fn minutes(day: Date, now: Timestamp) -> i64 {
    let Ok(began) = day.to_zoned(TimeZone::UTC) else {
        return 0;
    };
    now.duration_since(began.timestamp())
        .as_mins()
        .clamp(0, 1440)
}

/// The slowest of `spans`, each in milliseconds, and how many were past
/// the bound; no slowest where there are none.
fn spans(spans: &[u64]) -> Value {
    json!({
        "slowest_ms": spans.iter().max(),
        "past_bound": spans.iter().filter(|span| **span > BOUND_MS).count(),
        "bound_ms": BOUND_MS,
    })
}

/// What the node served across `read`, a day's lines in the order
/// read: how long it took, how many times it said no count (`unread`),
/// and how many times it said one that wasn't the count kept the
/// reading before (`stale`), which a surface would have shown as now.
fn served(read: &[&Value]) -> Value {
    let said = |line: &Value| line["followed"]["served"].clone();
    let took: Vec<u64> = (read.iter())
        .filter_map(|line| said(line)["ms"].as_u64())
        .collect();
    let unread = read.iter().filter(|line| !said(line)["unread"].is_null());
    let stale = read.windows(2).filter(|pair| {
        let served = said(pair[1])["at"].clone();
        !served.is_null() && served != pair[0]["at"]
    });
    let mut served = spans(&took);
    served["unread"] = unread.count().into();
    served["stale"] = stale.count().into();
    served
}

/// `day`, as [`day`] makes it, drawn for a person as `look` says.
#[must_use]
pub fn drawn_day(day: &Value, look: &Look) -> String {
    let n = |value: &Value| figure(value.as_u64().unwrap_or_default());
    let realm = unmarked(day["realm"].as_str().unwrap_or_default());
    let date = (day["day"].as_str())
        .and_then(|day| day.parse::<Date>().ok())
        .map_or_else(String::new, |day| day.strftime("%-d %b").to_string());
    let mut lines = vec![format!(
        "{} · {date} · {} of {} minutes read",
        look.paint(BOLD, &realm),
        n(&day["readings"]),
        n(&day["minutes"]),
    )];
    if day["readings"].as_u64().unwrap_or_default() > 0 {
        let numbers = &day["numbers"];
        let mut read = format!("{} of {} read", n(&numbers["read"]), n(&numbers["of"]));
        let unread: Vec<&str> = (numbers["unread"].as_array().into_iter().flatten())
            .filter_map(|group| NUMBERS.iter().find(|(name, _)| group == name))
            .map(|(_, row)| *row)
            .collect();
        if !unread.is_empty() {
            read = format!("{read} · not read: {}", unread.join(", "));
        }
        let mut stood = format!(
            "{} · not well {} · can't say {}",
            n(&day["well"]),
            n(&day["not_well"]),
            n(&day["cant_say"]),
        );
        if day["no_answer"].as_u64().unwrap_or_default() > 0 {
            stood = format!("{stood} · no answer {}", n(&day["no_answer"]));
        }
        let mut served = slowest(&day["served"]);
        for (count, what) in [
            ("stale", "not the count last kept"),
            ("unread", "not served"),
        ] {
            if day["served"][count].as_u64().unwrap_or_default() > 0 {
                served = format!("{served} · {} {what}", n(&day["served"][count]));
            }
        }
        lines.push(String::new());
        for (name, said) in [
            ("well", stood),
            ("counted", slowest(&day["counted"])),
            ("served", served),
            ("numbers", read),
        ] {
            lines.push(format!("{}{said}", padded(name, NAMED)));
        }
    }
    lines.push(String::new());
    lines.join("\n")
}

/// The slowest of some spans and how many were past the bound, as a
/// person reads them, or that none was timed.
fn slowest(spans: &Value) -> String {
    let Some(slowest) = spans["slowest_ms"].as_u64() else {
        return "none timed".to_owned();
    };
    format!(
        "slowest {} · {} past {}",
        lasted(slowest),
        figure(spans["past_bound"].as_u64().unwrap_or_default()),
        lasted(spans["bound_ms"].as_u64().unwrap_or_default()),
    )
}

/// How long `ms` milliseconds is, in its largest two units.
fn lasted(ms: u64) -> String {
    match (ms / 60_000, ms / 1_000 % 60, ms % 1_000) {
        (0, 0, ms) => format!("{ms} ms"),
        (0, seconds, 0) => format!("{seconds} s"),
        (0, seconds, ms) => format!("{seconds} s {ms} ms"),
        (minutes, 0, _) => format!("{minutes} m"),
        (minutes, seconds, _) => format!("{minutes} m {seconds} s"),
    }
}
