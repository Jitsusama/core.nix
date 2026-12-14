//! The ostioles daemon: the one address a program asks about ostiole
//! windows: which are open and what each shows (Joel, 2026-12-14: "i
//! want launcher integrations to bring things up in ostiole instead of a
//! new pi window").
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
//! records whole, the window he touched last ahead (held.rs). It takes no
//! act yet: a cell is still shown in a window by that window's own door.
//!
//! Its socket is answered only once what is open when it starts has been
//! heard, each window's record or its watch's end: asked for the windows
//! as it starts, it says the ones there are rather than none, or some.
//! A watch that isn't answered ends in a second (follows.rs), so one
//! window that doesn't answer holds its first answer no longer than
//! that. An ask sent meanwhile waits on the socket, as one sent while
//! systemd starts it does.
//!
//! A socket is a window's only where the process that listens on it is
//! the one it's named for (socket.rs), and no more than a few hundred are
//! followed at once, so a program that lays names in the windows' folder
//! neither poses as a window nor spends the daemon's threads.

use std::collections::BTreeMap;
use std::path::PathBuf;
use std::process::ExitCode;
use std::sync::Arc;
use std::sync::mpsc::{self, Sender};

use daemon_serve::serve::{self, Shared};
use ostioles::Heard;
use ostioles::follows::{self, Stop, Window};
use ostioles::held::Windows;
use ostioles::interface::DOMAIN;
use serde_json::{Value, json};
use terminal_kit::{Exit, Failure, Help};

/// The most windows followed at once, which is far past how many he
/// opens: each is a thread and a connection, and the names in the
/// windows' folder are any program's of his account to lay.
const MOST: usize = 256;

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

/// What the loop holds.
struct Daemon {
    /// Where each window's socket is.
    sockets: PathBuf,
    folder: Folder,
    windows: Windows,
    /// What stops each window's following once its socket went.
    stops: BTreeMap<u32, Arc<Stop>>,
    /// Where each following hands what it hears.
    tell: Sender<Heard>,
    /// Whether the journal was told a window isn't followed for there
    /// being [`MOST`] already, so it's told once and not for each.
    full: bool,
}

impl Daemon {
    /// Takes one thing heard.
    fn take(&mut self, heard: Heard) {
        match heard {
            Heard::Open(open) => {
                self.folder = Folder::Watched;
                for process in self.windows.followed() {
                    if !open.contains(&process) {
                        self.went(process);
                    }
                }
                for process in open {
                    self.came(process);
                }
            }
            Heard::Came(process) => self.came(process),
            Heard::Went(process) => self.went(process),
            Heard::Unwatched(why) => {
                let unwatched = Folder::Unwatched(why);
                if self.folder != unwatched
                    && let Folder::Unwatched(why) = &unwatched
                {
                    eprintln!("<4>ostioles: {why}");
                }
                self.folder = unwatched;
            }
            Heard::Said {
                process,
                turn,
                answer,
            } => {
                self.windows.said(process, turn, &answer);
            }
            Heard::Ended { process, turn } => {
                self.windows.ended(process, turn);
            }
        }
    }

    /// Follows the window of `process`, unless it's followed already or
    /// as many are followed as may be.
    fn came(&mut self, process: u32) {
        if self.stops.len() >= MOST && !self.stops.contains_key(&process) {
            if !self.full {
                eprintln!(
                    "<4>ostioles: {MOST} windows are followed, so the socket named for \
                     process {process}, and any more made while they are, isn't"
                );
            }
            self.full = true;
            return;
        }
        let Some(turn) = self.windows.found(process) else {
            return;
        };
        let stop = Arc::new(Stop::default());
        self.stops.insert(process, Arc::clone(&stop));
        let window = Window {
            socket: self.sockets.join(process.to_string()),
            process,
            turn,
            stop,
        };
        if let Err(why) = follows::follow(window, self.tell.clone()) {
            eprintln!(
                "<3>ostioles: the window of process {process} isn't followed, since no \
                 thread could be started for it: {why}"
            );
            self.went(process);
        }
    }

    /// Lets the window of `process` go, its socket having gone.
    fn went(&mut self, process: u32) {
        if let Some(stop) = self.stops.remove(&process) {
            stop.now();
        }
        self.windows.went(process);
    }

    /// Whether what is open has been heard: the folder has said what is
    /// in it, or that it can't, and each window there has answered or
    /// ended its watch.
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
    let shared = Shared::new(DOMAIN, Box::new(|_| None));
    let (tell, told) = mpsc::channel();
    ostioles::folder::watch(windows.clone(), tell.clone());
    let mut daemon = Daemon {
        sockets: windows,
        folder: Folder::Starting,
        windows: Windows::default(),
        stops: BTreeMap::new(),
        tell,
        full: false,
    };
    // The socket, until it's answered.
    let mut unanswered = Some(listener);
    while let Ok(heard) = told.recv() {
        daemon.take(heard);
        shared.change(daemon.windows.records(), daemon.sources());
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
        let (tell, _) = mpsc::channel();
        Daemon {
            sockets: PathBuf::from("/nowhere/portal/windows"),
            folder: Folder::Starting,
            windows: Windows::default(),
            stops: BTreeMap::new(),
            tell,
            full: false,
        }
    }

    #[test]
    fn no_more_windows_are_followed_than_may_be() {
        let mut daemon = daemon();
        let most = u32::try_from(MOST).expect("the most followed is a small number");

        daemon.take(Heard::Open((1..=most + 40).collect()));

        assert_eq!(daemon.windows.followed().len(), MOST);
        daemon.take(Heard::Went(1));
        daemon.take(Heard::Came(most + 1));
        assert!(
            daemon.windows.followed().contains(&(most + 1)),
            "one that came once there was room wasn't followed"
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
