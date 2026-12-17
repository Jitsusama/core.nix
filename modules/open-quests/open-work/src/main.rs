//! Says the record of open work this machine was last sent: how much work
//! no live cell holds, and where it sits.
//!
//! The record is made from the list open-quests writes, by this machine
//! where it runs a node and otherwise by another machine, which sends it
//! back; either way it is plain text. open-work-page lays that text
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
//! come since, as a record that stopped coming still reads as true. That
//! is told on stderr too, ahead of the answer, so it's read where the
//! answer goes through `grep` or `head`. As JSON it's the same lines with
//! the count the first of them holds, as numbers, and whether the record
//! stopped coming, for a program that only wants to know how much is open.
//!
//! The words are another machine's, so every character that steers a
//! terminal is left out as they're read (record.rs). It takes its help,
//! exits and failures from the terminal kit (docs/commands.md).

mod record;
mod setting;

use std::env;
use std::io;
use std::path::{Path, PathBuf};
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
            .exit(
                Exit::Config,
                "neither XDG_STATE_HOME nor HOME names a folder",
            )
            .exit(Exit::Failed, "the record kept couldn't be read")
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
            Help::new("list", "the same, then each hypha and what it leaves open")
                .example("open-work list", "the whole record, set to the terminal")
                .example("open-work list | grep -i demo", "its lines as written"),
        ))
        .example("open-work show", "how much is open, and where it sits")
        .example("open-work list", "each hypha and what it leaves open"),
    )
}

/// What says why no record is kept, or why the one kept is no whole one:
/// the last pass of the unit that keeps it, in its own words.
const ASK_THE_PASS: &str = "systemctl --user status open-work-page.service";

/// The state folder two settings name, XDG's and then the home's: the
/// first that is a whole path from the root. One that isn't names a
/// folder under wherever the command is typed, which XDG says to pass
/// over, and the record is never read from there.
fn state_of(states: Option<PathBuf>, home: Option<PathBuf>) -> Option<PathBuf> {
    states
        .filter(|states| states.is_absolute())
        .or_else(|| home.map(|home| home.join(".local/state")))
        .filter(|states| states.is_absolute())
}

/// The account's state folder.
fn state() -> Result<PathBuf, Failure> {
    let named = |name: &str| env::var_os(name).map(PathBuf::from);
    state_of(named("XDG_STATE_HOME"), named("HOME")).ok_or_else(|| {
        Failure::new(Exit::Config, "there's no state folder to read")
            .because("neither XDG_STATE_HOME nor HOME names a folder from the root")
    })
}

/// Why the record at `path` isn't said, and what to type to learn more.
fn unsaid(unread: Unread, path: &Path) -> Failure {
    match unread {
        Unread::Gone => Failure::new(
            Exit::NotFound,
            "no record of open work has come to this machine",
        )
        .because(format!("{} isn't there", path.display())),
        Unread::Unfit(why) => Failure::new(Exit::BadInput, "the record kept can't be read")
            .because(format!("{}: {why}", path.display())),
        Unread::Failed(error) => Failure::new(Exit::Failed, "the record kept couldn't be read")
            .because(format!("{}: {error}", path.display())),
    }
    .try_this(ASK_THE_PASS)
}

/// The record kept, by a clock that reads `now`, or why there's none to
/// say.
fn kept(now: u64) -> Result<Record, Failure> {
    let path = state()?.join(KEPT);
    Record::read(&path, now).map_err(|unread| unsaid(unread, &path))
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

/// The kit's mark for what's told of a record that stopped coming.
const STOPPED_MARK: &str = "caution";

/// What's told beside the answer of a record that stopped coming, and
/// nothing of one that hasn't.
fn stopped(record: &Record, now: u64) -> Option<String> {
    let ago = time::span(now.saturating_sub(record.came));
    record.stopped(now).then(|| {
        format!(
            "no whole record of open work has come in {ago}, so what this says may no longer be so"
        )
    })
}

/// The lines `show` says of a record, its opening, or `list`, all of it.
fn asked(record: &Record, whole: bool) -> &[String] {
    if whole {
        record.lines.as_slice()
    } else {
        record.opening()
    }
}

/// How the run ends once the answer was written, or couldn't be.
fn ended(written: io::Result<()>) -> Result<(), Failure> {
    written.or_else(|error| match error.kind() {
        // A reader that stopped early, as `head` does, ends the answer.
        io::ErrorKind::BrokenPipe => Ok(()),
        _ => {
            Err(Failure::new(Exit::Failed, "the record couldn't be said")
                .because(error.to_string()))
        }
    })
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
        let now = now();
        let record = kept(now)?;
        let lines = asked(&record, whole);
        ended(if context.format().is_json() {
            context.answer(&answered(schema, &record, lines, now))
        } else {
            if let Some(stopped) = stopped(&record, now) {
                // The answer's last line says so too, and a reader such as
                // `grep` or `head` drops that one. Where stderr is shut
                // the answer is still owed.
                let _ = context.tell(STOPPED_MARK, "warning", &stopped);
            }
            context.say(&said(&record, lines, now, context))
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
    fn a_record_that_stopped_coming_is_told_beside_the_answer() {
        assert_eq!(
            stopped(&record(1_000), 1_000 + 3 * 60 * 60).as_deref(),
            Some(
                "no whole record of open work has come in 3 h, so what this says may no longer \
                 be so"
            )
        );
        assert_eq!(stopped(&record(1_000), 1_840), None);
    }

    #[test]
    fn the_mark_a_stopped_record_is_told_under_is_one_the_kit_holds() {
        // The kit draws no mark, and says nothing, for a name it lacks.
        let pen = terminal_kit::Pen::plain();
        let mark = pen.mark(STOPPED_MARK);
        assert!(
            !mark.is_empty(),
            "the kit holds no mark named {STOPPED_MARK}"
        );
    }

    #[test]
    fn show_says_the_opening_and_list_the_whole() {
        let mut record = record(0);
        record.lines.extend(
            [
                "",
                "1. WHAT YOU TYPE IN: 57 items in 24 quests",
                "",
                "  A Quest",
            ]
            .map(str::to_owned),
        );
        assert_eq!(asked(&record, false), &record.lines[..3]);
        assert_eq!(asked(&record, true), record.lines.as_slice());
    }

    #[test]
    fn a_reader_that_stops_early_ends_the_answer() {
        assert_eq!(ended(Err(io::ErrorKind::BrokenPipe.into())), Ok(()));
        assert_eq!(ended(Ok(())), Ok(()));
        let full = ended(Err(io::ErrorKind::StorageFull.into())).expect_err("a full disk fails");
        assert_eq!(full.exit, Exit::Failed);
    }

    #[test]
    fn every_record_unsaid_names_the_pass_that_says_why() {
        let path = Path::new("/state/open-work-page/open-work.txt");
        for (unread, exit, says) in [
            (Unread::Gone, Exit::NotFound, "isn't there"),
            (
                Unread::Unfit("it is no plain file"),
                Exit::BadInput,
                "it is no plain file",
            ),
            (
                Unread::Failed(io::Error::new(
                    io::ErrorKind::PermissionDenied,
                    "what the system said",
                )),
                Exit::Failed,
                "what the system said",
            ),
        ] {
            let failure = unsaid(unread, path);
            assert_eq!(failure.exit, exit);
            assert_eq!(failure.then.as_deref(), Some(ASK_THE_PASS), "{exit:?}");
            let why = failure.why.unwrap_or_default();
            assert!(why.starts_with("/state/open-work-page/"), "{why}");
            assert!(why.ends_with(says), "{why}");
        }
    }

    #[test]
    fn the_state_folder_is_the_first_named_from_the_root() {
        let path = |written: &str| Some(PathBuf::from(written));
        assert_eq!(state_of(path("/s"), path("/h")), path("/s"));
        assert_eq!(state_of(None, path("/h")), path("/h/.local/state"));
        // XDG says to pass over one that isn't a whole path.
        assert_eq!(state_of(path("s"), path("/h")), path("/h/.local/state"));
        assert_eq!(state_of(path(""), path("/h")), path("/h/.local/state"));
        // No folder under wherever the command is typed is read.
        assert_eq!(state_of(path("s"), path("")), None);
        assert_eq!(state_of(None, path("h")), None);
        assert_eq!(state_of(None, None), None);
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
    fn a_second_line_that_counts_a_part_leaves_the_count_as_the_first_says_it() {
        let mut record = record(1_796_000_000);
        let part = "DRIVING OR ACTIVE AMONG THEM: 19 items in 1 quest";
        record.lines.insert(1, part.to_owned());
        let answer = answered("open-work.show/1", &record, &record.lines, 1_796_000_060);
        assert_eq!(answer["items"], 57);
        assert_eq!(answer["quests"], 24);
        assert_eq!(answer["lines"][1], part);
        assert_eq!(asked(&record, false), record.lines.as_slice());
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
