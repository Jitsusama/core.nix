//! The waits of the carrier's own gives where a machine is asked in a
//! realm: a heard stop, its resume and its end that fail there wait
//! under the machine's name in that realm, as the press's road's do,
//! a machine left out there at a stop's end waits on nothing, and the
//! file that keeps the waits through a restart holds those of no realm
//! beside each realm's, read past whatever part of it can't be.

use std::fs;
use std::path::Path;

use pineapple::pause::Plan;
use pineapple::pause::carry::{AGAIN_MS, Carrier, Gift, WAITS, unreached};
use serde_json::json;

use super::super::carry::{gave_in, heard, keep};
use super::super::realms::NO_LINKS;
use super::super::{Machine, asked_with, json as read, machine, scratch};
use super::every::ALL;
use super::later::pressed_alone;
use super::refused::resumed;
use super::{LATER, NAME, look, naming};

/// The run asked of the builder in the realm `personal`.
const RUN: &str = "run --realm personal --need machine=builder";

/// A plan that joins `personal` alone and names no machine, so the
/// builder is found there by its session.
fn joined() -> Plan {
    Plan {
        realms: vec!["personal".to_owned()],
        ..naming(&[])
    }
}

/// How long the builder waits for `gift` of the stop kept under
/// `name`, in `personal`, in `work` and in no realm.
fn waits(carrier: &Carrier, gift: Gift, name: &str) -> [Option<u64>; 3] {
    [Some("personal"), Some("work"), None]
        .map(|realm| carrier.again_in(("builder", realm), gift, name))
}

/// Whether a look at `at` asked anything of the builder, and how
/// long the builder then waits for `gift` of the stop.
fn looked(
    carrier: &mut Carrier,
    state: &Path,
    at: u64,
    here: &mut Machine,
    gift: Gift,
) -> (bool, [Option<u64>; 3]) {
    let before = asked_with(here, "builder").len();
    look(carrier, &joined(), state, at, here);
    let asked = asked_with(here, "builder").len() > before;
    (asked, waits(carrier, gift, NAME))
}

#[test]
fn a_stop_that_fails_in_a_realm_holds_its_machine_back_there_from_one_heard_since() {
    let state = scratch("node-in-realm-stop");
    let (mut here, mut carrier) = (machine(), Carrier::default());
    // The daemon's first look reads which stops are kept, so it sees
    // each stop heard after it begin.
    look(&mut carrier, &joined(), &state, 0, &mut here);
    keep(&state, NAME, &heard("slack:C1:1.000000"));
    here.refusing = Some(RUN);
    let failed = looked(&mut carrier, &state, 1_000, &mut here, Gift::Stop);
    here.refusing = None;
    keep(&state, LATER, &heard("slack:C2:2.000000"));

    let held = looked(&mut carrier, &state, 2_000, &mut here, Gift::Stop);
    let lacking = unreached(&state, LATER);
    let gives = look(&mut carrier, &joined(), &state, 1_000 + AGAIN_MS, &mut here);

    let minute = [Some(AGAIN_MS), None, None];
    assert_eq!(
        (failed, held, lacking),
        ((true, minute), (false, minute), vec!["builder".to_owned()]),
        "a machine a heard stop failed at in a realm waits its minute under \
         its name in that realm and under no other: within it a look asks \
         it nothing, and a stop heard since names it in Joel's row as \
         lacking it"
    );
    assert_eq!(
        (gives, waits(&carrier, Gift::Stop, NAME)),
        (
            vec![
                gave_in(NAME, "builder", "personal", Gift::Stop),
                gave_in(LATER, "builder", "personal", Gift::Stop)
            ],
            [None, None, None]
        ),
        "and once the minute is out it is given both, and waits no longer"
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn a_resume_and_an_end_that_fail_in_a_realm_share_a_wait_that_grows_there() {
    let state = scratch("node-in-realm-ends");
    let record = heard("slack:C1:1.000000");
    keep(&state, NAME, &record);
    let (mut here, mut carrier) = (machine(), Carrier::default());
    look(&mut carrier, &joined(), &state, 0, &mut here);
    keep(&state, NAME, &resumed(&record));
    here.unreached = Some(RUN);

    let resumes = [1_000, 5_000, 1_000 + AGAIN_MS, 1_000 + 2 * AGAIN_MS]
        .map(|at| looked(&mut carrier, &state, at, &mut here, Gift::Resume));
    fs::remove_file(state.join(format!("stops/{NAME}.json"))).expect("kept here no longer");
    let ends = [2_000 + 2 * AGAIN_MS, 1_000 + 3 * AGAIN_MS]
        .map(|at| looked(&mut carrier, &state, at, &mut here, Gift::Removal));

    let grown = |minutes: u64| [Some(minutes * AGAIN_MS), None, None];
    assert_eq!(
        resumes,
        [
            (true, grown(1)),
            (false, grown(1)),
            (true, grown(2)),
            (false, grown(2))
        ],
        "a resume that never ran on a machine asked in a realm waits a \
         minute and then two under its name in that realm, a look within \
         the wait asking it nothing, and no wait is kept for the name in \
         another realm or in none"
    );
    assert_eq!(
        ends,
        [(false, grown(2)), (true, grown(4))],
        "and the stop's end, kept here no longer, waits out what its resume \
         left in that realm, and failing there doubles it there"
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn a_machine_left_out_in_a_realm_at_a_stops_end_waits_on_nothing_there() {
    let state = scratch("node-in-realm-left-out");
    // A note of a stop on everything, kept here no longer, that names
    // a machine as holding a copy in a realm: its end is owed there.
    let note = state.join(format!("carried/{ALL}.json"));
    fs::create_dir_all(state.join("carried")).expect("a folder for the note");
    let held = json!({"machines": [
        {"machine": "odd", "realm": "work", "asked": false, "holds": {"id": ALL}},
    ], "sent": 5});
    fs::write(&note, held.to_string()).expect("a note of the stop");
    let (mut here, mut carrier) = (machine(), Carrier::default());
    let named = Plan {
        realms: vec!["work".to_owned()],
        ..naming(&[])
    };
    let odd = ("odd", Some("work"));
    here.unreached = Some(NO_LINKS);
    look(&mut carrier, &named, &state, 1_000, &mut here);
    carrier.keep(&state).expect("the waits are kept");
    let waited = (
        carrier.again_in(odd, Gift::Removal, ALL),
        read(&state.join(WAITS))["realms"]["work"]["odd"].is_object(),
    );
    here.unreached = None;

    look(&mut carrier, &named, &state, 1_000 + AGAIN_MS, &mut here);
    carrier.keep(&state).expect("the waits are kept");

    let kept = read(&state.join(WAITS));
    assert_eq!(
        (
            waited,
            carrier.again_in(odd, Gift::Removal, ALL),
            kept["realms"]["work"]["odd"].is_null(),
            note.exists()
        ),
        ((Some(AGAIN_MS), true), None, true, false),
        "a machine no link reached in a realm for a stop's end waits \
         there, kept under that realm, and once its node answers that the \
         act isn't for it, it is forgotten and waits on nothing there: \
         {kept}"
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn the_waits_file_holds_those_of_no_realm_beside_each_realms_and_is_read_past_what_cant_be() {
    let state = scratch("node-in-realm-file");
    let (mut here, mut carrier) = pressed_alone(&state, 1);
    here.refusing = Some("--need machine=builder");
    let named = naming(&["builder"]);
    look(&mut carrier, &named, &state, 1_000, &mut here);
    let realms = Plan {
        realms: vec!["work".to_owned(), "personal".to_owned()],
        ..named
    };
    look(&mut carrier, &realms, &state, 2_000, &mut here);
    let until = |carrier: &Carrier, machine| {
        [None, Some("work"), Some("personal"), Some("home")]
            .map(|realm| carrier.again_at((machine, realm), Gift::Stop, ALL))
    };
    let (first, second) = (Some(1_000 + AGAIN_MS), Some(2_000 + AGAIN_MS));
    let before = until(&carrier, "builder");
    carrier.keep(&state).expect("the waits are kept");
    let mut kept = read(&state.join(WAITS));
    let read_back = |kept: &serde_json::Value| {
        fs::write(state.join(WAITS), kept.to_string()).expect("the file is written");
        let carrier = Carrier::kept(&state, 3_000).expect("the waits are read");
        (until(&carrier, "builder"), until(&carrier, "room")[3])
    };

    assert_eq!(
        (before, read_back(&kept)),
        (
            [first, second, second, None],
            ([first, second, second, None], None)
        ),
        "a name that waits in no realm and in two is kept under each, and a \
         restart reads each wait back as its own, none standing in for \
         another: {kept}"
    );
    kept["realms"]["personal"] = json!(3);
    kept["realms"]["home"] = json!({
        "builder": { "failed_at": "x" },
        "room": kept["machines"]["builder"]
    });
    let torn = read_back(&kept);
    kept["realms"] = json!([]);

    assert_eq!(
        (torn, read_back(&kept)),
        (
            ([first, second, None, None], first),
            ([first, None, None, None], None)
        ),
        "a realm whose list is no list, and a machine whose wait can't be \
         read whole, wait on nothing, as with nothing kept, and cost no wait \
         beside them; realms that are no list of realms cost the waits of no \
         realm nothing"
    );
    let _ = fs::remove_dir_all(&state);
}
