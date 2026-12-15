//! The tests of the silence the switch's reader keeps: how long, since
//! when, and the one line the journal is told once it's long, replayed
//! round by round, and through a real file across a restart.

use std::path::PathBuf;

use super::*;

/// A round at `read_at` that found the switch `state`.
fn round(state: SourceState, read_at: u64) -> Report {
    Report {
        schema: switch::SCHEMA.into(),
        read_at,
        state,
        reason: None,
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

#[test]
fn a_restart_goes_on_with_the_silence_its_file_kept_and_answers_write_nothing() {
    let kept = file("restart");
    let path: PathBuf = kept.file().to_path_buf();
    let mut spelled = Spelled::read(Some(kept));
    let mut said = round(SourceState::Answering, ANSWERED);
    spelled.after(&mut said);
    assert!(
        fs::metadata(&path).is_err(),
        "an answer with no silence before it was written down"
    );
    let mut said = round(SourceState::Unreachable, ANSWERED + 60);
    spelled.after(&mut said);
    let begun = fs::read_to_string(&path).expect("a silence beginning was written down");
    let mut restarted = Spelled::read(Some(Record::named(path.clone(), "it", "saying it")));
    let mut said = round(SourceState::Unreachable, ANSWERED + 600);
    restarted.after(&mut said);
    assert_eq!(
        (said.since, said.answered_at),
        (Some(ANSWERED + 60), Some(ANSWERED)),
        "the restarted reader's report began the silence anew"
    );
    assert_eq!(
        fs::read_to_string(&path).expect("the file is there"),
        begun,
        "a round going on with the silence wrote it down again"
    );
}
