//! A receptor's line in the cells ([`said`]): how it stands, what it
//! brought in, and what its node counted of the cells it reads for.
//! And the receptors' rows ([`rows`]), as the cells draw them under
//! their heading and as `mycelium receptors list` prints them
//! ([`receptors`]).

use std::fmt::Write as _;

use super::{Cell, Is, Mycelium};
use crate::receptor::fed::Fed;
use crate::swarm::{FAINT, GAP, Look, drawn_width, padded, unmarked};

/// A row for each of `receptors`: two cells in, its name, padded to
/// the widest of them, then how it stands.
pub(super) fn rows(receptors: &[&Cell], look: &Look) -> Vec<String> {
    let names = receptors.iter().map(|cell| unmarked(&cell.name));
    let width = names
        .map(|name| drawn_width(&name))
        .max()
        .unwrap_or_default();
    let row = |receptor: &&Cell| {
        let name = padded(&unmarked(&receptor.name), width);
        format!("  {name}{GAP}{}", look.paint(FAINT, &said(receptor)))
    };
    receptors.iter().map(row).collect()
}

/// The row of each receptor among `mycelium`'s cells, as
/// [`super::cells`] draws them under their heading, and nothing else
/// of it: none where no receptor says how it stands.
#[must_use]
pub fn receptors(mycelium: &Mycelium, look: &Look) -> Vec<String> {
    let receptors = mycelium.cells.iter();
    let receptors: Vec<&Cell> = receptors.filter(|cell| cell.is == Is::Receptor).collect();
    rows(&receptors, look)
}

/// How a receptor stands, and what it brought in today, as its line in
/// the cells says it, on one line: then how many units cells want of
/// its source, how many cells sense it, and how often it fed them,
/// each where its node said a count.
pub(super) fn said(receptor: &Cell) -> String {
    let mut said = receptor
        .state
        .clone()
        .unwrap_or_else(|| "unheard".to_owned());
    if let Some(counts) = receptor.counts {
        let _ = write!(
            said,
            " · {} this hour · {} today, {} to you",
            counts.hour, counts.today, counts.addressed
        );
    }
    match receptor.wanted {
        Some(0) => said.push_str(" · wanted by no cell"),
        Some(1) => said.push_str(" · 1 unit wanted"),
        Some(wanted) => {
            let _ = write!(said, " · {wanted} units wanted");
        }
        None => {}
    }
    let counted = receptor.counted.as_deref().copied().unwrap_or_default();
    said.push_str(&sensed(counted.sensed_by, counted.fed));
    unmarked(&said)
}

/// How many cells sense a receptor's source and how often it fed them,
/// as its line ends: nothing where its node said no count of cells,
/// and nothing of what it fed where no cell senses it and it fed none
/// in the day.
fn sensed(sensed_by: Option<u64>, fed: Option<Fed>) -> String {
    let Some(cells) = sensed_by else {
        return String::new();
    };
    let mut said = match cells {
        0 => " · sensed by no cell".to_owned(),
        1 => " · sensed by 1 cell".to_owned(),
        _ => format!(" · sensed by {cells} cells"),
    };
    if let Some(fed) = fed.filter(|fed| cells > 0 || fed.today > 0) {
        let them = if cells == 1 { "it" } else { "them" };
        let _ = write!(
            said,
            ", fed {them} {} this hour, {} today",
            fed.hour, fed.today
        );
    }
    said
}
