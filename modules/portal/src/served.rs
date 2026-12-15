//! The window as programs ask of it: one record of how it stands,
//! served over a socket of its own in the house's daemon interface
//! (docs/daemons.md), so the shell, a daemon that follows every
//! window and a page ask it as they ask any daemon, and none
//! learns a dialect (Joel, 2026-12-14: "extend ostiole so that it
//! has a strong interface for signaling shit in, highly
//! performant").
//!
//! The socket is `portal/windows/PID` under the login's runtime
//! folder, the name this portal's own process id, beside its door
//! (`door`), which stays as it is. The folder is the account's
//! alone and so is the socket; what lay at the name, left by a
//! process of that number that was killed, is taken away before it
//! is made, and the socket goes as the portal ends. No caller is
//! heard until the window takes shows, and as it ends by itself it
//! holds no record, which each watch of it is sent.
//!
//! It answers as the domain `ostiole-window` and holds one record,
//! of kind `window` under the key `window:PID`: its process, its
//! terminal's process where the terminal says one, the cell it
//! shows, the address of one it is opening, whether what he types
//! goes to the window or the cell, whether its terminal has the
//! focus, when a key, a press or a paste of his last reached it,
//! the addresses of its buffers and when it began. They are facts,
//! and none is a word the window draws. Many callers are answered
//! at once, each on a thread of its own, and a watch is told the
//! record as it changes (daemon-serve's `serve`).
//!
//! When he last touched it moves at every key, and a watch told a
//! line a key would wake whatever follows the window as fast as he
//! types. So it is said in milliseconds but only to the whole
//! second, and a window typed in tells its watches once a second
//! at the most. A window nothing of his has reached yet says when
//! it began: opening it was his.

use std::borrow::Cow;
use std::fmt;
use std::fs::{self, DirBuilder, Permissions};
use std::io;
use std::os::unix::fs::{DirBuilderExt, MetadataExt, PermissionsExt};
use std::os::unix::net::{UnixListener, UnixStream};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use daemon_serve::asks::Domain;
use daemon_serve::serve::{self, Shared};
use serde_json::{Value, json};
use who_asked::Asker;

use crate::door::{self, Outside};
use crate::journal::{self, Journal};

mod hung_up;
mod pace;
mod say;
mod show;

use hung_up::HungUp;
use pace::Pace;

/// Where the windows' sockets are, under the login's runtime folder.
const FOLDER: &str = "portal/windows";

/// The one kind of record a window holds.
const KIND: &str = "window";

/// The asks of a window's own, each answered on a thread of its
/// own: a show waits on the window, and so does a line to say.
const ASKS: &[&str] = &[show::ASK, say::ASK];

/// A window as those who ask it know it.
const DOMAIN: Domain = Domain {
    name: "ostiole-window",
    kinds: &[KIND],
    sole: &[],
    named_only: &[],
};

/// The cell a window shows, as its record says it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Shown<'a> {
    pub address: Cow<'a, str>,
    /// Its session's id.
    pub session: Cow<'a, str>,
    /// What it works on, as the list of cells names it.
    pub name: Cow<'a, str>,
    /// The machine its session runs on, where the window was told.
    pub machine: Option<Cow<'a, str>>,
}

/// How a window stands, as far as its record says: what the window
/// tells after each thing it hears, borrowed from what it holds so
/// that telling what stands as before costs it next to nothing.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Stood<'a> {
    /// The cell it shows, or none while it waits to open on one.
    pub shows: Option<Shown<'a>>,
    /// The address of a cell it was asked for and is opening.
    pub opening: Option<Cow<'a, str>>,
    /// Whether what he types goes to the cell and not the window.
    pub types_to_cell: bool,
    /// Whether its terminal has the focus, as the terminal last
    /// said. One begun in a terminal that never had it says it has
    /// until it is focused and left once (shows.rs), so two windows
    /// may both say so: it breaks a tie and names no one window.
    pub focused: bool,
    /// The addresses of its buffers, in the order of their numbers.
    pub buffers: Vec<Cow<'a, str>>,
}

impl Stood<'_> {
    /// The same, holding its own letters: what the record said last.
    fn kept(&self) -> Stood<'static> {
        let own = |said: &Cow<'_, str>| Cow::Owned(said.to_string());
        Stood {
            shows: self.shows.as_ref().map(|shown| Shown {
                address: own(&shown.address),
                session: own(&shown.session),
                name: own(&shown.name),
                machine: shown.machine.as_ref().map(own),
            }),
            opening: self.opening.as_ref().map(own),
            types_to_cell: self.types_to_cell,
            focused: self.focused,
            buffers: self.buffers.iter().map(own).collect(),
        }
    }
}

/// This window's record and the socket it is served at, there
/// until the portal ends.
#[derive(Default)]
pub struct Served {
    /// The socket, or none where none could be made: the portal
    /// runs all the same, and nothing asks how it stands.
    socket: Option<PathBuf>,
    /// What answers those who ask, while there is a socket.
    shared: Option<Arc<Shared>>,
    /// Its terminal's process, where the terminal says one.
    terminal: Option<u32>,
    /// When it began, in milliseconds since 1970.
    since: u64,
    /// The second a key, a press or a paste of his last reached it
    /// in, in milliseconds since 1970.
    touched: u64,
    /// How the record last said the window stands, and the second
    /// it said he last touched it in.
    told: Option<(Stood<'static>, u64)>,
    /// Where the socket says what the window draws no line for: a
    /// caller hung up on, and a show refused for who asked it.
    journal: Arc<Journal>,
    /// How often it says each of those, which a program can cause
    /// as fast as it asks.
    pace: Arc<Pace>,
}

impl fmt::Debug for Served {
    /// Where it is served: what answers there says nothing of itself.
    fn fmt(&self, said: &mut fmt::Formatter<'_>) -> fmt::Result {
        let served = &mut said.debug_struct("Served");
        served.field("socket", &self.socket).finish_non_exhaustive()
    }
}

/// A window's record at its socket before any caller is heard.
/// The socket is made, so a caller can come, and each that does
/// waits in the socket's own queue until the window takes shows:
/// none is answered by a window that doesn't yet know the one ask
/// of its own. Taking shows is the one way on from here, so no
/// window is served that hears a caller and takes none.
#[derive(Debug, Default)]
pub struct Bound {
    /// The record, and where it will be served.
    served: Served,
    /// What callers come to, or none where no socket could be made.
    listener: Option<UnixListener>,
}

impl Served {
    /// Makes this window's socket under the login's runtime
    /// `folder` and its record, as one on no cell yet in the
    /// `terminal` of that process. No caller is heard until what
    /// is given takes shows. Nothing is made where the login names
    /// no runtime folder, or the sockets' folder isn't the
    /// account's own.
    ///
    /// Where a socket is made and this process carries a name of a
    /// pi session's, the journal is told so once, here: a login
    /// whose environment took those names has every show refused,
    /// and this is the one sign of it a window can read.
    #[must_use]
    pub fn open(folder: Option<&Path>, terminal: Option<u32>) -> Bound {
        let journal = Journal::login(std::env::var_os(journal::ELSEWHERE));
        let bound = Self::journalled(folder, terminal, journal);
        let carried = |mark: &&str| std::env::var_os(mark).is_some();
        let mark = who_asked::A_SESSION_S.into_iter().find(carried);
        if let (Some(_), Some(mark)) = (&bound.served.shared, mark) {
            bound.served.journal.carries(mark);
        }
        bound
    }

    /// Makes it as [`Served::open`] does and journals nowhere, for
    /// a case elsewhere in the crate: a session runs these cases
    /// as often as a builder does, and its process carries what
    /// a session's command does, so a case that opened one as a
    /// window does would write a window's warning into the
    /// person's own journal.
    #[cfg(test)]
    pub(crate) fn silent(folder: Option<&Path>, terminal: Option<u32>) -> Bound {
        Self::journalled(folder, terminal, Journal::default())
    }

    /// Makes it as [`Served::open`] does, what the socket says of
    /// itself said to `journal`.
    fn journalled(folder: Option<&Path>, terminal: Option<u32>, journal: Journal) -> Bound {
        let bound = folder.and_then(|folder| bound(&folder.join(FOLDER)).ok());
        let Some((listener, socket)) = bound else {
            return Bound::default();
        };
        // No ask is a window's own yet: each is the interface's.
        let shared = Shared::new(DOMAIN, Box::new(|_| None));
        let journal = Arc::new(journal);
        let pace = Arc::new(Pace::default());
        // Its standard error is the terminal the window draws on.
        shared.hear_hang_ups(HungUp::to(Arc::clone(&journal), Arc::clone(&pace)));
        let since = milliseconds(SystemTime::now());
        let mut served = Self {
            socket: Some(socket),
            shared: Some(Arc::clone(&shared)),
            terminal,
            since,
            touched: second_of(since),
            told: None,
            journal,
            pace,
        };
        // Its record stands before any caller is heard, so none
        // lists a window and is answered no record.
        served.tell(&Stood::default());
        Bound {
            served,
            listener: Some(listener),
        }
    }
}

impl Bound {
    /// Has the record say, before any caller is heard, that the
    /// window is opening the cell its portal was begun on, where
    /// `named` is an address as a door takes one, in capitals as a
    /// node says one: it shows nothing of that cell yet, and may
    /// wait for it. A name of one plain word reads as an address
    /// and is said so too; begun on any other, or on none, it
    /// says none.
    #[must_use]
    pub fn begun_on(mut self, named: Option<&str>) -> Self {
        if let Some(address) = named.filter(|named| door::names_a_cell(named)) {
            let opening = Some(Cow::Owned(address.to_ascii_uppercase()));
            let stood = Stood {
                opening,
                ..Stood::default()
            };
            self.served.tell(&stood);
        }
        self
    }

    /// Hears callers from here on, and takes a show and a line to
    /// say among what they ask: each cell asked for there by his
    /// own press, and each line a program of his asks it to say,
    /// is said to `tell`, which is the window's to answer as it
    /// answers its door's. One asked by a pi session's command, or
    /// by a process that can't be read, is refused, and the window
    /// is told nothing of it.
    #[must_use]
    pub fn taking(self, tell: impl Fn(Outside) + Send + Sync + 'static) -> Served {
        self.taking_by(tell, who_asked::asker, door::PATIENCE)
    }

    /// Hears callers as [`Bound::taking`] does where a show and a
    /// line to say go two ways: each show to `shows`, as the door
    /// says its own, and each line to `lines`.
    #[must_use]
    pub fn taking_each(
        self,
        shows: impl Fn(door::Asked) + Send + Sync + 'static,
        lines: impl Fn(door::Line) + Send + Sync + 'static,
    ) -> Served {
        self.taking(move |asked| match asked {
            Outside::Show(asked) => shows(asked),
            Outside::Say(line) => lines(line),
        })
    }

    /// Takes a show as [`Bound::taking`] does, who asked each read
    /// by `whose` and the window given `patience` to say what came
    /// of it. Both are handed in here and set by nothing a program
    /// that runs can reach, no name in its environment, file or
    /// word of an ask: the window hands the one reading every show
    /// is read by and the wait its door gives it, and a case hands
    /// an asker standing in, since a session runs these cases as
    /// often as a builder does and the case's own process then
    /// carries what a session's command does, and a wait it can sit
    /// out.
    fn taking_by(
        self,
        tell: impl Fn(Outside) + Send + Sync + 'static,
        whose: fn(&UnixStream) -> Asker,
        patience: Duration,
    ) -> Served {
        let Self { served, listener } = self;
        if let (Some(shared), Some(listener)) = (&served.shared, listener) {
            let window = show::Window {
                terminal: served.terminal,
                patience,
            };
            shared.slow(ASKS);
            let journal = Arc::clone(&served.journal);
            let pace = Arc::clone(&served.pace);
            // Those it holds unanswered, whichever caller asked each,
            // and the lines it took of late, counted apart.
            let held = show::Held::default();
            let rate = say::Rate::default();
            let answer = move |said: &Value, caller: &UnixStream| {
                let by = whose(caller);
                let now = Instant::now();
                let line = said["ask"] == say::ASK;
                // Before anything it asked for is read: a session's
                // ask learns nothing of what the window holds.
                if let Some(why) = &by.refused {
                    return Some(if line {
                        say::refused(&journal, &pace, &by, why, now)
                    } else {
                        show::refused(&journal, &pace, said, &by, why, now)
                    });
                }
                let by = by.caller.map(|caller| caller.process);
                if line {
                    let often = || say::turned_away(&journal, &pace, by, now);
                    let patience = window.patience;
                    return Some(say::answer(said, by, now, patience, &rate, &tell, &often));
                }
                // A window with no room says so in its journal too.
                let full = |cell: &str| {
                    show::turned_away(&journal, &pace, cell, by, Instant::now());
                };
                Some(show::answer(said, by, window, &held, &tell, &full))
            };
            shared.peered(ASKS, Box::new(answer));
            // Only now: a caller heard sooner would be answered by
            // a window that knew no show.
            serve::accept(Arc::clone(shared), listener);
        }
        served
    }
}

impl Served {
    /// Takes that a key, a press or a paste of his reached the
    /// window at `at`, which the record says once it is next told.
    pub fn touched(&mut self, at: SystemTime) {
        self.touched = second_of(milliseconds(at));
    }

    /// Has the record say the window stands as `stood`, telling
    /// each watch where that, or the second he last touched it in,
    /// is not as the record said last.
    pub fn tell(&mut self, stood: &Stood<'_>) {
        let Some(shared) = &self.shared else {
            return;
        };
        let said = self.told.as_ref();
        if said.is_some_and(|(was, at)| was == stood && *at == self.touched) {
            return;
        }
        shared.change(vec![self.record(stood)], json!({}));
        self.told = Some((stood.kept(), self.touched));
    }

    /// The record of a window that stands as `stood`.
    fn record(&self, stood: &Stood<'_>) -> Value {
        let process = std::process::id();
        let shows = stood.shows.as_ref().map(|shown| {
            json!({"address": shown.address, "session": shown.session,
                "name": shown.name, "machine": shown.machine})
        });
        let typing = if stood.types_to_cell {
            "cell"
        } else {
            "window"
        };
        json!({
            "key": format!("{KIND}:{process}"), "kind": KIND, "process": process,
            "terminal": self.terminal, "shows": shows, "opening": stood.opening,
            "typing": typing, "focused": stood.focused, "touched": self.touched,
            "buffers": stood.buffers, "since": self.since,
        })
    }
}

impl Drop for Served {
    fn drop(&mut self) {
        // What it held back is counted by the next line of its kind,
        // which a window that ends never says: it says how many.
        let unsaid = self.pace.unsaid();
        if unsaid > 0 {
            self.journal.unsaid(unsaid);
        }
        // What answers a caller it already heard outlives the
        // window by as long as the process takes to end: it holds
        // no record from here, and each watch is sent so. A watch
        // may not have read it before the process ends: it learns
        // the window is gone at its socket (the contract page).
        if let Some(shared) = &self.shared {
            shared.change(Vec::new(), json!({}));
        }
        if let Some(socket) = self.socket.take() {
            // One that can't be removed names a process that whoever
            // follows the folder finds gone.
            let _ = fs::remove_file(socket);
        }
    }
}

/// An instant in milliseconds since 1970: nought for one before it.
fn milliseconds(at: SystemTime) -> u64 {
    let since = at.duration_since(UNIX_EPOCH).unwrap_or_default();
    u64::try_from(since.as_millis()).unwrap_or(u64::MAX)
}

/// The whole second a time in milliseconds is in, in milliseconds.
const fn second_of(milliseconds: u64) -> u64 {
    milliseconds - milliseconds % 1000
}

/// Binds this portal's socket in the windows' `folder`, with whose
/// each is held to what the door's are (`door`): the folder made
/// for the account alone and refused where what is found there is a
/// link or another account's, and the socket the account's alone,
/// over whatever a killed process of this number left at its name.
fn bound(folder: &Path) -> io::Result<(UnixListener, PathBuf)> {
    let alone = Permissions::from_mode(0o700);
    let mut made = DirBuilder::new();
    made.recursive(true).mode(alone.mode()).create(folder)?;
    let found = fs::symlink_metadata(folder)?;
    // SAFETY: it reads this process's own account and changes nothing.
    let account = unsafe { libc::geteuid() };
    if found.uid() != account || !found.is_dir() {
        let whose = "the windows' folder isn't this account's own";
        return Err(io::Error::other(whose));
    }
    fs::set_permissions(folder, alone)?;
    let socket = folder.join(std::process::id().to_string());
    // Nothing listens at a name a killed process left.
    let _ = fs::remove_file(&socket);
    let listener = UnixListener::bind(&socket)?;
    fs::set_permissions(&socket, Permissions::from_mode(0o600))?;
    Ok((listener, socket))
}

/// The process a terminal says it is, as kitty gives every program
/// in it (`KITTY_PID`): figures alone, and none where it says none.
#[must_use]
pub fn terminal(said: Option<String>) -> Option<u32> {
    let said = said.filter(|said| said.bytes().all(|figure| figure.is_ascii_digit()))?;
    said.parse().ok()
}

#[cfg(test)]
mod tests;
