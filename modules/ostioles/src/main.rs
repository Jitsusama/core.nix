//! The ostioles daemon: the one address a program asks about ostiole
//! windows: which are open, what each shows, and to show a cell in one
//! (Joel, 2026-12-14: "i want launcher integrations to bring things up in
//! ostiole instead of a new pi window").
//!
//! Each ostiole that runs serves one record of itself, a `window`, at a
//! socket of its own named for its process, in `portal/windows` of the
//! login's runtime folder. A program that asked each window would have
//! to find them, and one that keeps a connection open, as the shell
//! does, can't follow a name that moves from window to window. So this
//! follows every window's socket, holds their records, and serves them
//! all at one socket that stays, in the shell's daemon interface
//! (docs/daemons.md), each record under the key and with the fields its
//! window gave it.
//!
//! It reads nothing on a clock. The kernel says when a window's socket is
//! made or goes (folder.rs), each window says when its record moves
//! (follows.rs), and one loop here takes both and hands daemon-serve the
//! records whole, the window he touched last ahead (held.rs), and only
//! where what it took moved them.
//!
//! It takes one act, a show of a cell, which it passes to the window that
//! takes it and answers as that window did (show.rs). Each is answered on
//! a thread of its own from the windows as last listed, so a window slow
//! to answer holds up neither the loop nor the next ask, and with no
//! window open it's refused without waiting on anything. No more than
//! a few are passed on at once, and one past as many is refused at
//! once, so a program that asks them as fast as it can spends no more
//! threads than that.
//!
//! A show is the person's own press, so before one is passed on the
//! process that asked is read, as the kernel names it, and one that runs
//! for a pi session is refused (../who-asked). The journal is told who
//! asked a show and how it was answered: each one passed on, and the
//! refused ones paced by their kind (told.rs). What is open is
//! anyone's of his account to read, as its socket's mode has it.
//!
//! A window reads who passed it a show in the same way, and that is
//! this daemon. Started by a session's command it carries what one
//! does, and every show it passes on is refused, so as it starts it
//! reads itself and says so to the journal once.
//!
//! Its socket is answered only once what is open when it starts has been
//! heard, each window's record or its watch's end: asked for the windows
//! as it starts, it says the ones there are rather than none, or some.
//! A watch that isn't answered ends in a second (follows.rs), so one
//! window that doesn't answer holds its first answer no longer than
//! that, and a name laid since the folder was first listed holds it not
//! at all. An ask sent meanwhile waits on the socket, as one sent while
//! systemd starts it does.
//!
//! A socket is a window's only where the process that listens on it is
//! the one it's named for (socket.rs), and no more than a few hundred are
//! followed at once, so a program that lays names in the windows' folder
//! neither poses as a window nor spends the daemon's threads. A name
//! past as many waits its turn, and is followed as a following ends:
//! one given up frees its place, so names followed no longer keep no
//! window out. A place is a thread's, and is held until its thread has
//! said it ended, however long since its socket went. What that program
//! makes the daemon tell the journal is paced by its kind (journal.rs),
//! so it crowds the journal no more.
//! What it can still do is lay a socket under its own number and say
//! any record there that names it: each that reads otherwise than its
//! last is told to every watcher, as fast as the loop takes them and no
//! faster (lib.rs), and a watcher that falls far enough behind them is
//! hung up on by what serves it, and must ask anew.

use std::collections::{BTreeMap, BTreeSet};
use std::io;
use std::os::unix::net::UnixStream;
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::sync::mpsc::{self, SyncSender};
use std::sync::{Arc, Mutex, PoisonError};

use daemon_serve::serve::{self, Shared};
use ostioles::caller;
use ostioles::follows::{self, Stop, Window};
use ostioles::held::Windows;
use ostioles::interface::DOMAIN;
use ostioles::journal::Journal;
use ostioles::show::{self, SHOW};
use ostioles::{Heard, MOST, UNTAKEN, told};
use rustix::process::getuid;
use serde_json::{Value, json};
use terminal_kit::{Exit, Failure, Help};

/// The priorities of what the loop tells the journal, as systemd reads
/// them off a line's start.
const ERROR: u8 = 3;
const WARNING: u8 = 4;

/// What `ostioles --help` says: how its unit runs it, and how it ends.
fn help() -> Help {
    Help::new(
        "ostioles",
        "the one address a program asks about ostiole windows",
    )
    .example(
        "ostioles SOCKET",
        "the windows of the login's runtime folder",
    )
    .example(
        "ostioles SOCKET --windows FOLDER",
        "as its unit runs it, the windows' sockets in FOLDER",
    )
    .argument("<socket>", "where programs ask, unless systemd hands one")
    .option(
        "--windows FOLDER",
        "where each window's own socket is, named for its process",
    )
    .exit(Exit::Failed, "its socket couldn't be listened on")
    .exit(Exit::Config, "no folder of windows was named or found")
}

/// What its unit hands it.
struct Asked {
    socket: PathBuf,
    windows: PathBuf,
}

/// Its socket and the windows' folder, from what its unit hands it; the
/// folder is the login's own where none is named.
fn asked(args: &[String], runtime: Option<PathBuf>) -> Result<Asked, Failure> {
    let mut args = args.iter().cloned();
    let (mut socket, mut windows) = (None, None);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--windows" => {
                let folder = args.next().ok_or_else(|| {
                    Failure::new(
                        Exit::Usage,
                        "--windows takes the folder of windows after it",
                    )
                    .try_this("ostioles SOCKET --windows FOLDER")
                })?;
                windows = Some(PathBuf::from(folder));
            }
            _ if socket.is_none() => socket = Some(PathBuf::from(arg)),
            _ => {
                return Err(Failure::new(
                    Exit::Usage,
                    "ostioles takes one socket, and a second word came after it",
                )
                .try_this("ostioles SOCKET --windows FOLDER"));
            }
        }
    }
    let socket = socket.ok_or_else(|| {
        Failure::new(Exit::Usage, "ostioles takes a socket to answer on")
            .try_this("ostioles --help")
    })?;
    let windows = windows
        .or_else(|| runtime.map(|runtime| runtime.join("portal/windows")))
        .ok_or_else(|| {
            Failure::new(Exit::Config, "it was told no folder of windows")
                .because("XDG_RUNTIME_DIR names no runtime folder")
                .try_this("ostioles SOCKET --windows FOLDER")
        })?;
    Ok(Asked { socket, windows })
}

fn main() -> ExitCode {
    terminal_kit::main(&help(), env!("CARGO_PKG_VERSION"), |context| {
        let runtime = std::env::var_os("XDG_RUNTIME_DIR").map(PathBuf::from);
        hold(asked(&context.args, runtime)?)
    })
}

/// How the windows' folder stands.
#[derive(Debug, PartialEq, Eq)]
enum Folder {
    /// It hasn't said what is in it yet.
    Starting,
    /// It is watched.
    Watched,
    /// It can't be watched, and why.
    Unwatched(String),
}

/// What starts a following on a thread of its own, or says why none
/// could be started.
type Follow = fn(Window, SyncSender<Heard>, Arc<Journal>) -> io::Result<()>;

/// What the loop holds.
struct Daemon {
    /// Where each window's socket is.
    sockets: PathBuf,
    folder: Folder,
    windows: Windows,
    /// Each following that runs, by its window's process: which
    /// following of it, and what stops it once its socket went.
    stops: BTreeMap<u32, (u64, Arc<Stop>)>,
    /// Each following told to stop, its socket having gone, whose
    /// thread hasn't said it ended: it holds its place until it has,
    /// since one stopped as it connects runs on for as long as that
    /// is waited on.
    leaving: BTreeSet<(u32, u64)>,
    /// The names found while [`MOST`] followings ran, or that no
    /// thread could be started for, each followed as one ends, the
    /// lowest first. As many as the folder holds names.
    waiting: BTreeSet<u32>,
    /// Where each following hands what it hears.
    tell: SyncSender<Heard>,
    journal: Arc<Journal>,
    /// What starts each following.
    follow: Follow,
}

impl Daemon {
    /// Takes one thing heard, answering whether what is served may read
    /// otherwise for it: a window's record, or how the folder stands.
    fn take(&mut self, heard: Heard) -> bool {
        match heard {
            Heard::Open(open) => {
                let mut moved = self.folder != Folder::Watched;
                self.folder = Folder::Watched;
                // As many names as any program of his account laid
                // there, each looked for among them.
                let open: BTreeSet<u32> = open.into_iter().collect();
                self.waiting.retain(|process| open.contains(process));
                for process in self.windows.followed() {
                    if !open.contains(&process) {
                        moved |= self.went(process);
                    }
                }
                for process in open {
                    self.came(process);
                }
                self.windows.listed();
                moved
            }
            Heard::Came(process) => {
                self.came(process);
                false
            }
            Heard::Went(process) => self.went(process),
            Heard::Unwatched(why) => {
                let unwatched = Folder::Unwatched(why);
                let moved = self.folder != unwatched;
                // Each reason is a kind of its own: said as one kind,
                // the reason it went by would hold back the one it
                // stays unwatched for, which is tried and said the
                // same every two seconds after and so never said.
                if moved && let Folder::Unwatched(why) = &unwatched {
                    self.journal.say(WARNING, why, why.clone());
                }
                self.folder = unwatched;
                moved
            }
            Heard::Said {
                process,
                turn,
                answer,
            } => self.windows.said(process, turn, &answer),
            Heard::Ended { process, turn } => self.windows.ended(process, turn),
            Heard::Left { process, turn } => {
                self.left(process, turn);
                false
            }
        }
    }

    /// How many places among the [`MOST`] are taken: a thread each,
    /// running or told to stop and yet to end.
    fn taken(&self) -> usize {
        self.stops.len() + self.leaving.len()
    }

    /// Follows the window of `process`, unless it was found already; it
    /// waits its turn while as many are followed as may be, and where
    /// no thread could be started for it.
    fn came(&mut self, process: u32) {
        if self.taken() >= MOST {
            if !self.stops.contains_key(&process) && self.waiting.insert(process) {
                let waits = format!(
                    "{MOST} windows are followed, so the socket named for process {process} \
                     waits until one of them is followed no longer"
                );
                self.journal.say(WARNING, "waits its turn", waits);
            }
            return;
        }
        if self.followed(process) {
            self.waiting.remove(&process);
        } else {
            self.waiting.insert(process);
        }
    }

    /// Starts a following of `process`'s window, unless it was found
    /// already, answering whether it is followed now.
    fn followed(&mut self, process: u32) -> bool {
        let Some(turn) = self.windows.found(process) else {
            return true;
        };
        let stop = Arc::new(Stop::default());
        self.stops.insert(process, (turn, Arc::clone(&stop)));
        let window = Window {
            socket: self.sockets.join(process.to_string()),
            process,
            turn,
            stop,
        };
        let journal = Arc::clone(&self.journal);
        if let Err(why) = (self.follow)(window, self.tell.clone(), journal) {
            let unfollowed = format!(
                "the window of process {process} isn't followed yet, since no thread could \
                 be started for it: {why}; it is tried again as a following ends or a socket \
                 goes"
            );
            self.journal.say(ERROR, "no thread", unfollowed);
            self.stops.remove(&process);
            self.windows.went(process);
            return false;
        }
        true
    }

    /// Lets the window of `process` go, its socket having gone,
    /// answering whether it was followed.
    fn went(&mut self, process: u32) -> bool {
        if let Some((turn, stop)) = self.stops.remove(&process) {
            stop.now();
            self.leaving.insert((process, turn));
        }
        let followed = self.windows.went(process);
        self.waiting.remove(&process);
        self.next();
        followed
    }

    /// Takes the following `turn` of `process`'s window as ended, its
    /// place free for a window that waits. Where it ended by itself,
    /// what it held of the window stays as it left it: the name is
    /// still there, and is tried again only once its socket went and
    /// came anew.
    fn left(&mut self, process: u32, turn: u64) {
        let its = |(running, _): &(u64, Arc<Stop>)| *running == turn;
        if self.leaving.remove(&(process, turn)) {
            self.next();
        } else if self.stops.get(&process).is_some_and(its) {
            self.stops.remove(&process);
            self.next();
        }
    }

    /// Follows the windows that wait, the lowest first, for as long as
    /// there is a place and a thread to be had.
    fn next(&mut self) {
        while self.taken() < MOST {
            let Some(&process) = self.waiting.first() else {
                return;
            };
            // Where no thread could be started the next would want
            // one as much, and all that wait are tried again as a
            // following ends or a socket goes.
            if !self.followed(process) {
                return;
            }
            self.waiting.remove(&process);
        }
    }

    /// Whether what was open as it started has been heard: the folder
    /// has said what is in it, or that it can't, and each window that
    /// was there then has answered or ended its watch.
    fn settled(&self) -> bool {
        self.folder != Folder::Starting && self.windows.all_heard()
    }

    /// How its one source stands, the folder of the windows' sockets.
    fn sources(&self) -> Value {
        let windows = match &self.folder {
            Folder::Starting => json!({"state": "starting"}),
            Folder::Watched => json!({"state": "answering"}),
            Folder::Unwatched(why) => json!({"state": "not answering", "reason": why}),
        };
        json!({"windows": windows})
    }
}

/// Follows the windows and answers the socket for as long as it runs.
fn hold(asked: Asked) -> Result<(), Failure> {
    let Asked { socket, windows } = asked;
    let listener = serve::listen(&socket).map_err(|why| {
        Failure::new(
            Exit::Failed,
            format!("it couldn't listen on {}", socket.display()),
        )
        .because(why.to_string())
    })?;
    // The windows as last listed, which a show is answered from.
    let listed: Arc<Mutex<Vec<Value>>> = Arc::default();
    let journal: Arc<Journal> = Arc::default();
    // Read as a window will read it, each time it passes a show on.
    let own = caller::judged(
        Path::new(caller::PROCESSES),
        getuid().as_raw(),
        std::process::id(),
    );
    if let Some(a_sessions) = told::started(own.as_ref().err()) {
        journal.tell(WARNING, &a_sessions);
    }
    let show = {
        let (sockets, listed) = (windows.clone(), Arc::clone(&listed));
        let journal = Arc::clone(&journal);
        // The shows passed on now, over every asker's.
        let waiting = show::Waiting::default();
        Box::new(move |asked: &Value, stream: &UnixStream| {
            let by = caller::asker(stream);
            let (said, of) = if let Some(why) = &by.refused {
                (caller::refusal(why), None)
            } else {
                let windows = listed
                    .lock()
                    .unwrap_or_else(PoisonError::into_inner)
                    .clone();
                show::shown(&sockets, &windows, asked, show::WAITS, &waiting)
            };
            told::tell(&journal, &by, asked, &said, of);
            Some(said)
        })
    };
    // A show is its one ask of its own, answered by who asked it.
    let shared = Shared::new(DOMAIN, Box::new(|_: &Value| None));
    shared.peered(&[SHOW], show);
    shared.slow(&[SHOW]);
    let (tell, told) = mpsc::sync_channel(UNTAKEN);
    ostioles::folder::watch(windows.clone(), tell.clone());
    let mut daemon = Daemon {
        sockets: windows,
        folder: Folder::Starting,
        windows: Windows::default(),
        stops: BTreeMap::new(),
        leaving: BTreeSet::new(),
        waiting: BTreeSet::new(),
        tell,
        journal,
        follow: follows::follow,
    };
    // The socket, until it's answered.
    let mut unanswered = Some(listener);
    while let Ok(heard) = told.recv() {
        if daemon.take(heard) {
            let records = daemon.windows.records();
            listed
                .lock()
                .unwrap_or_else(PoisonError::into_inner)
                .clone_from(&records);
            shared.change(records, daemon.sources());
        }
        // Asked each time, since a window heard settles it and moves
        // nothing served where its watch only ended.
        if daemon.settled()
            && let Some(listener) = unanswered.take()
        {
            serve::accept(Arc::clone(&shared), listener);
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn words(args: &[&str]) -> Vec<String> {
        args.iter().map(|&arg| arg.to_owned()).collect()
    }

    #[test]
    fn the_windows_are_the_logins_own_where_none_is_named() {
        let asked = asked(
            &words(&["/run/daemons/ostioles.sock"]),
            Some("/run/user/1000".into()),
        )
        .expect("a socket and a runtime folder are enough");

        assert_eq!(asked.socket, PathBuf::from("/run/daemons/ostioles.sock"));
        assert_eq!(
            asked.windows,
            PathBuf::from("/run/user/1000/portal/windows")
        );
    }

    #[test]
    fn a_folder_named_is_taken_over_the_logins() {
        let asked = asked(
            &words(&["socket", "--windows", "/tmp/windows"]),
            Some("/run/user/1000".into()),
        )
        .expect("a socket and a folder are enough");

        assert_eq!(asked.windows, PathBuf::from("/tmp/windows"));
    }

    #[test]
    fn no_socket_is_asked_wrongly() {
        let refused = asked(&[], Some("/run/user/1000".into())).err();

        assert_eq!(refused.map(|failure| failure.exit), Some(Exit::Usage));
    }

    #[test]
    fn no_folder_named_or_found_is_a_wrong_configuration() {
        let refused = asked(&words(&["socket"]), None).err();

        assert_eq!(refused.map(|failure| failure.exit), Some(Exit::Config));
    }

    #[test]
    fn the_windows_flag_with_no_folder_after_it_is_asked_wrongly() {
        let refused = asked(
            &words(&["socket", "--windows"]),
            Some("/run/user/1000".into()),
        )
        .err();

        assert_eq!(
            refused.map(|failure| failure.exit),
            Some(Exit::Usage),
            "the login's folder was followed in place of the one meant"
        );
    }

    #[test]
    fn a_word_past_the_socket_is_asked_wrongly() {
        let refused = asked(
            &words(&["socket", "/tmp/windows"]),
            Some("/run/user/1000".into()),
        )
        .err();

        assert_eq!(
            refused.map(|failure| failure.exit),
            Some(Exit::Usage),
            "a word it takes nothing by was passed over"
        );
    }

    /// A daemon that has heard nothing yet, over a folder no socket is
    /// in, so each window it's told of is found and its following ends
    /// by itself.
    fn daemon() -> Daemon {
        // What its followings hand on is heard by no loop here.
        let (tell, _) = mpsc::sync_channel(UNTAKEN);
        Daemon {
            sockets: PathBuf::from("/nowhere/portal/windows"),
            folder: Folder::Starting,
            windows: Windows::default(),
            stops: BTreeMap::new(),
            leaving: BTreeSet::new(),
            waiting: BTreeSet::new(),
            tell,
            journal: Arc::default(),
            follow: follows::follow,
        }
    }

    /// A following no thread can be started for.
    fn unstarted(_: Window, _: SyncSender<Heard>, _: Arc<Journal>) -> io::Result<()> {
        Err(io::Error::other("no thread is to be had"))
    }

    /// The most windows followed at once, as a process's number.
    fn most() -> u32 {
        u32::try_from(MOST).expect("the most followed is a small number")
    }

    /// The processes whose followings run.
    fn running(daemon: &Daemon) -> Vec<u32> {
        daemon.stops.keys().copied().collect()
    }

    #[test]
    fn no_more_windows_are_followed_at_once_than_may_be() {
        let mut daemon = daemon();

        daemon.take(Heard::Open((1..=most() + 40).collect()));

        assert_eq!(running(&daemon), (1..=most()).collect::<Vec<u32>>());
        assert_eq!(daemon.waiting.len(), 40, "the rest wait their turn");
    }

    #[test]
    fn a_window_that_waits_is_followed_once_one_whose_socket_went_has_ended() {
        let mut daemon = daemon();
        daemon.take(Heard::Open((1..=most() + 2).collect()));

        daemon.take(Heard::Went(1));
        assert!(
            !running(&daemon).contains(&(most() + 1)),
            "one that waited was followed while the thread of the one that went still ran"
        );
        daemon.take(Heard::Left {
            process: 1,
            turn: 1,
        });

        assert!(
            running(&daemon).contains(&(most() + 1)),
            "the first that waited wasn't followed once there was room"
        );
        assert_eq!(running(&daemon).len(), MOST, "one waits on");
    }

    #[test]
    fn a_window_no_thread_could_be_started_for_is_followed_once_one_can_be() {
        let mut daemon = daemon();
        daemon.follow = unstarted;
        daemon.take(Heard::Open(vec![1, 2]));
        daemon.follow = follows::follow;

        // Another's socket went, which is when those that wait are tried.
        daemon.take(Heard::Came(3));
        daemon.take(Heard::Went(3));

        assert_eq!(
            running(&daemon),
            [1, 2],
            "a window no thread could be started for was never tried again"
        );
    }

    #[test]
    fn a_following_that_ended_frees_its_place_for_one_that_waits() {
        let mut daemon = daemon();
        daemon.take(Heard::Open((1..=most() + 1).collect()));

        // The following of the second, the second begun, has ended.
        daemon.take(Heard::Left {
            process: 2,
            turn: 2,
        });

        assert!(
            !running(&daemon).contains(&2) && running(&daemon).contains(&(most() + 1)),
            "a name followed no longer kept the one that waited out"
        );
        assert!(
            daemon.windows.followed().contains(&2),
            "the name is still in the folder, and isn't tried anew"
        );
    }

    #[test]
    fn an_earlier_following_that_ended_frees_no_place() {
        let mut daemon = daemon();
        daemon.take(Heard::Open(vec![1, 2]));
        // The second's socket went and came, so it is followed anew
        // while the thread of its first following still runs.
        daemon.take(Heard::Went(2));
        daemon.take(Heard::Came(2));

        daemon.take(Heard::Left {
            process: 2,
            turn: 2,
        });

        assert!(
            running(&daemon).contains(&2),
            "the following that runs was taken as the one that ended"
        );
    }

    #[test]
    fn a_window_that_waited_and_went_is_never_followed() {
        let mut daemon = daemon();
        daemon.take(Heard::Open((1..=most() + 1).collect()));

        daemon.take(Heard::Went(most() + 1));
        daemon.take(Heard::Went(1));

        assert_eq!(running(&daemon), (2..=most()).collect::<Vec<u32>>());
    }

    /// What the window of `process` answers its watch, touched at
    /// `touched`.
    fn said(process: u32, turn: u64, touched: u64) -> Heard {
        let record = json!({"key": format!("window:{process}"), "kind": "window",
            "process": process, "touched": touched});
        Heard::Said {
            process,
            turn,
            answer: json!({"id": 2, "records": [record]}),
        }
    }

    #[test]
    fn what_is_served_moves_only_as_a_record_or_the_folder_does() {
        let mut daemon = daemon();

        assert!(
            daemon.take(Heard::Open(vec![7])),
            "a folder watched from now moved nothing served"
        );
        assert!(
            daemon.take(said(7, 1, 1000)),
            "a window's first record moved nothing served"
        );
        assert!(
            !daemon.take(said(7, 1, 1000)),
            "a record said as it read is served anew"
        );
        assert!(
            daemon.take(said(7, 1, 2000)),
            "a record that reads otherwise moved nothing served"
        );
        assert!(
            !daemon.take(Heard::Came(8)),
            "a window with no record yet is served anew"
        );
        assert!(
            !daemon.take(Heard::Left {
                process: 8,
                turn: 2,
            }),
            "a following that ended is served anew"
        );
        assert!(
            daemon.take(Heard::Went(7)),
            "a window that went moved nothing served"
        );
    }

    #[test]
    fn a_folder_unwatched_for_the_same_reason_again_moves_nothing_served() {
        let mut daemon = daemon();
        let unwatched = || Heard::Unwatched("the folder is a link".to_owned());

        assert!(daemon.take(unwatched()), "its reason is served");

        assert!(
            !daemon.take(unwatched()),
            "the same reason is served anew every two seconds"
        );
    }

    #[test]
    fn nothing_is_settled_until_the_folder_says_what_is_in_it() {
        let mut daemon = daemon();
        assert!(!daemon.settled(), "it settled having heard nothing");
        assert_eq!(daemon.sources(), json!({"windows": {"state": "starting"}}));

        daemon.take(Heard::Open(Vec::new()));

        assert!(
            daemon.settled(),
            "a folder with no window in it is all heard"
        );
        assert_eq!(daemon.sources(), json!({"windows": {"state": "answering"}}));
    }

    #[test]
    fn a_window_found_is_waited_on_until_its_watch_says_or_ends() {
        let mut daemon = daemon();

        daemon.take(Heard::Open(vec![7]));
        assert!(
            !daemon.settled(),
            "it settled before its one window was heard"
        );
        daemon.take(Heard::Ended {
            process: 7,
            turn: 1,
        });

        assert!(daemon.settled(), "a window whose watch ended is heard");
    }

    #[test]
    fn a_window_that_came_since_the_folder_was_listed_holds_up_no_first_answer() {
        let mut daemon = daemon();
        daemon.take(Heard::Open(vec![7]));

        daemon.take(Heard::Came(8));
        daemon.take(Heard::Ended {
            process: 7,
            turn: 1,
        });

        assert!(
            daemon.settled(),
            "a window that came since held up the answer of what was open at the start"
        );
    }

    #[test]
    fn a_folder_listed_anew_lets_go_what_is_no_longer_in_it() {
        let mut daemon = daemon();
        daemon.take(Heard::Open(vec![7, 8]));

        daemon.take(Heard::Open(vec![8, 9]));

        assert_eq!(daemon.windows.followed(), [8, 9]);
    }

    #[test]
    fn a_folder_that_cant_be_watched_is_said_with_why_and_holds_up_no_answer() {
        let mut daemon = daemon();

        daemon.take(Heard::Unwatched("the folder is a link".to_owned()));

        assert_eq!(
            daemon.sources(),
            json!({"windows": {"state": "not answering", "reason": "the folder is a link"}})
        );
        assert!(
            daemon.settled(),
            "a folder that can't be watched is all heard"
        );
    }
}
