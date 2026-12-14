//! What `forget` forgets here, and what it says and offers, by each
//! answer the accessory can give.

use std::io;

use super::super::tests::device;
use super::*;

fn unreached() -> Unverified {
    Unverified::Unreached(Failure::new(
        Exit::Unavailable,
        "living-room can't be reached",
    ))
}

fn broke_off() -> Missed {
    Missed::Unreached(io::Error::from(io::ErrorKind::ConnectionReset))
}

#[test]
fn forget_takes_here_alone_after_it() {
    assert_eq!(here(&[]), Some(false), "plain forget asks the accessory");
    assert_eq!(
        here(&["here"]),
        Some(true),
        "forget here forgets here alone"
    );
    for words in [&["there"][..], &["here", "now"]] {
        assert_eq!(here(words), None, "forget took {words:?}");
    }
}

#[test]
fn forget_forgets_here_only_where_the_accessory_cant_still_hold_the_pairing() {
    let device = device("mac:02:00:00:00:a0:00", "living-room");
    let forgets = |asked, here| forgetting(&device, asked, here);
    assert_eq!(
        forgets(Ok(()), false).expect("it forgets"),
        Forgot::Both,
        "an accessory that forgot this machine isn't said to have kept it"
    );
    assert_eq!(
        forgets(Err(Unverified::Missed(Missed::Forgotten)), false).expect("it forgets here"),
        Forgot::Before,
        "one that proved itself and refused this machine holds nothing net can use"
    );
    for (unasked, what) in [
        (unreached(), "one that can't be reached"),
        (Unverified::Missed(broke_off()), "one that broke off"),
        (
            Unverified::Missed(Missed::Forged),
            "an impostor signing as another",
        ),
        (
            Unverified::Missed(Missed::Said(Missed::AUTHENTICATION)),
            "an impostor refusing before it proves itself",
        ),
        (
            Unverified::Removing(Missed::Said(Missed::AUTHENTICATION)),
            "one that proved itself and refused to forget",
        ),
        (
            Unverified::Removing(broke_off()),
            "one whose answer to forgetting was lost",
        ),
    ] {
        let kept = forgets(Err(unasked), false);
        assert!(kept.is_err(), "{what} made net forget: {kept:?}");
    }
    let here = forgets(Err(unreached()), true).expect("told to forget here");
    assert!(
        matches!(&here, Forgot::Here(why) if why.contains("can't be reached")),
        "forget here says why the accessory didn't forget: {here:?}"
    );
}

#[test]
fn a_kept_pairing_says_by_its_exit_and_its_offer_what_kept_it() {
    let device = device("mac:02:00:00:00:a0:00", "living-room");
    let here = Some("net devices mac:02:00:00:00:a0:00 forget here");
    let again = Some("net devices mac:02:00:00:00:a0:00 forget");
    let verifying = Unverified::Missed;
    let removing = Unverified::Removing;
    for (unasked, exit, offered, what) in [
        (unreached(), Exit::Unavailable, here, "unreached"),
        (verifying(broke_off()), Exit::TryAgain, here, "broke off"),
        (
            verifying(Missed::Unkept),
            Exit::Failed,
            here,
            "a key unkept",
        ),
        // Reset on its own screen, it signs with a new key.
        (verifying(Missed::Forged), Exit::Refused, here, "forged"),
        (
            verifying(Missed::Said(Missed::AUTHENTICATION)),
            Exit::Refused,
            here,
            "refused before proving itself",
        ),
        (
            verifying(Missed::Said(Missed::UNAVAILABLE)),
            Exit::Refused,
            here,
            "in another home",
        ),
        (
            verifying(Missed::Answered(500)),
            Exit::Refused,
            here,
            "verify refused over HTTP",
        ),
        (
            verifying(Missed::Unlike("its answer isn't TLV8")),
            Exit::Refused,
            None,
            "unlike HAP",
        ),
        (
            verifying(Missed::Said(Missed::BUSY)),
            Exit::TryAgain,
            again,
            "busy",
        ),
        (
            verifying(Missed::Said(Missed::BACKOFF)),
            Exit::TryAgain,
            again,
            "backing off",
        ),
        (
            verifying(Missed::Unrandom),
            Exit::Failed,
            None,
            "no randomness",
        ),
        (removing(broke_off()), Exit::TryAgain, again, "answer lost"),
        (
            removing(Missed::Said(Missed::AUTHENTICATION)),
            Exit::Refused,
            here,
            "refused to forget",
        ),
        (
            removing(Missed::Answered(470)),
            Exit::Refused,
            here,
            "refused to forget over HTTP",
        ),
    ] {
        let kept = kept_because(&device, unasked);
        assert_eq!(
            (kept.exit, kept.then.as_deref()),
            (exit, offered),
            "{what} exits or offers otherwise: {kept}"
        );
        assert!(
            kept.to_string().contains("so its pairing is kept"),
            "{what} doesn't say the pairing is kept: {kept}"
        );
    }
}

#[test]
fn forget_says_what_each_side_forgot() {
    // A name from outside is said on one line, its blanks closed.
    let line = |forgot| forgot_line("living\n  room", &forgot);
    assert_eq!(
        line(Forgot::Both),
        "Forgot living room, and it forgot this machine.\n"
    );
    assert_eq!(
        line(Forgot::Before),
        "Forgot living room here; it had already forgotten this machine.\n"
    );
    assert_eq!(
        line(Forgot::Here("living room can't\nbe reached".to_owned())),
        "Forgot living room here, but it didn't say it forgot this machine: \
         living room can't be reached.\n  \
         Disconnect it from HomeKit on its own screen before pairing again.\n"
    );
}
