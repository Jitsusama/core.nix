//! What `mycelium --help` prints: the command's commands set under
//! headings that name what each set holds, a line to each at a
//! terminal wide enough for it, within sixty columns through a pipe,
//! and closing on the next help to run; with all else of it, a
//! command's own help and what bare `mycelium` says left as they were.

use std::io::Read as _;
use std::process::{Command, Stdio};
use std::sync::mpsc;
use std::time::{Duration, Instant};

/// How long a command at a terminal is given to end.
const PATIENCE: Duration = Duration::from_secs(30);

/// The headings help sets its commands under, in the order it does.
const HEADINGS: [&str; 8] = [
    "Sessions:",
    "Messages:",
    "Networks:",
    "Quests:",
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
/// ended well. All it says is read to its terminal's end on a thread of
/// its own that reads before it runs: one system keeps what a program
/// wrote for a reader that comes once it has gone, and another may not,
/// or may hold the program until it is read.
fn at_a_terminal(words: &[&str], columns: u16) -> String {
    let (mut terminal, its_end) = pty_process::blocking::open().expect("a terminal");
    terminal
        .resize(pty_process::Size::new(50, columns))
        .expect("the terminal takes its width");
    let (tell, shown) = mpsc::channel();
    std::thread::spawn(move || {
        let (mut all, mut some) = (Vec::new(), [0; 4096]);
        while let Ok(read @ 1..) = terminal.read(&mut some) {
            all.extend_from_slice(&some[..read]);
        }
        let _ = tell.send(String::from_utf8_lossy(&all).replace('\r', ""));
    });
    let mut running = pty_process::blocking::Command::from(mycelium(words))
        .spawn(its_end)
        .expect("the command runs at the terminal");
    let deadline = Instant::now() + PATIENCE;
    let code = loop {
        if let Some(ended) = running.try_wait().expect("it is looked at") {
            break ended.code();
        }
        if Instant::now() >= deadline {
            running.kill().expect("it is ended");
            panic!("{words:?} ran past {PATIENCE:?}");
        }
        std::thread::sleep(Duration::from_millis(20));
    };
    let said = shown
        .recv_timeout(PATIENCE)
        .expect("its terminal ends as it does");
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
        .take_while(|line| *line != "Options:")
        .collect()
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

// Help is read in panes sixty columns wide and by whatever is piped
// it, so a pipe gets no line wider, and what stood around the list of
// commands stands as it did.
#[test]
fn a_pipe_reads_help_within_sixty_columns_and_all_around_its_list_as_it_was() {
    let help = piped(&["--help"]);
    assert_eq!(wider(&help, 60), Vec::<&str>::new(), "within sixty: {help}");
    assert!(
        help.starts_with(
            "A nimble core for agent networks\n\nUsage: mycelium [OPTIONS] [COMMAND]\n\n"
        ),
        "it opens as it did: {help}"
    );
    assert!(
        help.contains("\nOptions:\n      --realm <REALM>\n"),
        "{help}"
    );
    assert!(help.contains("\n  -V, --version\n"), "{help}");
    assert!(help.contains("\nExample:\n  mycelium networks\n"), "{help}");
}

#[test]
fn help_reads_the_same_by_each_way_it_is_asked() {
    let help = piped(&["--help"]);
    assert_eq!(piped(&["-h"]), help, "by its letter");
    assert_eq!(piped(&["help"]), help, "by its word");
}

// The headings are the root's alone: a command's own help lists what
// is under it as clap does.
#[test]
fn a_command_s_own_help_is_laid_as_it_was() {
    let help = piped(&["lend", "--help"]);
    assert!(
        help.starts_with("Borrows model calls from another machine, or lends them"),
        "it opens with its own line: {help}"
    );
    assert!(help.contains("\nUsage: mycelium lend"), "{help}");
    assert!(help.contains("\nCommands:\n"), "{help}");
    assert!(
        !help.contains("Sessions:"),
        "no heading of the root's: {help}"
    );
}

#[test]
fn bare_mycelium_says_what_it_is_an_example_and_where_its_help_is() {
    assert_eq!(
        piped(&[]),
        "mycelium: a nimble core for agent networks\n\n\
         Example:\n  mycelium networks\n\n\
         Every command: mycelium --help\n"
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
            "\nExample:\n  mycelium networks\n\n\
             Run 'mycelium COMMAND --help' for more on a command.\n"
        ),
        "{help}"
    );
}
