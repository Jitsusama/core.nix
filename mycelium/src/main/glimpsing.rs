//! What `mycelium node --glimpse` names: a daemon the node reads
//! glimpses of, the kinds it reads of it, and its socket.

use std::collections::HashSet;
use std::path::{Path, PathBuf};

use mycelium::node::glimpse::Daemon;

/// The shape `--glimpse` is said in, for its refusals.
const SHAPE: &str = "NAME:KIND,KIND=PATH, the daemon's name, the kinds the node reads of it \
                     and its socket";

/// Whether `name` is 1 to 32 lowercase letters, digits and `-`.
fn lowercase(name: &str) -> bool {
    (1..=32).contains(&name.len())
        && name
            .chars()
            .all(|one| one.is_ascii_lowercase() || one.is_ascii_digit() || one == '-')
}

/// What one `--glimpse` says, as `NAME:KIND,KIND=PATH`.
///
/// # Errors
///
/// When it says no `:` or `=`, a name or kind past its bound, fewer
/// than 1 or more than 16 kinds, one twice, or a socket that doesn't
/// begin at `/`.
pub(super) fn glimpse_said(said: &str) -> Result<Daemon, String> {
    let Some((daemon, socket)) = said.split_once('=') else {
        return Err(format!("{SHAPE}: it says no `=`"));
    };
    let Some((name, kinds)) = daemon.split_once(':') else {
        return Err(format!("{SHAPE}: it says no `:`"));
    };
    if !lowercase(name) {
        return Err(format!(
            "{SHAPE}: a daemon's name is 1 to 32 lowercase letters, digits and `-`"
        ));
    }
    let kinds: Vec<String> = kinds.split(',').map(str::to_owned).collect();
    let unique = kinds.iter().collect::<HashSet<_>>().len() == kinds.len();
    if kinds.len() > 16 || !unique || !kinds.iter().all(|kind| lowercase(kind)) {
        return Err(format!(
            "{SHAPE}: it names 1 to 16 kinds and none twice, each 1 to 32 lowercase letters, \
             digits and `-`"
        ));
    }
    if !Path::new(socket).is_absolute() {
        return Err(format!(
            "{SHAPE}: {socket:?} doesn't begin at `/`: give the socket's path whole"
        ));
    }
    Ok(Daemon {
        name: name.to_owned(),
        kinds,
        socket: PathBuf::from(socket),
    })
}

/// The daemons every `--glimpse` named, in their order.
///
/// # Errors
///
/// When two name one daemon.
pub(super) fn glimpses_given(given: Vec<Daemon>) -> Result<Vec<Daemon>, String> {
    let mut named = HashSet::new();
    match given.iter().find(|daemon| !named.insert(&daemon.name)) {
        Some(twice) => Err(format!(
            "--glimpse names the daemon {} twice: name each once, with every kind read of it",
            twice.name
        )),
        None => Ok(given),
    }
}
