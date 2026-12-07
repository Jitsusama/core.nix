//! Proves a look that judges many machines reads each of this
//! machine's quests once for them all: its ledger, the quests named
//! above it and whether it keeps its documents home are the same
//! whichever machine is asked of, and the READMEs and ledgers read
//! over for each machine were most of what a node with many rooms
//! read. What differs by machine, and the judgement, is asked each
//! time.

use super::*;

/// Whether each of one look's asks, a machine and a quest, reaches,
/// asked as the share asks them of the link.
fn look(places: &Places, asked: &[(&str, &str)]) -> Vec<bool> {
    let pair = |(machine, quest): &(&str, &str)| ((*machine).to_owned(), (*quest).to_owned());
    let asked: Vec<(String, String)> = asked.iter().map(pair).collect();
    reaches_by_marks(places, &asked.iter().collect::<Vec<_>>())
}

#[test]
fn a_look_over_many_machines_reads_each_quest_once() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let places = kept(dir.path());
    counted::reads();
    let reached = look(
        &places,
        &[
            ("osprey", DEEPER),
            ("tern", DEEPER),
            ("osprey", UNDER),
            ("tern", UNDER),
            ("wren", DEEPER),
        ],
    );
    assert_eq!(
        reached,
        [false, true, false, true, false],
        "tern, given the quest above them, reaches both, and no other machine does"
    );
    let made = counted::reads();
    let mut once = made.clone();
    once.sort();
    once.dedup();
    assert!(!made.is_empty(), "the walk notes what it reads");
    assert_eq!(
        made.len(),
        once.len(),
        "nothing of a quest is read twice a look, however many machines are judged by it: \
         {made:?}"
    );
}
