//! What the portal told him, read back as a page: the notes the
//! row under the bar has said, the oldest first, each with when it
//! was said and the cell it was said over (Joel, 2026-12-11: "we
//! will want to add messages support or some such to portal to keep
//! memory of feedback messages"). A note stands only until the row
//! says its next thing, and what it said of a thing that went wrong
//! was gone with it.
//!
//! The window keeps the notes and runs the program that writes a
//! record on them (`src/bin/portal-record.rs`, `--notes`). So
//! `:messages` is a page on a screen the window's keys already
//! move over, search and copy from, as a record is, and nothing
//! here moves a cursor.
//!
//! The notes are handed to that program in a file only his
//! account reads, three words to a note and each word ended by a
//! NUL, and the program removes it once read. They were its words
//! once, and a program's words are read by every account on the
//! machine for as long as it runs: a note may name a cell or pass
//! on a node's refusal.
//!
//! A row is the time, the cell and what was said, the first two
//! muted so the eye runs down the third. What was said goes on
//! under itself where it is wider than the row, and each day is
//! named once, above its first note. A note's words may be a
//! cell's name or a node's refusal, which another wrote: each is
//! held to what prints.

use std::fs::{self, OpenOptions};
use std::io::{self, Read, Write};
use std::os::unix::fs::OpenOptionsExt;
use std::path::Path;

use crossterm::cursor::MoveTo;
use crossterm::queue;
use crossterm::style::Print;
use crossterm::terminal::{Clear, ClearType};
use terminal_kit::layout::one_line;
use terminal_kit::local::Local;
use unicode_width::UnicodeWidthStr;

use super::Kind;
use super::broken::{Piece, broken};
use super::marked::Marked;
use super::shown::{EDGE, Inks, row};

/// What the page reads where nothing was told yet, so a page asked
/// for never opens empty with nothing to say why.
const NONE: &str = "The portal has told you nothing yet.";

/// What parts a row's time from its cell, and its cell from what
/// was said.
const GAP: &str = "  ";

/// How far what was said is set in under its time and cell where
/// the two take more than half the row, and it starts a row of its
/// own.
const UNDER: usize = 2;

const DAYS: [&str; 7] = ["Sun", "Mon", "Tue", "Wed", "Thu", "Fri", "Sat"];

const MONTHS: [&str; 12] = [
    "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
];

/// One thing the row under the bar said.
#[derive(Debug, PartialEq, Eq)]
struct Note {
    /// When, in seconds since 1970 began.
    at: i64,
    /// The cell it was said over, by the name the bar gave it.
    over: String,
    said: String,
}

/// The notes of a window, the oldest first.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Notes {
    notes: Vec<Note>,
}

impl Notes {
    /// The notes `words` are, three to a note: when it was said, in
    /// seconds since 1970 began, the cell it was said over and what
    /// was said. None where they aren't threes, or a when is no
    /// count of seconds.
    pub fn of(words: &[String]) -> Option<Self> {
        if !words.len().is_multiple_of(3) {
            return None;
        }
        let note = |note: &[String]| {
            Some(Note {
                at: note[0].parse().ok()?,
                over: one_line(&note[1]).into_owned(),
                said: one_line(note[2].trim()).into_owned(),
            })
        };
        let notes = words.chunks(3).map(note).collect::<Option<_>>()?;
        Some(Self { notes })
    }

    /// Hands `words` over in a new file at `file` that his account
    /// alone reads, each ended by a NUL, which no word holds. The
    /// file is made only where nothing is, so a link laid at its
    /// name is written through by nothing.
    ///
    /// # Errors
    ///
    /// The file can't be made, as where something is at its name,
    /// or can't be written.
    pub fn hand(words: impl Iterator<Item = String>, file: &Path) -> io::Result<()> {
        let mut made = OpenOptions::new();
        let mut made = made.write(true).create_new(true).mode(0o600).open(file)?;
        for word in words {
            made.write_all(word.replace('\0', " ").as_bytes())?;
            made.write_all(b"\0")?;
        }
        Ok(())
    }

    /// The notes handed over in `file`, which is removed once it is
    /// read, since nothing reads it twice: none where its words
    /// aren't notes (`of`). A link or a pipe at its name is neither
    /// followed nor waited on.
    ///
    /// # Errors
    ///
    /// The file can't be opened or read, or is no plain file.
    pub fn handed(file: &Path) -> io::Result<Option<Self>> {
        let mut words = String::new();
        crate::wrote::opened(file)?.read_to_string(&mut words)?;
        // One that can't be removed is in a folder of his own, and
        // the window takes it away as it hands over the next.
        let _ = fs::remove_file(file);
        let words: Vec<String> = words.split_terminator('\0').map(str::to_owned).collect();
        Ok(Self::of(&words))
    }

    /// Writes `out` the notes as a page for a terminal `wide`
    /// squares across, each time as `clock` reads it where the
    /// machine is. With no width said, as into a pipe, a note is
    /// one row however long. `anew` clears the terminal first, with
    /// all that scrolled off it: the page written before was broken
    /// for another width.
    ///
    /// # Errors
    ///
    /// The terminal couldn't be written to.
    pub fn write(
        &self,
        wide: Option<usize>,
        anew: bool,
        clock: &dyn Fn(i64) -> Option<Local>,
        inks: &Inks,
        out: &mut impl Write,
    ) -> io::Result<()> {
        let room = wide.map(|wide| wide.saturating_sub(2 * EDGE).max(1));
        let mut drawn = Vec::new();
        if anew {
            let (all, scrolled) = (Clear(ClearType::All), Clear(ClearType::Purge));
            queue!(drawn, MoveTo(0, 0), all, scrolled)?;
        }
        if self.notes.is_empty() {
            whole(Kind::Missing, &Marked::plain(NONE), inks, &mut drawn)?;
        }
        let named = self.notes.iter().map(|note| note.over.width()).max();
        let named = named.unwrap_or(0);
        let mut day = None;
        for note in &self.notes {
            let when = clock(note.at);
            let date = when.map(|when| (when.year, when.month, when.day));
            if let Some(when) = when.filter(|_| date != day) {
                if day.is_some() {
                    queue!(drawn, Print("\r\n"))?;
                }
                whole(
                    Kind::Missing,
                    &Marked::plain(&dated(&when)),
                    inks,
                    &mut drawn,
                )?;
                day = date;
            }
            let pad = " ".repeat(named - note.over.width());
            let lead = format!("{}{GAP}{}{pad}{GAP}", timed(when.as_ref()), note.over);
            let line = Marked::noted(&lead, &note.said);
            for piece in pieces(&lead, &note.said, room) {
                row(Kind::Model, &line, piece, inks, &mut drawn)?;
            }
        }
        out.write_all(&drawn)?;
        out.flush()
    }
}

/// Writes a line as the one row it is.
fn whole(kind: Kind, line: &Marked, inks: &Inks, out: &mut impl Write) -> io::Result<()> {
    let piece = Piece {
        inset: 0,
        from: 0,
        to: line.text.len(),
    };
    row(kind, line, piece, inks, out)
}

/// The rows a note takes in `room` squares, as pieces of its line,
/// which is its `lead` and then what was `said`. What was said goes
/// on under itself. Where the lead takes more than half the row it
/// is a row by itself, and what was said is set in a little under
/// it: a narrow window keeps the words and gives up the column.
fn pieces(lead: &str, said: &str, room: Option<usize>) -> Vec<Piece> {
    let room = room.unwrap_or(0);
    let wide = lead.width();
    let narrow = room > 0 && wide > room / 2;
    let under = if narrow { UNDER } else { wide };
    let rows = broken(said, room.saturating_sub(under));
    let within = |piece: &Piece| Piece {
        inset: under + piece.inset,
        from: lead.len() + piece.from,
        to: lead.len() + piece.to,
    };
    let first = Piece {
        inset: 0,
        from: 0,
        to: if narrow {
            lead.trim_end().len()
        } else {
            lead.len()
        },
    };
    let mut pieces = vec![first];
    for (at, piece) in rows.iter().enumerate() {
        if at == 0 && !narrow {
            pieces[0].to = lead.len() + piece.to;
        } else {
            pieces.push(within(piece));
        }
    }
    pieces
}

/// A day as the page names it: its weekday, its number and its
/// month.
fn dated(when: &Local) -> String {
    let named = |names: &[&'static str], at: u32| {
        let name = usize::try_from(at).ok().and_then(|at| names.get(at));
        name.copied().unwrap_or("?")
    };
    let day = named(&DAYS, when.weekday);
    let month = named(&MONTHS, when.month.saturating_sub(1));
    format!("{day} {} {month}", when.day)
}

/// A time of day as a row opens with it, and as wide where the
/// machine's clock couldn't place it.
fn timed(when: Option<&Local>) -> String {
    when.map_or_else(
        || "--:--:--".to_owned(),
        |when| format!("{:02}:{:02}:{:02}", when.hour, when.minute, when.second),
    )
}

#[cfg(test)]
mod tests {
    use crossterm::style::Color;

    use super::*;

    const INKS: Inks = Inks {
        sunken: Color::AnsiValue(8),
        heard: Color::AnsiValue(236),
        muted: Color::AnsiValue(7),
        alert: Color::AnsiValue(1),
        strong: Color::AnsiValue(15),
        rule: Color::AnsiValue(2),
        code: Color::AnsiValue(10),
        called: Color::AnsiValue(22),
        refused: Color::AnsiValue(52),
    };

    /// What ends every row: the look put back, then the row.
    const END: &str = "\u{1b}[0m\u{1b}[0m\r\n";

    /// A clock an hour and a day to the second: the eleventh of
    /// December 2026 was a Friday, and each day after it the next.
    fn clock(seconds: i64) -> Option<Local> {
        let whole = |count: i64| u32::try_from(count).ok();
        let days = seconds / 86_400;
        Some(Local {
            year: 2026,
            month: 12,
            day: whole(11 + days)?,
            weekday: whole((5 + days) % 7)?,
            hour: whole(seconds % 86_400 / 3_600)?,
            minute: whole(seconds % 3_600 / 60)?,
            second: whole(seconds % 60)?,
        })
    }

    fn notes(told: &[(i64, &str, &str)]) -> Notes {
        let words = told
            .iter()
            .flat_map(|(at, over, said)| [at.to_string(), (*over).to_owned(), (*said).to_owned()]);
        Notes::of(&words.collect::<Vec<_>>()).expect("they are notes")
    }

    fn written(notes: &Notes, wide: Option<usize>, anew: bool) -> String {
        let mut out = Vec::new();
        notes
            .write(wide, anew, &clock, &INKS, &mut out)
            .expect("a page is written");
        String::from_utf8(out).expect("a page is text")
    }

    /// A page as it reads, the looks out of it and its rows' ends
    /// as a line's.
    fn read(notes: &Notes, wide: Option<usize>) -> String {
        let mut read = String::new();
        let written = written(notes, wide, false);
        let mut letters = written.chars();
        while let Some(letter) = letters.next() {
            match letter {
                '\u{1b}' => {
                    letters.find(char::is_ascii_alphabetic);
                }
                '\r' => {}
                letter => read.push(letter),
            }
        }
        read
    }

    #[test]
    fn a_note_is_a_row_of_its_time_its_cell_and_what_was_said_under_its_day() {
        let told = notes(&[
            (14 * 3_600 + 46 * 60 + 2, "the gate", "no command foo"),
            (15 * 3_600 + 5, "a longer cell", "nothing sent"),
        ]);
        let muted = |lead: &str| format!(" \u{1b}[38;5;7m{lead}\u{1b}[39m");
        let rows = [
            format!("\u{1b}[38;5;7m Fri 11 Dec{END}"),
            format!("{}no command foo{END}", muted("14:46:02  the gate       ")),
            format!("{}nothing sent{END}", muted("15:00:05  a longer cell  ")),
        ];
        assert_eq!(written(&told, Some(80), false), rows.concat());
    }

    #[test]
    fn each_day_is_named_once_above_its_first_note() {
        let told = notes(&[
            (60, "gate", "one"),
            (120, "gate", "two"),
            (86_400 + 60, "gate", "three"),
        ]);
        let page = [
            " Fri 11 Dec",
            " 00:01:00  gate  one",
            " 00:02:00  gate  two",
            "",
            " Sat 12 Dec",
            " 00:01:00  gate  three",
            "",
        ];
        assert_eq!(read(&told, Some(80)), page.join("\n"));
    }

    #[test]
    fn what_was_said_goes_on_under_itself_and_a_narrow_row_gives_up_the_column() {
        let said = "couldn't read the record of the gate: no log is here";
        let told = notes(&[(0, "gate", said)]);
        let page = [
            " Fri 11 Dec",
            " 00:00:00  gate  couldn't read the",
            "                 record of the gate:",
            "                 no log is here",
            "",
        ];
        assert_eq!(read(&told, Some(38)), page.join("\n"));
        let page = [
            " Fri 11 Dec",
            " 00:00:00  gate",
            "   couldn't read the record",
            "   of the gate: no log is",
            "   here",
            "",
        ];
        assert_eq!(read(&told, Some(30)), page.join("\n"));
        // Into a pipe nothing says a width, and a note is one row.
        let whole = format!(" Fri 11 Dec\n 00:00:00  gate  {said}\n");
        assert_eq!(read(&told, None), whole);
    }

    #[test]
    fn a_page_of_no_notes_says_so_and_one_written_anew_clears_its_terminal_first() {
        let none = Notes::of(&[]).expect("no notes are notes");
        assert_eq!(read(&none, Some(80)), format!(" {NONE}\n"));
        let cleared = "\u{1b}[1;1H\u{1b}[2J\u{1b}[3J";
        let anew = written(&none, Some(80), true);
        assert!(anew.starts_with(cleared), "not cleared first: {anew:?}");
        let first = written(&none, Some(80), false);
        assert!(!first.contains(cleared), "cleared unasked: {first:?}");
    }

    #[test]
    fn words_that_aren_t_threes_or_a_when_that_is_no_count_are_no_notes() {
        let words = |words: &[&str]| words.iter().map(|word| (*word).to_owned()).collect();
        let two: Vec<String> = words(&["12", "gate"]);
        assert_eq!(Notes::of(&two), None);
        let timeless: Vec<String> = words(&["noon", "gate", "said"]);
        assert_eq!(Notes::of(&timeless), None);
    }

    #[test]
    fn notes_handed_over_are_read_back_once_and_never_through_a_link() {
        let state = crate::last::State::of("notes-file");
        fs::create_dir_all(&state.0).expect("a folder is made");
        let file = state.0.join("notes");
        // A NUL would end a word early, and is handed over as a space.
        let words = ["60", "the gate", "no\0command"].map(str::to_owned);
        Notes::hand(words.into_iter(), &file).expect("they're handed over");
        let read = Notes::handed(&file).expect("the file is read");
        assert_eq!(read, Some(notes(&[(60, "the gate", "no command")])));
        assert!(!file.exists(), "read, the file was left");
        // A link laid at the name is neither written nor read through.
        let his = state.0.join("his");
        fs::write(&his, "his own").expect("a file is written");
        std::os::unix::fs::symlink(&his, &file).expect("a link is laid");
        let over = Notes::hand(["1".to_owned()].into_iter(), &file);
        assert!(over.is_err(), "written through a link: {over:?}");
        let through = Notes::handed(&file);
        assert!(through.is_err(), "read through a link: {through:?}");
        let kept = fs::read_to_string(&his).expect("his file is read");
        assert_eq!(kept, "his own");
    }

    #[test]
    fn a_note_s_words_are_held_to_what_prints() {
        let told = notes(&[(0, "ga\u{1b}[2Jte", "one\ntwo\u{7}")]);
        let page = read(&told, None);
        assert!(!page.contains('\u{7}'), "a bell was written: {page:?}");
        assert_eq!(page.lines().count(), 2, "a note took two rows: {page:?}");
        let written = written(&told, None, false);
        let clear = "\u{1b}[2J";
        assert!(!written.contains(clear), "a clear was written: {written:?}");
    }
}
