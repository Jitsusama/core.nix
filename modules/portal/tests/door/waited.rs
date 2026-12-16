//! What a portal that still waits for its cell tells the journal of
//! a show asked of it: no window is there to say it on a line, so
//! the journal is the one place that says a cell was asked for by
//! no key of his, by which process, and what that process heard.

use super::*;

/// The first entry `heard` from here that says `words`.
fn entry_saying(heard: &UnixDatagram, words: &str) -> String {
    let mut entry = vec![0; 64 * 1024];
    let mut others = Vec::new();
    loop {
        let Ok(read) = heard.recv(&mut entry) else {
            panic!("no entry said {words:?}: it journalled {others:?}");
        };
        let said = String::from_utf8_lossy(&entry[..read]).into_owned();
        if said.contains(words) {
            return said;
        }
        others.push(said);
    }
}

// A show answered in the wait left no line anywhere, so a second
// window his Go To opened, or a cell that came up by no key of
// his, could be traced to no process afterwards.
#[test]
fn a_portal_still_waiting_for_its_cell_journals_each_show_it_answers_itself() {
    let (_portal, _node, _home, runtime) = waiting_for_the_gate();
    let heard = UnixDatagram::bind(runtime.join("journal")).expect("a socket to hear on");
    // Only a line that is never said waits this long.
    heard
        .set_read_timeout(Some(PATIENCE))
        .expect("a wait that ends");
    let door = door_of_one_that_waits(&runtime);
    let (caller, code, said) = asks(&runtime, &["--to", &door, "GATE01"], None);
    assert_eq!(code, Some(0), "the cell it waits for: {said}");
    let its_own = "to show GATE01: opening, this ostiole still waits for it to come";
    let entry = entry_saying(&heard, its_own);
    let by = if cfg!(target_os = "linux") {
        format!("\nPORTAL_ASKED_BY={caller}\n")
    } else {
        "\nPORTAL_ASKED_BY=\n".to_owned()
    };
    for field in [
        "\nPORTAL_ASKED=GATE01\n",
        &by,
        "\nPORTAL_ASKED_CAME=opening\n",
    ] {
        assert!(entry.contains(field), "{field:?} unsaid: {entry}");
    }
    let (_, code, said) = asks(&runtime, &["--to", &door, "MIRROR"], None);
    assert_eq!(code, Some(69), "a cell it doesn't wait for: {said}");
    let another = "to show MIRROR: unanswered, this ostiole still waits for GATE01 and let \
        the ask go";
    let entry = entry_saying(&heard, another);
    for field in [
        "\nPORTAL_ASKED=MIRROR\n",
        "\nPORTAL_ASKED_CAME=unanswered\n",
    ] {
        assert!(entry.contains(field), "{field:?} unsaid: {entry}");
    }
}
