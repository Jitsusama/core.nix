//! A head that moves what every check evaluates is apart from no run.

use super::*;

// The flake's lock, the flake and the root's list of checks say what
// every check is: a head that moves one changes what each rider's
// run evaluated, though it shares no file with any. Judged by files
// alone it merged beside every run, and the train then landed riders
// on a main whose checks no run of theirs had built. A rider that
// moves one is as any rider: its run evaluated it. And a folder's
// own `checks.nix`, or a flake kept below the top, is that folder's,
// shared as any file is. The head is asked once, whoever rides, and
// told what is so: said to share the file with a rider that never
// touched it, its asker looked for a clash in that rider's change.
#[test]
fn a_head_that_moves_what_every_check_evaluates_is_apart_from_no_run() {
    let (repo, main) = repository("beside-evaluated");
    let rider = commit(&repo, &main, &[("rider.txt", "the rider's\n")], &[]);
    for root in ["flake.lock", "flake.nix", "checks.nix"] {
        let moves = commit(&repo, &main, &[(root, "moved\n")], &[]);
        let aboard: [&[String]; 2] = [std::slice::from_ref(&rider), &[]];
        let told = aboard.map(|riders| {
            apart(&repo, &main, &moves, riders)
                .err()
                .unwrap_or_default()
        });
        let wanted = format!("it moves {root}, which every rider's run evaluated");
        assert!(
            told == [wanted.clone(), wanted],
            "a head moving {root} was judged apart from a run, or told other than that it \
             moves what every rider's run evaluated: {told:?}"
        );
        let own = commit(&repo, &main, &[("own.txt", "its own\n")], &[]);
        assert_eq!(
            apart(&repo, &main, &own, std::slice::from_ref(&moves)),
            Ok(()),
            "a head apart from a rider that moves {root} wasn't judged apart"
        );
    }
    let below = [
        ("tools/checks.nix", "{ }\n"),
        ("examples/flake.nix", "{ }\n"),
    ];
    let folders = commit(&repo, &main, &below, &[]);
    assert_eq!(
        apart(&repo, &main, &folders, &[rider]),
        Ok(()),
        "a head moving a folder's own list of checks, and a flake below the top, wasn't \
         judged apart"
    );
    fs::remove_dir_all(&repo).unwrap();
}

// The landing's last word on a change merged between the train's
// own merges is the same judge by files, and not that rule. The
// recut a moment before lands the riders on a main such a change
// moved, with no run again, as it knows none of the three files: so
// reverting every merge of the run for the same move a moment later
// bought nothing, and cost each rider a revert of the revert. The
// rule sat where both judges read it, and the landing then reverted
// for a move main lets stand.
#[test]
fn a_move_of_what_every_check_evaluates_between_the_trains_merges_is_judged_by_files() {
    let (repo, main) = repository("beside-evaluated-around");
    let one = commit(&repo, &main, &[("one.txt", "one\n")], &[]);
    let two = commit(&repo, &main, &[("two.txt", "two\n")], &[]);
    for root in ["flake.lock", "flake.nix", "checks.nix"] {
        let moves = commit(&repo, &main, &[(root, "moved\n")], &[]);
        let stands = Around::of(&repo, &main, [&one, &two], &moves).judged(&repo);
        assert!(
            matches!(&stands, Ok(said) if said.contains("shares nothing with any rider")),
            "the train's merges didn't stand around a change that moved {root} between \
             them and shares no file with a rider: {stands:?}"
        );
    }
    fs::remove_dir_all(&repo).unwrap();
}
