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

use pineapple::pause::carry::{AGAIN_MOST_MS, AGAIN_MS, Carrier, Gift, Looking, PassedOver};
use pineapple::pause::{self, Plan, Runs};
use serde_json::json;

use super::super::ahead::Peeking;
use super::super::carry::{gave, heard, keep};
use super::super::locked::held;
use super::super::realms::NO_LINKS;
use super::super::{FORKS, Machine, json as read, machine, resumed, scratch};
use super::every::{ALL, at_room, keeps_at};
use super::{NAME, look, naming};

/// The name a second stop on everything is kept under here.
const AGAIN: &str = "stop-all-2";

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
fn a_stop_on_everything_no_look_finds_free_for_a_minute_is_told_of_once() {
    let state = scratch("node-pressing-passed");
    pressed_so_far(&state, 5_000);
    let named = naming(&["room"]);
    let mut here = machine();
    let mut carrier = Carrier::default();
    let _holder = held(&state);
    let mut told = Vec::new();

    for at in [
        1_000,
        31_000,
        999 + AGAIN_MS,
        1_000 + AGAIN_MS,
        6_000 + AGAIN_MS,
    ] {
        look(&mut carrier, &named, &state, at, &mut here);
        told.push(carrier.take_passed_over());
    }

    assert_eq!(
        (told, keeps_at(&here, "room")),
        (
            vec![
                vec![],
                vec![],
                vec![],
                vec![passed_over(Gift::Stop)],
                vec![]
            ],
            0
        ),
        "a stop whose press noted no machine as holding it, left alone at every \
         look while the pause folder is held and the room lacks it, is kept for the \
         journal once a minute of looks has left it, and not again at the look after"
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn a_stop_each_listed_machine_holds_or_was_left_out_of_is_untold_while_the_lock_is_held() {
    let state = scratch("node-pressing-passed-held");
    keep(&state, ALL, &pause::record(ALL, "mac", 1));
    let named = naming(&["room"]);
    let mut here = machine();
    let mut carrier = Carrier::default();
    let gives = look(&mut carrier, &named, &state, 1_000, &mut here);
    let _holder = held(&state);
    let mut told = Vec::new();

    for at in [2_000, 32_000, 62_000, 92_000] {
        look(&mut carrier, &named, &state, at, &mut here);
        told.extend(carrier.take_passed_over());
    }

    assert_eq!(
        (gives, told),
        (vec![gave(ALL, "room", Gift::Stop)], vec![]),
        "a stop pressed elsewhere, which no press here notes, is owed to no machine \
         once each listed is noted as holding it or was left out within the hour, \
         so looks that leave it alone under a held lock tell nothing"
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn a_look_that_finds_the_lock_free_begins_the_minute_of_a_stop_still_owed_again() {
    let state = scratch("node-pressing-passed-free");
    pressed_so_far(&state, 5_000);
    let named = naming(&["room"]);
    let mut here = machine();
    here.unreached = Some(NO_LINKS);
    let mut carrier = Carrier::default();
    let holder = held(&state);
    look(&mut carrier, &named, &state, 1_000, &mut here);
    look(&mut carrier, &named, &state, 31_000, &mut here);
    holder.unlock().expect("let go");

    let gives = look(&mut carrier, &named, &state, 45_000, &mut here);

    let _holder = held(&state);
    let mut told = Vec::new();
    for at in [1_000 + AGAIN_MS, 31_000 + AGAIN_MS] {
        look(&mut carrier, &named, &state, at, &mut here);
        told.extend(carrier.take_passed_over());
    }
    let failed = gives
        .iter()
        .any(|gave| gave.machine == "room" && gave.failed.is_some());
    assert_eq!(
        (failed, told),
        (true, vec![]),
        "a look that finds the pause folder free and can't reach the room ends the \
         looks on end that left the stop alone, so two more under a lock held again \
         tell nothing, though the first of them is a minute after the first of all"
    );
    let _ = fs::remove_dir_all(&state);
}

/// When looks under a held lock, each at a time and listing the
/// machines running sessions or failing to, told that the stop
/// pressed under the scratch folder `name` with `machines` named
/// was left alone.
fn told_through(name: &str, machines: &[&str], looks: &[(u64, bool)]) -> Vec<u64> {
    let state = scratch(name);
    pressed_so_far(&state, 5_000);
    let named = naming(machines);
    let mut here = machine();
    let mut carrier = Carrier::default();
    let _holder = held(&state);
    let mut told = Vec::new();
    for &(at, lists) in looks {
        here.refusing = (!lists).then_some("sessions");
        let _forks = FORKS
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        let (_, listing) = carrier.carry(&named, &state, "here", at, &mut here);
        assert_eq!(listing.is_empty(), lists, "{name}: what was listed at {at}");
        if !carrier.take_passed_over().is_empty() {
            told.push(at);
        }
    }
    let _ = fs::remove_dir_all(&state);
    told
}

#[test]
fn a_look_under_the_held_lock_that_couldnt_list_every_machine_counts_only_one_it_finds_owed() {
    let once = [
        (1_000, true),
        (31_000, false),
        (61_000, true),
        (62_000, true),
    ];
    let never = [(1_000, false), (31_000, false), (61_000, false)];
    let by_turns: Vec<(u64, bool)> = (0..=24)
        .map(|look| (1_000 + look * 30_000, look % 12 == 0))
        .collect();

    let told = (
        told_through("node-pressing-passed-unlisted", &[], &once),
        told_through("node-pressing-passed-unlisted-owed", &["room"], &never),
        told_through("node-pressing-passed-unlisted-long", &[], &by_turns),
    );

    assert_eq!(
        told,
        (vec![62_000], vec![61_000], vec![721_000]),
        "a look under the held lock that couldn't list the machines running sessions \
         and finds none owed can't say none is, so it neither counts toward the \
         three looks on end nor ends them, and the Mac is told of at the third look \
         that lists it; one that still finds a machine owed, as the room the plan \
         names, counts; and looks that list once in six minutes count the time \
         between, the looks that couldn't list having met the holder too"
    );
}

#[test]
fn a_machine_left_out_over_an_hour_ago_is_owed_the_stop_again_under_the_held_lock() {
    let state = scratch("node-pressing-passed-hour");
    keep(&state, ALL, &pause::record(ALL, "mac", 1));
    let named = naming(&["room"]);
    let mut here = machine();
    let mut carrier = Carrier::default();
    look(&mut carrier, &named, &state, 1_000, &mut here);
    let _holder = held(&state);
    let mut told = Vec::new();

    let hour = AGAIN_MOST_MS;
    let within = [hour - 119_000, hour - 59_000];
    for at in within
        .into_iter()
        .chain([1_000, 31_000, 61_000].map(|at| at + hour))
    {
        look(&mut carrier, &named, &state, at, &mut here);
        told.push(carrier.take_passed_over().len());
    }

    assert_eq!(
        told,
        vec![0, 0, 0, 0, 1],
        "a machine left out of the stop is asked it again an hour on, since its name \
         may by then be a room's, so two looks a minute apart within the hour count \
         nothing, and once the hour is out it is owed the stop as any listed machine \
         not noted as holding it: three looks a held lock keeps from it for a minute \
         are told of"
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn a_resume_each_machine_has_taken_is_left_alone_untold_while_the_lock_is_held() {
    let state = scratch("node-pressing-passed-unowed");
    let mut here = machine();
    pause::stop(&naming(&[]), &state, ALL, "here", 1, &mut here).expect("stops");
    let named = naming(&["room"]);
    let mut carrier = Carrier::default();
    look(&mut carrier, &named, &state, 1_000, &mut here);
    resumed(&state, 2_000);
    let gives = look(&mut carrier, &named, &state, 3_000, &mut here);
    let _holder = held(&state);
    let mut told = Vec::new();

    for at in [4_000, 34_000, 64_000, 94_000] {
        look(&mut carrier, &named, &state, at, &mut here);
        told.extend(carrier.take_passed_over());
    }

    assert_eq!(
        (gives, told),
        (vec![gave(ALL, "room", Gift::Resume)], vec![]),
        "a resumed stop whose resume the room took is owed to no machine, so looks \
         that leave it alone under a held lock, as they leave each resumed stop \
         kept here, tell nothing"
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn a_look_under_the_held_lock_that_finds_no_machine_owed_ends_the_looks_on_end() {
    let state = scratch("node-pressing-passed-unowed-between");
    keep(&state, ALL, &pause::record(ALL, "mac", 1));
    let (one, two) = (naming(&["room"]), naming(&["room", "loft"]));
    let mut here = machine();
    let mut carrier = Carrier::default();
    let gives = look(&mut carrier, &one, &state, 1_000, &mut here);
    let _holder = held(&state);
    let mut told = Vec::new();

    for (named, at) in [
        (&two, 2_000),
        (&two, 32_000),
        (&one, 45_000),
        (&two, 2_000 + AGAIN_MS),
        (&two, 32_000 + AGAIN_MS),
    ] {
        look(&mut carrier, named, &state, at, &mut here);
        told.extend(carrier.take_passed_over());
    }

    assert_eq!(
        (gives, told),
        (vec![gave(ALL, "room", Gift::Stop)], vec![]),
        "a look under the held lock that lists only the room, noted as holding the \
         stop, finds no machine owed and ends the looks on end that left it owed to \
         a second, so two more that list the second again tell nothing, though the \
         first of them is a minute after the first of all"
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn a_resume_is_owed_to_no_machine_listed_since_that_the_stop_was_never_given_to() {
    let state = scratch("node-pressing-passed-never-given");
    let mut here = machine();
    pause::stop(&naming(&[]), &state, ALL, "here", 1, &mut here).expect("stops");
    let one = naming(&["room"]);
    let mut carrier = Carrier::default();
    look(&mut carrier, &one, &state, 1_000, &mut here);
    resumed(&state, 2_000);
    let gives = look(&mut carrier, &one, &state, 3_000, &mut here);
    keep(&state, AGAIN, &pause::record(AGAIN, "mac", 1));
    let _holder = held(&state);
    let two = naming(&["room", "loft"]);
    let mut told = Vec::new();

    for at in [4_000, 34_000, 64_000, 94_000] {
        look(&mut carrier, &two, &state, at, &mut here);
        told.extend(carrier.take_passed_over());
    }

    let again = PassedOver {
        name: AGAIN.to_owned(),
        gift: Gift::Stop,
    };
    assert_eq!(
        (gives, told),
        (vec![gave(ALL, "room", Gift::Resume)], vec![again]),
        "a machine listed only once the stop was resumed was never given it, so its \
         resume is owed to no machine: with a second stop on everything standing, \
         which has each machine listed, looks under a held lock tell of that stop, \
         which each machine lacks, and nothing of the resumed one"
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn a_look_is_counted_at_when_its_listing_answered_not_at_when_it_began() {
    let state = scratch("node-pressing-passed-answered");
    pressed_so_far(&state, 5_000);
    let named = naming(&["room"]);
    let mut here = machine();
    let mut carrier = Carrier::default();
    let _holder = held(&state);
    look(&mut carrier, &named, &state, 1_000, &mut here);
    look(&mut carrier, &named, &state, 31_000, &mut here);
    here.clock = Some(999 + AGAIN_MS);
    here.tick = 500;

    look(&mut carrier, &named, &state, 999 + AGAIN_MS, &mut here);

    assert_eq!(
        carrier.take_passed_over(),
        vec![passed_over(Gift::Stop)],
        "a third look that began a millisecond short of a minute after the first, \
         and whose listing answered past it, asked the lock a minute and more after \
         the first did, so the stop it left alone is told of"
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn a_look_that_finds_the_stop_resumed_at_its_turn_counts_nothing_toward_its_minute() {
    let state = scratch("node-pressing-passed-moved");
    pressed_so_far(&state, 5_000);
    let named = naming(&["room"]);
    let mut here = machine();
    let mut carrier = Carrier::default();
    let _holder = held(&state);
    look(&mut carrier, &named, &state, 1_000, &mut here);
    look(&mut carrier, &named, &state, 31_000, &mut here);
    let mut here = Meanwhile {
        machine: here,
        at: "mycelium sessions",
        then: Some(Box::new(|_| resumed(&state, 60_000))),
    };

    carrier.carry(&named, &state, "here", 1_000 + AGAIN_MS, &mut here);

    let mut here = here.after();
    let moved = carrier.take_passed_over();
    let mut after = Vec::new();
    for at in [66_000, 96_000, 126_000] {
        look(&mut carrier, &named, &state, at, &mut here);
        after.extend(carrier.take_passed_over());
    }
    assert_eq!(
        (moved, after, keeps_at(&here, "room")),
        (vec![], vec![], 0),
        "a look that read the stop standing and found it resumed at its turn never \
         asked the lock, so it counts nothing toward the stop's minute; and the \
         resume, owed to no machine the stop was never given to, is told of never"
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn a_stop_kept_again_under_its_name_counts_its_minute_afresh() {
    let state = scratch("node-pressing-passed-again");
    pressed_so_far(&state, 5_000);
    let named = naming(&["room"]);
    let mut here = machine();
    let mut carrier = Carrier::default();
    let _holder = held(&state);
    let mut told = Vec::new();
    let mut looks = |carrier: &mut Carrier, ats: [u64; 3]| {
        for at in ats {
            look(carrier, &named, &state, at, &mut here);
            told.push(carrier.take_passed_over().len());
        }
    };

    looks(&mut carrier, [1_000, 31_000, 61_000]);
    let record = state.join(format!("stops/{ALL}.json"));
    let kept = fs::read_to_string(&record).expect("the stop's record");
    fs::remove_file(&record).expect("kept here no longer");
    looks(&mut carrier, [62_000, 62_500, 62_900]);
    fs::write(&record, kept).expect("kept again under its name");
    looks(&mut carrier, [63_000, 93_000, 123_000]);

    assert_eq!(
        told,
        vec![0, 0, 1, 0, 0, 0, 0, 0, 1],
        "a stop left alone that is kept here no longer is forgotten at the next \
         look, so one kept again under its name is told of a minute on, though \
         within the hour of the first"
    );
    let _ = fs::remove_dir_all(&state);
}

/// What a look of the daemon's from this machine at `at` journals,
/// no case starting a program meanwhile, as a look asks the pause
/// folder's lock.
pub(super) fn journalled(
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
    let half_on = journalled(&mut looking, &named, &state, 33_000, &mut here);
    let a_minute_on = journalled(&mut looking, &named, &state, 3_000 + AGAIN_MS, &mut here);

    assert_eq!(
        (
            given,
            [at_once, half_on].concat(),
            a_minute_on,
            at_room(&here)
        ),
        (
            vec![format!("gave room the stop {ALL}")],
            vec![],
            vec![format!(
                "<4>left the resume of {ALL} alone at every look for a minute and more, \
                 the pause folder's lock being held as a stop or a resume under way \
                 holds it: each machine noted here as given the stop and not yet its \
                 resume may stay stopped until a look finds the lock free, told hourly \
                 at most while looks find it held"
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
