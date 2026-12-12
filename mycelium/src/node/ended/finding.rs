//! What a cell is told of its lost lanes ([`super::lost`]): the
//! notices due, one a cell, and their words.
//!
//! A notice lists [`LISTED_MOST`] lanes at most and marks only those
//! told, so the rest are told at the next look: a lane lost is no
//! session, and its notice is the one place its ids are said.
//!
//! The notice is a finding, never an order, and grants nothing: who
//! may bring a session back is judged as any start of it is. A lane's
//! machine, held id and title are this node's own book's; its address
//! and its session's id are its presence's word, another machine's
//! for a lane elsewhere, so an address that isn't one is left out and
//! an id that isn't a plain word is not repeated, since the cell told
//! is shown that id beside words to run. A title is its starter's
//! word and is said in quotes, so a quote in it is said as `'`: it
//! closes no quote and forges nothing of the line after it.
//!
//! A lane held elsewhere says what the node of its machine said of
//! it, where that node was asked ([`super::confirmed`]): that it
//! confirms the end, and since when in its own time where that
//! reads, or that it couldn't say, gave no answer or couldn't be
//! asked. Only the first is worded as a loss confirmed, and only it
//! is counted as one ([`counted`]). Nothing the other machine
//! worded is repeated but a time this node read and wrote again.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;

use super::confirmed::There;
use super::lost::{Lost, plain_id};
use crate::forage;
use crate::node::idle::{self, Notice, Told};
use crate::record::Session;

/// The most lanes one notice lists.
const LISTED_MOST: usize = 20;

/// The notices due for `lost`, as the node on `machine` sees
/// `sessions` at `now`: one a cell that runs here, leaving out each
/// end `told` has told it.
pub fn notices(
    lost: &[Lost],
    sessions: &[Session],
    machine: &str,
    (told, now): (&Told, jiff::Timestamp),
) -> Vec<Notice> {
    told.trim(now);
    let mut due: BTreeMap<String, Vec<&Lost>> = BTreeMap::new();
    for lane in lost {
        for cell in untold(lane, sessions, machine, told) {
            due.entry(cell).or_default().push(lane);
        }
    }
    due.into_iter()
        .map(|(cell, lanes)| Notice {
            text: told_of(&lanes),
            // Only those the notice lists: the rest are told next.
            stretches: lanes
                .iter()
                .take(LISTED_MOST)
                .map(|lane| lane.stretch())
                .collect(),
            cell,
        })
        .collect()
}

/// The cells that run here, as the node on `machine` sees
/// `sessions`, that `told` has yet to tell of `lane`: those its
/// finding is due to.
fn untold(lane: &Lost, sessions: &[Session], machine: &str, told: &Told) -> BTreeSet<String> {
    let cells = lane.booked.cells.iter();
    cells
        .filter(|cell| forage::is_address(cell))
        .filter(|cell| idle::runs_here(sessions, cell, machine))
        .map(|cell| cell.to_ascii_uppercase())
        .filter(|cell| !told.told(cell, &lane.stretch()))
        .collect()
}

/// Whether a finding of `lane` is due to any cell here
/// ([`untold`]), as [`notices`] would find at `now`: what its
/// machine is asked for, and for nothing else.
#[must_use]
pub fn due(
    lane: &Lost,
    sessions: &[Session],
    machine: &str,
    (told, now): (&Told, jiff::Timestamp),
) -> bool {
    told.trim(now);
    !untold(lane, sessions, machine, told).is_empty()
}

/// What the log says of the lanes `notice` tells of, after their
/// count: how many of them the nodes of their machines confirmed
/// ended, and how many whose nodes didn't say how they stand, which
/// are counted apart since only the first are losses confirmed.
/// Nothing where no machine was asked of any, as before there was
/// an ask.
#[must_use]
pub fn counted(notice: &Notice, lost: &[Lost]) -> String {
    let said: Vec<&There> = lost
        .iter()
        .filter(|lane| notice.stretches.contains(&lane.stretch()))
        .filter_map(|lane| lane.there.as_ref())
        .collect();
    if said.is_empty() {
        return String::new();
    }
    let confirmed = said.iter().filter(|there| there.confirmed()).count();
    format!(
        ", {confirmed} of them confirmed ended by their machines' nodes and {} whose nodes \
         didn't say how they stand",
        said.len() - confirmed
    )
}

/// What a finding says of a lane held on `machine` whose presence
/// was last written at `at`, in words that follow "it": that it
/// ended, and what the node of that machine said of it where it was
/// asked (`there`).
fn ended_there(machine: &str, there: Option<&There>, at: &dyn std::fmt::Display) -> String {
    let machine = forage::one_line(machine);
    let unknown = format!("ended, and how is kept on {machine}, not said to this node");
    let said = match there {
        None => return format!("{unknown}; its presence was last written at {at}"),
        Some(There::Ended(since)) => {
            let since = since.map_or_else(String::new, |since| {
                format!(" since {}", since.strftime("%Y-%m-%dT%H:%M:%SZ"))
            });
            return format!(
                "ended, as {machine}'s node confirms: its session is `ended` there{since}; \
                 its presence was last written at {at}"
            );
        }
        Some(There::Unknown) => "its node, asked how its session stands, couldn't say (`unknown`)",
        Some(There::Unanswered) => "its node, asked how its session stands, gave no answer",
        Some(There::Unasked) => "its node couldn't be asked how its session stands",
    };
    format!("{unknown}: {said}; its presence was last written at {at}")
}

/// What a cell is told of `lanes`.
fn told_of(lanes: &[&Lost]) -> String {
    let count = lanes.len();
    let mut text = if count == 1 {
        "A lane you started or own ended with no end asked through this node:".to_owned()
    } else {
        format!("{count} lanes you started or own ended with no end asked through this node:")
    };
    for lane in lanes.iter().take(LISTED_MOST) {
        let named = lane
            .session
            .as_ref()
            .map(|(_, address)| address.as_str())
            .filter(|address| forage::is_address(address))
            .unwrap_or("a lane");
        let title = lane.booked.title.as_deref().unwrap_or("untitled");
        let at = lane.at.strftime("%Y-%m-%dT%H:%M:%SZ");
        let how = lane.how.as_ref().map_or_else(
            || ended_there(&lane.machine, lane.there.as_ref(), &at),
            |how| format!("{how}, at {at}"),
        );
        let _ = write!(
            text,
            "\n- {named} on {}, held {}, titled \"{}\": it {how}",
            forage::one_line(&lane.machine),
            crate::node::stood::repeated(&lane.held).unwrap_or(crate::node::stood::NO_ID),
            forage::one_line(title).replace('"', "'"),
        );
        match &lane.session {
            Some((id, _)) if plain_id(id) => {
                let _ = write!(text, "; its session is {id}");
            }
            Some(_) => text.push_str("; its session's id is no plain word, so it isn't repeated"),
            None => text.push_str("; its session isn't known here"),
        }
    }
    if count > LISTED_MOST {
        let more = count - LISTED_MOST;
        let _ = write!(text, "\n- and {more} more, told at this node's next look");
    }
    text.push_str(
        "\nNothing wakes one, and this node can't read every hold: a session may run yet \
         with no presence written. Before anything brings one back, read how its session \
         stands on the machine it was held on and on any it was carried to, with \
         `mycelium stands SESSION` asked there. Only `ended` there is a loss; any other \
         word is a session that may run yet, and one started beside it runs twice. Each \
         is told once.",
    );
    text
}
