//! The bounds on an ask, each held of a cell nobody leads and no person
//! drives, as nearly every session on a machine a node made is: asked
//! once a step, four a tick, none while the machine is too busy but one
//! idle two hours, none in a turn, none in the first hour of work of
//! its own, and none while a wait it named on its strip holds.

use super::super::here::Load;
use super::*;

/// The step each cell here names.
const STEP: &str = "Merge #12";

/// The `n`th cell nobody leads or drives, naming a step, its last turn
/// ended `idle` seconds before `NOW`.
fn cell(n: usize, idle: i64) -> Quiet {
    Quiet {
        address: format!("CELL{n:02}"),
        session: format!("s-{n}"),
        next: Some(STEP.into()),
        driven: Some(false),
        ..unled(NOW - idle)
    }
}

/// Whom `tells` ask, in the order they were asked. Nobody else may hear
/// of a cell nobody leads whose hypha names no asker.
fn asked(tells: &[Tell]) -> Vec<&str> {
    assert!(
        tells.iter().all(|tell| tell.wakes),
        "someone was told of a cell nobody leads, its hypha naming no asker: {tells:?}"
    );
    tells.iter().map(|tell| tell.to.as_str()).collect()
}

#[test]
fn a_cell_is_asked_once_of_a_step_and_again_of_another() {
    let mut told = Told::default();
    let s = cell(1, WAKE_AFTER);
    let first = due(std::slice::from_ref(&s), &mut told, NOW, clock);
    assert_eq!(asked(&first), ["CELL01"], "at `WAKE_AFTER` it wasn't asked");
    let later: Vec<i64> = (1..=30).map(|tick| NOW + tick * 300).collect();
    let again = ticks(&mut told, std::slice::from_ref(&s), &later);
    assert_eq!(
        asked(&again),
        Vec::<&str>::new(),
        "it was asked again of the step it had been asked of"
    );
    let other = Quiet {
        next: Some("Tell CGFUHT it merged".into()),
        ..s
    };
    let anew = ticks(&mut told, &[other], &[NOW + 31 * 300, NOW + 32 * 300]);
    assert_eq!(
        asked(&anew),
        ["CELL01"],
        "naming another step, it wasn't asked of it once"
    );
}

#[test]
fn four_are_asked_a_tick_the_longest_idle_first_and_the_rest_at_the_next() {
    let cells: Vec<Quiet> = (1..=6)
        .map(|n| {
            cell(
                n,
                WAKE_AFTER + 60 * i64::try_from(n).expect("a small number"),
            )
        })
        .collect();
    let mut told = Told::default();
    let first = due(&cells, &mut told, NOW, clock);
    assert_eq!(
        asked(&first),
        ["CELL06", "CELL05", "CELL04", "CELL03"],
        "a tick didn't ask four, the longest idle first"
    );
    let second = ticks(&mut told, &cells, &[NOW + 300]);
    assert_eq!(
        asked(&second),
        ["CELL02", "CELL01"],
        "the next tick didn't ask the two left"
    );
    let third = ticks(&mut told, &cells, &[NOW + 600]);
    assert_eq!(asked(&third), Vec::<&str>::new(), "one was asked twice");
}

/// How the journal's line opens on …587491 at 02:46Z on 17 December:
/// 42 on its 48 processors.
const BUSY: &str =
    "cadence: this machine's load is 42.38 on 48 processors, at or over half of them";

/// A tick at `now` that found its machine too busy, having read back
/// what the last kept: whom it asked, and what it told the journal.
fn busy_tick(told: &mut Told, cells: &[Quiet], now: i64) -> (Vec<String>, Vec<String>) {
    let busy = Load::parsed("42.38 27.06 30.08 30/3371 861", 48).expect("a load");
    assert!(
        busy.holds() && busy.said() == BUSY,
        "the load of the case holds nothing, or is said otherwise: {}",
        busy.said()
    );
    reread(told);
    told.notes.clear();
    told.loaded = Some(busy.said());
    let tells = due(cells, told, now, clock);
    assert!(told.loaded.is_none(), "the hold outlived its tick");
    let whom = asked(&tells).into_iter().map(str::to_owned).collect();
    (whom, told.notes.clone())
}

/// The cells numbered `from` to `to`, the `n`th idle `n` minutes longer
/// than `idle`.
fn cells(from: usize, to: usize, idle: i64) -> Vec<Quiet> {
    (from..=to)
        .map(|n| cell(n, idle + 60 * i64::try_from(n).expect("a small number")))
        .collect()
}

#[test]
fn a_machine_too_busy_holds_each_ask_of_a_cell_idle_under_two_hours() {
    let cells = cells(1, 5, WAKE_AFTER);
    let mut told = Told::default();
    let (whom, notes) = busy_tick(&mut told, &cells, NOW);
    assert_eq!(
        whom,
        Vec::<String>::new(),
        "a session idle under two hours was asked on a machine at or over half its processors"
    );
    assert_eq!(
        notes,
        [format!(
            "{BUSY}, so 5 idle sessions due an ask are held at this tick, asked at the first \
             tick under, or through it, one a tick, once idle two hours. None is idle two hours \
             yet, so none is asked through it."
        )],
        "the journal wasn't told how many were held and that none was asked through it"
    );
    assert!(
        told.woken.is_empty(),
        "a session unasked was counted asked: {:?}",
        told.woken
    );
    let under = ticks(&mut told, &cells, &[NOW + 300]);
    assert_eq!(
        asked(&under),
        ["CELL05", "CELL04", "CELL03", "CELL02"],
        "the first tick under the bound didn't ask the longest idle, four of them"
    );
}

#[test]
fn a_machine_too_busy_asks_the_longest_idle_of_those_idle_two_hours_one_a_tick() {
    // Three idle two hours and more, CELL03 the longest, and two idle
    // half an hour.
    let mut all = cells(1, 3, IDLE_FOR);
    all.extend(cells(4, 5, 1800));
    let mut told = Told::default();
    let (whom, notes) = busy_tick(&mut told, &all, NOW);
    assert_eq!(
        whom,
        ["CELL03"],
        "a busy machine's tick asked other than the one longest idle of those idle two hours"
    );
    assert_eq!(
        notes,
        [format!(
            "{BUSY}, so 4 idle sessions due an ask are held at this tick, asked at the first \
             tick under, or through it, one a tick, once idle two hours. One idle two hours or \
             more is asked through it, the longest idle."
        )],
        "the journal wasn't told how many were held and that one was asked through it"
    );
    let next: Vec<Vec<String>> = [300, 600, 900]
        .iter()
        .map(|after| busy_tick(&mut told, &all, NOW + after).0)
        .collect();
    assert_eq!(
        next,
        [vec!["CELL02".to_owned()], vec!["CELL01".to_owned()], vec![]],
        "the ticks after asked other than one each, the longest idle first, and none once \
         those left were idle under two hours"
    );
    let (_, notes) = busy_tick(&mut told, &all[..3], NOW + 1200);
    assert_eq!(
        notes,
        Vec::<String>::new(),
        "a busy tick with nobody due an ask told the journal it held some"
    );
    let under = ticks(&mut told, &all, &[NOW + 1500]);
    assert_eq!(
        asked(&under),
        ["CELL05", "CELL04"],
        "the first tick under the bound didn't ask the two it had held"
    );
}

#[test]
fn one_asked_through_a_busy_machine_obeys_every_other_spare() {
    // The longest idle named a wait on its strip an hour ago; the next
    // is in a turn; the third is the longest idle left to ask.
    let mut all = cells(1, 3, IDLE_FOR);
    all[2].waits = Some(NOW - 3600);
    all[1].listening = false;
    all[1].busy = true;
    let mut told = Told::default();
    let (whom, notes) = busy_tick(&mut told, &all, NOW);
    assert_eq!(
        whom,
        ["CELL01"],
        "one a wait or a turn spares was asked through a busy machine, or the one behind \
         them wasn't"
    );
    assert_eq!(
        notes,
        [format!(
            "{BUSY}, and the one idle session due an ask is asked through it, idle two hours \
             or more: none is held at this tick."
        )],
        "one spared its ask was counted held"
    );
}

#[test]
fn none_is_asked_in_a_turn_parked_or_where_its_pi_doesnt_run() {
    let cases: [(&str, Change); 3] = [
        ("one in a turn", |s| {
            s.listening = false;
            s.busy = true;
        }),
        ("one parked", |s| s.listening = false),
        ("one whose pi doesn't run here", |s| s.running = false),
    ];
    for (which, change) in cases {
        let mut s = cell(1, WAKE_AFTER);
        change(&mut s);
        let ats: Vec<i64> = (0..=30).map(|tick| NOW + tick * 300).collect();
        let tells = ticks(&mut Told::default(), &[s], &ats);
        assert!(tells.is_empty(), "{which} was asked or told of: {tells:?}");
    }
    let at_rest = due(&[cell(1, WAKE_AFTER)], &mut Told::default(), NOW, clock);
    assert_eq!(
        asked(&at_rest),
        ["CELL01"],
        "one at rest wasn't asked, so the rows above show nothing"
    );
}

#[test]
fn work_of_its_own_spares_a_cell_the_first_hour_of_its_spell_and_no_longer() {
    let working = |idle: i64| Quiet {
        jobs: jobs(&["1797474686:j10"]),
        ..cell(1, idle)
    };
    for (idle, why) in [
        (WAKE_AFTER, "at `WAKE_AFTER`"),
        (WORKS_AT_MOST - 1, "a second short of `WORKS_AT_MOST`"),
    ] {
        let tells = due(&[working(idle)], &mut Told::default(), NOW, clock);
        assert!(
            tells.is_empty(),
            "{why}, with work of its own out, it was asked: {tells:?}"
        );
    }
    let tells = due(&[working(WORKS_AT_MOST)], &mut Told::default(), NOW, clock);
    assert_eq!(asked(&tells), ["CELL01"], "an hour on, it wasn't asked");
    assert!(
        tells[0].text.contains(
            "its last turn ended at t96400, and background work of its own has run all that \
             while, which may be what it waits on. No orchestrator is named"
        ),
        "its ask doesn't say its work ran the whole hour: {}",
        tells[0].text
    );
}

#[test]
fn a_wait_named_on_its_strip_spares_a_cell_two_hours_from_that_line() {
    // Its last turn ended half an hour before the tick; its strip named
    // what it waits on five minutes after that.
    let named = NOW - 1500;
    let waiting = |at: i64| {
        let s = Quiet {
            waits: Some(named),
            ..cell(1, 1800)
        };
        due(&[s], &mut Told::default(), at, clock)
    };
    for (at, why) in [
        (NOW, "twenty-five minutes into its wait"),
        (
            named + WAIT_HOLDS - 1,
            "a second short of two hours from the line",
        ),
    ] {
        let tells = waiting(at);
        assert!(
            tells.is_empty(),
            "{why}, it was asked or told of: {tells:?}"
        );
    }
    assert_eq!(
        asked(&waiting(named + WAIT_HOLDS)),
        ["CELL01"],
        "two hours from the line, it wasn't asked"
    );
}
