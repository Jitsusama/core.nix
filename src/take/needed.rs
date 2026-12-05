//! Which of what a build needs nix is asked to find signed: all of it
//! but what the machine's running system already holds.
//!
//! A machine made from an image holds the image's own store paths with
//! no signature, since they were laid, not fetched. A build that needs
//! one of them, as a harness needs the image's own node, was refused
//! whole, though its own path was signed: on four rooms no harness was
//! taken for a day. What the running system holds runs there already,
//! as root, by whoever made the machine, so a build that needs it
//! trusts nothing new by it, and it is asked no signature.
//!
//! Only that is let by. What the system holds is what nix says
//! [`SYSTEM`] needs, each a whole store path, and nothing else: no
//! profile, no root and no other link, which a session can make of
//! any path. A path that is merely in the store is no such path: a
//! session can build one there, unsigned. The build itself is asked
//! its signature whatever holds it, or anything the system runs, a
//! shell or the image's older harness, would be taken as a build.
//! Where nix can't say what the system needs, says nothing, or says a
//! word that is no path of the store, nothing is let by, and the
//! build and all it needs are asked as they were.
//!
//! Nix alone judges a signature, against the keys its own
//! configuration trusts: the node reads none itself.

use std::collections::HashSet;
use std::ffi::OsStr;
use std::path::Path;

use super::{Given, said};

/// The link a machine names its running system by, which root alone
/// moves.
const SYSTEM: &str = "/run/current-system";

/// Has nix check that the build at `path` is signed by a key it trusts,
/// and each path it needs that the running system doesn't hold.
///
/// # Errors
///
/// When nix finds one of them unsigned, in nix's words.
pub(super) async fn signed(given: &Given, path: &Path) -> Result<(), String> {
    let Some(needs) = beyond_the_system(given, path).await else {
        let whole = ["store", "verify", "--sigs-needed", "1", "--recursive"].map(OsStr::new);
        return said(&given.verify, &whole, path, "find signed")
            .await
            .map(drop);
    };
    let asked = ["store", "verify", "--sigs-needed", "1"];
    let asked: Vec<&OsStr> = asked
        .into_iter()
        .chain(needs.iter().map(String::as_str))
        .map(OsStr::new)
        .collect();
    said(&given.verify, &asked, path, "find signed")
        .await
        .map(drop)
}

/// The paths the build at `path` needs that the running system doesn't
/// hold, the build itself left out since it is asked whatever holds
/// it; or none where nix doesn't say what either needs in whole paths
/// of the store, so that nothing is let by.
async fn beyond_the_system(given: &Given, path: &Path) -> Option<Vec<String>> {
    let system = needs_of(given, Path::new(SYSTEM)).await?;
    let held: HashSet<&str> = system.iter().map(String::as_str).collect();
    let (ours, needs): (Vec<String>, Vec<String>) = needs_of(given, path)
        .await?
        .into_iter()
        .filter(|need| Path::new(need) != path)
        .partition(|need| held.contains(need.as_str()));
    let (let_by, all) = (ours.len(), ours.len() + needs.len());
    if let_by > 0 {
        said!(
            "mycelium: {let_by} of the {all} paths {} needs are the running system's own, \
             and are asked no signature",
            path.display()
        );
    }
    Some(needs)
}

/// What nix says `of` needs, itself among them, each a path of the
/// node's store; or none where nix refuses, says nothing, or says a
/// word that is no such path.
async fn needs_of(given: &Given, of: &Path) -> Option<Vec<String>> {
    let query = ["--query", "--requisites"].map(OsStr::new);
    let told = said(&given.realise, &query, of, "say what is needed by")
        .await
        .ok()?;
    let needs: Vec<String> = String::from_utf8(told)
        .ok()?
        .lines()
        .map(str::to_owned)
        .collect();
    let stored = |need: &String| Path::new(need).parent() == Some(given.store.as_path());
    (!needs.is_empty() && needs.iter().all(stored)).then_some(needs)
}
