//! portal-record SESSION
//!
//! Writes one session's record to the terminal it runs on, as a page:
//! what Joel typed, what the model wrote and each tool it called,
//! from the talk's first word (`portal::record`), and goes on writing
//! as the session's log grows, until its terminal goes.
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
//! It reads the log of a session on this machine alone. A session
//! whose log is elsewhere ends it as not found, which the window
//! says in its own words.

use std::io;
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread;
use std::time::Duration;

use portal::record::{Inks, Log, Shown};
use portal::theme::Theme;
use signal_hook::consts::SIGWINCH;
use terminal_kit::{Context, Exit, Failure, Help, ink};

/// How often the log is read for what it gained: as often as the
/// eye tells one moment from the next, and a read that finds nothing
/// added is one look at the file's length.
const EVERY: Duration = Duration::from_millis(250);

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
    .argument("<session>", "the session's id, as its log's name ends")
    .exit(Exit::NotFound, "the session has no log on this machine")
    .exit(Exit::Failed, "its log couldn't be read")
    .exit(
        Exit::Config,
        "nothing says where pi keeps its sessions' logs",
    )
}

/// The session's log read whole, from under `folder`.
fn read(folder: &Path, session: &str) -> Result<Log, Failure> {
    Log::of(folder, session).map_err(|why| {
        if why.kind() == io::ErrorKind::NotFound {
            let nowhere = format!("no log of {session} is on this machine");
            let under = format!("its logs are looked for under {}", folder.display());
            Failure::new(Exit::NotFound, nowhere).because(under)
        } else {
            let unread = format!("the log of {session} couldn't be read");
            Failure::new(Exit::Failed, unread).because(why.to_string())
        }
    })
}

/// Writes the session's page and goes on writing what it gains.
/// It ends well only once its terminal takes no more, which is the
/// window letting it go.
fn shows(context: &Context) -> Result<(), Failure> {
    let [session] = context.args.as_slice() else {
        let asked = "it takes one session, by its id";
        return Err(Failure::new(Exit::Usage, asked).try_this("portal-record --help"));
    };
    let named = |name: &str| {
        let folder = std::env::var_os(name).filter(|folder| !folder.is_empty());
        folder.map(PathBuf::from)
    };
    let Some(folder) = portal::wrote::folder(named) else {
        let unsaid = "nothing says where pi keeps its sessions' logs";
        return Err(Failure::new(Exit::Config, unsaid).try_this("set HOME"));
    };
    let theme = Theme::read(ink::theme(&context.environment).as_ref(), &context.out);
    let inks = Inks::of(&theme);
    let mut log = read(&folder, session)?;
    // A terminal that changes its width is written the page again,
    // each row's ground as wide as it is now. With nothing to hear
    // that by, the page stays as it was first written.
    let resized = Arc::new(AtomicBool::new(false));
    let _ = signal_hook::flag::register(SIGWINCH, Arc::clone(&resized));
    let mut out = io::stdout().lock();
    let mut shown = Shown::default();
    let mut gained = true;
    loop {
        if resized.swap(false, Ordering::Relaxed) {
            shown.anew();
            gained = true;
        }
        if gained && shown.write(log.page(), &inks, &mut out).is_err() {
            return Ok(());
        }
        thread::sleep(EVERY);
        gained = if let Ok(gained) = log.more() {
            gained
        } else {
            // A log cut short under it is read anew from its start.
            log = read(&folder, session)?;
            true
        };
    }
}

fn main() -> ExitCode {
    terminal_kit::main(&help(), env!("CARGO_PKG_VERSION"), shows)
}
