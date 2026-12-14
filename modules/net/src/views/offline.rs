//! The game consoles off the network: a line on `net`'s page saying
//! which, a table of them below `net devices`' own, and the refusal of
//! one asked for by name, each with when it was last on, so a console put
//! away reads as away rather than gone.

use terminal_kit::layout::{self, Align, Room};
use terminal_kit::{Exit, Failure, Pen, flags};

use super::{ago, role_words};
use crate::model::{Network, Offline};

/// The table's columns, and the order they give way in, by place: the
/// model first, then what it is. Its name and when it was last on stay.
const COLUMNS: [(&str, Align); 4] = [
    ("offline", Align::Left),
    ("last on", Align::Right),
    ("roles", Align::Left),
    ("model", Align::Left),
];
const GIVE_WAY: [usize; 2] = [3, 2];

/// When `off` was last on, as of `now`, or nothing where its source
/// didn't say.
fn last_on(off: &Offline, now: u64) -> Option<String> {
    off.since.map(|at| ago(now, at))
}

/// `net`'s line naming each device off the network, with when it was
/// last on; none while every one is on.
pub fn line(network: &Network, now: u64, pen: &Pen, room: Room) -> Option<Vec<String>> {
    let each: Vec<String> = network
        .offline
        .iter()
        .map(|off| match last_on(off, now) {
            Some(when) => format!("{}, last on {when}", off.name),
            None => off.name.clone(),
        })
        .collect();
    let each: Vec<&str> = each.iter().map(String::as_str).collect();
    (!each.is_empty()).then(|| {
        let said = format!("Off the network: {}.", flags::and(&each));
        vec![pen.role("text", &layout::hung(&said, 0, room))]
    })
}

/// The devices off the network as a table below `net devices`' own;
/// none while every one is on.
pub fn table(network: &Network, now: u64, pen: &Pen, room: Room) -> Option<Vec<String>> {
    let rows: Vec<Vec<String>> = network
        .offline
        .iter()
        .map(|off| {
            let roles: Vec<&str> = off.roles.iter().map(|role| role_words(*role)).collect();
            vec![
                off.name.clone(),
                last_on(off, now).unwrap_or_default(),
                roles.join(", "),
                off.model.clone().unwrap_or_default(),
            ]
        })
        .collect();
    (!rows.is_empty()).then(|| layout::table_in(&COLUMNS, &rows, pen, room, &GIVE_WAY))
}

/// The refusal of `word` where it names a device off the network, by its
/// id, a hardware address or its name in any case: off, it has nothing to
/// show past its line under `net devices`, so it's said off, and since
/// when as of `now`, as its line and its row say it. Two off by one name
/// are refused as the last on, which eero lists first.
pub fn refusal(network: &Network, word: &str, now: u64) -> Option<Failure> {
    let off = network.offline.iter().find(|off| {
        off.id == word
            || off.macs.iter().any(|mac| mac.eq_ignore_ascii_case(word))
            || off.name.eq_ignore_ascii_case(word)
    })?;
    let failure = Failure::new(
        Exit::Unavailable,
        format!("{} is off the network", off.name),
    );
    Some(
        match last_on(off, now) {
            Some(when) => {
                failure.because(format!("{} last saw it on the network {when}", off.source))
            }
            None => failure.because(format!("{} hasn't said when it was last on", off.source)),
        }
        .try_this("net devices"),
    )
}

#[cfg(test)]
#[path = "offline_tests.rs"]
mod tests;
