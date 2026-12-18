//! The tests of the person's run on a machine whose sessions run as
//! its node's own account, as the person's own machine's do: it goes
//! through no launcher, whatever that machine declares for its
//! unfenced sessions, since it is the person's there already.

use super::super::runs_beside::declared;
use super::super::*;
use super::{a_machine_sharing, heard};

// The person's run on their own machine is theirs: no words stand
// between the node and the command, and a declaration of words for
// unfenced sessions, which such a machine may make, changes nothing.
#[tokio::test]
async fn the_persons_run_goes_through_no_launcher_where_sessions_run_as_the_node() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let mut link = a_machine_sharing(dir.path());
    link.launches_as = None;
    link.launches_home = None;
    let mut said = declared(&link);
    let strict = said["fence"]["strict"].clone();
    said["fence"]["none"] = strict;
    let written = serde_json::to_vec(&said).expect("it is JSON");
    fs::write(&link.declared, written).expect("this machine's declaration is written");
    let within = dir.path().join("within");
    fs::create_dir(&within).expect("made");
    let asked = Run {
        folder: Some(within),
        from: Some("tern".to_owned()),
        made: true,
        ..run_of("skiff", "echo ${FENCED:-through-no-launcher}")
    };
    let (_, said) = link.run(asked).await.expect("it is taken");
    let (out, ended) = heard(said).await;
    assert_eq!(ended, Ran::Exited(0), "it runs to its end");
    assert_eq!(
        String::from_utf8_lossy(&out),
        "through-no-launcher\n",
        "no words stand between the node and the person's command"
    );
}
