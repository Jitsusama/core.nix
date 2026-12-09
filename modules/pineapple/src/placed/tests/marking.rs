//! A press of Stop on the alert of a saying whose live stop stands,
//! which marks that stop's record as pressed (src/acts.rs): the marked
//! record is synced before it takes the record's place, and where its
//! sync fails the record there is left, as a widening's is.

use super::*;

#[test]
fn a_stop_pressed_where_it_stands_is_marked_once_synced_and_left_where_that_fails() {
    let state = scratch("marked");
    let stops = state.join("stops");
    let mut there = said_stop();
    there["id"] = json!("slack:C1:2.0");
    let stop = joked(&state, &there);
    let words = crate::vocabulary::Words::default();
    let name = "slack-C1-2.0.json";
    let marked = |at: u64| {
        let mut marked = there.clone();
        marked["pressed"] = json!({"at": at, "by": "joel"});
        marked
    };
    let (pressed, told, synced) = placing(Some(Refused::Records), || {
        crate::acts::press(&state, &stop, 20, &words)
    });
    let left = read(&stops.join(name));
    assert!(
        pressed == Ok(json!({"stopped": "slack:C1:2.0"}))
            && left == there
            && synced == syncs_beside(&marked(20), name)[..1]
            && told.is_empty()
            && !stops.join("slack-C1-2.0.new").exists(),
        "a press on a live stop that stands answers though its mark can't be synced, \
         the marked record asked to sync beside the one there and never put in its \
         place, so the stop stands as it did with nothing left beside it and no \
         warning that it may not last: {pressed:?} {left} {synced:?} {told:?}"
    );
    // The first press closed its alert, so that is forgotten to press it again.
    fs::remove_file(state.join("acted.jsonl")).expect("the first press is forgotten");
    let (pressed, told, synced) = placing(None, || crate::acts::press(&state, &stop, 30, &words));
    let made = read(&stops.join(name));
    assert!(
        pressed == Ok(json!({"stopped": "slack:C1:2.0"}))
            && made == marked(30)
            && synced == syncs_beside(&made, name)
            && told.is_empty(),
        "and one whose mark syncs has it synced whole beside the record before it \
         takes its place, and its folder after: {pressed:?} {made} {synced:?} {told:?}"
    );
    let _ = fs::remove_dir_all(&state);
}
