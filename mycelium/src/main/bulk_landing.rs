//! The landing end of a bulk stream, as sshd starts it for a pinned
//! key that asked `mycelium bulk --realm REALM`: this process's input
//! and output are the stream, and where a part lies is asked of this
//! machine's node, never of a word the key said. That node is told
//! as the last part of a session's scratch lands, so it asks the
//! session's lay and no turn of the session's has to.
//!
//! The stream is landed inside a runtime, and the word is said on a
//! thread of its own that is inside none ([`apart`]): the read of
//! the account a node runs as makes a runtime and drops it, and a
//! runtime dropped on a thread that is inside one panics.

use std::io;
use std::path::Path;
use std::process::ExitCode;

use mycelium::bulk::ground::Machine;
use mycelium::bulk::landing::land;
use mycelium::bulk::told::Telling;
use mycelium::place;
use mycelium::wire::{BulkLanded, Request, Response};

/// Says to this machine's node at `socket`, where it runs as
/// `account`, that every part of `session`'s scratch landed from
/// `from` under `quest`. It is said on a thread of its own
/// ([`apart`]), and the stream waits here for it as long as the ask
/// takes: each write of it and each read is given up on after
/// [`super::HEALTH_WITHIN`].
///
/// # Errors
///
/// In the words of whatever took no such word: no node there, one
/// that runs as another account, one from before the word, one that
/// refused it, or the thread it was to be said on ([`apart`]).
fn told(socket: &Path, account: u32, of: (&str, &str, &str)) -> Result<(), String> {
    apart(|| asked(socket, account, of))
}

/// What the landing end says where the system gives it no thread to
/// say the word on, before the system's own words of why.
const NO_THREAD: &str = "the landing end had no thread to say the word on";

/// What the landing end says where the thread that said the word
/// panicked, so nothing is known of an answer.
const STOPPED: &str = "the thread that said the word stopped before an answer was read";

/// What `ask` gives, run on a thread of its own that is inside no
/// runtime and waited for here, so `ask` may make a runtime and
/// drop it whatever the thread that calls this is inside.
///
/// # Errors
///
/// As `ask` fails; and where no thread could be started, or the
/// thread panicked, in words that say so. Neither is raised here:
/// a word that isn't said fails nothing of a stream.
fn apart(ask: impl FnOnce() -> Result<(), String> + Send) -> Result<(), String> {
    std::thread::scope(|threads| {
        std::thread::Builder::new()
            .spawn_scoped(threads, ask)
            .map_err(|error| format!("{NO_THREAD}: {error}"))?
            .join()
            .unwrap_or_else(|_| Err(STOPPED.to_owned()))
    })
}

/// Asks what [`told`] says of the node at `socket`, on the thread
/// that calls it, which must be inside no runtime.
fn asked(
    socket: &Path,
    account: u32,
    (quest, session, from): (&str, &str, &str),
) -> Result<(), String> {
    let said = |error: io::Error| error.to_string();
    let mut node = super::Client::connect_within(socket, super::HEALTH_WITHIN).map_err(said)?;
    super::runs_as(&node, account).map_err(said)?;
    let [quest, session, from] = [quest, session, from].map(str::to_owned);
    let landed = Request::BulkLanded(BulkLanded {
        quest,
        session,
        from,
    });
    match node.ask(&landed).map_err(said)? {
        Ok(Response::Noted) => Ok(()),
        Ok(_) => Err("its node answered a landing with something else".to_owned()),
        Err(why) => Err(why),
    }
}

/// Lands the bulk stream `from`'s key asked, over this process's
/// input and output, until it ends or is refused. The scratch its
/// parts lie under and the folder its streams are counted in are
/// those this machine's node at `socket` says it keeps, asked only
/// of what runs as `account`; a node that shares no quests, or one
/// from before it said where it keeps its folders, lands no part.
/// The same node is told as a session's last part lands ([`told`]),
/// and a word it doesn't take fails nothing of the stream.
pub(super) fn run(
    here: super::Here,
    socket: &Path,
    from: &str,
    account: u32,
) -> io::Result<ExitCode> {
    let lands_none = |why: &str| {
        io::Error::other(format!(
            "this machine's node {why}, so no part of a scratch is landed here"
        ))
    };
    let keeps = super::kept_by_node(socket, super::REALM_AWAITED, account)?
        .ok_or_else(|| lands_none("is from before it said where it keeps its folders"))?;
    let shares = keeps.shares.ok_or_else(|| lands_none("shares no hyphae"))?;
    let state = here.state.unwrap_or(keeps.state);
    let ground = Telling {
        ground: Machine {
            here: place::machine(here.machine.as_deref(), &state)?,
            scratch: shares.scratch,
            state,
        },
        asks: |quest: &str, session: &str, from: &str| {
            told(socket, account, (quest, session, from))
        },
    };
    super::runtime()?.block_on(land(&ground, from, tokio::io::stdin(), tokio::io::stdout()))?;
    Ok(ExitCode::SUCCESS)
}

#[cfg(test)]
mod tests {
    use std::io::{BufRead as _, BufReader, Write as _};
    use std::os::unix::net::UnixListener;
    use std::panic::{AssertUnwindSafe, catch_unwind};
    use std::path::{Path, PathBuf};
    use std::sync::mpsc::{Receiver, channel};
    use std::time::Duration;

    use mycelium::wire::{BulkLanded, Reply, Request, Response};

    use super::{apart, told};

    /// How long a case waits for its stand-in to say what it heard.
    const PATIENCE: Duration = Duration::from_secs(30);

    /// The hypha, the session and the machine each case's word names.
    const WORD: (&str, &str, &str) = ("QEST-20260101-HARBOR", "0190a1b2", "kestrel");

    /// A node's stand-in at a socket under `dir`: it answers each
    /// request it reads with `answer`, and says each to what is
    /// returned beside the socket.
    fn node(dir: &Path, answer: &Reply) -> (PathBuf, Receiver<Request>) {
        let socket = dir.join("node.sock");
        let listener = UnixListener::bind(&socket).expect("a socket");
        let answer = serde_json::to_string(answer).expect("an answer as a line");
        let (says, heard) = channel();
        std::thread::spawn(move || {
            for asking in listener.incoming().map_while(Result::ok) {
                let mut asking = BufReader::new(asking);
                let mut line = String::new();
                // A connection that ends with nothing asked is heard
                // as no request.
                let _ = asking.read_line(&mut line);
                let Ok(request) = serde_json::from_str(&line) else {
                    continue;
                };
                let _ = writeln!(asking.get_mut(), "{answer}");
                if says.send(request).is_err() {
                    break;
                }
            }
        });
        (socket, heard)
    }

    /// What the landing end is given as it says [`WORD`] to the node
    /// at `socket` from inside the runtime its stream is landed on,
    /// or that saying it panicked there.
    fn told_while_landing(socket: &Path) -> Result<Result<(), String>, &'static str> {
        let account = rustix::process::geteuid().as_raw();
        let runtime = super::super::runtime().expect("the runtime a stream is landed on");
        let landing = || runtime.block_on(async { told(socket, account, WORD) });
        catch_unwind(AssertUnwindSafe(landing)).map_err(|_| "saying it panicked")
    }

    // The landing end lands its stream inside a runtime, and tells
    // its node from there as a session's last part lands. The read
    // of the account a node runs as makes a runtime of its own and
    // drops it, which panics on a thread that is inside one: the
    // stream ended at each session's last part with its node told
    // nothing.
    #[test]
    fn the_landing_end_says_a_landing_to_its_node_from_inside_its_streams_runtime() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let (socket, heard) = node(dir.path(), &Ok(Response::Noted));

        let told = told_while_landing(&socket);

        assert_eq!(
            told,
            Ok(Ok(())),
            "a node that notes a landing isn't told of it from inside the stream's runtime"
        );
        let [quest, session, from] = [WORD.0, WORD.1, WORD.2].map(str::to_owned);
        let landed = Request::BulkLanded(BulkLanded {
            quest,
            session,
            from,
        });
        assert_eq!(
            heard.recv_timeout(PATIENCE).ok(),
            Some(landed),
            "the node isn't told the hypha, the session and the machine the parts came from"
        );
    }

    #[test]
    fn a_node_that_refuses_a_landing_and_none_there_are_each_said_and_fail_no_stream() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let refusal = "tern's node shares no hyphae, so it keeps no scratch a part could have \
                       landed in; ask the node of the machine the parts landed on";
        let (socket, heard) = node(dir.path(), &Err(refusal.to_owned()));

        let refused = told_while_landing(&socket);
        let nowhere = told_while_landing(&dir.path().join("no-node.sock"));

        assert_eq!(
            refused,
            Ok(Err(refusal.to_owned())),
            "a node's refusal isn't given in the node's own words, for the log to say"
        );
        assert!(
            heard.recv_timeout(PATIENCE).is_ok(),
            "the node that refused the word was never asked it"
        );
        assert!(
            matches!(&nowhere, Ok(Err(why)) if why.contains("no node answers at")),
            "a socket no node serves isn't given as that, for the log to say: {nowhere:?}"
        );
    }

    // The word is the stream's to lose and never to fail by: an ask
    // that panics ends no stream, and is said as any word no node
    // took is.
    #[test]
    fn an_ask_of_its_node_that_panics_is_said_as_a_word_untaken_and_never_raised() {
        let said = catch_unwind(|| apart(|| panic!("an ask that panics")));

        let stopped = "the thread that said the word stopped before an answer was read";
        assert_eq!(
            said.map_err(|_| "it was raised"),
            Ok(Err(stopped.to_owned())),
            "an ask that panics is raised in the landing end, or isn't said as a word untaken"
        );
    }
}
