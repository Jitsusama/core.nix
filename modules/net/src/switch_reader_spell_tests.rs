//! The tests of the silence the switch's reader keeps: how long, since
//! when, and the one line the journal is told once it's long, replayed
//! round by round, and through a real file across restarts.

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

/// The spell after each of `rounds` in turn, from `spell`, and every line
/// the journal was told on the way.
fn replayed(spell: Spell, rounds: &[Report]) -> (Spell, Vec<String>) {
    rounds
        .iter()
        .fold((spell, Vec::new()), |(spell, mut told), said| {
            let (spell, line) = spell.after(said);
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
fn pages_unanswered_after_a_stranger_begin_a_silence_of_their_own() {
    let mut rounds = minutely(0, 2 * HOUR, stranger);
    rounds.push(round(SourceState::Unreachable, 2 * HOUR + 60));
    let (spell, told) = replayed(Spell::default(), &rounds);
    assert_eq!(
        (spell.since, told.len()),
        (Some(2 * HOUR + 60), 0),
        "a stranger's hours were said as the switch's silence: {told:?}"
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
fn a_gap_between_rounds_as_a_suspend_leaves_begins_the_silence_anew() {
    use SourceState::Unreachable;
    let away = 9 * HOUR;
    let (spell, told) = replayed(
        Spell::default(),
        &minutely(0, 600, |at| round(Unreachable, at)),
    );
    let (spell, line) = spell.after(&round(Unreachable, away));
    assert_eq!(
        (spell.since, told.len(), line),
        (Some(away), 0, None),
        "a silence away was kept across a suspend"
    );
    let home = Report {
        since: spell.since,
        ..round(Unreachable, away)
    };
    let said = switch::unanswered(Some(&home), true, &[], away + 30);
    assert_eq!(
        said, None,
        "the first failed round home was said as the switch's silence"
    );
}

#[test]
fn a_silence_kept_from_ahead_of_the_clock_begins_anew() {
    let (spell, _) = Spell::default().after(&round(SourceState::Unreachable, 5 * HOUR));
    let (spell, told) = spell.after(&round(SourceState::Unreachable, HOUR));
    assert_eq!(
        spell.since,
        Some(HOUR),
        "a silence dated ahead of the clock was kept"
    );
    assert!(
        told.is_none(),
        "a clock stepped back was told as a silence: {told:?}"
    );
}

#[test]
fn an_answering_round_says_no_silence() {
    let (spell, _) = Spell::default().after(&round(SourceState::Unreachable, 10));
    let (spell, told) = spell.after(&round(SourceState::Answering, 70));
    assert_eq!(
        spell,
        Spell {
            answered_at: Some(70),
            round_at: Some(70),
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

/// The reader's report after `spelled` takes a round at `read_at` that
/// found the switch `state`, and what the journal was told.
fn taken(spelled: &mut Spelled, state: SourceState, read_at: u64) -> (Report, Vec<String>) {
    let mut said = round(state, read_at);
    let told = spelled.after(&mut said);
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
    let begun = fs::read_to_string(&path).expect("a silence beginning was written down");
    // Within the same half of a gap as the round before, so nothing new
    // is kept of it.
    let (said, _) = taken(&mut spelled, Unreachable, answered + 120);
    assert_eq!(
        (said.since, said.answered_at),
        (Some(answered + 60), Some(answered)),
        "the restarted reader's report began the silence anew"
    );
    assert_eq!(
        fs::read_to_string(&path).expect("the file is there"),
        begun,
        "a round going on with the silence wrote it down again"
    );
}

#[test]
fn a_restart_a_minute_on_goes_on_with_a_silence_and_one_past_a_gap_begins_anew() {
    use SourceState::Unreachable;
    let kept = file("gap");
    let path: PathBuf = kept.file().to_path_buf();
    let mut spelled = Spelled::read(Some(kept));
    for at in (0..=20 * 60).step_by(60) {
        taken(&mut spelled, Unreachable, at);
    }
    let (said, _) = taken(&mut restarted(&path), Unreachable, 21 * 60);
    assert_eq!(
        said.since,
        Some(0),
        "a restart a minute on began the silence anew"
    );
    let late = 21 * 60 + GAP + 60;
    let (said, _) = taken(&mut restarted(&path), Unreachable, late);
    assert_eq!(
        said.since,
        Some(late),
        "a restart past a gap went on with the silence before it"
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
