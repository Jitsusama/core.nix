//! What other programs of this machine say for Health's Spec and Asked
//! For, followed beside the node's watches (measured.rs): cadence's
//! headlines, on its socket among the daemons' (heads.rs), and open
//! work's count, in the state folder (`open_work.rs`), each where
//! systemd's own `%t` and `%S` put it for the unit that writes it.
//!
//! Whether each is on this machine at all is told with it: cadence's
//! socket is held by systemd from login where cadence is installed, so
//! its file there as the daemon starts says so, and open work's count
//! says so by being heard. A source that isn't here leaves Health
//! nothing to wait for and counts for nothing in Asked For, where one
//! that is here and quiet is unread.

use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::mpsc::Sender;
use std::thread;

use crate::holds::Wanted;
use crate::measured::Told;
use crate::{heads, open_work};

/// Follows cadence's headlines while a place shows Health, and open
/// work's count, telling `told` each. A machine with no runtime folder
/// has no headlines and one with no home no count, each of which the
/// journal is told as the daemon starts. Both checks are unread too
/// where the daemon follows no node, as this is begun beside the
/// node's watches: a machine in no realm has no agents for Health to
/// be of.
pub fn follow(told: &Sender<Told>) {
    let (socket, count) = beside(|named| std::env::var_os(named));
    for line in unfound(socket.is_some(), count.is_some()) {
        eprintln!("{line}");
    }
    if let Some(socket) = socket {
        let shown = Arc::new(Wanted::default());
        let (there, line) = here(&socket);
        if let Some(line) = line {
            eprintln!("{line}");
        }
        if told.send(Told::Shows(Arc::clone(&shown), there)).is_ok() {
            let told = told.clone();
            thread::spawn(move || {
                heads::follow(&socket, &shown, |said| {
                    told.send(Told::Cadence(said)).is_ok()
                });
            });
        }
    }
    if let Some(count) = count {
        let (file, hearer) = (count.clone(), told.clone());
        let followed = open_work::follow(count, move |count| {
            hearer.send(Told::OpenWork(count)).is_ok()
        });
        if let Err(why) = followed {
            eprintln!(
                "agents: can't hear open work's count, so Asked For says what its file holds \
                 as this daemon starts until that is too old, and no more of it: {why}"
            );
            // A count that is there is on this machine though it can't
            // be followed: told once, it holds Asked For's sum short
            // once too old, where one never told would count for
            // nothing and cadence's count be said as the whole.
            let _ = told.send(Told::OpenWork(crate::file::read(&file)));
        }
    }
}

/// Whether cadence is on this machine as the daemon starts, by a file
/// at its `socket`, which systemd holds from login where cadence is
/// installed; and, where none is, what the journal is told Health
/// takes that to mean, and until when.
fn here(socket: &Path) -> (bool, Option<String>) {
    if socket.exists() {
        return (true, None);
    }
    let socket = socket.display();
    let line = format!(
        "agents: no socket of cadence's is at {socket} as this daemon starts, so cadence is \
         taken as not on this machine until it serves a headline: Health waits for none of \
         it, and Asked For says what open work counts as the whole"
    );
    (false, Some(line))
}

/// What the journal is told as the daemon starts of a source it can't
/// look for, given whether cadence's socket and open work's count have
/// a place: which folder the environment doesn't name and what Health
/// reads less for it. A source that can't be looked for is not on this
/// machine to Asked For, so the other's count is said as the whole.
fn unfound(socket: bool, count: bool) -> Vec<&'static str> {
    let lines = [
        (
            socket,
            "agents: XDG_RUNTIME_DIR names no whole path of a runtime folder, so cadence's \
             headlines aren't followed: Health's Spec is unread, and its Asked For says only \
             what open work counts",
        ),
        (
            count,
            "agents: neither XDG_STATE_HOME nor HOME names a whole path, so open work's count \
             isn't followed: Health's Asked For says only what cadence counts",
        ),
    ];
    let lacking = lines.into_iter().filter(|(found, _)| !found);
    lacking.map(|(_, line)| line).collect()
}

/// Where cadence's socket and open work's count are, by the folders an
/// environment names, `named` giving what it says of one: the runtime
/// folder's, and the state folder's or else the home's. A folder named
/// by no whole path, an empty one among them, is no folder, so nothing
/// is read from wherever the daemon happens to run.
fn beside(named: impl Fn(&str) -> Option<OsString>) -> (Option<PathBuf>, Option<PathBuf>) {
    let folder = |of: &str| {
        let folder = named(of).map(PathBuf::from);
        folder.filter(|folder| folder.is_absolute())
    };
    let socket = folder("XDG_RUNTIME_DIR");
    let socket = socket.map(|runtime| runtime.join("daemons").join("cadence-spec.sock"));
    let state =
        folder("XDG_STATE_HOME").or_else(|| Some(folder("HOME")?.join(".local").join("state")));
    (socket, state.map(|state| open_work::kept_in(&state)))
}

#[cfg(test)]
mod tests {
    use std::collections::HashMap;

    use super::*;

    #[test]
    fn cadence_and_open_work_are_found_only_under_folders_named_by_whole_paths() {
        let found = |said: &[(&str, &str)]| {
            let said: HashMap<&str, &str> = said.iter().copied().collect();
            let (socket, count) = beside(|named| said.get(named).map(OsString::from));
            let text = |path: Option<PathBuf>| path.map(|path| path.display().to_string());
            (text(socket), text(count))
        };
        let own = |path: &str| Some(path.to_owned());
        assert_eq!(
            found(&[
                ("XDG_RUNTIME_DIR", "/run/user/1000"),
                ("HOME", "/home/joel")
            ]),
            (
                own("/run/user/1000/daemons/cadence-spec.sock"),
                own("/home/joel/.local/state/open-work-page/count.json")
            ),
            "where systemd puts each for the unit that writes it"
        );
        assert_eq!(
            found(&[("XDG_STATE_HOME", "/var/state"), ("HOME", "/home/joel")]),
            (None, own("/var/state/open-work-page/count.json")),
            "a state folder named is the one, and no runtime folder is no socket"
        );
        assert_eq!(
            found(&[
                ("XDG_RUNTIME_DIR", "run"),
                ("XDG_STATE_HOME", ""),
                ("HOME", "/home/joel")
            ]),
            (
                None,
                own("/home/joel/.local/state/open-work-page/count.json")
            ),
            "a folder named by no whole path is none, so the home's is read in its place"
        );
        assert_eq!(
            found(&[("XDG_RUNTIME_DIR", ""), ("HOME", "state")]),
            (None, None),
            "and nothing is read from wherever the daemon runs"
        );
    }

    #[test]
    fn a_source_with_no_folder_named_is_said_by_its_folder_and_what_health_loses() {
        assert_eq!(
            unfound(true, true),
            Vec::<&str>::new(),
            "nothing is said where both have a place"
        );
        let [socket] = unfound(false, true)[..] else {
            panic!("one line where only cadence's socket has no place");
        };
        assert!(
            socket.contains("XDG_RUNTIME_DIR") && socket.contains("Spec is unread"),
            "which names the runtime folder and the check it leaves unread: {socket}"
        );
        let [count] = unfound(true, false)[..] else {
            panic!("one line where only open work's count has no place");
        };
        assert!(
            count.contains("HOME") && count.contains("only what cadence counts"),
            "which names the home and what Asked For still says: {count}"
        );
        assert_eq!(
            unfound(false, false),
            [socket, count],
            "and each is said where neither has"
        );
    }

    #[test]
    fn cadence_is_on_this_machine_where_a_file_is_at_its_socket_as_the_daemon_starts() {
        let folder = std::env::temp_dir().join(format!("agents-beside-{}", std::process::id()));
        std::fs::create_dir_all(&folder).expect("a folder for the case");
        let socket = folder.join("cadence-spec.sock");
        let (there, line) = here(&socket);
        let line = line.expect("a socket with a place and no file is said in the journal");
        assert!(
            !there
                && line.contains(&format!("at {}", socket.display()))
                && line.contains("not on this machine until it serves a headline")
                && line.contains("as the whole"),
            "no file at it: cadence isn't here, and the line says where it looked and what \
             Health then says: {line}"
        );
        std::fs::write(&socket, "").expect("a file at the socket's place");
        assert_eq!(
            here(&socket),
            (true, None),
            "a file at it: cadence is here, and nothing is said"
        );
        std::fs::remove_dir_all(&folder).expect("the case's folder goes");
    }
}
