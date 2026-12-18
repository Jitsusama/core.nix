//! What `mycelium timings` takes and prints: how long the acts this
//! machine kept took, each act and each of its steps, or, asked for
//! the moves, one line of them and a line a move.

use std::collections::BTreeSet;
use std::io::{self, Write as _};
use std::path::Path;

use mycelium::moves::{self, Held};
use mycelium::place;
use mycelium::timings::{Carry, Record};

use super::{Here, kept_lines, print_line, timings_folder};

/// What is asked of this machine's timings.
#[derive(clap::Args)]
pub(super) struct TimingsAsked {
    /// How many hours back to read.
    #[arg(long, default_value_t = 24)]
    hours: u16,
    /// Says the moves of those hours instead, each session carried
    /// from one machine to another: one line of how many there were,
    /// how many of them software began, how long they took at the
    /// middle and the slowest with its slowest step, and how many
    /// landed whole, then a line a move. Nothing where there were
    /// none.
    #[arg(long)]
    moves: bool,
    #[command(flatten)]
    here: Here,
}

/// Prints how long the acts kept in this machine's timings over the last
/// `hours` took, each act and each of its steps, or the moves of those
/// hours where they are asked for, as `realm`'s node holds them.
pub(super) fn timings(realm: &str, asked: &TimingsAsked) -> io::Result<()> {
    let now = jiff::Zoned::now();
    let since = now
        .timestamp()
        .checked_sub(jiff::SignedDuration::from_hours(i64::from(asked.hours)))
        .map_err(io::Error::other)?;
    let since_day = since.to_zoned(now.time_zone().clone()).date();
    let folder = timings_folder(&asked.here);
    if asked.moves {
        let own: Vec<Carry> = kept_lines(&folder, since_day)?;
        return moved(realm, asked, &own, (since, now.timestamp()));
    }
    let records: Vec<Record> = kept_lines(&folder, since_day)?
        .into_iter()
        .filter(|record: &Record| {
            record
                .at
                .parse()
                .is_ok_and(|at: jiff::Timestamp| at >= since)
        })
        .collect();
    print_line(&serde_json::json!({
        "hours": asked.hours,
        "acts": mycelium::timings::summary(&records),
    }))
}

/// Prints the moves that ended over `hour` that this machine holds a
/// line of, `own` being the carries its timings keep: the one line of
/// them, then a line a move, and nothing where there were none. They
/// are read from this machine's folders alone, so nothing is asked of
/// a node; the machines it made are those `realm`'s node did.
fn moved(
    realm: &str,
    asked: &TimingsAsked,
    own: &[Carry],
    hour: (jiff::Timestamp, jiff::Timestamp),
) -> io::Result<()> {
    let state = asked.here.state.clone().unwrap_or_else(place::state);
    let machine = place::machine(asked.here.machine.as_deref(), &state)?;
    let scratch = place::shares(&state).scratch;
    let held = Held {
        own,
        scratch: &scratch,
        machine: &machine,
        made: &made(&state, realm),
        told: &state.join("claims"),
        landed: &state.join(moves::landed::TOLD),
    };
    let moves = moves::read(&held, hour);
    let Some(said) = moves::said(&moves, asked.hours) else {
        return Ok(());
    };
    let mut out = io::stdout().lock();
    writeln!(out, "{said}")?;
    for one in &moves {
        writeln!(out, "{}", one.said())?;
    }
    Ok(())
}

/// The machines the book in `state` says `realm`'s node made, let go
/// since or not, with those of a make that names no realm. None where
/// the book can't be read: a machine is then named only as this one,
/// which costs the hour's line a name and no more.
fn made(state: &Path, realm: &str) -> BTreeSet<String> {
    let book = mycelium::made::Book::at(state.join("made.jsonl")).of_realm(realm);
    let Ok(standing) = book.standing() else {
        return BTreeSet::new();
    };
    let stands = standing.made.iter().chain(&standing.unnamed);
    let stands = stands.map(|made| made.machine.clone());
    stands.chain(standing.let_go).collect()
}
