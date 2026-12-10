//! When each run a stop or its resume asks of another machine is
//! stamped as sent, which its turn there is counted from, and when a
//! resume that failed is sent again.

use std::fs;

use pineapple::pause::{self, Plan};
use serde_json::Value;

use super::super::{Machine, asked_with, machine, plan, resumed, scratch};

#[test]
fn with_no_clock_a_machine_is_stamped_with_the_moment_its_caller_gave() {
    let state = scratch("turns-sent");
    let mut here = machine();
    pause::stop(&plan(), &state, "stop-all-1", "here", 65_000, &mut here).expect("stops");
    resumed(&state, 70_999);
    // The Mac's resume fails, so it is sent again a minute on.
    here.refusing = Some("mycelium run --need machine=mac");
    pause::settle(&plan(), &state, "here", 71_999, &mut here).expect("settles");
    here.refusing = None;
    let mut mac = asked_with(&here, "mycelium run --need machine=mac");
    super::super::standing::tended(&plan(), &state, 131_999, &mut here);
    mac.extend(asked_with(&here, "mycelium run --need machine=mac"));
    let sent: Vec<bool> = [("stop", 65), ("resume", 71), ("resume", 131)]
        .iter()
        .zip(&mac)
        .map(|((act, at), script)| {
            [
                format!("act='{act}'\n"),
                format!("sent='{at}'\n"),
                format!("within='{}'\n", pause::TURN),
            ]
            .iter()
            .all(|given| script.contains(given.as_str()))
        })
        .collect();
    assert_eq!(
        (mac.len(), sent, pause::TURN),
        (3, vec![true, true, true], 60),
        "where the runner reads no clock, a stop's script is given the second the stop \
         was said, and its resume's the second it was typed or its look began, a resume \
         sent again its own later one, with how near the two are for the resume to \
         wait: as long as a resume that failed waits to be sent again: {mac:?}"
    );
    let _ = fs::remove_dir_all(&state);
}

/// The second each run asked of the machine `name` was stamped as
/// sent, in the order they were asked.
fn stamps(machine: &Machine, name: &str) -> Vec<u64> {
    asked_with(machine, &format!("mycelium run --need machine={name} "))
        .iter()
        .flat_map(|script| script.lines())
        .filter_map(|line| {
            line.strip_prefix("sent='")?
                .strip_suffix('\'')?
                .parse()
                .ok()
        })
        .collect()
}

#[test]
fn a_machines_run_is_stamped_as_it_is_sent_and_no_sooner_than_it_was_said() {
    let state = scratch("turns-sent-late");
    // The clock reads most of a minute past the stop as the Mac is
    // asked, as where what was asked before it took that long.
    let mut here = Machine {
        clock: Some(119_500),
        ..machine()
    };
    pause::stop(&plan(), &state, "stop-all-1", "here", 65_000, &mut here).expect("stops");
    resumed(&state, 130_000);
    here.clock = Some(140_200);
    pause::settle(&plan(), &state, "here", 131_000, &mut here).expect("settles");
    // A clock stepped back to before the stop was said.
    let back = scratch("turns-sent-back");
    let mut behind = Machine {
        clock: Some(1_000),
        ..machine()
    };
    pause::stop(&plan(), &back, "stop-all-1", "here", 65_000, &mut behind).expect("stops");
    assert_eq!(
        (stamps(&here, "mac"), stamps(&behind, "mac")),
        (vec![119, 140], vec![65]),
        "a stop's script and its resume's are each given the second they are sent, \
         which is when a run there may begin, so a stop asked of a machine late \
         in its minute holds its turn there from then; and never one sooner than \
         the stop was said, whatever the clock reads"
    );
    for folder in [state, back] {
        let _ = fs::remove_dir_all(&folder);
    }
}

#[test]
fn machines_asked_one_after_another_are_each_stamped_as_they_are_asked() {
    let state = scratch("turns-sent-each");
    let two = Plan {
        machines: vec!["mac".to_owned(), "mini".to_owned()],
        ..plan()
    };
    // Each run takes two seconds of the clock, as each ask may.
    let mut here = Machine {
        clock: Some(100_000),
        tick: 2_000,
        ..machine()
    };
    pause::stop(&two, &state, "stop-all-1", "here", 65_000, &mut here).expect("stops");
    let (mac, mini) = (stamps(&here, "mac"), stamps(&here, "mini"));
    let copy = asked_with(&here, "mycelium stops keep -- mac ")
        .first()
        .and_then(|asked| asked.split_once(" mac "))
        .and_then(|(_, copy)| serde_json::from_str::<Value>(copy).ok())
        .and_then(|copy| copy["sent"].as_u64())
        .expect("the Mac's node was asked to keep a copy that says when it was sent");
    assert!(
        mac[0] * 1000 >= copy + 2_000,
        "the run is stamped as the clock reads once the Mac's node has answered, not \
         as it read when the node was asked: the copy {copy}, the run {mac:?}"
    );
    assert!(
        mac.len() == 1 && mini.len() == 1 && mac[0] > 65 && mini[0] >= mac[0] + 2,
        "the clock is read as each machine is asked, so one asked after another is \
         stamped as much later as the ask before it took, and neither with a moment \
         read once before them all: mac {mac:?}, mini {mini:?}"
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn a_resume_typed_before_its_stop_was_sent_is_sent_again_a_turn_past_that_sending() {
    let state = scratch("turns-sent-again");
    // The stop is said at 65 s and reaches the Mac at 119 s. Its resume
    // is typed at 70 s, waits for the stop's asks to end, and is sent
    // from 121 s, each run taking a second, where it fails as one that
    // waits its turn does.
    let mut here = Machine {
        clock: Some(119_500),
        ..machine()
    };
    pause::stop(&plan(), &state, "stop-all-1", "here", 65_000, &mut here).expect("stops");
    resumed(&state, 70_000);
    (here.clock, here.tick) = (Some(121_000), 1_000);
    here.refusing = Some("mycelium run --need machine=mac");
    pause::settle(&plan(), &state, "here", 70_000, &mut here).expect("settles");
    let mut sent = stamps(&here, "mac");
    let done = here.clock.expect("the clock the case set");
    here.refusing = None;
    here.clock = None;
    // A minute from the resume's own moment is too soon, and so is
    // any moment short of a minute from when its asks were done.
    for look in [130_000, done + 59_999, done + 60_000] {
        super::super::standing::tended(&plan(), &state, look, &mut here);
        sent.extend(stamps(&here, "mac"));
    }
    let again = (done + 60_000) / 1000;
    assert!(
        sent.len() == 3 && sent[0] == 119 && sent[1] >= 121 && sent[2] == again,
        "a resume that failed is sent again a minute from when its asks were done, \
         read after them, and not from when it was typed or a moment sooner: {sent:?}"
    );
    assert!(
        again >= sent[0] + pause::TURN && done > sent[1] * 1000,
        "so it is stamped a turn or more past its stop's sending and goes ahead \
         there: {sent:?}, done at {done}"
    );
    let _ = fs::remove_dir_all(&state);
}
