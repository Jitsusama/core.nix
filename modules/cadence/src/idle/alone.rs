//! `cadence idle`: the tick's idle pass alone, for a machine that runs
//! sessions and none of what the tick watches beside them: no card, no
//! units, no revive, no fetch. The tick ran only on the person's
//! machine, so a session on a machine a node made was asked by nobody
//! where it sat; a timer there runs this, and each machine asks its own
//! (Joel, 10 Dec 02:02Z: "cloud machines and non cloud machines need to
//! be treated the same").
//!
//! On such a machine a line is said by the node, and only its own
//! account may ask it to (PUR3W9 a27f8203: as the node's account a line
//! from CADENCE was taken, and as the sessions' account no node
//! answered). So the node's account runs this there, told the home of
//! the account whose sessions it asks, and reads their folders by path.

use std::env;
use std::path::{Path, PathBuf};

use terminal_kit::Failure;

use super::tell::{sayable, wake_by};
use crate::mesh::Mesh;

/// What `cadence idle` was asked.
#[derive(Debug, Default, PartialEq, Eq)]
struct Asked {
    /// The realm whose node holds this machine's sessions and says its
    /// lines.
    realm: Option<String>,
    /// The home of the account whose sessions it asks, where another
    /// account runs it.
    home: Option<PathBuf>,
}

/// Reads what `cadence idle` was asked from `args`, the words after it.
fn asked(mut args: impl Iterator<Item = String>) -> Result<Asked, Failure> {
    let wrongly = |what: &str| Err(crate::wrongly("idle", what));
    let mut asked = Asked::default();
    while let Some(flag) = args.next() {
        match (flag.as_str(), args.next()) {
            ("--realm", Some(realm)) if asked.realm.is_none() && sayable(&realm) => {
                asked.realm = Some(realm);
            }
            ("--home", Some(home)) if asked.home.is_none() && Path::new(&home).is_absolute() => {
                asked.home = Some(PathBuf::from(home));
            }
            ("--realm", _) => {
                return wrongly(
                    "--realm takes a realm's name, of letters, digits and hyphens, once",
                );
            }
            ("--home", _) => return wrongly("--home takes a folder's whole path, once"),
            _ => return wrongly("it takes --realm and --home, each with its value, and no more"),
        }
    }
    Ok(asked)
}

/// Where the sessions' harness keeps its state and pi its own folder,
/// for the account whose sessions are asked: under `theirs`, the home
/// `--home` names, by the paths every account's default to; else this
/// account's own `state_home`, and `agent`, the folder pi was told to
/// use, or the one under this account's `home`.
fn read_from(
    theirs: Option<&Path>,
    home: &Path,
    state_home: PathBuf,
    agent: Option<PathBuf>,
) -> (PathBuf, PathBuf) {
    let (state, agent) = match theirs {
        Some(theirs) => (theirs.join(".local/state"), theirs.join(".pi/agent")),
        None => (state_home, agent.unwrap_or_else(|| home.join(".pi/agent"))),
    };
    (state.join("pi/agentic-harness.pi"), agent.join("sessions"))
}

/// Where the quests' store is: where the harness of this account's
/// sessions says it keeps it, by `PI_QUESTS_ROOT`, as a machine a node
/// made keeps it on the disk its node shares; else in the account's
/// data folder, where the tick reads it, and where a node's account
/// has that disk.
fn quests(named: Option<PathBuf>, data_home: &Path) -> PathBuf {
    named
        .filter(|named| named.is_absolute())
        .unwrap_or_else(|| data_home.join("pi/agentic-harness.pi/quest-workflow/quests"))
}

/// Asks this machine's idle sessions, and tells of each that left its
/// ask unanswered, reading the folders the tick reads (`run` in main.rs)
/// and keeping what it said in this account's own.
///
/// # Errors
///
/// When it is asked wrongly, or the account names no home to keep what
/// it said in.
pub fn run(args: impl Iterator<Item = String>) -> Result<(), Failure> {
    let asked = asked(args)?;
    let (home, state_home, folder) = crate::folders().map_err(crate::failed)?;
    let var = |name: &str| env::var_os(name).map(PathBuf::from);
    let (root, logs) = read_from(
        asked.home.as_deref(),
        &home,
        state_home,
        var("PI_CODING_AGENT_DIR"),
    );
    let data_home = var("XDG_DATA_HOME").unwrap_or_else(|| home.join(".local/share"));
    let quests = quests(var("PI_QUESTS_ROOT"), &data_home);
    let config = crate::hour::config_home(&home, env::var_os("XDG_CONFIG_HOME"));
    let now = crate::now_ms() / 1000;
    let realm = asked.realm.as_deref();
    wake_by(&Mesh { root }, &config, &logs, &quests, &folder, now, realm);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn asked_of(words: &[&str]) -> Option<Asked> {
        asked(words.iter().map(|word| (*word).to_owned())).ok()
    }

    #[test]
    fn idle_takes_a_realm_and_a_home_each_once_or_nothing() {
        assert_eq!(asked_of(&[]), Some(Asked::default()), "asked nothing");
        let both = Asked {
            realm: Some("work".to_owned()),
            home: Some(PathBuf::from("/home/worker")),
        };
        assert_eq!(
            asked_of(&["--realm", "work", "--home", "/home/worker"]).as_ref(),
            Some(&both),
            "its realm and the sessions' home weren't read"
        );
        assert_eq!(
            asked_of(&["--home", "/home/worker", "--realm", "work"]),
            Some(both),
            "the other way round"
        );
        for words in [
            &["--realm"][..],
            &["--realm", "--home"],
            &["--realm", "work home"],
            &["--realm", "work", "--realm", "home"],
            &["--home"],
            &["--home", "worker"],
            &["--home", "/home/worker", "--home", "/home/other"],
            &["--realm", "work", "more"],
            &["--orchestrator", "WCJQSG"],
            &["work"],
        ] {
            assert_eq!(
                asked_of(words),
                None,
                "`cadence idle {}` wasn't refused",
                words.join(" ")
            );
        }
    }

    #[test]
    fn another_accounts_sessions_are_read_under_the_home_named() {
        let (home, state) = (
            Path::new("/var/lib/mycelium"),
            "/var/lib/mycelium/.local/state",
        );
        let told = Some(PathBuf::from("/elsewhere/agent"));
        assert_eq!(
            read_from(
                Some(Path::new("/home/worker")),
                home,
                state.into(),
                told.clone()
            ),
            (
                PathBuf::from("/home/worker/.local/state/pi/agentic-harness.pi"),
                PathBuf::from("/home/worker/.pi/agent/sessions"),
            ),
            "told another account's home, it read its own folders, or the folder pi was \
             told to use for this account"
        );
        assert_eq!(
            read_from(None, home, state.into(), told),
            (
                PathBuf::from("/var/lib/mycelium/.local/state/pi/agentic-harness.pi"),
                PathBuf::from("/elsewhere/agent/sessions"),
            ),
            "told no home, it didn't read this account's state and the folder pi was told"
        );
        assert_eq!(
            read_from(None, home, state.into(), None).1,
            PathBuf::from("/var/lib/mycelium/.pi/agent/sessions"),
            "told no folder of pi's, its logs weren't read under this account's home"
        );
    }

    #[test]
    fn the_quests_are_read_where_the_harness_keeps_them() {
        let data = Path::new("/world/node/share");
        let store = "/somewhere/else/quests";
        assert_eq!(
            quests(Some(PathBuf::from(store)), data),
            PathBuf::from(store),
            "the store the harness names wasn't the one read"
        );
        let under = data.join("pi/agentic-harness.pi/quest-workflow/quests");
        for (named, why) in [
            (None, "none named"),
            (Some(PathBuf::from("quests")), "one that is no whole path"),
            (Some(PathBuf::new()), "one named with no words"),
        ] {
            assert_eq!(
                quests(named, data),
                under,
                "with {why}, the store wasn't read in the account's data folder"
            );
        }
    }
}
