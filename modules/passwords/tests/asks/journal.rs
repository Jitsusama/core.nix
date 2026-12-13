//! What the daemon's own lines in the journal say of a secret ask, read
//! off its standard error as the journal reads them: a release a grant
//! made that came to nothing is said as a grant's, with the fault of
//! the machine's it failed for in the daemon's own fixed words; and
//! nothing an ask's file says begins a line of its own.

use std::path::Path;

use super::grants::on_main;
use super::{LISTED, answer, put_up_in, row_of, saying, stored_bash, yes};
use crate::common::{Manager, Running, STOPPING};
use serde_json::json;

#[test]
fn a_grants_release_that_fails_is_said_as_a_grants_with_its_fault() {
    // A grant releases with nobody at the desk, so the journal is where
    // a fault of the machine's under one is read. Nothing held that
    // its line says a grant released it, and a manager that stopped was
    // a notice with no why (a council, 2026-12-13).
    let stopping = Manager::Script(STOPPING);
    let running = Running::releasing_of("asks-journal-grant", &[LISTED], &stopping);
    let tree = on_main(&running);
    let argv = saying(&stored_bash());
    let argv: Vec<&str> = argv.iter().map(String::as_str).collect();
    let (first, later) = (
        "4123456789abcdef0123456789abcdef",
        "4223456789abcdef0123456789abcdef",
    );
    put_up_in(&running, &tree, first, LISTED, &argv);
    let mut client = running.client();
    let row = row_of(&mut client, first);
    let said = client.ask(&yes(&row, 812));
    assert_eq!(said["releasing"], true, "the yes: {said}");
    let answered = answer(&running, first);
    assert_eq!(
        answered["state"], "failed",
        "the answer to the yes: {answered}"
    );
    put_up_in(&running, &tree, later, LISTED, &argv);
    let answered = answer(&running, later);
    assert_eq!(
        (&answered["state"], &answered["granted"]),
        (&json!("failed"), &json!(true)),
        "the same ask later wasn't released by the grant, to fail as the first did: {answered}"
    );
    // The manager is started again within a minute of stopping, so the
    // grant's release finds it not yet running, or running and stopping
    // again: either is a fault of the machine's own.
    let logged = running.logged();
    let failed: Vec<&str> = logged
        .lines()
        .filter(|line| line.contains(&format!("secret-asks: {later} failed after")))
        .collect();
    let said = format!(
        "<4>secret-asks: {later} failed after a grant released it: its value wasn't read: its \
         password manager"
    );
    let faults = [
        format!("{said} wasn't running"),
        format!("{said} stopped before it answered"),
    ];
    assert!(
        failed.len() == 1 && faults.iter().any(|fault| fault == failed[0]),
        "the journal's line for a grant's release whose manager stopped: {logged}"
    );
}

#[test]
fn nothing_an_asks_file_says_begins_a_line_of_its_own_in_the_journal() {
    // The journal takes each line of the daemon's standard error as a
    // line of the daemon's, at the level its mark says. An ask's file
    // is its asker's to write, and a line break and a mark in its tree
    // began an error of any words there (a council, 2026-12-13).
    let running = Running::releasing("asks-journal-forged", &[LISTED]);
    let forged = "<3>secret-asks: forged";
    let tree = running.folder.join(format!("a tree\n{forged}"));
    let id = "4323456789abcdef0123456789abcdef";
    let argv = saying(&stored_bash());
    let argv: Vec<&str> = argv.iter().map(String::as_str).collect();
    put_up_in(&running, Path::new(&tree), id, LISTED, &argv);
    // The line saying who asked is written as the ask is taken in,
    // before its row is drawn.
    row_of(&mut running.client(), id);
    let logged = running.logged();
    let named: Vec<&str> = logged
        .lines()
        .filter(|line| line.contains(forged))
        .collect();
    let held = running.folder.join("a tree");
    assert_eq!(
        named,
        [format!(
            "<6>secret-asks: {id} asked by TESTER for {LISTED} to run {argv:?} in {} {forged}",
            held.display()
        )],
        "the journal's lines naming a tree with a line break and a mark in it: {logged}"
    );
}
