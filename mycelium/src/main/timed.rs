//! What `mycelium timings` takes and prints: how long the acts this
//! machine kept took, each act and each of its steps, or, asked for
//! the moves, one line of them and a line a move.

use std::io::{self, Write as _};
use std::path::Path;
use std::time::Duration;

use mycelium::moves::asked::{Kept, Said};
use mycelium::place;
use mycelium::timings::Record;
use mycelium::wire::NO_SUCH_ASK;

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
    /// none. On a worker machine they are asked of its node, which
    /// asks the machine that made it; where that machine can't be
    /// asked, the node's own are printed and one line says so.
    #[arg(long)]
    moves: bool,
    #[command(flatten)]
    here: Here,
}

impl TimingsAsked {
    /// Whether the moves are asked for with no state folder named:
    /// what a session on a worker machine asks of its node, its own
    /// account's folders holding none.
    pub(super) const fn asks_a_node(&self) -> bool {
        self.moves && self.here.state.is_none()
    }
}

/// How long the command waits to send a worker's node its ask of the
/// moves, and again for the answer: twice the thirty seconds that
/// node gives the machine that made it, so the node's own answer of
/// a machine that said nothing still comes inside it.
const ANSWERED_WITHIN: Duration = Duration::from_secs(60);

/// Prints how long the acts kept in this machine's timings over the last
/// `hours` took, each act and each of its steps, or the moves of those
/// hours where they are asked for, as `realm`'s node holds them: asked
/// of the node at `worker`, a worker socket, where the process was
/// told one and names no state folder of its own.
pub(super) fn timings(realm: &str, asked: &TimingsAsked, worker: Option<&Path>) -> io::Result<()> {
    let now = jiff::Zoned::now();
    let since = now
        .timestamp()
        .checked_sub(jiff::SignedDuration::from_hours(i64::from(asked.hours)))
        .map_err(io::Error::other)?;
    let since_day = since.to_zoned(now.time_zone().clone()).date();
    let folder = timings_folder(&asked.here);
    if asked.moves {
        return match worker.filter(|_| asked.asks_a_node()) {
            Some(worker) => printed(&moves_asked(worker, asked.hours)?),
            None => moved(realm, asked, &now),
        };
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

/// Prints the moves that ended over the hours asked before `now` that
/// this machine holds a line of: the one line of them, then a line a
/// move, and nothing where there were none. They are read from this
/// machine's folders alone ([`Kept::said`]), so nothing is asked of a
/// node; the machines it made are those `realm`'s node did.
fn moved(realm: &str, asked: &TimingsAsked, now: &jiff::Zoned) -> io::Result<()> {
    let state = asked.here.state.clone().unwrap_or_else(place::state);
    let machine = place::machine(asked.here.machine.as_deref(), &state)?;
    let said = Kept::under(&state, realm, machine).said(asked.hours, now)?;
    printed(&said)
}

/// The moves of the last `hours` as the node at the worker socket
/// `worker` answers them: those the machine that made this one
/// holds, or the node's own where that machine can't be asked. The
/// ask is written whole within [`ANSWERED_WITHIN`] and its answer
/// read whole within as long again.
///
/// # Errors
///
/// The node's refusal, in its words; of a node from before the ask,
/// that it is and what to do, since its own words name an ask the
/// session never typed; and where nothing answered in time.
fn moves_asked(worker: &Path, hours: u16) -> io::Result<Said> {
    let asked = format!("{}\n", serde_json::json!({"Moves": {"hours": hours}}));
    let answer = mycelium::client::line_asked_within(worker, asked.as_bytes(), ANSWERED_WITHIN)
        .map_err(|why| match why.kind() {
            io::ErrorKind::TimedOut | io::ErrorKind::WouldBlock => io::Error::new(
                why.kind(),
                format!(
                    "this machine's node took the ask of the hour's moves and didn't answer \
                     within {} seconds, so none are printed; ask again",
                    ANSWERED_WITHIN.as_secs()
                ),
            ),
            _ => why,
        })?;
    let mut answer: serde_json::Value =
        serde_json::from_slice(&answer).map_err(io::Error::other)?;
    if let Some(why) = answer.get("Err").and_then(serde_json::Value::as_str) {
        let why = if why.starts_with(NO_SUCH_ASK) {
            "this machine's node is from before this ask of the hour's moves, so none are \
             printed; ask again once it runs a build that takes the ask"
        } else {
            why
        };
        return Err(io::Error::other(why.to_owned()));
    }
    answer
        .pointer_mut("/Ok/Moves")
        .map(serde_json::Value::take)
        .and_then(|said| serde_json::from_value(said).ok())
        .ok_or_else(|| {
            io::Error::other(
                "this machine's node answered the ask of the hour's moves with something \
                 else, so none are printed; ask again",
            )
        })
}

/// Prints `said`, the moves a node holds as it says them: the one
/// line of them, then a line a move, and nothing where there were
/// none. What the answer says of itself goes to the other stream,
/// so the lines read as they do at home: that older moves were
/// left out of it, and why they are one machine's alone.
fn printed(said: &Said) -> io::Result<()> {
    let mut out = io::stdout().lock();
    for line in said.line.iter().chain(&said.moves) {
        writeln!(out, "{line}")?;
    }
    out.flush()?;
    if said.left_out > 0 {
        mycelium::lines::tell(&format!(
            "mycelium: {} left the {} oldest moves of these hours out of the lines above, \
             which its one line counts; ask for fewer hours to read each",
            said.by, said.left_out
        ));
    }
    if let Some(why) = said.why.as_deref().filter(|_| said.alone) {
        mycelium::lines::tell(&format!("mycelium: {why}"));
    }
    Ok(())
}
