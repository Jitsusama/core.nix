//! The lines a node says in its log, through `said!`: written to stderr,
//! which the journal keeps, and in a test kept too, on the thread that
//! said them, so the test reads each line as it was printed rather than
//! the helper that made it.

use std::io::Write;

/// Writes `line` to stderr, keeping it for a test on this thread to read.
/// Under test it goes where libtest captures what a test prints, shown
/// only beside a failure.
pub fn say(line: &str) {
    #[cfg(test)]
    {
        SAID.with_borrow_mut(|said| said.push(line.to_owned()));
        eprintln!("{line}");
    }
    #[cfg(not(test))]
    said_to(&mut std::io::stderr().lock(), line);
}

/// Writes `line` and its newline to `log` in one write, so no other
/// writer sharing it lands mid-line. A log that can't be written loses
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
    fn a_line_said_reaches_the_log_with_its_newline() {
        let mut log = Vec::new();
        super::said_to(&mut log, "from ter\\nn");
        assert_eq!(log, b"from ter\\nn\n");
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
