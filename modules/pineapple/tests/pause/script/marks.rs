//! The marks the script leaves for a realm named by nothing, which a
//! typed resume reads as mycelium's own starts (src/pause/typed.rs).

use std::fs;

use pineapple::pause;

use super::super::scratch;
use super::super::shell::script_in;

#[test]
fn a_realm_named_by_nothing_is_marked_by_a_dash_alone_and_let_go_by_its_own_resume() {
    let home = scratch("script-marks-nameless");
    let said = pause::record("stop-all-1", "here", 1);
    let stops = home.join(".local/state/pineapple/stops");
    let refused = || pause::typed::refused_here(&stops, &["stop-all-1".to_owned()]);
    let stop = script_in(&home, &said, "stop", Some(""), false, 0);
    let marked = stops.join("stop-all-1.stopped-").exists();
    let stopped = refused();
    // A resume with no realm given: the stop refused nothing under
    // the bare mark, so it asks nothing and leaves that mark's resume.
    let bare = script_in(&home, &said, "resume", None, false, 0);
    let resumed = stops.join("stop-all-1.resumed").exists();
    let still = refused();
    let resume = script_in(&home, &said, "resume", Some(""), false, 0);
    assert!(
        stop.asked == "starts list\nstarts stop\n"
            && marked
            && stopped == ["stop-all-1"]
            && bare.asked.is_empty()
            && resumed
            && still == ["stop-all-1"]
            && resume.asked == "starts resume\n"
            && [stop.ended, bare.ended, resume.ended] == [Some(0); 3]
            && refused().is_empty(),
        "a stop for a realm named by nothing asks mycelium's own starts and marks \
         them under a dash alone, which a typed resume reads as the stop's own; \
         the bare mark's resume, its mark left, doesn't let it go, and its own \
         does, each run ending well: {:?} {marked} {stopped:?} {:?} {resumed} \
         {still:?} {:?} {:?} {:?} {:?} {:?}",
        stop.asked,
        bare.asked,
        resume.asked,
        refused(),
        (stop.ended, stop.told()),
        (bare.ended, bare.told()),
        (resume.ended, resume.told())
    );
    let _ = fs::remove_dir_all(&home);
}
