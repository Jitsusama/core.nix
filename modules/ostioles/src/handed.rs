//! What the daemon's unit hands it: the socket it answers on and the
//! folder the windows' sockets are in, read from its words, and what
//! `ostioles --help` says of them.

use std::path::PathBuf;

use terminal_kit::{Exit, Failure, Help};

/// What `ostioles --help` says: how its unit runs it, and how it ends.
#[must_use]
pub fn help() -> Help {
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

/// Whether its unit started it, which is where systemd hands this
/// process a socket: `listen_pid` and `listen_fds` are what the
/// environment says under `LISTEN_PID` and `LISTEN_FDS`, read as the
/// socket itself is taken by them (../daemon-serve). Started any other
/// way it makes its socket itself, over whatever stood at that name.
#[must_use]
pub fn by_its_unit(listen_pid: Option<&str>, listen_fds: Option<&str>, own: u32) -> bool {
    let number = |said: Option<&str>| said.and_then(|said| said.parse::<u32>().ok());
    number(listen_pid) == Some(own) && number(listen_fds).is_some_and(|handed| handed >= 1)
}

/// What its unit hands it.
pub struct Asked {
    pub socket: PathBuf,
    pub windows: PathBuf,
}

/// Its socket and the windows' folder, from what its unit hands it; the
/// folder is the login's own where none is named.
///
/// # Errors
///
/// Says how it was asked wrongly: with no socket, a second word past
/// it, `--windows` with no folder after it, or no folder named or
/// found.
pub fn asked(args: &[String], runtime: Option<PathBuf>) -> Result<Asked, Failure> {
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

#[cfg(test)]
mod tests {
    use super::*;

    fn words(args: &[&str]) -> Vec<String> {
        args.iter().map(|&arg| arg.to_owned()).collect()
    }

    #[test]
    fn its_unit_started_it_only_where_a_socket_is_handed_to_this_process() {
        let handed = |pid, fds| by_its_unit(pid, fds, 4312);

        assert!(handed(Some("4312"), Some("1")), "one handed its socket");
        for (pid, fds, why) in [
            (None, None, "one started by hand"),
            (Some("900"), Some("1"), "a socket handed to its starter"),
            (Some("4312"), Some("0"), "one handed none"),
            (Some("4312"), None, "one told of no socket"),
            (Some("its own"), Some("1"), "a number that reads as none"),
        ] {
            assert!(!handed(pid, fds), "{why} reads as started by its unit");
        }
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
}
