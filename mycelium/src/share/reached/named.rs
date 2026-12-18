//! What a wait names beside the files a machine lacks: those a
//! worker is never sent for their size, and those it holds cut to
//! nothing from the very copy this end holds; and which of the
//! files a worker lacks no carry sends it, so a wait counts none of
//! them.

use std::collections::BTreeMap;
use std::io;

use serde::Serialize;

use super::super::exchange::{Carries, Places, spent_for_worker};
use super::super::settle::State;
use super::{Counted, MOST_NAMED, lacking};

/// The files of a quest that a worker cut to nothing from
/// the very copy this end holds: its own writer emptied each, and
/// what it writes there next is taken, so a wait counts each as held.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct Cut {
    /// Some of them, by key, at most twenty.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub cut_there: Vec<String>,
    /// How many there are, where any.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cut_there_in_all: Option<usize>,
}

/// `lacks`, the files of `quest` that `to`, a worker, lacks, without
/// those it is not sent as ones of a carry that neither goes to it
/// nor started on it ([`spent_for_worker`]), judged by the
/// quest's ledger
/// as it stands, as the link judges them. Those it lacks are neither
/// waited for nor counted, nor named as withheld, which says a
/// file's size; one it holds is counted as any it holds.
fn unspent(places: &Places, quest: &str, to: &str, lacks: Vec<String>) -> io::Result<Vec<String>> {
    // Looked at, not held: this changes nothing, and a wait looks
    // as often as its ledgers move.
    let ledger = places.ledgers().look(quest)?;
    let shared = places.quest(quest, &ledger);
    let mut carries = Carries::default();
    let spent = |key: &String| spent_for_worker(&shared, &ledger, key, to, &mut carries);
    let mut spent = spent;
    Ok(lacks.into_iter().filter(|key| !spent(key)).collect())
}

/// `lacks`, the files of `quest` that `to` lacks by what it said it
/// holds, as a wait counts them, with how many it leaves out as spent
/// and those it names as cut there. Where `handed`, it leaves out
/// what only carries name that neither go to `to` nor started on it
/// ([`unspent`]). And it leaves out, answering them apart, those `to`
/// holds cut to nothing from the copy this end holds now, `here`
/// ([`super::super::ledger::Ledger::cut_from`]). One it cut from a
/// copy this end has changed since is lacked still: what it writes
/// there goes beside, so it holds nothing of what this end holds.
pub(super) fn lacked(
    places: &Places,
    quest: &str,
    to: &str,
    (lacks, here): (Vec<String>, &BTreeMap<String, State>),
    handed: bool,
) -> io::Result<(Vec<String>, usize, Cut)> {
    let all = lacks.len();
    let lacks = if handed {
        unspent(places, quest, to, lacks)?
    } else {
        lacks
    };
    let spent = all - lacks.len();
    let ledger = places.ledgers().hold(quest)?.ledger;
    let held_cut = |key: &String| {
        let ours = here.get(key).and_then(|ours| ours.hash.as_deref());
        ours.is_some_and(|ours| ledger.cut_from(to, key) == Some(ours))
    };
    let (cut, lacks): (Vec<String>, Vec<String>) = lacks.into_iter().partition(held_cut);
    let cut = Cut {
        cut_there_in_all: Some(cut.len()).filter(|cut| *cut > 0),
        cut_there: cut.into_iter().take(MOST_NAMED).collect(),
    };
    Ok((lacks, spent, cut))
}

/// The first of the large files `counted` left out that a wait for a
/// worker names as withheld, the largest first, with how many there
/// are and the least size that kept one: those it doesn't hold, by
/// what it said it holds, `theirs`, as one it sent here itself is
/// held there already. None is named for another machine.
pub(super) fn withheld(
    worker: bool,
    counted: &Counted,
    theirs: Option<&BTreeMap<String, State>>,
) -> (Vec<String>, Option<usize>, Option<u64>) {
    if !worker {
        return (Vec::new(), None, None);
    }
    let large = counted.large.iter();
    let large = large.filter_map(|key| Some((key.clone(), counted.own.get(key)?.clone())));
    let lacks = lacking(&large.collect(), theirs.unwrap_or(&BTreeMap::new()));
    let named = counted.large.iter().filter(|key| lacks.contains(key));
    let named = named.take(MOST_NAMED).cloned().collect();
    let past = lacks.iter().filter_map(|key| counted.past.get(key)).min();
    let in_all = Some(lacks.len()).filter(|lacks| *lacks > 0);
    (named, in_all, past.copied())
}
