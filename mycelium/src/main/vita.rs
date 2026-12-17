//! What `mycelium vita` takes and prints, the swarm's health as one
//! count, and what `mycelium unanswered` prints, the whole of the
//! count's row of questions.

use std::io::{self, Write as _};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use mycelium::lines::tell;
use mycelium::place;
use serde_json::Value;

use super::{Output, SWARM_WITHIN, kept_lines, look, print_line, print_records};

/// What is asked of the swarm's health, by the words after `vita`.
#[derive(clap::Args)]
pub(super) struct VitaAsked {
    /// Counts each minute until stopped, keeping each count a line of
    /// its day and the latest whole for a node to serve.
    #[arg(long, conflicts_with_all = ["kept", "day"])]
    follow: bool,
    /// Says the count the node serves, as a follower last kept it,
    /// rather than counting now.
    #[arg(long, conflicts_with = "day")]
    kept: bool,
    /// Says how a day's counts went, from the lines a follower kept:
    /// a day as 2026-12-16, by the clock every machine shares.
    #[arg(long, value_name = "DAY")]
    day: Option<jiff::civil::Date>,
    /// Reads how the realm's sessions ended from this folder of their
    /// necromass, rather than the humus beside this machine's state.
    #[arg(long, value_name = "FOLDER", conflicts_with_all = ["kept", "day"])]
    humus: Option<PathBuf>,
    #[command(flatten)]
    output: Output,
}

/// How often `vita --follow` counts the realm: as often as a person
/// would look again.
const VITA_EVERY: Duration = Duration::from_secs(60);

/// Prints the count of `realm` as the node at `socket` holds it now, as
/// [`mycelium::vita`] reads it: drawn for a person, to the terminal's
/// width or whole into a pipe, or, asked for JSON, the count as one line.
/// Asked for the count kept, it prints the one the node serves; asked
/// for a day, how that day's counts went; and following, it counts each
/// minute and keeps each.
pub(super) fn vita(socket: &Path, realm: &str, asked: &VitaAsked) -> io::Result<()> {
    let print = |count: &Value| {
        if asked.output.json() {
            return print_line(count);
        }
        let drawn = mycelium::vita::drawn(count, &look());
        io::stdout().lock().write_all(drawn.as_bytes())
    };
    if let Some(day) = asked.day {
        return day_said(realm, day, asked.output.json());
    }
    if asked.kept {
        return print(&kept(socket)?);
    }
    let humus = asked.humus.clone().unwrap_or_else(place::humus);
    if !asked.follow {
        let mut count = mycelium::vita::read(socket, realm, SWARM_WITHIN)?;
        mycelium::vita::ends_said(&mut count, &humus);
        return print(&count);
    }
    let folder = place::state().join(mycelium::vita::KIND);
    std::fs::create_dir_all(&folder)?;
    let mut forgot = None;
    loop {
        let began = Instant::now();
        // A node restarting or slow to answer gives this minute no
        // count, and that is kept as the minute's, so the latest never
        // says an older minute as now; the next is counted as any is.
        let mut count = mycelium::vita::read(socket, realm, SWARM_WITHIN).unwrap_or_else(|error| {
            tell(&format!("mycelium vita: couldn't read the node: {error}"));
            mycelium::vita::unanswered(realm, jiff::Timestamp::now(), &error.to_string())
        });
        let took = began.elapsed();
        // A minute the node gave no count holds no numbers, and the
        // humus's are no exception: it reads as one thing not known.
        if count["unread"].is_null() {
            mycelium::vita::ends_said(&mut count, &humus);
        }
        // Asked before this count is kept, so what the node says is the
        // count a surface was showing as it began.
        let served = mycelium::vita::served(socket, SWARM_WITHIN);
        if let Some(error) = mycelium::vita::follow(&folder, &mut count, took, &served)? {
            tell(&format!(
                "mycelium vita: couldn't keep the latest count: {error}"
            ));
        }
        // After the count is kept, so a folder that can't be tidied
        // loses no minute's line.
        if let Err(error) = mycelium::vita::forget(&folder, &count, &mut forgot) {
            tell(&format!(
                "mycelium vita: couldn't take away the days kept past {}: {error}",
                mycelium::vita::DAYS_KEPT
            ));
        }
        print(&count)?;
        std::thread::sleep(mycelium::balance::rest(VITA_EVERY, began.elapsed()));
    }
}

/// The count the node at `socket` serves, as a follower last kept it
/// and a surface reads it, less what the node adds to any record.
fn kept(socket: &Path) -> io::Result<Value> {
    let records = mycelium::swarm::records(socket, mycelium::vita::KIND, SWARM_WITHIN)?;
    let Some(Value::Object(mut count)) = records.into_iter().next() else {
        return Err(io::Error::other(
            "the node holds no count kept: `mycelium vita --follow` keeps one each minute",
        ));
    };
    count.retain(|field, _| !matches!(field.as_str(), "key" | "kind" | "heard"));
    Ok(count.into())
}

/// Prints how the counts of `day` went for `realm`, from the lines a
/// follower kept in this machine's state, as a JSON line or for a
/// person.
fn day_said(realm: &str, day: jiff::civil::Date, json: bool) -> io::Result<()> {
    let folder = place::state().join(mycelium::vita::KIND);
    let lines: Vec<Value> = kept_lines(&folder, day)?;
    let counted = mycelium::vita::day(realm, day, jiff::Timestamp::now(), &lines);
    if json {
        return print_line(&counted);
    }
    let drawn = mycelium::vita::drawn_day(&counted, &look());
    io::stdout().lock().write_all(drawn.as_bytes())
}

/// Draws what waits on the mesh for a person, to the terminal's width,
/// or whole into a pipe; or, asked for JSON, prints each record as the
/// node holds it.
pub(super) fn unanswered(socket: &Path, output: &Output) -> io::Result<()> {
    if output.json() {
        return print_records(socket, mycelium::unanswered::KIND);
    }
    let records = mycelium::swarm::records(socket, mycelium::unanswered::KIND, SWARM_WITHIN)?;
    let drawn = mycelium::unanswered::drawn(&records, &look());
    io::stdout().lock().write_all(drawn.as_bytes())
}
