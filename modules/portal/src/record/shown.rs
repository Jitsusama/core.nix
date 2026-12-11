//! A page as it's written to a terminal, a row for each line, and
//! written on as the page gains lines. The portal shows a session's
//! record by joining the program that writes it as it joins a cell
//! (`src/bin/portal-record.rs`), so the record lies on a screen the
//! window already moves over, searches and copies from with Vim's
//! keys, and nothing here moves a cursor.
//!
//! The rows are drawn as pi draws a talk (modules/pi/home.nix), so
//! the screen parts as a cell's does (`outline`): what Joel typed
//! and what was said in his place stand on the sunken ground, a box
//! each, and what the model wrote stands on the plain ground under
//! them. The tools it called are a line each between, set in and
//! muted, and one that failed in the alert's ink.
//!
//! A line's words are the log's, which another may have written:
//! each is held to what prints, so nothing in it is acted on by the
//! screen it's written to.

use std::io::{self, Write};

use crossterm::cursor::MoveTo;
use crossterm::queue;
use crossterm::style::{
    Attribute, Color, Print, ResetColor, SetAttribute, SetBackgroundColor, SetForegroundColor,
};
use crossterm::terminal::{Clear, ClearType};
use terminal_kit::layout::one_line;

use super::{Kind, Line, Page};
use crate::theme::Theme;

/// The colours a page is written in, each a role of the theme's.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Inks {
    /// The ground under what was typed to the session.
    pub sunken: Color,
    pub muted: Color,
    pub alert: Color,
}

impl Inks {
    pub fn of(theme: &Theme) -> Self {
        Self {
            sunken: theme.ink("sunken"),
            muted: theme.ink("muted"),
            alert: theme.ink("alert"),
        }
    }
}

/// The lines that stand together with no row between them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Set {
    His,
    Heard,
    Written,
    Called,
    Noted,
}

impl Set {
    fn of(kind: Kind) -> Self {
        match kind {
            Kind::Person => Self::His,
            Kind::Heard => Self::Heard,
            Kind::Model => Self::Written,
            Kind::Tool | Kind::Failed => Self::Called,
            Kind::Compacted | Kind::Missing => Self::Noted,
        }
    }
}

/// What of a page a terminal has been written.
#[derive(Debug, Default)]
pub struct Shown {
    lines: Vec<Line>,
    /// Whether the terminal is to be written the whole page again.
    anew: bool,
}

impl Shown {
    /// Has the next writing clear the terminal and write the whole
    /// page, as after the terminal changed its width: a row's ground
    /// was painted as wide as the terminal was then.
    pub fn anew(&mut self) {
        self.anew = true;
    }

    /// Writes `out` the lines of `page` it hasn't been written. Where
    /// the lines written are no longer how the page begins, as when
    /// he went back in the talk and carried on from there, the
    /// terminal is cleared with all that scrolled off it and the
    /// page written whole.
    ///
    /// # Errors
    ///
    /// The terminal couldn't be written to.
    pub fn write(&mut self, page: &Page, inks: &Inks, out: &mut impl Write) -> io::Result<()> {
        let lines = page.lines();
        if std::mem::take(&mut self.anew) || !lines.starts_with(&self.lines) {
            let (all, scrolled) = (Clear(ClearType::All), Clear(ClearType::Purge));
            queue!(out, MoveTo(0, 0), all, scrolled)?;
            self.lines.clear();
        }
        let mut above = self.lines.last().map(|line| Set::of(line.kind));
        for line in &lines[self.lines.len()..] {
            let set = Set::of(line.kind);
            if above.is_some_and(|above| above != set) {
                queue!(out, Print("\r\n"))?;
            }
            row(line, inks, out)?;
            above = Some(set);
        }
        self.lines.extend_from_slice(&lines[self.lines.len()..]);
        out.flush()
    }
}

/// Writes one line as a row, ended as a terminal that changes
/// nothing written to it needs a row ended.
fn row(line: &Line, inks: &Inks, out: &mut impl Write) -> io::Result<()> {
    let text = one_line(&line.text);
    match line.kind {
        Kind::Person | Kind::Heard => {
            queue!(out, SetBackgroundColor(inks.sunken))?;
            if line.kind == Kind::Heard {
                queue!(out, SetForegroundColor(inks.muted))?;
            } else if inks.sunken == Color::Reset {
                // With no ground to tell his words by, they are bold.
                queue!(out, SetAttribute(Attribute::Bold))?;
            }
            // The ground runs to the row's end. The space before the
            // clearing takes a row filled to its last square on to
            // the next, where the clearing would else take the last
            // letter written.
            let rest = Clear(ClearType::UntilNewLine);
            queue!(out, Print(' '), Print(&text), Print(' '), rest)?;
        }
        Kind::Model => queue!(out, Print(&text))?,
        Kind::Tool => queue!(
            out,
            SetForegroundColor(inks.muted),
            Print("  "),
            Print(&text)
        )?,
        Kind::Failed => queue!(
            out,
            SetForegroundColor(inks.alert),
            Print("  "),
            Print(&text)
        )?,
        Kind::Compacted | Kind::Missing => {
            queue!(out, SetForegroundColor(inks.muted), Print(&text))?;
        }
    }
    queue!(
        out,
        SetAttribute(Attribute::Reset),
        ResetColor,
        Print("\r\n")
    )
}

#[cfg(test)]
mod tests {
    use serde_json::{Value, json};

    use super::*;
    use crate::wrote::{replied, typed};

    const INKS: Inks = Inks {
        sunken: Color::AnsiValue(8),
        muted: Color::AnsiValue(7),
        alert: Color::AnsiValue(1),
    };

    /// What a terminal is written of `page` after what `shown` has
    /// been written already.
    fn written(shown: &mut Shown, page: &Page, inks: &Inks) -> String {
        let mut out = Vec::new();
        shown
            .write(page, inks, &mut out)
            .expect("a page is written");
        String::from_utf8(out).expect("a page is text")
    }

    fn page(entries: &[Value]) -> Page {
        let mut page = Page::default();
        for entry in entries {
            page.take(&entry.to_string());
        }
        page
    }

    /// What ends every row: the look put back, then the row.
    const END: &str = "\u{1b}[0m\u{1b}[0m\r\n";

    /// What clears the terminal and all that scrolled off it.
    const CLEARED: &str = "\u{1b}[1;1H\u{1b}[2J\u{1b}[3J";

    #[test]
    fn each_kind_of_line_is_a_row_drawn_as_pi_draws_its_kind() {
        let called = json!({"type": "message", "id": "e3", "message": {"role": "assistant",
        "content": [
            {"type": "text", "text": "I'll run it.\n\nThen read it."},
            {"type": "toolCall", "name": "bash", "arguments": {"command": "make gate"}},
            {"type": "toolCall", "name": "read", "arguments": {"path": "gate.log"}},
        ]}});
        let failed = json!({"type": "message", "id": "e4", "message": {"role": "toolResult",
            "toolName": "bash", "isError": true,
            "content": [{"type": "text", "text": "make: no rule"}]}});
        let entries = [
            typed("e1", "Run the gate"),
            typed("e2", "[Automated message, no human input: carry on]"),
            called,
            failed,
            json!({"type": "compaction", "id": "e5", "tokensBefore": 1200}),
            replied("e6", "It failed."),
        ];
        let rows = [
            format!("\u{1b}[48;5;8m Run the gate \u{1b}[K{END}"),
            "\r\n".to_owned(),
            "\u{1b}[48;5;8m\u{1b}[38;5;7m [Automated message, no human input: carry on] "
                .to_owned(),
            format!("\u{1b}[K{END}"),
            "\r\n".to_owned(),
            format!("I'll run it.{END}{END}Then read it.{END}"),
            "\r\n".to_owned(),
            format!("\u{1b}[38;5;7m  bash make gate{END}"),
            format!("\u{1b}[38;5;7m  read gate.log{END}"),
            format!("\u{1b}[38;5;1m  bash make: no rule{END}"),
            "\r\n".to_owned(),
            format!("\u{1b}[38;5;7mCompacted from 1,200 tokens{END}"),
            "\r\n".to_owned(),
            format!("It failed.{END}"),
        ];
        let read = written(&mut Shown::default(), &page(&entries), &INKS);
        assert_eq!(read, rows.concat(), "a row for each line, its set apart");
        // A terminal with no theme has no ground to tell his words by.
        let plain = Inks {
            sunken: Color::Reset,
            ..INKS
        };
        let read = written(&mut Shown::default(), &page(&entries[..1]), &plain);
        let bold = format!("\u{1b}[49m\u{1b}[1m Run the gate \u{1b}[K{END}");
        assert_eq!(read, bold, "his words with no ground under them");
    }

    #[test]
    fn a_page_is_written_on_from_what_was_written_and_whole_once_the_talk_went_back() {
        let follows = |id: &str, parent: &str, role: &str, text: &str| {
            json!({"type": "message", "id": id, "parentId": parent,
                "message": {"role": role, "content": [{"type": "text", "text": text}]}})
        };
        let mut talk = page(&[typed("e1", "Run the gate")]);
        let mut shown = Shown::default();
        let first = written(&mut shown, &talk, &INKS);
        assert!(
            first.starts_with("\u{1b}[48;5;8m Run"),
            "the first: {first:?}"
        );
        assert_eq!(written(&mut shown, &talk, &INKS), "", "nothing new");
        talk.take(&follows("e2", "e1", "assistant", "It passed.").to_string());
        let more = format!("\r\nIt passed.{END}");
        assert_eq!(written(&mut shown, &talk, &INKS), more, "what it gained");
        // He went back to his first words and the model answered
        // them anew: the answer written before is no line now.
        talk.take(&follows("e3", "e1", "assistant", "It failed.").to_string());
        let whole = format!("{CLEARED}{first}\r\nIt failed.{END}");
        assert_eq!(written(&mut shown, &talk, &INKS), whole, "the page whole");
        assert_eq!(written(&mut shown, &talk, &INKS), "", "nothing new again");
        shown.anew();
        assert_eq!(written(&mut shown, &talk, &INKS), whole, "asked for anew");
    }

    #[test]
    fn nothing_a_log_holds_is_acted_on_by_the_terminal_it_is_written_to() {
        let sly = "clear\u{1b}[2J\u{1b}]0;mine\u{7} \u{9b}31m and\u{8}\u{d} on";
        let entries = [typed("e1", sly), replied("e2", sly)];
        let read = written(&mut Shown::default(), &page(&entries), &INKS);
        let ours = read
            .replace("\u{1b}[48;5;8m", "")
            .replace("\u{1b}[K", "")
            .replace(END, "\n")
            .replace("\r\n", "\n");
        let unprinted = |letter: char| letter.is_control() && letter != '\n';
        assert!(!ours.chars().any(unprinted), "what was written: {ours:?}");
        assert!(
            ours.contains("clear") && ours.contains(" on"),
            "his words: {ours:?}"
        );
    }
}
