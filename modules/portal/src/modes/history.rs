//! The lines he ran on the command line, kept as his editor keeps
//! its own: every line Return was pressed on, one that named no
//! command or was refused too, since a long one that failed is the
//! one he wants back (Joel, 2026-12-10: "we should have an Ex
//! history like vi has"). Up goes to the one before that begins as
//! the line did when he first pressed it and Down to the one after,
//! past the newest of which is that line as he typed it; Ctrl+P and
//! Ctrl+N go the same two ways through every line, whatever it
//! begins with. A line run again is kept once, as the newest.
//!
//! They outlive the window, as his editor's outlive it: each is
//! written as it's run to a file of the realm's under the state
//! folder, one line a command, which he alone can read, and the
//! realm's next window opens with what the file holds (Joel,
//! 2026-12-10: "so I can use solid vi motions in it and history").
//! The file is the realm's and not the account's because a line
//! names that realm's cells, buffers and places, and the words of a
//! sprout typed for work are none to show a window at home. A window
//! reads it once, as it opens: what another runs meanwhile is there
//! in the next, as with his editor. A window with no realm or state
//! folder keeps them while it lives, as every one did.
//!
//! A line he leaves with Escape or Ctrl+C is kept as one he ran is,
//! as his editor keeps it: what he typed and thought better of is
//! the line he comes back for.
//!
//! A line he begins with a space is kept out of the file, as his
//! shell keeps one out of its own: it's his to go back to while the
//! window lives, and no window after has it. So is the line a
//! sprout so typed goes on to, which says its place too.
//!
//! What he sought on the search line is kept the same way, in a file
//! of its own beside that one, and gone back through by the same
//! keys on `/` and `?`, which seek what they write as typing does.
//! The word `*` or `#` sought is one of them, written as his editor
//! writes it, `\<word\>`, or bare after `g`: Neovim 0.12.6 keeps
//! each so and Up on its `/` recalls it. What they seek while he
//! selects isn't kept yet, since his editor writes that after `\V`,
//! which the search line can't read.
//!
//! The folder is one a command of his in a fence may write too, and
//! the window writes it as him outside any: so a link laid where the
//! file goes, or where it's written beside, is never written
//! through nor read through, which would copy a file the fence
//! hides to where it reads; a pipe laid there is neither waited on
//! nor read, and a line that holds what steers a terminal is no
//! line he ran.
//!
//! Long because what a file keeps of his lines is tested here
//! beside it, a file written and read back for each test.

use std::fs::{self, File, OpenOptions};
use std::io::{self, Read, Seek, SeekFrom, Write};
use std::os::unix::fs::OpenOptionsExt;
use std::path::{Path, PathBuf};

use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

use super::{Does, Mode, Modes};

/// How many lines are kept, the oldest let go first: more than he
/// goes back through by hand, and few enough to hold no count of.
const KEPT: usize = 100;

/// The most of the file that is read, in bytes, and from its end:
/// far past what the lines kept fill, so a file something else
/// filled holds a window's opening up no longer than his own would.
const LONGEST: u64 = 256 * 1024;

/// Who may read the file and write it: the account alone, since a
/// line holds whatever he typed.
const HIS_ALONE: u32 = 0o600;

/// The lines run on the command line and which of them is written
/// there now.
#[derive(Debug, Default)]
pub(super) struct History {
    /// Each line run, the oldest first.
    ran: Vec<String>,
    /// What's being gone through, from the first key that recalls a
    /// line until any other.
    recalling: Option<Recalling>,
    /// The realm's file, or none where nothing names a state folder
    /// or a realm: nothing is written then, and nothing read.
    file: Option<PathBuf>,
    /// Whether the file couldn't be read or written, and whether
    /// that's been told yet.
    trouble: Trouble,
    /// The line they were typed on, as a failure of the file names
    /// it.
    line: &'static str,
    /// Whether the line last run began with a space: it, and what
    /// is kept on from it, goes to no file.
    aside: bool,
    /// The lines held that go to no file, however they're kept
    /// again: one he went back to and left, or ran, is the same
    /// line he kept out.
    out: Vec<String>,
}

/// What's known of the file failing. The first failure is told once
/// and the rest are left unsaid: a folder that can't be written
/// fails at every line he runs, and says nothing new by the second.
#[derive(Debug, Default)]
enum Trouble {
    #[default]
    No,
    /// Why it failed, until the window takes that for the journal.
    Unsaid(String),
    Said,
}

#[derive(Debug)]
struct Recalling {
    /// The line as he typed it before the first was written, which
    /// going on past the newest puts back.
    typed: String,
    /// Which of the lines is written, or how many there are where
    /// it's the line as typed.
    at: usize,
}

impl History {
    /// The lines run on the command line that `file` holds.
    fn kept(file: Option<PathBuf>) -> Self {
        Self::of("command", file)
    }

    /// The lines `file` holds, the newest of them kept, and the file
    /// each run from now on the `line` named is written to. The file
    /// only grows as
    /// lines are run, so it's cut back here to the lines kept once
    /// it holds over twice as many, or more than is read: seldom,
    /// since a line another window writes while this one cuts is
    /// lost to the file.
    fn of(line: &'static str, file: Option<PathBuf>) -> Self {
        let mut history = Self {
            file,
            line,
            ..Self::default()
        };
        let Some(file) = history.file.clone() else {
            return history;
        };
        match read(&file) {
            Ok((lines, whole)) => {
                for line in &lines {
                    history.take(line);
                }
                if !whole || lines.len() > 2 * KEPT {
                    history.cut_back(&file);
                }
            }
            Err(error) => history.fails("read", &error),
        }
        history
    }

    /// Keeps the line Return was pressed on, or that he left, as he
    /// typed it less the blanks at its ends. One begun with a space
    /// is held while the window lives and written to no file, and
    /// nor is what's kept on from it, until the next line is run.
    pub(super) fn ran(&mut self, line: &str) {
        self.aside = line.starts_with(' ');
        self.keep(line.trim());
    }

    /// Keeps a line as the newest, where it says anything, and
    /// writes it to the realm's file where that makes it the newest
    /// there.
    pub(super) fn keep(&mut self, line: &str) {
        self.recalling = None;
        // The newest kept again changes nothing a file could say.
        let newest = self.ran.last().is_some_and(|ran| ran == line);
        if !self.take(line) || newest {
            return;
        }
        if self.aside && !self.out.iter().any(|out| out == line) {
            self.out.push(line.to_owned());
        }
        self.out.retain(|out| self.ran.contains(out));
        // A line that held an end of line would be read back as two,
        // neither of them one he ran.
        if self.out.iter().any(|out| out == line) || line.contains(char::is_control) {
            return;
        }
        let wrote = self.file.as_deref().map(|file| append(file, line));
        if let Some(Err(error)) = wrote {
            self.fails("written", &error);
        }
    }

    /// Holds `line` as the newest, where it says anything, and says
    /// whether it did.
    fn take(&mut self, line: &str) -> bool {
        if line.is_empty() {
            return false;
        }
        self.ran.retain(|ran| ran != line);
        self.ran.push(line.to_owned());
        let over = self.ran.len().saturating_sub(KEPT);
        self.ran.drain(..over);
        true
    }

    /// Writes the lines held as all `file` holds, beside it and then
    /// over it, so a window that reads it meanwhile reads the old
    /// lines or these, whole. Beside it is under this window's own
    /// number, which no other living window has: what is there by
    /// that name is one a window that died left or something laid
    /// there, so it's taken away, and the file is made only where
    /// there is then none, which follows no link.
    fn cut_back(&mut self, file: &Path) {
        let mut beside = file.as_os_str().to_owned();
        beside.push(format!(".{}", std::process::id()));
        let beside = PathBuf::from(beside);
        let _ = fs::remove_file(&beside);
        let lines = self.ran.join("\n") + "\n";
        let wrote = OpenOptions::new()
            .write(true)
            .create_new(true)
            .mode(HIS_ALONE)
            .open(&beside)
            .and_then(|mut beside| beside.write_all(lines.as_bytes()))
            .and_then(|()| fs::rename(&beside, file));
        if let Err(error) = wrote {
            // What was begun beside it isn't left.
            let _ = fs::remove_file(&beside);
            self.fails("cut back", &error);
        }
    }

    /// Notes that the file couldn't be `done` to, and why, where no
    /// failure of it has been noted before. The lines held are his
    /// to go back through all the same, for as long as the window is.
    fn fails(&mut self, done: &str, error: &io::Error) {
        if let (Trouble::No, Some(file)) = (&self.trouble, &self.file) {
            let file = file.display();
            let line = self.line;
            let why = format!("the {line} line's history at {file} wasn't {done}: {error}");
            self.trouble = Trouble::Unsaid(why);
        }
    }

    /// Why the file failed, the once it's asked after it did.
    fn untold(&mut self) -> Option<String> {
        let Trouble::Unsaid(why) = &mut self.trouble else {
            return None;
        };
        let why = std::mem::take(why);
        self.trouble = Trouble::Said;
        Some(why)
    }

    /// Whether a line is being gone through.
    pub(super) fn recalling(&self) -> bool {
        self.recalling.is_some()
    }

    /// Takes what's on the line as typed: the next key that recalls
    /// goes from there.
    pub(super) fn ends(&mut self) {
        self.recalling = None;
    }

    /// The line to write over `typed`: the one before the one
    /// written, or after it, among those that begin as the line
    /// first did, or among all of them where `every` is so. None
    /// where there's no such line that way, which leaves the line
    /// be.
    pub(super) fn recall(&mut self, typed: &str, back: bool, every: bool) -> Option<String> {
        let many = self.ran.len();
        let (typed, from) = match &self.recalling {
            Some(recalling) => (recalling.typed.clone(), recalling.at),
            None => (typed.to_owned(), many),
        };
        let begins = if every { "" } else { typed.as_str() };
        let fits = |at: &usize| self.ran[*at].starts_with(begins);
        let at = if back {
            (0..from).rev().find(fits)
        } else {
            let newer = (from + 1..many).find(fits);
            newer.or_else(|| (from < many).then_some(many))
        }?;
        let line = self.ran.get(at).unwrap_or(&typed).clone();
        self.recalling = Some(Recalling { typed, at });
        Some(line)
    }
}

impl Modes {
    /// Takes up the lines the realm's windows ran before this one
    /// and what they sought, from the file of each, where each line
    /// run and each pattern sought in this one is written too.
    pub fn takes_up_lines(&mut self, ran: Option<PathBuf>, sought: Option<PathBuf>) {
        self.history = History::kept(ran);
        self.sought = History::of("search", sought);
    }

    /// Why the lines run, or what was sought, couldn't be read from
    /// their file or written to it, the once that's asked after it
    /// failed: no line showed him so, and the journal is where it's
    /// looked for.
    pub fn unkept(&mut self) -> Option<String> {
        self.history.untold().or_else(|| self.sought.untold())
    }

    /// Keeps a pattern a key sought, the word under the cursor at
    /// `*` or `#` or either after `g`, or what was selected at the
    /// two, as the newest he sought and as his editor writes it: Up
    /// on the search line recalls it there as one he typed, and so
    /// it does here.
    pub fn sought_by_key(&mut self, said: &str) {
        self.sought.keep(said);
    }

    /// What a key on the search line does with what he sought
    /// before, or none where the key is the line's own. Up writes
    /// the pattern before that begins as the line does up to its
    /// caret and Down the one after, Ctrl+P and Ctrl+N the same
    /// through every one, as on his editor's search line, and
    /// what's written is sought as what's typed is. Return keeps the pattern as the newest and
    /// is the line's still, and so do Escape and Ctrl+C, which give
    /// the search up: his editor keeps a pattern he left too.
    pub(super) fn sought_before(&mut self, key: &KeyEvent) -> Option<Vec<Does>> {
        let Mode::Search { typed, back } = &mut self.mode else {
            return None;
        };
        let control = key.modifiers == KeyModifiers::CONTROL;
        let (before, every) = match key.code {
            KeyCode::Up => (true, false),
            KeyCode::Down => (false, false),
            KeyCode::Char('p') if control => (true, true),
            KeyCode::Char('n') if control => (false, true),
            code if matches!(code, KeyCode::Enter | KeyCode::Esc)
                || (control && code == KeyCode::Char('c')) =>
            {
                self.sought.keep(typed);
                return None;
            }
            _ => {
                self.sought.ends();
                return None;
            }
        };
        // Where there's none that way the line is left be.
        let begins = typed[..self.caret.at(typed)].to_owned();
        let said = self.sought.recall(&begins, before, every)?;
        typed.clone_from(&said);
        let back = *back;
        Some(vec![Does::Seek(super::Seek::Tries { said, back })])
    }
}

/// The file of the lines at `path`, opened as `opens` says, only
/// where it is a plain file: a link laid there is not followed, a
/// pipe is not waited on, and neither it nor a folder is read or
/// written.
fn plain(opens: &mut OpenOptions, path: &Path) -> io::Result<File> {
    let asked = libc::O_NOFOLLOW | libc::O_NONBLOCK;
    let file = opens.custom_flags(asked).open(path)?;
    if file.metadata()?.is_file() {
        return Ok(file);
    }
    Err(io::Error::new(io::ErrorKind::InvalidData, "no plain file"))
}

/// Writes `line` after what `file` holds, in one write, so a line
/// another window runs meanwhile lands before it or after it, whole.
/// The file is made where there is none, for the account alone, and
/// a link there is not followed: what he typed goes to no file
/// something else chose.
fn append(file: &Path, line: &str) -> io::Result<()> {
    if let Some(folder) = file.parent() {
        fs::create_dir_all(folder)?;
    }
    let mut opens = OpenOptions::new();
    opens.append(true).create(true).mode(HIS_ALONE);
    let mut file = plain(&mut opens, file)?;
    file.write_all(format!("{line}\n").as_bytes())
}

/// The lines `file` holds, the oldest first, and whether they are
/// all of it: no more than its last [`LONGEST`] bytes are read. A
/// line the reading starts within isn't one he ran, nor is a last
/// one that doesn't end, which another window is still writing: only
/// whole lines are taken. Nor is one that holds what steers a
/// terminal, which no window writes and so something else did.
fn read(file: &Path) -> io::Result<(Vec<String>, bool)> {
    let mut file = match plain(OpenOptions::new().read(true), file) {
        Ok(file) => file,
        // No window of the realm's has run a line yet.
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok((Vec::new(), true)),
        Err(error) => return Err(error),
    };
    let from = file.metadata()?.len().saturating_sub(LONGEST);
    file.seek(SeekFrom::Start(from))?;
    let mut held = Vec::new();
    file.take(LONGEST).read_to_end(&mut held)?;
    let held = String::from_utf8_lossy(&held);
    let ended = held.rsplit_once('\n').map_or("", |(ended, _)| ended);
    let begun = if from == 0 {
        ended
    } else {
        ended.split_once('\n').map_or("", |(_, begun)| begun)
    };
    let ran = begun
        .lines()
        .filter(|line| !line.contains(char::is_control));
    Ok((ran.map(str::to_owned).collect(), from == 0))
}

#[cfg(test)]
mod tests {
    use std::os::unix::fs::PermissionsExt;

    use super::super::tests::{letter, normal};
    use super::*;
    use crate::last::State;
    use crate::modes::Seek;
    use crate::pressed::{CONTROL, NONE, key, pressed};

    /// The file a window of the realm `home` keeps its lines in,
    /// under `state`.
    fn home(state: &State) -> Option<PathBuf> {
        state.last("home").beside("history")
    }

    /// What the file under `state` holds.
    fn written(state: &State) -> String {
        fs::read_to_string(home(state).expect("a file named")).expect("the file kept")
    }

    /// A history of the lines given, the oldest first.
    fn of(lines: &[&str]) -> History {
        let mut history = History::default();
        for line in lines {
            history.keep(line);
        }
        history
    }

    /// What each press in turn writes over a line typed as `typed`:
    /// `<` the one before and `>` the one after among those that
    /// begin as it does, `p` and `n` the same among every line.
    fn gone(history: &mut History, typed: &str, presses: &str) -> Vec<Option<String>> {
        let mut line = typed.to_owned();
        let press = |press: char| {
            let said = history.recall(&line, "<p".contains(press), "pn".contains(press));
            if let Some(said) = &said {
                line.clone_from(said);
            }
            said
        };
        presses.chars().map(press).collect()
    }

    fn lines(lines: &[&str]) -> Vec<Option<String>> {
        lines.iter().map(|line| Some((*line).to_owned())).collect()
    }

    #[test]
    fn the_lines_run_are_gone_back_through_from_the_newest_and_on_to_the_line_as_typed() {
        let mut history = of(&["b 2", "Sprout mend the gate", "b 3"]);
        assert_eq!(
            gone(&mut history, "", "<<<"),
            lines(&["b 3", "Sprout mend the gate", "b 2"])
        );
        assert!(history.recalling(), "a line written is being gone through");
        // Before the oldest there's none, and the line is left be.
        assert_eq!(gone(&mut history, "b 2", "<"), [None]);
        assert_eq!(
            gone(&mut history, "b 2", ">>>"),
            lines(&["Sprout mend the gate", "b 3", ""]),
            "past the newest is the line as he typed it"
        );
        assert_eq!(gone(&mut history, "", ">"), [None], "and nothing after it");
        history.ends();
        assert!(!history.recalling(), "any other key ends it");
    }

    #[test]
    fn up_and_down_keep_to_the_lines_that_begin_as_the_line_did() {
        let mut history = of(&["b 2", "Sprout mend the gate", "b 3", "bd 4"]);
        assert_eq!(gone(&mut history, "b ", "<<"), lines(&["b 3", "b 2"]));
        // What was typed is what they begin with, and not what's
        // written now: `b 2` begins none but itself.
        assert_eq!(gone(&mut history, "b 2", ">>"), lines(&["b 3", "b "]));
        history.ends();
        // Ctrl+P and Ctrl+N go through every one, whatever it begins
        // with, and to the line as typed after the newest.
        assert_eq!(
            gone(&mut history, "b ", "pp<nn"),
            lines(&["bd 4", "b 3", "b 2", "Sprout mend the gate", "b 3"])
        );
        assert_eq!(gone(&mut history, "b 3", "nn"), lines(&["bd 4", "b "]));
        history.ends();
        // Where none begins so, nothing is written and nothing is
        // being gone through: the next key starts from the line.
        assert_eq!(gone(&mut history, "q", "<>"), [None, None]);
        assert!(!history.recalling(), "nothing was written");
    }

    #[test]
    fn a_line_run_again_is_kept_once_as_the_newest_and_an_empty_one_not_at_all() {
        let mut history = of(&["b 2", "b 3", "", "b 2"]);
        assert_eq!(
            gone(&mut history, "", "<<<"),
            [lines(&["b 2", "b 3"]), vec![None]].concat()
        );
        // Keeping one ends the going through.
        history.keep("ls");
        assert!(!history.recalling(), "a line run is gone through no more");
        assert_eq!(gone(&mut history, "", "<"), lines(&["ls"]));
    }

    #[test]
    fn a_line_run_in_one_window_is_gone_back_to_in_the_realm_s_next_and_no_other_realm_s() {
        let state = State::of("history-kept");
        let mut history = History::kept(home(&state));
        assert_eq!(gone(&mut history, "", "<"), [None], "nothing was run yet");
        history.keep("b 2");
        history.keep("Sprout mend the gate");
        history.keep("b 2");
        history.keep("");
        // A line that holds an end of line is his while the window
        // lives and no line of the file's, which would read as two.
        history.keep("ls\nq");
        assert_eq!(gone(&mut history, "", "<"), lines(&["ls\nq"]));
        assert_eq!(written(&state), "b 2\nSprout mend the gate\nb 2\n");
        let file = home(&state).expect("a file named");
        let mode = fs::metadata(&file).expect("the file").permissions().mode();
        assert_eq!(mode & 0o777, 0o600, "others can read what he typed");
        // The next window has them as the last had: each once, the
        // one run again the newest.
        let mut next = History::kept(home(&state));
        assert_eq!(
            gone(&mut next, "", "<<<"),
            [lines(&["b 2", "Sprout mend the gate"]), vec![None]].concat()
        );
        assert_eq!(next.untold(), None, "a file read and written failed");
        let mut other = History::kept(state.last("work").beside("history"));
        assert_eq!(gone(&mut other, "", "<"), [None], "another realm's lines");
        let mut unnamed = History::kept(None);
        unnamed.keep("b 3");
        assert_eq!(gone(&mut unnamed, "", "<"), lines(&["b 3"]));
        assert_eq!(written(&state), "b 2\nSprout mend the gate\nb 2\n");
    }

    #[test]
    fn the_file_is_cut_back_to_the_lines_kept_once_it_holds_twice_as_many() {
        let state = State::of("history-cut");
        let file = home(&state).expect("a file named");
        // The lines `b FIRST` to `b LAST`, as a file holds them.
        let ran = |first: usize, last: usize| {
            let lines: Vec<_> = (first..=last).map(|nth| format!("b {nth}")).collect();
            lines.join("\n") + "\n"
        };
        fs::create_dir_all(file.parent().expect("its folder")).expect("the folder");
        // Twice as many is left as it is, and a last line that
        // doesn't end, which another window is writing, is no line.
        let twice = format!("{}Sprout mend the", ran(1, 2 * KEPT));
        fs::write(&file, &twice).expect("the file");
        let mut history = History::kept(Some(file.clone()));
        assert_eq!(written(&state), twice, "it was cut back early");
        let newest = format!("b {}", 2 * KEPT);
        assert_eq!(gone(&mut history, "", "<"), [Some(newest)]);
        // One more and it holds the newest kept, for him alone.
        fs::write(&file, ran(0, 2 * KEPT)).expect("the file");
        let mut history = History::kept(Some(file.clone()));
        assert_eq!(written(&state), ran(KEPT + 1, 2 * KEPT));
        let mode = fs::metadata(&file).expect("the file").permissions().mode();
        assert_eq!(mode & 0o777, 0o600, "others can read what he typed");
        assert_eq!(
            gone(&mut history, "", "<"),
            [Some(format!("b {}", 2 * KEPT))]
        );
        let left: Vec<_> = fs::read_dir(file.parent().expect("its folder"))
            .expect("the folder kept in")
            .map(|entry| entry.expect("an entry").file_name())
            .collect();
        assert_eq!(left, ["home"], "nothing written beside the file is left");
        assert_eq!(history.untold(), None, "a file cut back failed");
    }

    #[test]
    fn no_more_of_a_file_is_read_than_its_end_and_the_line_that_cuts_is_none() {
        let state = State::of("history-long");
        let file = home(&state).expect("a file named");
        fs::create_dir_all(file.parent().expect("its folder")).expect("the folder");
        let long = usize::try_from(LONGEST).expect("a few bytes");
        let filled = format!("{}\nb 2\nb 3\n", "x".repeat(long));
        fs::write(&file, filled).expect("the file");
        let mut history = History::kept(Some(file));
        assert_eq!(
            gone(&mut history, "", "<<<"),
            [lines(&["b 3", "b 2"]), vec![None]].concat(),
            "the end of a line that was cut is no line he ran"
        );
        assert_eq!(written(&state), "b 2\nb 3\n", "it wasn't cut back");
    }

    #[test]
    fn a_file_that_can_t_be_read_or_written_says_why_once_and_the_lines_are_still_his() {
        // There is no file as the window opens, which is nothing
        // run yet, and a folder where it goes by the first line run.
        let state = State::of("history-barred");
        let file = home(&state).expect("a file named");
        let mut history = History::kept(Some(file.clone()));
        assert_eq!(history.untold(), None, "a file never written failed");
        fs::create_dir_all(&file).expect("a folder where the file goes");
        history.keep("b 2");
        let why = history.untold().expect("why it wasn't written");
        let begins = format!(
            "the command line's history at {} wasn't written: ",
            file.display()
        );
        assert!(why.starts_with(&begins), "{why:?} doesn't say what failed");
        history.keep("b 3");
        assert_eq!(history.untold(), None, "it was said twice");
        assert_eq!(gone(&mut history, "", "<<"), lines(&["b 3", "b 2"]));
        // The file is a folder: it opens and can't be read.
        let state = State::of("history-folder");
        let file = home(&state).expect("a file named");
        fs::create_dir_all(&file).expect("a folder where the file goes");
        let mut history = History::kept(Some(file));
        let why = history.untold().expect("why it wasn't read");
        assert!(why.contains(" wasn't read: "), "{why:?} doesn't say so");
        history.keep("b 2");
        assert_eq!(history.untold(), None, "a second failure was said");
    }

    #[test]
    fn what_is_laid_where_the_lines_are_written_is_written_through_by_nothing() {
        let state = State::of("history-laid");
        let file = home(&state).expect("a file named");
        let folder = file.parent().expect("its folder").to_owned();
        fs::create_dir_all(&folder).expect("the folder");
        // A link where the file goes, to a file of something else's
        // choosing with more lines than are left be: it's neither
        // read, which would cut it back to a file anything reads in
        // the link's place, nor written by a line he runs.
        let chosen = state.0.join("chosen");
        let hidden = "as it was\n".repeat(2 * KEPT + 1);
        fs::write(&chosen, &hidden).expect("the file chosen");
        std::os::unix::fs::symlink(&chosen, &file).expect("a link to it");
        let mut history = History::kept(Some(file.clone()));
        let why = history.untold().expect("why it wasn't read");
        assert!(why.contains(" wasn't read: "), "{why:?} doesn't say so");
        assert_eq!(gone(&mut history, "", "<"), [None], "it read a link");
        history.keep("b 2");
        let read = |path: &Path| fs::read_to_string(path).expect("a file there");
        assert_eq!(read(&chosen), hidden, "his line went through a link");
        let link = fs::symlink_metadata(&file).expect("what's at the file");
        assert!(link.is_symlink(), "what the link names was copied there");
        fs::write(&chosen, "as it was\n").expect("the file chosen");
        // A file with more lines than are left be, some of them no
        // window's: one that steers a terminal, and one with a tab.
        fs::remove_file(&file).expect("the link");
        let laid: Vec<_> = (0..=2 * KEPT).map(|nth| format!("b {nth}")).collect();
        let laid = format!("{}\n\u{1b}[2Jq\nb\t9\n", laid.join("\n"));
        fs::write(&file, laid).expect("the file");
        // And a link under the name it's written beside by, as
        // something that guessed the window's number would lay.
        let beside = folder.join(format!("home.{}", std::process::id()));
        std::os::unix::fs::symlink(&chosen, &beside).expect("a link beside it");
        let mut history = History::kept(Some(file.clone()));
        assert_eq!(history.untold(), None, "cutting it back failed");
        assert_eq!(
            read(&chosen),
            "as it was\n",
            "the lines went through a link"
        );
        let newest = format!("b {}", 2 * KEPT);
        assert_eq!(gone(&mut history, "", "<"), [Some(newest)]);
        let kept = read(&file);
        assert_eq!(kept.lines().count(), KEPT, "it wasn't cut back");
        let steers = kept.lines().any(|line| line.contains(char::is_control));
        assert!(!steers, "a line that steers is kept");
        let left: Vec<_> = fs::read_dir(&folder)
            .expect("the folder kept in")
            .map(|entry| entry.expect("an entry").file_name())
            .collect();
        assert_eq!(left, ["home"], "the link beside the file is left");
    }

    #[test]
    fn a_pipe_laid_where_the_file_goes_is_neither_waited_on_nor_read() {
        let state = State::of("history-pipe");
        let file = home(&state).expect("a file named");
        fs::create_dir_all(file.parent().expect("its folder")).expect("the folder");
        let made = std::process::Command::new("mkfifo").arg(&file).status();
        assert!(made.is_ok_and(|made| made.success()), "no pipe was made");
        // Opened as a file is, either would wait for the pipe's
        // other end, and no window would open.
        let mut history = History::kept(Some(file));
        let why = history.untold().expect("why it wasn't read");
        assert!(why.ends_with(" wasn't read: no plain file"), "{why:?}");
        history.keep("b 2");
        assert_eq!(gone(&mut history, "", "<"), lines(&["b 2"]));
    }

    /// Seeks each pattern in turn on a search line that `opens`, and
    /// keeps it with Return.
    fn seeks(modes: &mut Modes, opens: char, patterns: &[&str]) {
        for pattern in patterns {
            let typed: Vec<_> = pattern.chars().map(letter).collect();
            pressed(modes, &[letter(opens)]);
            pressed(modes, &typed);
            pressed(modes, &[key(KeyCode::Enter, NONE)]);
        }
    }

    /// What each key in turn sought on the search line, and what
    /// the line then reads: none where the key sought nothing.
    fn tried(modes: &mut Modes, keys: &[(KeyCode, KeyModifiers)]) -> Vec<Option<String>> {
        let tried = |(code, held): &(KeyCode, KeyModifiers)| {
            let did = pressed(modes, &[key(*code, *held)]);
            let Mode::Search { typed, back } = &modes.mode else {
                panic!("the key left the search line");
            };
            let (said, back) = (typed.clone(), *back);
            match did.as_slice() {
                [] => None,
                [Does::Seek(Seek::Tries { .. })] => {
                    assert_eq!(did, [Does::Seek(Seek::Tries { said, back })]);
                    Some(typed.clone())
                }
                other => panic!("a key that recalls did {other:?}"),
            }
        };
        keys.iter().map(tried).collect()
    }

    #[test]
    fn what_he_sought_is_gone_back_through_on_the_search_line_and_sought_as_it_s_written() {
        const UP: (KeyCode, KeyModifiers) = (KeyCode::Up, NONE);
        const DOWN: (KeyCode, KeyModifiers) = (KeyCode::Down, NONE);
        const BEFORE: (KeyCode, KeyModifiers) = (KeyCode::Char('p'), CONTROL);
        const AFTER: (KeyCode, KeyModifiers) = (KeyCode::Char('n'), CONTROL);
        let mut modes = normal();
        // Sought either way, a pattern is one he sought: `/` and `?`
        // go back through the same ones, as his editor's do.
        seeks(&mut modes, '/', &["gate", "mend"]);
        seeks(&mut modes, '?', &["gone", "gate"]);
        // A line he ran is none he sought, nor the other way.
        pressed(&mut modes, &[letter(':'), letter('q'), letter('x')]);
        pressed(&mut modes, &[key(KeyCode::Enter, NONE)]);
        pressed(&mut modes, &[letter(':'), key(KeyCode::Up, NONE)]);
        assert_eq!(modes.mode, Mode::Command("qx".to_owned()));
        pressed(&mut modes, &[key(KeyCode::Esc, NONE), letter('?')]);
        assert_eq!(
            tried(&mut modes, &[UP, UP, UP, UP, DOWN]),
            [
                lines(&["gate", "gone", "mend"]),
                vec![None],
                lines(&["gone"])
            ]
            .concat(),
            "sought again, a pattern is the newest, once"
        );
        // The pattern on a line he leaves is kept as the newest, as
        // his editor keeps it, and Up and Down keep to those that
        // begin as what he typed.
        pressed(&mut modes, &[key(KeyCode::Esc, NONE), letter('/')]);
        pressed(&mut modes, &[letter('g')]);
        assert_eq!(
            tried(&mut modes, &[UP, UP, UP, DOWN, DOWN]),
            [lines(&["gone", "gate"]), vec![None], lines(&["gone", "g"])].concat()
        );
        // Ctrl+P and Ctrl+N go through every one.
        assert_eq!(
            tried(&mut modes, &[BEFORE, BEFORE, BEFORE, AFTER]),
            lines(&["gone", "gate", "mend", "gate"])
        );
        // A key typed takes the line as it reads: the next goes
        // from there, and Return keeps what it reads.
        pressed(&mut modes, &[letter('s')]);
        assert_eq!(tried(&mut modes, &[UP]), [None], "none begins so");
        let kept = pressed(&mut modes, &[key(KeyCode::Enter, NONE)]);
        let (said, back) = ("gates".to_owned(), false);
        assert_eq!(kept, [Does::Seek(Seek::Keeps { said, back })]);
        pressed(&mut modes, &[letter('/')]);
        assert_eq!(tried(&mut modes, &[UP]), lines(&["gates"]));
        // Ctrl+C leaves the line as Escape does, its pattern kept.
        pressed(&mut modes, &[key(KeyCode::Esc, NONE), letter('/')]);
        pressed(&mut modes, &[letter('x'), key(KeyCode::Char('c'), CONTROL)]);
        assert_eq!(modes.mode, Mode::Normal);
        pressed(&mut modes, &[letter('/')]);
        assert_eq!(tried(&mut modes, &[UP, UP]), lines(&["x", "gates"]));
        // Those gone back through begin as the line does up to its
        // caret, as in his editor, and one written has the caret at
        // its end.
        pressed(&mut modes, &[key(KeyCode::Esc, NONE), letter('/')]);
        let keys = [letter('g'), letter('z'), key(KeyCode::Left, NONE)];
        pressed(&mut modes, &keys);
        assert_eq!(tried(&mut modes, &[UP]), lines(&["gates"]));
        assert_eq!(modes.caret(), 5, "the caret isn't at the pattern's end");
    }

    #[test]
    fn a_word_a_key_sought_is_the_newest_he_sought_and_written_where_they_are_kept() {
        const UP: (KeyCode, KeyModifiers) = (KeyCode::Up, NONE);
        let state = State::of("history-sought-by-key");
        let file = state.last("home").beside("sought");
        let mut modes = normal();
        modes.takes_up_lines(None, file.clone());
        seeks(&mut modes, '/', &["room"]);
        // As his editor writes the word `*` sought, its ends marked.
        modes.sought_by_key(r"\<gate\>");
        pressed(&mut modes, &[letter('/')]);
        assert_eq!(tried(&mut modes, &[UP]), lines(&[r"\<gate\>"]));
        // Sought by the key again it is the newest still, once.
        pressed(&mut modes, &[key(KeyCode::Esc, NONE)]);
        seeks(&mut modes, '?', &["mend"]);
        modes.sought_by_key(r"\<gate\>");
        pressed(&mut modes, &[letter('?')]);
        assert_eq!(
            tried(&mut modes, &[UP, UP, UP, UP]),
            [lines(&[r"\<gate\>", "mend", "room"]), vec![None]].concat()
        );
        let kept = fs::read_to_string(file.expect("a file named")).expect("the file kept");
        assert_eq!(kept, "room\n\\<gate\\>\nmend\n\\<gate\\>\n");
    }

    /// Runs `line` on the command line, typed after its colon as
    /// given.
    fn runs(modes: &mut Modes, line: &str) {
        let typed: Vec<_> = format!(":{line}").chars().map(letter).collect();
        pressed(modes, &typed);
        pressed(modes, &[key(KeyCode::Enter, NONE)]);
    }

    /// The lines Up writes on the command line, the newest first,
    /// until there's none before.
    fn back_through(modes: &mut Modes) -> Vec<String> {
        pressed(modes, &[letter(':')]);
        let mut lines: Vec<String> = Vec::new();
        loop {
            pressed(modes, &[key(KeyCode::Up, NONE)]);
            match &modes.mode {
                Mode::Command(typed) if lines.last() != Some(typed) && !typed.is_empty() => {
                    lines.push(typed.clone());
                }
                _ => break,
            }
        }
        // An empty line left is no line kept.
        let leaves = [key(KeyCode::Char('u'), CONTROL), key(KeyCode::Esc, NONE)];
        pressed(modes, &leaves);
        lines
    }

    #[test]
    fn a_line_begun_with_a_space_is_his_while_the_window_lives_and_written_to_no_file() {
        let state = State::of("history-aside");
        let files = || (home(&state), state.last("home").beside("searches"));
        let mut modes = normal();
        let (ran, sought) = files();
        modes.takes_up_lines(ran, sought);
        runs(&mut modes, "b 9");
        runs(&mut modes, " nonesuch token");
        assert_eq!(written(&state), "b 9\n", "a line kept out was written");
        // A sprout so typed goes on to a line that names its place,
        // which is kept out as the one typed was.
        runs(&mut modes, " Sprout mend the gate");
        assert!(modes.asks_where("mend the gate"), "Normal at rest is asked");
        let place: Vec<_> = "~/src/reef".chars().map(letter).collect();
        pressed(&mut modes, &place);
        pressed(&mut modes, &[key(KeyCode::Enter, NONE)]);
        assert_eq!(written(&state), "b 9\n", "what it went on to was written");
        assert_eq!(
            back_through(&mut modes),
            [
                "Sprout ++in=~/src/reef mend the gate",
                "Sprout mend the gate",
                "nonesuch token",
                "b 9"
            ],
            "they are his to go back to in the window he typed them in"
        );
        // One of them gone back to and run with no space, or left,
        // is the line he kept out still.
        let up = key(KeyCode::Up, NONE);
        pressed(
            &mut modes,
            &[letter(':'), up.clone(), up.clone(), up.clone()],
        );
        assert_eq!(modes.mode, Mode::Command("nonesuch token".to_owned()));
        pressed(&mut modes, &[key(KeyCode::Enter, NONE)]);
        pressed(&mut modes, &[letter(':'), up.clone(), up.clone()]);
        pressed(&mut modes, &[key(KeyCode::Esc, NONE)]);
        assert_eq!(written(&state), "b 9\n", "a line kept out was written");
        // A line typed and left is kept as one run is, by Escape
        // and by Ctrl+C, and the newest run again is written once.
        pressed(&mut modes, &[letter(':'), letter('b'), letter('4')]);
        pressed(&mut modes, &[key(KeyCode::Esc, NONE)]);
        pressed(&mut modes, &[letter(':'), letter('b'), letter('5')]);
        pressed(&mut modes, &[key(KeyCode::Char('c'), CONTROL)]);
        assert_eq!(modes.mode, Mode::Normal);
        runs(&mut modes, "b 2 ");
        pressed(&mut modes, &[letter(':'), up, key(KeyCode::Enter, NONE)]);
        assert_eq!(written(&state), "b 9\nb4\nb5\nb 2\n");
        let mut next = normal();
        let (ran, sought) = files();
        next.takes_up_lines(ran, sought);
        assert_eq!(back_through(&mut next), ["b 2", "b5", "b4", "b 9"]);
    }

    #[test]
    fn what_he_sought_is_kept_for_the_realm_s_next_window_in_a_file_of_its_own() {
        let state = State::of("history-sought");
        let files = || (home(&state), state.last("home").beside("searches"));
        let mut modes = normal();
        let (ran, sought) = files();
        modes.takes_up_lines(ran, sought);
        seeks(&mut modes, '/', &["the gate", ""]);
        pressed(&mut modes, &[letter(':'), letter('l'), letter('s')]);
        pressed(&mut modes, &[key(KeyCode::Enter, NONE)]);
        let (ran, sought) = files();
        let held = |file: Option<PathBuf>| fs::read_to_string(file.expect("a file named"));
        assert_eq!(held(sought).expect("what he sought"), "the gate\n");
        assert_eq!(held(ran).expect("what he ran"), "ls\n");
        let mut next = normal();
        let (ran, sought) = files();
        next.takes_up_lines(ran, sought);
        pressed(&mut next, &[letter('?')]);
        assert_eq!(
            tried(&mut next, &[(KeyCode::Up, NONE), (KeyCode::Up, NONE)]),
            [Some("the gate".to_owned()), None]
        );
        assert_eq!(next.unkept(), None, "a file read and written failed");
        // Its file failing is said of the search line, after any
        // failing of the command line's.
        let state = State::of("history-unsought");
        let sought = state.last("home").beside("searches").expect("a file");
        fs::create_dir_all(&sought).expect("a folder where the file goes");
        let mut modes = normal();
        modes.takes_up_lines(home(&state), Some(sought.clone()));
        let why = modes.unkept().expect("why it wasn't read");
        let begins = format!(
            "the search line's history at {} wasn't read: ",
            sought.display()
        );
        assert!(why.starts_with(&begins), "{why:?} doesn't say which");
        assert_eq!(modes.unkept(), None, "it was said twice");
    }

    #[test]
    fn no_more_lines_are_kept_than_he_d_go_back_through() {
        let mut history = History::default();
        for nth in 0..=KEPT {
            history.keep(&format!("b {nth}"));
        }
        let all = gone(&mut history, "", &"<".repeat(KEPT + 1));
        assert_eq!(all[0], Some(format!("b {KEPT}")), "the newest is kept");
        assert_eq!(
            all[KEPT - 1],
            Some("b 1".to_owned()),
            "the oldest but one too"
        );
        assert_eq!(all[KEPT], None, "the oldest was let go");
    }
}
