//! What `mycelium --help` and each command's own help print. Every
//! help opens with the line to type and one line saying what it is
//! for, sets an example ahead of its options and closes on the next
//! help to run. The root sets its commands under headings that name
//! what each set holds, a line to each at a terminal wide enough for
//! it, and alone lists the options every command takes. What a
//! command says at length stands under its options, no word of it
//! gone. Through a pipe every help keeps within sixty columns, and at
//! a terminal within eighty. A short help says each option in a line
//! and leaves those only a cell's session says to the long one. Bare
//! `mycelium`, and a command typed with none of those under it, print
//! that help on stdout and end done.

use std::process::{Command, Stdio};
use std::time::Duration;

mod terminal;

/// How long a command at a terminal is given to end.
const PATIENCE: Duration = Duration::from_secs(30);

/// The headings help sets its commands under, in the order it does.
const HEADINGS: [&str; 8] = [
    "Sessions:",
    "Messages:",
    "Networks:",
    "Hyphae:",
    "Work:",
    "Machines:",
    "Health:",
    "The node:",
];

/// `mycelium` asked `words`, with no realm set and nothing inked.
fn mycelium(words: &[&str]) -> Command {
    let mut command = Command::new(env!("CARGO_BIN_EXE_mycelium"));
    command
        .args(words)
        .env_remove("MYCELIUM_REALM")
        .env_remove("COLUMNS")
        .env("NO_COLOR", "1")
        .stdin(Stdio::null());
    command
}

/// What `words` print into a pipe, the command having ended well with
/// nothing said on stderr.
fn piped(words: &[&str]) -> String {
    let ran = mycelium(words).output().expect("mycelium runs");
    assert!(ran.status.success(), "{words:?} ends well: {ran:?}");
    assert!(
        ran.stderr.is_empty(),
        "{words:?} says it on stdout: {ran:?}"
    );
    String::from_utf8(ran.stdout).expect("its answer is text")
}

/// What `words` print at a terminal `columns` wide, the command having
/// ended well ([`terminal::ran`]).
fn at_a_terminal(words: &[&str], columns: u16) -> String {
    let (code, said) = terminal::ran(mycelium(words), Some(columns), PATIENCE);
    assert_eq!(code, Some(0), "{words:?} ends well: {said}");
    said
}

/// The lines of `help` wider than `columns`.
fn wider(help: &str, columns: usize) -> Vec<&str> {
    help.lines()
        .filter(|line| line.chars().count() > columns)
        .collect()
}

/// The lines of `help` that list its commands: those after its usage
/// and before its options.
fn listing(help: &str) -> Vec<&str> {
    help.lines()
        .skip_while(|line| !line.starts_with("Usage:"))
        .skip(1)
        .take_while(|line| !line.ends_with("Options:"))
        .collect()
}

/// `help` with each run of spaces and line ends folded to one space,
/// so that words read the same wherever a line of them was broken.
fn folded(help: &str) -> String {
    help.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Where in `help` `words` open.
fn place(help: &str, words: &str) -> usize {
    help.find(words)
        .unwrap_or_else(|| panic!("help holds {words:?}: {help}"))
}

/// Where in `lines` the line that is `line` whole stands.
fn at(lines: &[&str], line: &str) -> usize {
    lines
        .iter()
        .position(|each| *each == line)
        .unwrap_or_else(|| panic!("help has the line {line:?}: {lines:#?}"))
}

/// Where in `lines` the line of the command `name` stands.
fn row(lines: &[&str], name: &str) -> usize {
    let opening = format!("  {name} ");
    lines
        .iter()
        .position(|each| each.starts_with(&opening))
        .unwrap_or_else(|| panic!("help lists {name}: {lines:#?}"))
}

/// Whether `help` lists `option`, said as it is typed, among its
/// options: on a line that opens with it where an option's name
/// stands, and not in the words said of another.
fn lists(help: &str, option: &str) -> bool {
    help.lines().any(|line| {
        let named = line
            .strip_prefix("      --")
            .or_else(|| line.strip_prefix("  -o, --"));
        named.and_then(|named| named.split_whitespace().next()) == option.strip_prefix("--")
    })
}

// Help is read in panes sixty columns wide and by whatever is piped
// it, so a pipe gets no line wider. It opens with the line to type,
// which a person came for, then the one line saying what the command
// is for.
#[test]
fn a_pipe_reads_help_within_sixty_columns_the_line_to_type_first() {
    let help = piped(&["--help"]);
    assert_eq!(wider(&help, 60), Vec::<&str>::new(), "within sixty: {help}");
    assert!(
        help.starts_with(
            "Usage: mycelium [OPTIONS] [COMMAND]\n\nA nimble core for agent networks\n\n"
        ),
        "the line to type, then what it is for: {help}"
    );
    assert!(help.contains("\n  -V, --version\n"), "{help}");
    assert!(help.contains("\nExample:\n  mycelium networks\n"), "{help}");
}

// The options every command takes are listed once, at the root, under
// a heading that says so; a command's own help lists its own alone,
// and still takes the others.
#[test]
fn the_options_every_command_takes_are_listed_at_the_root_alone() {
    let root = piped(&["--help"]);
    assert!(
        root.contains("\nGlobal Options:\n      --realm <REALM>\n"),
        "{root}"
    );
    assert!(root.contains("\n      --socket <SOCKET>\n"), "{root}");
    for words in [&["cells", "--help"][..], &["cells", "-h"]] {
        let help = piped(words);
        assert!(
            !help.contains("--realm") && !help.contains("--socket"),
            "{words:?} lists its own options alone: {help}"
        );
        assert!(help.contains("\nOptions:\n"), "{words:?}: {help}");
    }
    let taken = piped(&["cells", "--realm", "work", "--help"]);
    assert_eq!(taken, piped(&["cells", "--help"]), "it still takes them");
}

// A person asks help for the line to type, which stood under as many
// as forty-five lines of what the command says at length. It stands
// first, the one line saying what the command is for under it.
#[test]
fn a_command_s_help_opens_with_the_line_to_type_then_what_it_is_for() {
    let help = piped(&["cells", "--help"]);
    assert!(
        help.starts_with(
            "Usage: mycelium cells [OPTIONS] [WORDS]...\n\n\
             Lists the cells, or says what one is.\n\n\
             Arguments:\n"
        ),
        "{help}"
    );
    let brief = piped(&["cells", "-h"]);
    assert!(
        brief.starts_with(
            "Usage: mycelium cells [OPTIONS] [WORDS]...\n\n\
             Lists the cells, or says what one is\n\n\
             Arguments:\n"
        ),
        "{brief}"
    );
}

// The example stands ahead of the options, where it is read before a
// long list of them is, and what the command says at length under
// them, whole.
#[test]
fn a_help_sets_its_example_ahead_of_its_options_and_what_it_says_at_length_under_them() {
    let help = piped(&["cells", "--help"]);
    let example = place(&help, "\nExample:\n  mycelium cells HARBOR\n\nOptions:\n");
    let options = place(&help, "\nOptions:\n");
    let at_length = place(&help, "\nLists every cell: the sessions, worst first,");
    assert!(
        place(&help, "\nArguments:\n") < example && example < options && options < at_length,
        "what it takes, an example, its options, then the rest: {help}"
    );
    let root = piped(&["--help"]);
    assert!(
        root.contains("\nExample:\n  mycelium networks\n\nGlobal Options:\n"),
        "the root's too: {root}"
    );
}

// A terminal with the width reads a command's help at it, eighty
// columns at most, rather than at the sixty a pipe is given.
#[test]
fn a_terminal_with_the_width_reads_a_command_s_help_within_eighty() {
    let help = at_a_terminal(&["sprout", "--help"], 120);
    assert_eq!(
        wider(&help, 80),
        Vec::<&str>::new(),
        "within eighty: {help}"
    );
    assert!(
        !wider(&help, 60).is_empty(),
        "and with the width it has: {help}"
    );
}

// A command named with none of those under it is answered with its
// help on stdout, laid as its help is when asked, and ends done.
#[test]
fn a_group_named_with_none_of_its_commands_prints_its_help_as_it_is_laid() {
    let said = piped(&["lend"]);
    assert!(
        said.starts_with("Usage: mycelium lend <COMMAND>\n\n"),
        "the line to type first: {said}"
    );
    for group in ["stops", "lend", "forge", "web", "hyphae", "receptors"] {
        assert_eq!(
            piped(&[group]),
            piped(&[group, "-h"]),
            "the help `{group} -h` draws"
        );
    }
    assert_eq!(
        at_a_terminal(&["lend"], 100),
        at_a_terminal(&["lend", "-h"], 100),
        "at a terminal too"
    );
}

#[test]
fn help_reads_the_same_by_each_way_it_is_asked() {
    let help = piped(&["--help"]);
    assert_eq!(piped(&["-h"]), help, "by its letter");
    assert_eq!(piped(&["help"]), help, "by its word");
}

// The headings are the root's alone: a command that has commands
// under it lists them under one, and closes on the help of one.
#[test]
fn a_command_with_commands_under_it_lists_them_under_one_heading() {
    let help = piped(&["lend", "--help"]);
    assert!(
        help.starts_with(
            "Usage: mycelium lend <COMMAND>\n\n\
             Borrows model calls from another machine, or lends them.\n\n\
             Commands:\n"
        ),
        "the line to type, its own line, then its commands: {help}"
    );
    assert!(
        !help.contains("Sessions:"),
        "no heading of the root's: {help}"
    );
    assert!(
        help.ends_with("\nRun 'mycelium lend COMMAND --help' for more on a command.\n"),
        "{help}"
    );
}

// Only a leaf acts: bare `mycelium` prints the help `-h` draws, its
// commands under their headings, where a help is read.
#[test]
fn bare_mycelium_prints_the_help_its_letter_draws() {
    let said = piped(&[]);
    assert!(
        said.starts_with("Usage: mycelium [OPTIONS] [COMMAND]\n\n"),
        "the line to type first: {said}"
    );
    assert_eq!(said, piped(&["-h"]), "through a pipe");
    assert_eq!(
        at_a_terminal(&[], 100),
        at_a_terminal(&["-h"], 100),
        "at a terminal, set to its width"
    );
}

// A terminal narrower than sixty columns gets no line wider than it.
#[test]
fn a_narrow_terminal_s_help_keeps_within_it() {
    let help = at_a_terminal(&["--help"], 50);
    assert_eq!(wider(&help, 50), Vec::<&str>::new(), "within fifty: {help}");
}

// One run of fifty-seven commands in the order they were written says
// nothing of which to reach for. Each set stands under what it holds,
// what a person asks most first.
#[test]
fn help_sets_its_commands_under_headings_that_name_what_each_set_holds() {
    let help = piped(&["--help"]);
    let lines = listing(&help);
    assert!(!lines.contains(&"Commands:"), "no one run of them: {help}");
    let stands: Vec<usize> = HEADINGS.iter().map(|heading| at(&lines, heading)).collect();
    assert!(
        stands.is_sorted(),
        "the headings stand in their order: {stands:?}"
    );
    for (name, heading) in [
        ("sessions", 0),
        ("sprout", 0),
        ("messages", 1),
        ("unanswered", 1),
        ("networks", 2),
        ("hyphae", 3),
        ("run", 4),
        ("machines", 5),
        ("health", 6),
        ("node", 7),
    ] {
        let stood = row(&lines, name);
        let ends = stands.get(heading + 1).copied().unwrap_or(lines.len());
        assert!(
            stands[heading] < stood && stood < ends,
            "{name} stands under {}: {help}",
            HEADINGS[heading]
        );
    }
    assert_eq!(
        lines
            .iter()
            .filter(|line| line.starts_with("  sessions "))
            .count(),
        1,
        "a command is listed once: {help}"
    );
}

// At sixty columns half the commands' lines wrap, and the list runs
// past a hundred lines. A terminal with the width for it gives each
// command one line, and none wider than eighty.
#[test]
fn a_terminal_with_the_width_gives_each_command_one_line() {
    let help = at_a_terminal(&["--help"], 120);
    let lines = listing(&help);
    let wrapped: Vec<&&str> = lines
        .iter()
        .filter(|line| line.starts_with("   "))
        .collect();
    assert!(wrapped.is_empty(), "no command's line wraps: {wrapped:#?}");
    assert_eq!(
        wider(&help, 80),
        Vec::<&str>::new(),
        "within eighty: {help}"
    );
    assert!(
        lines.contains(&"  unanswered    Prints the questions and holds the mesh waits on"),
        "a line that wrapped at sixty stands whole: {help}"
    );
}

#[test]
fn help_closes_on_the_next_help_to_run() {
    let help = piped(&["--help"]);
    assert!(
        help.ends_with(
            "\n          Print version\n\n\
             Run 'mycelium COMMAND --help' for more on a command.\n"
        ),
        "under its last option: {help}"
    );
    // A command with none under it names where the options every
    // command takes are listed, which its own help leaves out.
    for words in [&["cells", "--help"][..], &["cells", "-h"]] {
        let help = piped(words);
        assert!(
            help.ends_with("\n\nRun 'mycelium --help' for the options every command takes.\n"),
            "{words:?}: {help}"
        );
    }
}

// A command's own help keeps within sixty through a pipe too.
#[test]
fn a_pipe_reads_a_command_s_help_within_sixty_columns() {
    for words in [
        &["cells", "--help"][..],
        &["cells", "-h"],
        &["sprout", "--help"],
        &["receptors", "--help"],
        &["receptors", "say", "--help"],
    ] {
        let help = piped(words);
        assert_eq!(
            wider(&help, 60),
            Vec::<&str>::new(),
            "{words:?} within sixty: {help}"
        );
    }
}

// What a command's help says stands in it whole, wherever each part
// is laid: what it says at length, its example and each option's own
// words.
#[test]
fn a_command_s_help_keeps_what_it_says_at_length() {
    let help = folded(&piped(&["cells", "--help"]));
    for words in [
        "Lists the cells, or says what one is.",
        "Lists every cell: the sessions, worst first, then the machines. Named by its name or \
         words of its title, a session is said with the networks it joined, and a machine as \
         `machines NAME` says it. `cell` is the same.",
        "Example: mycelium cells HARBOR",
        "--all Shows every cell, folding no long list",
        "-h, --help Print help (see a summary with '-h')",
    ] {
        assert!(help.contains(words), "{words:?} stands: {help}");
    }
    let brief = folded(&piped(&["cells", "-h"]));
    assert!(
        brief.contains("Lists the cells, or says what one is ")
            && !brief.contains("Lists every cell:"),
        "-h says its one line and nothing at length: {brief}"
    );
}

// The help asked at length lists every option a command takes, those
// only a cell's session says among them, and closes as every command's
// does.
#[test]
fn a_command_s_help_at_length_lists_every_option_it_takes() {
    let help = piped(&["sprout", "--help"]);
    for option in [
        "--on",
        "--need",
        "--tolerate",
        "--model",
        "--in",
        "--from",
        "--asker",
        "--once",
        "--typed",
        "--behind",
        "--persons-model",
        "--kind",
        "--quest",
        "--unattended",
        "--join",
        "--output",
    ] {
        assert!(lists(&help, option), "{option} is listed: {help}");
    }
    assert!(
        help.ends_with("\n\nRun 'mycelium --help' for the options every command takes.\n"),
        "{help}"
    );
}

// A short help is what a person reads to start one: each option in a
// line of its own, those only a cell's session says left to the help
// asked at length, which its closing line names. A sprout's ran 124
// lines, each option's every word in it.
#[test]
fn a_short_help_says_each_option_in_a_line_and_leaves_a_cell_s_own_to_the_long_one() {
    let brief = at_a_terminal(&["sprout", "-h"], 100);
    let lines = brief.lines().count();
    assert!(lines <= 32, "within a screen, in {lines} lines: {brief}");
    for option in [
        "--on",
        "--need",
        "--tolerate",
        "--model",
        "--in",
        "--quest",
        "--unattended",
        "--join",
        "--output",
    ] {
        assert!(lists(&brief, option), "{option} is a person's: {brief}");
    }
    let a_cells = [
        "--from",
        "--asker",
        "--once",
        "--typed",
        "--behind",
        "--persons-model",
        "--kind",
    ];
    for option in a_cells {
        assert!(!lists(&brief, option), "{option} is a cell's: {brief}");
    }
    for brief in [brief, piped(&["sprout", "-h"])] {
        assert!(
            brief.ends_with("\n\nRun 'mycelium sprout --help' for every option.\n"),
            "closes on the help that lists the rest: {brief}"
        );
    }
}

// A command's help reads the same by its word as by its option, and
// a line that asks help beside a word no command takes is still
// refused as that line is without the ask.
#[test]
fn a_command_s_help_reads_the_same_by_its_word_and_a_wrong_line_is_still_refused() {
    assert_eq!(
        piped(&["help", "cells"]),
        piped(&["cells", "--help"]),
        "by its word"
    );
    let plain = mycelium(&["cells", "--bogus"])
        .output()
        .expect("mycelium runs");
    let beside = mycelium(&["cells", "--bogus", "--help"])
        .output()
        .expect("mycelium runs");
    assert_eq!(plain.status.code(), Some(64), "{plain:?}");
    assert_eq!(beside.status.code(), Some(64), "{beside:?}");
    assert!(beside.stdout.is_empty(), "no help is drawn: {beside:?}");
    assert_eq!(beside.stderr, plain.stderr, "said as it is without the ask");
}

// `sessions`, `messages` and `health` are each drawn for a person at a
// terminal, and each one's help said of `-o` that JSON is what the
// command prints unasked, two lines from where `sessions` says it
// draws a table. What the option says is what it does, wherever the
// command is read, and nothing of what the command prints without it.
#[test]
fn the_output_option_of_a_read_drawn_at_a_terminal_says_only_what_it_does() {
    for name in ["sessions", "messages", "health"] {
        let help = folded(&piped(&[name, "--help"]));
        assert!(
            help.contains("-o, --output <FORMAT> How to print it: JSON lines, whoever reads it"),
            "{name} says what `-o` does: {help}"
        );
        assert!(
            !help.contains("unasked"),
            "{name} says of nothing that it is printed unasked: {help}"
        );
    }
}

// `health` said a line of JSON is what it prints, and at a terminal
// it draws a table: its help says so as `sessions` says its own.
#[test]
fn healths_help_says_what_it_draws_at_a_terminal() {
    let help = folded(&piped(&["health", "--help"]));
    assert!(
        help.contains(
            "At a terminal, a table; anywhere else, one line of JSON, which says each link,"
        ),
        "{help}"
    );
}

// The root's headings hold every command: one that stood under none
// would be set under a heading that says nothing of it, so whoever
// adds a command names its heading.
#[test]
fn no_command_stands_under_a_heading_that_names_nothing() {
    let help = piped(&["--help"]);
    assert!(
        !help.lines().any(|line| line == "Other:"),
        "each command stands under a heading that names its set: {help}"
    );
}
