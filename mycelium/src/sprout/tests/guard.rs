//! The guard a sprout's command stands behind: its shell words, and
//! which guards a command is known as a sprout's behind.

use super::*;

/// What a guard says that names both of what a session beginning in
/// home comes of: the words a sprout's command stands behind.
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
            "mycelium sprout: this session would begin in that machine's home, where no ",
            "sprout may begin, so nothing was started. Either the folder asked for isn't on ",
            "that machine, or what starts sessions there began this one in home and not in ",
            "that folder. Ask again naming a folder that machine has; where it has this one, ",
            "no ask mends it: that is for whoever keeps that machine, so tell them.",
            "\" >&2; sleep 10; exit 1; fi; exec \"$@\"",
        ),
        "wanted the guard a sprout's command stands behind to say either cause"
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

// A session begins in home by one of two causes: the folder asked for
// isn't there, or a launcher begins it in home whatever folder was
// asked. A guard is told no folder and can't tell them apart, so a
// sprout's command stands behind the words that say both. An older
// build's stands behind the first cause alone, and a node knows a
// command behind either: one of such a build is a sprout's to it too.
#[test]
fn a_sprouts_command_is_known_behind_the_guard_that_says_either_cause_too() {
    assert_eq!(
        behind(EITHER_CAUSE),
        command("hello", None),
        "wanted a sprout's command behind the guard that says either cause"
    );
    assert!(
        is_a_sprouts(&behind(EITHER_CAUSE)),
        "wanted the command this build makes known as a sprout's: {:?}",
        behind(EITHER_CAUSE).get(2)
    );
    assert!(
        is_a_sprouts(&behind(NO_SUCH_FOLDER)),
        "wanted a command behind an older build's guard known as a sprout's: {:?}",
        behind(NO_SUCH_FOLDER).get(2)
    );
}

/// A sprout of `tidy the rows` in `src/rows` that says its session
/// has no screen of pi's, and `more` too, read as its asker says it.
fn with_no_screen(more: &[(&str, &str)]) -> Sprout {
    let mut said = serde_json::json!({
        "words": ["tidy", "the", "rows"],
        "folder": "src/rows",
        "screen": "none",
    });
    for (key, word) in more {
        said[*key] = (*word).into();
    }
    serde_json::from_value(said).expect("a sprout may say its session has no screen of pi's")
}

/// The command `asked` starts, judged from `kestrel`'s home on
/// `osprey`, which has the folder it names.
fn begins_with(asked: &Sprout) -> Vec<String> {
    let disk = Held::of(&["/home/kestrel/src/rows"], &[]);
    let home = Path::new("/home/kestrel");
    let sprouted = starting(asked, home, home, "osprey", &disk).expect("it starts");
    sprouted.start.command
}

// A window draws a session itself only where pi draws nothing, and pi
// is told so by one variable. A sprout that asks for it has the
// variable set just before pi, the model it names still last, and
// its command is a sprout's own still, so a machine it is placed on
// keeps the fence it declares as it does any sprout's.
#[test]
fn a_sprout_with_no_screen_of_pis_sets_the_variable_before_pi_and_stays_a_sprouts_own() {
    let bare = begins_with(&with_no_screen(&[]));
    assert_eq!(
        bare[bare.len() - 2..],
        ["PI_SCREEN=none", "pi"],
        "wanted the variable set just before pi: {bare:?}"
    );
    assert!(is_a_sprouts(&bare), "a sprout's own still: {bare:?}");

    let model = "anthropic/claude-fable-5-2";
    let named = begins_with(&with_no_screen(&[("model", model)]));
    assert_eq!(
        named[named.len() - 4..],
        ["PI_SCREEN=none", "pi", "--model", model],
        "wanted the model it names last still: {named:?}"
    );
    assert!(is_a_sprouts(&named), "a sprout's own still: {named:?}");

    let plain = begins_with(&sprouting("tidy the rows", Some("src/rows"), None));
    assert!(
        !plain.iter().any(|word| word.starts_with("PI_SCREEN")),
        "a sprout that says nothing of a screen sets no such variable: {plain:?}"
    );
}

// A command is known as a sprout's by equality and never by shape,
// so the one word more is taken only as a sprout's command is made
// with it: once, just before pi, with its one value.
#[test]
fn the_screen_word_is_a_sprouts_own_only_once_just_before_pi_with_its_one_value() {
    const SEED: &str = r#"{"v":1}"#;
    let with = |at: usize, word: &str| {
        let mut said = command("hello", Some(SEED));
        said.insert(at, word.to_owned());
        said
    };
    let pi = command("hello", Some(SEED)).len() - 1;
    assert!(
        is_a_sprouts(&with(pi, "PI_SCREEN=none")),
        "wanted the word just before pi taken: {:?}",
        with(pi, "PI_SCREEN=none")
    );
    let mut unseeded = command("hello", None);
    unseeded.insert(unseeded.len() - 1, "PI_SCREEN=none".to_owned());
    assert!(is_a_sprouts(&unseeded), "and with no seed: {unseeded:?}");
    for (at, word, why) in [
        (pi, "PI_SCREEN=pi", "another value"),
        (pi, "PI_SCREEN=", "no value"),
        (pi, "PI_SCREENS=none", "another variable"),
        (pi, "NODE_OPTIONS=none", "a variable no sprout sets"),
        (pi + 1, "PI_SCREEN=none", "after pi"),
        (pi - 1, "PI_SCREEN=none", "before its seed"),
        (pi - 2, "PI_SCREEN=none", "before its first words"),
    ] {
        let said = with(at, word);
        assert!(!is_a_sprouts(&said), "{why} is no sprout's own: {said:?}");
    }
    let mut twice = with(pi, "PI_SCREEN=none");
    twice.insert(pi, "PI_SCREEN=none".to_owned());
    assert!(!is_a_sprouts(&twice), "said twice: {twice:?}");
}

// A session says which kind of starter chose its realm from one
// variable of its pi. A sprout's command that sets it to a sprout's
// own word, last before pi and after the word that leaves it no
// screen, is a sprout's own still, so a machine that takes such a
// start keeps the fence it declares. Another word of that variable,
// or that word anywhere else, is no sprout's.
#[test]
fn the_word_that_a_sprout_chose_its_realm_is_a_sprouts_own_only_last_before_pi() {
    const SEED: &str = r#"{"v":1}"#;
    let ending = |seed: Option<&str>, last: &str| {
        let mut said = command("hello", seed);
        said.pop();
        said.extend(last.split(' ').map(str::to_owned));
        said
    };
    for (seed, last, why) in [
        (None, "PI_REALM_CHOSEN_BY=sprout pi", "with no seed"),
        (Some(SEED), "PI_REALM_CHOSEN_BY=sprout pi", "after its seed"),
        (
            Some(SEED),
            "PI_SCREEN=none PI_REALM_CHOSEN_BY=sprout pi",
            "after the word that leaves it no screen",
        ),
        (
            None,
            "PI_REALM_CHOSEN_BY=sprout pi --model anthropic/claude-fable-5-2",
            "before the model it names",
        ),
    ] {
        let said = ending(seed, last);
        assert!(is_a_sprouts(&said), "wanted the word taken {why}: {said:?}");
    }
    for (last, why) in [
        (
            "PI_REALM_CHOSEN_BY=launcher pi",
            "a starter of the person's",
        ),
        ("PI_REALM_CHOSEN_BY= pi", "no value"),
        ("PI_REALM_CHOSEN_BY=sprouts pi", "another word"),
        ("PI_REALM_CHOSEN=sprout pi", "another variable"),
        (
            "PI_REALM_CHOSEN_BY=sprout PI_REALM_CHOSEN_BY=sprout pi",
            "said twice",
        ),
        (
            "PI_REALM_CHOSEN_BY=sprout PI_SCREEN=none pi",
            "before the screen's word",
        ),
        ("pi PI_REALM_CHOSEN_BY=sprout", "after pi"),
    ] {
        let said = ending(Some(SEED), last);
        assert!(!is_a_sprouts(&said), "{why} is no sprout's own: {said:?}");
    }
    let mut early = command("hello", Some(SEED));
    early.insert(early.len() - 2, "PI_REALM_CHOSEN_BY=sprout".to_owned());
    assert!(
        !is_a_sprouts(&early),
        "before its seed is no sprout's own: {early:?}"
    );
}
