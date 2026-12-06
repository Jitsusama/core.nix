//! A derivation Nix was handed by its file and couldn't obtain: its
//! check is built once more, from the flake.

use std::fs;

use super::building::kept_as_files;
use super::{BUILT, text};

// The look for the file is a moment before Nix reads it, and a file
// that is there isn't one the store still holds: a store collecting
// beside the build can take either in between. Nix then says it
// couldn't obtain the derivation and fails with no build failed, as on
// 6 December. Those checks are built once more, from the flake.
#[test]
fn a_derivation_nix_couldnt_obtain_from_its_file_is_built_once_more_from_the_flake() {
    // One the store stopped holding, then one gone as the build began.
    for left in ["unobtained", "collected"] {
        // A folder of this case's own: the builds' case of a derivation
        // collected is named `collected` too, in the same binary.
        let stand_in = kept_as_files(&format!("obtaining-{left}"), &[]);
        let (new, changed) = (stand_in.path("n.drv"), stand_in.path("a2.drv"));
        fs::write(stand_in.path(left), format!("{}\n", changed.display())).expect("written");

        let ran = stand_in.run(&["--system", "x86_64-linux", "--build", "--no-vm"]);

        let said = text(&ran.stderr);
        assert!(ran.status.success(), "{left}: {said}");
        let repo = stand_in.path("repo");
        let flake = format!("git+file://{}#checks.x86_64-linux", repo.display());
        assert_eq!(
            stand_in.built(),
            format!(
                "{BUILT} {new}^* {}^*\n{BUILT} {new}^* {flake}.a\n",
                changed.display(),
                new = new.display()
            ),
            "{left}: the check Nix couldn't obtain wasn't built once more from the flake, the \
             other handed over beside it"
        );
        assert_eq!(
            said.matches(&built_once_more("a")).count(),
            1,
            "{left}: that a was built once more, and why, wasn't said once: {said}"
        );
        assert_eq!(stand_in.runs()[0]["built"]["passed"], true, "{left}");
    }
}

/// The line a build says of the checks it builds once more, `named`.
fn built_once_more(named: &str) -> String {
    format!(
        "changed-checks: built once more from the flake, as Nix couldn't obtain their \
         derivations from the files it was handed: {named}\n"
    )
}

// What is built once more is only what Nix couldn't obtain: a build
// that failed beside it failed, and isn't built again to pass.
#[test]
fn a_build_that_failed_beside_one_nix_couldnt_obtain_still_fails_the_run() {
    let stand_in = kept_as_files("unobtained-beside", &[]);
    let (new, changed) = (stand_in.path("n.drv"), stand_in.path("a2.drv"));
    fs::write(
        stand_in.path("unobtained"),
        format!("{}\n", changed.display()),
    )
    .expect("written");
    // new is built from the flake, where the stand-in fails it.
    fs::write(stand_in.path("invalid"), format!("{}\n", new.display())).expect("written");
    fs::write(stand_in.path("failing"), "new\n").expect("written");

    let ran = stand_in.run(&["--system", "x86_64-linux", "--build", "--no-vm"]);

    let said = text(&ran.stderr);
    assert!(!ran.status.success(), "a build that failed passed: {said}");
    let repo = stand_in.path("repo");
    let flake = format!("git+file://{}#checks.x86_64-linux", repo.display());
    assert_eq!(
        stand_in.built(),
        format!(
            "{BUILT} {flake}.new {}^*\n{BUILT} {flake}.a\n",
            changed.display()
        ),
        "the failed build was built again, or the one Nix couldn't obtain wasn't: {said}"
    );
    assert!(said.contains(&built_once_more("a")), "{said}");
}

// A flake evaluated beside a derivation handed over by its file can
// fail in the words Nix says of one it couldn't obtain. The check it
// names is built once more, and the flake's own again beside it, so
// the run doesn't pass with that one unbuilt.
#[test]
fn a_flake_that_fails_in_nixs_words_of_a_file_handed_over_passes_nothing_unbuilt() {
    let stand_in = kept_as_files("unobtained-said", &[]);
    let (new, changed) = (stand_in.path("n.drv"), stand_in.path("a2.drv"));
    // new is built from the flake, which the stand-in fails to evaluate.
    fs::write(stand_in.path("invalid"), format!("{}\n", new.display())).expect("written");
    fs::write(stand_in.path("throws"), "new\n").expect("written");
    let forged = format!(
        "error: failed to obtain derivation of '{}'\n",
        changed.display()
    );
    fs::write(stand_in.path("throws.said"), forged).expect("written");

    let ran = stand_in.run(&["--system", "x86_64-linux", "--build", "--no-vm"]);

    let said = text(&ran.stderr);
    assert!(
        !ran.status.success(),
        "a run passed with a check unbuilt: {said}"
    );
    let repo = stand_in.path("repo");
    let flake = format!("git+file://{}#checks.x86_64-linux", repo.display());
    assert_eq!(
        stand_in.built(),
        format!(
            "{BUILT} {flake}.new {}^*\n{BUILT} {flake}.new {flake}.a\n",
            changed.display()
        ),
        "every check wasn't handed to Nix again: {said}"
    );
}

// A check built alone that Nix couldn't obtain is built once more by
// its own build, and what main quarantines of it still excuses it.
#[test]
fn a_check_built_alone_that_nix_couldnt_obtain_is_built_once_more_and_judged_as_ever() {
    let stand_in = kept_as_files("unobtained-alone", &["new"]);
    let (new, changed) = (stand_in.path("n.drv"), stand_in.path("a2.drv"));
    fs::write(stand_in.path("unobtained"), format!("{}\n", new.display())).expect("written");
    fs::write(stand_in.path("failing"), "new\n").expect("written");

    let ran = stand_in.run(&["--system", "x86_64-linux", "--build", "--no-vm"]);

    let said = text(&ran.stderr);
    assert!(ran.status.success(), "{said}");
    let repo = stand_in.path("repo");
    let flake = format!("git+file://{}#checks.x86_64-linux", repo.display());
    assert_eq!(
        stand_in.built(),
        format!(
            "{BUILT} {}^*\n{BUILT} {}^*\n{BUILT} {flake}.new\n",
            changed.display(),
            new.display()
        ),
        "the check built alone wasn't built once more, from the flake: {said}"
    );
    assert!(
        said.contains(&built_once_more("new"))
            && said.contains("new failed, but main quarantines it"),
        "a quarantined check built once more wasn't judged by main's quarantine: {said}"
    );
}
