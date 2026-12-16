//! Joel's own stop on everything on a machine its press didn't reach
//! and that takes the stop by a run: asked later by the press's own
//! road, an act of its node and then a run, and noted in the press's
//! record, so the press's resume undoes it there.

use std::fs::{self, File};
use std::os::unix::fs::symlink;
use std::path::{Path, PathBuf};

use pineapple::pause::carry::{AGAIN_MS, Carried, Carrier, Gift, Landed, Looking, unreached};
use pineapple::pause::{self, Plan};
use serde_json::{Value, json};

use super::super::carry::{gave, gave_in, heard, keep};
use super::super::{Machine, asked_with, json, machine, plan, resumed, scratch};
use super::every::{ALL, keeps_at};
use super::pressing::journalled;
use super::{NAME, look, naming, runs_on};

/// The press's record of the stop on everything.
pub(super) fn record(state: &Path) -> Value {
    json(&state.join(format!("paused/{ALL}.json")))
}

/// What each of `gives` says is known of its machine holding the
/// stop though the give failed.
pub(super) fn landed(gives: &[Carried]) -> Vec<Landed> {
    gives.iter().map(|one| one.landed).collect()
}

/// Puts a lock that names itself, which nothing opens, where the
/// press made the pause folder's, and answers where.
pub(super) fn shut(state: &Path) -> PathBuf {
    let lock = state.join("paused/.lock");
    fs::remove_file(&lock).expect("the lock the press made");
    symlink(".lock", &lock).expect("a lock that names itself, which nothing opens");
    lock
}

/// Whether the press's record holds `machine` as asked; nothing where
/// it doesn't name it.
pub(super) fn pressed(state: &Path, machine: &str) -> Option<bool> {
    let named = record(state)["machines"].as_array()?.clone();
    named.iter().find(|one| one["machine"] == machine)?["asked"].as_bool()
}

/// The machines the press's record names as holding the stop.
pub(super) fn holding(state: &Path) -> Vec<String> {
    let held = record(state)["held"]
        .as_array()
        .cloned()
        .unwrap_or_default();
    held.iter()
        .filter_map(|one| one.as_str().map(str::to_owned))
        .collect()
}

/// A stop on everything pressed at `at` with no machine but the Mac
/// listed, and a carrier that has asked nothing yet.
pub(super) fn pressed_alone(state: &Path, at: u64) -> (Machine, Carrier) {
    let mut here = machine();
    pause::stop(&naming(&[]), state, ALL, "here", at, &mut here).expect("stops");
    (here, Carrier::default())
}

#[test]
fn a_machine_a_stop_on_everythings_act_isnt_for_is_asked_it_by_the_presss_road() {
    let state = scratch("node-later-unkept");
    let (mut here, mut carrier) = pressed_alone(&state, 1);
    let named = naming(&["bare", "odd"]);

    let gives = look(&mut carrier, &named, &state, 1_000, &mut here);

    assert_eq!(
        (
            gives,
            (keeps_at(&here, "bare"), keeps_at(&here, "odd")),
            (runs_on(&here, "bare"), runs_on(&here, "odd")),
            (pressed(&state, "bare"), pressed(&state, "odd")),
            holding(&state),
            state.join(format!("carried/{ALL}.json")).exists(),
            unreached(&state, ALL),
        ),
        (
            vec![gave(ALL, "bare", Gift::Stop), gave(ALL, "odd", Gift::Stop)],
            (2, 2),
            (1, 1),
            (Some(true), Some(true)),
            vec!["mac".to_owned(), "bare".to_owned(), "odd".to_owned()],
            false,
            Vec::<String>::new()
        ),
        "a machine whose node keeps no stops, and one that takes no word of this \
         machine's, are each asked by the press's road once the carrier's act said \
         so: the act again and then the run, noted in the press's record as asked \
         and, having answered, as holding the stop beside the Mac the press \
         reached, and in no note of the carrier's: {:?}",
        here.asked
    );
    let run = asked_with(&here, "mycelium run --need machine=bare --");
    assert!(
        run[0].contains("act='stop'\n") && run[0].contains(ALL),
        "the run is the stop's own: {run:?}"
    );

    let again = look(&mut carrier, &named, &state, 1_000 + AGAIN_MS, &mut here);

    assert_eq!(
        (again, keeps_at(&here, "bare"), runs_on(&here, "odd")),
        (vec![], 2, 1),
        "and each, the press's from then on, is asked nothing more"
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn a_machine_known_to_take_a_run_is_asked_a_stop_on_everything_by_the_presss_road() {
    let state = scratch("node-later-taker");
    keep(&state, NAME, &heard("slack:C1:1.000000"));
    let named = naming(&["bare"]);
    let mut here = machine();
    let mut carrier = Carrier::default();
    look(&mut carrier, &named, &state, 1_000, &mut here);
    assert_eq!(
        runs_on(&here, "bare"),
        1,
        "a heard stop is run on the machine whose node keeps no stops, which is \
         then known to take a run"
    );
    pause::stop(&naming(&[]), &state, ALL, "here", 2_000, &mut here).expect("stops");

    let gives = look(&mut carrier, &named, &state, 3_000, &mut here);

    assert_eq!(
        (
            gives,
            keeps_at(&here, "bare"),
            runs_on(&here, "bare"),
            pressed(&state, "bare")
        ),
        (vec![gave(ALL, "bare", Gift::Stop)], 1, 2, Some(true)),
        "the carrier asks its node nothing of its own, and the press's road asks \
         it: the act once, and the run"
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn a_machine_asked_later_is_resumed_by_the_presss_own_resume() {
    let state = scratch("node-later-resumed");
    let (mut here, mut carrier) = pressed_alone(&state, 1);
    let named = naming(&["bare"]);
    look(&mut carrier, &named, &state, 1_000, &mut here);
    resumed(&state, 2_000);

    pause::settle(&named, &state, "here", 2_000, &mut here).expect("settles");

    let runs = asked_with(&here, "mycelium run --need machine=bare --");
    assert_eq!(
        (
            runs.len(),
            runs.last().map(|run| run.contains("act='resume'\n")),
            record(&state)["undone"].as_u64(),
        ),
        (2, Some(true), Some(2_000)),
        "the press's resume runs there as on a machine the press reached, and the \
         pause is undone: {runs:?}"
    );

    let after = look(&mut carrier, &named, &state, 3_000, &mut here);

    assert_eq!(
        (after, runs_on(&here, "bare")),
        (vec![], 2),
        "and the carrier, which noted nothing of it, gives it no resume of its own"
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn a_machine_the_presss_road_never_ran_on_is_asked_again_a_minute_on() {
    let state = scratch("node-later-never-ran");
    let (mut here, mut carrier) = pressed_alone(&state, 1);
    let named = naming(&["bare"]);
    here.unreached = Some("machine=bare");

    let gives = look(&mut carrier, &named, &state, 1_000, &mut here);

    assert_eq!(
        (
            gives.len(),
            gives[0]
                .failed
                .as_deref()
                .map(|why| why.contains("too old")),
            (gives[0].machine.as_str(), gives[0].gift),
            pressed(&state, "bare"),
        ),
        (1, Some(true), ("bare", Gift::Stop), Some(false)),
        "a run mycelium never ran there is told with its cause, and the press's \
         record holds the machine as not asked, nothing having landed: {gives:?}"
    );

    let soon = look(&mut carrier, &named, &state, 2_000, &mut here);

    assert_eq!(
        (soon, runs_on(&here, "bare")),
        (vec![], 1),
        "it isn't asked again within the minute"
    );
    here.unreached = None;

    let gives = look(&mut carrier, &named, &state, 1_000 + AGAIN_MS, &mut here);

    assert_eq!(
        (gives, runs_on(&here, "bare"), pressed(&state, "bare")),
        (vec![gave(ALL, "bare", Gift::Stop)], 2, Some(true)),
        "a minute on, in reach, it takes the stop and is the press's"
    );
    assert_eq!(
        carrier.again_at(("bare", None), Gift::Stop, ALL),
        None,
        "and, having taken something, it waits on nothing"
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn a_machine_the_presss_road_may_have_reached_is_asked_again_until_it_says_it_holds_the_stop() {
    let state = scratch("node-later-dropped");
    let (mut here, mut carrier) = pressed_alone(&state, 1);
    let named = naming(&["bare"]);
    here.dropped = Some("machine=bare");

    let gives = look(&mut carrier, &named, &state, 1_000, &mut here);

    assert_eq!(
        (
            gives
                .iter()
                .map(|one| one.failed.is_some())
                .collect::<Vec<_>>(),
            pressed(&state, "bare"),
            holding(&state),
        ),
        (vec![true], Some(true), vec!["mac".to_owned()]),
        "a run whose link dropped once it began may have landed, so the press's \
         record holds the machine as asked, and its resume is owed there, and \
         names only the Mac as holding the stop, no answer of this one's having \
         said so"
    );
    here.dropped = None;
    let minute = 1_000 + AGAIN_MS;

    let soon = look(&mut carrier, &named, &state, minute - 1, &mut here);

    assert_eq!(
        (soon, runs_on(&here, "bare")),
        (vec![], 1),
        "the daemon that asked it asks nothing more within the minute"
    );

    carrier.keep(&state).expect("the waits are kept");
    let mut restarted = Carrier::kept(&state, minute - 1).expect("the waits kept are read");
    let early = look(&mut restarted, &named, &state, minute - 1, &mut here);

    assert_eq!(
        (early, keeps_at(&here, "bare"), runs_on(&here, "bare")),
        (vec![], 2, 1),
        "a daemon started since takes up the machine's wait as it was kept, and \
         asks it nothing within the minute either, by its node or by a run"
    );

    let restarted = look(&mut restarted, &named, &state, minute, &mut here);

    assert_eq!(
        (restarted, runs_on(&here, "bare"), holding(&state)),
        (
            vec![gave(ALL, "bare", Gift::Stop)],
            2,
            vec!["mac".to_owned(), "bare".to_owned()]
        ),
        "the minute over, that daemon, which knows nothing of the first ask, asks \
         it again, the record being all that says who holds the stop; the machine \
         answers that it does and is named so"
    );

    let after = look(&mut carrier, &named, &state, minute, &mut here);

    assert_eq!(
        (after, runs_on(&here, "bare")),
        (vec![], 2),
        "and the daemon that asked first, its minute over, asks no more of a \
         machine the record names as holding the stop"
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn a_pause_folder_held_by_another_has_no_machine_asked_later_that_look() {
    let state = scratch("node-later-held");
    let (mut here, mut carrier) = pressed_alone(&state, 1);
    let named = naming(&["bare"]);
    let lock = File::open(state.join("paused/.lock")).expect("the pause folder's lock");
    lock.lock()
        .expect("held as by a stop or a resume being typed");

    let gives = look(&mut carrier, &named, &state, 1_000, &mut here);

    assert_eq!(
        (
            gives,
            keeps_at(&here, "bare"),
            runs_on(&here, "bare"),
            pressed(&state, "bare")
        ),
        (vec![], 1, 0, None),
        "while another holds the folder the press's road asks nothing and notes \
         nothing, the carrier's own act having been asked"
    );
    drop(lock);

    let gives = look(&mut carrier, &named, &state, 2_000, &mut here);

    assert_eq!(
        (gives, runs_on(&here, "bare")),
        (vec![gave(ALL, "bare", Gift::Stop)], 1),
        "the next look, the folder free, asks it, having waited on no minute"
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn a_pause_folder_whose_lock_cant_be_opened_is_told_and_no_machine_asked() {
    let state = scratch("node-later-no-lock");
    let (mut here, mut carrier) = pressed_alone(&state, 1);
    let named = naming(&["bare"]);
    let lock = shut(&state);

    let gives = look(&mut carrier, &named, &state, 1_000, &mut here);

    assert_eq!(
        (
            gives.len(),
            gives[0].failed.as_deref().map(|why| {
                why.starts_with("couldn't hold the pause's folder to ask it to stop: ")
            }),
            gives[0].landed,
            runs_on(&here, "bare"),
            pressed(&state, "bare"),
        ),
        (1, Some(true), Landed::No, 0, None),
        "a lock that can't be opened is told, and the machine is asked by no road \
         and noted nowhere, so nothing says it may hold the stop: {gives:?}"
    );
    fs::remove_file(&lock).expect("the lock that names itself");

    let soon = look(&mut carrier, &named, &state, 2_000, &mut here);
    let gives = look(&mut carrier, &named, &state, 1_000 + AGAIN_MS, &mut here);

    assert_eq!(
        (soon, gives, runs_on(&here, "bare")),
        (vec![], vec![gave(ALL, "bare", Gift::Stop)], 1),
        "it waits the minute as after any failure, and is asked once the lock opens"
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn a_lock_that_cant_be_opened_is_told_of_a_machine_asked_before_as_one_that_may_hold_the_stop() {
    let state = scratch("node-later-no-lock-before");
    let (mut here, mut carrier) = pressed_alone(&state, 1);
    let named = naming(&["bare"]);
    here.dropped = Some("machine=bare");
    let dropped = look(&mut carrier, &named, &state, 1_000, &mut here);
    shut(&state);

    let unopened = look(&mut carrier, &named, &state, 1_000 + AGAIN_MS, &mut here);

    assert_eq!(
        (landed(&dropped), landed(&unopened), runs_on(&here, "bare")),
        (vec![Landed::MayThis], vec![Landed::MayBefore], 1),
        "a run whose link dropped once it began may have landed, which its own \
         line says, and leaves the machine named as asked, so a look that can't so \
         much as open the lock, and asks it nothing, tells of it as a machine that \
         may hold the stop still, from the ask before and not from this one"
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn a_stop_on_everything_resumed_is_asked_later_of_no_machine() {
    let state = scratch("node-later-not-standing");
    keep(&state, NAME, &heard("slack:C1:1.000000"));
    let named = naming(&["bare"]);
    let mut here = machine();
    let mut carrier = Carrier::default();
    look(&mut carrier, &named, &state, 1_000, &mut here);
    pause::stop(&naming(&[]), &state, ALL, "here", 2_000, &mut here).expect("stops");
    let said = state.join(format!("stops/{ALL}.json"));
    let mut ended = json(&said);
    ended["resumed"] = json!({"at": 2_500, "by": "joel"});
    fs::write(&said, ended.to_string()).expect("the stop alone kept as resumed");

    let gives = look(&mut carrier, &named, &state, 3_000, &mut here);

    assert_eq!(
        (gives, runs_on(&here, "bare"), pressed(&state, "bare")),
        (vec![], 1, None),
        "with the heard stop standing the machine is listed still, and known to \
         take a run, but a stop on everything that stands no longer is asked of it \
         by no road"
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn a_stop_on_everything_whose_pause_is_undone_is_asked_later_of_no_machine() {
    let state = scratch("node-later-undone");
    let (mut here, mut carrier) = pressed_alone(&state, 1);
    let mut undone = record(&state);
    undone["undone"] = json!(5);
    let kept = state.join(format!("paused/{ALL}.json"));
    fs::write(&kept, undone.to_string()).expect("a pause kept as undone");

    let gives = look(&mut carrier, &naming(&["bare"]), &state, 1_000, &mut here);

    let left: Vec<(String, bool)> = carrier
        .take_left_out()
        .into_iter()
        .map(|left| (left.machine, left.road))
        .collect();
    assert_eq!(
        (gives, keeps_at(&here, "bare"), runs_on(&here, "bare"), left),
        (
            vec![],
            1,
            0,
            vec![("bare".to_owned(), false), ("mac".to_owned(), false)]
        ),
        "a pause already undone has no resume left to undo a stop asked now, so \
         none is asked by its road, and each machine left out is told that nothing \
         here asks it: the one listed since, and the Mac, which the undone press \
         named as held and whose node is asked as any other's by now"
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn a_machine_that_cant_be_noted_as_asked_is_asked_nothing() {
    let state = scratch("node-later-unnoted-before");
    let (mut here, mut carrier) = pressed_alone(&state, 1);
    let named = naming(&["bare"]);
    let staged = state.join(format!("paused/{ALL}.new"));
    fs::create_dir(&staged).expect("a folder where the record is staged");

    let gives = look(&mut carrier, &named, &state, 1_000, &mut here);

    assert_eq!(
        (
            gives.len(),
            gives[0].failed.as_deref().map(|why| {
                why.starts_with("couldn't note that it is asked, so it wasn't asked to stop: ")
            }),
            gives[0].landed,
            (keeps_at(&here, "bare"), runs_on(&here, "bare")),
            pressed(&state, "bare"),
        ),
        (1, Some(true), Landed::No, (1, 0), None),
        "a machine the press's record can't name as asked is asked by no road, \
         since no resume would undo it there, and that is told, with nothing to \
         say it may hold the stop: {gives:?}"
    );
    fs::remove_dir(&staged).expect("the record can be staged again");

    let gives = look(&mut carrier, &named, &state, 1_000 + AGAIN_MS, &mut here);

    assert_eq!(
        (gives, runs_on(&here, "bare")),
        (vec![gave(ALL, "bare", Gift::Stop)], 1),
        "a minute on, the record written, it is asked"
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn a_machine_whose_taking_cant_be_noted_is_told_and_asked_again() {
    let state = scratch("node-later-unnoted-after");
    let (mut here, mut carrier) = pressed_alone(&state, 1);
    // The fake puts a folder in the record's way as a machine whose
    // name begins as the Mac's is run on.
    let named = naming(&["macbook"]);
    let staged = state.join(format!("paused/{ALL}.new"));
    here.block = Some(staged.clone());

    let gives = look(&mut carrier, &named, &state, 1_000, &mut here);

    assert_eq!(
        (
            gives.len(),
            gives[0].failed.as_deref().map(|why| {
                why.starts_with("couldn't note how it took the stop, so it stays named as asked")
            }),
            gives[0].landed,
            runs_on(&here, "macbook"),
            pressed(&state, "macbook"),
            unreached(&state, ALL),
        ),
        (
            1,
            Some(true),
            Landed::Now,
            1,
            Some(true),
            vec!["macbook".to_owned()]
        ),
        "a machine that took the stop, where that couldn't be noted after, stays \
         noted as asked from before its run, and that is told of it as a machine \
         given the stop, though Joel's row, which goes by the record, names it \
         still as one whose agents may not have stopped: {gives:?}"
    );
    here.block = None;
    fs::remove_dir(&staged).expect("the record can be staged again");

    let gives = look(&mut carrier, &named, &state, 1_000 + AGAIN_MS, &mut here);

    assert_eq!(
        (gives, runs_on(&here, "macbook")),
        (vec![gave(ALL, "macbook", Gift::Stop)], 2),
        "a minute on it is asked again and noted"
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn an_ask_that_never_ran_is_told_of_a_machine_nothing_says_holds_the_stop() {
    let state = scratch("node-later-never-ran-told");
    let (mut here, mut carrier) = pressed_alone(&state, 1);
    let named = naming(&["bare"]);
    here.unreached = Some("machine=bare");

    let looks = [1_000, 1_000 + AGAIN_MS].map(|at| {
        let gives = look(&mut carrier, &named, &state, at, &mut here);
        (landed(&gives), pressed(&state, "bare"))
    });

    assert_eq!(
        looks,
        [
            (vec![Landed::No], Some(false)),
            (vec![Landed::No], Some(false))
        ],
        "a run mycelium says never ran is read as one that can't have landed, a \
         reading and no certainty, so it is told as one that couldn't be given \
         the stop and no more, and is kept as not asked: the ask a minute on, \
         failing the same way, finds no ask before it to say the machine may hold \
         the stop from"
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn a_machine_whose_run_failed_unnoted_too_is_told_as_one_that_may_hold_the_stop() {
    let state = scratch("node-later-unnoted-failed");
    let (mut here, mut carrier) = pressed_alone(&state, 1);
    let named = naming(&["macbook"]);
    // Its run's link drops once it began, and the fake puts a folder
    // in the record's way as it is run on.
    here.dropped = Some("machine=macbook");
    here.block = Some(state.join(format!("paused/{ALL}.new")));

    let gives = look(&mut carrier, &named, &state, 1_000, &mut here);

    assert_eq!(
        gives.len(),
        1,
        "the one machine asked is told of: {gives:?}"
    );
    let why = gives[0].failed.clone().unwrap_or_default();
    assert_eq!(
        (
            why.starts_with("couldn't stop there: mycelium: the node hung up"),
            why.contains("; couldn't note how it took the stop, so it stays named as asked"),
            gives[0].landed,
            runs_on(&here, "macbook"),
            pressed(&state, "macbook"),
        ),
        (true, true, Landed::MayThis, 1, Some(true)),
        "a machine whose run failed once it began, where that couldn't be noted \
         either, is told as one that couldn't be given the stop and may hold it \
         from that run, never as one given it, with both, its run's failure \
         first: {gives:?}"
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn a_machine_given_the_stop_unnoted_is_journalled_so_and_then_as_one_that_may_hold_it() {
    let state = scratch("node-later-unnoted-journal");
    let (mut here, _) = pressed_alone(&state, 1);
    let named = naming(&["macbook"]);
    let mut looking = Looking::default();
    // The folder the fake puts in the record's way stays there, so the
    // look a minute on can't so much as name the machine as asked.
    here.block = Some(state.join(format!("paused/{ALL}.new")));

    let looks =
        [1_000, 1_000 + AGAIN_MS].map(|at| journalled(&mut looking, &named, &state, at, &mut here));

    let opens = [
        format!(
            "<4>gave macbook the stop {ALL}, yet it is asked again in a minute, told again \
             hourly while its note fails the same way: couldn't note how it took the stop, \
             so it stays named as asked, which a resume undoes: "
        ),
        format!(
            "<4>couldn't give macbook the stop {ALL}, which it may hold from an ask \
             before, tried again in a minute, told again hourly while it fails the same \
             way: \
             couldn't note that it is asked, so it wasn't asked to stop: "
        ),
    ];
    let told = [0, 1].map(|nth| {
        let of_gives = |line: &&String| line.starts_with("<4>");
        let gives: Vec<&String> = looks[nth].iter().filter(of_gives).collect();
        gives.len() == 1 && gives[0].starts_with(&opens[nth])
    });
    assert_eq!(
        (told, runs_on(&here, "macbook")),
        ([true, true], 1),
        "the journal says the machine was given the stop, its note failing, and a \
         minute on, the record still not to be written and the machine asked \
         nothing, that it may hold the stop from the ask before: {looks:#?}"
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn a_run_that_lands_unnoted_ends_the_longer_wait_its_failing_runs_set() {
    let state = scratch("node-later-unnoted-slow");
    let (mut here, mut carrier) = pressed_alone(&state, 1);
    let named = naming(&["macbook"]);
    let minute = |nth: u64| 1_000 + nth * AGAIN_MS;
    let wait = |carrier: &Carrier| carrier.again_in(("macbook", None), Gift::Stop, ALL);
    here.refusing = Some("run --need machine=macbook");
    for nth in [0, 1] {
        look(&mut carrier, &named, &state, minute(nth), &mut here);
    }
    let grown = wait(&carrier);
    // Its run lands, and the fake puts a folder in the record's way.
    here.refusing = None;
    let staged = state.join(format!("paused/{ALL}.new"));
    here.block = Some(staged.clone());
    let unnoted = look(&mut carrier, &named, &state, minute(3), &mut here);
    here.block = None;
    fs::remove_dir(&staged).expect("the record can be staged again");
    // A run that never ran, so only the record says it may hold it.
    here.refusing = None;
    here.unreached = Some("machine=macbook");
    let failed = look(&mut carrier, &named, &state, minute(4), &mut here);

    assert_eq!(
        (grown, landed(&unnoted), landed(&failed), wait(&carrier)),
        (
            Some(2 * AGAIN_MS),
            vec![Landed::Now],
            vec![Landed::MayBefore],
            Some(AGAIN_MS)
        ),
        "a run that landed, though unnoted, ends the wait its failing runs had \
         grown, so one that fails after waits the minute afresh, and is told of a \
         machine that may hold the stop from the ask before"
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn a_copy_asked_later_is_sent_no_sooner_than_the_presss_latest() {
    let state = scratch("node-later-sent");
    let mut here = machine();
    here.clock = Some(9_000);
    pause::stop(&naming(&[]), &state, ALL, "here", 1, &mut here).expect("stops");
    let pressed_at = record(&state)["sent"].as_u64();
    // The clock here has stepped back since the press.
    here.clock = Some(100);

    look(
        &mut Carrier::default(),
        &naming(&["bare"]),
        &state,
        100,
        &mut here,
    );

    let asks = asked_with(&here, "mycelium stops keep -- bare ");
    let sent = |ask: &String| {
        let (_, copy) = ask.split_once(" bare ")?;
        serde_json::from_str::<Value>(copy).ok()?["sent"].as_u64()
    };
    assert_eq!(
        (
            asks.len(),
            pressed_at.is_some_and(|at| at >= 9_000),
            asks.last().and_then(sent),
            record(&state)["sent"].as_u64(),
        ),
        (2, true, pressed_at, pressed_at),
        "the road's copy says it was sent when the press's latest was, though the \
         clock reads sooner, and the record's stamp stays where it was: {asks:?}"
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn a_machine_listed_in_a_realm_is_asked_later_in_that_realm() {
    let state = scratch("node-later-realm");
    let (mut here, mut carrier) = pressed_alone(&state, 1);
    let realms = Plan {
        machines: vec![],
        realms: vec!["work".to_owned(), "personal".to_owned()],
        ..plan()
    };

    let gives = look(&mut carrier, &realms, &state, 1_000, &mut here);

    let runs = asked_with(
        &here,
        "mycelium run --realm personal --need machine=builder --",
    );
    let named = record(&state)["machines"].clone();
    let builder = named
        .as_array()
        .and_then(|named| named.iter().find(|one| one["machine"] == "builder"));
    assert_eq!(
        (
            gives,
            runs.len(),
            builder.map(|one| (&one["realm"], &one["asked"])),
        ),
        (
            vec![
                gave_in(ALL, "mac", "work", Gift::Stop),
                gave_in(ALL, "builder", "personal", Gift::Stop)
            ],
            1,
            Some((&json!("personal"), &json!(true)))
        ),
        "a machine listed in one realm is run in it, and the press's record names \
         it with that realm, where its resume asks it; and the Mac, which the \
         press stopped before it was listed in any realm, is asked in the one \
         it is listed in now, though the record names it as holding the stop: {:?}",
        here.asked
    );
    let _ = fs::remove_dir_all(&state);
}
