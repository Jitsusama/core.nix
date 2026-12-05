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
//! [`SYSTEM`] needs, each an entry of the store spelled as one is, and
//! nothing else: no profile, no root and no other link, which a
//! session can make of any path. A path that is merely in the store
//! is no such path: a session can build one there, unsigned. The build
//! itself is asked its signature whatever holds it, or anything the
//! system runs, a shell or the image's older harness, would be taken
//! as a build.
//!
//! Where nix can't say what the system needs, says nothing, or says a
//! word that is no entry of the store, nothing is let by, and the
//! build and all it needs are asked as they were. So too where what
//! is left to ask by name can't be, a derivation among them, which
//! nix may read as what it builds; and where the system's link names
//! another system once nix has answered than it did before, so what
//! is let by is what the system the log names holds. No command
//! names more than [`MOST_NAMED`] of them: more are asked in further
//! commands. The log says each time what was let by and by which
//! system, or why nothing was, so a take refused for want of a
//! signature tells whether this was tried.
//!
//! Nix alone judges a signature, against the keys its own
//! configuration trusts: the node reads none itself.

use std::collections::HashSet;
use std::ffi::OsStr;
use std::path::Path;

use super::{Given, NAME_MARKS, name_of, said};

/// The link a machine names its running system by, which root alone
/// moves.
const SYSTEM: &str = "/run/current-system";

/// The most paths one command asks nix of by name; more are asked in
/// further commands. A store path runs to some two hundred letters,
/// so these stay well within the words one command carries on any
/// system a node runs on.
const MOST_NAMED: usize = 1_000;

/// The most of a word nix said that a log's line repeats: longer
/// than any store path, and no more of a word that is none.
const MOST_OF_A_WORD: usize = 300;

/// Has nix check that the build at `path` is signed by a key it trusts,
/// and each path it needs that the running system doesn't hold.
///
/// # Errors
///
/// When nix finds one of them unsigned, in nix's words.
pub(super) async fn found_signed(given: &Given, path: &Path) -> Result<(), String> {
    let needs = match beyond_the_system(given, path).await {
        Ok(needs) => needs,
        Err(why) => {
            said!(
                "mycelium: nothing {} needs is let by as the running system's own, since \
                 {why}: it and all it needs are asked their signatures",
                path.display()
            );
            let whole = ["store", "verify", "--sigs-needed", "1", "--recursive"].map(OsStr::new);
            return said(&given.verify, &whole, path, "find signed")
                .await
                .map(drop);
        }
    };
    // The build is named in each command, so one that needs nothing
    // beyond the system is still asked.
    let mut named: Vec<&[String]> = needs.chunks(MOST_NAMED).collect();
    if named.is_empty() {
        named.push(&[]);
    }
    for some in named {
        let asked = ["store", "verify", "--sigs-needed", "1"];
        let asked: Vec<&OsStr> = asked
            .into_iter()
            .chain(some.iter().map(String::as_str))
            .map(OsStr::new)
            .collect();
        said(&given.verify, &asked, path, "find signed").await?;
    }
    Ok(())
}

/// The running system as a log's line names it: the store path its
/// link leads to now, or the link itself where it leads nowhere.
fn running_system() -> String {
    std::fs::read_link(SYSTEM).map_or_else(
        |_| SYSTEM.to_owned(),
        |system| system.display().to_string().escape_debug().to_string(),
    )
}

/// The paths the build at `path` needs that the running system doesn't
/// hold, the build itself left out since it is asked whatever holds
/// it, having said in the log how many the system holds.
///
/// # Errors
///
/// Why nothing is let by, in words for the log: nix doesn't say what
/// either needs in entries of the store, what is left can't be asked
/// by name, or the system moved on while nix was asked.
async fn beyond_the_system(given: &Given, path: &Path) -> Result<Vec<String>, String> {
    // Read on both sides of nix's answer: where both name one system,
    // what nix said is what that system holds, and the log can name it.
    let named = running_system();
    let system = needs_of(given, Path::new(SYSTEM)).await?;
    let system_now = running_system();
    if system_now != named {
        return Err(format!(
            "the running system moved from {named} to {system_now} as nix was asked what it \
             needs"
        ));
    }
    let held: HashSet<&str> = system.iter().map(String::as_str).collect();
    let (ours, needs): (Vec<String>, Vec<String>) = needs_of(given, path)
        .await?
        .into_iter()
        .filter(|need| Path::new(need) != path)
        .partition(|need| held.contains(need.as_str()));
    let derivation = |need: &&String| {
        Path::new(need)
            .extension()
            .is_some_and(|kind| kind == "drv")
    };
    if let Some(built) = needs.iter().find(derivation) {
        return Err(format!(
            "{built} among them is a derivation, which nix may read as what it builds"
        ));
    }
    let (let_by, all) = (ours.len(), ours.len() + needs.len());
    // The system is named by its store path, since the link moves on
    // and a later reader can ask nix what this one held.
    let system = system_now;
    match let_by {
        _ if all == 0 => said!(
            "mycelium: {} needs nothing but itself, so nothing is let by as the running \
             system's own ({system}) and it alone is asked its signature",
            path.display()
        ),
        0 => said!(
            "mycelium: none of the {all} paths {} needs is the running system's own \
             ({system}), so each is asked its signature",
            path.display()
        ),
        _ => said!(
            "mycelium: {let_by} of the {all} paths {} needs are the running system's own \
             ({system}), and are asked no signature",
            path.display()
        ),
    }
    Ok(needs)
}

/// What nix says `of` needs, itself among them, each an entry of the
/// node's store.
///
/// # Errors
///
/// In words for the log, where nix refuses, says nothing, or says a
/// word that is no such entry.
async fn needs_of(given: &Given, of: &Path) -> Result<Vec<String>, String> {
    let query = ["--query", "--requisites"].map(OsStr::new);
    let told = said(&given.realise, &query, of, "say what is needed by")
        .await
        .map_err(|error| error.replace('\n', "; "))?;
    let Ok(told) = String::from_utf8(told) else {
        return Err(format!("what nix said {} needs is no text", of.display()));
    };
    let needs: Vec<String> = told.lines().map(str::to_owned).collect();
    if needs.is_empty() {
        return Err(format!("nix said nothing of what {} needs", of.display()));
    }
    if let Some(word) = needs.iter().find(|need| !stored(given, need)) {
        let word: String = word.chars().take(MOST_OF_A_WORD).collect();
        return Err(format!(
            "nix said {} needs {word:?}, which is no entry of {}",
            of.display(),
            given.store.display()
        ));
    }
    Ok(needs)
}

/// Whether `need` is an entry of the node's store, spelled as one is:
/// the store, and below it one name that is a hash in nix's own
/// letters, a dash, and a name of letters, digits and [`NAME_MARKS`].
/// So it names no file below a build, and nix reads no option or
/// output into it.
fn stored(given: &Given, need: &str) -> bool {
    let plain = |letter: char| letter.is_ascii_alphanumeric() || NAME_MARKS.contains(letter);
    // Letter for letter, not as a path, which reads a doubled or a
    // last slash, or a `.` between, as nothing.
    let entry = (given.store.to_str())
        .and_then(|store| need.strip_prefix(store))
        .and_then(|below| below.strip_prefix('/'));
    entry.is_some_and(|entry| name_of(entry).is_some() && entry.chars().all(plain))
}
