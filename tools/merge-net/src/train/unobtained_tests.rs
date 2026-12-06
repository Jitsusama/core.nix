//! Which reds run once more, by the words of the gate that ended red on
//! 6 December, and what the ride does with one.

use std::fs;

use super::super::tests::{merging, root};
use super::super::{Rider, Run, board, fell, folder, riders, right_of_way, runs_once_more};
use super::{Again, said, said_again, unobtained};

/// The derivation nix couldn't obtain on 6 December.
const LACKED: &str = "/nix/store/xmqccj2ym364a8pqgdx8wxc6w2nmicc9-treefmt-check.drv";

/// The gate's words of 6 December, cut to the lines that say how it
/// went, with `between` where its builds' own lines were.
fn words(between: &str) -> String {
    format!(
        "nix-offload: this machine builds for itself, so changed-checks runs here\n\
         comparing x86_64-linux's checks at 0508b74d7470 with the working tree\n\
         these 151 derivations will be built:\n  \
         /nix/store/5ip905h7xp8wr5h3pqgw2nifzjbwq5ih-example-darwin.drv\n\
         don't know how to build these paths:\n  {LACKED}\n\
         building '/nix/store/5ip905h7xp8wr5h3pqgw2nifzjbwq5ih-example-darwin.drv'...\n\
         {between}\
         commands-agree> 162 of 219 commands agree with docs/commands.md.\n\
         error: failed to obtain derivation of '{LACKED}'\n\
         KIND     CHECK\n\
         changed  formatting\n\
         changed-checks: the run took 1438.0 s: the base 493.9 s, the tree 936.8 s, the \
         build 282.0 s\n\
         \u{2715} a check the change touched failed\n"
    )
}

#[test]
fn a_red_naming_only_a_derivation_nix_couldnt_obtain_names_it() {
    assert_eq!(
        unobtained(&words("")),
        [LACKED],
        "the red of 6 December, which named no failed build, didn't name the derivation nix \
         couldn't obtain"
    );
    let said = said(
        "f3f0d656cc2e",
        &[LACKED.to_owned()],
        "/state/f3.log".as_ref(),
    );
    for part in ["f3f0d656cc2e", LACKED, "once more", "/state/f3.log"] {
        assert!(
            said.contains(part),
            "the train's word lacks {part:?}: {said}"
        );
    }
    let again = said_again("f3f0d656cc2e", &[LACKED.to_owned()]);
    assert!(
        again.contains(LACKED) && again.contains("already"),
        "the train's word for a second such red doesn't say it ran already: {again}"
    );
}

// A rider may have broken what failed, so each of these is judged as
// before: the same words without the one line name the derivation.
#[test]
fn a_red_that_says_anything_else_failed_names_none() {
    assert_eq!(
        unobtained(&words("formatting> all good\n")),
        [LACKED],
        "a build's own line kept the red of 6 December from naming its derivation"
    );
    for (between, what) in [
        (
            "error: Cannot build '/nix/store/abc-treefmt-check.drv'.\n       \
             Reason: builder failed with exit code 1.\n",
            "a build that failed",
        ),
        (
            "error: path '/nix/store/abc-source' is not valid\n",
            "an error of another kind",
        ),
        (
            "error: build of '/nix/store/abc-x.drv^out' failed\n",
            "nix's list of failed builds",
        ),
        (
            "\u{2715} no builder took the build\n",
            "a part that gave up for itself",
        ),
    ] {
        assert!(
            unobtained(&words(between)).is_empty(),
            "a red with {what} beside the derivation nix couldn't obtain was to run again"
        );
    }
    // A build prints under its name, so one saying nix's line names none.
    let printed = "formatting> error: failed to obtain derivation of '/nix/store/abc-x.drv'\n\
                   \u{2715} a check the change touched failed\n";
    assert!(
        unobtained(printed).is_empty(),
        "a build's own words named a derivation nix couldn't obtain"
    );
}

#[test]
fn riders_whose_red_names_only_such_a_derivation_stay_aboard_and_run_once_more() {
    let root = root("unobtained-once-more");
    fs::create_dir_all(folder(&root)).unwrap();
    let rider = Rider {
        head: "a1".to_owned(),
        branch: "jitsusama/a1".to_owned(),
        at: 10,
        shares: false,
        tell: None,
    };
    board(&root, &rider).unwrap();
    let (mergings, merged) = ([merging("a1", 1)], ["a1".to_owned()]);
    let log = folder(&root).join("c1.log");
    fs::write(&log, words("")).unwrap();
    let now = crate::state::now();
    let run = Run::of(&mergings, &merged, now);
    let mut again = Again::default();
    right_of_way::run_begins(&root, now, &log);
    assert!(
        runs_once_more(&root, "c1", &log, &run, &mut again),
        "riders whose red named no failed build, only a derivation nix couldn't obtain, \
         weren't run once more"
    );
    assert!(
        right_of_way::runs(&root, now).is_none(),
        "the run that ended red still holds main"
    );
    assert!(
        riders(&root).len() == 1 && fell(&root, "a1").is_none(),
        "a rider fell, or left the train, for a derivation nix couldn't obtain"
    );
    // Their second red is judged as any other, whatever it names.
    right_of_way::run_begins(&root, now, &log);
    assert!(
        !runs_once_more(&root, "c2", &log, &run, &mut again),
        "riders the train ran once more already ran a third time"
    );
    assert!(
        right_of_way::runs(&root, now).is_some(),
        "a red left to be judged had its run ended before its judging"
    );
    // Other riders haven't run again yet.
    let (others, other) = ([merging("b2", 2)], ["b2".to_owned()]);
    assert!(
        runs_once_more(
            &root,
            "c3",
            &log,
            &Run::of(&others, &other, now),
            &mut again
        ),
        "riders that hadn't run once more were held to another's second red"
    );
    // A red a build failed in is no such red.
    let broke = "error: Cannot build '/nix/store/abc-x.drv'.\n       Reason: builder failed \
                 with exit code 1.\n";
    fs::write(&log, words(broke)).unwrap();
    assert!(
        !runs_once_more(&root, "c4", &log, &run, &mut Again::default()),
        "a red in which a build failed ran once more"
    );
    fs::remove_dir_all(&root).unwrap();
}
