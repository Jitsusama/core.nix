//! The lines a node says in its log, through `said!`: written to stderr,
//! which the journal keeps, and in a test kept too, on the thread that
//! said them, so the test reads each line as it was printed rather than
//! the helper that made it.

/// Writes `line` to stderr, keeping it for a test on this thread to read.
pub fn say(line: &str) {
    #[cfg(test)]
    SAID.with_borrow_mut(|said| said.push(line.to_owned()));
    eprintln!("{line}");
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
    #[test]
    fn a_line_said_is_kept_escaped_as_one() {
        said!("from {}", "ter\nn\u{202e}");
        assert_eq!(super::said(), ["from ter\\nn\\u{202e}"]);
    }
}
