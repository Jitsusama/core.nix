//! How `mycelium sprout` says its lines where a person reads them. Each
//! line it says, `mycelium sprout: ` and the words, is what the tests
//! and every program that runs the command read, so into a pipe, a
//! file and the journal, and wherever JSON was asked for, each stays
//! as it was. At a terminal a person reads them, the command typed
//! more than any other, and the last ran past the window with the
//! line to type in its middle: there the command names itself on no
//! line; that it is asking is the terminal kit's waiting line, which
//! gives way to what came of it; where the session started stands
//! under the done mark; and what opens it is parted under that, each
//! part on a line of its own and wrapped under its own words, but the
//! line to type, which stands alone and is never wrapped. No word is
//! changed or left out, but one wider than the terminal, a long path,
//! which the kit cuts in its middle. The cases are
//! `tests/sprouted_drawn.rs`'s, which run the command at a terminal
//! and through a pipe.

use std::io::{self, Write};
use std::sync::{Mutex, MutexGuard, PoisonError};

use terminal_kit::layout::{self, Room};
use terminal_kit::{Colour, Environment, Ink, Pen, Wait};

/// What the command names itself by ahead of each line, where a
/// program reads it.
const NAMED: &str = "mycelium sprout: ";

/// What it says before it asks, since the node answers only once a
/// session of the start is present, or says why none is: minutes,
/// where a machine cuts a tree first.
const ASKING: &str = "asking the node, which answers once a session of it is present";

/// What parts a sentence into the things it says.
const GOES_ON: &str = "; ";

/// What closes the words ahead of a line to type, and parts them
/// from it.
const TO_TYPE: &str = " with: ";

/// What has a terminal clear the line it is on, for what is written
/// next to stand in its place.
const GIVEN_WAY: &str = "\r\u{1b}[2K";

/// What a sprout's lines are drawn with for a person, and whether the
/// line that says it is asking stands last on the terminal.
struct Drawn {
    pen: Pen,
    room: Room,
    asking: bool,
}

/// What this sprout draws its lines with, where a person reads them:
/// set by [`begun`] and taken away when what it gave is dropped. It
/// is kept here, as [`super::tabled`] keeps whether JSON was asked,
/// so each of the command's parts that says a line says it the one
/// way without being handed what draws it.
static DRAWN: Mutex<Option<Drawn>> = Mutex::new(None);

/// What draws, whatever became of whoever held it last.
fn drawn() -> MutexGuard<'static, Option<Drawn>> {
    DRAWN.lock().unwrap_or_else(PoisonError::into_inner)
}

/// The terminal that reads what the command says, as the log's writer
/// reaches it: what is written goes there as it is, and nowhere where
/// no terminal reads it.
struct Terminal;

impl Write for Terminal {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        mycelium::lines::to_terminal(&String::from_utf8_lossy(bytes));
        Ok(bytes.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

/// A thing a sentence says, as it is set at a terminal.
enum Part<'a> {
    /// Words, wrapped under their own.
    Words(&'a str),
    /// The words ahead of a line to type, and that line, which stands
    /// alone on the next and is never wrapped.
    Typed(&'a str, &'a str),
}

/// `said` as the thing it is: words, or words that close on a line to
/// type, where that line draws safely just as it was written
/// ([`layout::typed`]).
fn part(said: &str) -> Part<'_> {
    let typed = said.find(TO_TYPE).and_then(|at| {
        let (ahead, line) = said.split_at(at + TO_TYPE.len());
        layout::typed(line).map(|line| Part::Typed(ahead.trim_end(), line))
    });
    typed.unwrap_or(Part::Words(said))
}

/// The things `sentence` says, in their order: each as far as the
/// next `; `.
fn parts(sentence: &str) -> Vec<Part<'_>> {
    sentence.split(GOES_ON).map(part).collect()
}

/// `said` and, where it closes on words in brackets, those words apart
/// from it, after it.
fn with_its_aside(said: &str) -> [Option<&str>; 2] {
    let bracketed = said
        .strip_suffix(')')
        .and_then(|open| open.rsplit_once(" ("));
    bracketed.map_or([Some(said), None], |(said, aside)| {
        [Some(said), Some(aside)]
    })
}

/// As [`parts`], with what a thing says aside, in brackets that close
/// it, a thing of its own after it.
fn parts_and_asides(sentence: &str) -> Vec<Part<'_>> {
    let said = sentence.split(GOES_ON).flat_map(with_its_aside).flatten();
    said.map(part).collect()
}

impl Drawn {
    /// `words` hung `inset` cells in, under whatever stands ahead of
    /// them there.
    fn hung(&self, words: &str, inset: usize) -> String {
        let hung = layout::hung(&layout::spaced(words), inset, self.room);
        self.pen.role("text", &hung)
    }

    /// `words` after `lead`, a mark and its space or the two cells
    /// one takes, each further line under the first's words.
    fn after(&self, lead: &str, words: &str) -> String {
        format!("{lead}{}", self.hung(words, layout::MARK))
    }

    /// The lines of `part`, its words after `lead`.
    fn set(&self, part: &Part<'_>, lead: &str) -> Vec<String> {
        match part {
            Part::Words(words) => vec![self.after(lead, words)],
            Part::Typed(ahead, line) => {
                let inset = " ".repeat(2 * layout::MARK);
                vec![
                    self.after(lead, ahead),
                    format!("{inset}{}", self.pen.role("text", line)),
                ]
            }
        }
    }

    /// The lines of `parts`, the first's words after `lead` and each
    /// other's two cells in, under them.
    fn all(&self, parts: &[Part<'_>], lead: &str) -> Vec<String> {
        let under = " ".repeat(layout::MARK);
        let leads = std::iter::once(lead).chain(std::iter::repeat(under.as_str()));
        let lines = parts.iter().zip(leads);
        lines
            .flat_map(|(part, lead)| self.set(part, lead))
            .collect()
    }

    /// Draws the line that says it is asking, as the kit draws a wait.
    fn waits(&self) {
        // A terminal that won't take it is told nothing more either.
        let _ = Wait::begin(Terminal, &self.pen, self.room, ASKING);
    }

    /// Says `lines` at the terminal: in the place of the line that
    /// says it is asking, where that stands last, which is drawn
    /// again under them while it is `still` asking.
    fn says(&mut self, lines: &[String], still: bool) {
        let given_way = if self.asking { GIVEN_WAY } else { "" };
        let said = lines.iter().fold(given_way.to_owned(), |mut said, line| {
            said.push_str(line);
            said.push('\n');
            said
        });
        mycelium::lines::to_terminal(&said);
        self.asking = self.asking && still;
        if self.asking {
            self.waits();
        }
    }
}

/// The line `words` are where a program reads them: after the
/// command's name, as each of its lines has been. The log's writer
/// escapes it as it is told.
fn line(words: &str) -> String {
    format!("{NAMED}{words}")
}

/// A sprout that says its lines, until it is dropped: then the line
/// that says it is asking gives way, where it stands last, so a
/// refusal the command ends on is drawn on a line of its own.
pub(super) struct Saying(());

impl Drop for Saying {
    fn drop(&mut self) {
        if drawn().take().is_some_and(|drawn| drawn.asking) {
            mycelium::lines::to_terminal(GIVEN_WAY);
        }
    }
}

/// Begins a sprout's saying. Where a person reads it, at a terminal
/// with no JSON asked for (`json`), its lines are drawn for one from
/// here on; anywhere else each is the line it was.
pub(super) fn begun(json: bool) -> Saying {
    let environment = Environment::here();
    if environment.stderr && !json {
        let pen = Pen::new(
            Ink::decide(environment.stderr, Colour::Auto, &environment),
            terminal_kit::ink::theme(&environment).as_ref(),
        );
        *drawn() = Some(Drawn {
            pen,
            room: Room::of_stderr(&environment),
            asking: false,
        });
    }
    Saying(())
}

/// Says `words`, a thing said on the way: for a person whole, two
/// cells in, under no mark.
pub(super) fn note(words: &str) {
    match &mut *drawn() {
        Some(drawn) => {
            let under = " ".repeat(layout::MARK);
            let lines = [drawn.after(&under, &escaped(words))];
            drawn.says(&lines, true);
        }
        None => mycelium::lines::tell(&line(words)),
    }
}

/// Says that the node is asked: for a person the waiting line, which
/// what is said next stands in the place of.
pub(super) fn asking() {
    match &mut *drawn() {
        Some(drawn) => {
            drawn.asking = true;
            drawn.waits();
        }
        None => mycelium::lines::tell(&line(ASKING)),
    }
}

/// Says `words`, where the session started: for a person under the
/// done mark in the asking line's place, what the sentence goes on to
/// say parted under it.
pub(super) fn started(words: &str) {
    match &mut *drawn() {
        Some(drawn) => {
            let words = escaped(words);
            let mark = drawn.pen.marked("done", "success");
            let lines = drawn.all(&parts(&words), &mark);
            drawn.says(&lines, false);
        }
        None => mycelium::lines::tell(&line(words)),
    }
}

/// Says `words`, what opens the session: for a person parted under
/// where it started, the line to type alone.
pub(super) fn opened(words: &str) {
    match &mut *drawn() {
        Some(drawn) => {
            let words = escaped(words);
            let under = " ".repeat(layout::MARK);
            let lines = drawn.all(&parts_and_asides(&words), &under);
            drawn.says(&lines, true);
        }
        None => mycelium::lines::tell(&line(words)),
    }
}

/// `words` with each control and format character escaped, as the
/// log's writer escapes a line it is told, a line break too: a
/// sprout's lines quote what a far node answered.
fn escaped(words: &str) -> String {
    mycelium::declared::controls_escaped(words)
}
