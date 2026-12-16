//! The machine that keeps copies of the quests a node shares, as
//! `--ssh-keeps-copies` names it and a node's start line says it.

use std::path::{Path, PathBuf};

/// What `--ssh-keeps-copies` names: the machine that keeps copies of
/// the quests this node shares.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Keeper {
    /// The name that machine says in its hello.
    pub(super) name: String,
    /// The `--ssh` destination it is reached at.
    pub(super) destination: String,
    /// The one file the key it answers SSH with is read from.
    pub(super) known: PathBuf,
}

/// What a node's start line says of the machine that keeps copies.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(super) struct Copies {
    /// The name it says where this node dials it
    /// (`--ssh-keeps-copies`).
    pub(super) named: Option<String>,
    /// The name it says where it dials this node
    /// (`--copies-link-in`).
    pub(super) dials_in: Option<String>,
}

/// What `--ssh-keeps-copies` says, as `NAME=DEST=KNOWN_HOSTS`: the
/// machine's name, the destination and the file its key is read from.
///
/// # Errors
///
/// When it names no machine, or one whose name holds a space, no
/// destination or no file, a file not whole from the root, since SSH
/// would read it from wherever it runs, or one whose name SSH would
/// read as more than a name: an SSH from before 8.7 cuts an option at
/// every `=`.
pub(super) fn keeper_said(said: &str) -> Result<Keeper, String> {
    let shape = "NAME=DEST=KNOWN_HOSTS, the name the machine says in its hello, one of the \
                 node's --ssh destinations and the one file its key is read from";
    let mut parts = said.splitn(3, '=');
    let (Some(name), Some(keeper), known) = (parts.next(), parts.next(), parts.next()) else {
        return Err(format!("{shape}: it says no `=`"));
    };
    let Some(known) = known else {
        return Err(format!(
            "{shape}: it says one `=`, so it names no machine ahead of its destination"
        ));
    };
    if name.is_empty() {
        return Err(format!("{shape}: it names no machine"));
    }
    if name.contains(char::is_whitespace) {
        return Err(format!(
            "{shape}: {name:?} holds a space, which no machine's name does"
        ));
    }
    if keeper.is_empty() || known.is_empty() {
        return Err(format!("{shape}: it names no destination, or no file"));
    }
    if !Path::new(known).is_absolute() {
        return Err(format!(
            "{shape}: {known} is not whole from the root, so SSH would read it from \
             wherever it runs"
        ));
    }
    let odd = |letter: char| letter.is_whitespace() || "%$=\"'\\".contains(letter);
    if known.contains(odd) {
        return Err(format!(
            "{shape}: {known} holds a space, `%`, `$`, `=`, a quote or a backslash, which \
             SSH reads as more than a file's name"
        ));
    }
    Ok(Keeper {
        name: name.to_owned(),
        destination: keeper.to_owned(),
        known: PathBuf::from(known),
    })
}
