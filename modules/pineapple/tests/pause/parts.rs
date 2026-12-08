//! A show of the running units asked again in parts. Where one show of
//! them all fails and more run than a part holds, each part is an ask
//! of its own, one after another, so a systemd that won't show them
//! all still shows some: agents' work among those is held, and that
//! the rest went unshown is told as a thing of its own.

use std::fs;
use std::path::Path;

use pineapple::pause::{self, Runs, Tending};

use super::standing::{tended, whys};
use super::{FROZEN, Machine, asked_with, json, machine, plan, running, scratch};

/// Agents' work the second part's show starts with.
pub(super) const LATE: &str = "work-33-1.scope";
/// Words only the show of them all holds; those it shares with the
/// first part's show alone; and those with the second's alone.
pub(super) const ALL: &str = "kitty-s.scope work-33-1.scope";
const FIRST: &str = "LoadState -- ox4wfv-gate.service";
pub(super) const SECOND: &str = "work-33-1.scope kitty-z.scope";

/// What a look tells where a part went unshown, and where every part
/// was shown.
const IN_PARTS: &str = "couldn't show the running units in one ask: refused here, so each \
                        look shows them in parts and takes longer, though none of agents' \
                        work goes unlisted; one ask is tried again at each look";
pub(super) const AT_LOOK: &str = "couldn't show every running unit: refused here, so agents' \
                                  work among those not shown runs on, but for what the \
                                  stop's record names; it is listed again at each look";

/// A machine running two units more than a part holds: the thirteen of
/// [`machine`], Joel's own to fill the first part, and in the second
/// one of agents' work and one of his.
pub(super) fn crowded() -> Machine {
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
        "the first part is full, so what follows is shown in a second"
    );
    here.units.push(running(LATE, "jobs.slice"));
    here.units.push(running("kitty-z.scope", "app.slice"));
    here
}

/// [`crowded`] with its second part filled by Joel's own, and a third
/// holding one of agents' work and one of his.
fn in_three() -> Machine {
    let mut here = crowded();
    for fill in 0..30 {
        let own: &'static str = Box::leak(format!("fill-{fill}.scope").into_boxed_str());
        here.units.push(running(own, "app.slice"));
    }
    here.units.push(running("work-65-1.scope", "jobs.slice"));
    here.units.push(running("fill-y.scope", "app.slice"));
    here
}

/// What a stop tells where `some` of `all` running units went unshown
/// for `why`.
fn at_stop(some: usize, all: usize, why: &str) -> String {
    format!(
        "couldn't show {some} of {all} running units: {why}, so agents' work among them \
         isn't frozen until a look lists it"
    )
}

/// A machine whose show of them all fails for `why`, a reason of its
/// own, whatever each part comes to.
pub(super) struct Whole {
    pub(super) machine: Machine,
    pub(super) why: &'static str,
}

impl Runs for Whole {
    fn run(&mut self, program: &Path, args: &[String]) -> Result<String, String> {
        let asked = args.join(" ");
        if asked.contains(ALL) {
            let program = program.to_string_lossy();
            self.machine.asked.push(format!("{program} {asked}"));
            return Err(self.why.to_owned());
        }
        self.machine.run(program, args)
    }
}

/// The units a stop's record says it froze.
pub(super) fn froze(state: &Path) -> Vec<String> {
    json(&state.join("paused/stop-all-1.json"))["froze"]
        .as_array()
        .expect("the work the stop froze")
        .iter()
        .filter_map(|unit| unit.as_str().map(str::to_owned))
        .collect()
}

/// The work [`machine`] has, as a record names it, and then `more`.
pub(super) fn work_and(more: &[&str]) -> Vec<String> {
    let first = FROZEN.split(' ');
    first
        .chain(more.iter().copied())
        .map(str::to_owned)
        .collect()
}

/// How many shows the machine was asked.
pub(super) fn shows(here: &Machine) -> usize {
    asked_with(here, "systemctl --user show").len()
}

#[test]
fn one_show_of_them_all_that_answers_is_the_only_show_asked() {
    let state = scratch("parts-unasked");
    let mut here = crowded();
    let took = pause::stop(&plan(), &state, "stop-all-1", "here", 1, &mut here).expect("stops");
    assert_eq!(
        (shows(&here), &took[0].failed, froze(&state)),
        (1, &Vec::new(), work_and(&[LATE])),
        "more units than a part holds are still shown in one ask where it answers"
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn a_show_of_them_all_refused_is_asked_again_in_parts_and_all_their_work_frozen() {
    let state = scratch("parts-all-shown");
    let mut here = crowded();
    here.refusing = Some(ALL);
    let took = pause::stop(&plan(), &state, "stop-all-1", "here", 1, &mut here).expect("stops");
    let asked = asked_with(&here, "systemctl --user show");
    assert_eq!(
        asked.len(),
        3,
        "the show of them all, then two parts: {asked:?}"
    );
    assert!(
        asked[1].ends_with(" kitty-s.scope") && asked[2].ends_with(&format!("-- {SECOND}")),
        "the first part holds as many as a part may, and the second the rest: {asked:?}"
    );
    assert_eq!(
        (
            &took[0].failed,
            froze(&state),
            here.unit(LATE).map(|unit| unit.frozen)
        ),
        (&Vec::new(), work_and(&[LATE]), Some(true)),
        "agents' work in either part is noted and frozen, and nothing is told of the \
         show that failed, as every unit was shown"
    );
    let look = tended(&plan(), &state, 2, &mut here);
    let whats: Vec<&str> = look.unheld.iter().map(|one| one.what.as_str()).collect();
    assert_eq!(
        (whys(&look), whats, shows(&here)),
        (vec![IN_PARTS], vec!["work's parts"], 3),
        "a look asks the same three, and says that it took parts and that none of the \
         work goes unlisted, as a thing of its own"
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn a_part_systemd_wont_show_is_told_and_the_work_in_the_parts_it_shows_is_held() {
    let state = scratch("parts-one-unshown");
    let mut here = crowded();
    here.refusing = Some(SECOND);
    let took = pause::stop(&plan(), &state, "stop-all-1", "here", 1, &mut here).expect("stops");
    assert_eq!(
        (took[0].failed.as_slice(), froze(&state)),
        ([at_stop(2, 34, "refused here")].as_slice(), work_and(&[])),
        "the stop freezes the work in the part systemd showed and says how many went \
         unshown and that work among them isn't frozen, where one show of them all \
         refused froze none"
    );
    // Work starts in the part systemd shows, in the place of one of
    // Joel's own, and the record's is thawed.
    here.units[13] = running("work-0-0.scope", "jobs.slice");
    here.unit("work-1-2.scope")
        .expect("frozen at the stop")
        .frozen = false;
    let look = tended(&plan(), &state, 2, &mut here);
    let whats: Vec<&str> = look.unheld.iter().map(|one| one.what.as_str()).collect();
    assert_eq!(
        (whys(&look), whats, &look.missed, &look.froze),
        (
            vec![AT_LOOK],
            vec!["work's show"],
            &vec!["work-0-0.scope".to_owned()],
            &Vec::new()
        ),
        "a look under the same refusal freezes what is new to it among the units \
         shown, as work the stop may not have been shown, and says that work among \
         the rest runs on, as a thing of its own"
    );
    assert_eq!(
        json(&state.join("paused/stop-all-1.json"))["unlisted"],
        serde_json::json!(["work"]),
        "and the record says still that agents' work went unlisted, a part unshown"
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
        (whys(&look).len(), &look.missed, &look.froze),
        (0, &vec![LATE.to_owned()], &Vec::new()),
        "and once systemd shows them all, the look freezes it, as work the stop \
         couldn't list, and tells nothing"
    );
    assert_eq!(
        json(&state.join("paused/stop-all-1.json")).get("unlisted"),
        None,
        "which the record says of none from then"
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn a_look_that_shows_every_part_has_listed_what_the_stop_couldnt() {
    let state = scratch("parts-missed-in-parts");
    let mut here = crowded();
    here.refusing = Some(SECOND);
    pause::stop(&plan(), &state, "stop-all-1", "here", 1, &mut here).expect("stops");
    here.refusing = Some(ALL);
    let look = tended(&plan(), &state, 2, &mut here);
    assert_eq!(
        (whys(&look), &look.missed, &look.froze),
        (vec![IN_PARTS], &vec![LATE.to_owned()], &Vec::new()),
        "a look that shows every unit, though in parts, freezes the work the stop \
         wasn't shown, and doesn't say it started since"
    );
    assert_eq!(
        json(&state.join("paused/stop-all-1.json")).get("unlisted"),
        None,
        "and the record says none went unlisted from then, each part shown"
    );
    here.units[13] = running("work-0-0.scope", "jobs.slice");
    let look = tended(&plan(), &state, 3, &mut here);
    assert_eq!(
        (&look.missed, &look.froze),
        (&Vec::new(), &vec!["work-0-0.scope".to_owned()]),
        "so work the next look finds did start since"
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn a_part_unshown_where_two_stops_stand_is_told_as_of_either_stops_record() {
    let state = scratch("parts-two-stops");
    let mut here = crowded();
    for (id, at) in [("stop-all-1", 1), ("stop-all-2", 2)] {
        pause::stop(&plan(), &state, id, "here", at, &mut here).expect("stops");
    }
    here.refusing = Some(SECOND);
    let look = tended(&plan(), &state, 3, &mut here);
    let told = "couldn't show every running unit: refused here, so agents' work among those \
                not shown runs on, but for what a standing stop's record names; it is listed \
                again at each look";
    assert_eq!(
        whys(&look),
        [told, told],
        "each stop's look freezes again what its own record names, so the work that \
         runs on is what neither names, and each says so in the same words"
    );
    let _ = fs::remove_dir_all(&state);
    let state = scratch("parts-two-stops-one-naming");
    let mut here = crowded();
    pause::stop(&plan(), &state, "stop-all-1", "here", 1, &mut here).expect("stops");
    here.refusing = Some("--user show");
    pause::stop(&plan(), &state, "stop-all-2", "here", 2, &mut here).expect("stops again");
    here.refusing = Some(SECOND);
    let look = tended(&plan(), &state, 3, &mut here);
    assert_eq!(
        whys(&look),
        [told, told],
        "and so they do where the second stop's record names none: the first's words \
         are of either's record whatever the other's names"
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn the_first_part_refused_hides_none_of_the_parts_after_it() {
    let state = scratch("parts-first-unshown");
    let mut here = crowded();
    // One more than a part holds, the fewest shown in parts.
    here.units.truncate(33);
    here.refusing = Some(FIRST);
    let took = pause::stop(&plan(), &state, "stop-all-1", "here", 1, &mut here).expect("stops");
    assert_eq!(
        (
            took[0].failed.as_slice(),
            froze(&state),
            here.unit(LATE).map(|unit| unit.frozen),
            here.unit("work-1-2.scope").map(|unit| unit.frozen)
        ),
        (
            [at_stop(32, 33, "refused here")].as_slice(),
            vec![LATE.to_owned()],
            Some(true),
            Some(false)
        ),
        "a refusal doesn't end the asking: the part after it is shown and its work \
         frozen, and the work in the part refused runs on"
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn work_the_record_names_in_a_part_not_shown_is_frozen_again_and_one_ended_isnt_asked() {
    let state = scratch("parts-record-unshown");
    let mut here = crowded();
    pause::stop(&plan(), &state, "stop-all-1", "here", 1, &mut here).expect("stops");
    here.unit(LATE).expect("frozen at the stop").frozen = false;
    // One the record names ends, one of Joel's own in its place.
    assert_eq!(here.units[6].id, "work-1-2.scope", "the one that ends");
    here.units[6] = running("kitty-t.scope", "app.slice");
    here.refusing = Some(SECOND);
    let look = tended(&plan(), &state, 2, &mut here);
    assert_eq!(
        (whys(&look), here.unit(LATE).map(|unit| unit.frozen)),
        (vec![AT_LOOK], Some(true)),
        "the record names it and systemd named it running, so it is frozen again \
         though its part went unshown"
    );
    assert_eq!(
        asked_with(&here, "systemctl --user freeze"),
        [
            "systemctl --user freeze -- ox4wfv-gate.service jobs.service timed.service \
          run-7-8.scope work-33-1.scope"
        ],
        "in the one freeze of the work shown and that; the record's work that ended \
         is in no part unshown, so nothing is asked of it, as at any look"
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn a_part_given_no_answer_ends_the_asking_and_a_part_refused_doesnt() {
    let state = scratch("parts-unanswered");
    let mut here = in_three();
    here.refusing = Some(SECOND);
    here.refusal = Some("no answer in 6 s");
    let took = pause::stop(&plan(), &state, "stop-all-1", "here", 1, &mut here).expect("stops");
    assert_eq!(
        (shows(&here), took[0].failed.as_slice(), froze(&state)),
        (
            3,
            [at_stop(34, 66, "no answer in 6 s")].as_slice(),
            work_and(&[])
        ),
        "the second part got no answer, so the third isn't asked and its work goes \
         unfrozen with the second's: systemd would answer it no sooner"
    );
    let _ = fs::remove_dir_all(&state);
    let state = scratch("parts-refused-on");
    let mut here = in_three();
    here.refusing = Some(SECOND);
    let took = pause::stop(&plan(), &state, "stop-all-1", "here", 1, &mut here).expect("stops");
    assert_eq!(
        (shows(&here), took[0].failed.as_slice(), froze(&state)),
        (
            4,
            [at_stop(32, 66, "refused here")].as_slice(),
            work_and(&["work-65-1.scope"])
        ),
        "where it is refused, which costs no wait, the third is asked and its work frozen"
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn parts_that_are_none_of_them_shown_are_told_as_work_systemd_couldnt_list() {
    let state = scratch("parts-none-shown");
    let mut here = crowded();
    here.refusing = Some("--user show");
    here.refusal = Some("no answer in 6 s");
    let took = pause::stop(&plan(), &state, "stop-all-1", "here", 1, &mut here).expect("stops");
    assert_eq!(
        (shows(&here), took[0].failed.as_slice(), froze(&state).len()),
        (
            2,
            [
                "couldn't list agents' work: systemd named the running units, and showing \
              them all got no answer in 6 s, so none is frozen until a look lists it"
                    .to_owned()
            ]
            .as_slice(),
            0
        ),
        "where the first part gets no answer either, no more is asked, and the stop \
         froze none and says so as where one show of them all gets no answer"
    );
    let _ = fs::remove_dir_all(&state);
    let state = scratch("parts-none-shown-refused");
    let mut here = crowded();
    here.refusing = Some("--user show");
    let took = pause::stop(&plan(), &state, "stop-all-1", "here", 1, &mut here).expect("stops");
    assert_eq!(
        (shows(&here), took[0].failed.as_slice(), froze(&state).len()),
        (
            3,
            [
                "couldn't list agents' work: refused here, so none is frozen until a look \
              lists it"
                    .to_owned()
            ]
            .as_slice(),
            0
        ),
        "and where every part is refused, each is asked and the same is told"
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn a_show_in_part_is_journalled_once_and_ends_said_only_once_all_are_shown() {
    let state = scratch("parts-journalled");
    let mut here = crowded();
    pause::stop(&plan(), &state, "stop-all-1", "here", 1, &mut here).expect("stops");
    let mut tending = Tending::default();
    // Through `tended`, which keeps another case's child from holding
    // this folder's lock and the look from being passed over.
    let mut told = |at: u64, here: &mut Machine| {
        let look = tended(&plan(), &state, at, here);
        tending.lines(&look, at)
    };
    here.stuck.push("work-1-2.scope");
    let stuck = told(60_001, &mut here);
    assert!(
        stuck.len() == 1 && stuck[0].contains("couldn't freeze work-1-2.scope"),
        "a unit that won't freeze is told: {stuck:?}"
    );
    here.stuck.clear();
    here.refusing = Some(SECOND);
    let part: Vec<String> = (1..=3)
        .flat_map(|look| told(60_001 + look * 1000, &mut here))
        .collect();
    assert_eq!(
        part,
        [format!(
            "<4>{AT_LOOK}; told again hourly while it fails the same way, line 1 of at \
             most 4 in the last hour"
        )],
        "three looks that show only a part cost one line, and say nothing of the \
         freeze's end, as the work not shown may be unfrozen"
    );
    here.refusing = None;
    let whole = told(65_001, &mut here);
    assert_eq!(
        whole,
        [
            "none of agents' work systemd lists as running is left unfrozen",
            "systemd shows every running unit again"
        ],
        "and the look that shows them all says both ends"
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn work_the_record_names_in_a_part_never_asked_is_frozen_again_too() {
    let state = scratch("parts-record-unasked");
    let mut here = in_three();
    pause::stop(&plan(), &state, "stop-all-1", "here", 1, &mut here).expect("stops");
    let last = here.unit("work-65-1.scope").expect("frozen at the stop");
    last.frozen = false;
    here.refusing = Some(SECOND);
    here.refusal = Some("no answer in 6 s");
    let look = tended(&plan(), &state, 2, &mut here);
    assert_eq!(
        (
            whys(&look).len(),
            shows(&here),
            here.unit("work-65-1.scope").map(|unit| unit.frozen)
        ),
        (1, 3, Some(true)),
        "the third part isn't asked once the second got no answer, and the record's \
         work in it is frozen again as that in the second is"
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn as_many_as_a_part_holds_arent_asked_again_as_a_part() {
    let state = scratch("parts-one-part");
    let mut here = crowded();
    here.units.truncate(32);
    here.refusing = Some("--user show");
    let took = pause::stop(&plan(), &state, "stop-all-1", "here", 1, &mut here).expect("stops");
    assert_eq!(
        (shows(&here), took[0].failed.len(), froze(&state).len()),
        (1, 1, 0),
        "a part would be the show of them all over again, so it isn't asked"
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn a_look_that_shows_only_a_part_says_no_end_it_didnt_see_and_none_of_its_own_unlisted() {
    let state = scratch("parts-ends");
    let mut here = crowded();
    pause::stop(&plan(), &state, "stop-all-1", "here", 1, &mut here).expect("stops");
    let mut tending = Tending::default();
    let mut told = |at: u64, here: &mut Machine| {
        let look = tended(&plan(), &state, at, here);
        tending.lines(&look, at)
    };
    let way = state.join("paused/stop-all-1.new");
    fs::create_dir_all(&way).expect("a folder in the record's way");
    here.units[13] = running("work-0-0.scope", "jobs.slice");
    let unnoted = told(2, &mut here);
    assert!(
        unnoted.len() == 1 && unnoted[0].starts_with("<4>couldn't note agents' work or timers"),
        "work started since that can't be written down is told: {unnoted:?}"
    );
    fs::remove_dir(&way).expect("the way cleared");
    here.refusing = Some(SECOND);
    let part = told(4, &mut here);
    assert!(
        part.len() == 2
            && part[0] == "paused agents' work started since: work-0-0.scope"
            && part[1].starts_with(&format!("<4>{AT_LOOK}; ")),
        "a look that shows a part notes the work in it, and doesn't say none started \
         since is left unnoted, as work in the part not shown would be: {part:?}"
    );
    here.refusing = Some("list-units --type=service,scope");
    let unlisted = told(6, &mut here);
    assert!(
        unlisted.len() == 1 && unlisted[0].starts_with("<4>couldn't list agents' work: "),
        "a look that couldn't list the work doesn't say every unit is shown again: \
         {unlisted:?}"
    );
    here.refusing = Some(SECOND);
    assert_eq!(
        told(8, &mut here),
        [
            "but for any among the running units systemd still doesn't show, agents' \
             work is listed again"
        ],
        "a look that shows a part again says the list's failing ended but for the part \
         not shown, whose own line is held back as told within the hour"
    );
    here.refusing = Some("list-units --type=service,scope");
    let again = told(9, &mut here);
    assert!(
        again.len() == 1
            && again[0].starts_with("<4>couldn't list agents' work: ")
            && again[0].ends_with("line 2 of at most 4 in the last hour"),
        "so the list failing after is told again, and the journal's last word isn't of \
         a part held: {again:?}"
    );
    here.refusing = None;
    assert_eq!(
        told(10, &mut here),
        [
            "none of agents' work or timers started since the stop is left unnoted",
            "agents' work is listed again",
            "systemd shows every running unit again"
        ],
        "the look that shows them all says each end"
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn a_look_that_takes_parts_says_no_more_of_the_work_than_that_it_is_listed() {
    let state = scratch("parts-taken-unfrozen");
    let mut here = crowded();
    pause::stop(&plan(), &state, "stop-all-1", "here", 1, &mut here).expect("stops");
    here.stuck.push("work-1-2.scope");
    here.refusing = Some(ALL);
    let look = tended(&plan(), &state, 2, &mut here);
    let whys = whys(&look);
    assert!(
        whys.len() == 2
            && whys[0] == IN_PARTS
            && whys[1].starts_with("couldn't freeze work-1-2.scope: "),
        "a look that took parts and couldn't freeze a unit says both, and its line of \
         the parts doesn't say the work is held: {whys:?}"
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn two_parts_refused_beside_one_shown_are_both_unshown() {
    let state = scratch("parts-two-unshown");
    let mut here = in_three();
    pause::stop(&plan(), &state, "stop-all-1", "here", 1, &mut here).expect("stops");
    for thawed in [LATE, "work-65-1.scope"] {
        here.unit(thawed).expect("frozen at the stop").frozen = false;
    }
    // Joel's own that fill the second part and end the third.
    here.refusing = Some("fill-");
    let look = tended(&plan(), &state, 2, &mut here);
    assert_eq!(
        (
            whys(&look),
            shows(&here),
            here.unit(LATE).map(|unit| unit.frozen),
            here.unit("work-65-1.scope").map(|unit| unit.frozen)
        ),
        (vec![AT_LOOK], 4, Some(true), Some(true)),
        "each part is asked, and the record's work in the later part refused is frozen \
         again as that in the first refused is"
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn a_parts_own_reason_ends_the_asking_or_doesnt_and_is_the_one_told() {
    let state = scratch("parts-own-reason");
    let mut here = Whole {
        machine: in_three(),
        why: "no answer in 6 s",
    };
    here.machine.refusing = Some(SECOND);
    let took = pause::stop(&plan(), &state, "stop-all-1", "here", 1, &mut here).expect("stops");
    assert_eq!(
        (
            shows(&here.machine),
            took[0].failed.as_slice(),
            froze(&state)
        ),
        (
            4,
            [at_stop(32, 66, "refused here")].as_slice(),
            work_and(&["work-65-1.scope"])
        ),
        "the show of them all got no answer and the second part was refused: the third \
         is asked all the same, and the part's reason is the one told"
    );
    let _ = fs::remove_dir_all(&state);
    let state = scratch("parts-own-wait");
    let mut here = Whole {
        machine: in_three(),
        why: "the bus is gone",
    };
    here.machine.refusing = Some(SECOND);
    here.machine.refusal = Some("no answer in 6 s");
    let took = pause::stop(&plan(), &state, "stop-all-1", "here", 1, &mut here).expect("stops");
    assert_eq!(
        (
            shows(&here.machine),
            took[0].failed.as_slice(),
            froze(&state)
        ),
        (
            3,
            [at_stop(34, 66, "no answer in 6 s")].as_slice(),
            work_and(&[])
        ),
        "and where the show of them all was refused and the second part got no answer, \
         the asking ends there"
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn where_no_part_is_shown_the_reason_told_is_the_show_of_them_alls() {
    let state = scratch("parts-whole-reason");
    let mut here = Whole {
        machine: crowded(),
        why: "the bus is gone",
    };
    here.machine.refusing = Some("--user show");
    let took = pause::stop(&plan(), &state, "stop-all-1", "here", 1, &mut here).expect("stops");
    assert_eq!(
        (shows(&here.machine), took[0].failed.as_slice()),
        (
            3,
            [
                "couldn't list agents' work: the bus is gone, so none is frozen until a \
                 look lists it"
                    .to_owned()
            ]
            .as_slice()
        ),
        "each part was refused in words of its own, and what is told is why the one \
         show failed, as before parts were asked"
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn a_show_that_takes_parts_is_journalled_once_and_ends_once_one_ask_shows_them() {
    let state = scratch("parts-taken-journalled");
    let mut here = crowded();
    pause::stop(&plan(), &state, "stop-all-1", "here", 1, &mut here).expect("stops");
    let mut tending = Tending::default();
    let mut told = |at: u64, here: &mut Machine| {
        let look = tended(&plan(), &state, at, here);
        tending.lines(&look, at)
    };
    here.refusing = Some(ALL);
    let taken: Vec<String> = (2..5).flat_map(|at| told(at, &mut here)).collect();
    assert_eq!(
        taken,
        [format!(
            "<4>{IN_PARTS}; told again hourly while it fails the same way, line 1 of at \
             most 4 in the last hour"
        )],
        "three looks that each took parts and showed them all cost one line"
    );
    here.refusing = Some(SECOND);
    let part = told(6, &mut here);
    assert!(
        part.len() == 1 && part[0].starts_with(&format!("<4>{AT_LOOK}; ")),
        "a look that shows only a part says that, and not that one ask shows them \
         again: {part:?}"
    );
    here.refusing = Some(ALL);
    assert_eq!(
        told(8, &mut here),
        ["systemd shows every running unit again"],
        "a look that takes parts and shows them all says so, and nothing more of the \
         parts it took, told within the hour"
    );
    here.refusing = None;
    assert_eq!(
        told(10, &mut here),
        ["systemd shows the running units in one ask again"],
        "and once one ask shows them, that is said"
    );
    let _ = fs::remove_dir_all(&state);
}
