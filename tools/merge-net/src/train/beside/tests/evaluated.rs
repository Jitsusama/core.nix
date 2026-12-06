//! A head that moves what every check evaluates is apart from no run.

use super::*;

// The flake's lock, the flake and the root's list of checks say what
// every check is: a head that moves one changes what each rider's
// run evaluated, though it shares no file with any. Judged by files
// alone it merged beside every run, and the train then landed riders
// on a main whose checks no run of theirs had built. A rider that
// moves one closes its run from the other side: its run evaluated
// every check by the file as the rider moves it, and the head's
// were built by the file as main holds it, so no run built what
// main holds once both merged. And a folder's own `checks.nix`, or a
// flake kept below the top, is that folder's, shared as any file
// is. The head is asked once, whoever rides and before any rider is
// fetched, and told what is so: said to share the file with a rider
// that never touched it, its asker looked for a clash in that
// rider's change, and told only that a rider couldn't be had, it
// asked again for an answer that could never change.
#[test]
fn a_head_that_moves_what_every_check_evaluates_is_apart_from_no_run() {
    let (repo, main) = repository("beside-evaluated");
    let rider = commit(&repo, &main, &[("rider.txt", "the rider's\n")], &[]);
    let nowhere = "0123456789abcdef0123456789abcdef01234567".to_owned();
    for root in ["flake.lock", "flake.nix", "checks.nix"] {
        let moves = commit(&repo, &main, &[(root, "moved\n")], &[]);
        let aboard: [&[String]; 3] = [
            std::slice::from_ref(&rider),
            &[],
            std::slice::from_ref(&nowhere),
        ];
        let told = aboard.map(|riders| {
            apart(&repo, &main, &moves, riders)
                .err()
                .unwrap_or_default()
        });
        let wanted = format!("it moves {root}, which every rider's run evaluated");
        assert!(
            told.iter().all(|told| *told == wanted),
            "a head moving {root} was judged apart from a run, or told other than that it \
             moves what every rider's run evaluated, a run whose rider can't be had among \
             them: {told:?}"
        );
        let own = commit(&repo, &main, &[("own.txt", "its own\n")], &[]);
        let beside = apart(&repo, &main, &own, std::slice::from_ref(&moves))
            .err()
            .unwrap_or_default();
        let wanted = format!(
            "the rider {} moves {root}, by which every check is evaluated, this change's \
             among them",
            short(&moves)
        );
        assert_eq!(
            beside, wanted,
            "a head beside a rider that moves {root} was judged apart from its run, or \
             told other than which rider moves what"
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
        // Nor is the rule asked of a rider there: one that moved
        // {root} rode its own run.
        let stands = Around::of(&repo, &main, [&one, &moves], &two).judged(&repo);
        assert!(
            matches!(&stands, Ok(said) if said.contains("shares nothing with any rider")),
            "the train's merges didn't stand around a change that shares no file with \
             its riders, one of which moved {root}: {stands:?}"
        );
    }
    fs::remove_dir_all(&repo).unwrap();
}
