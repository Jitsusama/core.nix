//! The lines a node says in its log, through `said!`: written to stderr,
//! which the journal keeps, and in a test kept too, on the thread that
//! said them, so the test reads each line as it was printed rather than
//! the helper that made it.

use std::io::Write;

mod refusal;

pub use refusal::RefusalLine;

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

/// How long something must have lasted for a line to say how long: what
/// ends inside it says nothing of that, so a line unsaid reads as under
/// a second.
const LASTED_SAID_FROM: std::time::Duration = std::time::Duration::from_secs(1);

/// What a line says of something that `took` so long, its seconds to a
/// tenth, as a dial that failed and a hello that came each say how long
/// after their dial that was; none of what took under
/// [`LASTED_SAID_FROM`].
#[must_use]
pub fn lasted(took: std::time::Duration) -> Option<String> {
    (took >= LASTED_SAID_FROM).then(|| format!("{:.1} s", took.as_secs_f64()))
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

/// How many rows the terminal has that reads what is said here, or 0
/// where none reads it or it says none: asked here, as whether one
/// reads it is, so no other module names stderr to learn it.
pub fn terminal_rows() -> u16 {
    use std::io::IsTerminal as _;
    let terminal = std::io::stderr();
    if !terminal.is_terminal() {
        return 0;
    }
    rustix::termios::tcgetwinsize(terminal).map_or(0, |size| size.ws_row)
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

/// The lines said on this thread so far that hold `words`, in order,
/// kept here for each test that asks what the log said of something.
#[cfg(test)]
pub fn said_holding(words: &str) -> Vec<String> {
    let said = said().into_iter();
    said.filter(|line| line.contains(words)).collect()
}

/// Each write the log took on this thread so far, in order: what was
/// told ([`tell`]) as well as what was said.
#[cfg(test)]
pub fn written() -> Vec<Vec<u8>> {
    WRITTEN.with_borrow(Clone::clone)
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

    // How long a dial took is said from the seconds handed in, to a
    // tenth, and of nothing under a second, so a line unsaid reads as
    // that.
    #[test]
    fn what_lasted_is_said_in_seconds_to_a_tenth_from_a_second_up() {
        use std::time::Duration;
        assert_eq!(
            super::lasted(Duration::from_millis(74_449)).as_deref(),
            Some("74.4 s"),
            "wanted seconds to a tenth"
        );
        assert_eq!(
            super::lasted(Duration::from_secs(1)).as_deref(),
            Some("1.0 s"),
            "wanted a whole second said"
        );
        assert_eq!(
            super::lasted(Duration::from_millis(999)),
            None,
            "wanted nothing said of what took under a second"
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

    // A tag's block holds points with no character yet, U+E0000 and
    // U+E0002 to U+E001F, which nothing draws either: escaped as a
    // tag is, so the block is one a line is never handed unseen, and
    // what refuses a character by the log's escape refuses it whole.
    #[test]
    fn a_point_of_the_tags_block_with_no_character_yet_is_escaped_as_a_tag_is() {
        said!("from ter\u{e0000}n\u{e0002}\u{e001f} wr\u{e0001}\u{e0020}en\u{e007f}");
        assert_eq!(
            super::said(),
            ["from ter\\u{e0000}n\\u{e0002}\\u{e001f} wr\\u{e0001}\\u{e0020}en\\u{e007f}"],
            "each point of the block from its first to its last"
        );
        said!("from ter\u{dffff}n\u{e0080}");
        assert_eq!(
            super::said().last().map(String::as_str),
            Some("from ter\u{dffff}n\u{e0080}"),
            "and neither point beside the block"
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
