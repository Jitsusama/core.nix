//! What a worker's session may do with the hold it runs in, which the
//! node finds by the kernel's word for the asking process and never by
//! anything the session says: name it, so its presence says which hold
//! it is, end it, and name the program it starts with next.

use std::path::Path;

use super::super::Shared;
use super::{Processes, Reply, Said, reads};
use crate::declared::Kind;
use crate::store::Store;

/// The most a command named for a hold may be, in bytes, as a sprout's
/// words.
const COMMAND_MOST: usize = 8192;

/// The most words a command named for a hold may be: its bytes bound
/// no number of empty ones.
const WORDS_MOST: usize = 64;

/// The program a session names for the hold it runs in to start with
/// next, as a program allowed into its held folder writes the file
/// `MYCELIUM_AGAIN` names: a worker's session can't, the folder being
/// its node's alone, so a bare pi woken on a room came back bare and
/// none could start again in place. It is a connection's first and
/// only ask, and a field it doesn't know is refused, so a word meant
/// as `at_once` and written wrongly never reads as a plain naming.
#[derive(Debug, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Naming {
    /// The program and its arguments.
    command: Vec<String>,
    /// Whether the hold starts it at once when its program next exits
    /// as parked, as one that wrote its own wake does, rather than
    /// parking until it is woken.
    #[serde(default)]
    at_once: bool,
}

impl Naming {
    /// Names this command as what the hold kept in `held` that the
    /// process `client`, its number and when it started as read when it
    /// connected, runs in starts with next, answering which hold, or
    /// why not. It is written where the holder reads the program's own
    /// word, whole, so one named from outside still wins over it, and
    /// it runs through the hold's launcher as any command of that hold
    /// does. That launcher bounds it only where the node keeps its
    /// starts `apart`, each run as an account of its own, as a room's
    /// are: where they run as the node's own, a hold of pi runs within
    /// no more than the word that has pi fence itself, so a command
    /// named here would start as the account does, and a program there
    /// writes the file itself. So it is refused there. And a launcher
    /// bounds it only for a hold this node started within one and has
    /// not said stricter since, which `said` tells of the hold found:
    /// one the node said the agent fence of, and nothing else. A hold
    /// it said no fence of may be one a terminal started with no
    /// launcher at all, whose named command would start as the
    /// holder's account; and one it says is strict may have been
    /// started looser, its session saying strict since, so a command
    /// named for it would start within the looser launcher. Any process
    /// below the hold's program may ask, as any may end it. The process
    /// judged is the one that connected only where
    /// it started when that one did, read again once its hold is found,
    /// so one that took a dead asker's number names no other hold's
    /// program; a machine that can't say when a process started names
    /// none.
    pub(super) fn name(
        &self,
        held: &Path,
        (pid, started): (i32, Option<u64>),
        processes: &Processes,
        apart: bool,
        said: &dyn Fn(&str) -> Result<Option<Kind>, String>,
    ) -> Reply {
        if !apart {
            return Err(
                "this node's sessions run as its own account, where what a hold starts within \
                 fences no command named for it: its program names the next in the file \
                 MYCELIUM_AGAIN names"
                    .to_owned(),
            );
        }
        if self.command.first().is_none_or(String::is_empty) {
            return Err("a command names a program".to_owned());
        }
        let bytes: usize = self.command.iter().map(String::len).sum();
        if self.command.len() > WORDS_MOST || bytes > COMMAND_MOST {
            return Err(format!(
                "a command named may be {WORDS_MOST} words and {COMMAND_MOST} bytes at most"
            ));
        }
        if self.command.iter().any(|word| word.contains('\0')) {
            return Err(
                "a command's words hold no NUL, which no program is started with".to_owned(),
            );
        }
        let id = hold_of(held, pid, processes)?;
        if started.is_none() || super::super::started_at(Some(pid), processes) != started {
            return Err(
                "the process that asked can't be told from one that took its number since"
                    .to_owned(),
            );
        }
        match said(&id)? {
            Some(Kind::Fence) => {}
            Some(Kind::Strict) => {
                return Err(format!(
                    "this node says {id} runs strictly fenced, and a command named for it \
                     would start within what the hold was first started in, which may be \
                     looser, so it is named none"
                ));
            }
            Some(Kind::None) | None => {
                return Err(format!(
                    "this node said no fence it started {id} in, so nothing is known to \
                     bound a command named for it"
                ));
            }
        }
        let write = || -> std::io::Result<()> {
            let body = serde_json::to_vec(&self.command).map_err(std::io::Error::other)?;
            let writing = held.join(format!(".{id}.again"));
            std::fs::write(&writing, body)?;
            std::fs::rename(&writing, crate::hold::again(held, &id))?;
            if self.at_once {
                std::fs::write(crate::hold::wake(held, &id), b"{\"named\":true}\n")?;
            }
            Ok(())
        };
        write().map_err(|error| format!("{id}'s next program couldn't be named: {error}"))?;
        said!("{id}, held here, starts next with a program the worker's session in it named");
        Ok(Said::Named { held: id })
    }
}

/// What a connection whose first ask is `naming` is answered: the
/// hold `client` runs in named its next program, or why it isn't
/// ([`Naming::name`]), by what this node said of the fence it started
/// that hold in ([`reads::nodes_word`]).
pub(super) fn named<S: Store>(
    shared: &Shared<S>,
    client: (i32, Option<u64>),
    naming: &Naming,
) -> Reply {
    let said = |held: &str| reads::nodes_word(shared, held);
    let apart = shared.starts_apart;
    naming.name(&shared.held, client, &shared.processes, apart, &said)
}

/// What a connection whose first ask is an end of its own hold is
/// answered, and the hold to end once it was told, if process `pid`
/// runs in one ([`hold_of`]).
pub(super) fn ending(held: &Path, pid: i32, processes: &Processes) -> (Reply, Option<String>) {
    match hold_of(held, pid, processes) {
        Ok(its) => (Ok(Said::Ending), Some(its)),
        Err(why) => (Err(why), None),
    }
}

/// The id of the one hold kept in `held` whose program process `pid`
/// runs in, as `processes` tell its forebears, or why there is none: it
/// may run in none, or the holds may nest, when its nearest isn't known.
pub(super) fn hold_of(held: &Path, pid: i32, processes: &Processes) -> Result<String, String> {
    let holds = crate::hold::held(held);
    let mut within = holds
        .iter()
        .filter(|one| super::super::runs_in(&holds, &one.id, pid, processes).is_ok());
    match (within.next(), within.next()) {
        (Some(one), None) => Ok(one.id.clone()),
        (None, _) => Err("this process runs in no hold here".to_owned()),
        (Some(_), Some(_)) => Err("this process runs in more than one hold here".to_owned()),
    }
}

/// The file that wakes the hold kept in `held` that process `pid` runs
/// in, if it runs in one. The node keeps a worker's presence under its
/// own process, so the program's pid a hold keeps never matches it, and
/// a fence passes the session no `MYCELIUM_WAKE` to say its hold by:
/// without this no link ever said a worker's hold, so no node's book
/// could name who started it (28 November).
pub(super) fn wake_of(held: &Path, pid: i32, processes: &Processes) -> Option<String> {
    let id = hold_of(held, pid, processes).ok()?;
    crate::hold::wake(held, &id).to_str().map(str::to_owned)
}

/// Ends the hold `held` in `folder` for the session running in it, as the
/// person's own end does, saying on the node's log that it ended itself.
pub(super) async fn end(folder: &Path, held: String) {
    let folder = folder.to_owned();
    let id = held.clone();
    let grace = crate::hold::end::GRACE;
    let ends = move || crate::hold::end::end(&folder, &id, grace);
    match tokio::task::spawn_blocking(ends).await {
        Ok(Ok(ending)) => {
            said!("ended {held}, held here, by the worker's session in it: {ending:?}");
        }
        Ok(Err(error)) => said!("{held} didn't end as its own session asked: {error}"),
        Err(error) => said!("the end of {held} stopped: {error}"),
    }
}
