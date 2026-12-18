//! portal-record [--socket PATH] [--keeps ROWS] SESSION
//! portal-record --notes FILE
//!
//! Writes one session's record to the terminal it runs on, as a page:
//! what Joel typed, what the model wrote and each tool it called,
//! from the talk's first word (`portal::record`), and goes on writing
//! as the session's log grows, until its terminal goes. Of a
//! session a node follows it writes too each line the model has
//! ended of the message it is writing, before the log holds the
//! message (`portal::record::talk::Writing`).
//!
//! The portal runs it for `:Record`, on a pseudo-terminal of the
//! window's own in the place of the cell shown, as it runs the words
//! that join a cell: so the record lies on a screen the window's
//! Normal keys already move over, search and copy from. Nothing here
//! reads a key or changes how its terminal takes one: the window
//! sends a record's screen none. It is no command of Joel's to type,
//! though typed in a terminal it writes the same page there, until
//! it's interrupted.
//!
//! A session's talk is read as the window's own buffer of a
//! session reads it (`portal::record::talk::Talk`): from its log
//! on this machine, or, where it has none here, from the node at
//! the socket named, which says the entries of a session on any
//! machine it can read them from. Either way a terminal is
//! written the talk's newest stretch first, which is the page at
//! once, and then all of it in that page's place the once, when
//! the talk's first word is read (Joel, 2026-12-11: "more recent
//! first is what I would want"). A pipe is written the whole
//! alone: nothing there is taken back.
//!
//! While the node hasn't said a word of a talk the terminal reads
//! that the node is asked. Where the node gives none, the
//! terminal reads that the record can't be read and why, the
//! node's words whole, and that stands until the terminal goes:
//! a page that ended took its reason off his screen with it, and
//! the window had one row to say it in (Joel, 2026-12-11: "My
//! screen flashed and other than that nothing changed"). The
//! node is asked again under it, after a second and then each
//! time twice as long, up to a minute: a link that was down as
//! he opened the record, or a node that was restarting, gives it
//! a little later, and a page that stayed refused would have him
//! close and open it to find out. Into a pipe what the node said
//! is written as it said it, on a line by itself, and the program
//! ends as not found.
//!
//! A node may answer and say none of a talk: the machine that ran
//! the session looks for its log and, finding none, says so by
//! saying nothing. That is no page, and an empty screen said
//! nothing of why (a trial on a real node, 2026-12-14: three
//! minutes of no word), so it is said as a node's refusal is,
//! in the page's place on a terminal until the node says any, and
//! into a pipe as the line the program ends on. A node that
//! stops answering under those words is why from then, in its
//! own, until it answers again.
//!
//! Once a page stands, a node that stops answering never ends it:
//! what was read stays, and the node is asked on. Where it goes
//! on giving none of the talk before the page's first entry, the
//! page's first line says so and the page is written as it is,
//! with what it gains, until the node gives the rest.
//!
//! A screen keeps only so many rows once they've scrolled off it.
//! Told how many its own keeps, it writes a record longer than
//! that as its newest rows under a first row that says how many
//! came before (`portal::record::Shown`).
//!
//! What comes of a session's record it says to the journal of its
//! login, as the window says what it shows
//! (`portal::journal::Recorded`): the screen it writes to is read
//! by him alone, so how long a page took, and whether one from
//! another machine came newest first, could be read by nobody
//! after him.
//!
//! For `:messages` the portal runs it with `--notes` and a file
//! that holds the notes its line has told him, and it writes those
//! as a page in a session's place (`portal::record::Notes`), since
//! a page is what the window's keys move over. The file is the
//! window's, read by his account alone, and is removed here once
//! read: the notes are no words of this program's, which every
//! account on the machine could read. Into a pipe it writes them
//! and ends.

use std::io::{self, IsTerminal};
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Receiver, RecvTimeoutError};
use std::thread;
use std::time::Duration;

use crossterm::terminal::{BeginSynchronizedUpdate, EndSynchronizedUpdate};
use crossterm::{execute, queue};
use portal::journal::{self, Journal, Recorded};
use portal::record::talk::{Before, Said, Talk, Why, Writing};
use portal::record::{Inks, Notes, Page, Shown};
use portal::theme::Theme;
use signal_hook::consts::SIGWINCH;
use terminal_kit::layout::{Room, cut, one_line};
use terminal_kit::{Context, Exit, Failure, Help, flags, ink, local};

/// How often the log is read for what it gained: as often as the
/// eye tells one moment from the next, and a read that finds nothing
/// added is one look at the file's length.
const EVERY: Duration = Duration::from_millis(250);

/// The most squares of why a node gave no record that are written
/// into a pipe: more than any refusal of a node's own, and a line
/// something else may read whole.
const REFUSED: usize = 240;

/// What the terminal reads over why the node gave no record.
const UNREAD: &str = "this session's record can't be read from here";

/// What the terminal reads under why: nothing is his to do, and the
/// page takes the place of all of it once the node says a record.
const AGAIN: &str = "The node is asked again by and by, and the record is written here \
    once it says it.";

/// Why there is no page of a talk the node answered for and said
/// none of.
const NOTHING: &str = "the node says none of its talk: the machine that ran it holds no log \
    of it, or one with nothing to show yet";

/// How many times running a node may give none of the talk before
/// a page's first entry until the page says so and is written as
/// it is: a page that waited on all of its talk would be none
/// while a link is down. The talk's read asks for it again by
/// itself, so the page counts and keeps no clock.
const STALLED: u32 = 3;

/// What the terminal reads while the node is asked for a record and
/// has said none of it: a session on another machine may be half a
/// minute in answering, and an empty screen says nothing of why.
const ASKING: &str = "asking the node for this session's record";

/// The options it takes, for the refusal of one it doesn't.
const OPTIONS: [&str; 3] = ["--socket", "--keeps", "--notes"];

/// What `portal-record --help` says.
fn help() -> Help {
    Help::new(
        "portal-record",
        "writes a session's record as a page, and goes on as it grows",
    )
    .example(
        "portal-record 01a2455e-458e-70ed-9285-22950fc479d8",
        "what the portal runs for :Record, the session by its id",
    )
    .example(
        "portal-record --notes /run/user/1000/portal-notes-4242-0",
        "what the portal runs for :messages, the notes in a file of its own",
    )
    .argument("<session>", "the session's id, as its log's name ends")
    .option(
        "--socket PATH",
        "the node asked for a record with no log on this machine",
    )
    .option(
        "--keeps ROWS",
        "the rows its terminal keeps: a longer record is its newest, under how many came before",
    )
    .option(
        "--notes FILE",
        "writes the notes in FILE as a page in a session's place and removes it: three words a \
         note, each ended by a NUL, when it was said in seconds since 1970, the cell and what",
    )
    .exit(
        Exit::NotFound,
        "the session has no log on this machine, and no node gave its record, or the node \
         said none of its talk, as of a session only just begun: on a terminal the reason \
         stays as the page instead, and the node is asked again",
    )
    .exit(
        Exit::Failed,
        "its log or the file of notes couldn't be read",
    )
    .exit(
        Exit::Config,
        "nothing says where pi keeps its sessions' logs",
    )
}

/// The terminal the page is written to.
struct Screen<'context> {
    shown: Shown,
    inks: Inks,
    out: io::StdoutLock<'static>,
    context: &'context Context,
    /// Whether it was written nothing yet: what it is written next
    /// is under whatever stood there, and clears none of it.
    blank: bool,
    /// Set once the terminal's size has changed.
    resized: Arc<AtomicBool>,
    /// Why the node gave no record and how wide the terminal was,
    /// where that is what the terminal reads now.
    refused: Option<(String, usize)>,
}

impl Screen<'_> {
    fn wide(&self) -> Option<usize> {
        Room::of_stdout(&self.context.environment).cells()
    }

    /// Takes the terminal's width where its size changed, and says
    /// whether it did. One that changed its width is written the
    /// page again, its lines broken for the width it has now and
    /// each row's ground as wide. One that changed its height alone
    /// is left as it stands: nothing written was broken or painted
    /// for a height, and a page written again takes whoever was
    /// reading it from his lines until it is whole. With nothing to
    /// hear that by, the page stays as it was first written. Into a
    /// pipe nothing says a width, and a line stays whole.
    fn turned(&mut self) -> bool {
        let turned = self.resized.swap(false, Ordering::Relaxed);
        if turned {
            self.shown.to(self.wide());
        }
        turned
    }

    /// Writes what `page` gained, at the width the terminal has now.
    /// A page that is the first thing a terminal is written is one
    /// update of it, as a page written over what stood, the words
    /// that the node is asked too, is already (`Shown::write`): the
    /// window draws a screen as it is written, so a long record came
    /// down it from its first row to its last before he could read
    /// where the talk is (Joel, 2026-12-13: "Things still scroll
    /// from the top of the screen and scroll down when I go into
    /// :Record"). Into a pipe nothing draws, and nothing is added.
    fn write(&mut self, page: &Page) -> io::Result<()> {
        self.turned();
        self.refused = None;
        let at_once = std::mem::take(&mut self.blank) && self.wide().is_some();
        self.written(page, at_once)
    }

    /// Writes what `page` gained, as one update where `at_once`.
    fn written(&mut self, page: &Page, at_once: bool) -> io::Result<()> {
        if at_once {
            queue!(self.out, BeginSynchronizedUpdate)?;
        }
        self.shown.write(page, &self.inks, &mut self.out)?;
        if at_once {
            execute!(self.out, EndSynchronizedUpdate)?;
        }
        Ok(())
    }

    /// Says that the node is asked, until the page takes its place.
    fn asking(&mut self) -> io::Result<()> {
        self.blank = false;
        self.shown.waits(&[ASKING], &self.inks, &mut self.out)
    }

    /// Says in the page's place that there is no record and `why`,
    /// whole, and again at each width its terminal comes to have
    /// by the time it is next said. Says whether the terminal is
    /// one still. What it reads already is not written again: a
    /// node that refuses each ask in the same words would else
    /// have the screen cleared under him at every one.
    fn unread(&mut self, why: &str) -> bool {
        let Some(wide) = self.wide().filter(|_| self.out.is_terminal()) else {
            return false;
        };
        let reads = self.refused.as_ref();
        if reads.is_none_or(|(was, across)| was != why || *across != wide) {
            self.shown.to(Some(wide));
            let said = [UNREAD, "", why, "", AGAIN];
            if self.shown.waits(&said, &self.inks, &mut self.out).is_err() {
                return false;
            }
            self.refused = Some((why.to_owned(), wide));
        }
        true
    }

    /// Waits while the terminal is `wide` across, and says whether
    /// it is one still. Both are asked for rather than a signal
    /// waited on: a program may be started deaf to its holder's
    /// hang-up, and a terminal that is gone is read as eighty
    /// wide, or as wide as `COLUMNS` says, which its page may have
    /// been.
    fn stands(&self, wide: Option<usize>) -> bool {
        while self.out.is_terminal() {
            if self.wide() != wide {
                return true;
            }
            thread::sleep(EVERY);
        }
        false
    }
}

/// A session's talk as its page, read from its newest by the read
/// every reader of a talk shares (`portal::record::talk::Talk`).
struct Read {
    talk: Talk,
    heard: Receiver<Said>,
    page: Page,
    /// Whether the node says it, and no log on this machine.
    afar: bool,
    /// Whether the talk before the page's first entry is read
    /// still: each stretch of it is asked for as the one after it
    /// comes, and the page is written whole once none is.
    owed: bool,
    /// Whether the page's lines changed since it last said so.
    changed: bool,
    /// How many times running the node gave none of the talk
    /// before.
    failed: u32,
    /// Why the node stopped saying what the talk gains, as a line
    /// of a page is written, until it says so again.
    stopped: Option<String>,
}

impl Read {
    /// Starts reading the talk of `session`: as the node at
    /// `socket` says it where one is named, and else from its log
    /// under `folder`.
    fn of(socket: Option<&Path>, folder: &Path, session: &str) -> Self {
        let (says, heard) = mpsc::channel();
        let says = move |said| {
            // A page that has gone hears no more of its talk.
            let _ = says.send(said);
        };
        let session = session.to_owned();
        let talk = match socket {
            Some(socket) => Talk::afar(socket.to_owned(), session, says),
            None => Talk::here(folder.to_owned(), session, says),
        };
        Self {
            talk,
            heard,
            page: Page::default(),
            afar: socket.is_some(),
            owed: false,
            changed: false,
            failed: 0,
            stopped: None,
        }
    }

    /// Takes one thing the talk's read said, and asks for the
    /// stretch before one that has more before it. A node that
    /// gives none of a talk already begun ends no page: why is
    /// said to the journal by `says`, as is whether it follows
    /// the talk, and after enough tries at the talk before, the
    /// page says that couldn't be read.
    ///
    /// # Errors
    ///
    /// A log here can't be read on, which is said as why.
    fn takes(&mut self, said: Said, says: &mut Recorded) -> Result<(), Why> {
        let before = match &said {
            Said::Newest(stretch) => {
                self.stopped = None;
                Some(stretch.before)
            }
            Said::Earlier(stretch) => Some(stretch.before),
            // A page asks for no entry whole, and hears of none.
            Said::Gained(_) | Said::Whole(_) | Said::Withheld { .. } => None,
            Said::Writing(writing) => {
                says.writes(*writing != Writing::Gone);
                None
            }
            Said::Resumed => {
                self.stopped = None;
                None
            }
            Said::Followed(follows) => {
                says.follows(*follows);
                None
            }
            Said::Lacked(Why::Unread(why)) if self.afar => {
                says.refused(why);
                self.failed += 1;
                if self.stalled() {
                    self.changed |= self.page.stalled(true);
                }
                return Ok(());
            }
            Said::Stopped(Why::Unread(why)) if self.afar => {
                says.refused(why);
                self.stopped = Some(one_line(why).into_owned());
                return Ok(());
            }
            Said::Lacked(why) | Said::Stopped(why) => return Err(why.clone()),
        };
        self.changed |= self.page.says(said);
        if let Some(before) = before {
            self.failed = 0;
            self.owed = before == Before::More;
            if self.owed {
                self.talk.earlier();
            }
        }
        Ok(())
    }

    /// Whether the node answered and the page holds no line of
    /// what it said. One with talk before it read still, or
    /// missing, holds the line that says so.
    fn nothing(&self) -> bool {
        self.afar && self.page.lines().is_empty()
    }

    /// Whether the node has given none of the talk before often
    /// enough running that the page says so and is written as it
    /// is.
    fn stalled(&self) -> bool {
        self.failed >= STALLED
    }

    /// Whether the page is to be written now: once it changed, and
    /// not while the talk before it is read still, unless a node
    /// goes on giving none of that. A page written at each stretch
    /// would take whoever reads it from his lines at each, and
    /// into a pipe nothing written is taken back.
    fn settled(&mut self) -> bool {
        let written = !self.owed || self.stalled();
        written && std::mem::take(&mut self.changed)
    }

    /// Waits a moment on what the talk's read says next, takes
    /// it, and says whether the page is to be written again.
    ///
    /// # Errors
    ///
    /// A log here can't be read on, which is said as why.
    fn more(&mut self, says: &mut Recorded) -> Result<bool, Why> {
        if let Ok(said) = self.heard.recv_timeout(EVERY) {
            self.takes(said, says)?;
        }
        Ok(self.settled())
    }

    /// Says to the journal what stands of the record now its page
    /// is written: of what the page is, that a node gave its
    /// newest first, and that it is read whole, once it is.
    fn said(&self, says: &mut Recorded) {
        let of = match (self.afar, self.owed) {
            (true, _) => "what the node says of it",
            (false, true) => "the end of its log here",
            (false, false) => "its whole log here",
        };
        says.page(of);
        if !self.owed {
            says.whole();
        } else if self.afar {
            says.newest();
        }
    }
}

/// The read of `session` once its talk's newest stretch is said:
/// from its log under `folder`, and else as the node at `socket`
/// says it, where one is named. None where the terminal went
/// before that.
///
/// A node that gives none has said why, or why it couldn't be
/// asked is said for it, in one sentence. A terminal is written
/// it whole as the page, which stays while the node is asked
/// again, and none is given once the terminal goes. Into a pipe
/// it is written as it is, with nothing of the kit's around it,
/// and the program ends. Each refusal is said to the journal by
/// `says`.
fn begun(
    folder: &Path,
    session: &str,
    socket: Option<&Path>,
    screen: &mut Screen,
    says: &mut Recorded,
) -> Result<Option<Read>, Failure> {
    let mut read = Read::of(None, folder, session);
    let terminal = screen.wide().is_some();
    let mut refused: Option<String> = None;
    loop {
        match (read.heard.recv_timeout(EVERY), socket) {
            (Ok(Said::Stopped(Why::Absent)), Some(socket)) if !read.afar => {
                read = Read::of(Some(socket), folder, session);
                if screen.asking().is_err() {
                    return Ok(None);
                }
            }
            (Ok(Said::Stopped(Why::Unread(why))), _) if read.afar => {
                says.refused(&why);
                if !terminal {
                    let why = cut(&why, REFUSED);
                    eprintln!("{why}");
                    return Err(Failure::new(Exit::NotFound, why).said_already());
                }
                // The node may be passing on another machine's
                // words: they are written as a line of a page
                // is, printable and of one line.
                refused = Some(one_line(&why).into_owned());
            }
            (Ok(Said::Stopped(why) | Said::Lacked(why)), _) => {
                return Err(unread_here(folder, session, &why));
            }
            (Ok(said), _) => {
                let took = read.takes(said, says);
                took.map_err(|why| unread_here(folder, session, &why))?;
                return Ok(Some(read));
            }
            (Err(RecvTimeoutError::Timeout), _) => {}
            // A read ends before its page only where it broke.
            (Err(RecvTimeoutError::Disconnected), _) => {
                return Err(unread_here(folder, session, &Why::Absent));
            }
        }
        let stands = match &refused {
            Some(why) => screen.unread(why),
            None => !terminal || screen.out.is_terminal(),
        };
        if !stands {
            return Ok(None);
        }
    }
}

/// Why the session's log under `folder` wasn't read.
fn unread_here(folder: &Path, session: &str, why: &Why) -> Failure {
    match why {
        Why::Absent => {
            let nowhere = format!("no log of {session} is on this machine");
            let under = format!("its logs are looked for under {}", folder.display());
            Failure::new(Exit::NotFound, nowhere).because(under)
        }
        Why::Unread(why) => {
            let unread = format!("the log of {session} couldn't be read");
            Failure::new(Exit::Failed, unread).because(why.clone())
        }
    }
}

/// What the line asks a page of.
enum Of<'line> {
    /// A session, by its id.
    Session(&'line str),
    /// The notes the window's line told him.
    Told(Notes),
}

/// What the line asks for.
struct Asked<'line> {
    of: Of<'line>,
    /// The node's socket, where the line names one.
    socket: Option<PathBuf>,
    /// How many rows its terminal keeps, where the line says.
    keeps: Option<usize>,
}

/// What the line names: the session or the notes, the node's socket
/// and the rows its terminal keeps, each of the last two where it
/// names one.
///
/// # Errors
///
/// Asked wrongly, 64: an option it doesn't take, one with no value
/// or a value that is no count, notes that aren't three words each,
/// or neither one session nor notes. Failed, 1: a file of notes
/// that couldn't be read.
fn asked(args: &[String]) -> Result<Asked<'_>, Failure> {
    let wrongly = |how: &str| Failure::new(Exit::Usage, how).try_this("portal-record --help");
    let (mut sessions, mut socket, mut keeps) = (Vec::new(), None, None);
    let mut told = None;
    let mut args = args.iter();
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--socket" => {
                let path = args
                    .next()
                    .ok_or_else(|| wrongly("--socket takes a value"))?;
                socket = Some(PathBuf::from(path));
            }
            "--keeps" => {
                let rows = args.next().and_then(|rows| rows.parse().ok());
                keeps = Some(rows.ok_or_else(|| wrongly("--keeps takes a count of rows"))?);
            }
            "--notes" => {
                let file = args.next().ok_or_else(|| wrongly("--notes takes a file"))?;
                let threes = "--notes takes three words a note: when, the cell and what was said";
                let read = Notes::handed(Path::new(file)).map_err(|why| {
                    let unread = format!("the notes in {file} couldn't be read");
                    Failure::new(Exit::Failed, unread).because(why.to_string())
                })?;
                told = Some(read.ok_or_else(|| wrongly(threes))?);
            }
            option if option.starts_with('-') && option.len() > 1 => {
                return Err(flags::no_option("portal-record", option, &OPTIONS));
            }
            session => sessions.push(session),
        }
    }
    let of = match (told, sessions.as_slice()) {
        (Some(told), []) => Of::Told(told),
        (None, [session]) => Of::Session(session),
        _ => return Err(wrongly("it takes one session, by its id, or --notes")),
    };
    Ok(Asked { of, socket, keeps })
}

/// Writes the notes as a page, and again at each width its terminal
/// comes to have, until the terminal goes. Into a pipe, which says
/// no width and never changes one, it writes them and ends.
fn tells(told: &Notes, screen: &mut Screen) {
    let mut anew = false;
    loop {
        let wide = screen.wide();
        let written = told.write(wide, anew, &local::at, &screen.inks, &mut screen.out);
        if written.is_err() || wide.is_none() || !screen.stands(wide) {
            return;
        }
        anew = true;
    }
}

/// Writes the session's page and goes on writing what it gains.
/// It ends well only once its terminal takes no more, which is the
/// window letting it go.
fn shows(context: &Context) -> Result<(), Failure> {
    let Asked { of, socket, keeps } = asked(&context.args)?;
    let theme = Theme::read(ink::theme(&context.environment).as_ref(), &context.out);
    let resized = Arc::new(AtomicBool::new(false));
    let _ = signal_hook::flag::register(SIGWINCH, Arc::clone(&resized));
    let mut screen = Screen {
        shown: Shown::default(),
        inks: Inks::of(&theme),
        out: io::stdout().lock(),
        context,
        blank: true,
        resized,
        refused: None,
    };
    screen.shown.keeping(keeps);
    screen.shown.to(screen.wide());
    let session = match of {
        Of::Session(session) => session,
        Of::Told(told) => {
            tells(&told, &mut screen);
            return Ok(());
        }
    };
    let named = |name: &str| {
        let folder = std::env::var_os(name).filter(|folder| !folder.is_empty());
        folder.map(PathBuf::from)
    };
    let Some(folder) = portal::wrote::folder(named) else {
        let unsaid = "nothing says where pi keeps its sessions' logs";
        return Err(Failure::new(Exit::Config, unsaid).try_this("set HOME"));
    };
    let journal = Journal::login(std::env::var_os(journal::ELSEWHERE));
    let mut says = Recorded::asked(journal, session);
    let read = begun(&folder, session, socket.as_deref(), &mut screen, &mut says)?;
    let Some(mut read) = read else {
        return Ok(());
    };
    // A terminal is written the newest stretch before the talk
    // before it is read, and he reads where the talk is meanwhile.
    let mut gained = read.settled() || screen.wide().is_some();
    let mut none = false;
    loop {
        gained |= screen.turned();
        if read.nothing() {
            // No page is written of it, so none is told the journal,
            // and that there is none is told it the once: a node that
            // stops between says why each time, in its own words.
            if !std::mem::replace(&mut none, true) {
                says.refused(NOTHING);
            }
            if screen.wide().is_none() {
                eprintln!("{NOTHING}");
                return Err(Failure::new(Exit::NotFound, NOTHING).said_already());
            }
            // A node that has stopped since is why now, in its words.
            if !screen.unread(read.stopped.as_deref().unwrap_or(NOTHING)) {
                return Ok(());
            }
        } else {
            if gained && screen.write(&read.page).is_err() {
                return Ok(());
            }
            if gained || !read.owed {
                read.said(&mut says);
            }
        }
        // A log cut short under it is said anew by its read; one
        // that is gone, or can't be read, ends the page.
        let more = read.more(&mut says);
        gained = more.map_err(|why| unread_here(&folder, session, &why))?;
    }
}

fn main() -> ExitCode {
    terminal_kit::main(&help(), env!("CARGO_PKG_VERSION"), shows)
}
