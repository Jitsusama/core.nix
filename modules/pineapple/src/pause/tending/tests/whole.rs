//! What the journal is told of a tend that fails whole and of looks
//! passed over, and of each one's end.

use super::*;

/// A look passed over, the pause folder held.
fn passed() -> Tended {
    Tended {
        skipped: true,
        ..Tended::default()
    }
}

/// What looks passed over each half minute from `from` to `to` say.
fn passed_each(tending: &mut Tending, from: u64, to: u64) -> Vec<String> {
    (from..=to)
        .step_by(30_000)
        .flat_map(|at| tending.lines(&passed(), at))
        .collect()
}

/// `over` as it is said where the hour's lines of `what` are spent.
fn spent(over: &str, what: &str) -> String {
    format!(
        "{over}, though the hour's 4 lines of {what} are spent, so more of it goes untold \
         until the oldest of them is an hour old"
    )
}

const WHY: &str = "<4>couldn't tend what a stop paused: the pause folder can't be opened";

fn failed() -> io::Result<Tended> {
    Err(io::Error::other("the pause folder can't be opened"))
}

#[test]
fn a_tend_that_keeps_failing_whole_is_told_hourly_and_its_end_once() {
    let mut tending = Tending::default();
    assert_eq!(
        tending.told(&failed(), 0),
        vec![rationed(WHY, 1)],
        "a tend that fails whole is told, saying how it is rationed"
    );
    assert!(
        tending.told(&failed(), 1000).is_empty()
            && tending.told(&Ok(passed()), 2000).is_empty()
            && tending.told(&failed(), 60 * MINUTE - 1).is_empty(),
        "and not at each look after, a look passed over between them or not"
    );
    assert_eq!(
        tending.told(&failed(), 60 * MINUTE),
        vec![rationed(WHY, 1)],
        "but again an hour on"
    );
    assert!(
        tending.told(&failed(), 60 * MINUTE + 1000).is_empty(),
        "and held back again after"
    );
    assert_eq!(
        (
            tending.told(&Ok(Tended::default()), 61 * MINUTE),
            tending.told(&Ok(Tended::default()), 61 * MINUTE + 1000)
        ),
        (vec![TENDED.to_owned()], Vec::new()),
        "the first tend that looks says the failing is over, once, though the looks \
         before it were held back"
    );
    assert_eq!(
        tending.told(&failed(), 62 * MINUTE),
        vec![rationed(WHY, 2)],
        "so the same failure after it is told at once, as the hour's second line"
    );
    let newline = Err(io::Error::other("one\n<3>two"));
    assert_eq!(
        Tending::default().told(&newline, 0),
        vec![rationed(
            "<4>couldn't tend what a stop paused: one; <3>two",
            1
        )],
        "why it failed is told on one line, so its words write no line of their own"
    );
}

#[test]
fn a_tend_failing_and_looking_by_turns_says_when_its_lines_are_spent() {
    let mut tending = Tending::default();
    let lines: Vec<String> = (0..20)
        .flat_map(|look| {
            let at = look * 2000;
            let mut lines = tending.told(&failed(), at);
            lines.extend(tending.told(&Ok(Tended::default()), at + 1000));
            lines
        })
        .collect();
    assert_eq!(
        lines,
        [
            rationed(WHY, 1),
            TENDED.to_owned(),
            rationed(WHY, 2),
            TENDED.to_owned(),
            rationed(WHY, 3),
            TENDED.to_owned(),
            rationed(WHY, 4),
            spent(TENDED, "its failing"),
        ],
        "a tend that fails and looks by turns costs four lines an hour and their four \
         ends, the last saying a failure after it goes untold, and the end of one that \
         went untold is unsaid"
    );
    assert!(
        tending.told(&failed(), 41_000).is_empty()
            && tending.told(&Ok(Tended::default()), 42_000).is_empty(),
        "so the journal's last word on it isn't that it is tended while it fails untold"
    );
}

#[test]
fn an_end_says_the_hours_lines_are_spent_only_while_they_are() {
    let mut tending = Tending::default();
    let told: usize = (0..4)
        .map(|way| {
            let why = io::Error::other(format!("try {way}"));
            tending.told(&Err(why), way * 10 * MINUTE).len()
        })
        .sum();
    assert_eq!(told, 4, "four ways of failing are each told");
    assert_eq!(
        tending.lines(&Tended::default(), 61 * MINUTE),
        vec![TENDED.to_owned()],
        "an end after the first of them is an hour old says nothing of lines spent"
    );
    assert_eq!(
        tending.told(&failed(), 61 * MINUTE + 2000),
        vec![rationed(WHY, 4)],
        "as a failure coming back is told at once"
    );
}

#[test]
fn looks_passed_over_for_minutes_on_end_are_told_hourly_and_their_end_once() {
    let mut tending = Tending::default();
    assert!(
        passed_each(&mut tending, MINUTE, 6 * MINUTE - 30_000).is_empty()
            && tending.lines(&passed(), 6 * MINUTE - 1).is_empty(),
        "a look passed over says nothing while a stop or a resume may still be under way"
    );
    assert_eq!(
        tending.lines(&passed(), 6 * MINUTE),
        vec![rationed(UNLOOKED, 1)],
        "five minutes of them are told, saying what that leaves open and how it is rationed"
    );
    assert!(
        passed_each(&mut tending, 6 * MINUTE + 30_000, 66 * MINUTE - 30_000).is_empty()
            && tending.lines(&passed(), 66 * MINUTE - 1).is_empty(),
        "and not at each look after"
    );
    assert_eq!(
        tending.lines(&passed(), 66 * MINUTE),
        vec![rationed(UNLOOKED, 1)],
        "but again an hour on"
    );
    assert!(
        tending.lines(&passed(), 66 * MINUTE + 2000).is_empty(),
        "and held back again after"
    );
    assert_eq!(
        (
            tending.lines(&Tended::default(), 67 * MINUTE),
            tending.lines(&Tended::default(), 67 * MINUTE + 1)
        ),
        (vec![LOOKED.to_owned()], Vec::new()),
        "the first look that isn't passed over says so, once, though the looks before \
         it were held back"
    );
    assert!(
        passed_each(&mut tending, 68 * MINUTE, 73 * MINUTE - 30_000).is_empty()
            && tending.lines(&passed(), 73 * MINUTE - 1).is_empty(),
        "and the five minutes are counted afresh from the next look passed over"
    );
    assert_eq!(
        tending.lines(&passed(), 73 * MINUTE),
        vec![rationed(UNLOOKED, 2)],
        "so those are told as the hour's second line"
    );
    let mut both = Tending::default();
    assert!(
        both.told(&failed(), 0).len() == 1 && passed_each(&mut both, 30_000, 330_000).len() == 1,
        "a failed tend and then five minutes of looks passed over are each told"
    );
    assert_eq!(
        both.lines(&Tended::default(), 332_000),
        vec![LOOKED.to_owned(), TENDED.to_owned()],
        "and the look that ends both says each is over"
    );
    let mut spells = Tending::default();
    let ends: Vec<String> = (0..4)
        .flat_map(|spell| {
            let from = spell * 6 * MINUTE;
            let told = passed_each(&mut spells, from, from + 5 * MINUTE);
            assert_eq!(
                told.len(),
                1,
                "each spell of five minutes is told: {told:?}"
            );
            spells.lines(&Tended::default(), from + 5 * MINUTE + 2000)
        })
        .collect();
    assert_eq!(
        ends,
        [
            LOOKED.to_owned(),
            LOOKED.to_owned(),
            LOOKED.to_owned(),
            spent(LOOKED, "looks passed over"),
        ],
        "the end of the hour's fourth spell says more of them goes untold"
    );
    let mut brief = Tending::default();
    assert!(
        passed_each(&mut brief, 0, 4 * MINUTE).is_empty()
            && brief
                .lines(&Tended::default(), 4 * MINUTE + 30_000)
                .is_empty()
            && passed_each(&mut brief, 5 * MINUTE, 9 * MINUTE).is_empty(),
        "looks passed over for less say nothing, nor does the look after them, and a \
         look that looked between two passed over starts the count again"
    );
}

#[test]
fn looks_passed_over_are_counted_through_a_clock_that_steps() {
    let mut back = Tending::default();
    assert!(
        back.lines(&passed(), 10 * MINUTE).is_empty()
            && passed_each(&mut back, 2 * MINUTE, 7 * MINUTE - 30_000).is_empty()
            && back.lines(&passed(), 7 * MINUTE - 1).is_empty(),
        "a clock stepped back counts the five minutes from the step"
    );
    assert_eq!(
        back.lines(&passed(), 7 * MINUTE),
        vec![rationed(UNLOOKED, 1)],
        "so they are told five minutes after it at most"
    );
    let mut nudged = Tending::default();
    assert!(
        passed_each(&mut nudged, 0, 4 * MINUTE).is_empty()
            && nudged.lines(&passed(), 4 * MINUTE - 1000).is_empty()
            && passed_each(&mut nudged, 4 * MINUTE, 5 * MINUTE - 30_000).is_empty()
            && nudged.lines(&passed(), 5 * MINUTE - 1).is_empty(),
        "a clock stepped back by less than was counted keeps the count"
    );
    assert_eq!(
        nudged.lines(&passed(), 5 * MINUTE),
        vec![rationed(UNLOOKED, 1)],
        "so they are told five minutes from the first, not from each nudge"
    );
    let mut forward = Tending::default();
    assert!(
        forward.lines(&passed(), 0).is_empty()
            && forward.lines(&passed(), 5 * MINUTE).is_empty()
            && passed_each(&mut forward, 5 * MINUTE + 30_000, 10 * MINUTE - 30_000).is_empty(),
        "two looks passed over more than a minute apart, the clock stepped forward or \
         the machine asleep between them, aren't read as minutes of looks passed over"
    );
    assert_eq!(
        (
            forward.lines(&passed(), 10 * MINUTE - 1),
            forward.lines(&passed(), 10 * MINUTE)
        ),
        (Vec::new(), vec![rationed(UNLOOKED, 1)]),
        "the five minutes are counted from the look after the step"
    );
    let mut edge = Tending::default();
    assert!(
        edge.lines(&passed(), 0).is_empty()
            && passed_each(&mut edge, MINUTE, 4 * MINUTE).is_empty(),
        "looks a minute apart are still on end"
    );
    assert_eq!(
        edge.lines(&passed(), 5 * MINUTE),
        vec![rationed(UNLOOKED, 1)],
        "so five minutes of those are told"
    );
    let mut stalled = Tending::default();
    assert!(
        passed_each(&mut stalled, 0, 4 * MINUTE).is_empty()
            && passed_each(&mut stalled, 10 * MINUTE, 10 * MINUTE + 30_000).is_empty()
            && stalled.lines(&passed(), 11 * MINUTE - 1).is_empty(),
        "a gap after four minutes of looks passed over is left out of the count"
    );
    assert_eq!(
        stalled.lines(&passed(), 11 * MINUTE),
        vec![rationed(UNLOOKED, 1)],
        "and the four minutes before it are kept, so a minute more is told"
    );
    let mut apart = Tending::default();
    assert!(
        apart.lines(&passed(), 0).is_empty()
            && apart.lines(&passed(), MINUTE + 1).is_empty()
            && passed_each(&mut apart, MINUTE + 30_001, 5 * MINUTE + 30_001).is_empty(),
        "and looks a moment more than a minute apart are not"
    );
    assert_eq!(
        apart.lines(&passed(), 6 * MINUTE + 1),
        vec![rationed(UNLOOKED, 1)],
        "so the five minutes are counted from the second"
    );
}

#[test]
fn a_tend_that_fails_whole_ends_the_looks_passed_over() {
    let mut tending = Tending::default();
    assert!(
        tending.lines(&passed(), 0).is_empty(),
        "a look passed over starts the count"
    );
    assert_eq!(
        tending.told(&failed(), 30_000),
        vec![rationed(WHY, 1)],
        "a tend that fails whole is told"
    );
    assert!(
        passed_each(&mut tending, MINUTE, 5 * MINUTE + 30_000).is_empty(),
        "and wasn't passed over, so the five minutes are counted from the look after it"
    );
    assert_eq!(
        tending.lines(&passed(), 6 * MINUTE),
        vec![rationed(UNLOOKED, 1)],
        "and told five minutes from there"
    );
    assert_eq!(
        tending.told(&failed(), 6 * MINUTE + 2000),
        vec![format!(
            "<4>{LOOKED}, but tending what a stop paused fails, the line for that held \
             back by a ration of its own: the pause folder can't be opened"
        )],
        "a tend that fails after looks told as passed over says those are over and, its \
         own line held back by its ration, that it fails, so the journal's last word \
         isn't that all is well"
    );
    assert!(
        tending.told(&failed(), 6 * MINUTE + 4000).is_empty(),
        "once, the looks after held back as before"
    );
    assert_eq!(
        tending.lines(&Tended::default(), 6 * MINUTE + 6000),
        vec![TENDED.to_owned()],
        "and the tend that looks after says the failing is over"
    );
    let mut ended = Tending::default();
    let turns: usize = (0..4)
        .map(|turn| {
            let told = ended.told(&failed(), turn * 4000).len();
            told + ended.lines(&Tended::default(), turn * 4000 + 2000).len()
        })
        .sum();
    assert_eq!(turns, 8, "four turns of failing and looking are each told");
    assert!(
        passed_each(&mut ended, MINUTE, 6 * MINUTE).len() == 1,
        "looks then passed over are told"
    );
    let other = Err(io::Error::other("its record can't be written"));
    assert_eq!(
        ended.told(&other, 6 * MINUTE + 2000),
        vec![format!(
            "<4>{LOOKED}, but tending what a stop paused fails, the line for that held \
             back by a ration of its own: its record can't be written"
        )],
        "and their end by a tend that fails in words not told before, whose own line \
         the hour's four hold back, as the one line says"
    );
    assert_eq!(
        ended.lines(&Tended::default(), 6 * MINUTE + 4000),
        vec![spent(TENDED, "its failing")],
        "that one line told the failing though its last end was said, so its end is \
         said again: the journal's last word would otherwise be that it still fails"
    );
    let mut fresh = Tending::default();
    assert!(
        passed_each(&mut fresh, 0, 5 * MINUTE).len() == 1,
        "five minutes of looks passed over are told"
    );
    assert_eq!(
        fresh.told(&failed(), 5 * MINUTE + 2000),
        vec![LOOKED.to_owned(), rationed(WHY, 1)],
        "and a tend that then fails whole says they are over before why it failed"
    );
}

#[test]
fn the_one_line_keeps_the_two_rations_apart_and_the_looks_line_reads_whole() {
    let mut tending = Tending::default();
    assert_eq!(
        tending.told(&failed(), 0).len(),
        1,
        "a tend that fails whole is told"
    );
    let said: Vec<Vec<String>> = (0..4)
        .map(|spell| {
            let from = MINUTE + spell * 6 * MINUTE;
            let mut told = passed_each(&mut tending, from, from + 5 * MINUTE);
            told.extend(tending.told(&failed(), from + 5 * MINUTE + 2000));
            told
        })
        .collect();
    let fails = "but tending what a stop paused fails, the line for that held back by a \
                 ration of its own: the pause folder can't be opened";
    assert_eq!(
        said[0],
        [
            "<4>what a stop paused has gone unlooked at for five minutes or more: its \
             lock is held, paused/.lock in pineapple's state folder, as by a stop or a \
             resume that hangs, so while a stop-all stands nothing agents start is \
             paused and nothing it paused that has since come loose is paused again, a \
             resume said meanwhile ends it here but leaves what it paused, and the stop \
             on each machine it reached, as they are until the lock is let go, and a \
             new stop-all, where none stands, waits on the same lock; told again hourly \
             while it fails the same way, line 1 of at most 4 in the last hour"
                .to_owned(),
            format!("<4>{LOOKED}, {fails}"),
        ],
        "five minutes of looks passed over are told in these words, and their end by \
         a tend still failing in the one line"
    );
    assert_eq!(
        said[3],
        [
            rationed(UNLOOKED, 4),
            format!("<4>{}, {fails}", spent(LOOKED, "looks passed over")),
        ],
        "the fourth spell's end says the lines of looks passed over are spent, and \
         that the failure's line is held back by a ration of its own"
    );
}
