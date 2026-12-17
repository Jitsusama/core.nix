//! The cases of the flag by which `mycelium share` gives a machine
//! its quest for a session there: its two words, which ask the same
//! share. A module of the command's cases, whose imports they share.

use clap::error::ErrorKind;

use super::*;

/// A quest shared in these cases.
const QUEST: &str = "QEST-20261213-FLAGS1";

/// Whether `words`, typed after a share of a quest, ask that a
/// machine be given the quest for a session there, or how the
/// command refuses them.
fn asked(words: &[&str]) -> Result<bool, ErrorKind> {
    let typed = ["m", "share", QUEST].iter().chain(words).copied();
    let line = Command::try_parse_from(typed).map_err(|refused| refused.kind())?;
    match line.action {
        Some(Action::Share(sharing)) => Ok(sharing.seat),
        _ => panic!("the words typed are a share's"),
    }
}

/// As [`asked`], of `words` typed after a share to tern that waits.
fn for_a_session(words: &[&str]) -> Result<bool, ErrorKind> {
    let to_tern = ["--to", "tern", "--wait"].iter().chain(words);
    asked(&to_tern.copied().collect::<Vec<_>>())
}

// The first of three steps: the flag's word becomes
// `--for-a-session`, and its older word is taken still, since every
// harness out types the older one and reads its refusal as a
// mycelium from before the flag, then shares to read.
#[test]
fn a_share_for_a_session_is_asked_by_its_new_word_and_its_old_alike() {
    assert_eq!(
        for_a_session(&["--for-a-session"]),
        Ok(true),
        "the new word asks for it"
    );
    assert_eq!(
        for_a_session(&["--seat"]),
        Ok(true),
        "and the old, which every harness out types, asks the same"
    );
    let neither = for_a_session(&[]);
    assert_eq!(neither, Ok(false), "with neither typed, none is asked");
    let twice = for_a_session(&["--for-a-session", "--for-a-session"]);
    let both = for_a_session(&["--seat", "--for-a-session"]);
    assert_eq!(both, twice, "the two together are one word typed twice");
}

// A share that names no machine gives none the quest for a session,
// and would end well having given nothing.
#[test]
fn neither_word_of_a_share_for_a_session_is_taken_with_no_machine_named() {
    for word in ["--for-a-session", "--seat"] {
        assert_eq!(
            asked(&[word]),
            Err(ErrorKind::MissingRequiredArgument),
            "{word} names no machine to give it to"
        );
    }
}

#[test]
fn both_words_of_a_share_for_a_session_are_refused_beside_the_same_flags() {
    for word in ["--for-a-session", "--seat"] {
        for beside in ["--write", "--read"] {
            assert_eq!(
                for_a_session(&[word, beside]),
                Err(ErrorKind::ArgumentConflict),
                "{word} is asked beside no {beside}"
            );
        }
    }
}

#[test]
fn help_shows_the_new_word_of_a_share_for_a_session_and_not_the_old() {
    let mut command = Command::command();
    let share = command.find_subcommand_mut("share").expect("a share");
    let help = share.render_long_help().to_string();
    assert!(
        help.contains("--for-a-session") && !help.contains("--seat"),
        "the older word is taken and shown nowhere: {help}"
    );
}

// The flag's help called what it gives by the word the flag has
// left, so help taught two words for one thing. Its older word is
// read from the flag itself, which takes it still.
#[test]
fn the_help_of_a_share_says_what_its_flag_gives_by_no_older_word() {
    let mut command = Command::command();
    let share = command.find_subcommand_mut("share").expect("a share");
    let help = share.render_long_help().to_string().to_lowercase();
    let new = |flag: &&clap::Arg| flag.get_long() == Some("for-a-session");
    let flag = share.get_arguments().find(new).expect("the flag");
    let said = flag.get_long_help().or_else(|| flag.get_help());
    let said = said.expect("the flag's help").to_string();
    let said = said.split_whitespace().collect::<Vec<_>>().join(" ");
    for gives in [
        "the hypha for a session there: what a session there writes",
        "`--write` gives one given it for a session the rest",
    ] {
        assert!(said.contains(gives), "its help says {gives:?}: {said}");
    }
    let older = flag.get_all_aliases().expect("its older word");
    let begins = |word: &&str| older.iter().any(|old| word.starts_with(old));
    let words = help.split(|letter: char| !letter.is_alphabetic());
    let taught = words.filter(begins).collect::<Vec<_>>();
    assert!(taught.is_empty(), "help teaches {taught:?}: {help}");
}
