//! Joel's stop on everything asked later of a machine its press didn't
//! reach and that takes the stop by a run: one of his own, asleep or
//! out of reach as he pressed, which can't be given it as a machine
//! made for agents is, by its node alone (src/pause/carry/every.rs).
//! The carrier, finding such a machine lacking a stop that stands, has
//! it asked here by the press's own road (src/pause/beyond.rs) and in
//! the press's record. The record names the machine as asked before it
//! is, written under the pause folder's lock as the press wrote it, so
//! the stop's resume undoes it there as on any machine the press
//! reached (src/pause/undoing.rs). Once the machine answers that it
//! holds the stop its entry says so (`holds`), which is what ends the
//! asking in that realm: until then each look a minute after the last
//! asks again, an ask the stop's run answers as standing already where
//! an earlier one landed unheard.
//!
//! The lock is let go while the machine is asked. An ask waits on
//! another machine, for as long as the carrier gives a step, and the
//! daemon's own tending, a stop pressed and a resume typed all take
//! this lock: held through the ask, a machine that doesn't answer
//! would keep work started here since the stop from being frozen, and
//! the launcher waiting, for the length of it. So the lock is taken
//! again once the machine has answered, waited for half a second at
//! most, and the record read afresh, since any of those may have
//! written it meanwhile. A resume typed in between finds the machine
//! named as asked and resumes it: its copy is stamped later than the
//! stop's, and a stop's run landing after its resume's does nothing
//! there (src/pause/stop.sh), as a node refuses a copy sent before
//! the one it holds, so nothing more is noted of a stop that stands
//! no longer by then. Where the lock can't be had again in
//! time, or the record can't be written, the machine stays named as
//! asked and not as holding, is asked again when its line says, and its
//! resume is owed all the while. Half a second outlasts a look of the
//! daemon's own that asks no node; one that asks a node which hangs,
//! a stop pressed and a resume typed hold the lock for longer, and
//! the ask is then told as not noted, but where the stop reads by
//! then as standing no longer, which is left to its resume and told
//! of no more. A record that can't be read by then says nothing of
//! that, so the machine is told once, aside from the look's gives,
//! as asked with nothing noted of how it took it, and the stop waits
//! the minute for it as after a give that failed
//! (src/pause/carry/every.rs).
//!
//! A machine once named as asked stays so while the stop stands,
//! whatever a later ask comes to: an ask that can't have landed says
//! nothing of the one before it, which may have. That holds of one
//! named as asked whose answer couldn't be noted, though nothing may
//! have been sent it: what the record can't say, its resume asks.

use std::fs;
use std::io;
use std::path::Path;
use std::time::Duration;

use serde_json::{Value, json};

use super::beyond::{self, Fell, HELD, HOLDS};
use super::carry::{stands, unread_there};
use super::reach::{self, Reached};
use super::{PAUSED, Plan, Runs, Took, file_of, one_line, try_lock, write_paused};

/// How many times the pause folder's lock is asked for once a machine
/// has answered, and how long is waited between two: half a second
/// in all, which outlasts the moment a look of the daemon's own holds
/// it where that look asks no node.
const RETAKES: u32 = 10;

/// See [`RETAKES`].
const RETAKE_EVERY: Duration = Duration::from_millis(50);

/// Why a machine was asked nothing.
#[derive(Debug, PartialEq, Eq)]
pub(super) enum Unasked {
    /// There is nothing to ask: the stop stands no longer, was pressed
    /// on another machine, or has its pause undone. Answered too where
    /// the stop was resumed while the machine was asked, which nothing
    /// more is noted of: the record named it as asked before, so the
    /// resume is its to take.
    Nothing,
    /// The pause folder is held by another, as by a stop or a resume
    /// being typed, which a later look finds done.
    Held,
    /// The pause folder's lock couldn't be opened or asked for, and
    /// why: nothing was sent, and no other machine fares better this
    /// look.
    Shut(String),
    /// The machine couldn't be noted as asked, so nothing was sent,
    /// and why.
    Unsent(String),
}

/// How a machine that was asked the stop took it.
pub(super) struct Asked {
    /// How it took it, with each step it couldn't take.
    pub took: Took,
    /// How the ask fell, where it did.
    pub fell: Option<Fell>,
    /// Whether the stop's record, or what its press paused, was
    /// there and couldn't be read once the machine had answered:
    /// that says nothing of whether the stop was resumed, so nothing
    /// is noted of how the machine took it.
    pub unread: bool,
}

/// Why how a machine took the stop wasn't noted once it answered.
enum Unnoted {
    /// The stop's record, or what its press paused, is there and
    /// can't be read.
    Unread,
    /// What the machine's line says of it ([`UNNOTED`]).
    Told(String),
}

/// What an ask goes by, read and noted under the lock before it.
struct Begun {
    /// The stop's record.
    said: Value,
    /// The stop's id.
    id: String,
    /// The stop's own moment, in milliseconds.
    since: u64,
    /// When the copy asked says it was sent, in milliseconds.
    sent: u64,
    /// Whether the record named the machine as asked before this.
    was_asked: bool,
}

/// Asks `machine` to take the stop on everything kept under `name`
/// beneath `state`, as its press would have, and answers how it took
/// it, with how it failed where it did, and whether that went unnoted
/// over a record that couldn't be read by then ([`Asked`]).
///
/// # Errors
///
/// Why nothing was asked ([`Unasked`]).
pub(super) fn asked(
    plan: &Plan,
    state: &Path,
    name: &str,
    machine: &Reached,
    runs: &mut dyn Runs,
) -> Result<Asked, Unasked> {
    let begun = begin(state, name, machine, &*runs)?;
    let (mut one, fell) = beyond::elsewhere_how(
        plan,
        runs,
        machine,
        &begun.said,
        "stop",
        begun.since,
        begun.sent,
    );
    let unread = match end(state, name, (machine, &one), &begun, runs) {
        Ok(true) => false,
        Ok(false) => return Err(Unasked::Nothing),
        Err(Unnoted::Unread) => true,
        Err(Unnoted::Told(why)) => {
            one.failed.push(why);
            false
        }
    };
    Ok(Asked {
        took: one,
        fell,
        unread,
    })
}

/// The stop kept under `name` beneath `state` and what its press
/// paused, where the stop stands, is this machine's own press and has
/// no pause undone; none otherwise. A record that isn't there or
/// can't be read is no stop to ask of anyone: the look that reads it
/// asks then. Neither is one whose pause gives no id, or another
/// than its file is named by: no resume reads such a pause
/// (`read_paused`), so a machine asked under it would be stopped
/// with nothing to undo it, and what is noted of it is written by
/// that id. A stop's record under this name that gives another id
/// than the pause's is none of this stop, as a resume reads it
/// (src/pause/undoing.rs). One that gives no id is given the
/// pause's, as a resume gives it, so a machine asked is sent the
/// stop by its name. The carrier reads whom the road is to ask by
/// this too (src/pause/carry/every.rs), so it counts and tells of
/// none the road would ask nothing.
pub(super) fn standing(state: &Path, name: &str) -> Option<(Value, Value)> {
    let read = |folder: &str| -> Option<Value> {
        // One not there holds no stop to ask, and one that can't be
        // read is told by the look that reads it (`resume::read`).
        let kept = fs::read_to_string(state.join(folder).join(format!("{name}.json"))).ok()?;
        serde_json::from_str(&kept).ok()
    };
    let (mut said, paused) = (read("stops")?, read(PAUSED)?);
    let id = paused["id"].as_str().filter(|id| file_of(id) == name)?;
    let own = said["id"].as_str().is_none_or(|said| said == id);
    if said["id"].as_str().is_none()
        && let Some(fields) = said.as_object_mut()
    {
        fields.insert("id".to_owned(), json!(id));
    }
    (own && stands(&said) && paused["undone"].is_null()).then_some((said, paused))
}

/// Whether the stop kept under `name` beneath `state`, or what its
/// press paused, is there and can't be read, so that [`standing`]
/// finding no stop to ask of says nothing of whether it was resumed.
/// What its press paused that is JSON and no record, which no
/// writer here leaves, is taken as [`standing`] reads it, no stop
/// to ask of; the stop's own that is JSON and no object reads there
/// as one that stands (`stands`), so what the machine said is
/// noted. The
/// pause's record unread counts whatever the stop's own reads as,
/// resumed or gone among it: the machine was named as asked in that
/// record before the ask, and a resume undoes by it. A pause's
/// record gone beside a stop that stands is taken as [`standing`]
/// reads it, no stop to ask of, no writer here removing one.
fn unread(state: &Path, name: &str) -> bool {
    let record = |folder: &&str| state.join(folder).join(format!("{name}.json"));
    ["stops", PAUSED]
        .iter()
        .any(|folder| unread_there(&record(folder)))
}

/// Notes `machine` under the lock as asked the stop kept under `name`,
/// with when its copy says it was sent, and lets the lock go.
fn begin(state: &Path, name: &str, machine: &Reached, runs: &dyn Runs) -> Result<Begun, Unasked> {
    // Read before the lock: whom to ask was settled as the look began
    // this stop, and a resume typed while a machine before this one
    // was asked holds the lock through each machine it asks. A stop
    // resumed so is none to ask, and its look left no stop alone.
    if standing(state, name).is_none() {
        return Err(Unasked::Nothing);
    }
    let held = match try_lock(state) {
        Ok(Some(held)) => held,
        Ok(None) => return Err(Unasked::Held),
        Err(why) => return Err(Unasked::Shut(why.to_string())),
    };
    let Some((said, mut paused)) = standing(state, name) else {
        return Err(Unasked::Nothing);
    };
    let id = said["id"].as_str().unwrap_or(name).to_owned();
    // Sent as the clock reads, no sooner than the stop's own moment
    // and no sooner than the latest copy the press noted, and noted
    // with the machine before it is asked, so the resume is sent later
    // whatever the clock reads by then.
    let since = paused["at"].as_u64().unwrap_or_default();
    let sent = reach::now_from(runs, since).max(paused["sent"].as_u64().unwrap_or_default());
    paused["sent"] = json!(sent);
    let was_asked = entry(&paused, machine).is_some_and(|kept| kept["asked"] == json!(true));
    note(&mut paused, machine, true, false);
    let noted = write_paused(state, &id, &paused);
    drop(held);
    match noted {
        Ok(()) => Ok(Begun {
            said,
            id,
            since,
            sent,
            was_asked,
        }),
        Err(why) => Err(Unasked::Unsent(format!(
            "couldn't note that it is asked, so it wasn't asked to stop: {why}"
        ))),
    }
}

/// What a machine's line says where how it took the stop couldn't be
/// noted, ahead of why.
const UNNOTED: &str = "couldn't note how it took the stop, so it stays named as asked, which a \
                       resume undoes, and is asked again";

/// Notes under the lock, taken again, how `machine` took the stop it
/// was `begun` to be asked and `one` says, in the record as it reads
/// now. Answers whether it was noted: not where the stop stands no
/// longer, which nothing more is noted of, whether or not the lock
/// could be had, since a resume holds it through each machine it
/// asks. A record that can't be read says nothing of that, so it
/// is told, whether or not the lock could be had, and the pause's
/// so whatever the stop's own reads as ([`unread`]).
///
/// # Errors
///
/// That the record can't be read, which its caller tells apart
/// ([`Asked`]); else what the machine's line says of why it couldn't
/// be noted ([`UNNOTED`]), the lock being still held by another or
/// not to be asked for, or the record not to be written.
fn end(
    state: &Path,
    name: &str,
    (machine, one): (&Reached, &Took),
    begun: &Begun,
    runs: &mut dyn Runs,
) -> Result<bool, Unnoted> {
    let retaken = retake(&mut || try_lock(state), &mut || runs.rest(RETAKE_EVERY));
    // Read before the lock is told: a stop resumed meanwhile has
    // nothing more noted of it, whatever became of the lock. One
    // whose record can't be read isn't known to be, so that is told.
    let Some((_, mut paused)) = standing(state, name) else {
        return if unread(state, name) {
            Err(Unnoted::Unread)
        } else {
            Ok(false)
        };
    };
    let unnoted = |why: String| Unnoted::Told(format!("{UNNOTED}: {why}"));
    let _held = match retaken {
        Ok(Some(held)) => held,
        Ok(None) => return Err(unnoted("the pause's folder is held by another".to_owned())),
        Err(why) => return Err(unnoted(why.to_string())),
    };
    // A machine the stop can't have landed on is kept as not asked, as
    // the press keeps it, but for one named as asked before this ask:
    // what landed there then is there still. One that answered that it
    // holds the stop is named so, beside whichever the press named.
    note(
        &mut paused,
        machine,
        begun.was_asked || one.reached,
        one.recorded,
    );
    if one.recorded {
        hold(&mut paused, &machine.machine);
    }
    write_paused(state, &begun.id, &paused)
        .map(|()| true)
        .map_err(|why| unnoted(why.to_string()))
}

/// What `take` gives of a lock held, asked for [`RETAKES`] times with
/// a `wait` between two; none where another holds it through them
/// all, and why at once where it can't be asked for.
fn retake<Held>(
    take: &mut dyn FnMut() -> io::Result<Option<Held>>,
    wait: &mut dyn FnMut(),
) -> io::Result<Option<Held>> {
    for left in (0..RETAKES).rev() {
        if let Some(held) = take()? {
            return Ok(Some(held));
        }
        if left > 0 {
            wait();
        }
    }
    Ok(None)
}

/// Whether `kept`, an entry of a record's machines, is `machine` in
/// its realm.
fn same(kept: &Value, machine: &Reached) -> bool {
    Reached::from_kept(kept)
        .is_some_and(|one| one.machine == machine.machine && one.realm == machine.realm)
}

/// What `paused` keeps of `machine` in its realm, where it names it.
fn entry<'a>(paused: &'a Value, machine: &Reached) -> Option<&'a Value> {
    let machines = paused["machines"].as_array()?;
    machines.iter().find(|kept| same(kept, machine))
}

/// Whether `paused`, a press's record, says `machine` holds the stop
/// in its realm, so that nothing more is asked of it there: by its own
/// entry where that says, and where it doesn't, a record of a press
/// from before entries said so, by the machines the press named as
/// holding the stop. A machine the record doesn't name in that realm,
/// as one listed there since, holds nothing the record knows of.
pub(super) fn holds(paused: &Value, machine: &Reached) -> bool {
    let Some(kept) = entry(paused, machine) else {
        return false;
    };
    kept[HOLDS].as_bool().unwrap_or_else(|| {
        let held = paused[HELD].as_array().into_iter().flatten();
        held.into_iter()
            .any(|one| one.as_str() == Some(&machine.machine))
    })
}

/// Each machine `paused`, a press's record, says doesn't hold the
/// stop in a realm it was asked in, with how it is told: by its name
/// alone where the record names it as holding the stop in no realm,
/// and with the realm it lacks it in where it holds it in another,
/// agents' starts being refused realm by realm. Either is said on
/// one short line, as [`Reached::named`] says a name.
pub(super) fn lacking(paused: &Value) -> Vec<(String, String)> {
    let held: Vec<&str> = paused[HELD]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
        .collect();
    let machines = paused["machines"].as_array().into_iter().flatten();
    machines
        .filter(|kept| kept[HOLDS] == json!(false))
        .filter_map(Reached::from_kept)
        .map(|one| {
            let told = if held.contains(&one.machine.as_str()) {
                one.named()
            } else {
                one_line(&one.machine, " ")
            };
            (one.machine, told)
        })
        .collect()
}

/// Notes in `paused` whether `machine` was `asked` and whether it
/// `holds` the stop, in place of whatever it said of that machine in
/// that realm.
fn note(paused: &mut Value, machine: &Reached, asked: bool, holds: bool) {
    let mut machines = paused["machines"].as_array().cloned().unwrap_or_default();
    machines.retain(|kept| !same(kept, machine));
    machines.push(beyond::kept_as(machine, asked, holds));
    paused["machines"] = json!(machines);
}

/// Names `machine` in `paused` as holding the stop, once. Where the
/// record named it so in no realm before, each entry of it that
/// doesn't say whether it holds the stop is said not to. [`holds`]
/// reads an entry that doesn't say by this list, as an older press's
/// record is read, and a press cut off before its last note leaves
/// such entries and no list: naming the machine here would
/// otherwise say that it holds the stop in every realm that press
/// had asked it in, which would then be asked no more and named in
/// no row. Such a realm may be one that press did reach: where the
/// machine is listed there still it is asked again, answers that the
/// stop stands and is named as holding it, and where it is listed
/// there no longer Joel's row names it until the resume, which errs
/// toward telling.
fn hold(paused: &mut Value, machine: &str) {
    let mut held = paused[HELD].as_array().cloned().unwrap_or_default();
    if held.iter().any(|one| one.as_str() == Some(machine)) {
        return;
    }
    held.push(json!(machine));
    paused[HELD] = json!(held);
    let unsaid = |kept: &&mut Value| kept["machine"] == json!(machine) && kept[HOLDS].is_null();
    let machines = paused["machines"].as_array_mut().into_iter().flatten();
    for kept in machines.filter(unsaid) {
        kept[HOLDS] = json!(false);
    }
}

#[cfg(test)]
mod tests {
    use std::cell::Cell;
    use std::fs;
    use std::io;
    use std::path::PathBuf;

    use serde_json::json;

    use super::{RETAKES, hold, holds, lacking, note, retake, standing};
    use crate::pause::PAUSED;
    use crate::pause::reach::Reached;

    /// A state folder of this test's own, named after `test`, holding
    /// a pause's folder and one of stops.
    fn state_of(test: &str) -> PathBuf {
        let state = std::env::temp_dir().join(format!("pineapple-{test}-{}", std::process::id()));
        fs::create_dir_all(state.join(PAUSED)).expect("a pause's folder");
        fs::create_dir_all(state.join("stops")).expect("a folder of stops");
        state
    }

    #[test]
    fn a_lock_another_holds_is_asked_for_until_it_is_let_go_and_no_more_than_its_times() {
        // No lock of the file system's stands in for it: a program
        // another case starts holds a copy of every file open here
        // until it runs, a lock just let go among them.
        let (asks, waits) = (Cell::new(0_u32), Cell::new(0_u32));
        let count = |counted: &Cell<u32>| counted.set(counted.get() + 1);

        let taken = retake(
            &mut || {
                count(&asks);
                Ok((waits.get() == 3).then_some("held"))
            },
            &mut || count(&waits),
        );

        assert_eq!(
            (taken.ok(), asks.get(), waits.get()),
            (Some(Some("held")), 4, 3),
            "a lock let go during the third wait is had at the ask after it, \
             with no wait more"
        );
        asks.set(0);
        waits.set(0);

        let never = retake(
            &mut || {
                count(&asks);
                Ok(None::<&str>)
            },
            &mut || count(&waits),
        );

        assert_eq!(
            (never.ok(), asks.get(), waits.get()),
            (Some(None), RETAKES, RETAKES - 1),
            "one held throughout is asked for each of its times, a wait between \
             two and none after the last"
        );
        waits.set(0);

        let shut = retake(
            &mut || Err::<Option<&str>, _>(io::Error::other("shut")),
            &mut || count(&waits),
        );

        assert_eq!(
            (shut.map_err(|why| why.to_string()), waits.get()),
            (Err("shut".to_owned()), 0),
            "and one that can't be asked for is waited on no more"
        );
    }

    #[test]
    fn a_record_under_a_stops_name_that_gives_another_stops_id_is_no_stop_to_ask() {
        let state = state_of("later-standing");
        let keep = |folder: &str, record: &serde_json::Value| {
            fs::write(state.join(folder).join("n-1.json"), record.to_string()).expect("a record");
        };
        keep(PAUSED, &json!({"id": "n-1", "at": 1, "machines": []}));
        let mut read = Vec::new();

        for said in [
            json!({"id": "n-1", "at": 1}),
            json!({"at": 1}),
            json!({"id": "n-2", "at": 1}),
            json!({"id": "n-1", "at": 1, "resumed": {"at": 2, "by": "joel"}}),
        ] {
            keep("stops", &said);
            read.push(standing(&state, "n-1").is_some());
        }

        assert_eq!(
            read,
            vec![true, true, false, false],
            "the stop's own record, and one that gives no id, is the stop to ask; \
             another stop's under its name is none of it, as a resume reads it, \
             and neither is one resumed"
        );
        keep("stops", &json!({"at": 1}));
        assert_eq!(
            standing(&state, "n-1").map(|(said, _)| said["id"].clone()),
            Some(json!("n-1")),
            "one that gives no id is given the stop's, so what a machine is \
             sent names the stop"
        );
        keep(PAUSED, &json!({"id": "n:1", "at": 1, "machines": []}));
        keep("stops", &json!({"id": "n-1", "at": 1}));
        assert!(
            standing(&state, "n-1").is_none(),
            "and one whose id is the pause's only as a file's name flattens it \
             is none of this stop, as its resume would read it"
        );
        keep("stops", &json!({"id": "n-1", "at": 1}));
        let unread: Vec<bool> = [
            json!({"at": 1, "machines": []}),
            json!({"id": "n-2", "at": 1, "machines": []}),
            json!([]),
            json!(1),
        ]
        .iter()
        .map(|paused| {
            keep(PAUSED, paused);
            standing(&state, "n-1").is_some()
        })
        .collect();
        assert_eq!(
            unread,
            vec![false; 4],
            "a pause that gives no id, or another than its file is named by, or \
             is no record at all, is one no resume reads, so nothing is asked \
             under it"
        );
        keep(PAUSED, &json!({"id": "n-1", "at": 1, "undone": 3}));
        assert!(
            standing(&state, "n-1").is_none(),
            "nor is a stop whose pause is undone"
        );
        keep(PAUSED, &json!({"id": "n-2", "at": 1, "machines": []}));
        keep("stops", &json!({"id": "n-2", "at": 1}));
        assert!(
            standing(&state, "n-1").is_none(),
            "nor one under a pause its file isn't named by, though the stop's \
             record beside it gives that pause's id"
        );
        let _ = fs::remove_dir_all(&state);
    }

    /// The machine `machine` as listed in the realm `realm`.
    fn listed_in(machine: &str, realm: &str) -> Reached {
        Reached::from_kept(&json!({"machine": machine, "realm": realm, "asked": false}))
            .expect("a machine as the press keeps one")
    }

    #[test]
    fn a_machine_is_named_once_as_holding_the_stop_beside_those_named_before() {
        let mut paused = json!({"held": ["mac"]});

        hold(&mut paused, "mini");
        hold(&mut paused, "mini");
        hold(&mut paused, "mac");

        assert_eq!(
            paused["held"],
            json!(["mac", "mini"]),
            "a machine named again is named once, after those the press named"
        );

        let mut cut_off = json!({"machines": [
            {"machine": "mini", "realm": "work", "asked": true, "holds": true},
            {"machine": "mini", "realm": "personal", "asked": true},
            {"machine": "mac", "realm": "work", "asked": true},
        ]});

        hold(&mut cut_off, "mini");

        assert_eq!(
            (
                cut_off["held"].clone(),
                holds(&cut_off, &listed_in("mini", "work")),
                holds(&cut_off, &listed_in("mini", "personal")),
                lacking(&cut_off),
                cut_off["machines"][2].get("holds"),
            ),
            (
                json!(["mini"]),
                true,
                false,
                vec![("mini".to_owned(), "mini (in personal)".to_owned())],
                None
            ),
            "a record whose press was cut off before it noted such a list gains \
             one, and the machine's entry in another realm, which that press \
             left saying nothing, says it doesn't hold the stop there, so it is \
             asked there and named; another machine's entry is left as it was"
        );

        let mut older = json!({
            "machines": [{"machine": "mac", "realm": "work", "asked": true}],
            "held": ["mac"],
        });

        hold(&mut older, "mac");

        assert_eq!(
            (
                holds(&older, &listed_in("mac", "work")),
                older["machines"][0].get("holds")
            ),
            (true, None),
            "and an older press's record, which names the machine already, is \
             read as before"
        );
    }

    #[test]
    fn a_machine_is_noted_once_in_each_realm_it_is_asked_in() {
        let mut paused = json!({"machines": [
            {"machine": "mac", "realm": "work", "asked": true},
            {"machine": "mini", "realm": "work", "asked": false},
        ]});
        let listed = |realm: &str| {
            Reached::from_kept(&json!({"machine": "mac", "realm": realm, "asked": false}))
                .expect("a machine as the press keeps one")
        };

        note(&mut paused, &listed("personal"), true, true);
        note(&mut paused, &listed("work"), false, false);

        let noted: Vec<(&str, &str, bool, Option<bool>)> = paused["machines"]
            .as_array()
            .expect("the machines kept")
            .iter()
            .filter_map(|one| {
                Some((
                    one["machine"].as_str()?,
                    one["realm"].as_str()?,
                    one["asked"].as_bool()?,
                    one["holds"].as_bool(),
                ))
            })
            .collect();
        assert_eq!(
            noted,
            vec![
                ("mini", "work", false, None),
                ("mac", "personal", true, Some(true)),
                ("mac", "work", false, Some(false))
            ],
            "what is noted of a machine in one realm takes the place of what was \
             noted of it there, with whether it holds the stop there, and leaves \
             what is noted of it in another, and of every other machine"
        );
    }

    #[test]
    fn a_machine_holds_the_stop_in_a_realm_by_its_own_entry_or_an_older_presss_list() {
        let paused = json!({
            "machines": [
                {"machine": "mac", "realm": "work", "asked": true, "holds": true},
                {"machine": "mac", "realm": "personal", "asked": true, "holds": false},
                {"machine": "mini", "realm": "work", "asked": true},
                {"machine": "air", "realm": "work", "asked": true},
            ],
            "held": ["mac", "mini"],
        });

        let held: Vec<bool> = [
            ("mac", "work"),
            ("mac", "personal"),
            ("mini", "work"),
            ("air", "work"),
            ("mini", "personal"),
        ]
        .iter()
        .map(|(machine, realm)| holds(&paused, &listed_in(machine, realm)))
        .collect();

        assert_eq!(
            held,
            vec![true, false, true, false, false],
            "an entry that says so is gone by, in its own realm alone, though the \
             machine is named as holding the stop; one that says nothing goes by \
             whether the press named its machine; and a realm the record doesn't \
             name the machine in holds nothing"
        );
    }

    #[test]
    fn a_machine_lacks_the_stop_in_each_realm_an_entry_says_it_doesnt_hold_it_in() {
        let paused = json!({
            "machines": [
                {"machine": "mac", "realm": "work", "asked": true, "holds": true},
                {"machine": "mac", "realm": "personal", "asked": true, "holds": false},
                {"machine": "mini", "realm": "work", "asked": true},
                {"machine": "air", "realm": "work", "asked": false, "holds": false},
                {"machine": "pro", "realm": "work", "asked": true, "holds": false},
                {"machine": "new\nline", "realm": "work", "asked": true, "holds": false},
            ],
            "held": ["mac"],
        });

        let told = |machine: &str, told: &str| (machine.to_owned(), told.to_owned());
        assert_eq!(
            lacking(&paused),
            vec![
                told("mac", "mac (in personal)"),
                told("air", "air"),
                told("pro", "pro"),
                told("new\nline", "new line")
            ],
            "a machine that holds the stop in one realm lacks it in another, \
             where agents' starts aren't refused, and is told with that realm; \
             one whose entry says nothing was never asked to the end; and one \
             that holds it in none is told by its name, whether or not its \
             resume is owed, on one line whatever the name holds"
        );
    }
}
