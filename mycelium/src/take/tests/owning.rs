//! A node told its unit's own build of mycelium. A build taken is
//! started for as long as its link names it, whatever build the unit
//! comes to hold, so a node that finds its unit's own the newer lets
//! the link go, and ends to be started as that.

use super::started::Started;
use super::*;

/// A machine whose link names a build that says the revision `taken`,
/// as its node starts as that build, told that its unit's own build is
/// one that says the revision `own`: the machine, the build its link
/// names and its unit's own.
fn told_its_own(taken: Option<&str>, own: Option<&str>) -> (Stood, PathBuf, PathBuf) {
    let mut tern = stood();
    let path = tern.build_at("mmm-mycelium", true, taken);
    std::os::unix::fs::symlink(&path, tern.links().join(pointed::LINK)).expect("its link");
    tern.given.runs = path.join("bin/mycelium");
    let own = tern.build_at("nnn-mycelium", true, own);
    tern.given.own = Some(own.clone());
    (tern, path, own)
}

/// Why a link is let go for the unit's `own` build.
fn newer(own: &Path) -> String {
    format!(
        "its unit's own build, {}, is newer, at revision 2000 to its 1000, so its link is let go",
        own.display()
    )
}

#[test]
fn a_node_whose_units_own_build_is_newer_lets_its_link_go_and_ends() {
    let (tern, path, own) = told_its_own(Some("1000\n"), Some("2000\n"));
    for root in [pointed::BEFORE, pointed::TAKEN] {
        std::os::unix::fs::symlink(&path, tern.links().join(root)).expect("held by nix");
    }
    let Started::LetGo(taken) = started::started(&tern.given) else {
        panic!("it lets its link go");
    };
    assert_eq!(tern.linked(), None, "so its unit starts its own build");
    let held = |root: &str| std::fs::symlink_metadata(tern.given.links.join(root)).is_ok();
    assert!(
        !held(pointed::BEFORE) && !held(pointed::TAKEN),
        "and nix holds neither the build let go nor the one before it, which no way back \
         should name"
    );
    assert_eq!(
        (taken.path.as_path(), taken.ended.as_str(), taken.why),
        (path.as_path(), "let go", Some(newer(&own))),
        "it answers what it let go, and why"
    );
    let fact = tern.fact().expect("its fact is kept");
    assert_eq!(
        (&fact["kind"], &fact["path"], &fact["ended"], &fact["why"]),
        (
            &json!("mycelium"),
            &json!(path),
            &json!("let go"),
            &json!(newer(&own))
        ),
        "its `taken` fact says the build was let go: {fact}"
    );
}

// Once the link is gone the node ends for its unit's own build, so it
// says so whatever else stays beside where the link was.
#[test]
fn a_link_let_go_is_said_though_what_nix_held_cant_be_removed_with_it() {
    let (tern, path, own) = told_its_own(Some("1000\n"), Some("2000\n"));
    // A folder is removed as no file is.
    std::fs::create_dir_all(tern.links().join(pointed::BEFORE)).expect("a folder in the way");
    std::os::unix::fs::symlink(&path, tern.links().join(pointed::TAKEN)).expect("held by nix");
    let Started::LetGo(taken) = started::started(&tern.given) else {
        panic!("it lets its link go, whatever stays beside it");
    };
    assert_eq!(
        (taken.ended.as_str(), taken.why),
        ("let go", Some(newer(&own)))
    );
    assert_eq!(tern.linked(), None, "its link is gone");
    assert!(
        std::fs::symlink_metadata(tern.given.links.join(pointed::TAKEN)).is_err(),
        "and so is what could be removed, after what couldn't"
    );
    let fact = tern.fact().expect("its fact is kept");
    assert_eq!(
        (&fact["path"], &fact["ended"]),
        (&json!(path), &json!("let go")),
        "its `taken` fact says the link was let go, as it was: {fact}"
    );
}

#[test]
fn a_build_on_trial_is_let_go_with_its_trial_for_its_units_newer_build() {
    let (tern, path, own) = told_its_own(Some("1000\n"), Some("2000\n"));
    let trial = tern.build("ooo-mycelium", true);
    pointed::point(&tern.given.links, &trial, None, (true, &Onward::No))
        .expect("its link is pointed");
    pointed::count(&tern.given.links).expect("its start is counted");
    // What says the build before stands unproved goes with them, and
    // so does the word its take asked a passing with: the next build
    // taken here is another take's, which says its own.
    let beside = [
        (pointed::BEFORE, &path),
        (pointed::TAKEN, &trial),
        ("mycelium.unproved", &path),
        ("mycelium.onward", &trial),
    ];
    for (root, build) in beside {
        std::os::unix::fs::symlink(build, tern.links().join(root)).expect("beside its link");
    }
    let mut given = tern.given.clone();
    given.runs = trial.join("bin/mycelium");
    let Started::LetGo(taken) = started::started(&given) else {
        panic!("it lets its link go");
    };
    assert_eq!(
        (taken.path, taken.ended.as_str(), taken.why),
        (trial, "let go", Some(newer(&own)))
    );
    let left: Vec<_> = std::fs::read_dir(&tern.given.links)
        .expect("its links")
        .filter_map(Result::ok)
        .map(|entry| entry.file_name())
        .collect();
    assert!(
        left.is_empty(),
        "neither its link, its trial nor what nix held is left, so nothing leads back to {}: \
         {left:?}",
        path.display()
    );
}

#[test]
fn a_link_stays_where_the_units_own_build_is_no_newer_or_cannot_be_told() {
    for (taken, own, why) in [
        (Some("1000\n"), Some("1000\n"), "a build as new"),
        (Some("1000\n"), Some("999\n"), "an older build"),
        (Some("1000\n"), None, "a build that says no revision"),
        (Some("1000\n"), Some("0\n"), "a build of no commit"),
        (None, Some("2000\n"), "a link to a build that says none"),
    ] {
        let (tern, path, _) = told_its_own(taken, own);
        assert_eq!(
            started::started(&tern.given),
            Started::Standing,
            "{why} lets no link go"
        );
        assert_eq!(tern.linked(), Some(path), "{why} leaves the link");
        assert_eq!(tern.fact(), None, "and says nothing of it");
    }
}

/// What a node said of running the build its link names over its
/// unit's own, a line for each start.
fn said_of_running() -> Vec<String> {
    let said = crate::lines::said().into_iter();
    said.filter(|line| line.starts_with("mycelium: this node runs "))
        .collect()
}

#[test]
fn a_node_running_a_taken_build_over_its_units_own_says_so_and_why_at_each_start() {
    let unsaid = "its unit's own says no revision, so nothing says it is the newer";
    for (taken, own, why) in [
        (Some("1000\n"), None, unsaid),
        (Some("1000\n"), Some("0\n"), unsaid),
        (None, None, unsaid),
        (None, Some("2000\n"), "the taken build says no revision"),
        (
            Some("1000\n"),
            Some("1000\n"),
            "its unit's own is revision 1000, no newer than the taken build's 1000",
        ),
        (
            Some("1000\n"),
            Some("999\n"),
            "its unit's own is revision 999, no newer than the taken build's 1000",
        ),
    ] {
        let (tern, path, own) = told_its_own(taken, own);
        let before = said_of_running().len();
        let line = format!(
            "mycelium: this node runs {}, the build a take pointed its link at, not its \
             unit's own, {}: {why}",
            path.display(),
            own.display()
        );
        assert_eq!(
            started::started(&tern.given),
            Started::Standing,
            "it stands on the build its link names"
        );
        assert_eq!(
            said_of_running()[before..],
            [line.as_str()],
            "it says once which build it runs, and why its link stays"
        );
        assert_eq!(
            started::started(&tern.given),
            Started::Standing,
            "and stands on it at its next start"
        );
        assert_eq!(
            said_of_running()[before..],
            [line.as_str(), line.as_str()],
            "and once more at its next start"
        );
    }
}

#[test]
fn a_node_says_nothing_of_a_taken_build_it_doesnt_run_over_its_units_own() {
    let before = said_of_running().len();
    let (mut tern, path, _) = told_its_own(Some("1000\n"), Some("999\n"));
    tern.given.own = Some(path);
    assert_eq!(
        started::started(&tern.given),
        Started::Standing,
        "it stands where its unit's own is the build its link names"
    );
    assert_eq!(
        said_of_running().len(),
        before,
        "its unit's own is the build its link names"
    );
    let (mut tern, _, own) = told_its_own(Some("1000\n"), Some("999\n"));
    tern.given.runs = own.join("bin/mycelium");
    assert_eq!(
        started::started(&tern.given),
        Started::Standing,
        "it stands where it runs its unit's own"
    );
    assert_eq!(said_of_running().len(), before, "it runs its unit's own");
    let (mut tern, _, _) = told_its_own(Some("1000\n"), Some("999\n"));
    tern.given.own = None;
    assert_eq!(
        started::started(&tern.given),
        Started::Standing,
        "it stands where it is told no build"
    );
    assert_eq!(said_of_running().len(), before, "it is told no build");
    let (tern, _, _) = told_its_own(Some("1000\n"), Some("2000\n"));
    assert!(
        matches!(started::started(&tern.given), Started::LetGo(_)),
        "its unit's newer build lets the link go"
    );
    assert_eq!(
        said_of_running().len(),
        before,
        "a link let go for its unit's newer build is said as let go alone"
    );
}

#[test]
fn a_link_stays_where_the_node_is_told_no_build_or_runs_another_than_its_link_names() {
    let (mut tern, path, own) = told_its_own(Some("1000\n"), Some("2000\n"));
    tern.given.own = None;
    assert_eq!(started::started(&tern.given), Started::Standing);
    assert_eq!(tern.linked(), Some(path.clone()), "told of no build");
    // What starts it reads no link, so the link shadows nothing.
    tern.given.own = Some(own.clone());
    tern.given.runs = own.join("bin/mycelium");
    assert_eq!(started::started(&tern.given), Started::Standing);
    assert_eq!(tern.linked(), Some(path), "started as its unit's own");
}
