//! What a reading's pack makes of the runs machines say they hold
//! unplaced: their cores count whole beside the cores taken, a long
//! wait or an old word stops one fewer, one more says how many, and
//! the sentence and an hour's line say them.

use serde_json::{Value, json};

use super::{Followed, Machine, Session, goes, machine, now, pack, pressed, read, unheld};
use crate::balance::{over, said, stretch_said};
use crate::facts::Readiness;

mod at_once;
mod over_hours;
mod short_of_none;
mod whose_word;

/// A machine that costs nothing and places runs, saying `age`
/// seconds before now that it holds `runs` of `cores` cores
/// unplaced, the one held longest for `longest` seconds.
fn hub(runs: u32, cores: u32, longest: u64, age: i64) -> Machine {
    let mut hub = machine("heron", 0, 0.0, 40, 0);
    hub.declared
        .get_or_insert_with(Default::default)
        .costs_money = false;
    let said_at = (now() - jiff::SignedDuration::from_secs(age)).to_string();
    let held = json!({
        "said_at": said_at, "runs": runs, "cores": cores, "longest_seconds": longest
    });
    hub.unplaced = serde_json::from_value(held).expect("what a machine holds unplaced");
    hub
}

/// `hub`, named `name`, saying too that its placer's list is `short`
/// this many machines of what its runs need.
fn listing(mut hub: Machine, name: &str, short: u32) -> Machine {
    let mut held = serde_json::to_value(&hub.unplaced).expect("what it holds");
    held["machines_short"] = json!(short);
    hub.unplaced = serde_json::from_value(held).expect("what a machine holds unplaced");
    name.clone_into(&mut hub.name);
    hub
}

/// Four machines of ninety-six cores that cost money, osprey taking
/// `taken` of its own, skiff holding the fewest sessions, and
/// `beside` them the machines that cost nothing. With none unplaced
/// they fit on one fewer while forty-eight or fewer are taken and
/// want one more past ninety-six.
fn four(taken: u32, beside: Vec<Machine>) -> Vec<Machine> {
    let mut four = vec![
        machine("osprey", taken, 0.0, 40, 2),
        machine("skiff", 0, 0.0, 40, 1),
        machine("tern", 0, 0.0, 40, 2),
        machine("wren", 0, 0.0, 40, 3),
    ];
    four.extend(beside);
    four
}

/// The verdict of the four with twenty-one cores taken beside a hub
/// that just said it holds one run of `cores`, waiting `longest`
/// seconds.
fn verdict_holding(cores: u32, longest: u64) -> Value {
    pack(&four(21, vec![hub(1, cores, longest, 0)]))["verdict"].clone()
}

// A run the hub holds for want of a door was counted nowhere, so the
// machines read as idle while work queued for them.
#[test]
fn the_cores_of_runs_held_unplaced_count_whole_beside_the_cores_taken() {
    assert_eq!(
        [27, 28, 76].map(|cores| verdict_holding(cores, 60)),
        [json!("one_fewer"), json!("as_is"), json!("as_is")],
        "twenty-one taken and twenty-seven held fill a half of the one left with skiff \
         gone and twenty-eight don't; a run held a minute asks for no machine, however \
         many cores it wants"
    );
    assert_eq!(
        [75, 76].map(|cores| verdict_holding(cores, 900)),
        [json!("as_is"), json!("one_more")],
        "once a run has waited a quarter of an hour what is held asks for one more: \
         seventy-five beside the taken fill a half of two and seventy-six don't"
    );
    assert_eq!(
        pack(&four(21, vec![hub(1, 76, 60, 0)]))["cores_taken"],
        json!(21.0),
        "what is held is taken by no machine, so the cores taken stay those measured"
    );
}

#[test]
fn what_is_held_is_summed_over_each_ready_machine_that_says_it_weighed_or_not() {
    let mut weighed = machine("osprey", 0, 0.0, 40, 2);
    weighed.unplaced = hub(1, 8, 120, 0).unplaced;
    let mut gone = hub(4, 50, 700, 0);
    gone.name = "egret".to_owned();
    gone.state = Readiness::Stopped;
    let mut machines = four(0, vec![hub(2, 16, 30, 0), gone]);
    machines[0] = weighed;
    assert_eq!(
        pack(&machines)["unplaced"],
        json!({
            "runs": 3, "cores": 24, "longest_seconds": 120, "said_by": ["osprey", "heron"]
        }),
        "the hub that costs nothing and the machine weighed are summed, the longest wait \
         of the two said, and one stopped counts as none"
    );
    assert_eq!(
        pack(&four(0, Vec::new())).get("unplaced"),
        None,
        "where no machine says it, a line leaves it out"
    );
}

#[test]
fn one_fewer_is_not_said_while_a_run_has_waited_a_quarter_of_an_hour() {
    let waited = |longest: u64| pack(&four(0, vec![hub(1, 8, longest, 0)]))["verdict"].clone();
    assert_eq!(
        [899, 900].map(waited),
        [json!("one_fewer"), json!("as_is")],
        "eight cores fit with skiff gone either way: a run not taken in nine hundred \
         seconds says the machines there are haven't served it"
    );
}

#[test]
fn a_word_of_what_is_held_said_too_long_ago_stops_one_fewer_and_is_said_as_stale() {
    let aged = |age: i64| {
        let pack = pack(&four(0, vec![hub(1, 8, 60, age)]));
        (
            pack["verdict"].clone(),
            pack["unplaced"].get("stale").cloned(),
        )
    };
    let mut unread = hub(1, 8, 60, 0);
    unread.unplaced.as_mut().expect("held").said_at = "a while ago".to_owned();
    let unread = pack(&four(0, vec![unread]));
    assert_eq!(
        (
            [600, 601, -601].map(aged),
            unread["verdict"].clone(),
            unread["unplaced"].clone()
        ),
        (
            [
                (json!("one_fewer"), None),
                (json!("as_is"), Some(json!(true))),
                (json!("as_is"), Some(json!(true)))
            ],
            json!("as_is"),
            json!({
                "runs": 1, "cores": 8, "longest_seconds": 60, "stale": true,
                "said_by": ["heron"]
            })
        ),
        "six hundred seconds either way is gone by; past it, or said at no time read, \
         what is held may have grown, so its cores still count and nothing goes"
    );
}

#[test]
fn one_more_says_how_many_machines_worth_the_cores_are_short() {
    let listed = |held: u32| listing(hub(1, held, 900, 0), "heron", 9);
    let more = |held: u32| pack(&four(21, vec![listed(held)]))["more"].clone();
    assert_eq!(
        [27, 76, 123, 124, 172].map(more),
        [Value::Null, json!(1), json!(1), json!(2), json!(3)],
        "a machine more adds forty-eight to what may be filled: ninety-seven needed of \
         ninety-six is one short, a hundred and forty-five two, a hundred and \
         ninety-three three, and no verdict but one more says a number"
    );
    let full: Vec<Machine> = four(0, Vec::new()).into_iter().map(pressed).collect();
    let full = pack(&full);
    assert_eq!(
        (full["verdict"].clone(), full["more"].clone()),
        (json!("one_more"), json!(1)),
        "where none has space and no core is short, one is wanted"
    );
}

// Counted by cores alone a queue of hundreds reads as ten machines
// short, and nothing would start ten.
#[test]
fn one_more_is_held_to_what_the_placers_lists_are_short_of() {
    let queue = || hub(44, 552, 1444, 0);
    let said = |beside: Vec<Machine>| {
        let pack = pack(&four(21, beside));
        let short = pack["unplaced"].get("machines_short").cloned();
        (pack["verdict"].clone(), pack["more"].clone(), short)
    };
    let one_more =
        |more: u32, short: Option<u32>| (json!("one_more"), json!(more), short.map(Value::from));
    assert_eq!(
        [
            said(vec![queue()]),
            said(vec![listing(queue(), "heron", 3)]),
            said(vec![listing(queue(), "heron", 0)]),
            said(vec![listing(hub(1, 124, 900, 0), "heron", 5)]),
            said(vec![
                listing(queue(), "heron", 2),
                listing(queue(), "egret", 1)
            ]),
        ],
        [
            one_more(1, None),
            one_more(3, Some(3)),
            (json!("as_is"), Value::Null, Some(json!(0))),
            one_more(2, Some(5)),
            one_more(3, Some(3)),
        ],
        "four hundred and seventy-seven cores short on no list say one and no number; \
         a list three short says three, where the cores alone are ten machines, and \
         one short of none asks for no machine; a list short of more than the cores are raises \
         nothing; and two lists are summed"
    );
}

#[test]
fn those_that_could_go_together_are_fewer_by_what_is_held_unplaced() {
    let six = |beside: Vec<Machine>| {
        let mut six = four(0, beside);
        six.push(machine("avocet", 0, 0.0, 40, 4));
        six.push(machine("bittern", 0, 0.0, 40, 5));
        pack(&six)["fewer"].clone()
    };
    let holding = |cores: u32| six(vec![hub(1, cores, 60, 0)]);
    assert_eq!(
        (six(Vec::new()), holding(48), holding(49)),
        (json!(4), json!(3), json!(2)),
        "six idle spare all but two; forty-eight held fill a half of the one left past \
         the two set aside with three gone, and forty-nine don't"
    );
}

/// What the watch holds after `times` readings more of the four idle
/// beside `hub`.
fn held_after(followed: &mut Followed, times: usize, hub: Option<Machine>) -> Value {
    followed.held_after(times, &four(0, hub.into_iter().collect()))
}

#[test]
fn a_watch_spares_one_fewer_through_the_ten_readings_after_a_long_wait() {
    let mut followed = Followed::seasoned();
    held_after(&mut followed, 1, Some(hub(1, 8, 900, 0)));
    let served = || Some(hub(0, 0, 0, 0));
    assert_eq!(
        (
            held_after(&mut followed, 9, served()),
            held_after(&mut followed, 1, served())
        ),
        (unheld(9), goes("skiff", 10)),
        "nine readings of one fewer aren't held while the one that waited long is \
         among the last ten, and the tenth is"
    );
}

#[test]
fn a_watch_spares_one_fewer_while_a_machine_that_said_what_it_held_says_it_no_more() {
    let mut followed = Followed::seasoned();
    held_after(&mut followed, 1, Some(hub(0, 0, 0, 0)));
    assert_eq!(
        (
            held_after(&mut followed, 9, None),
            held_after(&mut followed, 1, None)
        ),
        (unheld(10), goes("skiff", 10)),
        "a hub gone quiet may hold anything, so nothing goes until ten minutes have \
         passed with none saying it"
    );
}

/// The sentence a reading of `machines` says of the pack, on one
/// line.
pub(super) fn sentence(machines: &[Machine]) -> String {
    let no_sessions: [Session; 0] = [];
    let drawn = said(&read(machines, &no_sessions, now()), "a realm", 4000, false);
    drawn.split_whitespace().collect::<Vec<_>>().join(" ")
}

#[test]
fn the_sentence_says_what_is_held_unplaced_after_the_figures() {
    let many = sentence(&four(21, vec![hub(3, 24, 120, 0)]));
    let one = sentence(&four(21, vec![hub(1, 1, 30, 601)]));
    let none = sentence(&four(21, vec![hub(0, 0, 0, 0)]));
    assert!(
        many.contains("; 3 runs of 24 cores are held unplaced, the longest for 120 s"),
        "the runs, their cores and the longest wait follow the figures: {many}"
    );
    assert!(
        one.contains("; 1 run of 1 core is held unplaced, for 30 s, as last said, over ten")
            && !none.contains("unplaced"),
        "one run reads as one, a stale word is said so, and none held says nothing: \
         {one} / {none}"
    );
}

#[test]
fn the_sentence_says_how_many_more_are_wanted_and_what_the_held_want() {
    let listed = listing(hub(5, 124, 900, 0), "heron", 9);
    let two = sentence(&four(21, vec![listed]));
    assert!(
        two.contains(
            "want 2 more, since 21 of their 384 cores are taken and runs held unplaced \
             want 124 more, more than 96, half of those left with 192 set aside"
        ),
        "the number wanted and the cores the held runs want are both said: {two}"
    );
}

#[test]
fn an_hours_line_says_the_most_cores_any_reading_needed() {
    let no_sessions: [Session; 0] = [];
    let minute = |minute: i64, held: u32| {
        let mut reading = read(&four(21, vec![hub(1, held, 60, 0)]), &no_sessions, now());
        reading.at = (now() + jiff::SignedDuration::from_mins(minute)).to_string();
        reading
    };
    let readings = [minute(1, 8), minute(2, 76), minute(3, 0)];
    let stretch = over(&readings, now(), 1).expect("a stretch");
    assert_eq!(
        serde_json::to_value(&stretch).expect("a stretch")["needed"],
        json!({"at": readings[1].at, "cores": 97.0, "unplaced": 76}),
        "the reading with the most taken and held together, with how many were held"
    );
    let line = stretch_said(&stretch, "a realm");
    assert!(
        line.contains("; at most 97 cores needed at 23:41Z, 76 of them held unplaced"),
        "the line says the most needed, when, and how much of it was held: {line}"
    );
}
