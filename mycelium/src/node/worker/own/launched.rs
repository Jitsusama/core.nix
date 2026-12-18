//! What bounds a command a session names for the hold it runs in:
//! the fence its node said it started the hold in, and whether the
//! hold's holder begins each start of its program as the node's own
//! starts are begun, within the launcher of that fence and through
//! the login shell.
//!
//! A holder starts what is named for its hold inside the words it was
//! itself told to run each start through, and replaces only its
//! command ([`crate::hold::holder`]). A node tells a holder those words
//! apart from the command (`--within`, `--login`), so a bare `pi`
//! named for the hold starts within its fence and is found on the
//! login shell's path. A hold a hand began with the launcher's words
//! written into its command has a holder told neither: what is named
//! for it takes the place of the launcher too, and starts as the
//! holder's own account, where it starts at all. What the node said
//! of the hold's fence can't tell the two apart, since a hand may say
//! it, so the holder's own words are read, where the kernel shows
//! them.

use std::fs;

use super::super::Processes;
use crate::declared::Kind;
use crate::hold::Held;

/// Why no command is named for the hold `held`, or nothing where one
/// named for it starts within what its session runs in: this node
/// `said` it started the hold in the agent fence, and nothing else,
/// and its holder begins each start as the node's own are begun
/// ([`begins_as_the_node`]). A hold the node said no fence of may be
/// one a terminal started with no launcher, and one it says is strict
/// may have been started looser, its session saying strict since.
pub(super) fn bounds(held: &Held, said: Option<Kind>, processes: &Processes) -> Result<(), String> {
    let id = &held.id;
    match said {
        Some(Kind::Fence) => begins_as_the_node(held, processes),
        Some(Kind::Strict) => Err(format!(
            "this node says {id} runs strictly fenced, and a command named for it \
             would start within what the hold was first started in, which may be \
             looser, so it is named none"
        )),
        Some(Kind::None) | None => Err(format!(
            "this node said no fence it started {id} in, so nothing is known to \
             bound a command named for it"
        )),
    }
}

/// The word that tells a holder the launcher its starts run within.
const WITHIN: &str = "--within";

/// The word that tells a holder to run each start through the login
/// shell.
const LOGIN: &str = "--login";

/// Why no start is named for the hold `held`, or nothing where its
/// holder, by the words the kernel says it was started with, runs
/// each start within a launcher and through the login shell. Only
/// the holder's own words are read, those before its first `--`:
/// what follows is the hold's command, which may say anything. A
/// process that is no holder of this hold vouches for none of it, as
/// one that took an ended holder's number isn't, and neither does a
/// machine that shows no process's words.
fn begins_as_the_node(held: &Held, processes: &Processes) -> Result<(), String> {
    let id = &held.id;
    let unread = |why: &str| {
        format!(
            "{id}'s holder couldn't be read for how it begins a start, so a command named \
             for it might never start, and it is named none and runs on as it is: {why}"
        )
    };
    let Processes::Folder(procs) = processes.kernel() else {
        return Err(unread("this machine shows no process's words"));
    };
    let line = fs::read(procs.join(held.holder.to_string()).join("cmdline"))
        .map_err(|error| unread(&error.to_string()))?;
    let words: Vec<&[u8]> = line
        .split(|byte| *byte == 0)
        .take_while(|word| *word != b"--")
        .collect();
    let says = |flag: &str| {
        words.iter().any(|word| {
            word.strip_prefix(flag.as_bytes())
                .is_some_and(|rest| rest.is_empty() || rest.starts_with(b"="))
        })
    };
    let holds = words.contains(&b"holder".as_slice())
        && words
            .windows(2)
            .any(|pair| pair[0] == b"--id" && pair[1] == id.as_bytes());
    if !holds {
        return Err(unread("the process its record names is no holder of it"));
    }
    if says(WITHIN) && says(LOGIN) {
        return Ok(());
    }
    Err(format!(
        "{id}'s holder was told no launcher or login shell, as one a hand began is, so a \
         command named for it would start outside its fence or not at all: it is named \
         none and runs on as it is, until a carry begins its session as a node does"
    ))
}
