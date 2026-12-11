//! What a typed resume says of the machines still to be given the
//! resume of a stop resumed here, which only the daemon's next look
//! gives.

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
fn a_resume_names_each_machine_still_to_be_given_it_at_the_daemons_next_look() {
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
            "resumed stop-all-1; room 1 is still to be given the resume, at the daemon's \
             next look; other agents carry on within a minute\n"
                .to_owned(),
            "resumed stop-all-1; room-1 and room 2 are still to be given the resume, at \
             the daemon's next look; other agents carry on within a minute\n"
                .to_owned(),
            "resumed stop-all-1; agents carry on within a minute\n".to_owned(),
        ),
        "a machine given the stop by the carrier is resumed by no step taken here, so \
         it is named, each name on one line whether one is named or more, and its agents \
         aren't said to carry on"
    );
}
