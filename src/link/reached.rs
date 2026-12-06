//! What the ways a node keeps say of a machine a line of its SSH file
//! reached. Such a line was its maker's word alone, and its far end is
//! taken as the machine it first says it is. A line written from a way
//! another machine passed on carries the address and the host key of
//! the one machine that way names, so the name its far end says is
//! held to the ways kept: the way kept under that name is at the
//! address dialled, or no way is kept under the name or at the
//! address, and the line is its writer's word as before. A way kept
//! that says otherwise, the name's at another address or the address
//! under another name, leaves the far end proven by nothing.

use std::fs;
use std::io;
use std::net::IpAddr;
use std::path::Path;

use jiff::Timestamp;

use super::ways::{self, Heard, Unkept};
use crate::store::folders::safe;

/// Whether the ways this process's node keeps leave the machine that
/// said it is `name`, over this node's dial of `reached`, taken as the
/// machine that line reaches ([`kept_in`]): said in the log where they
/// don't. A process told no folder of ways keeps none, and holds every
/// such machine as before.
pub(super) async fn holds(name: &str, reached: Option<&str>) -> bool {
    let Some(folder) = ways::KEPT_IN.get() else {
        return true;
    };
    let (said, at) = (name.to_owned(), reached.map(str::to_owned));
    let now = ways::now();
    // Read on a thread of its own, as the ways are wherever they are
    // read, so a folder on a stalled disk holds up no other link.
    let otherwise = tokio::task::spawn_blocking(move || kept_in(folder, &said, at.as_deref(), now))
        .await
        .unwrap_or_else(|error| Some(format!("the ways kept weren't read ({error})")));
    let Some(otherwise) = otherwise else {
        return true;
    };
    let at = reached.unwrap_or("no address");
    said!(
        "{name}, which a line of the SSH file reached at {at}, is taken as no sibling \
         proven: {otherwise}"
    );
    false
}

/// What the ways kept in `folder` as of `now` say against the machine
/// dialled at `reached` being `name`, as it said, if any does: the way
/// kept under that name is at another address or can't be read, or one
/// kept under another name is at that address. An address is held by
/// its numbers alone, so one that is a host's name is at no way's.
fn kept_in(folder: &Path, name: &str, reached: Option<&str>, now: Timestamp) -> Option<String> {
    if safe(name).is_err() {
        return Some("it is no name a way is kept under".to_owned());
    }
    let reached = reached.and_then(|address| address.parse::<IpAddr>().ok());
    match ways::kept(&folder.join(name), name, now) {
        Ok(Some(heard)) => {
            let kept = address(&heard);
            return (kept != reached).then(|| {
                let kept = kept.map_or_else(|| "no address".to_owned(), |kept| kept.to_string());
                format!("the way kept for it is at {kept}")
            });
        }
        // None kept, or one a day unsaid, which lapses.
        Ok(None) | Err(Unkept::None) => {}
        Err(Unkept::Refused(why)) => {
            return Some(format!("the way kept for it can't be taken: {why}"));
        }
    }
    let reached = reached?;
    let listed = match fs::read_dir(folder) {
        Ok(listed) => listed.collect::<io::Result<Vec<_>>>(),
        Err(error) if error.kind() == io::ErrorKind::NotFound => return None,
        Err(error) => Err(error),
    };
    let listed = match listed {
        Ok(listed) => listed,
        Err(error) => return Some(format!("the ways kept can't be listed: {error}")),
    };
    let mut names: Vec<String> = listed
        .into_iter()
        .filter_map(|entry| entry.file_name().into_string().ok())
        .filter(|kept| safe(kept).is_ok())
        .collect();
    names.sort_unstable();
    names.into_iter().find_map(|other| {
        // One that can't be taken is at no address this can go by,
        // and what keeps the ways says it in the log.
        let heard = ways::kept(&folder.join(&other), &other, now).ok()??;
        (address(&heard) == Some(reached))
            .then(|| format!("the way kept at {reached} is {other}'s"))
    })
}

/// The address the way `heard` is dialled at: its line's second word.
fn address(heard: &Heard) -> Option<IpAddr> {
    let line = heard.way.to_string();
    line.split(' ').nth(1)?.parse().ok()
}
