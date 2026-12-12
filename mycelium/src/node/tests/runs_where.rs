//! The tests of a run that names a folder this machine hasn't: an
//! agent's that its launcher runs as another account, as a room runs
//! one, is refused as naming a folder that isn't there, where it was
//! begun in the node's own home, which that account can't enter and
//! the run never asked for; any other still begins in that machine's
//! home, as a start begun under its asker's own home does.

use super::runs_beside::{a_room_sharing, heard, refused};
use super::*;

mod named;

/// A cell's run on skiff of `pwd -P`, asked of its own node and
/// naming `folder`.
fn a_cells_run_in(folder: &Path) -> Run {
    Run {
        folder: Some(folder.to_owned()),
        by: Some(By::Agent(crate::declared::Kind::Fence)),
        ..run_of("skiff", "pwd -P")
    }
}

// Measured from the person's own machine on 10 December 2026: a run
// sent to a room naming a folder that room hadn't was refused as
// `can't begin this in /home/mycelium, since its launcher runs it as
// account 1001 (worker), which can't enter /home/mycelium`. The node
// had put its own home in the place of the folder named, so the words
// told an asker of a folder it never named and nothing of the one that
// was missing; where that account could enter the node's home, the run
// ran there and was answered as run.
#[tokio::test]
async fn an_agents_run_its_launcher_runs_as_another_account_is_refused_a_folder_it_lacks() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let mut link = a_room_sharing(dir.path());
    // Its own account, which no test can change, stands in for the
    // worker's.
    link.launches_as = Some(rustix::process::geteuid().as_raw());
    let gone = dir.path().join("gone");
    let why = refused(&link, a_cells_run_in(&gone)).await;
    assert_eq!(
        why,
        format!(
            "skiff has no folder {}, which the run names",
            gone.display()
        ),
        "refused as naming a folder that isn't there, and nothing run"
    );
    // One named from home is looked for under the node's own, and the
    // refusal says where.
    let within = Path::new("none-such/of-a-run");
    let why = refused(&link, a_cells_run_in(within)).await;
    let home = std::env::home_dir().expect("a home");
    assert_eq!(
        why,
        format!(
            "skiff has no folder {} under {}, which the run names",
            within.display(),
            home.display()
        ),
        "one named from home says the home it was looked for under"
    );
    // A folder that is there is run in as before.
    let there = dir.path().join("there");
    fs::create_dir(&there).expect("made");
    let (_, said) = (link.run(a_cells_run_in(&there)).await).expect("it is taken");
    let (out, ended) = heard(said).await;
    assert_eq!(ended, Ran::Exited(0), "it runs to its end");
    assert!(
        String::from_utf8_lossy(&out).ends_with(&format!(
            "{}\n",
            there.canonicalize().expect("it resolves").display()
        )),
        "in the folder it named: {}",
        String::from_utf8_lossy(&out)
    );
}

// Left the fall until its caller names none: a run no launcher runs
// as another account begins under the home of the account that asked
// it, where a folder kept at the same place on each machine is found
// on either, so home may still stand in for one that is gone.
#[tokio::test]
async fn a_run_no_launcher_runs_as_another_account_still_begins_at_home() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let mut link = a_room_sharing(dir.path());
    link.launches_as = None;
    let gone = dir.path().join("gone");
    let home = std::env::home_dir().filter(|home| home.is_dir());
    match (link.run(a_cells_run_in(&gone)).await, home) {
        (Ok((_, said)), Some(home)) => {
            let (out, ended) = heard(said).await;
            assert_eq!(ended, Ran::Exited(0), "it runs to its end");
            let home = home.canonicalize().expect("it resolves");
            assert!(
                String::from_utf8_lossy(&out).ends_with(&format!("{}\n", home.display())),
                "in this machine's home: {}",
                String::from_utf8_lossy(&out)
            );
        }
        // A build's home is no folder at all, so there it only says
        // it was refused no folder.
        (Ok(_), None) => {}
        (Err(why), _) => assert!(
            !why.contains("has no folder"),
            "it is refused no folder it names: {why}"
        ),
    }
}
