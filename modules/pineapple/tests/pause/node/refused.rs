//! A record a machine's node refused: held back alone, so every other
//! stop still reaches the machine, and read as the machine in reach.

use std::fs;
use std::path::PathBuf;

use pineapple::pause::Plan;
use pineapple::pause::carry::{AGAIN_MS, Carried, Carrier, Gift, Looking};
use serde_json::{Value, json};

use super::super::carry::{gave, heard, keep};
use super::super::realms::LINK_DOWN;
use super::super::{Machine, asked_with, json, machine, scratch};
use super::pressing::journalled;
use super::{LATER, NAME, kept_on, look, naming};

/// The record `record` as Joel resumed it.
pub(super) fn resumed(record: &Value) -> Value {
    let mut record = record.clone();
    record["resumed"] = json!({"at": 5, "by": "joel"});
    record
}

/// A room given two stops whose first, resumed here since, it was out
/// of reach for at three looks, so that resume waits four minutes; its
/// link up again, it holds the later stop as sent after this machine's
/// clock reads at `soon`, a minute past the last failure, so it
/// refuses whatever is put of that stop then.
struct Grown {
    state: PathBuf,
    named: Plan,
    here: Machine,
    carrier: Carrier,
    soon: u64,
}

impl Grown {
    fn in_folder(folder: &str) -> Self {
        let state = scratch(folder);
        keep(&state, NAME, &heard("slack:C1:1.000000"));
        keep(&state, LATER, &heard("slack:C2:2.000000"));
        let named = naming(&["room"]);
        let mut here = machine();
        let mut carrier = Carrier::default();
        look(&mut carrier, &named, &state, 0, &mut here);
        keep(&state, NAME, &resumed(&heard("slack:C1:1.000000")));
        here.unreached = Some(LINK_DOWN);
        let mut due = AGAIN_MS;
        let mut failed_at = 0;
        for _ in 0..3 {
            failed_at = due;
            look(&mut carrier, &named, &state, failed_at, &mut here);
            due = carrier
                .again_at(("room", None), Gift::Resume, NAME)
                .expect("it waits to be tried again");
        }
        assert_eq!(
            due - failed_at,
            4 * AGAIN_MS,
            "out of reach three times, the room's resume waits four minutes"
        );
        here.unreached = None;
        let later = ("room".to_owned(), LATER.to_owned());
        here.kept.get_mut(&later).expect("the room holds it")["sent"] = json!(due);
        Self {
            state,
            named,
            here,
            carrier,
            soon: failed_at + AGAIN_MS,
        }
    }

    /// What a look at `at` gave, every machine's.
    fn look(&mut self, at: u64) -> Vec<Carried> {
        look(
            &mut self.carrier,
            &self.named,
            &self.state,
            at,
            &mut self.here,
        )
    }
}

/// Each stop `gives` names for the room, and whether its give failed.
fn of_room(gives: &[Carried]) -> Vec<(&str, bool)> {
    gives
        .iter()
        .filter(|one| one.machine == "room")
        .map(|one| (one.name.as_str(), one.failed.is_some()))
        .collect()
}

#[test]
fn a_stop_a_full_room_refuses_holds_no_other_stop_back_from_it() {
    let state = scratch("node-refused-alone");
    keep(&state, NAME, &heard("slack:C1:1.000000"));
    keep(&state, LATER, &heard("slack:C2:2.000000"));
    let named = naming(&["full"]);
    let mut here = machine();
    let mut carrier = Carrier::default();
    let mut asks = Vec::new();

    for at in [0, AGAIN_MS / 2, AGAIN_MS] {
        look(&mut carrier, &named, &state, at, &mut here);
        asks.push(asked_with(&here, "mycelium stops keep -- full ").len());
    }

    assert_eq!(
        asks,
        [2, 2, 4],
        "each stop is asked of the room in the one look, the first one's refusal \
         holding only itself back; neither is asked within its minute, and each \
         again once it is out"
    );
}

#[test]
fn a_refusal_shows_a_room_in_reach_so_a_resume_it_is_owed_waits_out_no_grown_wait() {
    let mut grown = Grown::in_folder("node-refused-reach");
    let soon = grown.soon;
    keep(&grown.state, LATER, &resumed(&heard("slack:C2:2.000000")));
    let gives = grown.look(soon);

    assert_eq!(
        of_room(&gives),
        [(LATER, true)],
        "a minute on, the first resume still waiting, the one never failed there is \
         asked, and refused"
    );
    assert_eq!(
        grown.carrier.again_at(("room", None), Gift::Resume, NAME),
        Some(soon),
        "the room's node answered, so the wait is cut back to the minute, which is out"
    );
    let gives = grown.look(soon + 1_000);
    assert_eq!(
        gives,
        vec![gave(NAME, "room", Gift::Resume)],
        "so the resume it was owed is given at the next look, the refused one held \
         back alone"
    );
    assert_eq!(
        kept_on(&grown.here, "room").map(|kept| kept["resumed"].is_null()),
        Some(false),
        "and the room's node keeps the first stop as resumed"
    );
}

#[test]
fn a_standing_stop_a_room_refuses_lets_the_resume_it_is_owed_through_in_the_same_look() {
    let mut grown = Grown::in_folder("node-refused-stands");
    let soon = grown.soon;
    // The later stop, standing, reaches more than the copy the room
    // was given, so it is put again, and refused.
    let mut wider = heard("slack:C2:2.000000");
    wider["reaches"] = json!(["pr:owner/name#12", "pr:owner/name#13"]);
    keep(&grown.state, LATER, &wider);
    let gives = grown.look(soon);

    assert_eq!(
        of_room(&gives),
        [(LATER, true), (NAME, false)],
        "the stop that stands goes first and is refused; the room's node having \
         answered, the resume its machine was owed waits out no grown wait, and is \
         given in the same look"
    );
    assert_eq!(
        kept_on(&grown.here, "room").map(|kept| kept["resumed"].is_null()),
        Some(false),
        "so the room's node keeps the first stop as resumed, with three of the four \
         minutes its wait had grown to still to run"
    );
}

#[test]
fn a_resume_refused_in_a_realm_is_journalled_with_that_realm_at_its_head_and_in_its_drop() {
    let state = scratch("node-refused-realm");
    let record = heard("slack:C1:1.000000");
    keep(&state, NAME, &record);
    // The room is listed by a session in the second realm the plan
    // joins and in no other, so the realm it was asked in is that
    // one alone, and not the plan's first.
    let named = Plan {
        realms: vec!["work".to_owned(), "personal".to_owned()],
        ..naming(&[])
    };
    let mut here = machine();
    let listing = r#"{"Ok":{"Sessions":[{"id":"r","machine":"room","state":"idle"}]}}"#;
    here.says
        .insert("sessions in personal", vec![listing.to_owned()]);
    // The clock here read five minutes ahead as the stop was given,
    // and the note's stamp is lost, so the resume is sent before the
    // copy the room's node holds, which refuses it.
    look(
        &mut Carrier::default(),
        &named,
        &state,
        5 * AGAIN_MS,
        &mut here,
    );
    let note = state.join(format!("carried/{NAME}.json"));
    let mut older = json(&note);
    older["sent"] = json!(0);
    fs::write(&note, older.to_string()).expect("the note with no stamp");
    keep(&state, NAME, &resumed(&record));
    let (mut looking, _) = Looking::kept(&state, 0);
    // What the stop's give asked is forgotten, so the asks read
    // below are the resume's alone.
    here.asked.clear();

    let lines = journalled(&mut looking, &named, &state, 5_000, &mut here);

    let of_room: Vec<&String> = lines
        .iter()
        .filter(|line| line.contains(" room "))
        .collect();
    let head = format!("<4>couldn't give room (in personal) the resume of {NAME}, tried ");
    let drop = format!("a person ends it by mycelium --realm personal stops drop -- room {NAME}, ");
    assert!(
        of_room.len() == 1 && of_room[0].starts_with(&head) && of_room[0].contains(&drop),
        "the one line of a resume the room's node refuses in a realm names that \
         realm after the machine where it opens and in the drop it tells a person \
         to type, the same realm in both, which is the one that lists it and \
         not the first the plan joins: {lines:#?}"
    );
    let acts: Vec<String> = asked_with(&here, "mycelium stops keep ")
        .into_iter()
        .filter(|act| act.contains(" room "))
        .collect();
    let of_resume = "mycelium stops keep --realm personal -- room ";
    assert!(
        acts.len() == 1 && acts[0].starts_with(of_resume) && acts[0].contains("\"resumed\":{"),
        "and that realm is the one the room's node was asked the resume in, and \
         no other or none, so the line names where the refusal came from: {acts:?}"
    );
    let _ = fs::remove_dir_all(&state);
}
