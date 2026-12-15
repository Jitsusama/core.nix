//! What the window told him, kept so `:messages` reads it back, as
//! the same command reads his editor's back (Joel, 2026-12-11: "we
//! will want to add messages support or some such to portal to keep
//! memory of feedback messages"). A note stands on the row under
//! the bar only until the row says its next thing, and he has no
//! memory of what it said a minute ago.
//!
//! Each note is kept as it is first drawn, where the journal is
//! told of it, with when that was and the cell it was said over.
//! They are held here, and nothing is asked of the node. A window
//! closed takes them with it, as his editor does, and the journal
//! still has each.
//!
//! `:messages` shows them as a page in the cell's place, as a
//! record is shown (`recording`): the program that writes a record
//! is run on them, on a screen every key that moves over a cell's
//! moves over, so he can scroll them, search them and copy from
//! them. They are handed to it in a file his account alone reads,
//! in his login's runtime folder, which the program removes once
//! it has read it: as the program's words they were read by every
//! account on the machine. His editor lists them over its command
//! line until a key is pressed; here they are a page, left as a
//! record is, since a list that a key takes away can't be searched.
//! The page is the notes as they stood when it was asked for, as
//! his editor's list is, and asking again reads them anew. The cell
//! under it is sent nothing typed over it. `:messages clear`
//! forgets them, as it does there, and a count before either is
//! the newest so many, shown or kept, as it is there.

use std::collections::VecDeque;
use std::ffi::OsString;
use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Instant, SystemTime, UNIX_EPOCH};

use terminal_kit::layout::cut;

use super::Window;
use super::recording::Whose;
use crate::folders;
use crate::record::Notes;

/// How many files of notes this program has handed over, so each
/// is at a name no other is at, whichever window of it asks.
static HANDED: AtomicU64 = AtomicU64::new(0);

/// The most notes kept, the newest: more than a day of his has
/// said, and few enough that a page of them is written at once.
const KEPT: usize = 500;

/// The most squares of a note that are kept: as many as the longest
/// the window writes, a node's refusal passed on.
const SAID: usize = 240;

/// The most squares of a cell's name a note is kept with, as a note
/// that names a cell is cut.
const NAMED: usize = 24;

/// What parts the two halves of a note, as the row parts them.
const PARTED: &str = " \u{b7} ";

/// What the row under the bar says of the page while it says
/// nothing else: what it is, and what goes back.
const SAYS: [&str; 2] = ["messages", ":q goes back"];

/// The notes the window has told him, the oldest first.
#[derive(Default)]
pub(super) struct Messages {
    /// Each as the program is given it: when it was said, in
    /// seconds since 1970 began, over which cell, and what.
    told: VecDeque<[String; 3]>,
    /// The note the row said as the last frame was drawn, which a
    /// frame that says it still doesn't say again.
    last: Option<Vec<String>>,
    /// The file the notes were last handed over in, until it is
    /// known to be gone.
    pub(super) handed: Option<PathBuf>,
}

impl Drop for Messages {
    /// A page's program that ended before it read its file left it
    /// there, and it isn't left past the window.
    fn drop(&mut self) {
        self.unhands();
    }
}

impl Messages {
    /// Keeps the `note` a frame said, drawn over the cell `named`,
    /// where the frame before didn't say it.
    fn drawn(&mut self, named: &str, note: Option<&[String]>, now: SystemTime) {
        if note == self.last.as_deref() {
            return;
        }
        self.last = note.map(<[String]>::to_vec);
        let said = note.unwrap_or_default().join(PARTED);
        if said.is_empty() {
            return;
        }
        let since = now.duration_since(UNIX_EPOCH).unwrap_or_default();
        if self.told.len() == KEPT {
            self.told.pop_front();
        }
        let when = since.as_secs().to_string();
        self.told
            .push_back([when, cut(named, NAMED), cut(&said, SAID)]);
    }

    /// The notes as the page's program reads them, three words to a
    /// note: every one, or the `newest` so many where a count came
    /// before `:messages`, as his editor lists that many.
    pub(super) fn words(&self, newest: Option<u32>) -> impl Iterator<Item = String> + '_ {
        let older = newest.map_or(0, |newest| self.older(newest));
        self.told.iter().skip(older).flatten().cloned()
    }

    /// How many of the notes are older than the `newest` so many.
    fn older(&self, newest: u32) -> usize {
        let newest = usize::try_from(newest).unwrap_or(usize::MAX);
        self.told.len().saturating_sub(newest)
    }

    /// Forgets the notes: every one, or all but the `newest` so
    /// many where a count came before `:messages clear`, as his
    /// editor keeps that many.
    fn forgets(&mut self, newest: Option<u32>) {
        let older = newest.map_or(self.told.len(), |newest| self.older(newest));
        self.told.drain(..older);
    }

    /// Hands the notes over in a new file under `folder`, every one
    /// or the `newest` so many, and says which. The file handed
    /// over before is taken away first, if its program left it.
    fn hands(&mut self, folder: &Path, newest: Option<u32>) -> io::Result<&Path> {
        self.unhands();
        let count = HANDED.fetch_add(1, Ordering::Relaxed);
        let named = format!("portal-notes-{}-{count}", std::process::id());
        let file = folder.join(named);
        // What an ended portal of this number left at the name is
        // no file of this window's, and the new one is made only
        // where nothing is.
        let _ = fs::remove_file(&file);
        Notes::hand(self.words(newest), &file)?;
        Ok(self.handed.insert(file))
    }

    /// Takes away the file last handed over, where it is there
    /// still.
    fn unhands(&mut self) {
        if let Some(file) = self.handed.take() {
            let _ = fs::remove_file(file);
        }
    }
}

/// The folder the notes are handed over in: his login's runtime
/// folder as `runtime` names it, which is his alone and gone at
/// his logout, and where none is named the one for temporary
/// files, which is his alone on a Mac. Anywhere else the file is
/// still read by his account alone, though every account sees its
/// name. A runtime folder named by no whole path is none: it
/// would lay the notes under the folder portal was typed in,
/// which nothing clears.
fn folder(runtime: Option<OsString>) -> PathBuf {
    let runtime = folders::named(runtime).filter(|folder| folder.is_absolute());
    runtime.unwrap_or_else(std::env::temp_dir)
}

impl<Out: Write> Window<Out> {
    /// Keeps what the row under the bar says in the frame drawn
    /// now. What it says of a page shown while it has no news is
    /// no note of anything that happened, and isn't kept. The cell
    /// is said by its name, or by its address where it has none.
    pub(super) fn tells(&mut self) {
        let note = self.modes.note.as_deref();
        let news = note.filter(|note| self.record_says() != Some(note));
        let cell = &self.cell;
        let named = if cell.name.is_empty() {
            &cell.address
        } else {
            &cell.name
        };
        self.recorded.told.drawn(named, news, SystemTime::now());
        // A key typed into a cell takes a note only once it has
        // stood a while from this frame, the first he could read it
        // in (modes.rs).
        self.modes.drawn(Instant::now());
    }

    /// Hears that his terminal took the frame last drawn, or how
    /// writing it failed: what that frame drew is before him from
    /// now, a selection the screen ended among it (modes/selecting/
    /// went.rs).
    pub(super) fn took(&mut self, wrote: io::Result<()>) -> io::Result<()> {
        self.modes.took(Instant::now());
        wrote
    }

    /// Shows what the window told him as a page in the place of the
    /// cell shown, or of the record over it, or forgets it all
    /// where that is what `:messages clear` asked. A count before
    /// either makes it the `newest` so many that are shown, or
    /// that are kept.
    pub(super) fn messages(&mut self, clear: bool, newest: Option<u32>) {
        if clear {
            self.recorded.told.forgets(newest);
            return;
        }
        let runtime = std::env::var_os("XDG_RUNTIME_DIR");
        let told = &mut self.recorded.told;
        let handed = told.hands(&folder(runtime), newest).and_then(|file| {
            let unnamed =
                || io::Error::other("the folder for its notes has a name that is no text");
            file.to_str().map(str::to_owned).ok_or_else(unnamed)
        });
        let shown = handed.and_then(|file| {
            let program = self.recorded.program.iter().cloned();
            let words: Vec<String> = program.chain(["--notes".to_owned(), file]).collect();
            self.covers(&words, SAYS, Whose::TheWindow, "", "messages")
        });
        if let Err(why) = shown {
            // No program reads the file now, so it isn't left.
            self.recorded.told.unhands();
            self.modes
                .stand(&["couldn't show the messages", &why.to_string()]);
        }
    }
}

#[cfg(test)]
mod tests {
    use std::os::unix::fs::PermissionsExt;
    use std::time::Duration;

    use super::*;
    use crate::last::State;

    fn note(parts: &[&str]) -> Vec<String> {
        parts.iter().map(|part| (*part).to_owned()).collect()
    }

    fn at(seconds: u64) -> SystemTime {
        UNIX_EPOCH + Duration::from_secs(seconds)
    }

    #[test]
    fn a_note_is_kept_once_with_when_it_was_said_and_the_cell_it_was_said_over() {
        let mut told = Messages::default();
        let gate = "the gate";
        let unknown = note(&["no command foo", ":q closes"]);
        told.drawn(gate, None, at(5));
        told.drawn(gate, Some(&unknown), at(60));
        // A frame that says it still says nothing new.
        told.drawn(gate, Some(&unknown), at(61));
        told.drawn(gate, None, at(62));
        // Said again once the row had let it go, it is news again.
        told.drawn("WALK02", Some(&unknown), at(90));
        let said = "no command foo \u{b7} :q closes";
        let words = ["60", "the gate", said, "90", "WALK02", said];
        assert_eq!(told.words(None).collect::<Vec<_>>(), words);
    }

    #[test]
    fn a_count_shows_the_newest_so_many_notes_and_keeps_them_where_the_rest_are_forgotten() {
        let mut told = Messages::default();
        for (seconds, said) in [(1, "one"), (2, "two"), (3, "three")] {
            told.drawn("the gate", Some(&note(&[said])), at(seconds));
        }
        let said = |told: &Messages, newest| {
            let words: Vec<String> = told.words(newest).collect();
            words
                .chunks(3)
                .map(|note| note[2].clone())
                .collect::<Vec<_>>()
        };
        // As `:2messages` listed the two newest of three in Neovim
        // 0.12.6, and a count past them listed every one.
        assert_eq!(said(&told, Some(2)), ["two", "three"], "the newest two");
        assert_eq!(said(&told, Some(1)), ["three"], "the newest");
        assert_eq!(
            said(&told, Some(9)),
            ["one", "two", "three"],
            "nine of three"
        );
        assert_eq!(said(&told, Some(u32::MAX)).len(), 3, "more than any holds");
        assert_eq!(said(&told, None), ["one", "two", "three"], "no count");
        // Showing some forgets none.
        assert_eq!(told.told.len(), 3, "a count shown forgot a note");
        // As `:2messages clear` kept the two newest there.
        told.forgets(Some(9));
        assert_eq!(said(&told, None), ["one", "two", "three"], "nine kept");
        told.forgets(Some(2));
        assert_eq!(said(&told, None), ["two", "three"], "two kept");
        told.forgets(None);
        assert_eq!(said(&told, None), [""; 0], "none kept");
    }

    #[test]
    fn the_notes_are_handed_over_in_a_file_his_account_alone_reads_and_none_is_left() {
        let state = State::of("notes-handed");
        fs::create_dir_all(&state.0).expect("a folder is made");
        let mut told = Messages::default();
        told.drawn("the gate", Some(&note(&["no command foo"])), at(60));
        let first = told
            .hands(&state.0, None)
            .expect("they're handed over")
            .to_owned();
        let read = fs::metadata(&first)
            .expect("the file is there")
            .permissions();
        assert_eq!(read.mode() & 0o777, 0o600, "who may read it");
        let words = fs::read(&first).expect("it is read");
        assert_eq!(words, b"60\0the gate\0no command foo\0");
        // Handed over again they are at another name, and the file
        // a program never read isn't left beside it.
        let second = told
            .hands(&state.0, None)
            .expect("they're handed over")
            .to_owned();
        assert_ne!(first, second, "two pages were named one file");
        assert!(!first.exists(), "the file before was left");
        // Nor is the last left past the window.
        drop(told);
        assert!(!second.exists(), "a file was left past the window");
    }

    #[test]
    fn the_notes_go_in_his_runtime_folder_only_where_it_is_named_whole() {
        let named = |runtime: &str| folder(Some(OsString::from(runtime)));
        assert_eq!(named("/run/user/1000"), Path::new("/run/user/1000"));
        // One named by no whole path is under wherever portal was
        // typed, and one named by nothing is that very folder.
        for unnamed in [Some("run/user/1000"), Some("."), Some(""), None] {
            let runtime = unnamed.map(OsString::from);
            assert_eq!(folder(runtime), std::env::temp_dir(), "{unnamed:?}");
        }
    }

    #[test]
    fn notes_that_can_t_be_handed_over_name_no_file() {
        let state = State::of("notes-unhanded");
        let mut told = Messages::default();
        let nowhere = told.hands(&state.0, None).map(Path::to_owned);
        assert!(nowhere.is_err(), "handed over in no folder: {nowhere:?}");
        assert_eq!(told.handed, None, "a file that was never made is kept");
    }

    #[test]
    fn the_newest_notes_are_kept_and_each_is_cut_to_what_a_row_reads() {
        let mut told = Messages::default();
        let gate = "a name ".repeat(9);
        for count in 0..=KEPT {
            let said = note(&[&format!("note {count}")]);
            told.drawn(&gate, Some(&said), at(1));
        }
        assert_eq!(told.told.len(), KEPT);
        assert_eq!(told.told[0][2], "note 1", "the oldest wasn't let go");
        assert!(told.told[0][1].chars().count() <= NAMED, "a name uncut");
        told.drawn(&gate, Some(&note(&[&"word ".repeat(200)])), at(2));
        let last = &told.told[KEPT - 1][2];
        assert!(last.chars().count() <= SAID, "a note uncut: {last}");
    }
}
