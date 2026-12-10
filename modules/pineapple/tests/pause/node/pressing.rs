//! Joel's stop on everything while its press or its resume is under
//! way, which holds the pause folder's lock: a look leaves it alone
//! until the lock is let go, so its copy never lands on a room ahead
//! of the press's own, and gives any other stop meanwhile. And a press
//! cut off before it noted whom it reached, which leaves each machine
//! to the carrier, one that found no other machine to ask, and a stop
//! resumed while a look that read it standing is under way. And what
//! is told of a stop, or a resume, that a held lock keeps every look
//! from for a minute on end.

use std::fs;
use std::path::Path;

use pineapple::pause::carry::{AGAIN_MS, Carrier, Gift, Looking, PassedOver};
use pineapple::pause::{self, Plan, Runs};
use serde_json::json;

use super::super::ahead::Peeking;
use super::super::carry::{gave, heard, keep};
use super::super::locked::held;
use super::super::{FORKS, Machine, json as read, machine, resumed, scratch};
use super::every::{ALL, at_room, keeps_at};
use super::{NAME, look, naming};

/// What mycelium answers of who runs sessions where only this machine
/// does.
const ONLY_HERE: &str = r#"{"Ok":{"Sessions":[{"id":"a","machine":"here","state":"busy"}]}}"#;

/// What a case does to the machine, or beside it, as it is asked.
type Then<'a> = Box<dyn FnOnce(&mut Machine) + 'a>;

/// How a case moves the stop's record under a state folder.
type Moved = Box<dyn Fn(&Path)>;

/// The fake machine, doing `then` once, as it is first asked what
/// holds `at` and before that is answered.
struct Meanwhile<'a> {
    machine: Machine,
    at: &'static str,
    then: Option<Then<'a>>,
}

impl Meanwhile<'_> {
    /// The machine after all that was asked of it, what it was to do
    /// meanwhile let go.
    fn after(self) -> Machine {
        self.machine
    }
}

impl Runs for Meanwhile<'_> {
    fn run(&mut self, program: &Path, args: &[String]) -> Result<String, String> {
        let asked = format!("{} {}", program.to_string_lossy(), args.join(" "));
        if asked.contains(self.at)
            && let Some(then) = self.then.take()
        {
            then(&mut self.machine);
        }
        self.machine.run(program, args)
    }

    fn now_ms(&self) -> Option<u64> {
        self.machine.now_ms()
    }
}

/// A stop on everything under `state` as its press leaves it between
/// its first note and its last, with its copies stamped at `sent`: the
/// record kept, and the pause's record naming the room as asked and
/// no machine as holding the stop.
fn pressed_so_far(state: &Path, sent: u64) {
    keep(state, ALL, &pause::record(ALL, "here", 1));
    fs::create_dir_all(state.join("paused")).expect("the pause folder");
    let noted = json!({
        "machines": [{"machine": "room", "realm": null, "asked": true}],
        "sent": sent,
    });
    fs::write(state.join(format!("paused/{ALL}.json")), noted.to_string())
        .expect("the pause's record");
}

#[test]
fn a_stop_on_everything_is_left_to_its_press_until_the_pause_folder_is_let_go() {
    let state = scratch("node-pressing-held");
    pressed_so_far(&state, 5_000);
    keep(&state, NAME, &heard("slack:C1:1.000000"));
    let named = naming(&["room"]);
    let mut here = machine();
    let mut carrier = Carrier::default();
    let pressing = held(&state);

    let gives = look(&mut carrier, &named, &state, 1_000, &mut here);

    assert_eq!(
        (gives, keeps_at(&here, "room")),
        (
            vec![
                gave(NAME, "room", Gift::Stop),
                gave(NAME, "mac", Gift::Stop)
            ],
            0
        ),
        "while the pause folder is held each machine is given the heard stop, and \
         the room is asked nothing of the stop on everything, whose press may yet \
         ask it"
    );
    pressing.unlock().expect("let go");

    let gives = look(&mut carrier, &named, &state, 2_000, &mut here);

    assert_eq!(
        (gives, at_room(&here)),
        (vec![gave(ALL, "room", Gift::Stop)], Some((true, 5_001))),
        "once it is let go, a press cut off before it noted whom it reached leaves \
         the room, which it names only as asked, to the carrier, whose copy is sent \
         after the press's own"
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn a_stop_on_everything_whose_press_noted_whom_it_reached_is_given_through_any_holder() {
    let state = scratch("node-pressing-tended");
    let mut here = machine();
    pause::stop(&naming(&[]), &state, ALL, "here", 1, &mut here).expect("stops");
    let named = naming(&["room"]);
    let mut carrier = Carrier::default();
    let _tending = held(&state);

    let gives = look(&mut carrier, &named, &state, 1_000, &mut here);

    assert_eq!(
        gives,
        vec![gave(ALL, "room", Gift::Stop)],
        "a press that noted whom it reached has ended, so a room listed since is \
         given the stop though the pause folder is held, as the daemon's own look \
         holds it every few seconds"
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn a_stop_on_everythings_resume_is_left_to_the_undo_until_the_pause_folder_is_let_go() {
    let state = scratch("node-pressing-undone");
    let mut here = machine();
    pause::stop(&naming(&[]), &state, ALL, "here", 1, &mut here).expect("stops");
    let named = naming(&["room"]);
    let mut carrier = Carrier::default();
    look(&mut carrier, &named, &state, 1_000, &mut here);
    resumed(&state, 2_000);
    let undoing = held(&state);

    let gives = look(&mut carrier, &named, &state, 3_000, &mut here);

    assert_eq!(
        (gives, at_room(&here)),
        (vec![], Some((true, 1_000))),
        "while the pause folder is held, as a resume typed holds it to ask each \
         machine, the room is given no resume by the carrier"
    );
    undoing.unlock().expect("let go");

    let gives = look(&mut carrier, &named, &state, 4_000, &mut here);

    assert_eq!(
        (gives, at_room(&here)),
        (vec![gave(ALL, "room", Gift::Resume)], Some((false, 4_000))),
        "and is given it at the first look after"
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn a_look_while_the_press_asks_a_room_gives_it_no_copy_ahead_of_the_presss_own() {
    let state = scratch("node-pressing-within");
    let named = naming(&["room"]);
    let mut looked = None;
    let mut here = Meanwhile {
        machine: machine(),
        at: "mycelium stops keep -- room ",
        then: Some(Box::new(|machine| {
            looked = Some(look(
                &mut Carrier::default(),
                &named,
                &state,
                9_000,
                machine,
            ));
        })),
    };

    let took = pause::stop(&named, &state, ALL, "here", 1, &mut here).expect("stops");

    let here = here.after();
    let failed: Vec<&String> = took.iter().flat_map(|one| &one.failed).collect();
    assert_eq!(
        (looked, keeps_at(&here, "room"), failed),
        (Some(vec![]), 1, vec![]),
        "a look that lands as the press asks the room finds the pause folder held \
         by the press itself and no note yet of whom it reached, so it gives the \
         room nothing, and the press's own copy is the one asked and is kept"
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn a_stop_on_everything_whose_press_found_no_other_machine_is_given_through_any_holder() {
    let state = scratch("node-pressing-alone");
    let mut here = machine();
    here.says.insert("sessions", vec![ONLY_HERE.to_owned()]);
    pause::stop(&naming(&[]), &state, ALL, "here", 1, &mut here).expect("stops");
    let noted = read(&state.join(format!("paused/{ALL}.json")));
    let named = naming(&["room"]);
    let _tending = held(&state);

    let gives = look(&mut Carrier::default(), &named, &state, 1_000, &mut here);

    assert_eq!(
        (noted["held"].clone(), gives),
        (json!([]), vec![gave(ALL, "room", Gift::Stop)]),
        "a press that found no other machine to ask notes that it reached none, so \
         a room listed since is given the stop though the pause folder is held"
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn a_stop_on_everything_whose_press_couldnt_note_it_found_no_machine_waits_on_a_holder() {
    let state = scratch("node-pressing-alone-unnoted");
    let mut machine = machine();
    machine.says.insert("sessions", vec![ONLY_HERE.to_owned()]);
    let mut here = Peeking {
        machine,
        record: state.join(format!("paused/{ALL}.json")),
        held: Vec::new(),
        blocked_at: Some("mycelium sessions"),
        cleared_at: None,
    };
    let took = pause::stop(&naming(&[]), &state, ALL, "here", 1, &mut here).expect("stops");
    let failed: Vec<&String> = took.iter().flat_map(|one| &one.failed).collect();
    assert!(
        failed.last().is_some_and(|last| last.starts_with(
            "couldn't note that it asked no other machine, so one listed after this \
             whose own node keeps its stops is given the stop only by a look that \
             finds no stop or resume under way: "
        )),
        "a press that couldn't note it reached no machine says what that leaves, \
         after what it says of the starts it couldn't note: {failed:?}"
    );
    let (mut here, named) = (here.machine, naming(&["room"]));
    let mut carrier = Carrier::default();
    let tending = held(&state);

    let gives = look(&mut carrier, &named, &state, 1_000, &mut here);

    assert_eq!(
        gives,
        vec![],
        "with no note of whom its press reached, the stop is left alone while the \
         pause folder is held"
    );
    tending.unlock().expect("let go");

    let gives = look(&mut carrier, &named, &state, 2_000, &mut here);

    assert_eq!(
        gives,
        vec![gave(ALL, "room", Gift::Stop)],
        "and is given the room at the first look that finds it free"
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn a_stop_on_everything_that_stands_no_longer_at_its_turn_is_left_to_the_next_look() {
    let record = |state: &Path| state.join(format!("stops/{ALL}.json"));
    let moves: [(&str, &str, Moved); 2] = [
        (
            "node-pressing-moved-resumed",
            "resumed",
            Box::new(|state| resumed(state, 2_000)),
        ),
        (
            "node-pressing-moved-gone",
            "taken away",
            Box::new(move |state| fs::remove_file(record(state)).expect("taken away")),
        ),
    ];
    for (name, how, moved) in moves {
        let state = scratch(name);
        let mut here = machine();
        pause::stop(&naming(&[]), &state, ALL, "here", 1, &mut here).expect("stops");
        let named = naming(&["room"]);
        let mut carrier = Carrier::default();
        let mut here = Meanwhile {
            machine: here,
            at: "mycelium sessions",
            then: Some(Box::new(|_| moved(&state))),
        };

        let (gives, listing) = carrier.carry(&named, &state, "here", 3_000, &mut here);

        let mut here = here.after();
        assert_eq!(
            (gives, listing, keeps_at(&here, "room")),
            (vec![], vec![], 0),
            "a look that read the stop as standing gives the room no standing copy \
             of one {how} while it listed who runs sessions"
        );

        let gives = look(&mut carrier, &named, &state, 4_000, &mut here);

        assert_eq!(
            (gives, keeps_at(&here, "room")),
            (vec![], 0),
            "and the next look reads it {how}, which is owed to no machine it was \
             never given to"
        );
        let _ = fs::remove_dir_all(&state);
    }
}

/// The stop on everything as left alone for a minute, owed `gift`.
fn passed_over(gift: Gift) -> PassedOver {
    PassedOver {
        name: ALL.to_owned(),
        gift,
    }
}

#[test]
fn a_stop_on_everything_no_look_finds_free_for_a_minute_is_told_of_once_until_one_does() {
    let state = scratch("node-pressing-passed");
    pressed_so_far(&state, 5_000);
    let named = naming(&["room"]);
    let mut here = machine();
    let mut carrier = Carrier::default();
    let holder = held(&state);
    let mut told = Vec::new();

    for at in [1_000, 999 + AGAIN_MS, 1_000 + AGAIN_MS, 6_000 + AGAIN_MS] {
        look(&mut carrier, &named, &state, at, &mut here);
        told.push(carrier.take_passed_over());
    }

    assert_eq!(
        (told, keeps_at(&here, "room")),
        (
            vec![vec![], vec![], vec![passed_over(Gift::Stop)], vec![]],
            0
        ),
        "a stop whose press noted no machine as holding it, left alone at every \
         look while the pause folder is held, is kept for the journal once a minute \
         of looks has left it, and not again at the look after"
    );
    holder.unlock().expect("let go");
    let gives = look(&mut carrier, &named, &state, 7_000 + AGAIN_MS, &mut here);
    let _holder = held(&state);
    let mut told = Vec::new();

    for at in [8_000 + AGAIN_MS, 8_000 + 2 * AGAIN_MS] {
        look(&mut carrier, &named, &state, at, &mut here);
        told.push(carrier.take_passed_over());
    }

    assert_eq!(
        (gives, told),
        (
            vec![gave(ALL, "room", Gift::Stop)],
            vec![vec![], vec![passed_over(Gift::Stop)]]
        ),
        "a look that finds the pause folder free gives the stop and ends the count, \
         so one held again after it is told of a minute on, though within the hour"
    );
    let _ = fs::remove_dir_all(&state);
}

/// What a look of the daemon's from this machine at `at` journals,
/// asking the pause folder's lock as it does.
fn journalled(
    looking: &mut Looking,
    named: &Plan,
    state: &Path,
    at: u64,
    here: &mut Machine,
) -> Vec<String> {
    let _held = FORKS
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    let mut lines = Vec::new();
    looking.look(named, state, "here", at, here, &mut |line| {
        lines.push(line);
    });
    lines
}

#[test]
fn a_resume_no_look_finds_free_for_a_minute_is_journalled_as_a_warning() {
    let state = scratch("node-pressing-passed-resume");
    let mut here = machine();
    pause::stop(&naming(&[]), &state, ALL, "here", 1, &mut here).expect("stops");
    let named = naming(&["room"]);
    let mut looking = Looking::default();
    let given = journalled(&mut looking, &named, &state, 1_000, &mut here);
    resumed(&state, 2_000);
    let _undoing = held(&state);

    let at_once = journalled(&mut looking, &named, &state, 3_000, &mut here);
    let a_minute_on = journalled(&mut looking, &named, &state, 3_000 + AGAIN_MS, &mut here);

    assert_eq!(
        (given, at_once, a_minute_on, at_room(&here)),
        (
            vec![format!("gave room the stop {ALL}")],
            vec![],
            vec![format!(
                "<4>left the resume of {ALL} alone at every look for a minute and more, \
                 the pause folder's lock being held as a stop or a resume under way \
                 holds it: each machine given the stop from here stays stopped until a \
                 look finds the lock free, told again hourly until one does"
            )],
            Some((true, 1_000))
        ),
        "a resume the carrier owes a room, left alone for a minute while the pause \
         folder is held, is journalled as a warning that the room stays stopped"
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn a_reader_of_the_pause_folders_lock_keeps_no_resume_from_a_room() {
    let state = scratch("node-pressing-read");
    let mut here = machine();
    pause::stop(&naming(&[]), &state, ALL, "here", 1, &mut here).expect("stops");
    let named = naming(&["room"]);
    let mut carrier = Carrier::default();
    look(&mut carrier, &named, &state, 1_000, &mut here);
    resumed(&state, 2_000);
    let reader = fs::File::open(state.join("paused/.lock")).expect("the lock opens to read");
    reader.lock_shared().expect("held as a reader holds it");

    let gives = look(&mut carrier, &named, &state, 3_000, &mut here);

    assert_eq!(
        gives,
        vec![gave(ALL, "room", Gift::Resume)],
        "the lock is asked as a reader asks it, so another reader holding it, as \
         another look of this kind would, is no stop or resume under way"
    );
    let _ = fs::remove_dir_all(&state);
}
