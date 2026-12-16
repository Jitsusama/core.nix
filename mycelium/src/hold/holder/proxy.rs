//! Where the agents' proxy's socket is: the one agent a held program
//! may sign with, found in the runtime folder of the person's
//! environment or else of the holder's own.

use std::path::{Path, PathBuf};

/// The agents' proxy's socket in the person's runtime folder: the one
/// agent a held program may sign with, which offers only the keys and
/// machines the person allowed agents, as hosted sessions are given. It
/// sits in its own folder, else at its old place, a link into that
/// folder kept for a machine whose proxy hasn't moved, as pi's fence
/// finds it.
const PROXY: [&str; 2] = ["pi-agent/agent.sock", "pi-agent.sock"];

/// The agents' proxy's socket in the runtime folder this process has,
/// for a start that has no person's environment of its own to read.
#[must_use]
pub fn agents_proxy_here() -> Option<PathBuf> {
    agents_proxy(&[], std::env::var("XDG_RUNTIME_DIR").ok().as_deref())
}

/// The agents' proxy's socket, in the runtime folder `person` (the
/// person's environment as it is now) names, else the holder's `own`;
/// none where neither names one, so a held program is given no agent at
/// all rather than whichever the person's session has. Of its places,
/// the first there, else its own folder's, since a proxy not yet started
/// is started there and naming it grants nothing till it is.
pub(super) fn agents_proxy(person: &[(String, String)], own: Option<&str>) -> Option<PathBuf> {
    let named = person
        .iter()
        .find(|(name, _)| name == "XDG_RUNTIME_DIR")
        .map(|(_, runtime)| runtime.as_str());
    let runtime = [named, own]
        .into_iter()
        .flatten()
        .find(|runtime| !runtime.is_empty())?;
    let places = PROXY.map(|place| Path::new(runtime).join(place));
    let there = places.iter().find(|place| place.symlink_metadata().is_ok());
    Some(there.unwrap_or(&places[0]).clone())
}
