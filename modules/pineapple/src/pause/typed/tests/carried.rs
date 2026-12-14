//! What a typed resume says of the machines still owed the resume
//! of a stop resumed here, which only the daemon gives.

use super::super::{Beside, Typed, line};
use super::typed;
use crate::pause::{Reached, SAID_MOST};

/// The machine `name` as noted in `realm`, or in none.
fn noted(name: &str, realm: Option<&str>) -> Reached {
    Reached {
        machine: name.to_owned(),
        realm: realm.map(str::to_owned),
        asked: false,
    }
}

/// What stands beside a resume that `machines` are still to be given.
fn holding(machines: &[&str]) -> Beside {
    Beside {
        carried: machines.iter().map(|&one| noted(one, None)).collect(),
        ..Beside::default()
    }
}

#[test]
fn a_resume_names_a_machine_still_owed_with_the_realm_it_is_noted_in() {
    let ids = ["stop-all-1".to_owned()];
    let carried = vec![
        noted("room", None),
        noted("room", Some("work")),
        noted("room", Some("work")),
        noted("far off", Some("wo\nrk")),
    ];
    let said = line(&Typed {
        beside: &Beside {
            carried,
            ..Beside::default()
        },
        ..typed(&ids, &[], &[])
    });
    assert_eq!(
        said,
        "resumed stop-all-1; room, room (in work) and 'far off' (in (not to the letter) \
         'wo rk') are still owed \
         the resume of a stop resumed here, which the daemon gives, trying until each takes \
         it; other agents carry on within a minute\n",
        "a machine noted in a realm is said with it, on one line, so one name noted in \
         two realms is said as two, which it may be, and one noted twice in a realm once"
    );
}

#[test]
fn a_realm_a_note_names_is_said_closed_and_in_quotes_as_a_machines_name_is() {
    let ids = ["stop-all-1".to_owned()];
    let padded = format!("wo{}rk", " ".repeat(SAID_MOST));
    let wide = " ".repeat(SAID_MOST + 1);
    let carried = vec![
        noted("room", Some("home) and far (in work")),
        noted("room", Some(&padded)),
        noted("room", Some("wo\u{ad}rk")),
        noted("room", Some(" \u{200b}")),
        noted("room", Some(&wide)),
        noted("room", Some("")),
    ];
    let said = line(&Typed {
        beside: &Beside {
            carried,
            ..Beside::default()
        },
        ..typed(&ids, &[], &[])
    });
    assert_eq!(
        said,
        "resumed stop-all-1; room (in 'home) and far (in work'), room (in (not to the \
         letter) 'wo rk') (2 named so), room (in (not to the letter) '') (2 named so) \
         and room (in (perhaps not to the letter) '') are still owed the resume of a \
         stop resumed here, which the daemon gives, trying until each takes it; other \
         agents carry on within a minute\n",
        "a realm of more than a word stands in quotes, so it reads as no second \
         machine; a run of blanks in one, or a character never drawn, is closed \
         before the realm is kept short, so one padded past what is kept pads no \
         line and is said by its words, never as the mark of a cut, each marked as \
         shown other than it is, and two that close alike are said once with how \
         many are named so, since each is owed its own; and one nothing of which \
         is drawn, however long, is said as empty quotes, marked apart from one \
         that is of nothing"
    );
    let long = noted("room", Some(&"r".repeat(SAID_MOST + 100))).said();
    assert_eq!(
        long,
        format!(
            "room (in (not to the letter) '{} ... {}')",
            "r".repeat(SAID_MOST - 100),
            "r".repeat(100)
        ),
        "and a long one is kept short, its cut in quotes and marked, as a long \
         name is"
    );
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
    let many: Vec<String> = (0..10).map(|n| format!("m{n}")).collect();
    let many: Vec<&str> = many.iter().map(String::as_str).collect();
    assert_eq!(
        said(&many),
        "resumed stop-all-1; m0, m1, m2, m3, m4, m5, m6, m7, m8 and m9 are still owed the \
         resume of a stop resumed here, which the daemon gives, trying until each takes \
         it; other agents carry on within a minute\n",
        "a resume's line names each machine however many, and counts none: it says \
         no place to find one it didn't name, as the list of stops does"
    );
    assert_eq!(
        (said(&["room\n1"]), said(&["room-1", "room\n2"]), said(&[])),
        (
            "resumed stop-all-1; (not to the letter) 'room 1' is still owed the resume of \
             a stop resumed here, which the daemon gives, trying until it takes it; \
             other agents carry on within a minute\n"
                .to_owned(),
            "resumed stop-all-1; room-1 and (not to the letter) 'room 2' are still owed \
             the resume of a stop resumed here, which the daemon gives, trying until \
             each takes it; other agents carry on within a minute\n"
                .to_owned(),
            "resumed stop-all-1; agents carry on within a minute\n".to_owned(),
        ),
        "a machine given the stop by the carrier is resumed by no step taken here, so \
         it is named, each name on one line, in quotes and marked where a line \
         break stood in it, whether one is named or more, with no \
         word of when, since a machine that waits isn't tried at the next look, and \
         its agents aren't said to carry on"
    );
    assert_eq!(
        said(&["room", "room"]),
        "resumed stop-all-1; room is still owed the resume of a stop resumed here, \
         which the daemon gives, trying until it takes it; other agents carry on \
         within a minute\n",
        "and a machine two stops' notes name is the one machine it is, named once \
         and told as one"
    );
}

#[test]
fn a_resume_names_what_went_unread_of_the_stops_other_machines_were_given() {
    let ids = ["stop-all-1".to_owned()];
    let said = |machines: &[&str]| {
        line(&Typed {
            beside: &Beside {
                carried_unread: Some("/state/carried/a\nb.json".to_owned()),
                ..holding(machines)
            },
            ..typed(&ids, &[], &[])
        })
    };
    let unread = "a stop given to other machines, or what is noted of one, couldn't be read \
                  here (/state/carried/a b.json), so agents on one may stay stopped; other \
                  agents carry on within a minute\n";
    assert_eq!(
        (said(&[]), said(&["room-1"])),
        (
            format!("resumed stop-all-1; {unread}"),
            format!(
                "resumed stop-all-1; room-1 is still owed the resume of a stop resumed \
                 here, which the daemon gives, trying until it takes it; {unread}"
            ),
        ),
        "what went unread names no machine, and the daemon gives none the resume \
         while it reads so, so the line names it by its path on one line, says \
         agents on one may stay stopped, whether or not a note names a machine, \
         and doesn't say all agents carry on"
    );
}

#[test]
fn a_resume_marks_a_machine_still_owed_whose_name_an_eye_may_misread() {
    let ids = ["stop-all-1".to_owned()];
    let carried = vec![
        noted("room' and far (in work) 'x", Some("personal")),
        noted("room", Some("it's")),
    ];
    let said = line(&Typed {
        beside: &Beside {
            carried,
            ..Beside::default()
        },
        ..typed(&ids, &[], &[])
    });
    assert_eq!(
        said,
        "resumed stop-all-1; (perhaps not to the letter) 'room'\\'' and far (in work) \
         '\\''x' (in personal) and room (in (perhaps not to the letter) 'it'\\''s') are \
         still owed the resume of a stop resumed here, which the daemon gives, trying \
         until each takes it; other agents carry on within a minute\n",
        "a machine or a realm whose name holds a quote of its own is marked ahead of \
         its quotes, so what follows the quote isn't read as a second machine owed"
    );
}
