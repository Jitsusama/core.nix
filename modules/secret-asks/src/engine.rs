//! What every daemon that answers asks shares, whatever it may release
//! and wherever its yes comes from: the asks folder watched, each ask it
//! may serve held as a row, a yes and a no answered, the value read and
//! the command run on a yes, and each ask's answer written beside it.
//!
//! What may be released, how the value is read, and the command it runs
//! in are the [`Releaser`]'s, so the experiment's daemon (daemon.rs) and
//! the passwords daemon differ there alone.
//!
//! A yes is refused unless the ask still waits, the session is unlocked,
//! the ask and its tree read as the digest the yes carries says, and the
//! line was on screen long enough to read. A yes that finds its ask may
//! no longer be served ends it there, its asker told why, where one
//! refused for the screen or the line, or whose mark can't be left
//! or file can't be read, leaves it waiting. The ask is read before
//! the asks are held, and its asker writes the folder, so it could
//! write another there in that while, seen by a look of the folder
//! or not. So its file is read once more with the asks held: a yes
//! that finds it other than it read touches nothing and is told the
//! ask changed; one that finds it the same takes what it read as how
//! the ask stands now, and goes on only where that is the ask held
//! and the line its digest is of (two councils, 2026-12-13). Where
//! grants are made ([`Engine::with_grants`]), a yes also lets the same
//! ask from any tree of its repository run for a week (grant.rs),
//! each released at once, without a row. A yes taken leaves a mark
//! beside the ask until it's answered, so an ask a restart cut off
//! while it ran is ended rather than released twice.
//!
//! An answer says one of five states, which an asker reads by name:
//! `ran`, with what came of the command; `sealed`, with the value
//! sealed to the session that asked, for a command that runs on its
//! machine; `failed`, after a yes and with nothing run or sealed,
//! where the value wasn't read, the command couldn't be made or run,
//! the value couldn't be sealed, or the ask may no longer be served;
//! `refused`, by
//! Joel's own no, which says so, or else unseen, before any line
//! reached him; and `ended`, unanswered in its ten minutes or cut off
//! by a restart. So an ask found unservable at its yes is answered
//! `failed` where it is the one a line showed: answered `refused`,
//! its session was told he saw nothing of an ask he had said yes to.
//! Where its file was written over with what no line showed, it is
//! answered `refused`, as a look answers such a file (three councils,
//! 2026-12-13). A file that can't be read at a yes shows neither,
//! so that yes answers nothing. All that ends or runs an ask goes
//! by a yes's two readings of its file where they are alike. Unlike,
//! the yes touches nothing: where both read the file it is told the
//! ask changed, and where either couldn't, that its file can't be
//! read, the journal told which reading that was and why, with a
//! locked screen said before either. So the ask's ten minutes
//! outrank readings that are alike, and those alone: a yes past
//! them ends the ask held and takes its file away, read or not, as
//! the tidy does, and where they are unlike it is the tidy that
//! ends it (three councils, 2026-12-13).
//!
//! An asker writes the asks' folder, so each path the engine opens
//! there may hold what its asker left: a pipe, a link, a folder, a
//! socket. None is opened as any file is. An ask's file is opened
//! without waiting and unfollowed, and only a plain file read; its
//! mark and the name its answer is written under are made anew or
//! not at all.
//!
//! Each line it says to the journal goes through one door (told.rs),
//! which holds it to one line, since a line names what an ask's file
//! says and that is its asker's to write.
//!
//! An ask from another machine has no tree here, so no yes to it lasts
//! and none standing covers it: each is put to Joel, and only by a
//! releaser that runs it kept from this machine's home
//! ([`Releaser::keeps_apart`]); any other has it refused unseen.
//!
//! One that names its tree there and the key of the session that asked
//! runs on that machine instead, and nothing of it runs here: its line
//! says the machine and the tree, and its yes reads the value and
//! answers it sealed to that key (seal.rs), in a fifth state, `sealed`.
//! Its tree is another machine's, so nothing is read of it here, and
//! only a releaser that lets a value leave this machine so
//! ([`Releaser::seals`]) is asked; any other has it refused unseen.
//!
//! Long because what's read before the asks lock is taken, what's done
//! under it, and what's checked again once it's let go are one ordering,
//! which reads true only when it's seen whole.

use std::collections::BTreeMap;
use std::io::{Read, Write};
use std::os::unix::fs::{OpenOptionsExt, PermissionsExt};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::mpsc::{self, Sender};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use daemon_serve::asks::error;
use inotify::{Inotify, WatchMask};
use serde_json::{Value, json};

use crate::ask::{self, Ask};
use crate::forge::Forge;
use crate::grant::{self, Grants};
use crate::mask::{MOST_BYTES, masked};
use crate::reading::{self, Outcome};
// What a daemon decides of its own lives beside the engine, named here
// still so each daemon reaches it where it always has.
pub use crate::releaser::{Releaser, Secret, Unread};
use crate::row::{self, Held, STAYS_MS, State};
use crate::seal;
use crate::shut::Shut;
use crate::told;
use crate::tree::{self, Checkout, Tree};
use crate::words::Words;

/// The most an ask's file may hold, so a huge one is no ask.
const MOST_ASK_BYTES: u64 = 64 * 1024;
/// How often a running command is looked at for having ended, since a
/// child's end can't be waited on with a time limit in std.
const LOOKS_EVERY: Duration = Duration::from_millis(20);
/// How long the daemon leaves before it looks again while the asks'
/// folder can't be listed or an answer is owed, and the least it
/// leaves between two tries of an answer owed. Nothing in the folder
/// moves as such a fault clears (descriptors freed, a folder moved
/// back where it stood), so no watch wakes a look for it. Five
/// seconds is soon beside an ask's ten minutes, and a listing that
/// seldom costs nothing a machine notices for as long as a fault
/// stands. A folder taken away and made anew is another matter: the
/// watch was on the one that went, and nothing here lays it again.
pub const LOOKS_AGAIN_MS: i64 = 5_000;
/// The least time a line must have been on screen for a yes to it to be
/// a yes to what it said.
pub const LEAST_SHOWN_MS: i64 = 500;
/// What an agent is told of a release from a repository's own checkout,
/// whose packed refs and top stay read-only, so it can tag but not
/// commit (ISXEG8, 14 November); its row says the same to Joel.
const TAGS_ONLY: &str =
    "Commits: can't from here, only tags. Ask again from a worktree (pi's work tool) to commit.";
/// What an agent is told of a release from a tree whose `.git` no
/// worktree vouches for, whose history is never opened.
const NO_HISTORY: &str = "Commits: can't from here, nor tags, since its .git is a link or names \
     a worktree that doesn't name it back. Ask again from a worktree (pi's work tool).";

/// How a release came to nothing, as the journal is told of it. A
/// value unread carries no why, so its line can't say one: a
/// releaser's why for it may be its manager's own words, which the
/// manager keeps out of every log, since an answer of its may carry a
/// secret.
enum Came<'a> {
    /// Its value wasn't read, for the fault of the machine's own its
    /// releaser names in fixed words, where it names one.
    Unread(Option<&'static str>),
    /// Its command couldn't be made or run, with the releaser's why.
    Unrun(&'a str),
}

/// The level and words of the journal's line for a release of the ask
/// `id` names that came to nothing, for whoever keeps the machine: his
/// row's words are fixed and the answer is the session's, so a fault
/// of the machine's own was said nowhere he reads. A command that
/// couldn't be made or run is that fault, said with why at warning,
/// and so is a value unread for a fault its releaser names, as a
/// manager that stopped is. A value unread for none is an everyday
/// end, as a manager's prompt left alone is, said at notice with no
/// why: written whole at warning it put a manager's own words in the
/// journal and counted against the machine's day (a council,
/// 2026-12-13). A release a grant made (`granted`) had no yes of its
/// own and is said so.
fn journalled(id: &str, granted: bool, came: &Came) -> (u8, String) {
    let after = if granted {
        "after a grant released it"
    } else {
        "after its yes"
    };
    match came {
        Came::Unread(None) => (5, format!("{id} failed {after}: {UNREAD}")),
        Came::Unread(Some(fault)) => (
            4,
            format!("{id} failed {after}: its value wasn't read: {fault}"),
        ),
        Came::Unrun(why) => (4, format!("{id} failed {after}: {why}")),
    }
}

/// What a yes came to, where it came to something.
enum Done {
    /// Its command ran: its exit, none where it was stopped, its output
    /// masked, and whether that was cut.
    Ran {
        exit: Option<i32>,
        output: String,
        cut: bool,
    },
    /// Its value was sealed to the session that asked, as its answer
    /// carries it, and nothing ran here.
    Sealed(String),
}

/// What an agent is told of what a release can't write of its history,
/// where its tree is kept as `checkout` says.
fn uncommitting(checkout: &Checkout) -> Option<&'static str> {
    match checkout {
        Checkout::Own { .. } => Some(TAGS_ONLY),
        Checkout::Unvouched { .. } => Some(NO_HISTORY),
        Checkout::None | Checkout::Worktree { .. } => None,
    }
}
/// Why an ask from another machine is refused by a releaser that would
/// run it in this machine's home.
const NOT_KEPT_APART: &str = "asked on another machine, which this doesn't run for";
/// Why an ask whose command runs on the machine it was asked on is
/// refused by a releaser that lets no value leave this machine.
const NOT_SEALED: &str = "asked on another machine to run there, which this seals no value for";
/// What his row says of a yes whose value couldn't be sealed, the why
/// left to the session's answer as a withheld ask's is.
const UNSEALED: &str =
    "its value couldn't be sealed for that machine, so nothing was sent; the session is told why";
/// What his row says of a yes to an ask that may no longer be served:
/// what came of his yes alone, since the why is the session's to act on
/// and its answer carries it.
const WITHHELD: &str =
    "it may no longer be released, so nothing was released; the session is told why";
/// What his row says of a yes whose command couldn't be made or run,
/// the why left to the session's answer as a withheld ask's is.
const UNRUN: &str = "its command couldn't be run, so nothing was released; the session is told why";
/// What the journal says of a release whose value couldn't be read
/// for no fault its releaser names, in place of why. It names nowhere
/// to read the why: the ask's answer and its row are gone in minutes,
/// and neither is the machine's keeper's to read.
const UNREAD: &str = "its value wasn't read, by no fault of the machine's that its releaser \
     names; why is kept from the journal";
/// What an agent is told of a release a grant made, with no row.
const GRANTED: &str = "Released by a standing grant from Joel's yes to this same ask, without \
     asking him again; he can revoke it in Asks.";
/// The most of a command's output kept to be masked: twice what an answer
/// carries, so a value printed where the answer is cut is still masked.
const MOST_READ_BYTES: usize = 2 * MOST_BYTES;
/// How long output is waited for once its command has ended, since
/// something it started may hold the pipe open long after.
const OUTPUT_LINGERS: Duration = Duration::from_secs(1);

/// Milliseconds since 1970.
pub fn now_ms() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |since| {
            i64::try_from(since.as_millis()).unwrap_or(i64::MAX)
        })
}

/// Writes a file whole, 0600, by a name of its own renamed into place, so
/// no reader ever sees half of it.
///
/// Whoever else writes the folder may have left something under that
/// name. Opened as any file is written, a pipe there held the writer
/// until something read it, and a link had the words written to the
/// file it led to and was then put in place itself. So what stands
/// there is taken away, which follows nothing and waits for nothing,
/// and the file is made anew or not at all; where it can't be put in
/// place it isn't left behind (a council, 2026-12-13).
///
/// # Errors
///
/// Where the folder can't be made or the file written.
pub fn write_whole(path: &Path, said: &Value) -> std::io::Result<()> {
    let folder = path.parent().unwrap_or(Path::new("."));
    std::fs::create_dir_all(folder)?;
    std::fs::set_permissions(folder, std::fs::Permissions::from_mode(0o700))?;
    let writing = writing_of(path);
    // Nothing stands there but what a writer cut off, or another,
    // left. A folder isn't taken away as a file is, so an empty one
    // is taken away as a folder; one that holds something stays,
    // and fails the making.
    if std::fs::remove_file(&writing).is_err() {
        let _ = std::fs::remove_dir(&writing);
    }
    let written = std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .mode(0o600)
        .open(&writing)
        .and_then(|mut file| {
            file.write_all(said.to_string().as_bytes())?;
            file.sync_all()
        })
        .and_then(|()| std::fs::rename(&writing, path));
    if written.is_err() {
        // What was made is this writer's own; what couldn't be made
        // stands as it stood.
        let _ = std::fs::remove_file(&writing);
    }
    written
}

/// Where the file at `path` is written before it is put in place.
fn writing_of(path: &Path) -> PathBuf {
    let name = path
        .file_name()
        .map(|name| name.to_string_lossy().into_owned());
    path.with_file_name(format!(".{}.writing", name.unwrap_or_default()))
}

/// The folder that stands where the file at `path` is put, or
/// where it is written from, which fails the writing of it whole
/// (`write_whole`), where one does. Read from what stands rather
/// than from why the writing failed: a file where the file's own
/// folder should be fails in the same words as a folder where the
/// file should be.
fn folder_in_the_way(path: &Path) -> Option<PathBuf> {
    let is_folder = |at: &PathBuf| std::fs::symlink_metadata(at).is_ok_and(|it| it.is_dir());
    [path.to_path_buf(), writing_of(path)]
        .into_iter()
        .find(is_folder)
}

/// What the journal is told of an answer something stands in the
/// way of, which is the end of it. Said as an end: in the words of
/// a try that failed, the last try read as one more (a council,
/// 2026-12-13). It names the folder found, `at`, by its name in
/// the asks' folder, and says the ask's file went with the answer:
/// the system's words name no place, the folder stays for whoever
/// reads this to take away, and the asker waits out its own limit
/// from here.
fn in_the_way_said(id: &str, why: &str, at: &Path) -> String {
    let name = at.file_name().unwrap_or_default().to_string_lossy();
    format!(
        "can't answer {id}: {why}; a folder stands in its way at {name}, so the answer is let \
         go and the ask's file taken away"
    )
}

/// Whether the session in front, the account's display, is locked, as
/// logind says through `loginctl`; one logind can't say is taken as
/// locked, so no yes is taken where nobody can tell.
pub fn session_locked(loginctl: &Path) -> bool {
    let asked = |args: &[&str]| {
        Command::new(loginctl)
            .args(args)
            .stdin(Stdio::null())
            .stderr(Stdio::null())
            .output()
            .ok()
            .filter(|ran| ran.status.success())
            .map(|ran| String::from_utf8_lossy(&ran.stdout).trim().to_owned())
    };
    let uid = std::fs::metadata("/proc/self").map(|meta| {
        use std::os::unix::fs::MetadataExt;
        meta.uid().to_string()
    });
    let Ok(uid) = uid else { return true };
    let Some(display) = asked(&["show-user", &uid, "--property=Display", "--value"]) else {
        return true;
    };
    let hint = asked(&["show-session", &display, "--property=LockedHint", "--value"]);
    hint.as_deref() != Some("no")
}

/// Where the engine works, and what it says things with.
pub struct Setting {
    /// The folder asks are put up in.
    pub asks: PathBuf,
    pub git: PathBuf,
    /// Joel's home, which a row shortens a tree's path by.
    pub home: String,
    pub words: Words,
    /// Where journald takes the readings' lines.
    pub journal: PathBuf,
    /// How long, in milliseconds, a yes's line must have been shown, for
    /// a launcher that counts it (the passwords child's, `LEAST_SHOWN_MS`);
    /// none for the experiment's, which says no time.
    pub least_shown_ms: Option<i64>,
    /// Whether a row says where a release can't commit, for a releaser
    /// whose command writes a worktree's history alone (the passwords
    /// child's); off for the experiment's, whose checker writes nothing.
    pub says_commits: bool,
    /// The forges a standing yes may be checked against, each by its
    /// prefix, as `https://github.com/`: only a tree whose origin one
    /// serves is granted, and covered only where that forge says its
    /// default branch holds the tree's commit. None grants nothing.
    pub forges: Vec<String>,
    /// The gh whose token GitHub is asked with, so a private repository's
    /// main is said too; none, and GitHub is asked as nobody.
    pub gh: Option<PathBuf>,
}

/// What an ask's file held at one reading of it. Two readings alike
/// say nothing was written there between them that reads otherwise.
#[derive(PartialEq, Eq)]
enum Seen {
    /// Its bytes, to the most an ask may be and one more.
    Bytes(Vec<u8>),
    /// No file was there, in the system's words.
    Gone(String),
    /// What stands there is no plain file: a pipe, a link, a folder
    /// or a socket, which its asker put there.
    Other,
    /// A file that couldn't be read.
    Unread(Shut),
}

/// How a yes's two readings of its ask's file, the second made with
/// the asks held, are unlike.
enum Unlike {
    /// Both read what stood there: a file, none, or what is no
    /// plain file.
    Otherwise,
    /// One or both couldn't read it: why the first couldn't, and
    /// why the second.
    Shut(Option<Shut>, Option<Shut>),
}

/// Why a yes finds its ask can't be released, read as it stands now.
enum Unserved {
    /// Its file was taken away, as an asker that wants no answer does.
    Gone,
    /// It may not be served any more, or its file is no ask, and why,
    /// in the session's words; with the ask its file reads as, where
    /// it reads as one.
    Withheld(Option<Box<Ask>>, String),
    /// Its file couldn't be read, and why.
    Unread(Shut),
}

/// How an ask stands at a yes: the ask its file reads as and its
/// tree, or why it can't be released.
type Stands = Result<(Ask, Tree), Unserved>;

/// Who an ask is by, for what, to run what, and where, as a line to
/// the journal says them. Each is its asker's to write and of any
/// length, so each is said in quotes and held to a share of the
/// line of its own: cut as one line alone, a session padded past a
/// line's most left out all that follows it, and said bare, one
/// that held the words between the four read as the engine's own
/// item, command and tree (two councils, 2026-12-13). It runs in
/// its tree, or kept from this machine's home for the machine it
/// was asked on, or on that machine in a tree of its own, its value
/// sealed to go there: the machine, a colon and the tree, as one
/// place, which reads one way since a machine's name holds no colon
/// and the tree opens with a slash.
fn who_what_where(ask: &Ask) -> String {
    let place = match (&ask.from, ask.sealed()) {
        (_, Some((machine, _))) => {
            let there = format!("{machine}:{}", ask.tree);
            format!("{SEALED_FOR}{}", told::quoted(&there, told::MOST_PLACE))
        }
        (Some(machine), None) => {
            format!("{APART_FOR}{}", told::quoted(machine, told::MOST_PLACE))
        }
        (None, None) => format!("{IN}{}", told::quoted(&ask.tree, told::MOST_PLACE)),
    };
    format!(
        "{}{FOR}{}{TO_RUN}{}{place}",
        told::quoted(&ask.session, told::MOST_SESSION),
        told::quoted(&ask.item, told::MOST_ITEM),
        told::command(&ask.argv, told::MOST_COMMAND)
    )
}

/// The engine's own words on a line that names an ask's four
/// fields: what was done, after the ask's id, and what stands
/// between the four.
const ASKED_BY: &str = " asked by ";
const BY_GRANT: &str = " released by grant to ";
const FOR: &str = " for ";
const TO_RUN: &str = " to run ";
const IN: &str = " in ";
const APART_FOR: &str = " apart, for ";
const SEALED_FOR: &str = " sealed, for ";

// The longest of them, after an id of 32 bytes, come to no more
// than the fields' shares leave a line, so a line of four fields
// each at its share is cut nowhere.
const _: () = assert!(
    ASKED_BY.len() <= BY_GRANT.len()
        && IN.len() <= APART_FOR.len()
        && APART_FOR.len() <= SEALED_FOR.len()
        && 32 + BY_GRANT.len() + FOR.len() + TO_RUN.len() + SEALED_FOR.len() <= told::MOST_WORDS,
    "the engine's words on a line naming an ask's four fields pass what their shares leave it"
);

/// What the journal is told of an ask as it's taken in, in words: who
/// asked, for what, to run what, and where.
fn asked(ask: &Ask) -> String {
    format!("{}{ASKED_BY}{}", ask.id, who_what_where(ask))
}

/// What takes a line of the engine's own, with its level.
type Teller = Box<dyn Fn(u8, &str) + Send + Sync>;

/// The asks held, by id, and what to tell when they change.
pub struct Engine {
    setting: Setting,
    releaser: Box<dyn Releaser>,
    asks: Mutex<BTreeMap<String, Held>>,
    /// The grants Joel's yeses made, where this engine makes them; each
    /// lock of them is taken after the asks', never before.
    grants: Option<Mutex<Grants>>,
    /// What the forges say each repository's main is.
    forge: Forge,
    changed: Mutex<Sender<()>>,
    /// The time it goes by, in milliseconds since 1970: the system's
    /// own, unless a test hands it another ([`Engine::with_clock`]).
    clock: Box<dyn Fn() -> i64 + Send + Sync>,
    /// Where its own lines for the journal go, each with its level:
    /// to the journal's socket in fields of their own, and its
    /// standard error where that can't be told, unless a test
    /// listens ([`Engine::with_teller`]).
    told: Teller,
    /// What happens as a yes has read its ask, before it holds the
    /// asks: nothing, unless a test lays something there
    /// ([`Engine::with_once_read`]).
    once_read: Box<dyn Fn() + Send + Sync>,
    /// What happens as a look has listed the asks' folder, before
    /// it tries what is owed: nothing, unless a test lays something
    /// there ([`Engine::with_once_listed`]).
    once_listed: Box<dyn Fn() + Send + Sync>,
    /// Why the asks' folder couldn't be listed at the last look,
    /// where it couldn't: told once for as long as it stands.
    unlisted: Mutex<Option<String>>,
    /// Each answer the asks' folder didn't take, by its ask's id,
    /// owed until a look finds the folder takes it, something put
    /// in its way or the ask's file gone. Its lock is taken after
    /// the asks', never before.
    owed: Mutex<BTreeMap<String, Owed>>,
}

/// An answer the asks' folder didn't take.
struct Owed {
    /// What it says.
    said: Value,
    /// Why it wasn't taken at its last try, in the system's words:
    /// the journal is told again only as they change.
    why: String,
    /// When it was last tried, on the engine's clock.
    tried_ms: i64,
}

impl Engine {
    /// An engine holding no asks yet, which tells `changed` each time its
    /// rows may have moved.
    pub fn new(setting: Setting, releaser: Box<dyn Releaser>, changed: Sender<()>) -> Engine {
        let forge = Forge::new(
            setting.git.clone(),
            setting.forges.clone(),
            setting.gh.clone(),
        );
        let journal = setting.journal.clone();
        Engine {
            setting,
            releaser,
            asks: Mutex::new(BTreeMap::new()),
            grants: None,
            forge,
            changed: Mutex::new(changed),
            clock: Box::new(now_ms),
            told: Box::new(move |level, said| told::say(&journal, level, said)),
            once_read: Box::new(|| ()),
            once_listed: Box::new(|| ()),
            unlisted: Mutex::new(None),
            owed: Mutex::new(BTreeMap::new()),
        }
    }

    /// The engine having `then` happen as each yes has read its ask,
    /// before it holds the asks, so a test can lay there what an asker
    /// does in that while without leaning on what else a yes does
    /// then.
    #[must_use]
    pub fn with_once_read(mut self, then: impl Fn() + Send + Sync + 'static) -> Engine {
        self.once_read = Box::new(then);
        self
    }

    /// The engine having `then` happen as each look has listed the
    /// asks' folder, before it tries what is owed, so a test can lay
    /// there what moves in the folder between a listing and what the
    /// look does by it: a folder that fails once listed, or an ask
    /// put up again in that moment.
    #[must_use]
    pub fn with_once_listed(mut self, then: impl Fn() + Send + Sync + 'static) -> Engine {
        self.once_listed = Box::new(then);
        self
    }

    /// The engine saying its own lines for the journal to `heard`
    /// rather than to the journal, each as its standard error would
    /// carry it, so a test can read them.
    #[must_use]
    pub fn with_teller(mut self, heard: impl Fn(&str) + Send + Sync + 'static) -> Engine {
        self.told = Box::new(move |level, said| heard(&told::line(level, said)));
        self
    }

    /// Says a line of its own to the journal at `level`.
    fn tell(&self, level: u8, said: &str) {
        (self.told)(level, said);
    }

    /// The engine going by `clock` rather than the system's, so a test
    /// can set it past an ask's end without waiting ten minutes.
    #[must_use]
    pub fn with_clock(mut self, clock: impl Fn() -> i64 + Send + Sync + 'static) -> Engine {
        self.clock = Box::new(clock);
        self
    }

    fn now(&self) -> i64 {
        (self.clock)()
    }

    /// The engine making a grant of each yes, which lets the same ask from
    /// any tree of its repository run for a week without a row.
    #[must_use]
    pub fn with_grants(mut self) -> Engine {
        self.grants = Some(Mutex::new(Grants::default()));
        self
    }

    fn grants(&self) -> Option<MutexGuard<'_, Grants>> {
        self.grants
            .as_ref()
            .map(|grants| grants.lock().unwrap_or_else(PoisonError::into_inner))
    }

    /// The repository a yes to `ask` from `tree` lasts for, by name,
    /// where this engine makes grants, the releaser says what program
    /// the command comes to, and the tree is in a repository whose
    /// origin a forge it names serves.
    fn lasts(&self, ask: &Ask, tree: &Tree) -> Option<String> {
        self.grants.as_ref()?;
        self.releaser.program(ask)?;
        tree.origin.as_ref()?;
        grant::repository(&tree.checkout).map(|repository| grant::named(&repository))
    }

    /// Why `ask` may not be served at all, where it may not: one from
    /// another machine by a releaser that doesn't keep such an ask from
    /// this machine's home; one that runs on that machine by a releaser
    /// that lets no value leave this one, or that no value can be
    /// sealed for; and whatever the releaser itself refuses.
    fn refused(&self, ask: &Ask) -> Option<String> {
        let why = match ask.sealed() {
            Some(_) if !self.releaser.seals() => Some(NOT_SEALED.to_owned()),
            Some((_, key)) => seal::unsealable(ask, key),
            None if ask.from.is_some() && !self.releaser.keeps_apart() => {
                Some(NOT_KEPT_APART.to_owned())
            }
            None => None,
        };
        why.or_else(|| self.releaser.refused(ask))
    }

    /// What a yes finds of the ask `id` names: the ask and its tree as
    /// they read now, or why it can't be released. A file that is there
    /// and no ask is withheld as one refused is, since a look reads no
    /// ask it already holds and nothing else would end it. With what
    /// its file held at that one reading, which alone says whether it
    /// was gone: asked of the folder again, a file written there since
    /// read as one that was there and no ask (a council, 2026-12-13).
    fn stands(&self, id: &str) -> (Seen, Stands) {
        let seen = self.seen(id);
        let stands = match (Self::ask_of(id, &seen), &seen) {
            (Err(_), Seen::Gone(_)) => Err(Unserved::Gone),
            (Err(_), Seen::Unread(shut)) => Err(Unserved::Unread(shut.clone())),
            (Err(why), _) => Err(Unserved::Withheld(None, format!("not an ask: {why}"))),
            (Ok(ask), _) => {
                if let Some(why) = self.refused(&ask) {
                    Err(Unserved::Withheld(Some(Box::new(ask)), why))
                } else {
                    let tree = self.tree_of(&ask, self.now());
                    Ok((ask, tree))
                }
            }
        };
        (seen, stands)
    }

    /// The tree `ask` runs in, as read now, and where this engine makes
    /// grants, its origin on a forge it names; where a standing yes would
    /// cover the ask, whether its code is all on main too, which alone
    /// has it covered, since the forge and git are asked only where
    /// that's needed.
    fn tree_of(&self, ask: &Ask, now: i64) -> Tree {
        // An ask from another machine has no tree here, though it may
        // name one there: nothing is read of git or a forge for it, and
        // with no repository to pin a grant to, none covers it and its
        // yes makes none.
        if ask.from.is_some() {
            return Tree {
                commit: None,
                uncommitted: None,
                checkout: Checkout::None,
                landed: None,
                origin: None,
            };
        }
        let path = Path::new(&ask.tree);
        let mut tree = tree::read(&self.setting.git, path);
        let Some(program) = self.releaser.program(ask) else {
            return tree;
        };
        if self.grants.is_none() {
            return tree;
        }
        tree.origin = self.forge.origin(path);
        let would = self
            .grants()
            .is_some_and(|grants| grants.covering(ask, &tree, &program, now).is_some());
        if let (true, Some(origin)) = (would, tree.origin.as_deref()) {
            let main = self.forge.head(origin);
            tree.landed =
                Some(main.is_some_and(|main| tree::landed(&self.setting.git, path, &tree, &main)));
        }
        tree
    }

    /// Makes the asks folder its owner's alone, ends every ask a restart
    /// cut off while it ran, and watches the folder.
    ///
    /// # Errors
    ///
    /// Where the folder can't be made or watched.
    pub fn start(&self) -> std::io::Result<()> {
        std::fs::create_dir_all(&self.setting.asks)?;
        std::fs::set_permissions(&self.setting.asks, std::fs::Permissions::from_mode(0o700))?;
        for id in self.marked() {
            if self.answer_path(&id).exists() {
                // Answered, but cut off before its mark was taken away.
                self.forget(&id);
            } else {
                self.answered(&id, "ended", "ended by a restart");
            }
        }
        let changed = self
            .changed
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone();
        watch_folder(&self.setting.asks, changed)
    }

    fn held(&self) -> MutexGuard<'_, BTreeMap<String, Held>> {
        self.asks.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn changed(&self) {
        let _ = self
            .changed
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .send(());
    }

    fn ask_path(&self, id: &str) -> PathBuf {
        self.setting.asks.join(format!("{id}.ask.json"))
    }

    fn answer_path(&self, id: &str) -> PathBuf {
        self.setting.asks.join(format!("{id}.answer.json"))
    }

    /// The mark left beside an ask while it's released.
    fn mark_path(&self, id: &str) -> PathBuf {
        self.setting.asks.join(format!("{id}.releasing"))
    }

    /// The id of every ask marked as being released.
    fn marked(&self) -> Vec<String> {
        std::fs::read_dir(&self.setting.asks)
            .map(|entries| {
                entries
                    .filter_map(Result::ok)
                    .filter_map(|entry| {
                        let name = entry.file_name().to_string_lossy().into_owned();
                        let id = name.strip_suffix(".releasing")?;
                        ask::id_of(&format!("{id}.ask.json")).map(str::to_owned)
                    })
                    .collect()
            })
            .unwrap_or_default()
    }

    /// Leaves the mark beside an ask that it's being released; whether
    /// it was left. Its asker writes the folder, so the mark is made
    /// anew or not at all. Left as any file is written, a pipe there
    /// held the yes, and the asks with it, until something read; a
    /// link had the file it led to emptied; and a file that stood
    /// already was taken for the mark of this release (a council,
    /// 2026-12-13).
    fn mark(&self, id: &str) -> bool {
        std::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .mode(0o600)
            .open(self.mark_path(id))
            .inspect_err(|why| self.tell(3, &format!("can't mark {id} as releasing: {why}")))
            .is_ok()
    }

    /// Takes an ask's file and its mark away.
    fn forget(&self, id: &str) {
        let _ = std::fs::remove_file(self.ask_path(id));
        let _ = std::fs::remove_file(self.mark_path(id));
    }

    fn owed(&self) -> MutexGuard<'_, BTreeMap<String, Owed>> {
        self.owed.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Writes an ask's answer and takes its file and mark away.
    ///
    /// An answer the folder doesn't take is owed, and the ask's file
    /// and mark stay as the sign of it: forgotten there, an ask ended
    /// while its folder failed left its asker with nothing, and its
    /// file, still standing once the folder was back, was taken in
    /// as a new ask (a council, 2026-12-13). A daemon that ends with
    /// an answer owed forgets it, and the one started after it reads
    /// the file as it finds it. What is owed goes to the file that
    /// bears its ask's id, whichever was written there since.
    ///
    /// Not owed: an answer something stands in the way of, a folder
    /// that holds something where it is written from or put. Only
    /// who writes the asks' folder leaves one, and it costs that
    /// answer alone: owed, it had the daemon look again for as long
    /// as its asker left it there.
    fn answer(&self, id: &str, said: &Value) {
        let path = self.answer_path(id);
        match write_whole(&path, said) {
            Ok(()) => self.forget(id),
            Err(why) => {
                if let Some(at) = folder_in_the_way(&path) {
                    self.tell(3, &in_the_way_said(id, &why.to_string(), &at));
                    self.forget(id);
                } else {
                    self.tell(3, &format!("can't answer {id}: {why}"));
                    let owed = Owed {
                        said: said.clone(),
                        why: why.to_string(),
                        tried_ms: self.now(),
                    };
                    self.owed().insert(id.to_owned(), owed);
                }
            }
        }
    }

    /// Tries each answer owed whose ask's file is among `ids`, the
    /// asks' folder as it lists now, and forgets each whose file is
    /// gone, since its asker took it away and waits on nothing; the
    /// mark of an ask that ran goes with it, which left standing
    /// had the next daemon to start say a restart ended an ask that
    /// had run to its end. Only the mark goes: the listing is a
    /// moment old by then, and what stands at the ask's path since
    /// is an ask put up again under the id, which taken away with
    /// the mark was never read. The journal is told the answer is
    /// let go, its last word on the ask being that it couldn't be
    /// answered (a council, 2026-12-13). A mark that can't be taken
    /// away is said, for any reason but there being none: the line
    /// above read as a clean end, while the mark left has the next
    /// daemon to start answer the gone ask as ended by a restart.
    ///
    /// Answers the id of each that was owed, written since or not,
    /// since none is a new ask to the look that called, and of
    /// those the id of each let go for an ask gone, which is one
    /// to the looks after.
    ///
    /// An answer is tried no sooner than [`LOOKS_AGAIN_MS`] after
    /// its last try. A try that fails once its file is made closes
    /// that file and takes it away, in the folder the daemon
    /// watches: tried at every look, each failure woke the look
    /// that tried again, with no pause and no line, for as long as
    /// the folder took no answer (a council, 2026-12-13).
    ///
    /// A try that fails says why where the words have changed, and
    /// ends what is owed where something now stands in the answer's
    /// way, as [`Engine::answer`] weighs it at the first: put there
    /// once the answer was owed, it kept it owed for good. That end
    /// is said whatever its words, being the last of the answer.
    fn answer_owed(&self, ids: &[String], now: i64) -> (Vec<String>, Vec<String>) {
        let mut owed = self.owed();
        let were: Vec<String> = owed.keys().cloned().collect();
        let mut gone = Vec::new();
        owed.retain(|id, one| {
            if !ids.contains(id) {
                if let Err(why) = std::fs::remove_file(self.mark_path(id))
                    && why.kind() != std::io::ErrorKind::NotFound
                {
                    self.tell(
                        4,
                        &format!(
                            "can't take {id}'s mark away: {why}; the next daemon to start \
                             will say a restart ended that ask"
                        ),
                    );
                }
                self.tell(
                    6,
                    &format!("{id}'s ask is gone, so the answer owed it is let go"),
                );
                gone.push(id.clone());
                return false;
            }
            if (0..LOOKS_AGAIN_MS).contains(&(now - one.tried_ms)) {
                return true;
            }
            let path = self.answer_path(id);
            let why = match write_whole(&path, &one.said) {
                Ok(()) => {
                    self.forget(id);
                    self.tell(6, &format!("{id} is answered now"));
                    return false;
                }
                Err(why) => why.to_string(),
            };
            if let Some(at) = folder_in_the_way(&path) {
                self.tell(3, &in_the_way_said(id, &why, &at));
                self.forget(id);
                return false;
            }
            if why != one.why {
                self.tell(3, &format!("can't answer {id}: {why}"));
            }
            one.why = why;
            one.tried_ms = now;
            true
        });
        (were, gone)
    }

    /// Tells the journal how an ask ended, for the machine's health.
    fn reading(&self, ask: &Ask, outcome: Outcome, said: &Value) {
        reading::send(
            &self.setting.journal,
            &reading::line(ask, outcome, said["shown"].as_i64()),
        );
    }

    /// Answers an ask that ended without running, saying why.
    fn answered(&self, id: &str, state: &str, why: &str) {
        self.tell(6, &format!("{id} {state}: {why}"));
        self.answer(
            id,
            &json!({"version": ask::VERSION, "id": id, "state": state, "why": why}),
        );
    }

    /// What an ask's file holds as it stands now. An asker writes the
    /// folder, so what stands at an ask's path may be no file of the
    /// folder's own: a pipe, which holds whatever opens it as a file
    /// until something writes to it, or a link to a file that is slow
    /// to read. A yes reads here with the asks held, where either
    /// held up every answer until the daemon started again. So the
    /// path is opened without waiting and with no link followed, and
    /// only a plain file is read (a review, 2026-12-13). Opening
    /// without waiting is also what keeps a lease its asker took on a
    /// plain file from holding the opening until the lease breaks.
    fn seen(&self, id: &str) -> Seen {
        let mut bytes = Vec::new();
        let path = self.ask_path(id);
        let read = std::fs::OpenOptions::new()
            .read(true)
            .custom_flags(libc::O_NONBLOCK | libc::O_NOFOLLOW)
            .open(&path)
            .and_then(|file| {
                if file.metadata()?.is_file() {
                    file.take(MOST_ASK_BYTES + 1).read_to_end(&mut bytes)
                } else {
                    Err(std::io::Error::from_raw_os_error(libc::ELOOP))
                }
            });
        match read {
            Ok(_) => Seen::Bytes(bytes),
            Err(why) if why.kind() == std::io::ErrorKind::NotFound => Seen::Gone(why.to_string()),
            // What opening a link without following it fails with,
            // and opening a socket at all.
            Err(why) if matches!(why.raw_os_error(), Some(libc::ELOOP | libc::ENXIO)) => {
                Seen::Other
            }
            Err(why) => Seen::Unread(Shut::of(&why, &path)),
        }
    }

    /// The ask what was `seen` of a file reads as, or why it's none.
    fn ask_of(id: &str, seen: &Seen) -> Result<Ask, String> {
        match seen {
            Seen::Gone(why) | Seen::Unread(Shut { why, .. }) => Err(why.clone()),
            Seen::Other => Err("its file is no plain file".to_owned()),
            Seen::Bytes(bytes) if bytes.len() as u64 > MOST_ASK_BYTES => {
                Err("its file is too big".to_owned())
            }
            Seen::Bytes(bytes) => {
                let text = std::str::from_utf8(bytes).map_err(|why| why.to_string())?;
                Ask::read(id, text)
            }
        }
    }

    /// The ask a file holds as it stands now, or why it's none.
    fn read(&self, id: &str) -> Result<Ask, String> {
        Self::ask_of(id, &self.seen(id))
    }

    /// The id of each ask's file in the asks' folder, or why the
    /// folder can't be listed.
    ///
    /// One entry that can't be read fails the listing: passed over,
    /// a listing cut short read as whole, and each waiting ask it
    /// didn't reach was let go as one whose file was taken away.
    fn listed(&self) -> std::io::Result<Vec<String>> {
        let entries =
            std::fs::read_dir(&self.setting.asks)?.collect::<std::io::Result<Vec<_>>>()?;
        Ok(entries
            .into_iter()
            // A folder is no ask's file and isn't taken away as
            // one, so its refusal's answer, written beside it,
            // woke the next look to refuse it again, without
            // end. It is passed over (a council, 2026-12-13).
            .filter(|entry| !entry.file_type().is_ok_and(|kind| kind.is_dir()))
            .filter_map(|entry| ask::id_of(&entry.file_name().to_string_lossy()).map(str::to_owned))
            .collect())
    }

    /// Keeps whether the asks' folder lists, `why` saying why not,
    /// and tells the journal where that turned: once as a fault
    /// begins or changes its words, and once as it clears, not at
    /// each look it stands through.
    fn lists(&self, why: Option<String>) {
        let mut unlisted = self.unlisted.lock().unwrap_or_else(PoisonError::into_inner);
        if *unlisted == why {
            return;
        }
        match &why {
            Some(why) => self.tell(
                4,
                &format!("the asks' folder can't be listed, so each ask held waits on: {why}"),
            ),
            None => self.tell(6, "the asks' folder lists again"),
        }
        *unlisted = why;
    }

    /// Takes in every ask file not yet held, releasing at once each a
    /// grant covers, and lets go of each waiting ask whose file was taken
    /// away. Each new ask is read, and its forge asked, before the asks
    /// are held, so a slow forge holds no yes or no up meanwhile
    /// (ISXEG8, 15 November).
    ///
    /// A folder that can't be listed shows no file taken away, so
    /// nothing held is let go and nothing is taken in until it lists
    /// again: read as empty, every waiting ask was let go unanswered
    /// with no line, and with nothing held the daemon had no time to
    /// look again by (a council, 2026-12-13). Each ask held still
    /// ends at its ten minutes, by the tidy, its answer owed where
    /// the folder takes none; the tidy names a time soon to look
    /// again by, and a look that lists tries each answer owed whose
    /// turn has come.
    ///
    /// A row whose answer owed was let go, its ask's file gone, no
    /// longer holds its id: the row stays its five minutes to be
    /// read, and a file listed under the id since is an ask put up
    /// again, taken in as any new one. Held to the row, it was
    /// passed over by every look until the row went and by the look
    /// at that moment, after which nothing woke another, so its
    /// asker waited out its own limit (a council, 2026-12-13).
    pub fn look(self: &Arc<Self>) {
        let ids = match self.listed() {
            Ok(ids) => ids,
            Err(why) => return self.lists(Some(why.to_string())),
        };
        self.lists(None);
        (self.once_listed)();
        let now = self.now();
        let (owed, gone) = self.answer_owed(&ids, now);
        let known: Vec<String> = {
            let mut held = self.held();
            held.retain(|id, one| one.state != State::Waiting || ids.contains(id));
            // Each such row is one that ended: an answer is owed to a
            // row said ended before it, or one said so under this
            // lock as its answer was tried, and a row that waits on
            // a file gone went in the line above.
            for id in &gone {
                if let Some(one) = held.get_mut(id) {
                    one.freed = true;
                }
            }
            let holds = held.iter().filter(|(_, one)| !one.freed);
            holds.map(|(id, _)| id.clone()).chain(owed).collect()
        };
        let mut fresh = Vec::new();
        for id in ids.into_iter().filter(|id| !known.contains(id)) {
            match self.read(&id) {
                Err(why) => self.answered(&id, "refused", &format!("not an ask: {why}")),
                Ok(ask) => {
                    if let Some(why) = self.refused(&ask) {
                        self.reading(&ask, Outcome::Unseen, &Value::Null);
                        self.answered(&id, "refused", &why);
                    } else if !ask.waits_at(now) {
                        self.reading(&ask, Outcome::Expired, &Value::Null);
                        self.answered(&id, "ended", "ended unanswered");
                    } else {
                        let tree = self.tree_of(&ask, now);
                        fresh.push((id, ask, tree));
                    }
                }
            }
        }
        let mut held = self.held();
        for (id, ask, tree) in fresh {
            let mut one = Held {
                ask,
                tree,
                state: State::Waiting,
                since_ms: now,
                freed: false,
            };
            if one.tree.landed == Some(true) && self.mark(&id) {
                self.release_by_grant(&mut one, now);
            } else {
                self.tell(6, &asked(&one.ask));
            }
            held.insert(id, one);
        }
    }

    /// Releases an ask a standing yes covers, its mark already left: read
    /// as granted and run on a thread of its own. A grant releases without
    /// the lock's say, since Joel's yes that made it was given unlocked.
    fn release_by_grant(self: &Arc<Self>, one: &mut Held, now: i64) {
        let ask = &one.ask;
        self.tell(6, &format!("{}{BY_GRANT}{}", ask.id, who_what_where(ask)));
        self.reading(ask, Outcome::Granted, &Value::Null);
        one.state = State::Releasing;
        one.since_ms = now;
        let (released, kept) = (ask.clone(), one.tree.checkout.clone());
        let engine = Arc::clone(self);
        std::thread::spawn(move || engine.run_released(&released, &kept, true));
    }

    /// Releases each ask still waiting that a grant just made covers, so
    /// a yes to one doesn't leave its twins from other trees waiting on
    /// him. Their trees are read, and the forge asked, with the asks let
    /// go, and each is released only if it still waits as it was read.
    fn release_covered(self: &Arc<Self>) {
        let now = self.now();
        let waiting: Vec<Ask> = self
            .held()
            .values()
            .filter(|one| one.state == State::Waiting)
            .map(|one| one.ask.clone())
            .collect();
        let covered: Vec<(Ask, Tree)> = waiting
            .into_iter()
            .map(|ask| {
                let tree = self.tree_of(&ask, now);
                (ask, tree)
            })
            .filter(|(_, tree)| tree.landed == Some(true))
            .collect();
        let mut held = self.held();
        for (ask, tree) in covered {
            if let Some(one) = held.get_mut(&ask.id)
                && one.state == State::Waiting
                && one.ask == ask
                && self.mark(&ask.id)
            {
                one.tree = tree;
                self.release_by_grant(one, now);
            }
        }
    }

    /// Ends each ask past its ten minutes, and lets go of each row
    /// answered long enough ago; answers when next to look again,
    /// which is soon while the asks' folder can't be listed or an
    /// answer is owed, whatever is held.
    pub fn tidy(&self) -> Option<i64> {
        let now = self.now();
        let mut held = self.held();
        let ended: Vec<Ask> = held
            .values()
            .filter(|one| one.state == State::Waiting && !one.ask.waits_at(now))
            .map(|one| one.ask.clone())
            .collect();
        for ask in ended {
            if let Some(one) = held.get_mut(&ask.id) {
                one.state = State::Ended;
                one.since_ms = now;
            }
            self.reading(&ask, Outcome::Expired, &Value::Null);
            self.answered(&ask.id, "ended", "ended unanswered");
        }
        held.retain(|_, one| {
            matches!(one.state, State::Waiting | State::Releasing) || now < one.since_ms + STAYS_MS
        });
        let grant_ends = self.grants().and_then(|mut grants| grants.tidy(now));
        let unlisted = self
            .unlisted
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .is_some();
        // The earliest turn among what is owed, each five seconds
        // past its own last try: named five seconds from this tidy,
        // any wake inside an answer's pause, a yes or another ask,
        // put the look after up to five seconds past the turn, and
        // the tidy that owed an answer named a time inside its
        // pause, stamped as it is by a later reading than the
        // tidy's first (a council, 2026-12-13). A try the clock has
        // gone back behind is one a look makes at once, so its turn
        // is now. A folder that can't be listed has nothing tried,
        // so five seconds from now is soon enough.
        let read = self.now();
        let turn = |one: &Owed| {
            if one.tried_ms > read {
                read
            } else {
                one.tried_ms + LOOKS_AGAIN_MS
            }
        };
        let again = if unlisted {
            Some(read + LOOKS_AGAIN_MS)
        } else {
            self.owed().values().map(turn).min()
        };
        held.values()
            .filter_map(|one| match one.state {
                State::Waiting => Some(one.ask.ends_ms()),
                State::Releasing => None,
                _ => Some(one.since_ms + STAYS_MS),
            })
            .chain(grant_ends)
            .chain(again)
            .min()
    }

    /// A refusal the launcher can say to Joel: its code and message for
    /// whoever reads the answer, and `said`, the asks thing's words by
    /// `word`, which the launcher shows in place of "couldn't".
    fn refusal(&self, code: &str, message: &str, word: &str) -> Value {
        let mut refused = error(&Value::Null, code, message);
        refused["error"]["said"] = Value::String(self.setting.words.fill(word, &[]));
        refused
    }

    /// What a yes is told where the ask held isn't the one it read, or
    /// doesn't read as the digest it carries says: the journal told,
    /// and the ask drawn again.
    fn moved(&self, ask: &Ask, said: &Value) -> Value {
        self.reading(ask, Outcome::Changed, said);
        self.changed();
        self.refusal(
            "changed",
            "the ask changed after it was drawn; read it again",
            "changed",
        )
    }

    /// A refusal that says to Joel it couldn't, and `why`, as his row
    /// says a release that failed.
    fn couldnt(&self, code: &str, message: &str, why: &str) -> Value {
        let mut refused = error(&Value::Null, code, message);
        refused["error"]["said"] =
            Value::String(self.setting.words.fill("failed", &[("why", why)]));
        refused
    }

    /// How an ask stands by a second reading of its file, made with
    /// the asks held, where `stands` is how it stood by the first,
    /// `seen`: as it stood, where the two are alike, and else how
    /// they are unlike.
    fn stands_held(&self, id: &str, seen: &Seen, stands: Stands) -> Result<Stands, Unlike> {
        let again = self.seen(id);
        if again == *seen {
            return Ok(stands);
        }
        let shut = |one: &Seen| match one {
            Seen::Unread(shut) => Some(shut.clone()),
            _ => None,
        };
        Err(match (shut(seen), shut(&again)) {
            (None, None) => Unlike::Otherwise,
            (began, held) => Unlike::Shut(began, held),
        })
    }

    /// What a yes past the ten minutes of `ask` is told, the ask held
    /// already marked ended: the journal, its asker and the watchers
    /// are told it ran out.
    fn ran_out(&self, ask: &Ask, said: &Value) -> Value {
        self.reading(ask, Outcome::Expired, said);
        self.answered(&ask.id, "ended", "ended unanswered");
        self.changed();
        self.refusal("refused", "it ended unanswered", "ended")
    }

    /// What a yes to `ask` is told where its two readings of the
    /// file are `unlike`: nothing read is then of the ask as it
    /// stands, so nothing is ended or run, its ten minutes past or
    /// not. Where both read what stood there, the ask changed.
    /// Where either couldn't, the file may hold anything: ended
    /// there, a newer ask written over it and shut was taken away
    /// unread by a yes that had read another. A file shut alike at
    /// both readings isn't unlike, though it may have been written
    /// over between them all the same, and past the wait a yes ends
    /// that ask as the tidy does, its file taken unread.
    ///
    /// No yes is weighed at a locked screen, so the lock is said
    /// before anything of the file is, written over or shut: said
    /// after, a key nobody at the desk pressed wrote the journal a
    /// line and the day's readings a change (two councils,
    /// 2026-12-13).
    ///
    /// `late` says the ask is past its wait. Nothing here ends it,
    /// so it is left to the tidy, and the daemon is woken to that:
    /// its own wait to tidy runs on a clock that stands still while
    /// the lid is shut, and until it ran his row drew a stale ask
    /// as waiting, each yes to it failing (a council, 2026-12-13).
    /// The tidy ends the ask held by its own ten minutes and opens
    /// no file, so what was written over it goes with its answer,
    /// unread, as at any ask's end: an id is one ask's, and its
    /// clock is that ask's. What the yes keeps is its own word: it
    /// says nothing of an ask it couldn't vouch for.
    ///
    /// The daemon is woken last, as by every other door that wakes
    /// it: woken first, its tidy could tell the journal the ask
    /// ended ahead of the yes that had it end (a council,
    /// 2026-12-13).
    fn unlike(&self, ask: &Ask, unlike: &Unlike, locked: bool, late: bool, said: &Value) -> Value {
        let told = if locked {
            self.reading(ask, Outcome::Locked, said);
            self.refusal("refused", "the screen is locked", "locked")
        } else {
            match unlike {
                Unlike::Otherwise => {
                    // The reading says only that the ask changed, as a
                    // yes for a line drawn before its tree moved does.
                    // It wakes the daemon itself, late or not.
                    self.tell(5, &format!("{}'s file changed as a yes read it", ask.id));
                    return self.moved(ask, said);
                }
                Unlike::Shut(began, held) => self.unread(&ask.id, began.as_ref(), held.as_ref()),
            }
        };
        if late {
            self.changed();
        }
        told
    }

    /// What a yes is told where its ask's file couldn't be read: as
    /// the yes began, for `began`; with the asks held, for `held`;
    /// or both. Their words are the system's, and the journal is
    /// told each at its own level, and of the first only that it
    /// was: said to have cleared, a file gone by the second reading
    /// was written down as one that could be read (a council,
    /// 2026-12-13). One fault alike at both is told once. A file
    /// shut at the second alone is told in words of its own: in the
    /// words of one shut at both, the journal didn't hold which
    /// reading failed, in the order an asker would pick (a council,
    /// 2026-12-13). They say only that it wasn't shut as the yes
    /// began, where it may have been read, gone or no plain file.
    ///
    /// Such a file, shut for want of a right or a descriptor, shows
    /// neither the ask held nor another. Its asker chooses whether
    /// its file opens: answered as failed, it was told the yes was to
    /// an ask it had written over unseen, and answered at all, a
    /// fault of the machine's ended the ask for good. So nothing is
    /// ended, and the ask waits on for a yes that can read it or for
    /// its ten minutes (a council, 2026-12-13). A file that opens
    /// between the two readings is answered so too: told the ask
    /// had changed, he looked for a difference nobody wrote, and the
    /// day's readings counted one.
    fn unread(&self, id: &str, began: Option<&Shut>, held: Option<&Shut>) -> Value {
        if let Some(shut) = began.filter(|shut| Some(*shut) != held) {
            self.tell(
                shut.level(),
                &format!("{id}'s file couldn't be read as a yes began: {}", shut.why),
            );
        }
        if let Some(shut) = held {
            let alone = if began.is_some() {
                ""
            } else {
                ", and wasn't shut as the yes began"
            };
            self.tell(
                shut.level(),
                &format!("{id}'s file can't be read at a yes{alone}: {}", shut.why),
            );
        }
        // His row and the yes's answer say fixed words: the system's
        // are the journal's alone.
        let said = "its file can't be read";
        self.couldnt("failed", said, said)
    }

    /// Ends an ask a yes found may no longer be served, its row already
    /// said to have failed: the asker is answered `why`, the journal
    /// told, and the yes refused with what his row says. Where the
    /// ask found is the one `drawn`, the answer says failed, as a yes
    /// whose command couldn't be made is answered: an asker reads
    /// refused, where it isn't Joel's own no, as refused before a line
    /// reached him, and told its session he saw nothing of an ask he
    /// had said yes to. Where its file was written over with what no
    /// line of his showed, the answer says refused, as a look answers
    /// such a file: told it failed, its asker read that he had said
    /// yes to it (two councils, 2026-12-13).
    fn withheld(&self, ask: &Ask, why: &str, drawn: bool, said: &Value) -> Value {
        self.reading(ask, Outcome::Withheld, said);
        self.answered(&ask.id, if drawn { "failed" } else { "refused" }, why);
        self.changed();
        self.couldnt("refused", why, WITHHELD)
    }

    /// The launcher's release: refused unless the ask still waits, the
    /// session is unlocked, the ask and its tree read as the digest said,
    /// and the line was on screen long enough to read; then the value is
    /// read and the command run on a thread of its own, so the answer
    /// comes at once.
    pub fn release(self: &Arc<Self>, said: &Value) -> Value {
        let Some(id) = said["key"]
            .as_str()
            .and_then(|key| key.strip_prefix("ask:"))
        else {
            return self.refusal("refused", "no such ask", "gone");
        };
        let id = id.to_owned();
        // Only an ask held is read, so a key that names none has no
        // file opened, releaser asked or forge reached for it.
        if !self.held().contains_key(&id) {
            return self.refusal("refused", "no such ask", "gone");
        }
        // The ask as it stands, and its tree, are read before the asks
        // are held, since its forge may be asked, and a slow one would
        // hold every other answer up. So are the lock, which asks the
        // session's keeper with no limit on its answer, and the clock.
        let (seen, stands) = self.stands(&id);
        (self.once_read)();
        let locked = self.releaser.locked();
        let now_ms = self.now();
        let mut held = self.held();
        let Some(one) = held.get_mut(&id) else {
            return self.refusal("refused", "no such ask", "gone");
        };
        if one.state != State::Waiting {
            return self.refusal("refused", "it's already answered", "answered");
        }
        // Its asker may have written the file again since it was read,
        // by a rename into place that no look of the folder sees as a
        // file gone. So it's read once more now the asks are held, a
        // few thousand bytes of this machine's own: where it isn't
        // what was read, nothing read is of the ask as it stands, and
        // the ask waits on, to be read whole by the next yes. Told by
        // what was read alone, a file that was no ask ended a newer
        // ask, one taken away had the yes told gone of a file that
        // stood, and an ask written over ran on a yes while its
        // answer took the newer's file away (two councils,
        // 2026-12-13).
        let stands = match self.stands_held(&id, &seen, stands) {
            Ok(stands) => stands,
            Err(unlike) => {
                let ask = one.ask.clone();
                drop(held);
                let late = !ask.waits_at(now_ms);
                return self.unlike(&ask, &unlike, locked, late, said);
            }
        };
        // An ask past its ten minutes is ended here, though tidy may not
        // have marked it yet: it runs when the daemon next wakes, on a
        // clock that stands still while the lid is shut.
        if !one.ask.waits_at(now_ms) {
            one.state = State::Ended;
            one.since_ms = now_ms;
            let ask = one.ask.clone();
            drop(held);
            return self.ran_out(&ask, said);
        }
        if locked {
            self.reading(&one.ask, Outcome::Locked, said);
            return self.refusal("refused", "the screen is locked", "locked");
        }
        // What was read is how the file stood at that second reading.
        // Its asker isn't bound by the hold, so a file written since
        // is still taken away with this ask's answer, unread: what
        // runs is the ask held all the same.
        let (now, tree) = match stands {
            Ok(read) => read,
            Err(Unserved::Gone) => return self.refusal("refused", "the ask is gone", "gone"),
            Err(Unserved::Unread(shut)) => {
                drop(held);
                return self.unread(&id, Some(&shut), Some(&shut));
            }
            // Left waiting, it was told gone or changed at each yes and
            // its asker nothing until its ten minutes ended: so too an
            // ask written over, where it stands, with one that may not
            // be served.
            Err(Unserved::Withheld(read, why)) => {
                one.state = State::Failed {
                    why: WITHHELD.to_owned(),
                };
                one.since_ms = now_ms;
                let drawn = read.is_some_and(|read| *read == one.ask);
                let ask = one.ask.clone();
                drop(held);
                return self.withheld(&ask, &why, drawn, said);
            }
        };
        // The yes is for another line than the ask as it stands draws,
        // or its digest is of the file and the ask held is another,
        // as where the ask a line was drawn from is written back over
        // one drawn since: released, it ran a command and read an item
        // no line he read had named. The digest is of every field of
        // an ask, so the second test can't be met by a field no line
        // shows; it stands should an ask gain one. What was read is
        // how the file stands, so it is held from here and drawn
        // again. Where it is another ask than the one held, the
        // journal is told of it in words as of any ask taken in: it
        // named the first ask alone while the one written over it ran
        // (a council, 2026-12-13).
        let digest = row::digest_lasting(&now, &tree, self.lasts(&now, &tree).as_deref());
        if Some(digest.as_str()) != said["digest"].as_str() || one.ask != now {
            let ask = one.ask.clone();
            let taken = (ask != now).then(|| asked(&now));
            one.ask = now;
            one.tree = tree;
            drop(held);
            if let Some(taken) = taken {
                self.tell(6, &taken);
            }
            return self.moved(&ask, said);
        }
        // A yes before the line could be read is no yes to what it said,
        // and the ask waits on for one that is.
        if self
            .setting
            .least_shown_ms
            .is_some_and(|least| said["shown"].as_i64().is_none_or(|shown| shown < least))
        {
            return self.refusal("refused", "the line wasn't shown long enough", "unread");
        }
        if !self.mark(&id) {
            let why = "its mark can't be left";
            return self.couldnt("failed", why, why);
        }
        one.state = State::Releasing;
        one.since_ms = now_ms;
        let ask = one.ask.clone();
        // An ask from another machine makes no grant: the grants refuse
        // one, and its tree pins none.
        let granted = match (self.releaser.program(&ask), self.grants()) {
            (Some(program), Some(mut grants)) => {
                grants.grant(&ask, &tree, &program, now_ms).is_some()
            }
            _ => false,
        };
        drop(held);
        if granted {
            self.release_covered();
        }
        self.reading(&ask, Outcome::Released, said);
        self.changed();
        let engine = Arc::clone(self);
        std::thread::spawn(move || engine.run_released(&ask, &tree.checkout, false));
        json!({"releasing": true})
    }

    /// Reads the value and runs the command with it, then says what came
    /// of it, whether a grant released it rather than a yes of its own,
    /// and what it can't have done where its tree is `kept`. An ask
    /// whose command runs on the machine it was asked on has nothing
    /// run: its value is sealed to the key it names, and answered so.
    fn run_released(&self, ask: &Ask, kept: &Checkout, granted: bool) {
        let started = self.now();
        // A command that couldn't be made or run, or a value that
        // couldn't be sealed, is said to the session as it failed, and
        // to the person as what came of his yes.
        let value = self.releaser.read_value(ask);
        let unread = value.as_ref().err().map(|why| why.fault);
        let came_to = |person: &str| {
            let person = person.to_owned();
            move |session| Unread {
                session,
                person,
                fault: None,
            }
        };
        let done = value.and_then(|value| match ask.sealed() {
            Some((_, key)) => seal::sealed(ask, key, &value)
                .map(Done::Sealed)
                .map_err(came_to(UNSEALED)),
            None => self
                .ran(ask, &value)
                .map(|(exit, output, cut)| Done::Ran { exit, output, cut })
                .map_err(came_to(UNRUN)),
        });
        let (state, mut said) = match done {
            // His row says what came of his yes, the answer what the
            // session can do about it, and the journal that it failed,
            // for whoever keeps the machine.
            Err(why) => {
                let came = unread.map_or(Came::Unrun(&why.session), Came::Unread);
                let (level, said) = journalled(&ask.id, granted, &came);
                self.tell(level, &said);
                (
                    State::Failed { why: why.person },
                    json!({"state": "failed", "why": why.session}),
                )
            }
            Ok(Done::Ran { exit, output, cut }) => (
                State::Ran { exit },
                json!({"state": "ran", "exit": exit, "output": output, "cut": cut,
                       "why": if exit.is_none() { "stopped at the time limit" } else { "" }}),
            ),
            Ok(Done::Sealed(sealed)) => (
                State::Sealed,
                json!({"state": "sealed", "sealed": sealed, "why": ""}),
            ),
        };
        let mut notes: Vec<String> = granted.then(|| GRANTED.to_owned()).into_iter().collect();
        notes.extend(
            self.setting
                .says_commits
                .then(|| uncommitting(kept))
                .flatten()
                .map(str::to_owned),
        );
        if granted {
            said["granted"] = json!(true);
        }
        notes.extend(self.releaser.after(ask));
        if !notes.is_empty() {
            said["note"] = json!(notes.join(" "));
        }
        said["version"] = json!(ask::VERSION);
        said["id"] = json!(ask.id);
        said["started"] = json!(started);
        said["ended"] = json!(self.now());
        // A sealed value ran nothing here, so its line says no exit.
        let ended = match state {
            State::Sealed => format!("{} {}", ask.id, state.name()),
            _ => format!("{} {} {}", ask.id, state.name(), said["exit"]),
        };
        self.tell(6, &ended);
        // The answer is tried and the row said ended under the rows'
        // one lock, the answer first: a row that no longer says
        // releasing has its answer written, which whoever watches
        // the row reads next; and an answer the folder doesn't take
        // is owed from its try, so tried with the lock free, a look
        // that let it go for an ask gone found the row still
        // releasing and the row kept its id for its five minutes.
        let mut held = self.held();
        self.answer(&ask.id, &said);
        if let Some(one) = held.get_mut(&ask.id) {
            one.state = state;
            one.since_ms = self.now();
        }
        drop(held);
        self.changed();
    }

    /// Runs an ask's command under its time limit, its output and errors
    /// on one pipe read as it runs, so a command that says much can't
    /// stall on a full pipe; answers its exit (none where it was stopped)
    /// and its output, masked.
    fn ran(&self, ask: &Ask, value: &Secret) -> Result<(Option<i32>, String, bool), String> {
        let mut command = self.releaser.command(ask, value)?;
        let (mut reader, writer) =
            std::io::pipe().map_err(|why| format!("couldn't make its pipe: {why}"))?;
        let errors = writer
            .try_clone()
            .map_err(|why| format!("couldn't make its pipe: {why}"))?;
        command.stdin(Stdio::null()).stdout(writer).stderr(errors);
        let mut child = command
            .spawn()
            .map_err(|why| format!("couldn't run its command: {why}"))?;
        // The command keeps its own ends of the pipe; these let go of ours,
        // so the pipe closes once the command and what it started end.
        drop(command);
        let read = Arc::new(Mutex::new((Vec::new(), false)));
        let (done, finished) = mpsc::channel();
        {
            let read = Arc::clone(&read);
            std::thread::spawn(move || {
                let mut chunk = [0_u8; 8192];
                while let Ok(length) = reader.read(&mut chunk) {
                    if length == 0 {
                        break;
                    }
                    let mut kept = read.lock().unwrap_or_else(PoisonError::into_inner);
                    let room = MOST_READ_BYTES.saturating_sub(kept.0.len());
                    kept.0.extend_from_slice(&chunk[..length.min(room)]);
                    kept.1 |= length > room;
                }
                let _ = done.send(());
            });
        }
        let until = Instant::now() + Duration::from_secs(ask.minutes * 60);
        let exit = loop {
            match child.try_wait() {
                Ok(Some(status)) => break status.code(),
                Ok(None) if Instant::now() < until => std::thread::sleep(LOOKS_EVERY),
                _ => {
                    let _ = child.kill();
                    let _ = child.wait();
                    break None;
                }
            }
        };
        let _ = finished.recv_timeout(OUTPUT_LINGERS);
        let kept = read.lock().unwrap_or_else(PoisonError::into_inner);
        let (said, cut) = masked(&String::from_utf8_lossy(&kept.0), value.reveal());
        Ok((exit, said, cut || kept.1))
    }

    /// The launcher's refuse: the ask answered refused, if it still waits.
    pub fn refuse(&self, said: &Value) -> Value {
        let Some(id) = said["key"]
            .as_str()
            .and_then(|key| key.strip_prefix("ask:"))
        else {
            return self.refusal("refused", "no such ask", "gone");
        };
        let mut held = self.held();
        let Some(one) = held.get_mut(id).filter(|one| one.state == State::Waiting) else {
            return self.refusal("refused", "it's already answered", "answered");
        };
        one.state = State::Refused;
        one.since_ms = self.now();
        let id = id.to_owned();
        let ask = one.ask.clone();
        drop(held);
        self.reading(&ask, Outcome::Refused, said);
        self.answered(&id, "refused", "refused by Joel");
        self.changed();
        json!({"refused": true})
    }

    /// Asks' revoke: the grant the act names ended, so the same ask waits
    /// for Joel again.
    pub fn revoke(&self, said: &Value) -> Value {
        let id = said["key"]
            .as_str()
            .and_then(|key| key.strip_prefix("grant:"));
        let revoked = match (id, self.grants()) {
            (Some(id), Some(mut grants)) => grants.revoke(id),
            _ => false,
        };
        if !revoked {
            return self.refusal("refused", "no such grant", "grantGone");
        }
        self.tell(6, &format!("grant {} revoked", id.unwrap_or_default()));
        self.changed();
        json!({"revoked": true})
    }

    /// Every row as it stands, newest ask first, then each grant, and the
    /// summary.
    pub fn rows(&self) -> (Vec<Value>, Value) {
        let held = self.held();
        let mut asks: Vec<&Held> = held.values().collect();
        asks.sort_by_key(|one| std::cmp::Reverse(one.ask.asked_ms));
        let mut rows: Vec<Value> = asks
            .iter()
            .map(|one| {
                // Only a waiting ask's line says what a yes would last
                // for, since only it can be said yes to.
                let lasts = (one.state == State::Waiting)
                    .then(|| self.lasts(&one.ask, &one.tree))
                    .flatten();
                row::row_lasting(
                    one,
                    &self.setting.home,
                    &self.setting.words,
                    self.setting.says_commits,
                    lasts.as_deref(),
                )
            })
            .collect();
        if let Some(grants) = self.grants() {
            rows.extend(
                grants
                    .iter()
                    .map(|one| grant::row(one, &self.setting.words)),
            );
        }
        (rows, row::summary(&asks, &self.setting.words))
    }
}

/// Wakes whoever holds `changed` each time something moves in the asks
/// folder.
fn watch_folder(folder: &Path, changed: Sender<()>) -> std::io::Result<()> {
    let mut inotify = Inotify::init()?;
    inotify.watches().add(
        folder,
        WatchMask::CLOSE_WRITE | WatchMask::MOVED_TO | WatchMask::DELETE | WatchMask::MOVED_FROM,
    )?;
    std::thread::spawn(move || {
        let mut buffer = [0_u8; 4096];
        while inotify.read_events_blocking(&mut buffer).is_ok() {
            if changed.send(()).is_err() {
                break;
            }
        }
    });
    Ok(())
}
