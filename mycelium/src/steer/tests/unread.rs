//! The wake of a park whose presence names a hold in a folder of holds
//! that nothing can be read of.

use std::os::unix::fs::PermissionsExt;

use super::*;

/// The presence of a session parked this boot that names `wake`.
fn parked_naming(wake: &Path) -> Value {
    json!({"state": "parked", "owner": {"bootId": "this-boot"}, "wake": wake})
}

/// What `asked` answers while `folder` has `mode`, the folder its
/// account's own again after; none where this account is uid 0,
/// which no mode stops.
fn while_moded<T>(folder: &Path, mode: u32, asked: impl FnOnce() -> T) -> Option<T> {
    if rustix::process::geteuid().is_root() {
        return None;
    }
    fs::set_permissions(folder, fs::Permissions::from_mode(mode)).expect("moded");
    let answered = asked();
    fs::set_permissions(folder, fs::Permissions::from_mode(0o700)).expect("its own again");
    Some(answered)
}

// A folder of holds refused a listing says nothing of its holders:
// read as none running, a steer would say the park has no holder to
// wake it and a start would open a second program on its session.
// The wake the presence names is taken, and a file written there
// lands, since the folder can still be written in.
#[test]
fn a_park_whose_holds_are_refused_a_listing_is_woken_by_the_file_it_names() {
    let (dir, _answers) = a_live_hold();
    let held = &dir.path().join("personal.held");
    let work = dir.path().join("work.held");
    let named = work.join("5e551011.wake");
    let parked = session("ended", &parked_naming(&named), None);
    let Some((woken, written)) = while_moded(&work, 0o300, || {
        (
            wake_for(&parked, Some("this-boot"), held),
            wake(&named, "NAPS02").map_err(|error| error.to_string()),
        )
    }) else {
        eprintln!(
            "a_park_whose_holds_are_refused_a_listing_is_woken_by_the_file_it_names judged \
             nothing: this account is uid 0, which a folder's mode shuts nothing to"
        );
        return;
    };
    assert_eq!(
        woken.as_deref(),
        Some(named.as_path()),
        "a park whose holds are refused a listing is woken by the file it names"
    );
    assert_eq!(written, Ok(()), "and a wake written there lands");
    assert!(named.is_file(), "where its holder looks for it");
}

// A folder of holds that lists and can't be searched gives its names
// and none of its records, so a look reads no holder there though
// one runs. The wake the presence names is taken whatever the look
// read, and the steer that can't write it says the folder and what
// mends it.
#[test]
fn a_park_whose_holds_cant_be_searched_is_woken_whatever_the_look_read() {
    let (dir, _answers) = a_live_hold();
    let held = &dir.path().join("personal.held");
    let work = dir.path().join("work.held");
    let named = work.join("5e551011.wake");
    let parked = session("ended", &parked_naming(&named), None);
    let Some((woken, written)) = while_moded(&work, 0o400, || {
        (
            wake_among(&parked, Some("this-boot"), held, |_, _| None),
            wake(&named, "NAPS02").map_err(|error| error.to_string()),
        )
    }) else {
        eprintln!(
            "a_park_whose_holds_cant_be_searched_is_woken_whatever_the_look_read judged \
             nothing: this account is uid 0, which a folder's mode shuts nothing to"
        );
        return;
    };
    assert_eq!(
        woken.as_deref(),
        Some(named.as_path()),
        "a park whose holds can't be searched is woken by the file it names"
    );
    assert_eq!(
        written,
        Err(format!(
            "its hold's folder {} can't be read (Permission denied (os error 13)). Steer it \
             again once this node's account can read that folder.",
            work.display()
        )),
        "a wake that can't be written there says the folder and what mends it"
    );
}

// A folder of holds that isn't there holds no holder, so nothing
// wakes a park that names it and a start brings its session back.
#[test]
fn a_park_whose_holds_are_gone_is_woken_by_nothing() {
    let (dir, answers) = a_live_hold();
    let held = &dir.path().join("personal.held");
    let named = dir.path().join("work.held/5e551011.wake");
    let parked = session("ended", &parked_naming(&named), None);
    drop(answers);
    fs::remove_dir_all(dir.path().join("work.held")).expect("gone");
    assert_eq!(
        wake_for(&parked, Some("this-boot"), held),
        None,
        "a folder of holds that isn't there holds no holder to wake the park"
    );
    assert_eq!(
        wake_among(&parked, Some("this-boot"), held, |_, _| None),
        None,
        "nor does a look that read no holder there"
    );
}
