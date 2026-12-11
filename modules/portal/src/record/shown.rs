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
//! them. The tools it called are a line each between, muted, and
//! one that failed in the alert's ink.
//!
//! Every row starts one square in from the terminal's edge and
//! ends one short of its other, whatever its kind, so the page has
//! one left edge as a buffer of pi's has. A line wider than that is
//! broken at its words into rows of its own (`broken`), where the
//! terminal's width is known: left to the terminal, a paragraph was
//! cut mid-word at its last square and went on from its first.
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

use super::broken::broken;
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
    /// How many squares wide the terminal is: none where nothing
    /// says, as into a pipe, and no line is broken then.
    wide: Option<usize>,
}

/// The squares a row is set in by at each of its ends.
const EDGE: usize = 1;

impl Shown {
    /// Has the page's lines broken at their words for a terminal
    /// `wide` squares across. What was written for another width is
    /// written whole again, since its rows were broken for that one.
    pub fn to(&mut self, wide: Option<usize>) {
        self.anew |= self.wide != wide && !self.lines.is_empty();
        self.wide = wide;
    }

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
            let text = one_line(&line.text);
            let rows = match self.wide {
                Some(wide) => broken(&text, wide.saturating_sub(2 * EDGE).max(1)),
                None => vec![text.into_owned()],
            };
            for text in rows {
                row(line.kind, &text, inks, out)?;
            }
            above = Some(set);
        }
        self.lines.extend_from_slice(&lines[self.lines.len()..]);
        out.flush()
    }
}

/// Writes one row of a line of `kind`, ended as a terminal that
/// changes nothing written to it needs a row ended.
fn row(kind: Kind, text: &str, inks: &Inks, out: &mut impl Write) -> io::Result<()> {
    let edge = " ".repeat(EDGE);
    match kind {
        Kind::Person | Kind::Heard => {
            queue!(out, SetBackgroundColor(inks.sunken))?;
            if kind == Kind::Heard {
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
            queue!(out, Print(&edge), Print(text), Print(&edge), rest)?;
        }
        // A blank row between two paragraphs holds nothing, so a
        // copy of it carries no space.
        Kind::Model if text.is_empty() => {}
        Kind::Model => queue!(out, Print(&edge), Print(text))?,
        Kind::Tool | Kind::Compacted | Kind::Missing => {
            queue!(
                out,
                SetForegroundColor(inks.muted),
                Print(&edge),
                Print(text)
            )?;
        }
        Kind::Failed => {
            queue!(
                out,
                SetForegroundColor(inks.alert),
                Print(&edge),
                Print(text)
            )?;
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
            format!(" I'll run it.{END}{END} Then read it.{END}"),
            "\r\n".to_owned(),
            format!("\u{1b}[38;5;7m bash make gate{END}"),
            format!("\u{1b}[38;5;7m read gate.log{END}"),
            format!("\u{1b}[38;5;1m bash make: no rule{END}"),
            "\r\n".to_owned(),
            format!("\u{1b}[38;5;7m Compacted from 1,200 tokens{END}"),
            "\r\n".to_owned(),
            format!(" It failed.{END}"),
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
    fn a_line_wider_than_the_terminal_is_rows_broken_at_its_words_inside_both_edges() {
        let entries = [
            typed("e1", "Run the whole gate now"),
            replied("e2", "- It passed at the first try.\n\nDone."),
        ];
        let talk = page(&entries);
        let mut shown = Shown::default();
        shown.to(Some(16));
        let rows = [
            // His words keep their ground on every row they take.
            format!("\u{1b}[48;5;8m Run the whole \u{1b}[K{END}"),
            format!("\u{1b}[48;5;8m gate now \u{1b}[K{END}"),
            "\r\n".to_owned(),
            format!(" - It passed at{END}"),
            format!("   the first{END}"),
            format!("   try.{END}"),
            format!("{END} Done.{END}"),
        ];
        let broken = written(&mut shown, &talk, &INKS);
        assert_eq!(broken, rows.concat(), "fourteen squares a row");
        // The same width asked again writes nothing, and another has
        // the page written whole, broken for it.
        shown.to(Some(16));
        assert_eq!(written(&mut shown, &talk, &INKS), "", "the same width");
        shown.to(Some(40));
        let wider = written(&mut shown, &talk, &INKS);
        let whole = format!("{CLEARED}\u{1b}[48;5;8m Run the whole gate now \u{1b}[K{END}");
        assert!(wider.starts_with(&whole), "written anew: {wider:?}");
        assert!(
            wider.contains(" - It passed at the first try."),
            "{wider:?}"
        );
        // With no width said, as into a pipe, a line stays whole.
        shown.to(None);
        let piped = written(&mut shown, &talk, &INKS);
        assert!(
            piped.contains(" - It passed at the first try."),
            "{piped:?}"
        );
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
        let more = format!("\r\n It passed.{END}");
        assert_eq!(written(&mut shown, &talk, &INKS), more, "what it gained");
        // He went back to his first words and the model answered
        // them anew: the answer written before is no line now.
        talk.take(&follows("e3", "e1", "assistant", "It failed.").to_string());
        let whole = format!("{CLEARED}{first}\r\n It failed.{END}");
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
