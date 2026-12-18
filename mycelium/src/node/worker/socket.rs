//! The worker socket's binding: where it goes and whose sessions it
//! answers, who may change its folder, and how its clients are taken, kept
//! apart from what they say on it. And the one other account it
//! answers: one the machine's declaration names for programs, which
//! is served its two asks here ([`Program`]).

use std::fs;
use std::io;
use std::os::unix::fs::{DirBuilderExt, MetadataExt, PermissionsExt};
use std::path::{Path, PathBuf};
use std::sync::Arc;

use serde::Deserialize;
use tokio::io::{BufReader, Lines};
use tokio::net::unix::{OwnedReadHalf, OwnedWriteHalf};
use tokio::net::{UnixListener, UnixStream};

use super::super::{Shared, Socket, in_use, no_socket, staged, sweep_staged, take_over, write};
use super::watch::Answered;
use crate::follow::asked::Follower;
use crate::store::Store;
use crate::wire::Saying;

/// Where a node takes its worker machine's sessions, and whose.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Worker {
    /// The socket, in a folder no account but the node's, or the
    /// system's, may change.
    pub socket: PathBuf,
    /// The account whose processes it answers; no other is.
    pub uid: u32,
    /// Whether it says what this machine's cells want of outside
    /// sources, the cover, to any process of that account, as a worker's
    /// reader asks it (`wanted`), takes what that reader found and
    /// says a lane what its own cell was told (`sensed`): the word of
    /// whoever started the node, on its own start line, and of nothing
    /// said to it.
    pub senses: bool,
}

impl Worker {
    /// The socket each program the node holds is told to speak through:
    /// this one, where it answers the account the node runs as, which is
    /// the account every program the node starts runs as; none where it
    /// answers another, since it would refuse them.
    #[must_use]
    pub fn told_to_starts(&self) -> Option<PathBuf> {
        // The kernel names a connecting process by its effective account.
        (self.uid == rustix::process::geteuid().as_raw()).then(|| self.socket.clone())
    }

    /// Whether the sessions its node starts run as this account rather
    /// than the node's own, as a worker's fence runs them (9R6RA6's image,
    /// whose launcher runs each as `worker`), so none of them opens the
    /// node's own socket, which only the node's account may. A machine
    /// naming its node's own account here keeps nothing apart.
    #[must_use]
    pub fn keeps_starts_apart(&self) -> bool {
        self.uid != rustix::process::geteuid().as_raw()
    }

    /// Where this machine's follower is asked for the sessions this
    /// socket answers, and where it lays its records: beside the
    /// socket, whose folder is the node's account's own
    /// ([`crate::follow::asked`]). Whether one follows there is read
    /// as it is asked.
    pub(in crate::node) fn follower(&self) -> Option<Arc<Follower>> {
        Follower::beside(&self.socket).map(Arc::new)
    }
}

/// Whom a worker socket answers, and whether it opens what cells
/// sense to them.
#[derive(Debug, Clone, Copy)]
pub(in crate::node) struct Answers {
    /// The account whose processes it answers.
    pub(super) uid: u32,
    /// Whether its node was started to take and say what its cells
    /// sense ([`Worker::senses`]).
    pub(super) senses: bool,
}

/// The worker socket, bound, with whom it answers.
pub(in crate::node) struct Listening {
    socket: Socket,
    answers: Answers,
}

/// Binds `worker`'s socket: in a folder only the node's account or the
/// system's may change, which is made if it isn't there, open for any
/// account to connect to, since the account is judged by the kernel's
/// word as each connects. A socket a live node still serves, or a path
/// that isn't a socket, is refused, as the node's own are.
pub(in crate::node) fn bind(worker: &Worker) -> io::Result<Listening> {
    let path = &worker.socket;
    let Some(folder) = path.parent() else {
        return Err(no_socket(format!(
            "{} has no folder, so the worker socket can't go there",
            path.display()
        )));
    };
    unchangeable_folder(folder)?;
    sweep_staged(folder);
    take_over(path)?;
    let staged = staged(path);
    let _ = fs::remove_file(&staged);
    let listener = UnixListener::bind(&staged)?;
    let placed = fs::set_permissions(&staged, fs::Permissions::from_mode(0o666))
        .and_then(|()| fs::hard_link(&staged, path).map_err(|error| in_use(error, path)));
    let _ = fs::remove_file(&staged);
    placed?;
    Ok(Listening {
        socket: Socket {
            listener,
            path: path.clone(),
            also: None,
        },
        answers: Answers {
            uid: worker.uid,
            senses: worker.senses,
        },
    })
}

/// Makes `folder` if it isn't there, refusing one an account other than
/// the node's or the system's owns, or any other account may change, where
/// a socket could be put in the worker socket's place.
fn unchangeable_folder(folder: &Path) -> io::Result<()> {
    fs::DirBuilder::new()
        .recursive(true)
        .mode(0o755)
        .create(folder)?;
    let made = fs::metadata(folder)?;
    let owner = made.uid();
    if (owner != rustix::process::geteuid().as_raw() && owner != 0) || made.mode() & 0o022 != 0 {
        return Err(no_socket(format!(
            "{} may be changed by others, so the worker socket can't go there",
            folder.display()
        )));
    }
    Ok(())
}

/// What a client of another account, or one the kernel won't name, is
/// told.
const ITS_ACCOUNT_ALONE: &str = "the worker socket answers only its worker's account";

/// What a client the kernel names no process for is told.
const NO_PROCESS: &str =
    "the kernel names no process for this client, so the worker socket can't tell whose it is";

/// The process of a client the kernel `named`, by its account and its
/// process, where the socket answers account `uid`, or why it is refused:
/// one it won't name or of another account, or one it names no process
/// for. It says 0 of a peer the node's process namespace can't see, and
/// every such peer would be one process here: a watch is given to the
/// process that holds its session, a hold is found by the process below
/// it, and a message is stamped with it.
pub(super) fn client(uid: u32, named: Option<(u32, Option<i32>)>) -> Result<i32, &'static str> {
    let Some((_, pid)) = named.filter(|(its, _)| *its == uid) else {
        return Err(ITS_ACCOUNT_ALONE);
    };
    pid.filter(|pid| *pid > 0).ok_or(NO_PROCESS)
}

/// What a program of a declared account asks, a line each: a line
/// said under one of its labels, as a client of the node's own
/// socket asks one, or a watch of what answers the lines said under
/// one.
#[derive(Deserialize)]
enum Asks {
    /// A line the node says under its own name with the label the
    /// line names under `program`.
    Send(Saying),
    /// What answers the lines said under a label, on this connection
    /// until its client says more or hangs up.
    Watch {
        /// The label.
        program: String,
        /// The message after which the first state begins.
        #[serde(default)]
        since: Option<String>,
        /// How many of the latest answers the first state holds.
        #[serde(default)]
        recent: Option<usize>,
    },
}

/// What `line`, the first of a session's account, is refused with
/// where it asks as a program does ([`Asks`]): a line that names a
/// program, or a watch of one. A session's line is said as that
/// session, so it never speaks, or hears, as a program.
pub(super) fn no_session_as_a_program(line: &str, machine: &str) -> Option<String> {
    // Few lines name the key, and only those are read twice.
    let names = line.contains("\"program\"");
    let asks: Option<Asks> = names.then(|| serde_json::from_str(line).ok()).flatten();
    match asks? {
        Asks::Send(Saying { program: None, .. }) => None,
        Asks::Send(_) | Asks::Watch { .. } => Some(format!(
            "{machine} says and watches nothing as a program for the account its sessions \
             run as, so no session says as one: say it under the session's own name, with \
             --from and that name"
        )),
    }
}

/// A client of an account the machine's declaration names for
/// programs, which is neither the node's nor its sessions'.
pub(super) struct Program {
    /// The account, as the kernel named it.
    account: u32,
    /// The account whose sessions the socket answers.
    sessions: u32,
}

impl Program {
    /// The client the kernel `named`, by its account and its process,
    /// where the declaration `shared` reads gives that account a
    /// label and the socket answers the sessions of another,
    /// `sessions`. The kernel's word of its process is not asked: a
    /// program holds no session, so nothing is kept by it.
    pub(super) fn of<S: Store>(
        shared: &Shared<S>,
        sessions: u32,
        named: Option<(u32, Option<i32>)>,
    ) -> Option<Self> {
        let (account, _) = named.filter(|(account, _)| *account != sessions)?;
        let declared = shared.programs(Some(sessions));
        declared
            .labels_of(account)
            .map(|_| Self { account, sessions })
    }

    /// Answers each line it asks in turn, until it hangs up: a line
    /// said under a label of its account, in the node's own socket's
    /// answer to one; a watch of what answers a label of its account,
    /// which takes the connection ([`Answered::keep`]); and anything
    /// else by saying those are its two asks.
    pub(super) async fn keep<S: Store>(
        self,
        shared: &Shared<S>,
        mut lines: Lines<BufReader<OwnedReadHalf>>,
        mut writing: OwnedWriteHalf,
    ) {
        let Self { account, sessions } = self;
        while let Ok(Some(line)) = lines.next_line().await {
            let answered = match serde_json::from_str(&line) {
                Ok(Asks::Send(said)) => {
                    let sent = shared.said_for_an_account(account, sessions, &said);
                    write(&mut writing, &sent).await
                }
                Ok(Asks::Watch {
                    program,
                    since,
                    recent,
                }) => match shared.label_of(account, sessions, &program) {
                    Ok(label) => {
                        let watch = Answered { label, since };
                        return watch.keep(shared, recent, lines, writing).await;
                    }
                    Err(why) => write(&mut writing, &super::Reply::Err(why)).await,
                },
                Err(_) => {
                    let two = format!(
                        "{}'s worker socket answers account {account} two asks alone, a line \
                         under a label its declaration gives it and a watch of what answers \
                         one: ask one of those",
                        shared.machine
                    );
                    write(&mut writing, &super::Reply::Err(two)).await
                }
            };
            if answered.is_err() {
                return;
            }
        }
    }
}

/// The next client of the worker socket, with whom it answers; never,
/// for a node with none.
pub(in crate::node) async fn accept(
    listening: Option<&Listening>,
) -> io::Result<(UnixStream, Answers)> {
    match listening {
        Some(listening) => Ok((listening.socket.accept().await?, listening.answers)),
        None => std::future::pending().await,
    }
}

#[cfg(test)]
mod tests {
    use super::client;

    /// A client's process, as the kernel names one the node can see.
    const PID: i32 = 3189;

    // The kernel names a peer it can't see from the node's process
    // namespace as process 0. Two such clients would be one process to
    // the node: either could watch what the other holds, and each one's
    // messages would carry a process that is nobody's.
    #[test]
    fn a_client_the_kernel_names_no_process_for_is_refused() {
        assert_eq!(client(1001, Some((1001, Some(PID)))), Ok(PID));
        for another in [None, Some((1000, Some(PID)))] {
            let refused = client(1001, another).expect_err("no client of its account");
            assert!(refused.contains("only its worker's account"), "{refused:?}");
        }
        for unnamed in [Some(0), Some(-1), None] {
            let refused = client(1001, Some((1001, unnamed)))
                .expect_err("a client the kernel names no process for");
            assert!(refused.contains("names no process"), "{refused:?}");
        }
    }
}
