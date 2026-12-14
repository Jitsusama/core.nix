//! The tests of which box the switch's reader trusts: the password sent
//! only to the box whose hardware address it kept, a status read only
//! from it, and what it keeps and how, against the stand-in switch with
//! a neighbour table that says what a test needs it to.

use super::tests::{
    ANOTHER, Behaves, MAC, PASSWORD, QUICK, round, signed_in, signed_in_by_now, stand_in,
    switch_on_loopback,
};
use super::*;

use std::sync::atomic::{AtomicUsize, Ordering};

/// What every way out of removing the kept file says first, before the
/// way out: what removing it does away from home.
const AWAY: &str = "; removing the file that keeps its hardware address anywhere but at home \
                    sends its password to whatever answers there, so ";

#[test]
fn a_box_at_the_address_that_isnt_the_switch_is_never_sent_the_password() {
    let unlisted = "no hardware address is listed for its address, so its password wasn't sent";
    let another = format!(
        "its address answers from 02:00:00:00:00:99, not the switch's 02:00:00:00:00:3a, so \
         its password wasn't sent{AWAY}a switch replaced at home is learned anew by removing \
         it there"
    );
    let lost = format!(
        "the hardware address kept for it is empty, so its password wasn't sent{AWAY}remove it \
         only at home, which learns the switch anew"
    );
    for (known, there, why) in [
        (
            Kept::Is(MAC),
            (|_: &str| Some(ANOTHER.to_owned())) as fn(&str) -> Option<String>,
            another.as_str(),
        ),
        (Kept::Is(MAC), |_| None, unlisted),
        (Kept::Unlearned, |_| None, unlisted),
        (
            Kept::Lost("is empty"),
            |_| Some(MAC.to_owned()),
            lost.as_str(),
        ),
    ] {
        let (address, heard) = switch_on_loopback(false);
        let elsewhere = Here { known, there };
        let report = super::round(
            &agent(),
            &address,
            Some(PASSWORD),
            10,
            &PATIENCE,
            &elsewhere,
        );
        assert_eq!(
            report.state,
            SourceState::Unreachable,
            "{:?}",
            report.reason
        );
        assert_eq!(
            report.reason.as_deref(),
            Some(why),
            "it says otherwise why, with {known:?} kept"
        );
        assert_eq!(
            signed_in_by_now(&address, &heard),
            0,
            "the password went to another box, with {known:?} kept"
        );
    }
}

#[test]
fn a_box_elsewhere_serving_a_status_then_its_form_is_never_sent_the_password() {
    let known = Kept::Is(MAC);
    let elsewhere = Here {
        known,
        there: |_| Some(ANOTHER.to_owned()),
    };
    let (serving, _) = switch_on_loopback(true);
    let status = super::round(
        &agent(),
        &serving,
        Some(PASSWORD),
        10,
        &PATIENCE,
        &elsewhere,
    );
    assert_eq!(
        (status.state, status.status.is_some()),
        (SourceState::Unreachable, false),
        "another box's status was read as the switch's: {:?}",
        status.reason
    );
    let kept = learned(&status, known, Some(ANOTHER.to_owned()));
    assert_eq!(
        kept, None,
        "a status from another box replaced the switch's address"
    );
    let (form, heard) = switch_on_loopback(false);
    let report = super::round(&agent(), &form, Some(PASSWORD), 70, &PATIENCE, &elsewhere);
    assert_eq!(
        signed_in_by_now(&form, &heard),
        0,
        "the box elsewhere was sent the password: {:?}",
        report.reason
    );
}

#[test]
fn the_table_is_asked_again_at_each_sign_in() {
    let (address, heard) = stand_in(false, Behaves::IgnoresTheSignIn);
    // The table lists the switch's own hardware address the first time it's
    // asked, and another box's after, as it would once a lid opened on
    // another network partway through a round.
    let moving = Here {
        known: Kept::Is(MAC),
        there: |_| {
            static ASKED: AtomicUsize = AtomicUsize::new(0);
            let first = ASKED.fetch_add(1, Ordering::Relaxed) == 0;
            Some(if first { MAC } else { ANOTHER }.to_owned())
        },
    };
    let report = super::round(&agent(), &address, Some(PASSWORD), 10, &QUICK, &moving);
    assert_eq!(
        signed_in_by_now(&address, &heard),
        1,
        "a sign-in went out once the box at the address had changed"
    );
    assert_eq!(
        report.state,
        SourceState::Unreachable,
        "{:?}",
        report.reason
    );
}

#[test]
fn a_status_read_after_a_sign_in_from_a_box_now_another_isnt_the_switchs() {
    let (address, heard) = stand_in(false, Behaves::SilentlyOverTheSignIn);
    // The switch's own at the sign-in, and another box's once its pages
    // are read, as when a lid opens on another network between the two.
    let moving = Here {
        known: Kept::Is(MAC),
        there: |_| {
            static ASKED: AtomicUsize = AtomicUsize::new(0);
            let first = ASKED.fetch_add(1, Ordering::Relaxed) == 0;
            Some(if first { MAC } else { ANOTHER }.to_owned())
        },
    };
    let report = super::round(&agent(), &address, Some(PASSWORD), 10, &QUICK, &moving);
    let refused = format!(
        "its address answers from 02:00:00:00:00:99, not the switch's 02:00:00:00:00:3a, so \
         what it serves isn't read as the switch's{AWAY}a switch replaced at home is learned \
         anew by removing it there"
    );
    assert_eq!(
        (report.state, report.status.is_some(), report.reason),
        (SourceState::Unreachable, false, Some(refused)),
        "another box's status was read as the switch's, or the sign-in was withheld"
    );
    assert_eq!(
        signed_in_by_now(&address, &heard),
        1,
        "the password didn't go before the status that followed was refused"
    );
}

#[test]
fn a_kept_file_is_unlearned_only_where_it_isnt_there() {
    let missing = io::Error::from(io::ErrorKind::NotFound);
    let denied = io::Error::from(io::ErrorKind::PermissionDenied);
    let denied_why = format!("can't be read: {denied}");
    for (read, kept) in [
        (Err(missing), Kept::Unlearned),
        (Ok("02:00:00:00:00:3A\n".to_owned()), Kept::Is(MAC)),
        (Ok(String::new()), Kept::Lost("is empty")),
        (Ok(" \n".to_owned()), Kept::Lost("is empty")),
        (Err(denied), Kept::Lost(denied_why.as_str())),
    ] {
        let said = format!("{read:?}");
        assert_eq!(kept_as(read).as_deref(), kept, "{said} was read otherwise");
    }
}

#[test]
fn a_switch_never_read_before_is_trusted_and_its_address_in_any_case_is_it() {
    let upper = MAC.to_uppercase();
    for known in [Kept::Unlearned, Kept::Is(upper.as_str())] {
        let (address, heard) = switch_on_loopback(false);
        let here = Here {
            known,
            there: |_| Some(MAC.to_owned()),
        };
        let report = super::round(&agent(), &address, Some(PASSWORD), 10, &PATIENCE, &here);
        assert_eq!(report.state, SourceState::Answering, "{:?}", report.reason);
        assert_eq!(signed_in(&heard), 1, "it didn't sign in as {known:?}");
    }
}

#[test]
fn a_status_is_read_only_from_the_box_kept_or_any_listed_before_one_is() {
    let another = format!(
        "its address answers from 02:00:00:00:00:99, not the switch's 02:00:00:00:00:3a, so \
         what it serves isn't read as the switch's{AWAY}a switch replaced at home is learned \
         anew by removing it there"
    );
    // A box off this network, answered for by a gateway, is never listed.
    let unlisted = "no hardware address is listed for its address, so what it serves isn't \
                    read as the switch's";
    let lost = format!(
        "the hardware address kept for it is empty, so what it serves isn't read as the \
         switch's{AWAY}remove it only at home, which learns the switch anew"
    );
    for (known, there, state, why) in [
        (
            Kept::Is(MAC),
            (|_: &str| Some(ANOTHER.to_owned())) as fn(&str) -> Option<String>,
            SourceState::Unreachable,
            Some(another.as_str()),
        ),
        (
            Kept::Unlearned,
            |_| Some(ANOTHER.to_owned()),
            SourceState::Answering,
            None,
        ),
        (
            Kept::Unlearned,
            |_| None,
            SourceState::Unreachable,
            Some(unlisted),
        ),
        (
            Kept::Is(MAC),
            |_| None,
            SourceState::Unreachable,
            Some(unlisted),
        ),
        (
            Kept::Lost("is empty"),
            |_| Some(MAC.to_owned()),
            SourceState::Unreachable,
            Some(lost.as_str()),
        ),
        (
            Kept::Is(MAC),
            |_| Some(MAC.to_owned()),
            SourceState::Answering,
            None,
        ),
    ] {
        let (address, heard) = switch_on_loopback(true);
        let here = Here { known, there };
        let report = super::round(&agent(), &address, Some(PASSWORD), 10, &PATIENCE, &here);
        assert_eq!(
            (report.state, report.reason.as_deref()),
            (state, why),
            "a live session's status was read otherwise, with {known:?} kept"
        );
        assert_eq!(
            signed_in_by_now(&address, &heard),
            0,
            "it signed in over a live session"
        );
    }
}

#[test]
fn the_neighbour_table_lists_an_address_only_once_heard() {
    // As the kernel writes it, its columns spaced more narrowly.
    let table = "IP address  HW type  Flags  HW address         Mask  Device\n\
                 10.0.0.30   0x1      0x2    02:00:00:00:00:AB  *     wlan0\n\
                 10.0.0.31   0x1      0x0    00:00:00:00:00:00  *     wlan0\n\
                 10.0.0.32   0x1      0x6    02:00:00:00:00:cd  *     wlan0\n";
    for (address, listed) in [
        ("10.0.0.30", Some("02:00:00:00:00:ab")),
        ("10.0.0.30:80", Some("02:00:00:00:00:ab")),
        ("10.0.0.31", None),
        ("10.0.0.32", Some("02:00:00:00:00:cd")),
        ("10.0.0.3", None),
    ] {
        assert_eq!(
            neighbour(table, address).as_deref(),
            listed,
            "{address} is listed otherwise"
        );
    }
    assert_eq!(
        neighbour("", "10.0.0.30"),
        None,
        "an empty table lists something"
    );
}

#[test]
fn the_hardware_address_kept_is_the_first_a_status_was_read_from_and_never_replaced() {
    let read = |status: bool| {
        let (address, _) = switch_on_loopback(status);
        let password = status.then_some(PASSWORD);
        round(&agent(), &address, password, 10)
    };
    let answering = read(true);
    let signed_out = read(false);
    let seen = || Some("02:00:00:00:00:ab".to_owned());
    for (said, known, kept) in [
        (&answering, Kept::Unlearned, Some("02:00:00:00:00:ab")),
        (&answering, Kept::Is(MAC), None),
        (&answering, Kept::Is("02:00:00:00:00:ab"), None),
        (&answering, Kept::Lost("is empty"), None),
        (&signed_out, Kept::Unlearned, None),
    ] {
        assert_eq!(
            learned(said, known, seen()).as_deref(),
            kept,
            "after a round reading {:?} with {known:?} kept",
            said.state
        );
    }
    assert_eq!(
        learned(&answering, Kept::Unlearned, None),
        None,
        "nothing listed was kept"
    );
}
