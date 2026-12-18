//! The places a provider says bear a mark: its program asked
//! `PROGRAM list --mark WORD`, told who asks, which says of each
//! such place what its list says of any machine, a JSON line each.
//!
//! A node that starts stopped machines by a mark reads from one
//! answer which of them are stopped and how many stand started, so
//! it keeps no count of its own that a start by another hand, or
//! its own beginning again, would leave wrong. What the mark is and
//! who may lay it is its provider's to hold: a program says here
//! only places it would start for the asker it is told. A machine
//! that bears the mark and that it wouldn't start it passes over,
//! saying no line of it and naming it on its error output, which
//! is answered here beside its places for whoever asked to show.

use std::collections::BTreeSet;
use std::time::Duration;

use jiff::Timestamp;
use serde::Deserialize;

use super::{LINE_SAID, STOPPED, written};
use crate::declared::controls_escaped;
use crate::node::demand::{MOST_NAME_BYTES, names_a_machine};

#[cfg(test)]
mod tests;

/// How long a program has to say the places that bear a mark: it
/// asks its provider once, as for its whole list, and a start waits
/// on the answer, so half of what the hour's list is given.
const MARKED_WITHIN: Duration = Duration::from_secs(30);

/// One place a provider's program says bears a mark.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Marked {
    /// The name its node says for itself.
    pub machine: String,
    /// Where it is, in its provider's own words.
    pub place: String,
    /// Whether it rents its disks and no cores: any other state is
    /// a machine that stands started, or is on its way there or
    /// back.
    pub stopped: bool,
    /// The second it last stopped, where it is stopped and the
    /// program says when.
    pub stopped_since: Option<i64>,
}

/// One line of what a program says of a place that bears a mark:
/// the keys read here, among whatever else it says of a machine.
#[derive(Deserialize)]
struct Said {
    machine: String,
    place: String,
    state: String,
    #[serde(default)]
    stopped_since: Option<String>,
}

/// Asks `program` which places bear `mark`, for `asker`: answers
/// its places, and what it wrote on its error output beside them,
/// its ends trimmed, where it names each machine it passed over.
/// By the page of the socket a program writes there, beside an
/// answer that ended well, those machines and nothing else, so
/// whoever shows it says it as the machines passed over; it is
/// whatever the program wrote, no more of it than is kept of why
/// one failed, and is to be said escaped.
///
/// # Errors
///
/// When it can't be run, ends with a failure or not within
/// [`MARKED_WITHIN`], writes more than a list may hold, or says
/// something that isn't a list of such places, saying which: none
/// is taken from an answer that failed, since one cut short would
/// count fewer machines standing started than there are.
pub async fn marked(
    program: &str,
    mark: &str,
    asker: &str,
) -> Result<(Vec<Marked>, String), String> {
    let more = ["--mark", mark];
    let answer = written(program, &more, Some(asker));
    let (listed, beside) = tokio::time::timeout(MARKED_WITHIN, answer)
        .await
        .map_err(|_| {
            format!(
                "{program} list --mark {mark} said nothing within {} s",
                MARKED_WITHIN.as_secs()
            )
        })??;
    let passed = String::from_utf8_lossy(&beside).trim().to_owned();
    read(program, &String::from_utf8_lossy(&listed)).map(|places| (places, passed))
}

/// The places `program` wrote as `text`, a JSON line each, in the
/// order it wrote them.
///
/// # Errors
///
/// When a line isn't a place with a machine's name and a state,
/// saying which by the line's opening; names a machine by what is
/// no machine's name, saying how long the name is and none of it;
/// or names one a line before it named, since two places under one
/// name can't be told apart by whoever starts one.
pub(super) fn read(program: &str, text: &str) -> Result<Vec<Marked>, String> {
    let (mut all, mut names) = (Vec::new(), BTreeSet::new());
    for line in text.lines().filter(|line| !line.trim().is_empty()) {
        let opening = || controls_escaped(&line.chars().take(LINE_SAID).collect::<String>());
        let said: Said = serde_json::from_str(line).map_err(|error| {
            format!(
                "{program} listed {}, which isn't a place that bears a mark: {error}",
                opening()
            )
        })?;
        if !names_a_machine(&said.machine) {
            return Err(format!(
                "{program} listed a machine whose name of {} bytes is no machine's name: \
                 letters, digits, dashes, dots and underscores, {MOST_NAME_BYTES} at most",
                said.machine.len()
            ));
        }
        if !names.insert(said.machine.clone()) {
            return Err(format!(
                "{program} listed {} twice, as two places that bear the mark",
                said.machine
            ));
        }
        let stopped = said.state == STOPPED;
        let since = said.stopped_since.filter(|_| stopped);
        let since = since.and_then(|at| at.parse::<Timestamp>().ok());
        all.push(Marked {
            machine: said.machine,
            place: said.place,
            stopped,
            stopped_since: since.map(Timestamp::as_second),
        });
    }
    Ok(all)
}
