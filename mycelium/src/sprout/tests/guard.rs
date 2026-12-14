//! The guard a sprout's command stands behind: its shell words, and
//! which guards a command is known as a sprout's behind.

use super::*;

/// What a guard says that names both of what a session beginning in
/// home comes of: the words a command is to stand behind once every
/// node that judges a start knows one behind them.
const EITHER_CAUSE: &str = "mycelium sprout: this session would begin in that machine's home, \
     where no sprout may begin, so nothing was started. Either the folder asked for isn't on \
     that machine, or what starts sessions there began this one in home and not in that \
     folder. Ask again naming a folder that machine has; where it has this one, no ask mends \
     it: that is for whoever keeps that machine, so tell them.";

/// What an older build's guard says: the first cause alone. The words
/// are this file's own, so a letter moved in the program's copy shows
/// as a command of such a build that is known no more.
const NO_SUCH_FOLDER: &str = "mycelium sprout: that machine has no such folder, so this session \
     would begin in its home; nothing was started";

/// A sprout's command of one word, its guard saying `says` whichever
/// words this build's guard says.
fn behind(says: &str) -> Vec<String> {
    let mut said = command("hello", None);
    let [_, _, guard, ..] = said.as_mut_slice() else {
        panic!("wanted a sprout's command of a shell, its flag and its guard: {said:?}");
    };
    let (shell, words) = guard
        .split_once("echo \"")
        .expect("wanted a guard that says its words");
    let (_, after) = words
        .split_once("\" >&2")
        .expect("wanted a guard that says them to its error stream");
    *guard = format!("{shell}echo \"{says}\" >&2{after}");
    said
}

// A node of another build knows a sprout's command by its guard's
// shell words whole, so a letter moved here is a sprout no node but
// this build's knows. Nothing held them but the function that makes
// them.
#[test]
fn the_standing_guard_is_these_shell_words_letter_for_letter() {
    assert_eq!(
        guard(10),
        concat!(
            "here=$(pwd -P); home=$(cd \"$HOME\" 2>/dev/null && pwd -P); ",
            "if [ -n \"$home\" ] && [ \"$here\" = \"$home\" ]; then echo \"",
            "mycelium sprout: that machine has no such folder, so this session would begin ",
            "in its home; nothing was started",
            "\" >&2; sleep 10; exit 1; fi; exec \"$@\"",
        ),
        "the guard a sprout's command stands behind, as every build so far makes it"
    );
}

// A command is known as a sprout's by equality and never by shape: a
// session that could write one a node took for a sprout's would open
// a new pi in a fence it chose. So one a letter off a guard, in its
// shell or in its words, or behind no guard, is no sprout's.
#[test]
fn a_command_a_letter_off_a_guard_or_behind_none_is_no_sprouts() {
    for says in [NO_SUCH_FOLDER, EITHER_CAUSE] {
        let mut shell = behind(says);
        shell[2] = shell[2].replacen("pwd -P", "pwd -L", 1);
        assert!(
            !is_a_sprouts(&shell),
            "a guard whose shell differs by a letter is none: {:?}",
            shell[2]
        );
        let words = behind(&format!("{says} "));
        assert!(
            !is_a_sprouts(&words),
            "a guard whose words end on one blank more is none: {:?}",
            words[2]
        );
    }
    let mut bare = command("hello", None);
    bare[2] = r#"exec "$@""#.to_owned();
    assert!(
        !is_a_sprouts(&bare),
        "a command behind no guard is no sprout's"
    );
}

// A guard runs whatever follows it, so what follows is the command's
// own, word for word: a word put in ahead of what pi is told, as one
// that names what pi loads would be, or another program where the
// command's stands, leaves no sprout's command behind either guard.
#[test]
fn a_command_whose_words_after_a_guard_differ_is_no_sprouts() {
    for says in [NO_SUCH_FOLDER, EITHER_CAUSE] {
        let mut more = behind(says);
        more.insert(5, "LD_PRELOAD=/tmp/other.so".to_owned());
        assert!(
            !is_a_sprouts(&more),
            "a word put in after the guard makes it no sprout's: {:?}",
            &more[3..]
        );
        let mut other = behind(says);
        other[4] = "nice".to_owned();
        assert!(
            !is_a_sprouts(&other),
            "another program after the guard makes it no sprout's: {:?}",
            &other[3..]
        );
    }
}

// The guard's words are said by a shell within double quotes, which
// read a quote, a dollar, a backtick and a backslash as their own.
// Neither guard's words hold one, and a shell says the longer ones as
// they are written, their apostrophes with them.
#[test]
fn a_shell_says_the_words_of_either_guard_as_they_are_written() {
    for says in [NO_SUCH_FOLDER, EITHER_CAUSE] {
        assert!(
            !says.contains(['"', '$', '`', '\\']),
            "a shell's double quotes would read a letter of these words: {says}"
        );
        let home = tempfile::tempdir().expect("a home");
        let real = home.path().canonicalize().expect("a real home");
        let guard = behind(says)[2].replace(&format!("sleep {LINGER};"), "sleep 0;");
        let ran = std::process::Command::new("sh")
            .args(["-c", &guard, "sprout", "echo", "ran"])
            .current_dir(&real)
            .env("HOME", &real)
            .output()
            .expect("sh runs");
        assert_eq!(ran.status.code(), Some(1), "it ends in home: {ran:?}");
        assert_eq!(
            String::from_utf8_lossy(&ran.stderr),
            format!("{says}\n"),
            "the shell says the words whole and nothing else"
        );
        assert!(ran.stdout.is_empty(), "pi never ran: {ran:?}");
    }
}

// The standing guard says one cause of a session beginning in home,
// that the folder asked for isn't there, where a launcher that began
// it in home whatever folder was asked is another. Its words are part
// of the command a node knows a sprout by, so before any build says
// both causes every node must know a command behind those words too:
// a sprout asked of a node that didn't would be no sprout to it.
#[test]
fn a_sprouts_command_is_known_behind_the_guard_that_says_either_cause_too() {
    assert_eq!(
        behind(NO_SUCH_FOLDER),
        command("hello", None),
        "a sprout's command still stands behind the standing guard"
    );
    assert!(
        is_a_sprouts(&behind(NO_SUCH_FOLDER)),
        "and is known behind it"
    );
    assert!(
        is_a_sprouts(&behind(EITHER_CAUSE)),
        "a sprout's command behind the guard that says either cause is known, word for word: {:?}",
        behind(EITHER_CAUSE)[2]
    );
}
