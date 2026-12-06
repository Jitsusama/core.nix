//! A head that moves what every check evaluates is apart from no run.

use super::*;

// The flake's lock, the flake and the root's list of checks say what
// every check is: a head that moves one changes what each rider's
// run evaluated, though it shares no file with any. Judged by files
// alone it merged beside every run, and the train then landed riders
// on a main whose checks no run of theirs had built. A rider that
// moves one is as any rider: its run evaluated it. And a folder's
// own `checks.nix` is that folder's, shared as any file is.
#[test]
fn a_head_that_moves_what_every_check_evaluates_is_apart_from_no_run() {
    let (repo, main) = repository("beside-evaluated");
    let rider = commit(&repo, &main, &[("rider.txt", "the rider's\n")], &[]);
    for root in ["flake.lock", "flake.nix", "checks.nix"] {
        let moves = commit(&repo, &main, &[(root, "moved\n")], &[]);
        let shared = apart(&repo, &main, &moves, std::slice::from_ref(&rider))
            .err()
            .unwrap_or_default();
        assert!(
            shared.contains(root) && shared.contains(short(&rider)),
            "a head moving {root} was judged apart from a run, or wasn't told so: {shared:?}"
        );
        let own = commit(&repo, &main, &[("own.txt", "its own\n")], &[]);
        assert_eq!(
            apart(&repo, &main, &own, std::slice::from_ref(&moves)),
            Ok(()),
            "a head apart from a rider that moves {root} wasn't judged apart"
        );
    }
    let folders = commit(&repo, &main, &[("tools/checks.nix", "{ }\n")], &[]);
    assert_eq!(
        apart(&repo, &main, &folders, &[rider]),
        Ok(()),
        "a head moving a folder's own list of checks wasn't judged apart"
    );
    fs::remove_dir_all(&repo).unwrap();
}
