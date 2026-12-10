//! How old a run says its tree's last commit was when it began, as git
//! says when the commit was made, and what a run does with an answer
//! that is no time.

use std::fs;

use super::{BASE, StandIn, WORKING, text};

#[test]
fn a_run_says_and_logs_the_age_git_gives_its_trees_last_commit() {
    // The stand-in git says the last commit was made ten minutes ago, and
    // puts a signature's line before it unless asked for none, as git
    // does where `log.showSignature` is set.
    let stand_in = StandIn::new("aged");
    stand_in.checks("base", BASE);
    stand_in.checks("working", WORKING);

    let ran = stand_in.run(&["--system", "x86_64-linux"]);

    let said = text(&ran.stderr);
    assert!(ran.status.success(), "{said}");
    let aged = stand_in.runs()[0]["aged"].as_u64();
    assert!(
        aged.is_some_and(|aged| (600..660).contains(&aged)),
        "a commit made ten minutes before the run was logged as {aged:?} s old: {said}"
    );
    let clause = format!(
        "; the tree's last commit was {} s old when the run began\n",
        aged.unwrap_or(0)
    );
    assert!(
        said.contains("changed-checks: the run took ") && said.contains(&clause),
        "the run's line didn't close on the age it logged: {said}"
    );
}

#[test]
fn an_answer_of_gits_that_is_no_time_is_said_and_the_run_goes_on_with_no_age() {
    let stand_in = StandIn::new("unaged");
    stand_in.checks("base", BASE);
    stand_in.checks("working", WORKING);
    fs::write(stand_in.path("committed"), "a while ago\n").expect("written");

    let ran = stand_in.run(&["--system", "x86_64-linux"]);

    let said = text(&ran.stderr);
    assert!(ran.status.success(), "{said}");
    assert!(
        said.contains("changed-checks: git gave the last commit no time, but \"a while ago\""),
        "what git said in place of a time wasn't shown: {said}"
    );
    assert!(
        !said.contains("last commit was"),
        "a run said an age git never gave: {said}"
    );
    assert!(
        stand_in.runs()[0]["aged"].is_null(),
        "a run logged an age git never gave: {said}"
    );
}
