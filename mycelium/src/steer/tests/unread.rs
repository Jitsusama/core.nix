//! The wake of a park whose presence names a hold in a folder of holds
//! that nothing can be read of.

use super::*;

/// The presence of a session parked this boot that names `wake`.
fn parked_naming(wake: &Path) -> Value {
    json!({"state": "parked", "owner": {"bootId": "this-boot"}, "wake": wake})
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
