//! What a start's command hands its session through `env`, and what
//! an argument list shows of it. A command says a session's first
//! words and its seed as words of `env`, and every account of a
//! machine reads the arguments of each process there, so a holder is
//! shown the command less those words and handed the whole on its
//! standard input. Only `env`'s own words are taken out, where `env`
//! is the command's program or stands right behind a sprout's guard:
//! a word any other program would read stays where it is.
//!
//! The first cases read a command apart; the last start a hold
//! through a starter whose holder is a stand-in that keeps the words
//! it was started with and what its standard input gave it.

use std::fs;
use std::io;
use std::path::Path;

use crate::hold::start::{Scope, Starter};

/// The word that says a session's first words, `said`.
fn first(said: &str) -> String {
    format!("QUEST_WORKFLOW_FIRST_TEXT={said}")
}

/// The word that says a session's seed, `said`.
fn seed(said: &str) -> String {
    format!("QUEST_WORKFLOW_SPROUT={said}")
}

/// `words` as a command.
fn command(words: &[&str]) -> Vec<String> {
    words.iter().map(|&word| word.to_owned()).collect()
}

/// `command` as an argument list shows it, and each variable it
/// hands its session with its value, in the order it says them.
fn apart(command: &[String]) -> (Vec<String>, Vec<(String, String)>) {
    let hands = crate::hold::hands::apart(command);
    (hands.shown, hands.handed)
}

/// The whole command a holder shown `shown` reads from `input`.
fn whole(shown: &[String], input: &[u8]) -> io::Result<Vec<String>> {
    crate::hold::hands::whole(shown, input)
}

/// What opens a holder's refusal of what it was handed, before why.
const REFUSED: &str = "what its standard input handed its holder isn't the whole of the command \
                       its arguments show: ";

/// `words` as a starter hands a holder a command: each ended by a
/// NUL byte.
fn ended(words: &[String]) -> Vec<u8> {
    let words = words.iter();
    words.flat_map(|word| word.bytes().chain([0])).collect()
}

/// `name` and `value` as a variable a command hands its session.
fn handed(name: &str, value: &str) -> (String, String) {
    (name.to_owned(), value.to_owned())
}

#[test]
fn a_sprouts_command_is_shown_less_its_first_words_and_its_seed() {
    let json = r#"{"v":1,"words":"mend the reef"}"#;
    let mut sprouts = crate::sprout::command("mend the reef", Some(json));
    let (shown, hands) = apart(&sprouts);
    let guard = sprouts[2].clone();
    assert_eq!(
        shown,
        command(&["sh", "-c", &guard, "sprout", "env", "pi"]),
        "a sprout's own command shows more, or less, than its guard, `env` and pi"
    );
    assert_eq!(
        hands,
        [
            handed("QUEST_WORKFLOW_FIRST_TEXT", "mend the reef"),
            handed("QUEST_WORKFLOW_SPROUT", json),
        ],
        "what a sprout's command hands its session isn't its first words and then its seed"
    );
    // What a sprout's command sets beside them is no session's words,
    // and a harness reads it where it stands: it stays shown.
    let pi = sprouts.len() - 1;
    sprouts.insert(pi, "PI_SCREEN=none".to_owned());
    sprouts.extend(command(&["--model", "a-model"]));
    let (shown, hands) = apart(&sprouts);
    assert_eq!(
        shown[4..],
        command(&["env", "PI_SCREEN=none", "pi", "--model", "a-model"]),
        "a word that says no first words and no seed left the words shown, or moved"
    );
    assert_eq!(hands.len(), 2, "and the two it hands are handed still");
}

#[test]
fn a_command_whose_program_is_env_is_shown_less_what_env_sets_of_the_two() {
    let said = first("go on, then say so");
    let held = command(&["env", "PI_SANDBOX=fence", &said, "pi"]);
    let (shown, hands) = apart(&held);
    assert_eq!(
        shown,
        command(&["env", "PI_SANDBOX=fence", "pi"]),
        "a harness's held spawn shows its first words, or lost a word that is none"
    );
    assert_eq!(
        hands,
        [handed("QUEST_WORKFLOW_FIRST_TEXT", "go on, then say so")]
    );
    // `env` gives its program the last of a variable said twice, so
    // each is handed in the order said and the last one stands.
    let (again, empty) = (first("the last"), seed(""));
    let twice = command(&["env", &said, &again, &empty, "pi"]);
    let (shown, hands) = apart(&twice);
    assert_eq!(shown, command(&["env", "pi"]));
    assert_eq!(
        hands,
        [
            handed("QUEST_WORKFLOW_FIRST_TEXT", "go on, then say so"),
            handed("QUEST_WORKFLOW_FIRST_TEXT", "the last"),
            handed("QUEST_WORKFLOW_SPROUT", ""),
        ],
        "a variable said twice, or said empty, isn't handed as `env` would set it"
    );
}

#[test]
fn a_word_env_would_not_set_is_left_where_it_stands() {
    let said = first("mend the reef");
    let guard = crate::sprout::command("x", None)[2].clone();
    for (why, held) in [
        ("it names no `env`", command(&["pi", &said])),
        (
            "`env` takes an option first, which may empty the environment",
            command(&["env", "-i", &said, "pi"]),
        ),
        (
            "what follows it would read as an option of `env`'s once it was gone",
            command(&["env", &said, "-i", "pi"]),
        ),
        (
            "the word follows the program `env` runs, whose argument it is",
            command(&["env", "PI_SCREEN=none", "pi", &said]),
        ),
        (
            "`env` is another program's argument there",
            command(&["grep", "env", &said, "notes"]),
        ),
        (
            "the script before `env` is no guard of a sprout's, so what it runs is unread",
            command(&["sh", "-c", "exec \"$@\"", "sprout", "env", &said, "pi"]),
        ),
        (
            "the guard's own name is another, so it is no sprout's command",
            command(&["sh", "-c", &guard, "other", "env", &said, "pi"]),
        ),
        (
            "a shell sets it in its script, which is one word",
            command(&["sh", "-c", "QUEST_WORKFLOW_FIRST_TEXT=x exec pi"]),
        ),
    ] {
        let (shown, hands) = apart(&held);
        assert_eq!(
            (shown, hands),
            (held.clone(), Vec::new()),
            "a word was taken out of a command where {why}"
        );
    }
}

#[test]
fn a_holder_reads_the_whole_command_back_and_refuses_another_than_it_is_shown() {
    let json = r#"{"v":1,"words":"mend the reef"}"#;
    let sprouts = crate::sprout::command("mend the reef", Some(json));
    let (shown, _) = apart(&sprouts);
    assert_eq!(
        whole(&shown, &ended(&sprouts)).map_err(|error| error.to_string()),
        Ok(sprouts.clone()),
        "the command a holder reads back isn't the one its starter was asked to start"
    );
    // What it is handed may add only the words its arguments leave
    // out: another program, or another word of it, is refused.
    let mut other = sprouts.clone();
    other.push("--session".to_owned());
    let other = ended(&other);
    let refused = |input: &[u8]| {
        whole(&shown, input)
            .expect_err("a holder took what it should refuse")
            .to_string()
    };
    assert_eq!(
        refused(&other),
        format!("{REFUSED}its words differ"),
        "a command of other words than those shown isn't refused as that"
    );
    // What a starter that ended as it wrote left ends on no NUL.
    for (what, input, why) in [
        ("nothing", &b""[..], "its last word isn't ended"),
        (
            "a word cut short",
            &b"env\0p"[..],
            "its last word isn't ended",
        ),
        (
            "a word that is no text",
            &b"env\0\xff\0"[..],
            "a word of it isn't text",
        ),
    ] {
        assert_eq!(
            refused(input),
            format!("{REFUSED}{why}"),
            "a holder handed {what} doesn't say what it was handed isn't its command, and why"
        );
    }
}

/// A starter of holds whose holder is a stand-in at `program` that
/// keeps the words it was started with, a line each, and all its
/// standard input gave it, and then says it holds.
fn starter(program: &Path) -> Starter {
    let keeps = "#!/bin/sh\nprintf '%s\\n' \"$@\" > \"$0.words\"\ncat > \"$0.input\"\necho held\n";
    crate::stand_in::program(program, keeps);
    Starter {
        program: program.to_owned(),
        scope: Scope::None,
        kit: None,
        worker_socket: None,
    }
}

/// The words the holder of a hold of `held`, started now by a
/// starter in `folder`, was started with, and what its standard
/// input gave it.
fn started_with(folder: &Path, held: &[String]) -> (Vec<String>, Vec<u8>) {
    let starter = starter(&folder.join("holder"));
    starter
        .start("harbour", folder, (&[][..], held), false, false)
        .expect("its holder says it holds");
    let kept = |named: &str| fs::read(starter.program.with_extension(named)).expect("kept");
    let words = String::from_utf8(kept("words")).expect("words of text");
    (words.lines().map(str::to_owned).collect(), kept("input"))
}

// A holder's arguments held its session's first words and seed whole
// for the session's life, where every account of the machine reads
// them. The starter hands them to the holder by a pipe no other
// process reads, and names nothing of them among the arguments.
#[test]
fn a_starter_shows_its_holder_no_word_its_command_hands_and_hands_it_the_whole() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let json = r#"{"v":1,"words":"sound the reef"}"#;
    let sprouts = crate::sprout::command("mend the reef", Some(json));
    let (words, input) = started_with(dir.path(), &sprouts);
    for (what, said) in [("first words", "mend the reef"), ("seed", "sound the reef")] {
        assert!(
            !words.iter().any(|word| word.contains(said)),
            "the holder's arguments hold its session's {what}: {words:?}"
        );
    }
    let told = words.iter().position(|word| word == "--");
    let told = told.expect("the holder's own words end at `--`");
    assert!(
        words[..told].iter().any(|word| word == "--handed"),
        "the holder isn't told that its command is handed to it: {words:?}"
    );
    assert_eq!(
        words[told + 1..],
        sprouts[..5]
            .iter()
            .chain(&sprouts[7..])
            .cloned()
            .collect::<Vec<_>>(),
        "what follows `--` isn't the command less the words it hands"
    );
    assert_eq!(
        String::from_utf8_lossy(&input),
        String::from_utf8_lossy(&ended(&sprouts)),
        "the holder's standard input didn't give it the command whole, each word ended by a NUL"
    );
}

// A command that hands its session nothing through `env` is shown
// whole, as it always was: nothing is handed to its holder, and a
// holder that waited on its standard input would never say it holds.
#[test]
fn a_command_that_hands_nothing_is_shown_its_holder_whole_and_handed_nothing() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let plain = command(&["pi", "--session", "a-session"]);
    let (words, input) = started_with(dir.path(), &plain);
    let told = words.iter().position(|word| word == "--");
    let told = told.expect("the holder's own words end at `--`");
    assert!(
        !words[..told].iter().any(|word| word == "--handed"),
        "a holder whose command hands nothing is told that it is handed to it: {words:?}"
    );
    assert_eq!(
        words[told + 1..],
        plain,
        "what follows `--` isn't the whole of a command that hands nothing"
    );
    assert_eq!(
        String::from_utf8_lossy(&input),
        "",
        "the holder of a command that hands nothing was given words on its standard input"
    );
}
