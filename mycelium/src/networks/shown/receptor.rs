//! A receptor's line in the cells ([`said`]): how it stands, what it
//! brought in, and what its node counted of the cells it reads for.

use std::fmt::Write as _;

use super::Cell;
use crate::receptor::fed::Fed;
use crate::swarm::unmarked;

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
