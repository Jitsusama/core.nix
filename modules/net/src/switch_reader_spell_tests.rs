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
    let rounds = [
        round(Answering, ANSWERED),
        round(Unreachable, ANSWERED + 60),
        round(Unreachable, ANSWERED + 60 + HOUR - 1),
        round(Unreachable, ANSWERED + 60 + HOUR),
        round(Unreachable, ANSWERED + 60 + 2 * HOUR),
    ];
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
    let (spell, told) = replayed(
        Spell::default(),
        &[
            round(Unreachable, 0),
            round(Unreachable, HOUR),
            round(SignedOut, HOUR + 60),
            round(SignedOut, 3 * HOUR),
        ],
    );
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
    let (spell, told) = replayed(
        Spell::default(),
        &[
            round(Unreachable, 0),
            round(Unreachable, HOUR),
            round(Answering, HOUR + 60),
            round(Unreachable, HOUR + 120),
            round(Unreachable, 2 * HOUR + 120),
        ],
    );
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
    let stranger = |read_at| Report {
        reason: Some("its address answers from another, so what it serves isn't read".into()),
        ..round(SourceState::Unreachable, read_at)
    };
    let (spell, told) = replayed(Spell::default(), &[stranger(0), stranger(2 * HOUR)]);
    assert_eq!(spell.since, Some(0), "a stranger's silence wasn't kept");
    assert!(
        told.is_empty(),
        "a stranger at its address was told as mended at its plug: {told:?}"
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
            ..Spell::default()
        },
        "an answer kept something of the silence before it"
    );
    assert!(
        told.is_none(),
        "an answer was journalled as a silence: {told:?}"
    );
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
    let (said, _) = taken(&mut spelled, Unreachable, answered + 600);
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
fn a_silence_told_before_a_restart_isnt_told_again_after_it() {
    use SourceState::Unreachable;
    let kept = file("told");
    let path: PathBuf = kept.file().to_path_buf();
    let mut spelled = Spelled::read(Some(kept));
    taken(&mut spelled, Unreachable, 0);
    let (_, half) = taken(&mut restarted(&path), Unreachable, HOUR / 2);
    let (_, hour) = taken(&mut restarted(&path), Unreachable, HOUR);
    let (_, after) = taken(&mut restarted(&path), Unreachable, HOUR + 60);
    assert_eq!(
        (half.len(), hour.len(), after.len()),
        (0, 1, 0),
        "a silence across restarts wasn't told exactly once, at its hour: {hour:?} {after:?}"
    );
}
