//! The one line a join keeps at its terminal's top of a link lost
//! and tried for again ([`Lost`]), said in place on two rows, with
//! what gives the terminal its whole height back before it is said.

/// What gives a terminal its whole height back before a line is kept
/// at its top ([`Lost`]): origin mode turned off, so a row is counted
/// from the terminal's first; the left and right margins turned off
/// and the scroll margins put back to its first and last rows, so a
/// new line at the last moves all it shows up; and colour and style
/// put back, so what is cleared is cleared plain. A program that set
/// them and whose link dropped leaves them set, and [`RESET`] puts no
/// margin back: margins put back send the cursor to the first row,
/// where a line said in place must not go.
///
/// [`RESET`]: super::RESET
const WHOLE: &str = "\x1b[?6l\x1b[?69l\x1b[r\x1b[m";

/// A link to a machine lost and tried for again, as the one line a
/// join keeps of it says, on two rows.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Lost {
    /// The machine the link went to.
    pub on: String,
    /// The time of day the link was lost, by this machine's clock.
    pub at: String,
    /// How many tries have followed, the one about to be made among
    /// them.
    pub tries: u32,
    /// How many rows high the terminal was at the try before, 0
    /// before any and where it said no height.
    pub(super) was: u16,
}

impl Lost {
    /// The line's two rows: when the link was lost, then which try
    /// this is and what closes the window. As one row they are 84
    /// columns with a machine's name of five letters and wrapped in
    /// most windows, and a worker's name is 34: two rows on purpose
    /// read whole where a wrap breaks a word wherever the window
    /// ends.
    #[must_use]
    pub fn rows(&self) -> [String; 2] {
        let Self { on, at, tries, .. } = self;
        [
            format!("Lost the link to {on} at {at}."),
            format!("Trying again (try {tries}). Ctrl+C closes this window."),
        ]
    }

    /// What keeps the line alone at the top of a terminal `rows` high,
    /// or none where the terminal says no height. The terminal is
    /// given its whole height back first ([`WHOLE`]). Then, where it
    /// is taller than it was at the try before, as it is at the first
    /// try, what it shows is moved up whole, by as many new lines from
    /// its last row as it has rows, so its scrollback keeps what an
    /// erase would lose: a terminal made taller, after it was made
    /// shorter too, may have filled its new rows from its scrollback,
    /// and one that said no height at the try before had its line
    /// said beneath what it showed. The last row is reached by
    /// a row number past any terminal's, which each takes as its last,
    /// so a height read too low still starts from the bottom. Then, at
    /// every try, the terminal is cleared from its first row down and
    /// the line said there, ended: what the try before said beneath
    /// it is gone, and what this one says follows it.
    ///
    /// A line kept in place on a row of its own could not be. A
    /// program that makes SSH's connection says what it will each time
    /// it starts, at no level of SSH's, and SSH's own word of a
    /// connection closed is of the level that ends a link for good;
    /// and a row that scrolled is not where it was.
    pub(super) fn kept(&mut self, rows: u16) -> Option<String> {
        let was = std::mem::replace(&mut self.was, rows);
        if rows == 0 {
            return None;
        }
        let up = if rows > was {
            format!("\x1b[9999;1H{}", "\n".repeat(usize::from(rows)))
        } else {
            String::new()
        };
        let [lost, trying] = self
            .rows()
            .map(|row| crate::declared::controls_escaped(&row));
        Some(format!("{WHOLE}{up}\x1b[H\x1b[J{lost}\r\n{trying}\r\n"))
    }
}
