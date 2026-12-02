//! A machine gone down is told as its link down, with the sessions it
//! held when last read ready.

use super::super::telling::gone_notice;
use super::*;

#[test]
fn a_link_down_is_told_as_the_link_with_what_the_machine_held_when_last_ready() {
    let mut told = Told::default();
    let held = Held {
        sessions: 3,
        busy: 2,
    };
    let ready = Seen {
        held: Some(held),
        ..one("yonder", Reading::Ready, true)
    };
    // A tick whose node didn't say the sessions keeps what was said.
    let unsaid = Seen {
        working: None,
        held: None,
        ..one("yonder", Reading::Ready, false)
    };
    let down = [one("yonder", Reading::Down, false)];
    due(&[ready], &work(), &work(), &mut told, NOW);
    due(&[unsaid], &work(), &work(), &mut told, NOW + 5 * 60);
    due(&down, &work(), &work(), &mut told, NOW + 10 * 60);
    let tells = due(&down, &work(), &work(), &mut told, NOW + 20 * 60);
    assert_eq!(
        tells,
        [Tell::Down {
            machine: "yonder".into(),
            realm: "work".into(),
            minutes: 10,
            held: Some(held),
        }],
        "the machine wasn't told with the sessions it held when last ready"
    );
    assert_eq!(
        tells[0].notice(),
        "The link from here to it has been down for 10 min, and whether it still runs isn't \
         known. When last read ready it held 3 sessions, 2 busy. Its work waits until the \
         link is back.",
        "Joel's notice didn't say the link and what the machine held"
    );
    assert!(
        tells[0].finding(true).contains(
            "Whether yonder itself runs isn't known, as its node reads a machine stopped, lost \
             or cut off alike. When last read ready it held 3 sessions, 2 busy."
        ),
        "the finding didn't say what isn't known and what it held: {}",
        tells[0].finding(true)
    );
    let far = Tell::Down {
        machine: "far".into(),
        realm: "work".into(),
        minutes: 12,
        held: Some(Held {
            sessions: 1,
            busy: 1,
        }),
    };
    assert_eq!(
        gone_notice(&[&tells[0], &far]).body,
        "Links from here are down to yonder for 10 min (3 sessions, 2 busy), far for 12 min \
         (1 session, 1 busy). Whether each still runs isn't known, and their work waits until \
         each link is back.",
        "a notice of several didn't say each one's link and sessions"
    );
}

#[test]
fn a_realm_not_saying_its_sessions_never_leaves_a_busy_machine_told_as_holding_none() {
    let mut told = Told::default();
    let held = Held {
        sessions: 2,
        busy: 1,
    };
    let ready = Seen {
        held: Some(held),
        ..one("yonder", Reading::Ready, true)
    };
    // One realm lists no session on it, and the other doesn't say.
    let none = Seen {
        held: Some(Held::default()),
        ..one("yonder", Reading::Ready, false)
    };
    let unsaid = Seen {
        realm: "personal".into(),
        working: None,
        held: None,
        ..one("yonder", Reading::Ready, false)
    };
    let both = ["work".to_owned(), "personal".to_owned()];
    let down = [one("yonder", Reading::Down, false)];
    due(&[ready], &work(), &work(), &mut told, NOW);
    due(&[none, unsaid], &both, &both, &mut told, NOW + 5 * 60);
    due(&down, &work(), &work(), &mut told, NOW + 10 * 60);
    let tells = due(&down, &work(), &work(), &mut told, NOW + 20 * 60);
    assert_eq!(
        tells,
        [Tell::Down {
            machine: "yonder".into(),
            realm: "work".into(),
            minutes: 10,
            held: Some(held),
        }],
        "a machine kept busy was told with what a realm unsure of its sessions listed"
    );
}
