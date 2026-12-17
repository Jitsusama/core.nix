//! What a line of a head that passed but for a count over its figure
//! goes on to say.
//!
//! Such a head is never said to have passed, or to be green, bare:
//! the round's line, the green's and `merge-net status` each go on
//! with the count, its figure, how far over it main stands, the merge
//! it is from and the merges that raised it since, read from what
//! `over.json` keeps of the head, and with whether anything is held
//! for it as the line is said.

use serde_json::Value;

use super::{kept, pull};
use crate::ready::merged::held::CHECK;
use crate::state::{State, short};

/// What a head's line says of a count whose merge isn't known there.
const UNNAMED: &str = "from a merge no search has named at this head";

/// What a line that says `head` passed or is green goes on to say,
/// where its round passed but for a count over its figure: each count
/// in the words its merge was told in, so one thing has one form, and
/// whether anything is held for it as the line is said.
fn over_at(state: &State, head: &str) -> Option<String> {
    let kept = kept(state);
    let heads = kept["heads"].as_array()?;
    let said = heads.iter().rev().find(|entry| entry["head"] == head)?;
    // The counts in turn, those from the same merges together.
    let mut merges: Vec<((&Value, &Value), Vec<String>)> = Vec::new();
    let counts = said["counts"].as_array()?;
    for one in counts {
        let (name, figure) = (one["name"].as_str()?, one["figure"].as_u64()?);
        let by = one["count"].as_u64()?.saturating_sub(figure);
        let over = format!("{name} is over its figure {figure} by {by}");
        let by = (&one["from"], &one["raised"]);
        match merges.iter_mut().find(|(of, _)| *of == by) {
            Some((_, counts)) => counts.push(over),
            None => merges.push((by, vec![over])),
        }
    }
    let named = merges
        .iter()
        .all(|((from, _), _)| from["merge"].is_string());
    let merge = |one: &Value| {
        let merge = one["merge"].as_str()?;
        Some(format!("{}{}", short(merge), pull(one["pr"].as_u64())))
    };
    let merges: Vec<String> = merges
        .iter()
        .map(|((from, raised), counts)| {
            let from =
                merge(from).map_or_else(|| UNNAMED.to_owned(), |from| format!("from {from}"));
            let raised = raised.as_array().into_iter().flatten().filter_map(merge);
            let raised: Vec<String> = raised.collect();
            let raised = if raised.is_empty() {
                String::new()
            } else {
                format!(" and raised by {}", raised.join(" and "))
            };
            format!("{}, {from}{raised}", counts.join(" and "))
        })
        .collect();
    if merges.is_empty() {
        return None;
    }
    // Two figures may have two keepers.
    let told = match (named, counts.len()) {
        (false, _) => "",
        (true, 1) => "the figure's keeper is told and ",
        (true, _) => "each figure's keeper is told and ",
    };
    // A hold a search made on the check after the head's round ended
    // stands as the line is said, so it is read now.
    let end = match state.hold_of(CHECK) {
        Some(_) => "a hold stands on the check",
        None => "nothing is held",
    };
    Some(format!("{}: {told}{end}", merges.join(", and ")))
}

/// `line`, which says `head` passed its round or is green, ending
/// with what it passed but for, where that is a count over its figure.
pub fn beside(state: &State, head: &str, line: String) -> String {
    match over_at(state, head) {
        Some(over) => format!("{line}; {over}"),
        None => line,
    }
}

/// `head` as `merge-net status` names it on its line of the head
/// that passed and of the green one: short, and with what it passed
/// but for after a space, so what reads the line's second word
/// still reads the head.
pub fn in_status(state: &State, head: &str) -> String {
    match over_at(state, head) {
        Some(over) => format!("{} but {over}", short(head)),
        None => short(head).to_owned(),
    }
}
