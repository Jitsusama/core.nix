//! A build sent to the lent builder, in a checkout that moves under
//! the run: what is built there is the commit the run compared, and
//! nothing where the run compared no commit.

use std::fs;

use super::building::{kept_as_files, lent_a_builder};
use super::{BUILT, StandIn, text};

/// What a run that builds, and no VM test, is given.
const BUILDING: [&str; 4] = ["--system", "x86_64-linux", "--build", "--no-vm"];

/// The flake of each build the lent builder was sent, in order.
fn sent_each(stand_in: &StandIn) -> Vec<String> {
    fs::read_to_string(stand_in.path("sent-each"))
        .unwrap_or_default()
        .lines()
        .map(str::to_owned)
        .collect()
}

// The word a lent builder is sent names a commit for it to fetch, and
// a check built alone is sent minutes to an hour after the comparison.
// Read afresh at each build, that commit was whatever the checkout had
// become: a run that compared one commit passed on a build of another,
// under the names the first one's comparison chose. So every send
// names the commit the run compared. And since the run evaluated at
// that commit and the builder fetches it from origin, a checkout that
// has moved to another commit and been worked in since costs the run
// no send: built here, each such check took this machine a build the
// lent builder is there to spare it.
#[test]
fn a_checkout_that_moved_and_changed_since_the_comparison_is_sent_the_commit_compared() {
    let stand_in = kept_as_files("lending-head-moved", &["new"]);
    lent_a_builder(&stand_in);
    fs::write(stand_in.path("head-once-sent"), "0000111122223333aaaa\n").expect("written");
    fs::write(stand_in.path("dirty-once-sent"), "").expect("written");
    let invalid = format!("{}\n", stand_in.path("n.drv").display());
    fs::write(stand_in.path("invalid"), invalid).expect("written");

    let ran = stand_in.run(&BUILDING);

    let said = text(&ran.stderr);
    assert!(ran.status.success(), "{said}");
    let sent = sent_each(&stand_in);
    assert!(
        sent.iter()
            .all(|flake| flake == "github:someone/thing/fedcba9876543210fedc"),
        "a build was sent at a commit the run didn't compare: {sent:?}"
    );
    assert_eq!(
        (sent.len(), stand_in.built(), said.contains("building here")),
        (2, String::new(), false),
        "a check was built here though origin has the commit the run compared: {said}"
    );
    assert!(
        !stand_in.path("clean").exists()
            && fs::read_to_string(stand_in.path("head")).is_ok_and(|head| head.starts_with("0000")),
        "the checkout neither moved nor changed under the run, so the case showed nothing"
    );
}

// The other way round: a tree that had changes when the run compared
// it, committed and pushed while the first build went. Its commit lacks
// nothing the tree holds by then, but the run compared no commit, so
// the check built alone is sent nowhere and built here from the tree
// as it stands, as the build before it was.
#[test]
fn a_tree_that_had_changes_when_compared_is_sent_nowhere_once_it_is_its_commit() {
    let stand_in = kept_as_files("lending-clean-later", &["new"]);
    let offload = stand_in.path("offload");
    fs::create_dir_all(&offload).expect("its folder");
    fs::write(offload.join("machines-with-standing"), "").expect("written");
    let lent = "ssh-ng://lent?compress=true&ssh-key=/the/key\n";
    fs::write(offload.join("store"), lent).expect("written");
    fs::write(stand_in.path("clean-once-built"), "").expect("written");
    let invalid = format!("{}\n", stand_in.path("n.drv").display());
    fs::write(stand_in.path("invalid"), invalid).expect("written");

    let ran = stand_in.run(&BUILDING);

    let said = text(&ran.stderr);
    assert!(ran.status.success(), "{said}");
    let built = stand_in.built();
    assert_eq!(
        (sent_each(&stand_in), built.lines().count()),
        (Vec::new(), 2),
        "a tree the run compared with changes in it was sent at a commit: {said}"
    );
    let as_it_stands = format!(
        " git+file://{}#checks.x86_64-linux.new\n",
        stand_in.path("repo").display()
    );
    assert!(
        built.starts_with(BUILT) && built.ends_with(&as_it_stands) && !built.contains("?rev="),
        "a tree compared with changes in it was built at a commit once it was one: {built}"
    );
    let why = "changed-checks: building here, since the working tree differed from its commit \
               when this run compared it\n";
    assert_eq!(
        said.matches(why).count(),
        2,
        "why each build was made here wasn't said: {said}"
    );
}
