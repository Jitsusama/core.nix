//! The lines a node says in its log, through `said!`: written to stderr,
//! which the journal keeps, and in a test kept too, on the thread that
//! said them, so the test reads each line as it was printed rather than
//! the helper that made it.

use std::io::Write;

/// Writes `line` to stderr as [`tell`] does, keeping it for a test on
/// this thread to read as it was written. Under test it goes where
/// libtest captures what a test prints, shown only beside a failure.
pub fn say(line: &str) {
    let line = crate::declared::controls_escaped(line);
    #[cfg(test)]
    SAID.with_borrow_mut(|said| said.push(line.clone()));
    said_to(&mut log(), &line);
}

/// Says `value` as one line of JSON after `prefix`, as [`say`] says a
/// line, each character it would escape escaped as JSON escapes it
/// instead, so the line still reads as the JSON it was. Such characters
/// stand only within its strings, as the rest of JSON is ASCII.
pub fn say_json(prefix: &str, value: &serde_json::Value) {
    let mut line = prefix.to_owned();
    for c in value.to_string().chars() {
        if crate::declared::escaped(c) {
            let mut units = [0; 2];
            for unit in c.encode_utf16(&mut units) {
                let _ = std::fmt::Write::write_fmt(&mut line, format_args!("\\u{unit:04x}"));
            }
        } else {
            line.push(c);
        }
    }
    say(&line);
}

/// Writes `line` to stderr, as a command tells whoever ran it, and as the
/// node's log takes each line: each control and format character escaped
/// as [`crate::declared::controls_escaped`] does, since most lines quote
/// what another machine or a worker sent, so those words can't start a
/// line that reads as this node's own or turn the rest; whole, in one
/// write; and never panicking where nobody reads stderr any more. Text
/// already escaped is written as it is.
pub fn tell(line: &str) {
    said_to(&mut log(), &crate::declared::controls_escaped(line));
}

/// Writes `controls` to stderr as they are, only where it is a terminal:
/// the escapes that put a terminal back as it was, which no line carries
/// and nowhere else wants.
pub fn to_terminal(controls: &str) {
    use std::io::IsTerminal as _;
    let mut terminal = std::io::stderr();
    if terminal.is_terminal() {
        // A terminal that won't take it has nothing to put back.
        let _ = terminal.write_all(controls.as_bytes());
    }
}

/// Whether what is said here is read at a terminal, where someone may
/// answer it: asked here, so no other module names stderr to learn it.
pub fn read_at_a_terminal() -> bool {
    use std::io::IsTerminal as _;
    std::io::stderr().is_terminal()
}

/// A log for code that writes to an [`std::io::Write`]: each whole line
/// written to it is said as [`say`] says one, escaped and in one write,
/// and a part line waits for the rest of it.
#[derive(Default)]
pub struct Log(Vec<u8>);

impl Write for Log {
    fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
        self.0.extend_from_slice(bytes);
        while let Some(end) = self.0.iter().position(|&byte| byte == b'\n') {
            let line: Vec<u8> = self.0.drain(..=end).collect();
            say(&String::from_utf8_lossy(&line[..end]));
        }
        Ok(bytes.len())
    }

    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

/// The node's log: stderr, which the journal keeps.
#[cfg(not(test))]
fn log() -> impl Write {
    std::io::stderr().lock()
}

/// Under test, the log is what libtest captures, which `eprint!` reaches
/// and a write to stderr's own handle gets past.
#[cfg(test)]
fn log() -> impl Write {
    Captured
}

/// What libtest captures of a test's stderr, each write kept for the
/// test on this thread to read.
#[cfg(test)]
struct Captured;

#[cfg(test)]
impl Write for Captured {
    fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
        WRITTEN.with_borrow_mut(|written| written.push(bytes.to_vec()));
        eprint!("{}", String::from_utf8_lossy(bytes));
        Ok(bytes.len())
    }

    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

/// Writes `line` and its newline to `log` together, so no other writer
/// sharing it lands between them; a pipe keeps one write whole up to its
/// own limit, 512 bytes on some systems. A log that can't be written loses
/// the line rather than stopping what said it, since nowhere is left to
/// say so and a node goes on while its journal is away.
fn said_to(log: &mut impl Write, line: &str) {
    let _ = log.write_all(format!("{line}\n").as_bytes());
}

#[cfg(test)]
thread_local! {
    /// Each line said on this thread, in order. A test runs on a thread of
    /// its own, as does each runtime's task it spawns on the current
    /// thread, so no test reads another's lines.
    static SAID: std::cell::RefCell<Vec<String>> = const { std::cell::RefCell::new(Vec::new()) };

    /// Each write the log took on this thread, in order.
    static WRITTEN: std::cell::RefCell<Vec<Vec<u8>>> = const { std::cell::RefCell::new(Vec::new()) };
}

/// Each line said on this thread so far, in order.
#[cfg(test)]
pub fn said() -> Vec<String> {
    SAID.with_borrow(Clone::clone)
}

#[cfg(test)]
mod tests {
    use std::io;

    #[test]
    fn a_line_said_is_kept_escaped_as_one() {
        said!("from {}", "ter\nn\u{202e}");
        assert_eq!(super::said(), ["from ter\\nn\\u{202e}"]);
    }

    #[test]
    fn a_line_said_reaches_the_log_whole_in_one_write() {
        said!("from {}", "ter\nn");
        assert_eq!(
            super::WRITTEN.with_borrow(Clone::clone),
            [b"from ter\\nn\n"],
            "escaped, with its newline, in one write"
        );
    }

    // #696's round (A): a line a command told went to stderr as given, so
    // a far machine's or a worker's words it quoted could start a line of
    // their own or turn the terminal it showed in.
    #[test]
    fn a_line_told_reaches_the_log_escaped() {
        super::tell("from ter\nn\u{1b}[2J\u{202e}");
        assert_eq!(
            super::WRITTEN.with_borrow(Clone::clone),
            [b"from ter\\nn\\u{1b}[2J\\u{202e}\n"],
            "escaped, as said! escapes a line, with its newline, in one write"
        );
    }

    // #711's round (C): a lend's and a push's lines are JSON a reader
    // parses, and the log's own escapes, such as `\u{2028}`, aren't JSON's,
    // so a branch or a refusal holding one broke the line.
    #[test]
    fn a_json_line_stays_json_with_each_control_escaped() {
        let value = serde_json::json!({"why": "a\u{2028}b\u{7f}c\u{85}d\u{202e}e\u{e0001}"});
        super::say_json("mycelium-lend: ", &value);
        let said = super::said();
        assert_eq!(
            said,
            [r#"mycelium-lend: {"why":"a\u2028b\u007fc\u0085d\u202ee\udb40\udc01"}"#],
            "each escaped as JSON escapes it"
        );
        let read: serde_json::Value =
            serde_json::from_str(&said[0]["mycelium-lend: ".len()..]).expect("JSON");
        assert_eq!(read, value, "and it reads back as it was");
    }

    // #709's round (A) and #711's (A): a command's closing failure went to
    // stderr as its error read, and the error often quotes a far node's
    // answer, so a newline in it is escaped as any other control is.
    #[test]
    fn a_line_told_keeps_a_newline_it_quotes_within_it() {
        super::tell("<3>mycelium: from ter\u{202e}n\nwren\r");
        assert_eq!(
            super::WRITTEN.with_borrow(Clone::clone),
            [b"<3>mycelium: from ter\\u{202e}n\\nwren\\r\n"],
            "one line, escaped, in one write"
        );
    }

    // #703's third round (A): the sprout's left-out lines went to a log
    // that was stderr's own handle, so a seed's words went out raw.
    #[test]
    fn a_log_says_each_whole_line_escaped_and_keeps_a_part_for_its_rest() {
        use std::io::Write as _;
        let mut log = super::Log::default();
        write!(log, "left out ter\u{202e}n\nleft ").expect("a log takes it");
        assert_eq!(super::said(), ["left out ter\\u{202e}n"], "the whole line");
        writeln!(log, "out wren").expect("a log takes it");
        assert_eq!(
            super::said(),
            ["left out ter\\u{202e}n", "left out wren"],
            "the part line once its rest came"
        );
    }

    /// `text`, a source, as far as its tests, which begin at a line `mod
    /// tests {` alone at the file's own level, as here: a `mod tests;` or
    /// `mod tests_more` names other code and goes on, and a test module
    /// nested in code, as a platform's own is, leaves the code after it.
    fn before_its_tests(text: &str) -> String {
        let before: Vec<&str> = text
            .lines()
            .take_while(|line| *line != "mod tests {")
            .collect();
        before.join("\n")
    }

    // #711's round (B): a test module nested in code ended the read, so
    // the code after it went unread.
    #[test]
    fn a_sources_tests_begin_only_at_its_own_level() {
        let source = "fn a() {}\nmod mac {\n    mod tests {\n    }\n    fn b() {}\n}\nmod tests {\n    fn c() {}\n}";
        assert_eq!(
            before_its_tests(source),
            "fn a() {}\nmod mac {\n    mod tests {\n    }\n    fn b() {}\n}",
            "the code after a nested test module read, the file's own tests not"
        );
    }

    /// The crate's sources outside this module, each read as far as its
    /// tests, as [`before_its_tests`] says.
    fn sources_before_their_tests() -> Vec<(std::path::PathBuf, String)> {
        fn walk(folder: &std::path::Path, found: &mut Vec<std::path::PathBuf>) {
            for entry in std::fs::read_dir(folder).expect("the crate's sources") {
                let path = entry.expect("an entry").path();
                if path.is_dir() {
                    if path.file_name().is_some_and(|name| name != "tests") {
                        walk(&path, found);
                    }
                } else if path.extension().is_some_and(|ext| ext == "rs")
                    && path.file_name().is_some_and(|name| name != "tests.rs")
                {
                    found.push(path);
                }
            }
        }
        let src = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
        let mut found = Vec::new();
        walk(&src, &mut found);
        found
            .into_iter()
            .filter(|path| *path != src.join("lines.rs") && *path != src.join("main.rs"))
            .map(|path| {
                let text = std::fs::read_to_string(&path).expect("a source");
                let before = before_its_tests(&text);
                (path, before)
            })
            .collect()
    }

    /// Many lines quote what another machine, a provider or a worker
    /// said, so each goes through this module's writer, which escapes it:
    /// none written to stderr another way can draw a line of its own.
    /// main.rs is a crate of its own, and this module is the writer. A
    /// child handed our stderr by name, `Stdio::inherit`, writes there raw
    /// too, so that fails as well, but for the holder's own line in
    /// hold/start.rs, whose child is this crate and says its lines
    /// through here. A child whose stderr is never set inherits it
    /// unnamed, which this doesn't catch.
    #[test]
    fn no_line_outside_the_tests_reaches_stderr_but_through_here() {
        let ways = ["eprintln!", "eprint!", "dbg!", "stderr()", "Stdio::inherit"];
        let holder = std::path::Path::new("src/hold/start.rs");
        let raw: Vec<String> = sources_before_their_tests()
            .iter()
            .flat_map(|(path, text)| {
                let own = path.ends_with(holder);
                text.lines()
                    .enumerate()
                    .filter(|(_, line)| !line.trim_start().starts_with("//"))
                    .filter(move |(_, line)| {
                        ways.iter().any(|way| line.contains(way))
                            && !(own && line.trim() == "Stdio::inherit()")
                    })
                    .map(|(at, line)| format!("{}:{}: {}", path.display(), at + 1, line.trim()))
                    .collect::<Vec<_>>()
            })
            .collect();
        assert!(
            raw.is_empty(),
            "lines written past the log's writer: {raw:#?}"
        );
    }

    /// A log that refuses every write, as a journal gone away does.
    struct Gone;

    impl io::Write for Gone {
        fn write(&mut self, _: &[u8]) -> io::Result<usize> {
            Err(io::Error::from(io::ErrorKind::BrokenPipe))
        }

        fn flush(&mut self) -> io::Result<()> {
            Ok(())
        }
    }

    #[test]
    fn a_line_said_to_a_log_gone_away_goes_on() {
        super::said_to(&mut Gone, "from tern");
    }

    /// A log that keeps each write apart, as the journal reads what
    /// processes sharing a stderr wrote between them.
    #[derive(Default)]
    struct Writes(Vec<Vec<u8>>);

    impl io::Write for Writes {
        fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
            self.0.push(bytes.to_vec());
            Ok(bytes.len())
        }

        fn flush(&mut self) -> io::Result<()> {
            Ok(())
        }
    }

    #[test]
    fn a_line_said_reaches_the_log_in_one_write() {
        let mut log = Writes::default();
        super::said_to(&mut log, "from tern");
        assert_eq!(
            log.0,
            [b"from tern\n"],
            "another's words can't land mid-line"
        );
    }
}
