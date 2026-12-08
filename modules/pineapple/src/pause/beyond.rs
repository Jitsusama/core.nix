//! What a stop asks beyond this machine's own timers and work, all of
//! it of mycelium: agents' starts refused in each realm, and the stop
//! on each other machine. Each is kept in the stop's record before it
//! is asked, so a resume undoes it. By then the stop holds here, with
//! agents' work frozen, so a record that can't be kept no longer fails
//! the stop: what it would have named isn't asked, and that is said.

use std::io;

use serde_json::{Value, json};

use super::reach::{self, Reached};
use super::system::Runs;
use super::{Plan, Took};

/// Asks what the stop `said` on `host` asks beyond it, keeping each in
/// `paused` with `keep` before it is asked, and answers how each other
/// machine took it. What couldn't be asked or kept is said in `failed`,
/// with what that leaves.
pub(super) fn asked(
    plan: &Plan,
    host: &str,
    said: &Value,
    keep: &dyn Fn(&Value) -> io::Result<()>,
    paused: &mut Value,
    failed: &mut Vec<String>,
    runs: &mut dyn Runs,
) -> Vec<Took> {
    // Kept as asked before each is asked, so a stop cut off part way
    // still has each resumed that it may have reached.
    let mut asked: Vec<Reached> = reach::others(plan, host, runs, failed)
        .into_iter()
        .map(|machine| Reached {
            asked: true,
            ..machine
        })
        .collect();
    paused["machines"] = json!(asked.iter().map(Reached::kept).collect::<Vec<_>>());
    let unkept = keep(paused).err();
    if let Some(why) = &unkept {
        failed.push(format!(
            "couldn't note which machines it asks, so no other machine was asked to stop: {why}"
        ));
        asked.clear();
        paused["machines"] = json!([]);
    }
    refuse(plan, keep, paused, failed, runs);
    let mut took = Vec::new();
    let mut kept = Vec::new();
    for machine in &asked {
        let one = reach::elsewhere(plan, runs, machine, said, "stop");
        // A machine mycelium never ran the stop on is kept as not asked:
        // its resume is tried once, which does nothing there if the stop
        // never landed, and is let go if mycelium never runs that either,
        // rather than tried each minute.
        kept.push(
            Reached {
                asked: one.reached,
                ..machine.clone()
            }
            .kept(),
        );
        took.push(one);
    }
    // Machines that couldn't be kept were asked nothing, so there is
    // nothing of them to note.
    if unkept.is_some() {
        return took;
    }
    paused["machines"] = json!(kept);
    // The stop is done by now, so failing to note this keeps the record
    // above, where every machine is resumed until it can be.
    if let Err(why) = keep(paused) {
        failed.push(format!(
            "couldn't note which machines it reached, so each is resumed until it can be: {why}"
        ));
    }
    took
}

/// Refuses agents' starts in each realm where they stand open. Each is
/// kept in `paused` as refused before it is asked, and those whose node
/// said it refused nothing are forgotten after.
fn refuse(
    plan: &Plan,
    keep: &dyn Fn(&Value) -> io::Result<()>,
    paused: &mut Value,
    failed: &mut Vec<String>,
    runs: &mut dyn Runs,
) {
    let open = reach::open_starts(plan, runs);
    paused["starts"] = json!(open.iter().map(|one| &one.0).collect::<Vec<_>>());
    if let Err(why) = keep(paused) {
        // A look asks them refused again, a minute on, once it can keep
        // them.
        failed.push(format!(
            "couldn't note whose starts it refuses, so agents' starts weren't refused: {why}"
        ));
        paused["starts"] = json!([]);
        return;
    }
    let mut unrefused = Vec::new();
    let refused = reach::refuse_starts(plan, runs, &open, &mut unrefused);
    failed.extend(unrefused.into_iter().map(|(_, why)| why));
    paused["starts"] = json!(refused.into_iter().map(|one| one.0).collect::<Vec<_>>());
    if let Err(why) = keep(paused) {
        failed.push(format!(
            "couldn't note which starts it refused, so a resume lets each it asked start: {why}"
        ));
    }
}
