//! How a name is said, case by case, and how one in quotes reads
//! back through a shell.

use std::path::PathBuf;
use std::process::Command;

use super::{NAMELESS, UNNAMING, machine, nameless, near, worded};
use crate::pause::SAID_MOST;

#[test]
fn a_name_that_isnt_whole_is_marked_ahead_of_its_quotes_and_a_whole_one_is_not() {
    let perhaps = |said: &str| format!("(perhaps not to the letter) {said}");
    let not = |said: &str| format!("(not to the letter) {said}");
    assert_eq!(
        [
            "room' (in work) 'x",
            "it's",
            "caf\u{e9}",
            "room\u{2019} (in work) \u{2018}x",
            "room` (in work) `x",
            r"a\b",
            "",
            "room ",
            "room\u{ad}",
            "a  room",
            "(perhaps not to the letter) x",
            "a room",
            "room",
            "room:1",
        ]
        .map(near),
        [
            perhaps(r"'room'\'' (in work) '\''x'"),
            perhaps(r"'it'\''s'"),
            perhaps("'caf\u{e9}'"),
            perhaps("'room\u{2019} (in work) \u{2018}x'"),
            perhaps("'room` (in work) `x'"),
            perhaps(r"'a'\\'b'"),
            perhaps("''"),
            not("'room'"),
            not("'room'"),
            not("'a room'"),
            "'(perhaps not to the letter) x'".to_owned(),
            "'a room'".to_owned(),
            "room".to_owned(),
            "'room:1'".to_owned(),
        ],
        "a name holding a single quote, or a backtick or a character from outside \
         ASCII that may be drawn as one, is marked ahead of its quotes, so what \
         follows the quote isn't read as the line's own, and a backtick stands \
         inside the quotes, where each shell reads it as itself; one holding a \
         backslash is marked so too, \
         its backslash outside the quotes, where the read-back case below has \
         each shell it runs or models read it alike; \
         one of nothing is marked so too; one shown \
         other than as it is, a blank or what is never drawn closed, is marked as \
         not to the letter, so it reads as no whole name's, though two such are \
         said alike here; a name holding a mark's words has them inside its \
         quotes, and a whole one is said unmarked, bare where it is one word \
         of letters, digits, dots, dashes and underscores that reads as a \
         name, and in quotes where it holds any other mark"
    );
}

#[test]
fn a_whole_one_word_name_that_reads_as_no_name_is_said_in_quotes() {
    assert_eq!(
        [
            "nothing", "All", "THEM", "and", "or", "not", "who", "several", "this", "two", "we",
            "no-one", "3", "007", "1.5", "2-3", "...", "-", "nothings", "allen", "thor", "ever",
            "r2", "3rd", "v1.5",
        ]
        .map(near),
        [
            "'nothing'",
            "'All'",
            "'THEM'",
            "'and'",
            "'or'",
            "'not'",
            "'who'",
            "'several'",
            "'this'",
            "'two'",
            "'we'",
            "'no-one'",
            "'3'",
            "'007'",
            "'1.5'",
            "'2-3'",
            "'...'",
            "'-'",
            "nothings",
            "allen",
            "thor",
            "ever",
            "r2",
            "3rd",
            "v1.5"
        ],
        "a machine may call itself by a word English says where a name would \
         stand, so `gave nothing the stop` would say no machine was given it \
         and `on room and more` that others were: such a word stands in \
         quotes, in any case, as a name some machine chose, whether it \
         stands for none, joins, denies, asks which, counts, points or is \
         said of a person; and \
         so does one holding no letter, which reads as a count, a range or \
         the line's own mark of a cut; a name that only starts or ends as \
         such a word, or is the start of one, or holds a letter among its \
         digits, is said bare"
    );
}

#[test]
fn each_word_listed_as_no_name_is_one_word_a_machine_may_be_called_by() {
    let mut seen = std::collections::BTreeSet::new();
    for word in UNNAMING {
        let plain = |one: char| one.is_ascii_lowercase() || one == '-';
        assert!(seen.insert(word), "{word} is listed once");
        assert!(
            word.chars().all(plain),
            "{word} is of lower-case letters and dashes alone, as the list is \
             kept by choice: a word holding a blank or another mark is said in \
             quotes whether it is listed or not"
        );
        assert_eq!(
            [near(word), near(&word.to_uppercase())],
            [format!("'{word}'"), format!("'{}'", word.to_uppercase())],
            "{word} is told in either case"
        );
    }
}

#[test]
fn a_names_blanks_are_closed_before_it_is_kept_short_and_one_cut_is_marked() {
    let not = |said: &str| format!("(not to the letter) {said}");
    let long = format!("{}'{}", "r".repeat(SAID_MOST), "r".repeat(SAID_MOST));
    assert_eq!(
        near(&long),
        not(&format!(
            "'{} ... {}'",
            "r".repeat(SAID_MOST - 100),
            "r".repeat(100)
        )),
        "a name cut short is marked as not to the letter, whatever the cut took"
    );
    let padded = format!("ro{}om", " ".repeat(SAID_MOST));
    assert_eq!(
        (near(&padded), near(&" ".repeat(SAID_MOST + 1))),
        (not("'ro om'"), not("''")),
        "and each run of blanks is closed before a name is kept short, so one \
         padded past what is kept is said by its words and never as the mark of \
         a cut"
    );
}

#[test]
fn a_machine_of_whose_name_nothing_is_drawn_is_said_in_words() {
    assert_eq!(
        ["", " ", "\u{200b}", "room", "it's"].map(machine),
        [
            "a machine with no usable name",
            "a machine with no usable name",
            "a machine with no usable name",
            "room",
            r"(perhaps not to the letter) 'it'\''s'"
        ],
        "a machine of whose name nothing is drawn is said in words as one of no \
         name, and any other as a name is"
    );
}

#[test]
fn machines_of_no_name_said_alike_are_said_by_their_number() {
    let in_realm = format!("{NAMELESS} (in 'a realm')");
    let named = machine(NAMELESS);
    assert_eq!(
        (
            [NAMELESS, &in_realm, "room", &named].map(|said| nameless(said, 3)),
            named.as_str()
        ),
        (
            [
                Some("3 machines with no usable name".to_owned()),
                Some("3 machines with no usable name (in 'a realm')".to_owned()),
                None,
                None
            ],
            "'a machine with no usable name'"
        ),
        "several machines of whose names nothing is drawn are said by their number, \
         a realm after them as it was, so a count never follows words that say \
         one machine; a machine that is named is left as it is said, one calling \
         itself by those words among them, which stands in quotes"
    );
}

/// `quoted` as sh, bash, zsh, dash and fish each read it, where
/// it holds only what all of them read alike: what stands in
/// single quotes, as it is, and outside them a backslash ahead
/// of a quote or of a backslash, as that one character. Nothing
/// where it holds anything else: a backslash inside quotes,
/// which fish reads as an escape, quotes left open, or a bare
/// character, which a shell may read as more than itself.
fn read_alike(quoted: &str) -> Option<String> {
    let mut word = String::new();
    let mut rest = quoted.chars();
    while let Some(one) = rest.next() {
        match one {
            '\'' => loop {
                match rest.next()? {
                    '\'' => break,
                    '\\' => return None,
                    inside => word.push(inside),
                }
            },
            '\\' => match rest.next()? {
                escaped @ ('\'' | '\\') => word.push(escaped),
                _ => return None,
            },
            _ => return None,
        }
    }
    Some(word)
}

/// The shells a name in quotes is read back by: the build's own
/// sh, and each other the package names for the script's cases
/// (`PINEAPPLE_SCRIPT_SHELLS`, dash and busybox's sh there). No
/// bash, zsh or fish is run: what those read is held by the model
/// alone (`read_alike`).
fn shells() -> Vec<PathBuf> {
    let named = std::env::var("PINEAPPLE_SCRIPT_SHELLS").unwrap_or_default();
    let others = named.split(':').filter(|shell| !shell.is_empty());
    std::iter::once("sh")
        .chain(others)
        .map(PathBuf::from)
        .collect()
}

#[test]
fn a_name_in_quotes_is_read_back_as_itself_and_runs_nothing() {
    for shown in [
        "",
        "room",
        "a room",
        "it's",
        "''",
        r"a\';id;\'",
        r"room\",
        r"\room",
        r"a\\b",
        r"a\b",
        r"\",
        r"'\",
        r"\'",
        "x $(echo ran)",
        "a' $(echo ran) '",
        "`echo ran`",
        "$HOME;echo ran",
        "a\"b",
        "-n",
        "%s*?[a]~",
        "b\u{fc}ro",
    ] {
        let quoted = worded(shown);
        assert_eq!(
            read_alike(&quoted).as_deref(),
            Some(shown),
            "a name in quotes holds only what sh, bash, zsh, dash and fish read alike, \
             no backslash inside its quotes and none outside them but ahead of a \
             quote or a backslash, and reads back as the name: {quoted}"
        );
        for shell in shells() {
            let read = Command::new(&shell)
                .arg("-c")
                .arg(format!("set -- {quoted}; printf '%s[%s]' \"$#\" \"$1\""))
                .output()
                .expect("the shell runs");
            assert_eq!(
                (
                    String::from_utf8_lossy(&read.stdout).as_ref(),
                    read.status.code()
                ),
                (format!("1[{shown}]").as_str(), Some(0)),
                "{} reads {quoted} back as the one word it was made from, counted, \
                 where none or two would count otherwise, and runs nothing of it",
                shell.display()
            );
        }
    }
}
