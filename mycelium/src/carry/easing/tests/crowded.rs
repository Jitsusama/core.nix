//! A machine eased for how busy its cores are: what its looks keep.
//!
//! Each case looks for skiff, of 16 cores, its pressure idle and its
//! one session parked, beside tern, a made machine where a carried
//! session starts, at the minutes the case names. It holds where the
//! session goes, or the whole of why it goes nowhere. No case waits:
//! each look is handed its time.

use std::collections::{BTreeMap, BTreeSet};

use serde_json::{Value, json};

use super::{Easing, Looked, a_made, ago, carriable, carried_to, cells, look_at, now, realm};
use crate::carry::ease;
use crate::carry::easing::id;
use crate::declared::Kind;
use crate::facts::Machine;
use crate::room::{Cores, InHand};

/// Why skiff does nothing by its pressure, which is idle throughout.
const BY_PRESSURE: &str =
    "skiff's latest reading doesn't say it is over, so it waits for one that does";

/// Why skiff carries nothing where no machine has space for it.
const NO_SPACE: &str = "no machine with room is a peer or a worker named on skiff taking \
                        carries it may carry to, with facts fresh enough to place by, that no \
                        session came from within the hour";

/// A queue's word that it holds no run, running or waiting.
fn idle() -> InHand {
    InHand {
        running: 0,
        waiting: 0,
        cores: Cores { said: 0, unsaid: 0 },
        waiting_cores: None,
        turned_away: None,
        memory: None,
        waiting_memory: None,
    }
}

/// Skiff, whose node measured `busy` of its cores' time spent busy.
fn skiff(busy: f64) -> Machine {
    let mut skiff = realm().swap_remove(1);
    skiff.name = "skiff".to_owned();
    skiff.cpu.busy = Some(busy);
    skiff
}

/// Tern, an eighth of its cores busy, its queue holding no run.
fn tern() -> Machine {
    let mut tern = a_made("tern", 4.6);
    tern.cpu.busy = Some(0.125);
    tern.room.as_mut().expect("a room").in_hand = Some(idle());
    tern
}

/// Skiff with half its cores busy beside tern with space.
fn crowded() -> [Machine; 2] {
    [skiff(0.5), tern()]
}

/// Skiff with an eighth of its cores busy beside tern with space.
fn calm() -> [Machine; 2] {
    [skiff(0.125), tern()]
}

/// Each line skiff's node keeps of a look at each realm, the minutes
/// ago beside it, oldest first.
fn lines(looks: &[(&[Machine], i64)]) -> Vec<Value> {
    let sessions = [carriable("s1", &json!({}))];
    let fences = [(id(&sessions[0]).to_owned(), Kind::Fence)].into();
    let looked = Looked {
        sessions: &sessions,
        fences: &fences,
        holdings: &[],
        queued: &BTreeSet::new(),
        unparked: &BTreeSet::new(),
        sizes: &BTreeMap::new(),
        orchestrators: Some(&BTreeSet::new()),
        boot: None,
        began: None,
        now: now(),
    };
    let cells = cells("skiff", &looked);
    let mut easing = Easing::after(&[], Vec::new(), ease::DAILY);
    looks
        .iter()
        .filter_map(|(machines, mins)| look_at(machines, &mut easing, &cells, &Ok(0), ago(*mins)))
        .collect()
}

/// Why the latest of `lines` says nothing is done.
fn why(lines: &[Value]) -> &str {
    let last = lines.last().expect("a line");
    assert_eq!(last["choice"], "nothing", "{lines:?}");
    last["why"].as_str().expect("why")
}

#[test]
fn a_machine_with_half_its_cores_busy_for_ten_minutes_carries_a_session_where_there_is_space() {
    let realm = crowded();
    let kept = lines(&[(&realm, 10), (&realm, 0)]);
    assert_eq!(
        carried_to(&kept),
        [("s1", "tern")],
        "half of skiff's cores busy at each look ten minutes apart: {kept:?}"
    );
    assert_eq!(
        kept.last().expect("a line")["why"],
        json!(format!(
            "skiff over at load 0.50 with half its cores busy since {} while tern has room",
            ago(10)
        )),
        "the carry says what it is for, and since when"
    );
    let under = [skiff(0.49), tern()];
    let kept = lines(&[(&under, 10), (&under, 0)]);
    assert_eq!(
        (carried_to(&kept), why(&kept)),
        (Vec::new(), BY_PRESSURE),
        "under half its cores busy, it does as its pressure says alone"
    );
}

#[test]
fn half_its_cores_busy_for_under_ten_minutes_carries_nothing_and_says_since_when() {
    let realm = crowded();
    let kept = lines(&[(&realm, 9), (&realm, 0)]);
    assert_eq!(
        (carried_to(&kept), why(&kept)),
        (
            Vec::new(),
            format!(
                "{BY_PRESSURE}; and half its cores have been busy only since {}, not 10 minutes",
                ago(9)
            )
            .as_str()
        ),
        "nine minutes on, it waits, and says since when its cores have been busy"
    );
}

#[test]
fn a_lone_look_reading_fewer_cores_busy_keeps_the_run_and_a_second_ends_it() {
    let (crowded, calm) = (crowded(), calm());
    let lone = lines(&[(&crowded, 12), (&calm, 8), (&crowded, 4), (&crowded, 0)]);
    assert_eq!(
        carried_to(&lone),
        [("s1", "tern")],
        "one look reading fewer busy, between two reading half, breaks nothing: {lone:?}"
    );
    let twice = lines(&[(&crowded, 12), (&calm, 8), (&calm, 4), (&crowded, 0)]);
    assert_eq!(
        (carried_to(&twice), why(&twice)),
        (
            Vec::new(),
            format!(
                "{BY_PRESSURE}; and half its cores have been busy only since {}, not 10 minutes",
                now()
            )
            .as_str()
        ),
        "two such looks in a row end the run, so the ten minutes begin again"
    );
    let latest = lines(&[(&crowded, 12), (&crowded, 6), (&calm, 0)]);
    assert_eq!(
        (carried_to(&latest), why(&latest)),
        (Vec::new(), BY_PRESSURE),
        "nothing is done on a look that itself read fewer busy, though the run stands"
    );
}

#[test]
fn no_session_goes_for_busy_cores_to_a_machine_without_space() {
    let beside = |tern: Machine| {
        let realm = [skiff(0.5), tern];
        lines(&[(&realm, 10), (&realm, 0)])
    };
    let mut waited_on = tern();
    let in_hand = waited_on.room.as_mut().expect("a room").in_hand.as_mut();
    let in_hand = in_hand.expect("runs in hand");
    in_hand.waiting = 1;
    in_hand.waiting_cores = Some(Cores { said: 8, unsaid: 0 });
    let kept = beside(waited_on);
    assert_eq!(
        (carried_to(&kept), why(&kept)),
        (Vec::new(), NO_SPACE),
        "a run waiting on tern asks half its cores, so they are taken though few are busy"
    );
    let mut silent = tern();
    silent.room.as_mut().expect("a room").in_hand = None;
    let kept = beside(silent);
    assert_eq!(
        (carried_to(&kept), why(&kept)),
        (Vec::new(), NO_SPACE),
        "a machine that doesn't say what is taken of its cores has no space"
    );
    let mut pressed = tern();
    pressed.room = a_made("tern", 86.0).room;
    pressed.room.as_mut().expect("a room").in_hand = Some(idle());
    let kept = beside(pressed);
    assert_eq!(
        (carried_to(&kept), why(&kept)),
        (Vec::new(), NO_SPACE),
        "a machine the reading says is over has no room, however few of its cores are taken"
    );
}

#[test]
fn a_machine_whose_pressure_cant_be_felt_never_eases_itself_for_its_busy_cores() {
    let mut unfelt = skiff(0.5);
    unfelt.room = None;
    let realm = [unfelt, tern()];
    let kept = lines(&[(&realm, 10), (&realm, 0)]);
    assert_eq!(
        (carried_to(&kept), why(&kept)),
        (
            Vec::new(),
            "skiff's own pressure can't be felt, so it never eases itself"
        ),
        "its node measured half its cores busy, which may be its host's work"
    );
}
