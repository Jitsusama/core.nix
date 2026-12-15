//! The tests of the silence the switch's reader keeps: since when, how
//! long of it the reader heard, and the one line the journal is told once
//! that's long, replayed round by round, across sleeps and trips away, and
//! through a real file across restarts.

use std::path::PathBuf;

use super::*;

/// A round at `read_at` that found the switch `state`, its pages silent
/// where it isn't answering.
fn round(state: SourceState, read_at: u64) -> Report {
    Report {
        schema: switch::SCHEMA.into(),
        read_at,
        state,
        reason: (state != SourceState::Answering)
            .then(|| format!("its System Info page {}: it timed out", switch::NO_ANSWER)),
        status: None,
        answered_at: None,
        since: None,
        silent_for: None,
        hardware: None,
        address: None,
    }
}

/// A round at `read_at` that found a stranger at the switch's address.
fn stranger(read_at: u64) -> Report {
    Report {
        reason: Some("its address answers from another, so what it serves isn't read".into()),
        ..round(SourceState::Unreachable, read_at)
    }
}

/// A round each minute from `from` to `until`, both included, each made by
/// `made` from its minute, as the reader makes them while it's awake.
fn minutely(from: u64, until: u64, made: impl Fn(u64) -> Report) -> Vec<Report> {
    (from..=until).step_by(60).map(made).collect()
}

/// The spell after each of `rounds` in turn, from `spell`, all made at
/// home, and every line the journal was told on the way.
fn replayed(spell: Spell, rounds: &[Report]) -> (Spell, Vec<String>) {
    rounds
        .iter()
        .fold((spell, Vec::new()), |(spell, mut told), said| {
            let (spell, line) = spell.after(said, true);
            told.extend(line);
            (spell, told)
        })
}

/// When the switch last answered in each test's story.
const ANSWERED: u64 = 1_000;
const HOUR: u64 = switch::SILENT_FOR;

#[test]
fn a_silence_is_told_once_at_an_hour_with_when_it_last_answered() {
    use SourceState::{Answering, Unreachable};
    let mut rounds = vec![round(Answering, ANSWERED)];
    rounds.extend(minutely(ANSWERED + 60, ANSWERED + 60 + 2 * HOUR, |at| {
        round(Unreachable, at)
    }));
    let (spell, told) = replayed(Spell::default(), &rounds);
    assert_eq!(
        spell.since,
        Some(ANSWERED + 60),
        "the silence began somewhere other than its first round"
    );
    assert_eq!(
        spell.answered_at,
        Some(ANSWERED),
        "the last answer was lost"
    );
    assert_eq!(
        told,
        vec![
            "the switch hasn't answered for 1 h, and last answered 1 h 1 m ago; at home, \
             turning it off and on at its plug mends that, as its pages can stop while it \
             still switches"
                .to_owned()
        ],
        "a long silence wasn't told exactly once, at its hour"
    );
}

#[test]
fn a_silence_of_another_kind_begins_anew_and_a_signed_out_one_is_never_told() {
    use SourceState::{SignedOut, Unreachable};
    let mut rounds = minutely(0, HOUR, |at| round(Unreachable, at));
    rounds.extend(minutely(HOUR + 60, 3 * HOUR, |at| round(SignedOut, at)));
    let (spell, told) = replayed(Spell::default(), &rounds);
    assert_eq!(
        spell.since,
        Some(HOUR + 60),
        "signing out didn't begin anew"
    );
    assert_eq!(
        told.len(),
        1,
        "a signed-out switch, which wants its password, was told as wanting hands: {told:?}"
    );
    assert!(
        told[0].ends_with("its pages can stop while it still switches"),
        "the reader never said what mends a switch it never heard from: {told:?}"
    );
}

#[test]
fn an_answer_ends_the_silence_so_the_next_is_told_again() {
    use SourceState::{Answering, Unreachable};
    let mut rounds = minutely(0, HOUR, |at| round(Unreachable, at));
    rounds.push(round(Answering, HOUR + 60));
    rounds.extend(minutely(HOUR + 120, 2 * HOUR + 120, |at| {
        round(Unreachable, at)
    }));
    let (spell, told) = replayed(Spell::default(), &rounds);
    assert_eq!(
        spell.since,
        Some(HOUR + 120),
        "the answer didn't end the silence"
    );
    assert_eq!(told.len(), 2, "a second long silence went untold: {told:?}");
    assert!(
        told[1].contains("last answered 1 h 1 m ago"),
        "the second didn't say the answer between: {told:?}"
    );
}

#[test]
fn a_stranger_at_its_address_is_never_told_as_wanting_hands() {
    let (spell, told) = replayed(Spell::default(), &minutely(0, 2 * HOUR, stranger));
    assert_eq!(spell.since, Some(0), "a stranger's silence wasn't kept");
    assert!(
        told.is_empty(),
        "a stranger at its address was told as mended at its plug: {told:?}"
    );
}

#[test]
fn pages_unanswered_after_a_stranger_begin_a_count_of_their_own() {
    let mut rounds = minutely(0, 2 * HOUR, stranger);
    rounds.push(round(SourceState::Unreachable, 2 * HOUR + 60));
    let (spell, told) = replayed(Spell::default(), &rounds);
    assert_eq!(
        (spell.since, spell.silent_for, told.len()),
        (Some(0), 0, 0),
        "a stranger's hours were counted as the switch's silence: {told:?}"
    );
    let silent = minutely(2 * HOUR + 120, 3 * HOUR + 60, |at| {
        round(SourceState::Unreachable, at)
    });
    let (_, told) = replayed(spell, &silent);
    assert!(
        told.len() == 1 && told[0].starts_with("the switch hasn't answered for 1 h;"),
        "an hour of silent pages after a stranger wasn't told as one: {told:?}"
    );
}

#[test]
fn a_sleep_between_rounds_pauses_the_count_rather_than_adding_to_it_or_ending_it() {
    use SourceState::Unreachable;
    let mut spelled = Spelled::read(None);
    for at in (0..=40 * 60).step_by(60) {
        taken(&mut spelled, Unreachable, at);
    }
    let woke = 9 * HOUR;
    let (home, told) = taken(&mut spelled, Unreachable, woke);
    assert_eq!(
        (home.since, home.silent_for, told.len()),
        (Some(0), Some(40 * 60), 0),
        "a sleep was counted as heard, or ended the count"
    );
    assert_eq!(
        switch::unanswered(Some(&home), true, &[], woke + 30),
        None,
        "the first failed round on waking was said as an hour's silence"
    );
    let told: Vec<(u64, Vec<String>)> = (1..=25)
        .map(|minute| {
            (
                minute,
                taken(&mut spelled, Unreachable, woke + minute * 60).1,
            )
        })
        .filter(|(_, lines)| !lines.is_empty())
        .collect();
    assert_eq!(
        told,
        vec![(
            20,
            vec![
                "the switch hasn't answered for 1 h; at home, turning it off and on at its \
                 plug mends that, as its pages can stop while it still switches"
                    .to_owned()
            ]
        )],
        "an hour of rounds across a sleep wasn't told once, as they summed to it"
    );
}

#[test]
fn sittings_with_sleeps_between_are_told_once_their_rounds_make_an_hour() {
    use SourceState::Unreachable;
    let sittings: Vec<Report> = (0..6)
        .flat_map(|sitting| {
            let from = sitting * 2 * HOUR;
            minutely(from, from + 14 * 60, |at| round(Unreachable, at))
        })
        .collect();
    let (spell, told) =
        sittings
            .iter()
            .fold((Spell::default(), Vec::new()), |(spell, mut told), said| {
                let (spell, line) = spell.after(said, true);
                told.extend(line.map(|_| said.read_at));
                (spell, told)
            });
    // Each sitting hears fourteen minutes, so four of them and four minutes
    // of the fifth make the hour.
    assert_eq!(
        (spell.since, told),
        (Some(0), vec![4 * 2 * HOUR + 4 * 60]),
        "sittings of fourteen minutes heard, slept between, weren't told once, at their hour"
    );
}

#[test]
fn rounds_away_neither_add_to_the_count_nor_end_it() {
    use SourceState::Unreachable;
    let mut spelled = Spelled::read(None);
    for at in (0..=20 * 60).step_by(60) {
        taken(&mut spelled, Unreachable, at);
    }
    // Two hours awake away, its pages unanswered there as anywhere, and a
    // box at its address on that network now and then.
    let left = 21 * 60;
    for at in (left..=left + 2 * HOUR).step_by(60) {
        let mut said = if at % 600 == 0 {
            stranger(at)
        } else {
            round(Unreachable, at)
        };
        let told = spelled.after(&mut said, false);
        assert!(
            said.silent_for.is_none() && told.is_empty(),
            "a round away gave a count, or was told: {told:?}"
        );
    }
    let home = left + 2 * HOUR + 60;
    let (said, _) = taken(&mut spelled, Unreachable, home);
    assert_eq!(
        said.silent_for,
        Some(20 * 60),
        "rounds away were counted as heard, or ended the count"
    );
    assert_eq!(
        switch::unanswered(Some(&said), true, &[], home + 30),
        None,
        "the first failed round home said rounds heard away as an hour's silence"
    );
    let told: Vec<u64> = (1..=45)
        .filter(|minute| {
            !taken(&mut spelled, Unreachable, home + minute * 60)
                .1
                .is_empty()
        })
        .collect();
    assert_eq!(
        told,
        vec![40],
        "the hour wasn't told once rounds at home made it"
    );
}

#[test]
fn one_round_away_between_two_at_home_adds_nothing_across_it() {
    use SourceState::Unreachable;
    let (spell, _) = replayed(
        Spell::default(),
        &minutely(0, 10 * 60, |at| round(Unreachable, at)),
    );
    let (spell, _) = spell.after(&round(Unreachable, 11 * 60), false);
    let (spell, _) = spell.after(&round(Unreachable, 12 * 60), true);
    assert_eq!(
        (spell.since, spell.silent_for, spell.quiet),
        (Some(0), 10 * 60, true),
        "a round away a minute long was counted as heard, or ended the count"
    );
}

#[test]
fn a_round_made_as_the_network_comes_up_at_home_gives_net_no_count() {
    use SourceState::Unreachable;
    let mut spelled = Spelled::read(None);
    for at in (0..=HOUR + 60).step_by(60) {
        taken(&mut spelled, Unreachable, at);
    }
    let woke = 9 * HOUR;
    let mut first = round(Unreachable, woke);
    spelled.after(&mut first, false);
    assert_eq!(
        switch::unanswered(Some(&first), true, &[], woke + 30),
        None,
        "a round made before the network was up was said as the switch's silence"
    );
    // An hour heard at home, and its pages still unanswered there: the
    // concern is as true as before the sleep.
    let (home, _) = taken(&mut spelled, Unreachable, woke + 60);
    assert!(
        switch::unanswered(Some(&home), true, &[], woke + 90).is_some(),
        "an hour heard at home went unsaid after a sleep"
    );
}

#[test]
fn a_change_of_state_ends_the_count_and_lets_the_next_silence_be_told() {
    use SourceState::{SignedOut, Unreachable};
    let mut rounds = minutely(0, HOUR, |at| round(Unreachable, at));
    rounds.push(round(SignedOut, HOUR + 60));
    let (spell, told) = replayed(Spell::default(), &rounds);
    assert_eq!(
        (spell.silent_for, spell.told, told.len()),
        (0, false, 1),
        "signing out left the count or its telling standing: {told:?}"
    );
    let (spell, told) = replayed(
        spell,
        &minutely(HOUR + 120, 2 * HOUR + 120, |at| round(Unreachable, at)),
    );
    assert_eq!(
        (spell.silent_for, told.len()),
        (HOUR, 1),
        "a second silence after signing out wasn't counted from its start and told once"
    );
}

#[test]
fn rounds_a_gap_apart_add_and_one_further_apart_pauses() {
    use SourceState::Unreachable;
    let (spell, _) = replayed(
        Spell::default(),
        &[
            round(Unreachable, 0),
            round(Unreachable, GAP),
            round(Unreachable, 2 * GAP + 1),
        ],
    );
    assert_eq!(
        spell.silent_for, GAP,
        "rounds a gap apart weren't added, or ones past it were"
    );
    let slow: Vec<Report> = (0..=HOUR + 185)
        .step_by(185)
        .map(|at| round(Unreachable, at))
        .collect();
    let (_, told) = replayed(Spell::default(), &slow);
    assert_eq!(
        told.len(),
        1,
        "an hour of slow rounds wasn't told: {told:?}"
    );
}

#[test]
fn one_round_of_a_stranger_neither_adds_nor_ends_the_count() {
    use SourceState::Unreachable;
    let mut rounds = minutely(0, 50 * 60, |at| round(Unreachable, at));
    rounds.push(stranger(51 * 60));
    let (spell, _) = replayed(Spell::default(), &rounds);
    assert_eq!(
        spell.silent_for,
        50 * 60,
        "a stranger's round was counted, or ended the count"
    );
    let (back, _) = replayed(spell, &[round(Unreachable, 52 * 60)]);
    assert_eq!(
        back.silent_for,
        50 * 60,
        "the minutes a stranger stood were counted as the switch's silence"
    );
    let standing: Vec<(u64, u64)> = minutely(52 * 60, 57 * 60, stranger)
        .iter()
        .scan(spell, |spell, said| {
            *spell = spell.after(said, true).0;
            Some((said.read_at / 60, spell.silent_for))
        })
        .collect();
    assert_eq!(
        standing,
        vec![
            (52, 3000),
            (53, 3000),
            (54, 3000),
            (55, 3000),
            (56, 0),
            (57, 0)
        ],
        "a stranger standing didn't end the count once five minutes past the last silent round"
    );
}

#[test]
fn an_answer_hours_before_a_silence_isnt_said_from_ahead_of_the_clock() {
    let (spell, _) = Spell::default().after(&round(SourceState::Answering, 5 * HOUR), true);
    let (spell, _) = spell.after(&round(SourceState::Unreachable, HOUR), true);
    assert_eq!(
        spell.answered_at, None,
        "an answer dated ahead of the clock was kept"
    );
}

#[test]
fn a_silence_kept_from_ahead_of_the_clock_is_dated_anew_and_its_count_paused() {
    let (spell, _) = replayed(
        Spell::default(),
        &minutely(5 * HOUR - 20 * 60, 5 * HOUR, |at| {
            round(SourceState::Unreachable, at)
        }),
    );
    let (spell, told) = spell.after(&round(SourceState::Unreachable, HOUR), true);
    assert_eq!(
        (spell.since, spell.silent_for),
        (Some(HOUR), 20 * 60),
        "a silence dated ahead of the clock was kept, or its count wasn't paused"
    );
    assert!(
        told.is_none(),
        "a clock stepped back was told as a silence: {told:?}"
    );
}

#[test]
fn an_answering_round_says_no_silence() {
    let (spell, _) = Spell::default().after(&round(SourceState::Unreachable, 10), true);
    let (spell, told) = spell.after(&round(SourceState::Answering, 70), true);
    assert_eq!(
        spell,
        Spell {
            answered_at: Some(70),
            ..Spell::default()
        },
        "an answer kept something of the silence before it"
    );
    assert!(
        told.is_none(),
        "an answer was journalled as a silence: {told:?}"
    );
}

#[test]
fn only_a_report_of_pages_unanswered_says_the_box_kept_and_the_address_read() {
    let known = Kept::Is("02:00:00:00:00:30");
    let mut silent = round(SourceState::Unreachable, 0);
    located(&mut silent, known, "10.0.0.30:8080");
    assert_eq!(
        (silent.hardware.as_deref(), silent.address.as_deref()),
        (Some("02:00:00:00:00:30"), Some("10.0.0.30")),
        "a silent round didn't say the box kept and the address read"
    );
    let mut unkept = round(SourceState::Unreachable, 0);
    located(&mut unkept, Kept::Unlearned, "10.0.0.30");
    assert_eq!(
        (unkept.hardware, unkept.address.as_deref()),
        (None, Some("10.0.0.30")),
        "a round with no box kept named one"
    );
    for (case, mut said) in [
        ("answering", round(SourceState::Answering, 0)),
        ("with a stranger there", stranger(0)),
        ("signed out", round(SourceState::SignedOut, 0)),
    ] {
        located(&mut said, known, "10.0.0.30");
        assert_eq!(
            (said.hardware, said.address),
            (None, None),
            "a round {case} said the box kept or the address read"
        );
    }
}

fn file(name: &str) -> Record {
    let folder =
        std::env::temp_dir().join(format!("net-switch-spell-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&folder);
    fs::create_dir_all(&folder).expect("a folder for the test");
    Record::named(
        folder.join(SPELL),
        "when the switch last answered",
        "saying it",
    )
}

/// The spell `path` keeps, read as a restarted reader reads it.
fn restarted(path: &std::path::Path) -> Spelled {
    Spelled::read(Some(Record::named(path.to_path_buf(), "it", "saying it")))
}

/// The reader's report after `spelled` takes a round at home at `read_at`
/// that found the switch `state`, and what the journal was told.
fn taken(spelled: &mut Spelled, state: SourceState, read_at: u64) -> (Report, Vec<String>) {
    let mut said = round(state, read_at);
    let told = spelled.after(&mut said, true);
    (said, told)
}

#[test]
fn a_restart_goes_on_with_the_silence_and_the_last_answer_within_the_hour() {
    use SourceState::{Answering, Unreachable};
    let kept = file("restart");
    let path: PathBuf = kept.file().to_path_buf();
    let mut spelled = Spelled::read(Some(kept));
    taken(&mut spelled, Answering, ANSWERED);
    let first = fs::read_to_string(&path).expect("a first answer was written down");
    taken(&mut spelled, Answering, ANSWERED + 600);
    assert_eq!(
        fs::read_to_string(&path).expect("the file is there"),
        first,
        "an answer within the hour was written down again"
    );
    let answered = ANSWERED + 2 * HOUR;
    taken(&mut spelled, Answering, answered);
    let (said, _) = taken(&mut restarted(&path), Unreachable, answered + 60);
    assert_eq!(
        (said.since, said.answered_at),
        (Some(answered + 60), Some(answered)),
        "a restart into a silence said an answer older than the hour's"
    );
    let mut spelled = restarted(&path);
    let (said, _) = taken(&mut spelled, Unreachable, answered + 120);
    assert_eq!(
        (said.since, said.silent_for, said.answered_at),
        (Some(answered + 60), Some(60), Some(answered)),
        "the restarted reader's report began the silence anew"
    );
    let counted = written(&path);
    // Both rounds are in the half-`GAP` slot from 8250, so nothing new is
    // kept until a round past it.
    let slot = |at: u64| at / (GAP / 2);
    assert_eq!(
        (slot(answered + 120), slot(answered + 240)),
        (slot(answered + 180), slot(answered + 180) + 1),
        "the case's rounds aren't where it means them"
    );
    taken(&mut spelled, Unreachable, answered + 180);
    assert_eq!(
        written(&path),
        counted,
        "a round going on with the silence within its slot wrote it down again"
    );
    taken(&mut spelled, Unreachable, answered + 240);
    assert_ne!(
        written(&path).0,
        counted.0,
        "a round heard past the slot didn't write the count down"
    );
}

#[test]
fn a_restart_goes_on_with_all_the_count_within_half_a_gap_and_loses_at_most_that_after() {
    use SourceState::Unreachable;
    for (number, (case, until, at, count)) in [
        (
            "a minute after a round written",
            20 * 60,
            21 * 60 + 7,
            21 * 60 + 7,
        ),
        ("a day after it", 20 * 60, 20 * 60 + 24 * HOUR, 20 * 60),
        // Rounds to seven minutes were last written at five, so a restart
        // within a gap of that write goes on and one past it pauses.
        (
            "140 s after a round not written",
            7 * 60,
            7 * 60 + 140,
            7 * 60 + 140,
        ),
        ("200 s after it", 7 * 60, 7 * 60 + 200, 5 * 60),
    ]
    .into_iter()
    .enumerate()
    {
        let kept = file(&format!("gap-{number}"));
        let path: PathBuf = kept.file().to_path_buf();
        let mut spelled = Spelled::read(Some(kept));
        for minute in (0..=until).step_by(60) {
            taken(&mut spelled, Unreachable, minute);
        }
        let (said, _) = taken(&mut restarted(&path), Unreachable, at);
        assert_eq!(
            (said.since, said.silent_for),
            (Some(0), Some(count)),
            "a restart {case} lost more of the count than it may, or counted the time between"
        );
    }
}

#[test]
fn a_reader_restarted_every_ten_minutes_tells_an_hour_of_its_rounds() {
    use SourceState::Unreachable;
    let path: PathBuf = file("often").file().to_path_buf();
    let mut spelled = restarted(&path);
    let mut told = Vec::new();
    for minute in 0..=70 {
        if minute > 0 && minute % 10 == 0 {
            spelled = restarted(&path);
        }
        if !taken(&mut spelled, Unreachable, minute * 60).1.is_empty() {
            told.push(minute);
        }
    }
    assert_eq!(
        told,
        vec![60],
        "a reader restarted often lost its count between runs"
    );
}

/// The file at `path` as a write leaves it: each write puts a new one in
/// its place, so its inode tells a write that changed nothing from none.
/// A second name holds each inode read, so no later write is given it.
fn written(path: &std::path::Path) -> (u64, String) {
    use std::os::unix::fs::MetadataExt;
    let inode = fs::metadata(path).expect("the file is there").ino();
    let held = path.with_extension(inode.to_string());
    if !held.exists() {
        fs::hard_link(path, held).expect("a second name for the file");
    }
    (inode, fs::read_to_string(path).expect("the file reads"))
}

#[test]
fn a_signed_out_switch_or_rounds_away_write_the_spell_once() {
    use SourceState::{SignedOut, Unreachable};
    let kept = file("signed-out");
    let path: PathBuf = kept.file().to_path_buf();
    let mut spelled = Spelled::read(Some(kept));
    taken(&mut spelled, SignedOut, 0);
    let first = written(&path);
    for at in (60..=20 * 60).step_by(60) {
        taken(&mut spelled, SignedOut, at);
    }
    assert_eq!(
        written(&path),
        first,
        "a switch signed out, whose spell doesn't move, was written down again"
    );
    let kept = file("away");
    let path: PathBuf = kept.file().to_path_buf();
    let mut spelled = Spelled::read(Some(kept));
    for at in (0..=10 * 60).step_by(60) {
        taken(&mut spelled, Unreachable, at);
    }
    let home = written(&path);
    let mut said = round(Unreachable, 11 * 60);
    spelled.after(&mut said, false);
    let left = written(&path);
    assert_ne!(
        left.0, home.0,
        "the first round away didn't write that rounds are paused"
    );
    for at in (12 * 60..=40 * 60).step_by(60) {
        spelled.after(&mut round(Unreachable, at), false);
    }
    assert_eq!(
        written(&path),
        left,
        "rounds away, which add nothing, were written down past the first"
    );
    // Within a gap of the last round heard at home, which a restart from
    // the file that round left would add as heard.
    let (said, _) = taken(&mut restarted(&path), Unreachable, 12 * 60);
    assert_eq!(
        said.silent_for,
        Some(10 * 60),
        "a restart home after a round away added time across it"
    );
}

#[test]
fn every_write_of_the_spell_goes_onto_the_disk() {
    use SourceState::{Answering, Unreachable};
    let kept = file("durably");
    let path: PathBuf = kept.file().to_path_buf();
    let mut spelled = Spelled::read(Some(kept));
    let mut last = None;
    // Each round writes for one reason alone: the last moves only the
    // count's half-gap mark, from 3660 to 3780.
    for (case, state, at) in [
        ("a first answer", Answering, 0),
        ("an answer an hour on", Answering, HOUR),
        ("a silence begun", Unreachable, HOUR + 60),
        ("the count leaving nothing", Unreachable, HOUR + 120),
        ("the count's half-gap mark", Unreachable, HOUR + 180),
    ] {
        taken(&mut spelled, state, at);
        let now = written(&path).0;
        assert_ne!(Some(now), last, "{case} wasn't written");
        last = Some(now);
        assert_eq!(
            spelled.file.as_ref().and_then(Record::durably),
            Some(true),
            "{case} was written plainly, which a power cut can leave empty"
        );
    }
}

#[test]
fn a_spell_file_cut_short_is_said_and_the_silence_counted_anew_from_the_round() {
    use SourceState::Unreachable;
    for (case, left) in [("empty", ""), ("cut short", r#"{"answered_at":1"#)] {
        let kept = file(&format!("cut-{}", left.len()));
        let path: PathBuf = kept.file().to_path_buf();
        fs::write(&path, left).expect("a spell as a power cut leaves it");
        let (said, told) = taken(&mut restarted(&path), Unreachable, HOUR);
        assert_eq!(
            (said.since, said.silent_for, said.answered_at),
            (Some(HOUR), Some(0), None),
            "a spell file {case} wasn't taken as no silence"
        );
        assert!(
            told.iter().any(|line| line.contains("isn't a spell")),
            "a spell file {case} went unsaid: {told:?}"
        );
        let again: Spell =
            serde_json::from_str(&fs::read_to_string(&path).expect("the file is there"))
                .expect("the file is a spell again");
        assert_eq!(
            again.since,
            Some(HOUR),
            "the round after a spell file {case} didn't write it whole"
        );
    }
}

#[test]
fn a_reader_rolled_out_over_one_that_counted_nothing_counts_anew_and_tells_no_more() {
    use SourceState::Unreachable;
    let kept = file("rolled");
    let path: PathBuf = kept.file().to_path_buf();
    fs::write(
        &path,
        concat!(
            r#"{"answered_at":100,"state":"unreachable","quiet":true,"#,
            r#""since":160,"round_at":10740,"told":true}"#
        ),
    )
    .expect("a spell as the reader before kept it");
    let mut spelled = restarted(&path);
    let (said, first) = taken(&mut spelled, Unreachable, 3 * HOUR);
    assert_eq!(
        (said.answered_at, said.since, said.silent_for),
        (Some(100), Some(160), Some(0)),
        "the spell before wasn't gone on with, its count begun anew"
    );
    let later: usize = (1..=HOUR / 60 + 1)
        .map(|minute| {
            taken(&mut spelled, Unreachable, 3 * HOUR + minute * 60)
                .1
                .len()
        })
        .sum();
    assert_eq!(
        first.len() + later,
        0,
        "a silence told before the roll-out was told again"
    );
}

#[test]
fn a_silence_told_before_a_restart_isnt_told_again_after_it() {
    use SourceState::Unreachable;
    let kept = file("told");
    let path: PathBuf = kept.file().to_path_buf();
    taken(&mut Spelled::read(Some(kept)), Unreachable, 0);
    let told: Vec<(u64, usize)> = (1..=HOUR / 60 + 2)
        .map(|minute| {
            (
                minute,
                taken(&mut restarted(&path), Unreachable, minute * 60)
                    .1
                    .len(),
            )
        })
        .filter(|(_, lines)| *lines > 0)
        .collect();
    assert_eq!(
        told,
        vec![(HOUR / 60, 1)],
        "a silence across a restart each round wasn't told exactly once, at its hour"
    );
}
