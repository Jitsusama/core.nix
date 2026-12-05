//! Heavy runs started on this machine, the one Joel works at, that ended
//! in the last hour: each build or VM check the harness's queue gave a
//! turn that ran a minute or more, held to none and laid to the cell
//! whose session started it. He said "we should not be building fuck all
//! on this machine" (3 December). Until 5 December the hour held the busy
//! World cells here to none instead, which nobody could reach: they are
//! his own attended windows and the sessions that must run here, and a
//! busy cell that starts nothing heavy loads nothing (WCJQSG, that day).
//!
//! The queue's record is all it reads, so what that can't show is said on
//! the card. A run is written when it ends, so one still going is counted
//! in the hour it ends, once, however long it ran; and a run started
//! outside the queue is in no record. A step that only sends its work to
//! another machine, opening with `elsewhere run`, is left out and
//! counted beside, until the record itself says where a run went. Nothing
//! else is left out by name: a gate started here evaluates here though
//! its builds go elsewhere, and a cell that holds its run must start here
//! says so in answer to its line, for the orchestrator to rule on.
//!
//! A cell with heavy runs in this hour and the one before is told to the
//! orchestrator too, as is a run whose session the realms give no address.

use std::collections::BTreeMap;

use serde_json::Value;

use super::{Class, Measure, count, lines, seconds};
use crate::card::one_line;

/// The key the hour shows it under.
pub const KEY: &str = "heavy-here";

/// The kinds of run the queue books cores and memory for; a World git run
/// waits its turn too, and is no load.
const KINDS: [&str; 2] = ["build", "vm-check"];

/// The least a run lasts, in seconds, to count: by how long it ran, not
/// by what the queue guessed of it before it started.
const HEAVY: i64 = 60;

const HOUR: i64 = 3600;

/// What a step that only sends its work to another machine opens with.
const SENT: &str = "elsewhere run ";

/// The most of a step's words a line shows, in characters.
const SHOWN: usize = 60;

/// One run the queue gave a turn, as its record ended it.
struct Run {
    /// The id of the session that started it, empty where none is named.
    session: String,
    what: String,
    /// How long it ran, in seconds, from its turn to its end.
    ran: i64,
    ended: i64,
}

impl Run {
    /// The run `outcome` records, where it is of a kind that loads the
    /// machine and was given a turn: one that gave up waiting never ran.
    fn of(outcome: &Value) -> Option<Self> {
        let kind = outcome["kind"].as_str()?;
        let started = seconds(&outcome["started"])?;
        let ended = seconds(&outcome["ended"])?;
        KINDS.contains(&kind).then(|| Self {
            session: outcome["session"].as_str().unwrap_or_default().to_owned(),
            what: outcome["what"].as_str().unwrap_or_default().to_owned(),
            ran: ended - started,
            ended,
        })
    }

    /// Whether its step only sends the work elsewhere, whatever brackets
    /// or space it opens with.
    fn sent(&self) -> bool {
        self.what
            .trim_start_matches(|c: char| c == '(' || c.is_whitespace())
            .starts_with(SENT)
    }

    /// Its step as a line says it: one line, its spaces single, cut at
    /// [`SHOWN`] characters, since a step is its session's words and
    /// can run to a page.
    fn step(&self) -> String {
        let flat = one_line(&self.what)
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" ");
        if flat.is_empty() {
            "a step the record doesn't name".to_owned()
        } else if flat.chars().count() > SHOWN {
            format!("{}…", flat.chars().take(SHOWN).collect::<String>())
        } else {
            flat
        }
    }

    /// Its line, laid to `cell`, the address its session goes by, or to
    /// `fallback` where the realms give that session no address.
    fn line(&self, cell: Option<&str>, fallback: &str) -> String {
        let (who, owner) = match cell {
            Some(address) => (address.to_owned(), address),
            None if self.session.is_empty() => {
                ("a session the record doesn't name".to_owned(), fallback)
            }
            None => (
                format!(
                    "a session known by no address, {},",
                    one_line(&self.session)
                ),
                fallback,
            ),
        };
        let minutes = self.ran / 60;
        format!("{who} ran {} for {minutes} min · {owner}", self.step())
    }
}

/// The address each session the realms list goes by, by its id, from
/// each realm's `sessions` answer beside its name.
fn addresses(sessions: &[(String, String)]) -> BTreeMap<String, String> {
    let mut by_id = BTreeMap::new();
    for (_, answer) in sessions {
        let read: Value = serde_json::from_str(answer).unwrap_or_default();
        for session in read["Ok"]["Sessions"].as_array().into_iter().flatten() {
            let named = |key: &str| session[key].as_str().filter(|s| !s.is_empty());
            if let (Some(id), Some(address)) = (named("id"), named("address")) {
                by_id
                    .entry(id.to_owned())
                    .or_insert_with(|| address.to_owned());
            }
        }
    }
    by_id
}

/// The measure at `now`, from the queue's `outcomes`, none where its
/// record couldn't be read, and each realm's `sessions` answer: the heavy
/// runs that ended in the last hour, held to none, each laid to the cell
/// that started it, with the orchestrator, `fallback`, told of a cell
/// that also had one in the hour before and of a run whose session is
/// known by no address. A record unread is unjudged, since none
/// counted would read as none started.
#[must_use]
pub fn heavy(
    outcomes: Option<&str>,
    sessions: &[(String, String)],
    now: i64,
    fallback: &str,
) -> Measure {
    const SAYS: &str = "heavy runs started on this machine that ended in the last hour: builds \
                        and VM checks of a minute or more in the queue's record, which holds \
                        none still going or started outside it";
    let measure = |says: String, runs: usize, target: Option<f64>, behind: Vec<String>| Measure {
        key: KEY.to_owned(),
        class: Class::Cells,
        says,
        now: count(runs),
        target,
        owner: fallback.to_owned(),
        behind,
    };
    let Some(outcomes) = outcomes else {
        return measure(format!("{SAYS} (its record unread)"), 0, None, Vec::new());
    };
    let recent: Vec<Run> = lines(outcomes)
        .filter_map(|outcome| Run::of(&outcome))
        .filter(|run| run.ran >= HEAVY && run.ended > now - 2 * HOUR && run.ended <= now)
        .collect();
    let this_hour = |run: &&Run| run.ended > now - HOUR;
    let (sent, here): (Vec<&Run>, Vec<&Run>) = recent.iter().partition(|run| run.sent());
    let by_id = addresses(sessions);
    let cell = |run: &Run| by_id.get(&run.session).map(String::as_str);
    let mut behind: Vec<String> = here
        .iter()
        .copied()
        .filter(this_hour)
        .map(|run| run.line(cell(run), fallback))
        .collect();
    let counted = behind.len();
    // Each cell's runs this hour and the hour before.
    let mut each: BTreeMap<&str, (usize, usize)> = BTreeMap::new();
    for &run in &here {
        if let Some(address) = cell(run) {
            let (this, before) = each.entry(address).or_default();
            if this_hour(&run) {
                *this += 1;
            } else {
                *before += 1;
            }
        }
    }
    behind.extend(
        each.into_iter()
            .filter(|(_, (this, before))| *this > 0 && *before > 0)
            .map(|(address, (this, before))| {
                format!(
                    "{address} started heavy runs here two hours running: {this} this hour, \
                     {before} the hour before · {fallback}"
                )
            }),
    );
    let left_out = sent.into_iter().filter(this_hour).count();
    let says = if left_out > 0 {
        format!("{SAYS} ({left_out} that only sent work elsewhere left out)")
    } else {
        SAYS.to_owned()
    };
    measure(says, counted, Some(0.0), behind)
}

#[cfg(test)]
mod tests;
