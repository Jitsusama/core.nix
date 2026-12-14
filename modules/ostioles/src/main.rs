//! The ostioles daemon: the one address a program asks about ostiole
//! windows: which are open and what each shows (Joel, 2026-12-14: "i want launcher integrations to bring things up in
//! ostiole instead of a new pi window").
//!
//! Each ostiole that runs serves one record of itself, a `window`, at a
//! socket of its own named for its process, in `portal/windows` of the
//! login's runtime folder. A program that asked each window would have to find them, and one that
//! keeps a connection open, as the shell does, can't follow a name that
//! moves from window to window. So this follows every window's socket,
//! holds their records, and serves them all at one socket that stays,
//! in the shell's daemon interface (docs/daemons.md), each record under
//! the key and with the fields its window gave it.
//!
//! It reads nothing on a clock. The kernel says when a window's socket is
//! made or goes (folder.rs), each window says when its record moves
//! (follows.rs), and one loop here takes both and hands daemon-serve the
//! records whole, the window he touched last ahead (held.rs). It takes no
//! act yet: a cell is still shown in a window by that window's own door.
//!
//! Its socket is answered only once what is open when it starts has been
//! heard, each window's record or its watch's end, or a fifth of a second
//! has gone: asked for the windows as it starts, it says the ones there
//! are rather than none, and one window that doesn't answer holds its
//! first answer no longer than that. An ask sent meanwhile waits on the
//! socket, as one sent while systemd starts it does.

use std::path::PathBuf;
use std::process::ExitCode;

use daemon_serve::serve::{self, Shared};
use ostioles::interface::DOMAIN;
use serde_json::json;
use terminal_kit::{Exit, Failure, Help};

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
    let (mut named, mut windows) = (Vec::new(), None);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--windows" => windows = args.next().map(PathBuf::from),
            _ => named.push(arg),
        }
    }
    let socket = named.into_iter().next().map(PathBuf::from).ok_or_else(|| {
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

/// Answers the socket for as long as it runs, following no window yet.
fn hold(asked: Asked) -> Result<(), Failure> {
    let Asked { socket, windows: _ } = asked;
    let listener = serve::listen(&socket).map_err(|why| {
        Failure::new(
            Exit::Failed,
            format!("it couldn't listen on {}", socket.display()),
        )
        .because(why.to_string())
    })?;
    let shared = Shared::new(DOMAIN, Box::new(|_| None));
    shared.change(Vec::new(), json!({"windows": {"state": "starting"}}));
    serve::accept(shared, listener);
    loop {
        std::thread::park();
    }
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
}
