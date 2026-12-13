//! A press, a widening and a resume each hold the stops' folder from
//! their read of a record to their place of it (src/placed/hold.rs).

use super::*;

/// The record of the joke's saying, as a reader keeps it.
const SAYING: &str = "slack-C1-2.0";

/// Has another, holding the stops' folder of `dir`, set `done` of the
/// stop `id` to `as_of` and let go, where this thread next finds the
/// folder held.
fn once_held(dir: &Path, id: &'static str, done: &'static str, as_of: Value) {
    let (other, state) = (placed::alone(&dir.join("stops")), dir.to_path_buf());
    placed::waiting(move || {
        let mut record = record_of(&state, id);
        record[done] = as_of;
        let file = state.join("stops").join(format!("{id}.json"));
        fs::write(file, record.to_string()).expect("a record is written");
        drop(other.sure());
    });
}

/// A resume or a widening another made.
fn by_another() -> Value {
    json!({"at": 9, "by": "another"})
}

#[test]
fn a_press_a_widening_and_a_resume_each_wait_while_another_holds_the_folder() {
    let dir = state("alone");
    joked(&dir);
    stop(&dir, "s1", &["pr:example/shop#12"], false);
    stop(&dir, "s2", &["pr:example/shop#12"], false);
    let asks = [
        ask("stop", JOKE),
        ask("widen", "pineapple:s1"),
        ask("resume", "pineapple:s2"),
    ];
    let held = placed::alone(&dir.join("stops")).sure();
    let waited = std::rc::Rc::new(std::cell::Cell::new(false));
    let found_held = std::rc::Rc::clone(&waited);
    placed::waiting(move || found_held.set(true));
    let fresh = record::keep(&dir.join("stops"), "fresh", &json!({"id": "fresh"}));
    assert!(
        fresh.as_ref().is_ok_and(|kept| *kept) && !waited.get(),
        "a stop said is kept while another holds the folder, which it never asks \
         for: {fresh:?}"
    );
    drop(held);
    for said in asks {
        let held = placed::alone(&dir.join("stops")).sure();
        let (found, waits) = std::sync::mpsc::channel();
        let (state, asked) = (dir.clone(), said.clone());
        let acting = std::thread::spawn(move || {
            // Let go on the press's own thread before it asks again,
            // so a folder held at its syncs is held by the press.
            placed::waiting(move || {
                let _ = found.send(());
                drop(held);
            });
            placed::held(|| press(&state, &asked, 20, &Words::default()))
        });
        // Ends only once the press finds the folder held, or ends
        // never having asked for it, which is no wait.
        let waited = waits.recv();
        let (pressed, kept) = acting.join().expect("the press ends");
        assert!(
            waited.is_ok() && pressed.is_ok() && kept == [true, true],
            "{said} finds the folder another writer holds and waits for it, and \
             once that lets go holds it itself until its record is in place: \
             {waited:?} {pressed:?} {kept:?}"
        );
    }
}

#[test]
fn a_press_a_widening_and_a_resume_each_hold_the_folder_from_their_read_to_their_place() {
    let dir = state("held");
    let words = Words::default();
    joked(&dir);
    for id in ["s1", "s2", "s3", "s4"] {
        stop(&dir, id, &["pr:example/shop#12"], false);
    }
    let acts = [
        ask("stop", JOKE),
        ask("widen", "pineapple:s1"),
        ask("resume", "pineapple:s2"),
    ];
    for said in acts {
        let (pressed, held) = placed::held(|| press(&dir, &said, 20, &words));
        assert!(
            pressed.is_ok() && held == [true, true],
            "{said} holds the folder at its record's sync and at its folder's, so \
             until its record is in place: {pressed:?} {held:?}"
        );
    }
    once_held(&dir, "s3", "resumed", by_another());
    let widened = press(&dir, &ask("widen", "pineapple:s3"), 21, &words);
    assert!(
        widened == Err(Refused::new("failed", "that stop no longer stands"))
            && record_of(&dir, "s3")["widened"].is_null(),
        "a widening that waited reads its stop once it holds the folder, so one \
         resumed while it waited is left resumed: {widened:?}"
    );
    once_held(&dir, "s4", "widened", by_another());
    let resumed = press(&dir, &ask("resume", "pineapple:s4"), 22, &words);
    let made = record_of(&dir, "s4");
    assert!(
        resumed == Ok(json!({"resumed": ["s4"]}))
            && made["widened"] == by_another()
            && made["resumed"] == json!({"at": 22, "by": BY}),
        "a resume that waited reads its stop once it holds the folder, so one \
         widened while it waited is resumed as widened: {resumed:?} {made}"
    );
}

#[test]
fn a_press_that_waited_leaves_a_live_stop_put_under_its_saying_while_it_did() {
    let dir = state("held-pressed");
    joked(&dir);
    // The saying's stop, resumed, which a press would write over,
    // made live again by another while the press waits.
    let resumed = json!({"id": "slack:C1:2.0", "shadow": false, "reaches": ["everything"],
        "heard_at": 5, "resumed": by_another()});
    fs::create_dir_all(dir.join("stops")).expect("the stops' folder");
    fs::write(
        dir.join("stops").join(format!("{SAYING}.json")),
        resumed.to_string(),
    )
    .expect("one resumed");
    once_held(&dir, SAYING, "resumed", Value::Null);
    let pressed = press(&dir, &ask("stop", JOKE), 21, &Words::default());
    let made = record_of(&dir, SAYING);
    assert!(
        pressed.is_ok()
            && made["resumed"].is_null()
            && made["stopped_by"].is_null()
            && (&made["heard_at"], &made["pressed"]) == (&json!(5), &json!({"at": 21, "by": BY})),
        "a press that waited reads what is kept under its saying once it holds the \
         folder, so a live stop put there while it waited is left as it stands, \
         marked as pressed when the press was: {pressed:?} {made}"
    );
}

#[test]
fn a_resume_of_several_that_waited_a_holder_out_resumes_each_waiting_for_none() {
    let dir = state("held-through");
    let stops = dir.join("stops");
    for id in ["s1", "s2", "s3"] {
        stop(&dir, id, &["pr:example/shop#12"], false);
    }
    // Another holds the folder throughout, as one stopped at its sync.
    let other = placed::alone(&stops).sure();
    let (resumed, found, asks) = placed::spent(|| resume::resume(&stops, "all", 30, BY));
    let ended = ["s1", "s2", "s3"].map(|id| record_of(&dir, id)["resumed"]["at"] == 30);
    assert!(
        resumed.is_ok_and(|resumed| resumed.ended == ["s1", "s2", "s3"])
            && ended == [true; 3]
            && found == 3
            && asks <= 3 * placed::brief_asks(),
        "a resume of three, its thread having waited out a holder that never lets \
         go, asks for the folder for each record, waits it out for none, asking \
         again through no more than its brief wait, and resumes each unheld: \
         {ended:?} {found} {asks}"
    );
    drop(other);
}

#[test]
fn a_scoped_resume_leaves_a_stop_the_widening_itself_made_reach_everything_since_it_listed() {
    let dir = state("raced-widened-scoped");
    let stops = dir.join("stops");
    stop(&dir, "s1", &["pr:example/shop#12"], false);
    let done = std::cell::Cell::new(false);
    // Widened as a press widens it, between the resume's listing and
    // its read of the record with the folder held.
    let resumed = resume::resume_only(&stops, "pr:example/shop#12", 30, BY, |_| {
        if !done.replace(true) {
            widen(&stops, "pineapple:s1", "s1", 8).expect("widened");
        }
        true
    });
    let made = record_of(&dir, "s1");
    assert!(
        resumed.as_ref().is_ok_and(Vec::is_empty)
            && made["resumed"].is_null()
            && made["reaches"] == json!(["everything"])
            && made["widened"] == json!({"at": 8, "by": BY}),
        "a resume of one place that listed a stop reaching it leaves the stop once the \
         widening made it reach everything, by what that widening itself writes: \
         {resumed:?} {made}"
    );
}

#[test]
fn a_widening_that_reads_no_record_once_it_holds_the_folder_says_the_stop_stands_no_longer() {
    let dir = state("widen-no-object");
    let stops = dir.join("stops");
    // A list would fail a mark made of it; null would take one, and
    // stand as a stop on everything made of nothing.
    for none in ["[]", "null"] {
        stop(&dir, "s1", &["pr:example/shop#12"], false);
        // Written over while another held the folder, between the
        // widening's listing and its read of the record.
        let (other, file) = (placed::alone(&stops), stops.join("s1.json"));
        placed::waiting(move || {
            fs::write(file, none).expect("JSON that is no record");
            drop(other.sure());
        });
        let widened = widen(&stops, "pineapple:s1", "s1", 20);
        let left = fs::read_to_string(stops.join("s1.json")).expect("it is kept");
        assert_eq!(
            (widened, left.as_str()),
            (
                Err(Refused::new("failed", "that stop no longer stands")),
                none
            ),
            "a widening whose stop was listed, and whose record is JSON and no \
             object once it holds the folder, {none}, widens nothing and says the \
             stop stands no longer, what is there left as it is"
        );
    }
}

#[test]
fn a_resume_of_several_on_a_folder_that_cant_be_held_resumes_each_and_says_so_once() {
    let dir = state("held-none");
    let stops = dir.join("stops");
    for id in ["s1", "s2", "s3"] {
        stop(&dir, id, &["pr:example/shop#12"], false);
    }
    // An ask for the folder refused for each record, as by a disk
    // that holds nothing so, and no more.
    placed::refusing_asks(3);
    let ((resumed, said), held) =
        placed::held(|| placed::said(|| resume::resume(&stops, "all", 30, BY)));
    let ended = ["s1", "s2", "s3"].map(|id| record_of(&dir, id)["resumed"]["at"] == 30);
    assert!(
        resumed.is_ok_and(|resumed| resumed.ended == ["s1", "s2", "s3"])
            && ended == [true; 3]
            && !held.is_empty()
            && held.iter().all(|held| !held),
        "a resume of three whose folder can't be held at all resumes each, the \
         folder unheld at each sync: {ended:?} {held:?}"
    );
    assert!(
        said.len() == 1 && said[0].contains("it couldn't be asked for: "),
        "and says so once, for the first, and not of each record: {said:?}"
    );
    let (after, said) = placed::said(|| placed::alone(&stops));
    assert!(
        after.holds() && said.is_empty(),
        "it asked for the folder for each record and no less: the three refusals \
         spent, the next ask takes it: {after:?} {said:?}"
    );
}
