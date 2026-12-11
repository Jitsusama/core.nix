//! Undoing what a resumed stop paused, and minding what an undo left
//! where its record couldn't be written.

use std::collections::BTreeMap;
use std::fs;
use std::io;
use std::path::Path;

use serde_json::{Value, json};

use super::reach::{self, Reached};
use super::words::{couldnt, named};
use super::{Plan, RETRY_MS, Runs, Took, beyond, file_of, names, units, write_paused};
use crate::resume;

/// Undoes what the stop `paused` records paused here and on each
/// machine it reached, once its record is resumed, and marks what it
/// paused undone; what it couldn't undo is kept, to be tried again
/// after a minute, or after longer where only machines out of reach
/// are left ([`wait`]). A record that can't be written after is one more
/// step this machine couldn't take, said last: nothing keeps what was
/// undone then, so the next undo starts from the record as it was.
pub(super) fn undo(
    plan: &Plan,
    state: &Path,
    paused: &mut Value,
    host: &str,
    at: u64,
    runs: &mut dyn Runs,
) -> Vec<Took> {
    let mut took = steps(plan, state, paused, host, at, runs);
    if let Err(why) = write_paused(state, &id_of(paused), paused) {
        took[0].failed.push(mark_unwritten(&why.to_string()));
    }
    took
}

/// What each resumed stop's record would say had its last undo been
/// written, by the stop's id, with the record that undo read and when
/// it was, as the daemon minds it from one look to the next. Where a
/// record can't be written this stands for it until it can: what was
/// undone isn't undone again, what was left is tried again each
/// minute, and so is the writing. It stands only while the record
/// still reads as that undo read it: one written since, as by a resume
/// typed or by the daemon once it can, is taken as it is, and what
/// was held of it stays, unread, while the daemon runs. Nor does it
/// stand once a look finds the stop standing, which holds again what
/// it names and writes nothing where it can't. Kept in memory only: a
/// restart undoes what the record still says once more.
#[derive(Default)]
pub(super) struct Unmarked(BTreeMap<String, Left>);

/// What one undo left unwritten.
struct Left {
    /// The record as that undo read it.
    read: Value,
    /// The record as that undo would have written it.
    unwritten: Value,
    /// When that undo was, in milliseconds.
    tried: u64,
}

impl Unmarked {
    /// Undoes as [`undo`] does, from what the last undo here left of
    /// `paused` where that couldn't be written: nothing more than the
    /// writing where it undid everything. Answers none while that
    /// undo's minute waits; one minded ahead of a clock since stepped
    /// back doesn't wait here, though a look still waits for a retry
    /// the record itself names.
    pub(super) fn undo(
        &mut self,
        plan: &Plan,
        state: &Path,
        paused: &mut Value,
        host: &str,
        at: u64,
        runs: &mut dyn Runs,
    ) -> Option<Vec<Took>> {
        let id = id_of(paused);
        let read = paused.clone();
        if let Some(left) = self.0.get(&id).filter(|left| left.read == read) {
            // The writing is a step left here, so it and all else that
            // undo left are tried a minute on, whatever wait its record
            // would have said for machines out of reach.
            if left.tried <= at && at < left.tried.saturating_add(RETRY_MS) {
                return None;
            }
            paused.clone_from(&left.unwritten);
        }
        let mut took = if paused["undone"].is_null() {
            steps(plan, state, paused, host, at, runs)
        } else {
            vec![here(host, &id, Vec::new())]
        };
        if let Err(why) = write_paused(state, &id, paused) {
            took[0].failed.push(mark_unwritten(&why.to_string()));
            // As after any step left here, the wait for machines out
            // of reach starts at the minute over once it is written.
            let mut unwritten = paused.clone();
            unwritten["retry_wait"] = Value::Null;
            let left = Left {
                read,
                unwritten,
                tried: at,
            };
            self.0.insert(id, left);
        }
        Some(took)
    }

    /// Forgets what was minded of the stop `id`, found standing: what
    /// it holds again is owed an undo whole, whatever was undone at a
    /// look that took it for resumed, as one that found its own record
    /// torn does.
    pub(super) fn forget(&mut self, id: &str) {
        self.0.remove(id);
    }
}

/// Strikes out of `paused` the try and the wait an undo noted, its
/// stop found standing again, as a resume a power loss took back
/// leaves it: the undo of the resume to come is tried at the first
/// look and waits from the minute, where the try noted may be an
/// hour off. Where that can't be written the record keeps both, and
/// the next look that finds the stop standing strikes them.
pub(super) fn rested(state: &Path, paused: &mut Value) {
    // A wait is noted only beside a try.
    if paused["retry_at"].is_null() {
        return;
    }
    let mut noted = paused.clone();
    noted["retry_at"] = Value::Null;
    noted["retry_wait"] = Value::Null;
    if write_paused(state, &id_of(&noted), &noted).is_ok() {
        *paused = noted;
    }
}

/// The longest what an undo left waits to be tried again, in
/// milliseconds: an hour.
const RETRY_MOST_MS: u64 = 60 * RETRY_MS;

/// How long what the undo tried at `tried` left of `paused` waits to
/// be tried again, in milliseconds: a minute, or, where `far` says
/// all it left is machines no link reached, twice what the try before
/// waited, an hour at most. Asking such a machine again mends nothing
/// until it is back in reach, and mycelium says a room gone for good
/// is nowhere just as it says a laptop asleep is, so none is given up
/// on and each would cost an ask a minute for ever. The wait grows
/// only at a try that began once the one before it had run out: a
/// resume typed sooner tries at once and leaves the wait as long as
/// it was, however long its asks then take. A machine back in reach
/// is so asked within the hour, and at once by a resume typed;
/// anything else left brings the wait back to the minute. The wait
/// noted is read as it is kept, between a minute and an hour whatever
/// it says, so one written by another hand or another build is never
/// a try at every look. A daemon from before the wait leaves the one
/// noted as it is while it tries each minute, so one rolled back and
/// forward again takes up the wait it left, an hour at most.
fn wait(paused: &Value, far: bool, tried: u64) -> u64 {
    let before = paused["retry_wait"].as_u64().filter(|_| far);
    let Some(before) = before else {
        return RETRY_MS;
    };
    let served = paused["retry_at"].as_u64().is_some_and(|due| due <= tried);
    let grown = if served {
        before.saturating_mul(2)
    } else {
        before
    };
    grown.clamp(RETRY_MS, RETRY_MOST_MS)
}

/// What a machine out of reach waits on: each try's wait, said once
/// for every such machine a line names.
pub(super) const UNTIL_REACHED: &str = ", tried again each minute, or, once only machines out \
     of reach are left, after twice as long each time, an hour at most";

/// What [`UNTIL_REACHED`] is said as after another machine's part of
/// the same line said it whole.
const AS_REACHED: &str = ", tried again as a machine out of reach is";

/// The id of the stop `paused` records.
fn id_of(paused: &Value) -> String {
    paused["id"].as_str().unwrap_or_default().to_owned()
}

/// How this machine, `host`, took the undo of the stop `id` whose
/// steps in `failed` it couldn't take.
fn here(host: &str, id: &str, failed: Vec<String>) -> Took {
    Took {
        machine: host.to_owned(),
        failed,
        recorded: true,
        reached: true,
        realm: None,
        stop: id.to_owned(),
    }
}

/// What is said of the machines the stop was given to where what is
/// under the stop's name here is no record of it: gone, torn or
/// another stop's. Nothing here asks one anything, at this undo or at
/// a minute's try after it, which reads for the record again, so it
/// says first what has one asked: the stop's record back here,
/// resumed, at which the next try asks the machine to resume and this
/// is told no more. Then it says what ends the hold there by hand,
/// its record resumed there, or dropped by the person's own word where
/// the machine's node keeps its stops and nothing else may write one,
/// which leaves the telling here as it is; where that is done and the
/// record brought back after, the resume is asked there once more.
/// Nothing is told, either, while the record is back standing: no
/// undo is tried then, or, where a resume Joel types couldn't list
/// it, the undo is tried and tells that it reads as standing. Nor is
/// it told while another stop on everything he said here stands, its
/// pause here not yet undone, under which no undo is tried; nor at a
/// minute's look while one of his, not yet undone, can't be read,
/// though a resume he types undoes under that one and this is told.
/// Under a stop on
/// everything with no pause kept here, as one said elsewhere has
/// none, the undo is tried and this is told.
/// Starts refused there before the stop are none of the stop's to let
/// go, and its own are of the realm it was given in
/// (src/pause/stop.sh).
pub(super) const NO_RECORD: &str = "the stop's record here is gone or is none of its own, so \
     nothing here can ask a resume there: what the stop holds there holds on until its \
     record is back here, resumed, which asks one there and ends this telling; resuming \
     it there, or dropping it from here by mycelium [--realm REALM] stops drop -- \
     MACHINE ID, where its node keeps it, and letting go any starts the stop \
     refused there as mycelium starts resume does for their realm, ends the hold there, \
     not this telling";

/// The stop `id`'s own record out of what was `read` under its name,
/// as a listing would take it: by the id it gives, or else its file's
/// name, which is this stop's, and so given that id here, since a
/// machine sent the record names its file by it. Another stop's
/// record under this one's name is none of this stop.
fn own(read: &io::Result<String>, id: &str) -> Option<Value> {
    let mut said: Value = serde_json::from_str(read.as_ref().ok()?).ok()?;
    if let Some(one) = said.get("id").and_then(Value::as_str) {
        return (one == id).then_some(said);
    }
    if let Some(fields) = said.as_object_mut() {
        fields.insert("id".to_owned(), json!(id));
    }
    Some(said)
}

/// What an undo couldn't do where all it couldn't was keep its record.
const UNWRITTEN: &str = "write down what was undone";

/// That a record of what was undone couldn't be written, and `why`.
fn mark_unwritten(why: &str) -> String {
    couldnt(UNWRITTEN, why)
}

/// Whether `step`, one an undo is told it couldn't take, is only that
/// what was undone couldn't be written down: what it undid is undone,
/// so the step holds no agent.
pub(super) fn only_unwritten(step: &str) -> bool {
    step.strip_prefix("couldn't ")
        .is_some_and(|what| what.starts_with(UNWRITTEN))
}

/// What an undo couldn't do where its stop's own record couldn't be
/// read here.
const UNREAD: &str = "read its stop's record, which holds again if it reads as standing";

/// As [`UNREAD`], which it opens with, where the stops' folder didn't
/// list that record either, so a look weighs the folder and not the
/// record ([`resume::Missed::Folder`]).
const UNREAD_UNLISTED: &str = "read its stop's record, which holds again if it reads as \
     standing, in a folder that won't list";

/// The step an undo couldn't take where its stop's own record, which
/// whoever asked couldn't list, reads as standing.
const UNLISTED: &str =
    "its stop's record wasn't listed and reads as standing, so it holds again once listed";

/// Why a machine the stop reached is asked nothing while the stop's
/// record here reads as standing.
const STANDS_HERE: &str = "its stop's record here reads as standing";

/// Why a machine the stop reached is asked nothing while the stop's
/// record here can't be read.
const UNREAD_HERE: &str = "its stop's record here can't be read";

/// What is said of a step no look tries while another stop's record,
/// or its own where its undo read that by name, holds every undo back.
pub(super) const HELD_BACK: &str =
    ", and no look tries again while a stop's record here is unread or reads as standing";

/// What this machine's undo waits on where it couldn't read its
/// stop's record in a folder that listed it: a look that reads it as
/// resumed, or one that finds it taken away, which undoes here and
/// leaves nothing here to ask the machines the stop reached with
/// ([`NO_RECORD`]). Each wait names the look, since a resume typed
/// here tries what is left again whatever a look waits on.
const UNTIL_READ: &str = ", and no look tries again until that record reads as resumed, or is \
     taken away, which undoes what it holds here alone";

/// What a machine the stop reached waits on while the stop's record
/// here can't be read: taken away, it would be asked nothing.
const UNTIL_RESUMED: &str = ", and no look tries again until that record reads as resumed";

/// What this machine's undo waits on whose stop's record wasn't
/// listed: a look reads a record only through its folder's listing,
/// so one that can't list it neither undoes a record resumed nor
/// finds one gone. Once it lists, a record resumed or gone is undone
/// here and one standing holds again, as its step says.
const UNTIL_LISTED: &str = ", and no look tries again until the stops' folder lists";

/// What a machine the stop reached waits on while the stop's record
/// here reads as standing unlisted: found gone once the folder lists,
/// it would be asked nothing.
const UNTIL_LISTED_RESUMED: &str =
    ", and no look tries again until the stops' folder lists and that record reads as resumed";

/// The step of starts a stop refused that aren't let go under a
/// plan that names no mycelium, or names one that isn't there, which
/// reads as none; their realm is said after it where one is named.
/// No step another's words fill opens so: a step that says what a
/// node or a machine answered opens with what couldn't be done.
pub(super) const NO_MYCELIUM: &str = "this machine names no mycelium to let agents start";

/// The step of a machine the stop reached that such a plan leaves
/// unasked, whole.
pub(super) const NO_MYCELIUM_THERE: &str = "this machine names no mycelium to reach it";

/// `opening`, and after it what a step left for want of a mycelium
/// waits on. Each try reads the plan it was given: a resume typed
/// here reads the plan anew, and the daemon reads it once, as it
/// starts, so none of its looks finds one before then.
macro_rules! until_named {
    ($opening:literal) => {
        concat!(
            $opening,
            " until the plan it reads names one that is there: a resume typed here reads \
             the plan anew, the daemon only as it starts"
        )
    };
}

/// What a machine's steps wait on where each is left for want of a
/// mycelium.
const UNTIL_NAMED: &str = until_named!(", and no try finds one");

/// As [`UNTIL_NAMED`], where a step beside them is left for another
/// cause, which a try each minute may yet mend.
const BESIDE_NAMED: &str = until_named!(", tried again each minute, and no try finds a mycelium");

/// What [`UNTIL_NAMED`] and [`BESIDE_NAMED`] are said as after another
/// machine's part of the same line said one of them whole.
const UNTIL_SUCH: &str = ", and no try finds one until such a plan is read";
const BESIDE_SUCH: &str =
    ", tried again each minute, and no try finds a mycelium until such a plan is read";

/// `wait`, one [`waits`] answered, as a line that has said the plan a
/// try must read says it again: the want of a mycelium is one cause
/// for every machine the plan leaves, and its words said whole after
/// each would fill the line with them where a stop reached many. Any
/// other wait is its own machine's and is said whole each time.
pub(super) fn said_again(wait: &'static str) -> &'static str {
    match wait {
        UNTIL_NAMED => UNTIL_SUCH,
        BESIDE_NAMED => BESIDE_SUCH,
        UNTIL_REACHED => AS_REACHED,
        wait => wait,
    }
}

/// Whether `step` is one this machine's plan leaves for want of a
/// mycelium: agents' starts ([`NO_MYCELIUM`]) or a machine the stop
/// reached ([`NO_MYCELIUM_THERE`]).
fn unnamed(step: &str) -> bool {
    let starts = step
        .strip_prefix(NO_MYCELIUM)
        .is_some_and(|realm| realm.is_empty() || realm.starts_with(" in "));
    starts || step == NO_MYCELIUM_THERE
}

/// What a machine's steps `failed`, which a resume couldn't take,
/// wait on, said once after them all, and none where each is tried
/// again as any step is. A stop's record that may stand comes first
/// ([`until`]), since no look tries a step before it reads; then
/// another's, where `held` says one holds every undo back; and only
/// then the want of a mycelium, which holds no undo back
/// ([`may_stand`]) and is said of the steps it leaves alone.
pub(super) fn waits(failed: &[String], held: bool) -> Option<&'static str> {
    if let Some(until) = failed.iter().find_map(|step| until(step)) {
        return Some(until);
    }
    if held {
        return Some(HELD_BACK);
    }
    match failed.iter().filter(|step| unnamed(step)).count() {
        0 if !failed.is_empty() && failed.iter().all(|step| beyond::out_of_reach(step)) => {
            Some(UNTIL_REACHED)
        }
        0 => None,
        all if all == failed.len() => Some(UNTIL_NAMED),
        _ => Some(BESIDE_NAMED),
    }
}

/// What `step`, one an undo is told it couldn't take, waits on where
/// it says its stop's own record couldn't be read or reads as
/// standing, and none for any other step: the stop may stand, so a
/// look that reads it as standing holds again all it names, and no
/// look tries the undo again before what is answered. Each is what
/// the wait needs and not all it may: another stop's record unread
/// holds the undo back as well.
pub(super) fn until(step: &str) -> Option<&'static str> {
    let couldnt = |what: &str| {
        step.strip_prefix("couldn't ")
            .is_some_and(|step| step.starts_with(what))
    };
    match step {
        UNLISTED => Some(UNTIL_LISTED),
        _ if couldnt(UNREAD_UNLISTED) => Some(UNTIL_LISTED),
        _ if couldnt(UNREAD) => Some(UNTIL_READ),
        UNREAD_HERE => Some(UNTIL_RESUMED),
        STANDS_HERE => Some(UNTIL_LISTED_RESUMED),
        _ => None,
    }
}

/// Whether `step` says its stop's own record couldn't be read or
/// reads as standing ([`until`]).
pub(super) fn may_stand(step: &str) -> bool {
    until(step).is_some()
}

/// What of the stop `paused` records went unread among `unread`, as a
/// look and a typed resume's line each weigh it.
pub(super) fn unread_of<'a>(
    paused: &Value,
    unread: &'a resume::Unread,
) -> Option<resume::Missed<'a>> {
    let id = paused["id"].as_str().unwrap_or_default();
    unread.of(&file_of(id))
}

/// Takes each step of the undo of what `paused` records, this machine
/// first, and leaves in `paused` what its record is to say: that all
/// was undone at `at`, or what is left and when it is tried again.
/// It is never all undone while the stop's own record, read here by
/// its name, can't be read or reads as standing, as it does where
/// whoever asked couldn't list it: the stop may stand, and a pause
/// marked undone is held by no look again. That is one more step this
/// machine couldn't take, so the look that reads the record holds
/// again where it stands, and finishes the undo where it is resumed:
/// no machine the stop reached is asked to resume a record that
/// stands, which it would keep as it stands while it let agents'
/// starts go, and each is kept to be asked once it reads as resumed.
/// Nor is one given what is no record of this stop, as another
/// stop's under its name: with the record gone, torn or another's a
/// machine can be asked nothing from here, and is said to need its
/// resume there.
fn steps(
    plan: &Plan,
    state: &Path,
    paused: &mut Value,
    host: &str,
    at: u64,
    runs: &mut dyn Runs,
) -> Vec<Took> {
    let id = id_of(paused);
    let (froze, timers, starts) = (
        names(paused, "froze"),
        names(paused, "timers"),
        names(paused, "starts"),
    );
    // Each once: a stop kept before a plan's machines were told apart
    // may name one twice, and it is still one stop there to undo.
    let kept = paused["machines"].as_array().into_iter().flatten();
    let machines = Reached::once(kept.filter_map(Reached::from_kept));
    let mut failed = Vec::new();
    let frozen = units::settle(plan, runs, "thaw", &froze).map_or_else(Vec::new, |(left, why)| {
        failed.push(couldnt(&format!("thaw {}", named(&left)), &why));
        left
    });
    let timers_left = units::start(plan, runs, &timers).map_or_else(Vec::new, |(left, why)| {
        failed.push(couldnt(
            &format!("start agents' timers {}", named(&left)),
            &why,
        ));
        left
    });
    let starts_left = reach::resume_starts(plan, runs, &starts, &mut failed);
    // What is under the stop's name here decides what each machine
    // below is: asked to resume with the stop's own record, resumed,
    // or asked nothing and kept, said with why none could ask it.
    let read = fs::read_to_string(state.join("stops").join(format!("{}.json", file_of(&id))));
    let said = own(&read, &id);
    let stands = said.as_ref().is_some_and(|said| !resume::ended(said));
    match &read {
        Err(why) if !resume::reads_as_none(why) => {
            // A look reads a record only through its folder's listing.
            let unread = resume::read(&state.join("stops")).1;
            let what = match unread_of(paused, &unread) {
                Some(resume::Missed::Folder(_)) => UNREAD_UNLISTED,
                _ => UNREAD,
            };
            failed.push(couldnt(what, &why.to_string()));
        }
        _ if stands => failed.push(UNLISTED.to_owned()),
        _ => {}
    }
    let unasked = match &read {
        _ if stands => STANDS_HERE,
        Err(why) if !resume::reads_as_none(why) => UNREAD_HERE,
        _ => NO_RECORD,
    };
    let mut took = vec![here(host, &id, failed)];
    let mut machines_left = Vec::new();
    // Whether all this try leaves is machines no link reached.
    let mut far = took[0].failed.is_empty();
    // Each copy of the resume says it was sent as the clock reads, and
    // later than the last copy of this stop noted as sent, which is
    // the stop's own or an earlier try's of this: a node takes it over
    // what it holds whatever the clock here read between them. Every
    // copy of one try says the same, read once before any is put, as
    // a stop's do, so the stamp noted is the try's latest whatever the
    // clock reads between two machines. It is noted once the try has
    // answered, with the rest of what it left, where a stop's is noted
    // first: a try cut off before that starts again from the stamp
    // noted before it, and each is a resume, so the worst a clock
    // stepped back between the two leaves is a resume refused by a
    // node that holds one, and told as left, until a try's stamp
    // reaches the one it holds.
    let later = paused["sent"]
        .as_u64()
        .map_or(0, |sent| sent.saturating_add(1));
    let sent = reach::now_from(runs, at).max(later);
    for machine in &machines {
        let one = match &said {
            Some(said) if !stands => {
                paused["sent"] = json!(sent);
                beyond::elsewhere(plan, runs, machine, said, "resume", at, sent)
            }
            _ => Took {
                machine: machine.machine.clone(),
                failed: vec![unasked.to_owned()],
                recorded: false,
                reached: true,
                realm: machine.realm.clone(),
                stop: id.clone(),
            },
        };
        if one.failed.is_empty() {
            took.push(one);
        } else if one.reached || machine.asked {
            far &= one.failed.iter().all(|step| beyond::out_of_reach(step));
            machines_left.push(machine.kept());
            took.push(one);
        }
        // Otherwise the resume can't have landed there, never run, sent
        // by no link, refused by the machine's node or never started by
        // the client here, and nothing says the stop did, as a stop kept
        // before it was asked can't: there is nothing to undo, so it
        // isn't tried again.
    }
    if took.iter().all(|one| one.failed.is_empty()) {
        paused["undone"] = json!(at);
        paused["retry_at"] = Value::Null;
        paused["retry_wait"] = Value::Null;
    } else {
        paused["froze"] = json!(frozen);
        paused["timers"] = json!(timers_left);
        paused["starts"] = json!(starts_left);
        paused["machines"] = json!(machines_left);
        // A minute from now, each machine asked having answered or
        // been given up on, and not from the resume's own moment, which
        // may come before its stop was sent: one typed while its stop
        // still asked machines waits for that to end. Sent again then,
        // it is a turn or more past its stop's sending on each. Longer
        // than a minute where only machines out of reach are left.
        let now = reach::now_from(runs, at);
        let wait = wait(paused, far, at);
        paused["retry_wait"] = if far { json!(wait) } else { Value::Null };
        paused["retry_at"] = json!(now.saturating_add(wait));
    }
    took
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use serde_json::json;

    use super::{
        Plan, RETRY_MOST_MS, RETRY_MS, Reached, Took, UNTIL_REACHED, Unmarked, beyond, wait, waits,
    };
    use crate::pause::{Runs, System};

    /// A mycelium that reaches no machine, and how often it was asked.
    struct Nowhere(usize);

    impl Runs for Nowhere {
        fn run(&mut self, _: &std::path::Path, _: &[String]) -> Result<String, String> {
            self.0 += 1;
            Err("mycelium: unreached: no link reaches room now (exit status: 69)".to_owned())
        }
    }

    #[test]
    fn a_machines_steps_wait_as_out_of_reach_only_where_each_of_them_is() {
        let far = "couldn't reach it to resume there: no link".to_owned();
        let near = "couldn't resume there: refused".to_owned();
        assert_eq!(
            (
                waits(std::slice::from_ref(&far), false),
                waits(&[far, near], false),
                waits(&[], false)
            ),
            (Some(UNTIL_REACHED), None, None),
            "a machine with a step that answered beside one out of reach is tried \
             each minute, as any step is, and one with no step left waits on nothing"
        );
    }

    #[test]
    fn a_wait_noted_is_read_between_a_minute_and_an_hour_and_grows_at_a_try_once_it_ran_out() {
        let noted = |wait: u64, due: u64| json!({"retry_wait": wait, "retry_at": due});
        assert_eq!(
            [
                wait(&noted(0, 5), true, 5),
                wait(&noted(0, 5), true, 4),
                wait(&noted(120 * RETRY_MS, 5), true, 4),
                wait(&noted(2 * RETRY_MS, 5), true, 5),
                wait(&noted(2 * RETRY_MS, 5), true, 4),
                wait(&noted(2 * RETRY_MS, 5), false, 5),
                wait(&json!({"retry_wait": 2 * RETRY_MS}), true, 5),
                wait(&json!({"retry_at": 5}), true, 5),
            ],
            [
                RETRY_MS,
                RETRY_MS,
                RETRY_MOST_MS,
                4 * RETRY_MS,
                2 * RETRY_MS,
                RETRY_MS,
                2 * RETRY_MS,
                RETRY_MS
            ],
            "a wait noted as nothing is a minute, grown or not, and one past the hour \
             an hour; a wait doubles at a try begun once it ran out and stays at one \
             begun sooner, or where no try is noted as due; with anything else left, \
             or no wait noted, it is the minute"
        );
    }

    #[test]
    fn an_undo_whose_record_cant_be_written_is_tried_each_minute_and_its_wait_starts_over() {
        let state =
            std::env::temp_dir().join(format!("pineapple-undoing-far-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&state);
        std::fs::create_dir_all(state.join("stops")).expect("a folder for the stop");
        let resumed = json!({"id": "stop-all-1", "resumed": {"at": 5, "by": "joel"}});
        std::fs::write(state.join("stops/stop-all-1.json"), resumed.to_string())
            .expect("the stop, resumed");
        // A file where the pause's folder would be takes no record.
        std::fs::write(state.join("paused"), "").expect("a file in the folder's place");
        let plan = Plan {
            mycelium: Some("/mycelium".into()),
            ..Plan::default()
        };
        let record = json!({"id": "stop-all-1", "undone": null, "sent": 1, "machines": [
            {"machine": "room", "realm": null, "asked": true},
        ]});
        let mut runs = Nowhere(0);
        let mut minded = Unmarked::default();

        let mut said = Vec::new();
        let tries: Vec<(bool, usize)> = [0, 1, 2, 3]
            .into_iter()
            .flat_map(|minutes| [minutes * RETRY_MS + 5, minutes * RETRY_MS + 6])
            .skip(1)
            .map(|at| {
                let mut paused = record.clone();
                let tried = minded.undo(&plan, &state, &mut paused, "here", at, &mut runs);
                said.extend(
                    tried
                        .iter()
                        .map(|took| crate::pause::said("resuming", took, None)),
                );
                (tried.is_some(), runs.0)
            })
            .collect();

        assert_eq!(
            tries,
            [
                (true, 1),
                (false, 1),
                (true, 2),
                (false, 2),
                (true, 3),
                (false, 3),
                (true, 4)
            ],
            "an undo that left only a room out of reach, and couldn't be written, is \
             tried again each minute, the writing being a step left here, whatever \
             wait its record would have said"
        );
        let unwritten = said.first().expect("a line for the first try");
        assert!(
            said.iter().all(|line| line == unwritten)
                && unwritten.contains("; here couldn't write down what was undone: ")
                && unwritten.contains(", tried again each minute; room couldn't reach it to")
                && unwritten.ends_with(UNTIL_REACHED),
            "and each try's line says so of the writing, as is true: {said:?}"
        );
        std::fs::remove_file(state.join("paused")).expect("the folder's place is freed");
        let mut paused = record.clone();
        let written = minded.undo(
            &plan,
            &state,
            &mut paused,
            "here",
            4 * RETRY_MS + 6,
            &mut runs,
        );
        assert_eq!(
            (
                written.map(|took| took[0].failed.clone()),
                &paused["retry_wait"]
            ),
            (Some(Vec::new()), &json!(RETRY_MS)),
            "once the record can be written the room's wait starts at the minute, \
             though tries came each minute while it couldn't"
        );
        let _ = std::fs::remove_dir_all(&state);
    }

    #[test]
    fn a_taking_names_its_stop_where_nothing_is_asked_of_any_machine() {
        let state = std::env::temp_dir().join(format!("pineapple-undoing-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&state);
        // Neither path runs a program, so nothing is given long to.
        let mut runs = System {
            limit: Duration::ZERO,
        };
        let plan = Plan::default();
        let mut paused = json!({"id": "stop-all-1", "undone": 5});
        let marking = Unmarked::default().undo(&plan, &state, &mut paused, "here", 6, &mut runs);
        let marked: Vec<(&str, &str)> = marking
            .iter()
            .flatten()
            .map(|one| (one.machine.as_str(), one.stop.as_str()))
            .collect();
        let at = Reached {
            machine: "mac".to_owned(),
            realm: Some("work".to_owned()),
            asked: true,
        };
        let said = json!({"id": "stop-all-2"});
        let unreached = beyond::elsewhere(&plan, &mut runs, &at, &said, "stop", 1, 1);
        assert_eq!(
            (marked, unreached),
            (
                vec![("here", "stop-all-1")],
                Took {
                    machine: "mac".to_owned(),
                    failed: vec!["this machine names no mycelium to reach it".to_owned()],
                    recorded: false,
                    reached: false,
                    realm: Some("work".to_owned()),
                    stop: "stop-all-2".to_owned(),
                }
            ),
            "an undo with only its writing left, and a machine a plan with no mycelium \
             can't reach, are each taken for the stop they were of, by its id, as every \
             other taking is"
        );
        let _ = std::fs::remove_dir_all(&state);
    }
}
