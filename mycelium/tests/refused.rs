//! How `mycelium` says the refusal a command ends on: through a pipe
//! its one line, as every program that reads it has it, and at a
//! terminal what was refused under the failed mark with the rest of
//! the sentence under it, every word kept and the ending the same.

use std::io::Read as _;
use std::path::Path;
use std::process::{Command, Stdio};
use std::sync::mpsc;
use std::time::{Duration, Instant};

/// How long a command at a terminal is given to end.
const PATIENCE: Duration = Duration::from_secs(30);

/// A terminal wider than any of the refusals here, wherever the
/// folder their socket is named in stands.
const WIDE: u16 = 500;

/// A terminal narrower than the longest of them.
const NARROW: u16 = 60;

/// A refusal: the words asked, what the command says of them after its
/// name, and how it ends.
struct Refusal {
    words: Vec<String>,
    sentence: String,
    code: i32,
}

/// Three refusals no node is needed for, each naming the socket in
/// `folder` that nothing answers at: one whose sentence goes on past
/// what was refused, one that is what was refused alone, and one for
/// words that asked what can't be done.
fn refusals(folder: &Path) -> [Refusal; 3] {
    let socket = folder.join("none.sock").display().to_string();
    let unanswered = format!("no node answers at {socket}: No such file or directory (os error 2)");
    let asked = |words: &[&str]| words.iter().map(|word| (*word).to_owned()).collect();
    [
        Refusal {
            words: asked(&["--realm", "work", "--socket", &socket, "attach", "nosuch"]),
            sentence: format!(
                "nothing is held as nosuch; `mycelium holds` lists what is, and no cell is \
                 read by that name: {unanswered}"
            ),
            code: 1,
        },
        Refusal {
            words: asked(&["--realm", "work", "--socket", &socket, "networks"]),
            sentence: unanswered,
            code: 1,
        },
        Refusal {
            words: asked(&["--socket", &socket, "networks"]),
            sentence: "say which realm, with --realm or MYCELIUM_REALM".to_owned(),
            code: 64,
        },
    ]
}

/// `mycelium` asked `words` with `folder` as its home and its runtime
/// folder, no realm set and nothing inked.
fn mycelium(words: &[String], folder: &Path) -> Command {
    let mut command = Command::new(env!("CARGO_BIN_EXE_mycelium"));
    command
        .args(words)
        .env_remove("MYCELIUM_REALM")
        .env_remove("COLUMNS")
        .env("NO_COLOR", "1")
        .env("HOME", folder)
        .env("XDG_RUNTIME_DIR", folder)
        .stdin(Stdio::null());
    command
}

/// What `words` say at a terminal `columns` wide, and how they end.
/// All they say is read to the terminal's end on a thread of its own
/// that reads before the command runs: one system keeps what a program
/// wrote for a reader that comes once it has gone, and another may not,
/// or may hold the program until it is read.
fn at_a_terminal(words: &[String], folder: &Path, columns: u16) -> (Option<i32>, String) {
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
    let mut running = pty_process::blocking::Command::from(mycelium(words, folder))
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
    (code, said)
}

/// The words of `sentence`, a `;` that closes one taken off it, but
/// for the word that names the socket: a path wider than the terminal
/// is one word nothing can wrap, which the terminal kit cuts in its
/// middle.
fn words_of(sentence: &str) -> Vec<&str> {
    sentence
        .split_whitespace()
        .filter(|word| !word.contains('/'))
        .map(|word| word.trim_end_matches(';'))
        .collect()
}

#[test]
fn a_refusal_through_a_pipe_is_its_one_line() {
    let folder = tempfile::tempdir().expect("a folder");
    for refusal in refusals(folder.path()) {
        let ran = mycelium(&refusal.words, folder.path())
            .output()
            .expect("mycelium runs");
        assert_eq!(
            String::from_utf8_lossy(&ran.stderr),
            format!("mycelium: {}\n", refusal.sentence),
            "{:?} is refused in one line",
            refusal.words
        );
        assert!(ran.stdout.is_empty(), "and answers nothing: {ran:?}");
        assert_eq!(ran.status.code(), Some(refusal.code), "{:?}", refusal.words);
    }
}

#[test]
fn a_refusal_at_a_terminal_ends_as_it_does_through_a_pipe() {
    let folder = tempfile::tempdir().expect("a folder");
    for refusal in refusals(folder.path()) {
        let (code, said) = at_a_terminal(&refusal.words, folder.path(), WIDE);
        assert_eq!(code, Some(refusal.code), "{:?}: {said}", refusal.words);
    }
}

#[test]
fn a_refusal_at_a_terminal_keeps_every_word_in_its_order() {
    let folder = tempfile::tempdir().expect("a folder");
    for columns in [WIDE, NARROW] {
        for refusal in refusals(folder.path()) {
            let (_, said) = at_a_terminal(&refusal.words, folder.path(), columns);
            // Its first word is whose refusal it is: the command's name, or
            // the failed mark.
            assert_eq!(
                words_of(&said)[1..],
                words_of(&refusal.sentence),
                "{:?} at {columns} columns: {said}",
                refusal.words
            );
        }
    }
    // And where the terminal has the width for it, the socket's name too.
    let [longer, ..] = refusals(folder.path());
    let socket = &longer.words[3];
    let (_, said) = at_a_terminal(&longer.words, folder.path(), WIDE);
    assert!(
        said.contains(socket.as_str()),
        "{socket} is said whole: {said}"
    );
}

#[test]
fn a_refusal_at_a_terminal_opens_on_what_was_refused_under_the_failed_mark() {
    let folder = tempfile::tempdir().expect("a folder");
    let [longer, alone, wrongly] = refusals(folder.path());
    let (_, said) = at_a_terminal(&longer.words, folder.path(), WIDE);
    assert_eq!(
        said.lines().next(),
        Some("✕ nothing is held as nosuch"),
        "what was refused stands alone on the first line: {said}"
    );
    for refusal in [alone, wrongly] {
        let (_, said) = at_a_terminal(&refusal.words, folder.path(), WIDE);
        assert_eq!(
            said,
            format!("✕ {}\n", refusal.sentence),
            "a refusal that is one thing is said whole under the mark"
        );
    }
}

#[test]
fn the_rest_of_a_refusal_stands_under_what_was_refused() {
    let folder = tempfile::tempdir().expect("a folder");
    let [longer, ..] = refusals(folder.path());
    let (_, said) = at_a_terminal(&longer.words, folder.path(), WIDE);
    let (_, rest) = longer
        .sentence
        .split_once("; ")
        .expect("a sentence that goes on");
    assert_eq!(
        said.lines().skip(1).collect::<Vec<_>>(),
        [format!("  {rest}")],
        "what follows is one line, two cells in: {said}"
    );
}

#[test]
fn a_refusal_at_a_narrow_terminal_wraps_within_it_under_its_own_words() {
    let folder = tempfile::tempdir().expect("a folder");
    let [longer, ..] = refusals(folder.path());
    let (_, said) = at_a_terminal(&longer.words, folder.path(), NARROW);
    let wider: Vec<&str> = said
        .lines()
        .filter(|line| line.chars().count() > usize::from(NARROW))
        .collect();
    assert!(wider.is_empty(), "no line runs past it: {wider:#?}");
    assert!(
        said.lines().skip(1).all(|line| line.starts_with("  ")),
        "each line after the first is two cells in: {said}"
    );
    assert!(said.lines().count() > 2, "and it wraps: {said}");
}
