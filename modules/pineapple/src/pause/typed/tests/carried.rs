//! What a typed resume says of the machines still owed the resume
//! of a stop resumed here, which only the daemon gives.

use super::super::{Beside, Typed, line};
use super::typed;

/// What stands beside a resume that `machines` are still to be given.
fn holding(machines: &[&str]) -> Beside {
    Beside {
        carried: machines.iter().map(|&one| one.to_owned()).collect(),
        ..Beside::default()
    }
}

#[test]
fn a_resume_names_each_machine_still_owed_a_resume_only_the_daemon_gives() {
    let ids = ["stop-all-1".to_owned()];
    let said = |machines: &[&str]| {
        line(&Typed {
            beside: &holding(machines),
            ..typed(&ids, &[], &[])
        })
    };
    assert_eq!(
        (said(&["room\n1"]), said(&["room-1", "room\n2"]), said(&[])),
        (
            "resumed stop-all-1; room 1 is still owed the resume of a stop resumed here, \
             which the daemon gives, trying until it takes it; other agents carry on \
             within a minute\n"
                .to_owned(),
            "resumed stop-all-1; room-1 and room 2 are still owed the resume of a stop \
             resumed here, which the daemon gives, trying until each takes it; other \
             agents carry on within a minute\n"
                .to_owned(),
            "resumed stop-all-1; agents carry on within a minute\n".to_owned(),
        ),
        "a machine given the stop by the carrier is resumed by no step taken here, so \
         it is named, each name on one line whether one is named or more, with no \
         word of when, since a machine that waits isn't tried at the next look, and \
         its agents aren't said to carry on"
    );
}

#[test]
fn a_resume_says_so_where_what_other_machines_were_given_couldnt_be_read() {
    let ids = ["stop-all-1".to_owned()];
    let said = |machines: &[&str]| {
        line(&Typed {
            beside: &Beside {
                carried_unread: true,
                ..holding(machines)
            },
            ..typed(&ids, &[], &[])
        })
    };
    let unread = "what other machines were given of a stop resumed here couldn't be read, \
                  so agents on one may stay stopped until it reads again; other agents \
                  carry on within a minute\n";
    assert_eq!(
        (said(&[]), said(&["room-1"])),
        (
            format!("resumed stop-all-1; {unread}"),
            format!(
                "resumed stop-all-1; room-1 is still owed the resume of a stop resumed \
                 here, which the daemon gives, trying until it takes it; {unread}"
            ),
        ),
        "a note that can't be read names no machine, and the daemon gives none it \
         named the resume until it reads, so the line says agents on one may stay \
         stopped, whether or not another note names a machine, and doesn't say all \
         agents carry on"
    );
}
