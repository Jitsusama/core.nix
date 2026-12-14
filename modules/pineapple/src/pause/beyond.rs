//! What a stop asks beyond this machine's own timers and work, all of
//! it of mycelium: agents' starts refused in each realm, and the stop
//! on each other machine. Each is kept in the stop's record before it
//! is asked, so a resume undoes it. By then the stop holds here, with
//! agents' work frozen, so a record that can't be kept no longer fails
//! the stop: what it would have named isn't asked, and that is said.
//! Where no starts stand open nothing is written of them, and so
//! nothing of it can fail. Where there is no other machine, only that
//! the press reached none is noted, which the carrier gives the stop
//! by to a machine listed after (src/pause/carry/every.rs).

use std::io;

use serde_json::{Value, json};

use super::carry::Failed;
use super::carry::node::{self, Act, Answer};
use super::reach::{self, Reached};
use super::system::{Runs, unstarted};
use super::words::{both, couldnt};
use super::{Plan, Took, file_of};

/// Where a stop's record names each machine that answered that it
/// holds the stop, by a keep of its node's or a run: the carrier leaves
/// those to the press, and gives the stop itself to every other whose
/// own node keeps its stops (src/pause/carry/every.rs). `asked` beside
/// a machine says less, only that its resume is owed: it is true before
/// the machine is asked, and after an ask that failed where it may
/// have landed. A machine is named here without its realm, as the
/// carrier reads it: a name the press holds in any realm is the
/// press's to ask in each, and its road asks it in every realm it is
/// listed in where its own entry doesn't say it holds the stop
/// ([`HOLDS`]), so the name in another realm, the same machine or
/// another, is the road's to ask while the stop's records read as a
/// stop's (`both.rs`), and is asked by neither road while they don't.
/// A realm the carrier's note names already is the carrier's too, so
/// a node there may be asked the stop by both, and keeps it once.
pub(super) const HELD: &str = "held";

/// Where a machine's own entry in a stop's record says whether it
/// answered, asked in that realm, that it holds the stop. A run
/// refuses agents' starts realm by realm (src/pause/stop.sh), so a
/// machine that takes the stop by a run is owed it in each realm it
/// is listed in, which the press's later road goes by
/// (src/pause/later.rs): [`HELD`] can't say it, naming no realm. An
/// entry kept before its machine answered says nothing here.
pub(super) const HOLDS: &str = "holds";

/// `machine` as a stop's record keeps it once it was asked: whether
/// its resume is owed (`asked`), and whether it answered that it
/// holds the stop in that realm ([`HOLDS`]).
pub(super) fn kept_as(machine: &Reached, asked: bool, holds: bool) -> Value {
    let mut kept = Reached {
        asked,
        ..machine.clone()
    }
    .kept();
    kept[HOLDS] = json!(holds);
    kept
}

/// How an ask of a machine failed, for whoever waits on it.
pub(super) struct Fell {
    /// The failure as the carrier reads one: whether it may have
    /// landed, whether no link reached the machine, and whether it is
    /// the stop's alone.
    pub(super) how: Failed,
    /// Whether it was the run that failed and not the act asked
    /// before it, which was answered, by the machine or on the way
    /// to it, as not for it. Whether mycelium ran that run there at
    /// all is `how`'s to say.
    pub(super) by_run: bool,
}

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
    // When every copy of this stop says it was sent: as the clock reads
    // and no sooner than the stop's own moment, noted with the machines
    // before any is asked, so its resume is sent later whatever the
    // clock reads by then (src/pause/undoing.rs).
    let sent = reach::now_from(runs, paused["at"].as_u64().unwrap_or_default());
    let mut unkept = if asked.is_empty() {
        // With no machine to ask, none listed or the list not read, the
        // press's note of whom it reached is whole now: it reached none, and
        // asks none after this, so a copy the carrier gives a machine
        // listed since lands ahead of none of the press's.
        paused[HELD] = json!([]);
        keep(paused).err()
    } else {
        paused["sent"] = json!(sent);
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
        // Either way a later look asks: a machine whose own node keeps
        // its stops by the carrier, any other by the press's road, which
        // notes it in this record first (src/pause/later.rs).
        let later = "only by a look that finds no stop or resume under way, one that takes \
                     the stop by a run only once that can be noted";
        failed.push(if asked.is_empty() {
            format!(
                "couldn't note that it asked no other machine, so one listed after this \
                 is given the stop {later}: {why}"
            )
        } else {
            format!(
                "couldn't note which machines it asks, so no other machine was asked to \
                 stop, and each is given the stop {later}: {why}"
            )
        });
        return Vec::new();
    }
    let mut took = Vec::new();
    let mut kept = Vec::new();
    let mut held = Vec::new();
    // Each run is stamped as it is sent, and no sooner than the stop's
    // own moment, which its resume's comes after.
    let since_ms = paused["at"].as_u64().unwrap_or_default();
    for machine in &asked {
        let one = elsewhere(plan, runs, machine, said, "stop", since_ms, sent);
        // A machine the stop can't have landed on is kept as not asked:
        // one mycelium never ran it on or put the act to no node of, one
        // whose node refused the copy, and each where the client here
        // couldn't start. Its resume is tried once, which undoes nothing
        // there if the stop never landed, leaving only what has the stop
        // do nothing should it land after, a run's mark or a node's copy
        // kept as resumed, and is let go if that can't have landed
        // either, rather than tried each minute.
        kept.push(kept_as(machine, one.reached, one.recorded));
        if one.recorded {
            held.push(machine.machine.clone());
        }
        took.push(one);
    }
    if asked.is_empty() {
        return took;
    }
    paused["machines"] = json!(kept);
    paused[HELD] = json!(held);
    // The stop is done by now, so failing to note this keeps the record
    // above, where every machine is named as asked, for a resume to
    // undo, and none as holding the stop, so the carrier gives it to each
    // whose own node keeps its stops.
    if let Err(why) = keep(paused) {
        failed.push(format!(
            "couldn't note which machines it reached, so each stays named as asked, which a \
             resume undoes: {why}"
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
        // A look leaves the starts mycelium couldn't list, so each is
        // said here as a look says it, where the stop would have asked.
        let unlisted = open.iter().filter_map(|(realm, listed)| {
            let why = listed.as_ref().err()?;
            Some(reach::unlisted(realm, why))
        });
        failed.extend(unlisted);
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

/// What a step a machine out of reach couldn't take opens with, after
/// "couldn't" and before what was asked there.
const REACH_TO: &str = "reach it to ";

/// Whether `step`, one a machine couldn't take, says no link reached
/// it: the act was put nowhere, so the machine holds what it held, and
/// asking again mends nothing until it is back in reach.
pub(super) fn out_of_reach(step: &str) -> bool {
    step.strip_prefix("couldn't ")
        .is_some_and(|what| what.starts_with(REACH_TO))
}

/// The stop `said` asked of the machine `at` reaches, for `act`, stop
/// or resume: first of its own node, to keep the stop's copy as it is
/// here, standing or resumed (src/pause/carry/node.rs), which is all a
/// machine made for agents takes, since a run there is an agent's and
/// can't write its stops; and where the answer says the act isn't for
/// the machine, as a run there, which writes the record and refuses
/// agents' starts or lets them go. A run that fails is told with what
/// was said of the act, where anything was: by the machine's node of
/// no folder, by whichever on the way was from before the act, or by
/// the client here where it read no act or didn't ask. A machine
/// whose node kept the copy parks each session that reads it, and one
/// started there after reads it as it starts; its starts aren't
/// refused by this, as a run's are.
///
/// A machine counts as reached, so that its resume is owed, wherever
/// the stop may have landed: not where no link carried the act, nor
/// where its node refused the copy, since a node writes a record whole
/// and answers only then, so one that refused holds none of it, nor
/// where the client here couldn't start, which sent nothing. The
/// road is chosen afresh at each ask and nothing notes which a stop
/// took, as no machine known takes both: each of Joel's own leaves the
/// act to the run at every ask, and a machine made for agents fails
/// every run. Were one to take the stop by the run and its resume by
/// the act, the starts its run refused would stay refused.
///
/// The copy says it was sent at `sent`, which whoever asks notes in
/// the pause's record: a stop's before any machine is asked, and its
/// resume's one past that at the soonest, so a node that orders the
/// keeps of one id by it takes the resume after the stop though the
/// clock here stepped back between them. The run is stamped as sent as
/// this machine's
/// clock reads now and no sooner than `since`, the moment its stop was
/// said or its resume began, each in milliseconds. Machines are asked
/// one after another, so a run stamped with that moment alone would be
/// taken to have begun as long before it did as the asks before it
/// took, and its turn there to end that much too soon. A runner that
/// reads no clock stamps it with `since`.
pub(super) fn elsewhere(
    plan: &Plan,
    runs: &mut dyn Runs,
    at: &Reached,
    said: &Value,
    act: &str,
    since: u64,
    sent: u64,
) -> Took {
    elsewhere_how(plan, runs, at, said, act, since, sent).0
}

/// As [`elsewhere`], with how the ask failed where it did; none where
/// it was taken, nor where this machine has no mycelium to ask by.
pub(super) fn elsewhere_how(
    plan: &Plan,
    runs: &mut dyn Runs,
    at: &Reached,
    said: &Value,
    act: &str,
    since: u64,
    sent: u64,
) -> (Took, Option<Fell>) {
    let stop = said["id"].as_str().unwrap_or_default().to_owned();
    let took = |failed: Vec<String>, reached: bool| Took {
        machine: at.machine.clone(),
        recorded: failed.is_empty(),
        failed,
        reached,
        realm: at.realm.clone(),
        stop: stop.clone(),
    };
    let Some(mycelium) = &plan.mycelium else {
        let none = vec![super::undoing::NO_MYCELIUM_THERE.to_owned()];
        return (took(none, false), None);
    };
    let there = format!("{act} there");
    let args = node::asked(Act::Keep(said), &file_of(&stop), at, sent);
    let node = match node::read(runs.run(mycelium, &args), &unstarted(mycelium)) {
        Answer::Done => return (took(Vec::new(), true), None),
        Answer::Failed(failed) => {
            // An act that never ran was put nowhere that could take
            // it: a machine no link reached, said so in words of this
            // machine's own, ahead of what mycelium said, so what waits
            // on it can be told apart from a machine that answered.
            // The run's failure below is never asked this, since one
            // that never ran may be mended within a minute.
            let what = if failed.never_ran() {
                format!("{REACH_TO}{there}")
            } else {
                there
            };
            let one = took(vec![couldnt(&what, &failed.why)], failed.may_have_landed());
            let fell = Fell {
                how: failed,
                by_run: false,
            };
            return (one, Some(fell));
        }
        Answer::Unkept(node, _) => node,
    };
    let args = reach::run_there(
        &at.machine,
        at.realm.as_deref(),
        reach::script(
            said,
            act,
            at.realm.as_deref(),
            reach::now_from(runs, since) / 1000,
        ),
    );
    match runs.run(mycelium, &args) {
        Ok(_) => (took(Vec::new(), true), None),
        Err(why) => {
            let run = couldnt(&there, &reach::without_begun(&why));
            // On the one line a failure here is told on, the run's cause
            // and then what was said of the act, where it was said,
            // opened by who said it.
            let told = match node {
                Some(node) => both(&run, "; ", &node),
                None => run,
            };
            // A run the client here couldn't start sent nothing, as
            // one mycelium never ran there did nothing: the carrier's
            // reading of a failed run, which a heard stop goes by too.
            let failed = node::run_failed(&why, None, &unstarted(mycelium));
            let one = took(vec![told], failed.may_have_landed());
            let fell = Fell {
                how: failed,
                by_run: true,
            };
            (one, Some(fell))
        }
    }
}

#[cfg(test)]
mod tests {
    use std::cell::RefCell;
    use std::io;
    use std::path::{Path, PathBuf};

    use serde_json::{Value, json};

    use super::asked;
    use crate::pause::{Plan, Runs, reach};

    /// A machine whose node lists agents' starts as open where `1` says
    /// so, and refuses every other ask, keeping what was asked.
    struct Refusing(Vec<String>, bool);

    impl Runs for Refusing {
        fn run(&mut self, _: &Path, args: &[String]) -> Result<String, String> {
            let asked = args.join(" ");
            let asked = asked.split(" -- sh -c ").next().unwrap_or_default();
            self.0.push(asked.to_owned());
            if self.1 && asked == "starts list" {
                return Ok(r#"{"Ok":{"Starts":{"stopped":false}}}"#.to_owned());
            }
            Err("refused here".to_owned())
        }
    }

    /// What a stop asks beyond this machine where its node lists agents'
    /// starts as open, or refuses that too where `lists` is false, and
    /// the machines' note and the starts' note fail while each after
    /// lands: what it says it left, each note as it was tried, how many
    /// machines answered, and what was asked here.
    fn twice_unkept(lists: bool) -> (Vec<String>, Vec<Option<Value>>, usize, Vec<String>) {
        let plan = Plan {
            systemctl: PathBuf::from("systemctl"),
            mycelium: Some(PathBuf::from("mycelium")),
            timers: Vec::new(),
            machines: vec!["mac".to_owned()],
            realms: Vec::new(),
            keep: Vec::new(),
        };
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
        let (mut failed, mut here) = (Vec::new(), Refusing(Vec::new(), lists));
        // An id no stop is given, to see the copy named as its file is.
        let said = json!({"id": "stop:all:1"});
        let took = asked(
            &plan,
            "here",
            &said,
            &keep,
            &mut paused,
            &mut failed,
            &mut here,
        );
        (failed, notes.into_inner(), took.len(), here.0)
    }

    #[test]
    fn the_machines_note_landing_on_its_second_try_has_the_next_look_ask_the_starts() {
        let unnoted = "couldn't note whose starts it refuses, so agents' starts weren't refused, \
                       and a look asks to refuse those mycelium lists open in about a minute at \
                       most, once it can note them";
        for (name, lists) in [("listed open", true), ("unlisted", false)] {
            let (failed, notes, took, here) = twice_unkept(lists);
            let opens: Vec<&str> = failed
                .iter()
                .take(2)
                .map(|why| why.split(": ").next().unwrap_or_default())
                .collect();
            let unlisted = (!lists).then(|| reach::unlisted("", "refused here"));
            assert_eq!(
                (opens, failed.get(2), failed.len()),
                (
                    vec!["couldn't list the sessions", unnoted],
                    unlisted.as_ref(),
                    2 + usize::from(!lists)
                ),
                "{name}: the sessions' list and the starts are said left, and no machine, \
                 its note having landed; starts mycelium couldn't list are said so too, \
                 whole as a look says them, since a look leaves those: {failed:?}"
            );
            assert_eq!(
                (notes.len(), notes.get(2), took),
                (
                    4,
                    Some(&Some(json!({
                        "id": "stop-all-1",
                        "starts_asked": null,
                        "starts": [],
                        "machines": [{"machine": "mac", "realm": null, "asked": true}],
                        "sent": 0,
                    }))),
                    1
                ),
                "{name}: the second try lands, naming the Mac as asked and the starts as \
                 not asked, so the next look asks them, and the Mac is asked: {notes:?}"
            );
            assert_eq!(
                here,
                [
                    "sessions",
                    "starts list",
                    r#"stops keep -- mac {"id":"stop-all-1","sent":0}"#
                ],
                "{name}: agents' starts aren't asked refused, and the Mac is asked to keep \
                 the stop, under the name its file goes by here, which a node that says \
                 nothing of the act is asked no run for"
            );
        }
    }
}
