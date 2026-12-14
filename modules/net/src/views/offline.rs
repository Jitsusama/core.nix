//! The game consoles off the network: a line on `net`'s page saying
//! which, a table of them below `net devices`' own, and the refusal of
//! one asked for by name, each with when it was last on, so a console put
//! away reads as away rather than gone.

use terminal_kit::layout::{self, Align, Room};
use terminal_kit::{Exit, Failure, Pen, flags};

use super::{ago, role_words};
use crate::model::{Network, Offline, SourceState};

/// The table's columns, and the order they give way in, by place: the
/// model first, then what it is. Its name and when it was last on stay.
const COLUMNS: [(&str, Align); 4] = [
    ("offline", Align::Left),
    ("last on", Align::Right),
    ("roles", Align::Left),
    ("model", Align::Left),
];
const GIVE_WAY: [usize; 2] = [3, 2];

/// How old, in seconds, the record may be before a refusal says when it
/// was read: past a few of the daemon's rounds a minute apart, it's news
/// of then, not of now.
const STALE: u64 = 5 * 60;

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

/// The refusal of the first device off the network that `answers`, as
/// the record lists them, the last on first: off, it has nothing to show past
/// its line under `net devices`, so it's said off, and since when as of
/// `now`, as its line and its row say it. Where the source that listed it
/// isn't answering, net keeps copying its last list each minute, so the
/// refusal says when that source last answered; and from a record older
/// than `STALE`, when that record was read, as both may hold: either way
/// it isn't taken as news of now.
pub fn refusal(network: &Network, now: u64, answers: impl Fn(&Offline) -> bool) -> Option<Failure> {
    let off = network.offline.iter().find(|off| answers(off))?;
    let failure = Failure::new(
        Exit::Unavailable,
        format!("{} is off the network", off.name),
    );
    let why = match last_on(off, now) {
        Some(when) => format!("{} last saw it on the network {when}", off.source),
        None => format!("{} hasn't said when it was last on", off.source),
    };
    let quiet = network
        .sources
        .iter()
        .find(|source| source.name == off.source && source.state != SourceState::Answering);
    let read = now.saturating_sub(network.collected_at);
    let why = match quiet.map(|source| source.read_at) {
        Some(Some(at)) => format!("{why}, as {} last answered {}", off.source, ago(now, at)),
        Some(None) => format!("{why}, though {} isn't answering", off.source),
        None => why,
    };
    let why = if read > STALE {
        format!(
            "{why}, by net's record read {}",
            ago(now, network.collected_at)
        )
    } else {
        why
    };
    Some(failure.because(why).try_this("net devices"))
}

#[cfg(test)]
#[path = "offline_tests.rs"]
mod tests;
