//! A page as it's written to a terminal, a row for each line, and
//! written on as the page gains lines. The portal shows a session's
//! record by joining the program that writes it as it joins a cell
//! (`src/bin/portal-record.rs`), so the record lies on a screen the
//! window already moves over, searches and copies from with Vim's
//! keys, and nothing here moves a cursor.
//!
//! The rows are drawn as pi draws a talk (modules/pi/home.nix), so
//! the screen parts as a cell's does (`outline`): what Joel typed
//! stands on the sunken ground, each thing he sent a box of its own
//! with a row of the ground above and below its words, as pi pads
//! one. What was said in his place is a row each, muted, on a
//! faint tint of that ink and not on his ground as pi draws it: a
//! session hears a hundred peers for each thing he says, and on
//! his ground their rows buried the words he looks for. The sunken
//! rows of a page are his alone. It is a ground all the same, so
//! those rows fold as boxes do and name no answer in the outline;
//! what the model wrote stands on the plain ground.
//!
//! A tool it called is one row on the ground pi tints a call's box
//! with, its name strong and bold as pi titles one, and one that
//! failed stands on the alert's tint in the alert's ink, as a job
//! that failed does under its number. A call and
//! a thing said in his place are cut to the one row: a command may
//! be a script and a peer's message a wall, each said by its start,
//! and a second row of either read as a second call.
//!
//! Every row starts one square in from the terminal's edge and
//! ends one short of its other, whatever its kind, so the page has
//! one left edge as a buffer of pi's has. A line wider than that is
//! broken at its words into rows of its own (`broken`), where the
//! terminal's width is known: left to the terminal, a paragraph was
//! cut mid-word at its last square and went on from its first.
//!
//! What he typed and what the model wrote are markdown, and are
//! drawn as pi draws it (`marked`): a run between two stars bold
//! with the stars gone, code in a string's ink, a heading strong.
//! A row is the runs of its line between the row's two ends, each
//! in its own face over the row's own ink and ground.
//!
//! A terminal keeps only so many rows once they've scrolled off it.
//! Told how many (`keeping`), a page longer than that is written
//! as its newest rows under a first row that says how many came
//! before, so the top of what's kept is never read as the talk's
//! first word.
//!
//! What a page says of itself under its last line (`Page::foot`)
//! is no row of the talk's: it is written under a row of nothing,
//! taken off before each row the page gains and written again
//! under them, so it stands where he reads as a long page comes.
//! It is taken off by clearing from its first row down and nothing
//! above: a screen cleared whole is read by the window as a cell
//! that began again, and would move what he reads under him.
//! While it stands, the page's newest rows, as many as it takes,
//! are kept unwritten, and are written in its place once it goes:
//! taken off with nothing to write there, it would leave rows of
//! nothing under a page that may never gain another.
//!
//! A page written whole over what stood is one update of the
//! screen's, from its clearing to its last row: the window looks at
//! a screen as it is drawn, and found a talk half drawn again, with
//! his rows not there yet and the talk before them where its end
//! will be. A screen that knows no such update draws it as it comes.
//! The window's own holds one no longer than 150 ms from where it
//! begins and no more than 2 MiB of it, and draws the rest as it
//! comes: a page longer than that, or slower to cross, is seen half
//! drawn from there on.
//!
//! Long because how each kind of line is drawn is tested here
//! beside it, a row's bytes being all a case can hold it to.
//!
//! A line's words are the log's, which another may have written:
//! each is held to what prints, so nothing in it is acted on by the
//! screen it's written to.

use std::io::{self, Write};

use alacritty_terminal::vte::ansi::{Color as Held, Rgb};
use crossterm::cursor::{MoveTo, MoveToPreviousLine};
use crossterm::queue;
use crossterm::style::{
    Attribute, Color, Colored, Print, ResetColor, SetAttribute, SetBackgroundColor,
    SetForegroundColor,
};
use crossterm::terminal::{BeginSynchronizedUpdate, Clear, ClearType, EndSynchronizedUpdate};
use terminal_kit::layout::{cut, one_line};

use super::broken::{Piece, broken, fitted};
use super::marked::{Face, Ink, Marked};
use super::{Kind, Line, Page};
use crate::theme::Theme;

/// The colours a page is written in, each a role of the theme's.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Inks {
    /// The ground under what was typed to the session.
    pub sunken: Color,
    /// The ground under what was said to it in his place: a tint of
    /// the muted ink over the window's own ground, and his ground
    /// where the theme gives no two colours to mix.
    pub heard: Color,
    pub muted: Color,
    pub alert: Color,
    /// A heading's ink.
    pub strong: Color,
    /// The ink of a rule across, a fence's line and a quote's bar.
    pub rule: Color,
    /// The ink of code inside a line: the role a string's colour is
    /// where the theme names no pigment for one
    /// (modules/theme/colour.nix), which is what pi draws it in.
    pub code: Color,
    /// The ground under a tool's call, and under one that failed:
    /// a tint of how it went over the window's own ground, as pi
    /// tints a call's box (modules/pi/home.nix `tint`).
    pub called: Color,
    pub refused: Color,
}

/// A ground `hundredths` of `ink` over `under`, each channel to the
/// nearest whole as the theme's own mix rounds it
/// (modules/theme/mix.nix): the terminal's own ground where the
/// theme gives no two colours to mix, as with the sixteen.
fn tinted(ink: Color, under: Color, hundredths: u16) -> Color {
    let (
        Color::Rgb { r, g, b },
        Color::Rgb {
            r: red,
            g: green,
            b: blue,
        },
    ) = (ink, under)
    else {
        return Color::Reset;
    };
    let mix = |over: u8, under: u8| {
        let mixed = u16::from(over) * hundredths + u16::from(under) * (100 - hundredths);
        u8::try_from((mixed + 50) / 100).unwrap_or(u8::MAX)
    };
    Color::Rgb {
        r: mix(r, red),
        g: mix(g, green),
        b: mix(b, blue),
    }
}

impl Inks {
    pub fn of(theme: &Theme) -> Self {
        let sunken = theme.ink("sunken");
        let muted = theme.ink("muted");
        let heard = match tinted(muted, theme.ink("background"), 6) {
            Color::Reset => sunken,
            tint => tint,
        };
        Self {
            sunken,
            heard,
            muted,
            alert: theme.ink("alert"),
            strong: theme.ink("strong"),
            rule: theme.ink("rule"),
            code: theme.ink("success"),
            called: tinted(theme.ink("success"), theme.ink("background"), 10),
            refused: tinted(theme.ink("alert"), theme.ink("background"), 12),
        }
    }

    /// The ground a line of `kind` is drawn on, where its kind has
    /// one: the one place that says which.
    fn ground(&self, kind: Kind) -> Option<Color> {
        match kind {
            Kind::Person => Some(self.sunken),
            Kind::Heard => Some(self.heard),
            Kind::Tool => Some(self.called),
            Kind::Failed => Some(self.refused),
            Kind::Model | Kind::When | Kind::Compacted | Kind::Missing => None,
        }
    }

    /// The ground under what he typed, as a terminal's screen holds
    /// it once a page is written there: what a window showing the
    /// page tells the things he typed by, to list them and to go
    /// from one to the next (src/outline/heads.rs). None where the
    /// theme gives his words no ground, or the ground of another
    /// kind of line, as with the sixteen: nothing tells them then.
    ///
    /// A screen holds a ground as its escape sequence named it, so
    /// the colour is read as crossterm writes it, which is by a
    /// number for each of the sixteen it has names for.
    pub fn his(&self) -> Option<Held> {
        let his = self.ground(Kind::Person)?;
        let others = [Kind::Heard, Kind::Tool, Kind::Failed];
        if others.iter().any(|kind| self.ground(*kind) == Some(his)) {
            return None;
        }
        let written = Colored::BackgroundColor(his).to_string();
        let figures: Vec<u8> = written.split(';').flat_map(str::parse).collect();
        match figures[..] {
            [48, 5, index] => Some(Held::Indexed(index)),
            [48, 2, r, g, b] => Some(Held::Spec(Rgb { r, g, b })),
            _ => None,
        }
    }

    /// Inks a case tells apart by their numbers in what was
    /// written, the one set for every case of a record's pages.
    #[cfg(test)]
    pub(super) const NUMBERED: Self = Self {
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
            Kind::When | Kind::Compacted | Kind::Missing => Self::Noted,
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
    /// The entry the last line written was of, and whether that
    /// line stood inside a fence of it: a fence is ended by its
    /// entry's end, so one left open never swallows the next turn.
    within: String,
    fenced: bool,
    /// How many rows the terminal keeps of what scrolled off it:
    /// none where nothing says, and every row is written.
    keeps: Option<usize>,
    /// How many rows the terminal has been written since it was
    /// last cleared.
    rows: usize,
    /// What the page said under its last line as it was written.
    foot: Foot,
}

/// What a page says of itself under its last line, as a terminal
/// was last written it.
#[derive(Debug, Default)]
struct Foot {
    /// Its words, where the page said any.
    said: Option<&'static str>,
    /// How many rows of the terminal it stands on, the row of
    /// nothing over it one: none until the page holds as many for
    /// it to stand in the place of.
    stands: u16,
    /// The page's newest rows, unwritten while it says anything:
    /// as many as it stands on, which take its place once it goes.
    kept: Vec<u8>,
}

/// The squares a row is set in by at each of its ends.
pub(super) const EDGE: usize = 1;

impl Shown {
    /// Has the page's lines broken at their words for a terminal
    /// `wide` squares across. What was written for another width is
    /// written whole again, since its rows were broken for that one.
    pub fn to(&mut self, wide: Option<usize>) {
        self.anew |= self.wide != wide && !self.lines.is_empty();
        self.wide = wide;
    }

    /// Whether the terminal holds no line of a page yet and isn't
    /// to be cleared for one: what is written it next is a page's
    /// first rows, under whatever stood there.
    pub fn begins(&self) -> bool {
        self.lines.is_empty() && !self.anew
    }

    /// Has a page longer than the `rows` its terminal keeps written
    /// as its newest rows, under a first row that says how many came
    /// before them. None, or no rows at all, and the page is written
    /// whole whatever its length.
    pub fn keeping(&mut self, rows: Option<usize>) {
        self.keeps = rows.filter(|rows| *rows > 0);
    }

    /// Writes `out` the lines of `page` it hasn't been written. Where
    /// the lines written are no longer how the page begins, as when
    /// he went back in the talk and carried on from there, the
    /// terminal is cleared with all that scrolled off it and the
    /// page written whole. So it is where the rows it gained would
    /// take the terminal past what it keeps: the first row's count
    /// would scroll off with the oldest, so the page is cut again
    /// to its newest under a new count.
    ///
    /// # Errors
    ///
    /// The terminal couldn't be written to.
    pub fn write(&mut self, page: &Page, inks: &Inks, out: &mut impl Write) -> io::Result<()> {
        let lines = page.lines();
        let mut clears = std::mem::take(&mut self.anew) || !lines.starts_with(&self.lines);
        if clears {
            self.forget();
        }
        let whole = self.lines.is_empty();
        let keeps = self.keeps;
        let over = move |rows: usize| keeps.is_some_and(|keeps| rows > keeps);
        let mut drawn = Vec::new();
        self.draw(lines, inks, &mut drawn)?;
        if !whole && over(self.rows + rows(&drawn)) {
            clears = true;
            self.forget();
            drawn.clear();
            self.draw(lines, inks, &mut drawn)?;
        }
        if over(rows(&drawn)) {
            drawn = self.newest(&drawn, inks)?;
        }
        if clears {
            let (all, scrolled) = (Clear(ClearType::All), Clear(ClearType::Purge));
            queue!(out, BeginSynchronizedUpdate, MoveTo(0, 0), all, scrolled)?;
        }
        self.rows += rows(&drawn);
        let foot = page.foot();
        if !drawn.is_empty() || foot != self.foot.said {
            drawn = self.footed(foot, drawn, inks)?;
        }
        out.write_all(&drawn)?;
        if clears {
            queue!(out, EndSynchronizedUpdate)?;
        }
        out.flush()
    }

    /// How many squares a row's words have between the page's two
    /// edges, where the terminal's width is known.
    fn room(&self) -> Option<usize> {
        self.wide.map(|wide| wide.saturating_sub(2 * EDGE).max(1))
    }

    /// What a terminal is written for the rows `drawn` of a page
    /// that says `foot` under its last line: what it said there is
    /// taken off, then come the rows kept from under it and those
    /// drawn, but for the newest the foot now stands in the place
    /// of, and the foot. The cursor is left under the last row
    /// written, as it is with nothing said there, so the window's
    /// own cursor rides it to the same place each time. Into a
    /// pipe, where nothing says a width, it says nothing.
    fn footed(
        &mut self,
        foot: Option<&'static str>,
        drawn: Vec<u8>,
        inks: &Inks,
    ) -> io::Result<Vec<u8>> {
        let was = std::mem::take(&mut self.foot);
        let mut written = Vec::new();
        if was.stands > 0 {
            let down = Clear(ClearType::FromCursorDown);
            queue!(written, MoveToPreviousLine(was.stands), down)?;
        }
        let mut newest = was.kept;
        newest.extend(drawn);
        let Some((said, room)) = foot.zip(self.room()) else {
            written.extend(newest);
            return Ok(written);
        };
        let mut under = Vec::new();
        queue!(under, Print("\r\n"))?;
        let marked = Marked::plain(said);
        for piece in broken(&marked.text, room) {
            row(Kind::Missing, &marked, piece, inks, &mut under)?;
        }
        let takes = rows(&under);
        let ends: Vec<usize> = ends(&newest).collect();
        // Fewer rows than it takes are kept with no foot written:
        // taken off them, it would leave rows of nothing.
        let stands = ends.len() >= takes;
        let over = ends.len().saturating_sub(takes).checked_sub(1);
        let kept = newest.split_off(over.map_or(0, |last| ends[last]));
        written.extend(newest);
        if stands {
            written.extend(under);
        }
        let stands = if stands { takes } else { 0 };
        let stands = u16::try_from(stands).unwrap_or(u16::MAX);
        let said = Some(said);
        self.foot = Foot { said, stands, kept };
        Ok(written)
    }

    /// Writes `out` what stands in the page's place while none of
    /// it is written: each of `said` whole, broken at its words,
    /// over what stood there before. Under a page partly written,
    /// as where its read failed, what the page said under itself
    /// is taken off first and the rows kept from under it written:
    /// all that was read stands, and nothing over the failure says
    /// it is still being read. A row of nothing parts what is said
    /// from the page's rows, of which it would otherwise read as
    /// one more. Into a pipe, where nothing says a width, it writes
    /// nothing.
    ///
    /// # Errors
    ///
    /// The terminal couldn't be written to.
    pub fn waits(&mut self, said: &[&str], inks: &Inks, out: &mut impl Write) -> io::Result<()> {
        let Some(room) = self.room() else {
            return Ok(());
        };
        let mut drawn = Vec::new();
        if std::mem::replace(&mut self.anew, true) {
            let (all, scrolled) = (Clear(ClearType::All), Clear(ClearType::Purge));
            queue!(drawn, MoveTo(0, 0), all, scrolled)?;
        } else {
            drawn = self.footed(None, drawn, inks)?;
            if self.rows > 0 {
                queue!(drawn, Print("\r\n"))?;
            }
        }
        for said in said {
            let said = Marked::plain(said);
            for piece in broken(&said.text, room) {
                row(Kind::Missing, &said, piece, inks, &mut drawn)?;
            }
        }
        out.write_all(&drawn)?;
        out.flush()
    }

    /// Draws what the page says of itself, `said`, as a line that
    /// is none of the talk's, cut to a row where a width is known.
    fn noted(&self, said: &str, inks: &Inks, out: &mut Vec<u8>) -> io::Result<()> {
        let room = self.room();
        let said = Marked::plain(&room.map_or(said.to_owned(), |room| cut(said, room)));
        for piece in broken(&said.text, room.unwrap_or(0)) {
            row(Kind::Missing, &said, piece, inks, out)?;
        }
        Ok(())
    }

    /// Forgets what the terminal was written, which is cleared.
    fn forget(&mut self) {
        self.lines.clear();
        self.fenced = false;
        self.rows = 0;
        self.foot = Foot::default();
    }

    /// The newest rows of a page `drawn` from its top, as many as
    /// its terminal keeps less a tenth, under a first row that says
    /// how many came before and an empty one that parts it from
    /// them: the rows begin wherever the count falls, mid-sentence
    /// as often as not, and the count isn't the talk's. The tenth
    /// is room for what the page gains, so it isn't cut again at
    /// every row it's written.
    fn newest(&self, drawn: &[u8], inks: &Inks) -> io::Result<Vec<u8>> {
        let keeps = self.keeps.unwrap_or(usize::MAX);
        let held = (keeps - keeps / 10).saturating_sub(2).max(1);
        let before = rows(drawn).saturating_sub(held);
        let from = ends(drawn).nth(before.saturating_sub(1)).unwrap_or(0);
        let count = grouped(before);
        let said = format!("{count} rows came before these, and aren't kept here");
        let mut newest = Vec::with_capacity(drawn.len() - from);
        self.noted(&said, inks, &mut newest)?;
        if !drawn[from..].starts_with(b"\r\n") {
            newest.extend_from_slice(b"\r\n");
        }
        newest.extend_from_slice(&drawn[from..]);
        Ok(newest)
    }

    /// Draws the lines of the page that weren't drawn yet, each row
    /// ended as `row` ends one, and takes them as written.
    fn draw(&mut self, lines: &[Line], inks: &Inks, out: &mut Vec<u8>) -> io::Result<()> {
        let room = self.room();
        let mut above = self.lines.last();
        let gained = &lines[self.lines.len()..];
        for (at, line) in gained.iter().enumerate() {
            // Each thing he sent is a box of its own: a row of its
            // ground above its words and one below, as pi pads it.
            // A page gains an entry's lines together, so the last of
            // them here is the entry's last.
            let boxed = |other: &Line| other.kind == Kind::Person && other.at == line.at;
            let his = line.kind == Kind::Person;
            let opens = his && !above.is_some_and(boxed);
            let closes = his && !gained.get(at + 1).is_some_and(boxed);
            // When he typed a thing stands on the box it is said of,
            // and apart from a note over it, which is muted as it is.
            let dated = above.is_some_and(|above| above.kind == Kind::When);
            let when = line.kind == Kind::When;
            let apart = |above: &Line| Set::of(above.kind) != Set::of(line.kind) || opens || when;
            let apart = !dated && above.is_some_and(apart);
            if apart {
                queue!(out, Print("\r\n"))?;
            }
            let padding = (Marked::default(), Piece::default());
            if opens {
                row(Kind::Person, &padding.0, padding.1, inks, out)?;
            }
            let text = one_line(&line.text);
            let text = match room {
                Some(room) if !matches!(line.kind, Kind::Person | Kind::Model) => {
                    fitted(&text, room).into()
                }
                _ => text,
            };
            // What he typed and what the model wrote are markdown,
            // shown as pi shows it; every other line is as written.
            let marked = if matches!(line.kind, Kind::Person | Kind::Model) {
                if self.within != line.at {
                    self.within.clone_from(&line.at);
                    self.fenced = false;
                }
                Marked::of(&text, &mut self.fenced, room.unwrap_or(usize::MAX))
            } else if matches!(line.kind, Kind::Tool | Kind::Failed) {
                Marked::called(&text)
            } else {
                Marked::plain(&text)
            };
            // With no width said, a line is one row however long.
            for piece in broken(&marked.text, room.unwrap_or(0)) {
                row(line.kind, &marked, piece, inks, out)?;
            }
            if closes {
                row(Kind::Person, &padding.0, padding.1, inks, out)?;
            }
            above = Some(line);
        }
        self.lines.extend_from_slice(&lines[self.lines.len()..]);
        Ok(())
    }
}

/// Where each row of what was `drawn` ends: the place after it.
fn ends(drawn: &[u8]) -> impl Iterator<Item = usize> + '_ {
    let ended = |at: &usize| drawn[*at..].starts_with(b"\r\n");
    (0..drawn.len()).filter(ended).map(|at| at + 2)
}

/// How many rows were `drawn`: every row is ended, one that holds
/// nothing too.
fn rows(drawn: &[u8]) -> usize {
    ends(drawn).count()
}

/// A count as it's read, its thousands apart.
fn grouped(count: usize) -> String {
    let digits = count.to_string();
    let mut grouped = String::with_capacity(digits.len() + digits.len() / 3);
    for (at, digit) in digits.chars().enumerate() {
        if at > 0 && (digits.len() - at).is_multiple_of(3) {
            grouped.push(',');
        }
        grouped.push(digit);
    }
    grouped
}

/// Writes one row of a line of `kind`, the `piece` of it the row
/// holds, ended as a terminal that changes nothing written to it
/// needs a row ended.
pub(super) fn row(
    kind: Kind,
    line: &Marked,
    piece: Piece,
    inks: &Inks,
    out: &mut impl Write,
) -> io::Result<()> {
    let ground = inks.ground(kind);
    let grounded = ground.is_some();
    let ink = match kind {
        Kind::Person | Kind::Model => Color::Reset,
        Kind::Heard | Kind::Tool | Kind::When | Kind::Compacted | Kind::Missing => inks.muted,
        Kind::Failed => inks.alert,
    };
    // With no ground to tell his words by, they are bold.
    let bold = kind == Kind::Person && inks.sunken == Color::Reset;
    if let Some(ground) = ground {
        queue!(out, SetBackgroundColor(ground))?;
    }
    if ink != Color::Reset {
        queue!(out, SetForegroundColor(ink))?;
    }
    if bold {
        queue!(out, SetAttribute(Attribute::Bold))?;
    }
    // A blank row between two paragraphs holds nothing, so a copy
    // of it carries no space; one of his has its ground all the same.
    if grounded || piece.from < piece.to {
        queue!(out, Print(" ".repeat(EDGE + piece.inset)))?;
        for (face, letters) in line.runs(piece.from, piece.to) {
            run(face, letters, (ink, bold), inks, out)?;
        }
    }
    if grounded {
        // The ground runs to the row's end. The space before the
        // clearing takes a row filled to its last square on to the
        // next, where the clearing would else take the last letter
        // written.
        let rest = Clear(ClearType::UntilNewLine);
        queue!(out, Print(" ".repeat(EDGE)), rest)?;
    }
    queue!(
        out,
        SetAttribute(Attribute::Reset),
        ResetColor,
        Print("\r\n")
    )
}

/// Writes one run of a row in its face, and puts back the row's own
/// ink and weight after it, `own`, and nothing else: his words'
/// ground stays under every run of them.
fn run(
    face: Face,
    letters: &str,
    own: (Color, bool),
    inks: &Inks,
    out: &mut impl Write,
) -> io::Result<()> {
    let (own, heavy) = own;
    let ink = match face.ink {
        Ink::Plain => own,
        Ink::Strong => inks.strong,
        Ink::Muted => inks.muted,
        Ink::Rule => inks.rule,
        Ink::Code => inks.code,
    };
    let worn = [
        (
            face.bold && !heavy,
            Attribute::Bold,
            Attribute::NormalIntensity,
        ),
        (face.slanted, Attribute::Italic, Attribute::NoItalic),
        (face.under, Attribute::Underlined, Attribute::NoUnderline),
    ];
    for (_, on, _) in worn.iter().filter(|(wears, ..)| *wears) {
        queue!(out, SetAttribute(*on))?;
    }
    if ink != own {
        queue!(out, SetForegroundColor(ink))?;
    }
    queue!(out, Print(letters))?;
    if ink != own {
        queue!(out, SetForegroundColor(own))?;
    }
    for (_, _, off) in worn.iter().filter(|(wears, ..)| *wears) {
        queue!(out, SetAttribute(*off))?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use serde_json::{Value, json};

    use super::*;
    use crate::wrote::{replied, typed};

    const INKS: Inks = Inks::NUMBERED;

    /// What a terminal is written of `page` after what `shown` has
    /// been written already.
    fn written(shown: &mut Shown, page: &Page, inks: &Inks) -> String {
        let mut out = Vec::new();
        shown
            .write(page, inks, &mut out)
            .expect("a page is written");
        String::from_utf8(out).expect("a page is text")
    }

    /// What a terminal is written of `said` in a page's place.
    fn waited(shown: &mut Shown, said: &[&str]) -> String {
        let mut out = Vec::new();
        let written = shown.waits(said, &INKS, &mut out);
        written.expect("the rows are written");
        String::from_utf8(out).expect("a row is text")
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

    /// The row of his ground above his words and below them.
    const PAD: &str = "\u{1b}[48;5;8m  \u{1b}[K\u{1b}[0m\u{1b}[0m\r\n";

    /// What clears the terminal and all that scrolled off it, for
    /// the few rows a page waits under.
    const WIPED: &str = "\u{1b}[1;1H\u{1b}[2J\u{1b}[3J";

    /// What begins the one update a page written whole over what
    /// stood is, and clears the terminal as `WIPED` does.
    const CLEARED: &str = "\u{1b}[?2026h\u{1b}[1;1H\u{1b}[2J\u{1b}[3J";

    /// What ends the one update a page written whole over what
    /// stood is, after its last row.
    const AT_ONCE: &str = "\u{1b}[?2026l";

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
        // A call's name is strong and bold, then its row's own ink.
        let named = |name: &str, ink: u8| {
            format!("\u{1b}[1m\u{1b}[38;5;15m{name}\u{1b}[38;5;{ink}m\u{1b}[22m")
        };
        let (bash, read) = (named("bash", 7), named("read", 7));
        let rows = [
            format!("{PAD}\u{1b}[48;5;8m Run the gate \u{1b}[K{END}{PAD}"),
            "\r\n".to_owned(),
            "\u{1b}[48;5;236m\u{1b}[38;5;7m [Automated message, no human input: carry on] "
                .to_owned(),
            format!("\u{1b}[K{END}"),
            "\r\n".to_owned(),
            format!(" I'll run it.{END}{END} Then read it.{END}"),
            "\r\n".to_owned(),
            format!("\u{1b}[48;5;22m\u{1b}[38;5;7m {bash} make gate \u{1b}[K{END}"),
            format!("\u{1b}[48;5;22m\u{1b}[38;5;7m {read} gate.log \u{1b}[K{END}"),
            format!(
                "\u{1b}[48;5;52m\u{1b}[38;5;1m {} make: no rule \u{1b}[K{END}",
                named("bash", 1)
            ),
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
        let pad = format!("\u{1b}[49m\u{1b}[1m  \u{1b}[K{END}");
        let bold = format!("{pad}\u{1b}[49m\u{1b}[1m Run the gate \u{1b}[K{END}{pad}");
        assert_eq!(read, bold, "his words with no ground under them");
    }

    #[test]
    fn each_thing_he_sent_is_a_box_of_its_own_and_a_call_or_a_heard_line_is_one_row() {
        let long = "make the whole gate and then read every line of what it wrote";
        let called = json!({"type": "message", "id": "e4", "message": {"role": "assistant",
        "content": [{"type": "toolCall", "name": "bash", "arguments": {"command": long}}]}});
        let heard = format!("[Automated message, no human input: {long}]");
        let entries = [
            typed("e1", "Run the gate\n\nThen read it"),
            typed("e2", "And say how it went"),
            typed("e3", &heard),
            called,
        ];
        let mut shown = Shown::default();
        shown.to(Some(30));
        let read = written(&mut shown, &page(&entries), &INKS);
        let his = |words: &str| format!("\u{1b}[48;5;8m {words} \u{1b}[K{END}");
        let rows = [
            // A blank line of his own stands inside his box.
            format!(
                "{PAD}{}{PAD}{}{PAD}",
                his("Run the gate"),
                his("Then read it")
            ),
            "\r\n".to_owned(),
            format!("{PAD}{}{PAD}", his("And say how it went")),
            "\r\n".to_owned(),
            // What was said in his place has a ground, and not his.
            format!("\u{1b}[48;5;236m\u{1b}[38;5;7m [Automated message, no… \u{1b}[K{END}"),
            "\r\n".to_owned(),
            "\u{1b}[48;5;22m\u{1b}[38;5;7m \u{1b}[1m\u{1b}[38;5;15mbash".to_owned(),
            format!("\u{1b}[38;5;7m\u{1b}[22m make the whole gate… \u{1b}[K{END}"),
        ];
        assert_eq!(read, rows.concat(), "twenty-eight squares a row");
        // A path too long for a call's row keeps its end, which
        // names the file: cut ahead of it, the row said `read`.
        let path = "/home/kestrel/work/trees/record/modules/portal/src/far.rs";
        let read = json!({"type": "message", "id": "e5", "message": {"role": "assistant",
        "content": [{"type": "toolCall", "name": "read", "arguments": {"path": path}}]}});
        let mut grown = entries.to_vec();
        grown.push(read);
        let row = written(&mut shown, &page(&grown), &INKS);
        let named = row.ends_with(&format!(" /…/portal/src/far.rs \u{1b}[K{END}"));
        assert!(named, "the file a call read, by its name: {row:?}");
        // A theme of two colours tints a call's ground as pi does,
        // and one of the sixteen leaves it the terminal's own.
        let (green, ground) = ((0x54, 0x9e, 0x6a), (0x11, 0x1c, 0x18));
        let mixed = |(r, g, b): (u8, u8, u8)| Color::Rgb { r, g, b };
        let tint = tinted(mixed(green), mixed(ground), 10);
        assert_eq!(tint, mixed((0x18, 0x29, 0x20)), "a tenth of the green");
        assert_eq!(tinted(Color::DarkGreen, mixed(ground), 10), Color::Reset);
        // What was said in his place stands on a fainter tint of the
        // muted ink, and on his ground where there is none to mix.
        let muted = mixed((0xb7, 0xb6, 0x9d));
        let roles = [("muted", muted), ("background", mixed(ground))];
        let heard = Inks::of(&Theme::of(&roles, &[])).heard;
        assert_eq!(heard, mixed((0x1b, 0x25, 0x20)), "six hundredths of it");
        let sixteen = Inks::of(&Theme::of(&[("sunken", Color::DarkGrey)], &[]));
        assert_eq!(sixteen.heard, Color::DarkGrey, "his ground");
    }

    #[test]
    fn what_was_said_in_his_place_folds_with_what_it_follows_and_names_no_answer() {
        let made = json!({"type": "toolCall", "name": "bash", "arguments": {"command": "make"}});
        let call = json!({"type": "message", "id": "e5",
            "message": {"role": "assistant", "content": [made]}});
        let entries = [
            typed("e1", "Run the gate"),
            typed("e2", "[Automated message, no human input: one]"),
            typed("e3", "[Automated message, no human input: two]"),
            replied("e4", "I ran it."),
            call,
            typed("e6", "[Automated message, no human input: three]"),
            replied("e7", "It passed."),
            typed("e8", "Thanks"),
            replied("e9", "Welcome."),
        ];
        let mut shown = Shown::default();
        shown.to(Some(20));
        let read = written(&mut shown, &page(&entries), &INKS);
        // The window parts a screen by its rows' grounds: a heard
        // line on the plain ground would read as an answer, and
        // name the part of the page that is the answer after it.
        let screen = crate::written::screen(&read);
        let parts = crate::outline::of(&screen);
        let said: Vec<(&str, usize)> = parts
            .iter()
            .map(|part| (part.says.as_str(), part.boxes.len()))
            .collect();
        let folded = [
            ("+-- 6 lines: Run the gate", 2),
            ("I ran it.", 0),
            ("+-- 3 lines: bash make", 2),
            ("It passed.", 0),
            ("+-- 3 lines: Thanks", 1),
            ("Welcome.", 0),
        ];
        assert_eq!(said, folded, "each part and the boxes it folds");
    }

    #[test]
    fn when_he_typed_a_thing_stands_on_its_box_and_is_a_part_the_window_goes_to() {
        let sent = json!({"type": "message", "id": "e2", "message": {"role": "user",
            "content": "Thanks", "timestamp": 1_733_234_401_000_i64}});
        let entries = [
            typed("e1", "[Automated message, no human input: one]"),
            sent,
            replied("e3", "Welcome."),
        ];
        let talk = page(&entries);
        // The words are the machine's zone's, which a case can't set.
        let when = talk.lines()[1].text.clone();
        let read = written(&mut Shown::default(), &talk, &INKS);
        let rows = [
            "\u{1b}[48;5;236m\u{1b}[38;5;7m [Automated message, no human input: one] ".to_owned(),
            format!("\u{1b}[K{END}"),
            "\r\n".to_owned(),
            format!("\u{1b}[38;5;7m {when}{END}"),
            format!("{PAD}\u{1b}[48;5;8m Thanks \u{1b}[K{END}{PAD}"),
            "\r\n".to_owned(),
            format!(" Welcome.{END}"),
        ];
        assert_eq!(read, rows.concat(), "muted, and no row from his box");
        // A heard line over his words named the fold they were in:
        // the row of when parts the two, and the fold is his words'.
        let mut shown = Shown::default();
        shown.to(Some(20));
        let screen = crate::written::screen(&written(&mut shown, &talk, &INKS));
        let parts = crate::outline::of(&screen);
        let said: Vec<&str> = parts.iter().map(|part| part.says.as_str()).collect();
        let parted = [
            "+-- 1 line: [Automated…",
            when.as_str(),
            "+-- 3 lines: Thanks",
            "Welcome.",
        ];
        assert_eq!(said, parted, "each part of the page");
        // A note over it is muted on the plain ground too: with no
        // row between them the two read as one.
        let noted = [
            json!({"type": "compaction", "id": "e1", "tokensBefore": 1200}),
            entries[1].clone(),
        ];
        let read = written(&mut Shown::default(), &page(&noted), &INKS);
        let rows = [
            format!("\u{1b}[38;5;7m Compacted from 1,200 tokens{END}"),
            "\r\n".to_owned(),
            format!("\u{1b}[38;5;7m {when}{END}"),
            format!("{PAD}\u{1b}[48;5;8m Thanks \u{1b}[K{END}{PAD}"),
        ];
        assert_eq!(read, rows.concat(), "a row between a note and when");
    }

    #[test]
    fn what_he_typed_heads_the_parts_a_window_lists_of_the_page() {
        let sent = json!({"type": "message", "id": "e2", "message": {"role": "user",
            "content": "Run the gate", "timestamp": 1_733_234_401_000_i64}});
        let made = json!({"type": "toolCall", "name": "bash", "arguments": {"command": "make"}});
        let call = json!({"type": "message", "id": "e4",
            "message": {"role": "assistant", "content": [made]}});
        let entries = [
            typed("e1", "[Automated message, no human input: one]"),
            sent,
            replied("e3", "I ran it."),
            call,
            typed("e5", "[Automated message, no human input: two]"),
            typed("e6", "Thanks"),
            replied("e7", "Welcome."),
            // Neither of these was kept with its moment, so no row of
            // when is over its box: what the model wrote and a note of
            // the page's own are, each on the plain ground as that
            // row would be.
            typed("e8", "Again"),
            json!({"type": "compaction", "id": "e9", "tokensBefore": 1200}),
            typed("e10", "Once more"),
        ];
        let talk = page(&entries);
        let when = talk.lines()[1].text.clone();
        // The page is drawn by the record's own code and parted by
        // the window's: the ground his words are on is said in one
        // place, and the day it moves this is what fails, not an
        // outline of nothing in his hands.
        let headed = |inks: &Inks| {
            let mut shown = Shown::default();
            shown.to(Some(20));
            let screen = crate::written::screen(&written(&mut shown, &talk, inks));
            let his = inks.his().expect("his words have a ground of their own");
            let parts = crate::outline::heads::of(&screen, his);
            let said: Vec<String> = parts.into_iter().map(|part| part.says).collect();
            said
        };
        let dated = format!("{when}  Run the gate");
        // A row of nothing stands between a box and what is over it,
        // so the window takes none of that for the box's own row.
        let parted = [
            "[Automated…",
            dated.as_str(),
            "Thanks",
            "Again",
            "Once more",
        ];
        assert_eq!(headed(&INKS), parted, "by a ground the terminal numbers");
        let mixed = |r, g, b| Color::Rgb { r, g, b };
        let roles = [
            ("sunken", mixed(0x0c, 0x16, 0x12)),
            ("muted", mixed(0xb7, 0xb6, 0x9d)),
            ("background", mixed(0x11, 0x1c, 0x18)),
            ("success", mixed(0x54, 0x9e, 0x6a)),
            ("alert", mixed(0xff, 0x6f, 0x5f)),
        ];
        let his = Inks::of(&Theme::of(&roles, &[]));
        assert_eq!(headed(&his), parted, "by a ground the theme mixes");
        // Where another kind of line is on his ground, or his words
        // have none, nothing tells them and the window is told so.
        let sixteen = Inks::of(&Theme::of(&[("sunken", Color::DarkGrey)], &[]));
        assert_eq!(sixteen.his(), None, "what was heard is on his ground");
        assert_eq!(Inks::of(&Theme::of(&[], &[])).his(), None, "no ground");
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
            format!("{PAD}\u{1b}[48;5;8m Run the whole \u{1b}[K{END}"),
            format!("\u{1b}[48;5;8m gate now \u{1b}[K{END}{PAD}"),
            "\r\n".to_owned(),
            format!(" \u{1b}[38;5;7m- \u{1b}[39mIt passed at{END}"),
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
        let whole = format!("{CLEARED}{PAD}\u{1b}[48;5;8m Run the whole gate now \u{1b}[K{END}");
        assert!(wider.starts_with(&whole), "written anew: {wider:?}");
        assert!(wider.contains("It passed at the first try."), "{wider:?}");
        // With no width said, as into a pipe, a line stays whole.
        shown.to(None);
        let piped = written(&mut shown, &talk, &INKS);
        assert!(piped.contains("It passed at the first try."), "{piped:?}");
    }

    #[test]
    fn markdown_is_drawn_as_pi_draws_it_and_a_fence_ends_with_its_entry() {
        let entries = [
            typed("e1", "Run `make gate` **now**"),
            replied("e2", "## Gate\n- *It* passed.\n```sh\nmake **gate**"),
            replied("e3", "**Done.**"),
        ];
        let read = written(&mut Shown::default(), &page(&entries), &INKS);
        let (code, text) = ("\u{1b}[38;5;10m", "\u{1b}[39m");
        let (bold, light) = ("\u{1b}[1m", "\u{1b}[22m");
        let rows = [
            // His ground stays under a run of another ink or weight.
            format!("{PAD}\u{1b}[48;5;8m Run {code}make gate{text} {bold}now{light} \u{1b}[K{END}"),
            format!("{PAD}\r\n"),
            format!(" {bold}\u{1b}[38;5;15mGate{text}{light}{END}"),
            format!(" \u{1b}[38;5;7m- {text}\u{1b}[3mIt\u{1b}[23m passed.{END}"),
            format!(" \u{1b}[38;5;2m```sh{text}{END}"),
            // Inside a fence a line is as written, set in two.
            format!("   make **gate**{END}"),
            // The fence the turn left open is no fence of the next.
            format!(" {bold}Done.{light}{END}"),
        ];
        assert_eq!(read, rows.concat());
        // With no ground his words are bold, and stay so after a run.
        let plain = Inks {
            sunken: Color::Reset,
            ..INKS
        };
        let read = written(&mut Shown::default(), &page(&entries[..1]), &plain);
        let row = format!("\u{1b}[49m{bold} Run {code}make gate{text} now \u{1b}[K{END}");
        let pad = format!("\u{1b}[49m{bold}  \u{1b}[K{END}");
        assert_eq!(read, [&*pad, &*row, &*pad].concat(), "no weight taken off");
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
        let begun = format!("{PAD}\u{1b}[48;5;8m Run");
        assert!(first.starts_with(&begun), "the first: {first:?}");
        assert_eq!(written(&mut shown, &talk, &INKS), "", "nothing new");
        talk.take(&follows("e2", "e1", "assistant", "It passed.").to_string());
        let more = format!("\r\n It passed.{END}");
        assert_eq!(written(&mut shown, &talk, &INKS), more, "what it gained");
        // He went back to his first words and the model answered
        // them anew: the answer written before is no line now.
        talk.take(&follows("e3", "e1", "assistant", "It failed.").to_string());
        let whole = format!("{CLEARED}{first}\r\n It failed.{END}{AT_ONCE}");
        assert_eq!(written(&mut shown, &talk, &INKS), whole, "the page whole");
        assert_eq!(written(&mut shown, &talk, &INKS), "", "nothing new again");
    }

    #[test]
    fn what_a_page_says_under_its_last_line_stands_in_its_newest_rows_place_as_it_gains() {
        let said = |nth: usize| replied(&format!("e{nth}"), &format!("reply {nth}"));
        let rows = |from: usize, to: usize| -> String {
            let rows = (from..=to).map(|nth| format!(" reply {nth}{END}"));
            rows.collect::<Vec<_>>().concat()
        };
        let mut talk = page(&[said(1), said(2), said(3), said(4)]);
        talk.comes_whole(true);
        let mut shown = Shown::default();
        let piped = written(&mut shown, &talk, &INKS);
        assert_eq!(piped, rows(1, 4), "into a pipe, the talk alone");
        let mut shown = Shown::default();
        shown.to(Some(60));
        // A row of nothing, then its words broken as any line's.
        let muted = "\u{1b}[38;5;7m";
        let foot = format!(
            "\r\n{muted} This talk is still being read, oldest first: a machine it{END}\
             {muted} comes through can't give its newest first yet.{END}"
        );
        // Up to the row of nothing, and all from there down gone.
        let off = "\u{1b}[3F\u{1b}[J";
        // Its three rows stand where the page's newest three will.
        let first = format!("{}{foot}", rows(1, 1));
        assert_eq!(written(&mut shown, &talk, &INKS), first, "under the talk");
        assert_eq!(written(&mut shown, &talk, &INKS), "", "nothing new");
        talk.take(&said(5).to_string());
        let gained = format!("{off}{}{foot}", rows(2, 2));
        let wrote = written(&mut shown, &talk, &INKS);
        assert_eq!(wrote, gained, "under what it gained");
        // A terminal of another width is written the page again, and
        // nothing stands there to be taken off.
        shown.to(Some(61));
        let again = written(&mut shown, &talk, &INKS);
        let whole = format!("{CLEARED}{}{foot}{AT_ONCE}", rows(1, 2));
        assert_eq!(again, whole, "written anew");
        talk.comes_whole(false);
        let read = format!("{off}{}", rows(3, 5));
        let wrote = written(&mut shown, &talk, &INKS);
        assert_eq!(wrote, read, "read, so its newest rows in its place");
        talk.take(&said(6).to_string());
        let wrote = written(&mut shown, &talk, &INKS);
        assert_eq!(wrote, rows(6, 6), "and off for good");
    }

    #[test]
    fn what_a_page_says_under_itself_waits_for_as_many_rows_as_it_stands_in_the_place_of() {
        let said = |nth: usize| replied(&format!("e{nth}"), &format!("reply {nth}"));
        let row = |nth: usize| format!(" reply {nth}{END}");
        let mut talk = page(&[said(1)]);
        talk.comes_whole(true);
        let mut shown = Shown::default();
        // At his width its words are one row under a row of nothing.
        shown.to(Some(139));
        let foot = format!(
            "\r\n\u{1b}[38;5;7m This talk is still being read, oldest first: a machine it \
             comes through can't give its newest first yet.{END}"
        );
        let off = "\u{1b}[2F\u{1b}[J";
        // Taken off a page of fewer rows than its own, it would
        // leave rows of nothing under the page's last.
        let wrote = written(&mut shown, &talk, &INKS);
        assert_eq!(wrote, "", "one row is none to stand in the place of");
        talk.take(&said(2).to_string());
        assert_eq!(written(&mut shown, &talk, &INKS), foot, "two rows are");
        talk.take(&said(3).to_string());
        let gained = format!("{off}{}{foot}", row(1));
        let wrote = written(&mut shown, &talk, &INKS);
        assert_eq!(wrote, gained, "under the row it gained");
        let mut short = page(&[said(1)]);
        short.comes_whole(true);
        let mut shown = Shown::default();
        shown.to(Some(139));
        assert_eq!(written(&mut shown, &short, &INKS), "", "kept, as before");
        short.comes_whole(false);
        let wrote = written(&mut shown, &short, &INKS);
        assert_eq!(wrote, row(1), "read, so written with nothing to take off");
    }

    #[test]
    fn what_is_said_under_a_page_takes_off_first_what_the_page_said_under_itself() {
        let said = |nth: usize| replied(&format!("e{nth}"), &format!("reply {nth}"));
        let mut talk = page(&[said(1), said(2), said(3)]);
        talk.comes_whole(true);
        let mut shown = Shown::default();
        shown.to(Some(139));
        let first = written(&mut shown, &talk, &INKS);
        let kept = first.starts_with(" reply 1") && !first.contains(" reply 2");
        assert!(kept, "its newest two kept under what it says: {first:?}");
        // The read failed partway: all that was read is written,
        // and nothing over the failure says it is still being read.
        // A row of nothing parts the failure from the talk, which
        // it would otherwise read as one more line of.
        let failed = waited(&mut shown, &["the node stopped"]);
        let rows = format!(
            "\u{1b}[2F\u{1b}[J reply 2{END} reply 3{END}\r\n\u{1b}[38;5;7m the node stopped{END}"
        );
        assert_eq!(failed, rows, "the kept rows in its place, then why");
    }

    #[test]
    fn what_is_said_under_a_page_too_short_for_what_it_says_writes_the_row_it_kept() {
        let mut talk = page(&[replied("e1", "reply 1")]);
        talk.comes_whole(true);
        let mut shown = Shown::default();
        shown.to(Some(139));
        let first = written(&mut shown, &talk, &INKS);
        assert_eq!(first, "", "one row, kept until the page has two");
        // Nothing was said under the page, so nothing is taken off:
        // the row it kept is written, then a row of nothing and why.
        let failed = waited(&mut shown, &["the node stopped"]);
        let rows = format!(" reply 1{END}\r\n\u{1b}[38;5;7m the node stopped{END}");
        assert_eq!(failed, rows, "the row read, then why");
    }

    #[test]
    fn what_is_said_under_a_page_that_said_nothing_under_itself_takes_nothing_off() {
        let talk = page(&[replied("e1", "reply 1"), replied("e2", "reply 2")]);
        let mut shown = Shown::default();
        shown.to(Some(139));
        let first = written(&mut shown, &talk, &INKS);
        let both = format!(" reply 1{END} reply 2{END}");
        assert_eq!(first, both, "both rows, with nothing under them");
        // Nothing stood under the page and no row was kept from
        // under it: only a row of nothing and why are written.
        let failed = waited(&mut shown, &["the node stopped"]);
        let rows = format!("\r\n\u{1b}[38;5;7m the node stopped{END}");
        assert_eq!(failed, rows, "nothing taken off, then why");
    }

    #[test]
    fn what_a_page_waits_on_is_a_row_its_first_lines_take_the_place_of() {
        let talk = page(&[replied("e1", "reply 1")]);
        let mut shown = Shown::default();
        let asking = ["asking the node"];
        assert_eq!(waited(&mut shown, &asking), "", "into a pipe, nothing");
        shown.to(Some(40));
        let row = waited(&mut shown, &asking);
        let alone = !row.starts_with(WIPED) && row.contains(" asking the node");
        assert!(
            alone && row.matches("\r\n").count() == 1,
            "the row: {row:?}"
        );
        let why = "kestrel refused the entries: its node was given no reader of entries";
        let rows = waited(&mut shown, &["no record", "", why]);
        assert!(rows.starts_with(WIPED), "over the first: {rows:?}");
        assert_eq!(rows.matches("\r\n").count(), 4, "its rows: {rows:?}");
        assert!(rows.contains("reader of entries"), "cut short: {rows:?}");
        let first = written(&mut shown, &talk, &INKS);
        let took = first.starts_with(CLEARED) && first.contains(" reply 1");
        assert!(took, "the page in its place: {first:?}");
        assert!(first.ends_with(AT_ONCE), "its update left open: {first:?}");
        assert_eq!(written(&mut shown, &talk, &INKS), "", "cleared once");
    }

    #[test]
    fn a_page_longer_than_its_terminal_keeps_is_its_newest_rows_under_how_many_came_before() {
        let said = |nth: usize| replied(&format!("e{nth}"), &format!("reply {nth}"));
        let rows = |from: usize, to: usize| -> String {
            let rows = (from..=to).map(|nth| format!(" reply {nth}{END}"));
            rows.collect::<Vec<_>>().concat()
        };
        let before = |count: &str| {
            let ink = "\u{1b}[38;5;7m";
            format!("{ink} {count} rows came before these, and aren't kept here{END}\r\n")
        };
        let mut talk = page(&(1..=12).map(said).collect::<Vec<_>>());
        // A terminal that keeps ten rows is written seven under the
        // count and the row that parts it from them: a tenth of what
        // it keeps is left for what's gained.
        let mut shown = Shown::default();
        shown.keeping(Some(10));
        let newest = format!("{}{}", before("5"), rows(6, 12));
        assert_eq!(written(&mut shown, &talk, &INKS), newest, "its newest");
        // A row gained that the terminal keeps is written on.
        talk.take(&said(13).to_string());
        assert_eq!(
            written(&mut shown, &talk, &INKS),
            rows(13, 13),
            "a row gained"
        );
        // One more would scroll the count off: the page is cut again.
        talk.take(&said(14).to_string());
        let again = format!("{CLEARED}{}{}{AT_ONCE}", before("7"), rows(8, 14));
        assert_eq!(written(&mut shown, &talk, &INKS), again, "cut again");
        // Told nothing of what's kept, every row is written.
        let whole = written(&mut Shown::default(), &talk, &INKS);
        assert_eq!(whole, rows(1, 14), "a page written whole");
        assert_eq!(grouped(1_234_567), "1,234,567");
        assert_eq!(grouped(999), "999");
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
