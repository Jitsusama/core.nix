//! Says the record of open work this machine was last sent: how much work
//! no live cell holds, and where it sits.
//!
//! The record is kept on another machine, from the list open-quests
//! writes it, and comes back as plain text. open-work-page lays that text
//! as a page and keeps the last whole record, with the time it came, in
//! its own state (../open-work-page.py). This reads that kept record, so
//! a terminal shows what the page shows, and it asks no machine anything.
//!
//!     open-work show    how much is open with no live owner, and where
//!     open-work list    the same, then each quest and what it leaves open
//!
//! In a terminal the record is set again to its width (setting.rs); into
//! a pipe its lines are as written. Either way it ends by saying how long
//! ago the record came, and once that is over two hours, that none has
//! come since, as a record that stopped coming still reads as true. As
//! JSON it's the same lines with the count the first of them holds, as
//! numbers, for a program that only wants to know how much is open.
//!
//! The words are another machine's, so every character that steers a
//! terminal is left out as they're read (record.rs). It takes its help,
//! exits and failures from the terminal kit (docs/commands.md).

mod record;
mod setting;

use std::env;
use std::path::PathBuf;
use std::process::ExitCode;
use std::time::{SystemTime, UNIX_EPOCH};

use serde_json::{Value, json};
use terminal_kit::{Context, Exit, Failure, Help, layout, time};

use record::{Record, Unread, counted};

/// Where open-work-page keeps the last whole record, under the account's
/// state folder.
const KEPT: &str = "open-work-page/open-work.txt";

fn help() -> Help {
    let unread = |help: Help| {
        help.exit(Exit::NotFound, "no record has come to this machine")
            .exit(Exit::BadInput, "the record kept isn't a whole one")
            .exit(Exit::Config, "neither XDG_STATE_HOME nor HOME is set")
    };
    unread(
        Help::new(
            "open-work",
            "the work no live cell holds, as this machine was last told",
        )
        .group()
        .subcommand(unread(
            Help::new("show", "how much is open with no live owner, and where")
                .example("open-work show", "the count, then where the work sits")
                .example("open-work show --json", "the same, the count as numbers"),
        ))
        .subcommand(unread(
            Help::new("list", "the same, then each quest and what it leaves open")
                .example("open-work list", "the whole record, set to the terminal")
                .example("open-work list | grep -i demo", "its lines as written"),
        ))
        .example("open-work show", "how much is open, and where it sits")
        .example("open-work list", "each quest and what it leaves open"),
    )
}

/// The account's state folder, by XDG and then by its home.
fn state() -> Result<PathBuf, Failure> {
    let home = || env::var_os("HOME").map(|home| PathBuf::from(home).join(".local/state"));
    env::var_os("XDG_STATE_HOME")
        .filter(|states| !states.is_empty())
        .map(PathBuf::from)
        .or_else(home)
        .ok_or_else(|| {
            Failure::new(Exit::Config, "there's no state folder to read")
                .because("neither XDG_STATE_HOME nor HOME is set")
        })
}

/// The record kept, or why there's none to say.
fn kept() -> Result<Record, Failure> {
    let path = state()?.join(KEPT);
    Record::read(&path).map_err(|unread| match unread {
        Unread::Gone => Failure::new(
            Exit::NotFound,
            "no record of open work has come to this machine",
        )
        .because(format!("{} isn't there", path.display()))
        .try_this("systemctl --user status open-work-page.timer"),
        Unread::Unfit(why) => Failure::new(Exit::BadInput, "the record kept can't be read")
            .because(format!("{}: {why}", path.display())),
        Unread::Failed(error) => Failure::new(Exit::Failed, "the record kept couldn't be read")
            .because(format!("{}: {error}", path.display())),
    })
}

/// How long ago the record came, and whether one has come since.
fn came(record: &Record, now: u64) -> String {
    let ago = time::span(now.saturating_sub(record.came));
    if record.stopped(now) {
        format!(
            "This record came {ago} ago. No whole record has come since, so what it says may \
             no longer be so."
        )
    } else {
        format!("This record came {ago} ago.")
    }
}

/// Lines of the record for a person: set to the room, then when it came.
fn said(record: &Record, lines: &[String], now: u64, context: &Context) -> String {
    let mut set = setting::set(lines, context.room);
    set.push(String::new());
    set.extend(layout::paragraph(
        &came(record, now),
        0,
        context.room.for_prose(),
    ));
    set.push(String::new());
    set.join("\n")
}

/// The same for a program: the lines as written, when the record came,
/// whether it has stopped coming, and the count its first line holds,
/// null where that line reads as no count.
fn answered(schema: &str, record: &Record, lines: &[String], now: u64) -> Value {
    let count = record.lines.first().and_then(|first| counted(first));
    json!({
        "schema": schema,
        "came": i64::try_from(record.came).ok().map(time::rfc3339),
        "stopped": record.stopped(now),
        "items": count.map(|(items, _)| items),
        "quests": count.map(|(_, quests)| quests),
        "lines": lines,
    })
}

fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |since| since.as_secs())
}

fn main() -> ExitCode {
    terminal_kit::main(&help(), env!("CARGO_PKG_VERSION"), |context| {
        let args: Vec<&str> = context.args.iter().map(String::as_str).collect();
        // The kit refuses a word that is neither, and a word after either.
        let (schema, whole) = match args.as_slice() {
            ["show"] => ("open-work.show/1", false),
            ["list"] => ("open-work.list/1", true),
            _ => {
                return Err(
                    Failure::new(Exit::Usage, "it takes show or list").try_this("open-work --help")
                );
            }
        };
        let record = kept()?;
        let lines = if whole {
            record.lines.as_slice()
        } else {
            record.opening()
        };
        let now = now();
        if context.format().is_json() {
            context.answer(&answered(schema, &record, lines, now))
        } else {
            context.say(&said(&record, lines, now, context))
        }
        .map_err(|error| {
            Failure::new(Exit::Failed, "the record couldn't be said").because(error.to_string())
        })
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn record(came: u64) -> Record {
        Record {
            lines: vec![
                "OPEN WORK WITH NO LIVE OWNER: 57 items in 24 quests".to_owned(),
                String::new(),
                "Read today.".to_owned(),
            ],
            came,
        }
    }

    #[test]
    fn a_fresh_record_says_how_long_ago_it_came() {
        assert_eq!(came(&record(1_000), 1_840), "This record came 14 m ago.");
    }

    #[test]
    fn a_record_that_stopped_coming_says_none_has_come_since() {
        let said = came(&record(1_000), 1_000 + 3 * 60 * 60);
        assert!(
            said.starts_with("This record came 3 h ago. No whole record"),
            "{said}"
        );
    }

    #[test]
    fn a_program_is_told_the_count_as_numbers() {
        let record = record(1_796_000_000);
        let answer = answered("open-work.show/1", &record, &record.lines, 1_796_000_060);
        assert_eq!(answer["schema"], "open-work.show/1");
        assert_eq!(answer["items"], 57);
        assert_eq!(answer["quests"], 24);
        assert_eq!(answer["stopped"], false);
        assert_eq!(answer["came"], time::rfc3339(1_796_000_000));
        assert_eq!(answer["lines"][2], "Read today.");
    }

    #[test]
    fn a_first_line_that_is_no_count_is_told_as_null() {
        let mut record = record(0);
        record.lines[0] = "NOTHING IS OPEN".to_owned();
        let answer = answered("open-work.list/1", &record, &record.lines, 0);
        assert_eq!(answer["items"], Value::Null);
        assert_eq!(answer["quests"], Value::Null);
    }
}
