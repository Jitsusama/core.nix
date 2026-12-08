//! What a stop asks beyond this machine's own timers and work, all of
//! it of mycelium: agents' starts refused in each realm, and the stop
//! on each other machine. Each is kept in the stop's record before it
//! is asked, so a resume undoes it. By then the stop holds here, with
//! agents' work frozen, so a record that can't be kept no longer fails
//! the stop: what it would have named isn't asked, and that is said.
//! Where there is nothing to name, no other machine or no starts
//! standing open, nothing is written and so nothing of it can fail.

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
    let asked: Vec<Reached> = reach::others(plan, host, runs, failed)
        .into_iter()
        .map(|machine| Reached {
            asked: true,
            ..machine
        })
        .collect();
    paused["machines"] = json!(asked.iter().map(Reached::kept).collect::<Vec<_>>());
    let mut unkept = if asked.is_empty() {
        None
    } else {
        keep(paused).err()
    };
    let noted = refuse(plan, keep, paused, failed, runs);
    // Nothing asks another machine once this stop is done, where a look
    // asks the starts again, so a note that failed is tried once more,
    // unless one of the starts' landed since, which carried it.
    if unkept.is_some() {
        unkept = if noted { None } else { keep(paused).err() };
    }
    if let Some(why) = unkept {
        failed.push(format!(
            "couldn't note which machines it asks, so no other machine was asked to stop, \
             and none is until a resume and a new stop: {why}"
        ));
        return Vec::new();
    }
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
    if asked.is_empty() {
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
/// said it refused nothing are forgotten after. Answers whether the
/// record was written with the realms asked, and so with all `paused`
/// held as this was called.
fn refuse(
    plan: &Plan,
    keep: &dyn Fn(&Value) -> io::Result<()>,
    paused: &mut Value,
    failed: &mut Vec<String>,
    runs: &mut dyn Runs,
) -> bool {
    let open = reach::open_starts(plan, runs);
    if open.is_empty() {
        return false;
    }
    let asked = json!(open.iter().map(|one| &one.0).collect::<Vec<_>>());
    paused["starts"] = asked.clone();
    if let Err(why) = keep(paused) {
        failed.push(format!(
            "couldn't note whose starts it refuses, so agents' starts weren't refused, and a \
             look asks to refuse those mycelium lists open in about a minute at most, once \
             it can note them: {why}"
        ));
        paused["starts"] = json!([]);
        // They weren't asked, so a note of this stop's that lands after
        // has the next look ask them. Where none does, the record in
        // place says they were asked at the stop, so a look asks them a
        // minute on.
        paused["starts_asked"] = Value::Null;
        return false;
    }
    let mut unrefused = Vec::new();
    let refused = reach::refuse_starts(plan, runs, &open, &mut unrefused);
    failed.extend(unrefused.into_iter().map(|(_, why)| why));
    paused["starts"] = json!(refused.into_iter().map(|one| one.0).collect::<Vec<_>>());
    if let Err(why) = keep(paused) {
        // The record in place names each realm asked, and so does every
        // note of this stop's after, so that what is said here stays
        // true whichever of them lands.
        paused["starts"] = asked;
        failed.push(format!(
            "couldn't note which starts it refused, so a resume lets each realm it asked \
             start, those it said it leaves too: {why}"
        ));
    }
    true
}

#[cfg(test)]
mod tests {
    use std::cell::RefCell;
    use std::io;
    use std::path::{Path, PathBuf};

    use serde_json::{Value, json};

    use super::asked;
    use crate::pause::{Plan, Runs};

    /// A machine whose every ask is refused, keeping what was asked.
    struct Refusing(Vec<String>);

    impl Runs for Refusing {
        fn run(&mut self, _: &Path, args: &[String]) -> Result<String, String> {
            let asked = args.join(" ");
            self.0.push(
                asked
                    .split(" -- sh -c ")
                    .next()
                    .unwrap_or_default()
                    .to_owned(),
            );
            Err("refused here".to_owned())
        }
    }

    #[test]
    fn the_machines_note_landing_on_its_second_try_has_the_next_look_ask_the_starts() {
        let plan = Plan {
            systemctl: PathBuf::from("systemctl"),
            mycelium: Some(PathBuf::from("mycelium")),
            timers: Vec::new(),
            machines: vec!["mac".to_owned()],
            realms: Vec::new(),
            keep: Vec::new(),
        };
        // The machines' note and the starts' note fail, and each after lands.
        let notes: RefCell<Vec<Option<Value>>> = RefCell::new(Vec::new());
        let keep = |paused: &Value| {
            let mut notes = notes.borrow_mut();
            if notes.len() < 2 {
                notes.push(None);
                return Err(io::Error::other("the disk said no"));
            }
            notes.push(Some(paused.clone()));
            Ok(())
        };
        let mut paused = json!({"id": "stop-all-1", "starts_asked": 1, "starts": []});
        let (mut failed, mut here) = (Vec::new(), Refusing(Vec::new()));
        let said = json!({"id": "stop-all-1"});
        let took = asked(
            &plan,
            "here",
            &said,
            &keep,
            &mut paused,
            &mut failed,
            &mut here,
        );
        let opens: Vec<&str> = failed
            .iter()
            .map(|why| why.split(": ").next().unwrap_or_default())
            .collect();
        assert_eq!(
            opens,
            [
                "couldn't list the sessions",
                "couldn't note whose starts it refuses, so agents' starts weren't refused, \
                 and a look asks to refuse those mycelium lists open in about a minute at \
                 most, once it can note them"
            ],
            "only the starts are said left, the machines' note having landed: {failed:?}"
        );
        let notes = notes.borrow();
        assert_eq!(
            (notes.len(), &notes[2], took.len()),
            (
                4,
                &Some(json!({
                    "id": "stop-all-1",
                    "starts_asked": null,
                    "starts": [],
                    "machines": [{"machine": "mac", "realm": null, "asked": true}],
                })),
                1
            ),
            "the second try lands, naming the Mac as asked and the starts as not asked, \
             so the next look asks them, and the Mac is asked: {notes:?}"
        );
        assert_eq!(
            here.0,
            ["sessions", "starts list", "run --need machine=mac"],
            "agents' starts aren't asked refused, and the Mac is asked to stop"
        );
    }
}
