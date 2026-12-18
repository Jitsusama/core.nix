//! `home devices NAME read history`: a lock's own log, newest first, read
//! over the air (src/locks/history.rs), so who opened the door and how is
//! known even of a time nothing of net's was listening.

use serde_json::json;
use terminal_kit::layout::{self, Align, Room};
use terminal_kit::{Context, Exit, Failure, Pen};

use crate::locks::history::{ASKED, Entry};
use crate::locks::{self, Failed, heard};
use crate::model::Lock;

/// The log's columns, and which give way first in a narrow terminal.
const COLUMNS: [(&str, Align); 4] = [
    ("when", Align::Left),
    ("what", Align::Left),
    ("how", Align::Left),
    ("who", Align::Left),
];
const GIVE_WAY: [usize; 2] = [3, 2];

/// Reads the lock's log and says it.
pub fn read(context: &Context, lock: &Lock) -> Result<(), Failure> {
    let (address, code) = super::locks::opened(lock)?;
    let waiting = context
        .wait(&format!("reading {}'s history", lock.name))
        .ok();
    let entries = match locks::history(&address, &code, ASKED) {
        Ok(entries) => entries,
        Err(failed) => {
            if let Some(waiting) = waiting {
                let _ = waiting.failed(&format!("{} didn't answer", lock.name));
            }
            let exit = match failed {
                Failed::CodeRefused => Exit::Refused,
                _ => Exit::Unavailable,
            };
            return Err(
                Failure::new(exit, format!("{}'s history wasn't read", lock.name))
                    .because(heard::why(&failed)),
            );
        }
    };
    if let Some(waiting) = waiting {
        let _ = waiting.done(&format!("{} answered", lock.name));
    }
    let written = if context.format().is_json() {
        context.answer(&json!({
            "schema": "net.lock-history/1",
            "device": lock.id,
            "name": lock.name,
            "entries": entries,
        }))
    } else {
        context.say(&said(&lock.name, &entries, &context.out, context.room))
    };
    written.map_err(|error| {
        Failure::new(Exit::Failed, "net couldn't write its answer").because(error.to_string())
    })
}

/// The log as a table, newest first, its times as the lock's clock says
/// them.
pub(super) fn said(name: &str, entries: &[Entry], pen: &Pen, room: Room) -> String {
    if entries.is_empty() {
        return layout::joined(vec![vec![
            pen.voice(&format!("{name}'s history is empty.")),
        ]]);
    }
    let rows: Vec<Vec<String>> = entries
        .iter()
        .map(|entry| {
            vec![
                entry.at.as_deref().unwrap_or("no time").replace('T', " "),
                entry.what.clone(),
                entry.how.unwrap_or_default().to_owned(),
                entry.who.clone().unwrap_or_default(),
            ]
        })
        .collect();
    layout::joined(vec![
        vec![pen.voice(&format!("{name}'s history, by its own clock, newest first"))],
        layout::table_in(&COLUMNS, &rows, pen, room, &GIVE_WAY),
    ])
}

#[cfg(test)]
#[path = "locks_history_tests.rs"]
mod tests;
