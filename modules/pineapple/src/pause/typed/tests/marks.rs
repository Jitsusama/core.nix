//! What a typed resume reads of the marks a stop's script left in
//! the stops' folder.

use std::fs;

use super::super::refused_here;
use super::state;

#[test]
fn the_starts_a_given_stop_refused_here_are_read_from_its_marks() {
    let state = state("marks");
    let stops = state.join("stops");
    for mark in [
        "stop-all-1.json",
        "stop-all-1.stopped",
        "stop-all-1.stopped-home",
        "stop-all-1.stopped-work",
        "stop-all-1.resumed-work",
        "stop-all-1.starts-kept-lab",
        "stop-all-1.stoppedness",
        // Another stop's record and marks, its id going on from a
        // mark of this one's, and one whose record is being written.
        "stop-all-1.stopped-lab.json",
        "stop-all-1.stopped-lab.realms-noted",
        "stop-all-1.stopped-lab.stopped",
        "stop-all-1.stopped-lab.stopped-work",
        "stop-all-1.stopped-den.new",
        "stop-all-1.stopped-den.realms-noted",
        // Copies of three more being written, in a realm, in none
        // and in a realm named as a copy is, each beside a mark of
        // the stop it is of.
        "stop-all-1.stopped-shed.new.work.4242",
        "stop-all-1.stopped-shed.realms-noted",
        "stop-all-1.stopped-barn.new.4242",
        "stop-all-1.stopped-barn.stopped",
        "stop-all-1.stopped-pen.new.new.4242",
        "stop-all-1.stopped-pen.stopped-work",
        // A realm named as a copy is but for the number at its end.
        "stop-all-1.stopped-a.new.b",
        "stop-all-1.stopped-lab.x",
        // Names no realm is written under.
        "stop-all-1.stopped-home lab",
        "stop-all-1.stopped-home_lab",
        // Realms named near what is left out, and by nothing.
        "stop-all-1.stopped-home.lab",
        "stop-all-1.stopped-lab",
        "stop-all-1.stopped-labs",
        "stop-all-1.stopped-new",
        "stop-all-1.stopped-",
        "stop-all-4.stopped-",
        "stop-all-4.resumed",
        // A bare mark beside the dash's resume, which doesn't let it
        // go, and a dash mark beside its own, which does.
        "stop-all-5.stopped",
        "stop-all-5.resumed-",
        "stop-all-6.stopped-",
        "stop-all-6.resumed-",
        // A stop the resume doesn't name, and one its bare resume
        // let go.
        "stop-all-10.stopped",
        "stop-all-2.stopped",
        "stop-all-2.resumed",
    ] {
        fs::write(stops.join(mark), "").expect("a mark is written");
    }
    let resumed = [1, 2, 3, 4, 5, 6].map(|stop| format!("stop-all-{stop}"));
    assert_eq!(
        refused_here(&stops, &resumed),
        [
            "stop-all-1",
            "stop-all-1 (in a.new.b)",
            "stop-all-1 (in home)",
            "stop-all-1 (in home.lab)",
            "stop-all-1 (in lab)",
            "stop-all-1 (in labs)",
            "stop-all-1 (in new)",
            "stop-all-4",
            "stop-all-5"
        ],
        "a stop is named for each realm its script refused starts in and no resume \
         has let go: not one let go since, one whose starts were refused before it, \
         another stop's, or one with no marks; nor is a name a mark that is another \
         stop's record or goes on from one past a dot, or holds what no realm's name \
         as a file's does, while a realm named near any of those is still read, the \
         one that stop's id is made of too, and a realm named by nothing reads as \
         mycelium's own, said once, which the bare mark's resume doesn't let go, \
         nor its resume the bare mark, and which its own resume does"
    );
    assert_eq!(
        refused_here(&stops, &["stop-all-1.stopped-lab".to_owned()]),
        ["stop-all-1.stopped-lab", "stop-all-1.stopped-lab (in work)"],
        "and the stop whose id goes on from that mark is read by its own"
    );
    assert!(
        refused_here(&stops.join("none"), &resumed).is_empty(),
        "where the stops' folder can't be listed, nothing is said refused"
    );
    let _ = fs::remove_dir_all(&state);
}
