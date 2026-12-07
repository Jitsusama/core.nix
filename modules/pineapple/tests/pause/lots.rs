//! A show of the running units asked in lots. Where more run than one
//! show is asked of, each lot is a run of its own, so a systemd that
//! won't show them all still shows some: agents' work among those is
//! held, and that the rest went unshown is told.

use std::fs;

use pineapple::pause;

use super::standing::{tended, whys};
use super::{FROZEN, Machine, asked_with, json, machine, plan, running, scratch};

/// The unit the second lot's show starts with, agents' work; and the
/// show of that lot, as the stand-in for systemd is asked it.
const LATE: &str = "work-33-1.scope";
const SECOND: &str = "LoadState -- work-33-1.scope";

/// What a stop and a look tell where the second lot went unshown.
const AT_STOP: &str = "couldn't show every running unit: refused here, so agents' work among \
                       those not shown isn't frozen until a look lists it";
const AT_LOOK: &str = "couldn't show every running unit: refused here, so agents' work among \
                       those not shown runs on, but for what the stop's record names; it is \
                       listed again at each look";

/// A machine running two units more than one show is asked of: the
/// thirteen of [`machine`], Joel's own to fill the first lot, and in
/// the second one of agents' work and one of his.
fn crowded() -> Machine {
    const FILL: [&str; 19] = [
        "kitty-a.scope",
        "kitty-b.scope",
        "kitty-c.scope",
        "kitty-d.scope",
        "kitty-e.scope",
        "kitty-f.scope",
        "kitty-g.scope",
        "kitty-h.scope",
        "kitty-i.scope",
        "kitty-j.scope",
        "kitty-k.scope",
        "kitty-l.scope",
        "kitty-m.scope",
        "kitty-n.scope",
        "kitty-o.scope",
        "kitty-p.scope",
        "kitty-q.scope",
        "kitty-r.scope",
        "kitty-s.scope",
    ];
    let mut here = machine();
    here.units.extend(FILL.map(|own| running(own, "app.slice")));
    assert_eq!(
        here.units.len(),
        32,
        "the first lot is full, so what follows is shown in a second"
    );
    here.units.push(running(LATE, "jobs.slice"));
    here.units.push(running("kitty-z.scope", "app.slice"));
    here
}

/// The units a stop's record says it froze.
fn froze(state: &std::path::Path) -> Vec<String> {
    json(&state.join("paused/stop-all-1.json"))["froze"]
        .as_array()
        .expect("the work the stop froze")
        .iter()
        .filter_map(|unit| unit.as_str().map(str::to_owned))
        .collect()
}

/// The work [`machine`] has, as a record names it.
fn first_lot() -> Vec<String> {
    FROZEN.split(' ').map(str::to_owned).collect()
}

#[test]
fn more_units_than_one_show_is_asked_of_are_shown_in_lots_and_all_their_work_frozen() {
    let state = scratch("lots-all-shown");
    let mut here = crowded();
    let took = pause::stop(&plan(), &state, "stop-all-1", "here", 1, &mut here).expect("stops");
    let shows = asked_with(&here, "systemctl --user show");
    let mut all = first_lot();
    all.push(LATE.to_owned());
    assert_eq!(
        (shows.len(), shows[1].ends_with(SECOND), &took[0].failed),
        (2, false, &Vec::new()),
        "the running units are shown in two asks, the second of the two past the most \
         one is asked of: {shows:?}"
    );
    assert!(
        shows[1].ends_with(&format!("{SECOND} kitty-z.scope")) && here.batches.contains(&2),
        "and both are handed over together, for a runner that can to run at once: \
         {shows:?} {:?}",
        here.batches
    );
    assert_eq!(
        (froze(&state), here.unit(LATE).map(|unit| unit.frozen)),
        (all, Some(true)),
        "agents' work in either lot is noted and frozen"
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn a_lot_systemd_wont_show_is_told_and_the_work_in_the_lots_it_shows_is_held() {
    let state = scratch("lots-one-unshown");
    let mut here = crowded();
    here.refusing = Some(SECOND);
    let took = pause::stop(&plan(), &state, "stop-all-1", "here", 1, &mut here).expect("stops");
    assert_eq!(
        (took[0].failed.as_slice(), froze(&state)),
        ([AT_STOP.to_owned()].as_slice(), first_lot()),
        "the stop freezes the work in the lot systemd showed and says that work among \
         the rest isn't frozen, where one show of them all refused froze none"
    );
    // Work starts in the lot systemd shows, in the place of one of
    // Joel's own, and the record's is thawed.
    here.units[13] = running("work-0-0.scope", "jobs.slice");
    here.unit("work-1-2.scope")
        .expect("frozen at the stop")
        .frozen = false;
    let look = tended(&plan(), &state, 2, &mut here);
    assert_eq!(
        (whys(&look), &look.froze),
        (vec![AT_LOOK], &vec!["work-0-0.scope".to_owned()]),
        "a look under the same refusal freezes what started since among the units \
         shown, and says that work among the rest runs on"
    );
    assert_eq!(
        (
            here.unit("work-1-2.scope").map(|unit| unit.frozen),
            here.unit(LATE).map(|unit| unit.frozen)
        ),
        (Some(true), Some(false)),
        "the record's work is frozen again, and the work never shown runs on"
    );
    here.refusing = None;
    let look = tended(&plan(), &state, 3, &mut here);
    assert_eq!(
        (whys(&look).len(), &look.froze),
        (0, &vec![LATE.to_owned()]),
        "and once systemd shows every lot, the look freezes it and tells nothing"
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn work_the_record_names_in_a_lot_not_shown_is_frozen_again_all_the_same() {
    let state = scratch("lots-record-unshown");
    let mut here = crowded();
    pause::stop(&plan(), &state, "stop-all-1", "here", 1, &mut here).expect("stops");
    here.unit(LATE).expect("frozen at the stop").frozen = false;
    here.refusing = Some(SECOND);
    let look = tended(&plan(), &state, 2, &mut here);
    assert_eq!(
        (whys(&look), here.unit(LATE).map(|unit| unit.frozen)),
        (vec![AT_LOOK], Some(true)),
        "the record names it, so it is frozen again though its lot went unshown, and \
         the line says work among those not shown runs on but for the record's"
    );
    assert_eq!(
        asked_with(&here, "systemctl --user freeze").len(),
        1,
        "in the one freeze of the work shown and the record's"
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn lots_that_are_none_of_them_shown_are_told_as_work_systemd_couldnt_list() {
    let state = scratch("lots-none-shown");
    let mut here = crowded();
    here.refusal = Some("no answer in 6 s");
    here.refusing = Some("--user show");
    let took = pause::stop(&plan(), &state, "stop-all-1", "here", 1, &mut here).expect("stops");
    assert_eq!(
        (took[0].failed.as_slice(), froze(&state).len()),
        (
            [
                "couldn't list agents' work: systemd named the running units, and showing \
              them all got no answer in 6 s, so none is frozen until a look lists it"
                    .to_owned()
            ]
            .as_slice(),
            0
        ),
        "where no lot is shown the stop froze none and says so, as where one show of \
         them all gets no answer"
    );
    let _ = fs::remove_dir_all(&state);
}
