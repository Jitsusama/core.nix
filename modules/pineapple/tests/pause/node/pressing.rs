//! Joel's stop on everything while its press or its resume is under
//! way, which holds the pause folder's lock: a look leaves it alone
//! until the lock is let go, so its copy never lands on a room ahead
//! of the press's own, and gives any other stop meanwhile. And a press
//! cut off before it noted whom it reached, which leaves each machine
//! to the carrier, one that found no other machine to ask, and a stop
//! resumed while a look that read it standing is under way.

use std::fs;
use std::path::Path;

use pineapple::pause::carry::{Carrier, Gift};
use pineapple::pause::{self, Runs};
use serde_json::json;

use super::super::ahead::Peeking;
use super::super::carry::{gave, heard, keep};
use super::super::locked::held;
use super::super::{Machine, json as read, machine, resumed, scratch};
use super::every::{ALL, at_room, keeps_at};
use super::{NAME, look, naming};

/// What mycelium answers of who runs sessions where only this machine
/// does.
pub(super) const ONLY_HERE: &str =
    r#"{"Ok":{"Sessions":[{"id":"a","machine":"here","state":"busy"}]}}"#;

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
        (
            vec![gave(ALL, "room", Gift::Stop), gave(ALL, "mac", Gift::Stop)],
            Some((true, 5_001))
        ),
        "once it is let go, a press cut off before it noted whom it reached leaves \
         the room, which it names only as asked, to the carrier, whose copy is sent \
         after the press's own, and the Mac, which it names as holding nothing, to \
         its own road"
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
             is given the stop only by a look that finds no stop or resume under \
             way, one that takes the stop by a run only once that can be noted: "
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
