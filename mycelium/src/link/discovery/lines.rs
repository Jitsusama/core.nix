//! The lines a links file says to dial, as a read by the clock
//! takes them and as a read a change woke does.

/// The lines a links file says, read after read by the clock: each
/// whole line, and a last line with no newline once a second such
/// read finds it unchanged.
#[derive(Debug, Default)]
pub(super) struct Lines {
    /// The last line with no newline the read before found.
    unended: Option<String>,
}

impl Lines {
    /// What a read of the file, which says `said`, takes of it: its
    /// lines to dial, and its last line where no newline ends it,
    /// settled or not, and it names a line to dial. An `early`
    /// read, one a change woke, settles no last line and is no read
    /// the next by the clock counts from, since two of them may
    /// fall inside one write.
    pub(super) fn taken(&mut self, said: &str, early: bool) -> (Vec<String>, Option<String>) {
        if early {
            let (whole, unended) = parts(said);
            let unended = unended.filter(|line| !line.starts_with('#'));
            return (to_dial(whole.lines()), unended.map(str::to_owned));
        }
        let lines = self.read(said);
        (lines, self.unended().map(str::to_owned))
    }

    /// The lines `said` names to dial, trimmed, past blanks and comments.
    pub(super) fn read(&mut self, said: &str) -> Vec<String> {
        let (whole, unended) = parts(said);
        let settled = unended.filter(|line| self.unended.as_deref() == Some(*line));
        self.unended = unended.map(str::to_owned);
        to_dial(whole.lines().chain(settled))
    }

    /// The last line with no newline the last read found, settled or
    /// not, where it names a line to dial.
    fn unended(&self) -> Option<&str> {
        self.unended
            .as_deref()
            .filter(|line| !line.starts_with('#'))
    }
}

/// `said`'s whole lines, and its last where no newline ends it and
/// it isn't blank, trimmed.
fn parts(said: &str) -> (&str, Option<&str>) {
    let (whole, unended) = said.rsplit_once('\n').unwrap_or(("", said));
    (whole, Some(unended.trim()).filter(|line| !line.is_empty()))
}

/// Each of `lines` that names something to dial, trimmed: none
/// blank, and none a comment.
fn to_dial<'a>(lines: impl Iterator<Item = &'a str>) -> Vec<String> {
    lines
        .map(str::trim)
        .filter(|line| !line.is_empty() && !line.starts_with('#'))
        .map(str::to_owned)
        .collect()
}
