//! A pain no live cell of its own takes goes through its subject's hub to
//! a holder of that subject, kept as a need, and to the fallback only
//! where no hub takes it.

use subject_hubs::Hub;

use super::*;

/// The day's cells, with a holder and a hub besides, and a live cell the
/// routes say never to send to.
const HELD: &str = r#"{"Ok":{"Sessions":[
    {"id":"s-live","address":"ABC123","state":"busy"},
    {"id":"s-void","address":"VOID01","state":"idle"},
    {"id":"s-never","address":"NEVER1","state":"idle"},
    {"id":"s-fit","address":"FIT002","state":"idle"},
    {"id":"s-hub","address":"HUB001","state":"idle"}]}}"#;

/// This place's ears, hearing `hubs` from the node.
fn ears_with(place: &Place, hubs: Vec<Hub>) -> Ears {
    Ears {
        hubs,
        ..place.ears()
    }
}

/// Each question a run asked, by whom it went to and what it said.
fn asked_in(ears: &Ears, cells: &str, answer: impl Fn(&str) -> Sent) -> Vec<(String, String)> {
    let mut asked = Vec::new();
    hear_putting(ears, cells, &mut |to, text| {
        asked.push((to.to_owned(), text.to_owned()));
        answer(to)
    })
    .expect("a run");
    asked
}

const VOIDS: &str = "why is the launcher so slow";

/// Whom the pains saying `words` were put to as their owner's, in `asked`:
/// not the keeper's note of those no owner has.
fn owners_of<'a>(asked: &'a [(String, String)], words: &str) -> Vec<&'a str> {
    asked
        .iter()
        .filter(|(_, text)| !text.contains(route::FOR_THE_KEEPER) && text.contains(words))
        .map(|(to, _)| to.as_str())
        .collect()
}

#[test]
fn a_void_pain_goes_to_a_holder_of_its_words_subject_and_is_kept_as_a_need() {
    let place = Place::new("hub-void");
    place.routes();
    a_day(&place);
    let ears = ears_with(
        &place,
        vec![Hub::new(
            "launcher",
            "HUB001",
            &["NEVER1", "VOID01", "FIT002"],
        )],
    );
    let asked = asked_in(&ears, HELD, |_| Sent::Went);
    assert_eq!(
        owners_of(&asked, VOIDS),
        ["FIT002"],
        "not the refused NEVER1, not the void's own VOID01, nor the fallback: {asked:?}"
    );
    assert!(
        !asked.iter().any(|(to, _)| to == "ORCH01"),
        "the keeper heard of a pain its holder was sent: {asked:?}"
    );
    let why = "put to you as a holder of the subject \"launcher\"";
    assert!(
        asked
            .iter()
            .any(|(to, text)| to == "FIT002" && text.contains(why)),
        "its holder wasn't told why a pain from another's session is its own: {asked:?}"
    );
    let heard = place.heard();
    let void = heard
        .iter()
        .find(|h| h.words.contains(VOIDS))
        .expect("the void's pain heard");
    assert_eq!(void.to.as_deref(), Some("FIT002"), "{void:?}");
    let needs = place.needs();
    assert_eq!(needs.len(), 1, "one need wasn't kept: {needs:?}");
    let need = &needs[0];
    assert_eq!(
        (
            &need["asker"],
            &need["words"],
            &need["path"],
            &need["fit"],
            &need["cells"]
        ),
        (
            &json!("EAR001"),
            &json!(["launcher"]),
            &json!(["HUB001", "FIT002"]),
            &json!("FIT002"),
            &json!(5)
        ),
        "the need wasn't kept as the harness keeps one: {need}"
    );
}

/// The node's cells when the pain's session, ABC123, ended working on the
/// dock's drawer, beside the drawer's hub HUB001 and its holder FIT002.
const ENDED_ON_THE_DRAWER: &str = r#"{"Ok":{"Sessions":[
    {"id":"s-live","address":"ABC123","state":"ended","working_on":"the dock's drawer"},
    {"id":"s-fit","address":"FIT002","state":"idle"},
    {"id":"s-hub","address":"HUB001","state":"idle"}]}}"#;

/// What a run at `place` asks, its node naming `ENDED_ON_THE_DRAWER` and
/// the drawer's hub, HUB001, held by FIT002.
fn asked_of_the_drawer(place: &Place) -> Vec<(String, String)> {
    let ears = ears_with(place, vec![Hub::new("dock:drawer", "HUB001", &["FIT002"])]);
    asked_in(&ears, ENDED_ON_THE_DRAWER, |_| Sent::Went)
}

#[test]
fn an_ended_sessions_pain_goes_to_a_holder_of_what_it_worked_on() {
    let place = Place::new("hub-ended");
    place.routes();
    a_day(&place);
    let asked = asked_of_the_drawer(&place);
    assert_eq!(
        owners_of(&asked, "broken again"),
        ["FIT002"],
        "an ended session's pain didn't go by its purpose: {asked:?}"
    );
    assert!(
        asked.iter().all(|(_, text)| !text.contains(VOIDS)),
        "a pain said in a session the mycelium doesn't know didn't wait: {asked:?}"
    );
}

/// A cell kept apart holds no other cell's pain, so one a hub would hand
/// it goes to the fallback, never hidden from the keeper as the apart
/// cell's own (#6842's round, F83).
#[test]
fn a_cell_kept_apart_holds_no_others_pain_though_a_hub_names_it() {
    let place = Place::new("hub-apart");
    routed(&place, r#""apart":["FIT002"]"#);
    a_day(&place);
    let asked = asked_of_the_drawer(&place);
    assert_eq!(
        owners_of(&asked, "broken again"),
        ["ORCH01"],
        "another cell's pain went to a cell kept apart, not the fallback: {asked:?}"
    );
    assert!(
        fs::read_to_string(place.root.join("misses.jsonl"))
            .unwrap_or_default()
            .contains("broken again"),
        "the misses ledger left out another cell's pain a hub named a cell kept apart for"
    );
}

/// The void's pain bears no mark of a cell kept apart, so only the run's
/// own test of what it withholds keeps the holder it went to off the
/// card once that cell is kept apart: by the address it was sent to, or
/// by one the cell has taken since, which the hour named it by. The
/// first row, nothing kept apart, shows the card names the holder, so
/// the other two prove something (round 20261216T035852, F6, F14).
#[test]
fn a_void_pain_sent_to_a_cell_since_kept_apart_names_no_cell_on_the_card() {
    let moved = HELD.replace(
        r#"{"id":"s-fit","address":"FIT002","state":"idle"}"#,
        r#"{"id":"s-fit","address":"SEC002","state":"idle",
            "presence":{"addresses":["SEC002","FIT002"]}}"#,
    );
    assert_ne!(
        moved, HELD,
        "the holder wasn't moved, so its row proves nothing"
    );
    for (apart, cells, cell, named) in [
        ("", HELD, "FIT002", true),
        (r#""fit002""#, HELD, "FIT002", false),
        (r#""sec002""#, moved.as_str(), "SEC002", false),
    ] {
        let place = Place::new("hub-void-apart");
        place.routes();
        a_day(&place);
        let hubs = || vec![Hub::new("launcher", "HUB001", &["FIT002"])];
        let asked = asked_in(&ears_with(&place, hubs()), HELD, |_| Sent::Went);
        assert_eq!(
            owners_of(&asked, VOIDS),
            ["FIT002"],
            "the void's pain didn't go to FIT002, so this case proves nothing: {asked:?}"
        );
        routed(&place, &format!(r#""apart":[{apart}]"#));
        let later = Ears {
            at: AT + 2 * HOUR_MS,
            ..ears_with(&place, hubs())
        };
        let hour = hear_putting(&later, cells, &mut |_, _| Sent::Went).expect("a run");
        let card = fs::read_to_string(place.root.join("state/hour.json")).expect("the hour");
        assert_eq!(
            (hour.unanswered.contains_key(cell), card.contains(cell)),
            (named, named),
            "two hours on, with {apart} kept apart, the card named {cell} against what the \
             routes keep apart, or left it out with nothing kept apart: {hour:?}"
        );
    }
}

/// A question starts a turn where it lands, so none goes into a window
/// the person opened himself on this machine: not his own pain, typed
/// there, nor another's a hub names that window for.
#[test]
fn no_pain_is_sent_into_a_window_he_opened_himself() {
    let place = Place::new("hub-his-own");
    place.routes();
    a_day(&place);
    let cells = r#"{"Ok":{"Sessions":[
        {"id":"s-live","address":"ABC123","state":"idle","machine":"home","host":null,
         "working_on":"the work in /home/j/src"},
        {"id":"s-void","address":"VOID01","state":"idle","machine":"home",
         "orchestrated_by":"ORCH01"},
        {"id":"s-other","address":"OWN002","state":"idle","machine":"home"},
        {"id":"s-fit","address":"FIT002","state":"idle","machine":"home",
         "host":"work-background"},
        {"id":"s-hub","address":"HUB001","state":"idle","machine":"room-1"}]}}"#;
    let ears = ears_with(
        &place,
        vec![Hub::new("launcher", "HUB001", &["OWN002", "FIT002"])],
    );
    let asked = asked_in(&ears, cells, |_| Sent::Went);
    assert_eq!(
        owners_of(&asked, "broken again"),
        ["ORCH01"],
        "a pain typed in his own window, its words naming no hub, didn't go to the fallback: \
         {asked:?}"
    );
    assert_eq!(
        owners_of(&asked, VOIDS),
        ["FIT002"],
        "the void's pain went to a holder that is his own window, OWN002, though it holds \
         fewer: {asked:?}"
    );
    assert!(
        !asked.iter().any(|(to, _)| to == "ABC123" || to == "OWN002"),
        "a window he opened himself was sent a question: {asked:?}"
    );
}

/// A hub is never sent the pain, only a holder it names, so a hub that
/// is a window he opened himself still gives its subject's pains to its
/// holders: an orchestrator he starts by hand is such a hub, and passing
/// it over sent every pain of its subjects to the fallback. So does one
/// he typed in that very window, the likeliest of them, go to a holder;
/// and a holder is no window of his for an ended session he once opened
/// at its address.
#[test]
fn a_hub_that_is_his_own_window_still_gives_its_holders_the_pain() {
    let place = Place::new("hub-is-his-own");
    place.routes();
    a_day(&place);
    place.log(
        "hub",
        "s-hub",
        Path::new("/home/j/hub"),
        &[user(
            "h1",
            "2026-11-16T19:42:00.000Z",
            "wtf, the launcher is broken again",
        )],
    );
    let cells = r#"{"Ok":{"Sessions":[
        {"id":"s-live","address":"ABC123","state":"idle","machine":"room-1",
         "working_on":"the work in /home/j/src"},
        {"id":"s-void","address":"VOID01","state":"idle","machine":"home",
         "orchestrated_by":"ORCH01"},
        {"id":"s-other","address":"OWN002","state":"idle","machine":"home"},
        {"id":"s-fit","address":"FIT002","state":"idle","machine":"room-1"},
        {"id":"s-fit-once","address":"FIT002","state":"ended","machine":"home"},
        {"id":"s-hub","address":"HUB001","state":"idle","machine":"home"}]}}"#;
    let ears = ears_with(
        &place,
        vec![Hub::new("launcher", "HUB001", &["OWN002", "FIT002"])],
    );
    let asked = asked_in(&ears, cells, |_| Sent::Went);
    assert_eq!(
        owners_of(&asked, VOIDS),
        ["FIT002"],
        "a hub that is his own window was passed over, so its holder went without the pain: \
         {asked:?}"
    );
    assert_eq!(
        owners_of(&asked, "the launcher is broken again"),
        ["FIT002"],
        "a pain typed in the hub that is his own window went past its holder: {asked:?}"
    );
    assert!(
        !asked.iter().any(|(to, _)| to == "HUB001" || to == "OWN002"),
        "a window he opened himself was sent a question: {asked:?}"
    );
}

#[test]
fn a_session_known_to_be_the_void_holds_no_others_pain_though_the_routes_forgot_it() {
    let place = Place::new("hub-void-holder");
    // The routes name only NEVER1 never to send to, so nothing in them
    // keeps the void's VOID01 from holding a pain.
    place.routes();
    a_day(&place);
    let cells = r#"{"Ok":{"Sessions":[
        {"id":"s-live","address":"ABC123","state":"ended","working_on":"the launcher"},
        {"id":"s-void","address":"VOID01","state":"idle"},
        {"id":"s-hub","address":"HUB001","state":"idle"}]}}"#;
    let ears = ears_with(&place, vec![Hub::new("launcher", "HUB001", &["VOID01"])]);
    let asked = asked_in(&ears, cells, |_| Sent::Went);
    assert_eq!(
        owners_of(&asked, "broken again"),
        ["ORCH01"],
        "an ended session's pain went to the void, a hub's only holder: {asked:?}"
    );
}

#[test]
fn a_session_heard_in_the_void_holds_no_others_pain_though_none_of_its_own_is_kept() {
    let place = Place::new("hub-void-painless");
    place.routes();
    a_day(&place);
    // A second session in the void that said nothing a pain is made of.
    place.log(
        "void",
        "s-void2",
        &place.root.join("void"),
        &[user("w1", "2026-11-16T19:50:00.000Z", "I love this page!")],
    );
    let cells = r#"{"Ok":{"Sessions":[
        {"id":"s-live","address":"ABC123","state":"ended","working_on":"the launcher"},
        {"id":"s-void","address":"VOID01","state":"idle"},
        {"id":"s-void2","address":"VOID02","state":"idle"},
        {"id":"s-hub","address":"HUB001","state":"idle"}]}}"#;
    let ears = ears_with(&place, vec![Hub::new("launcher", "HUB001", &["VOID02"])]);
    let asked = asked_in(&ears, cells, |_| Sent::Went);
    assert!(
        place.heard().iter().all(|h| h.session != "s-void2"),
        "the second void session's words were kept as a pain"
    );
    assert_eq!(
        owners_of(&asked, "broken again"),
        ["ORCH01"],
        "a pain went to a void session with no pain of its own kept: {asked:?}"
    );
}

#[test]
fn one_no_hub_takes_goes_to_the_fallback_as_before() {
    for (hubs, why) in [
        (vec![], "no hub named"),
        (
            vec![Hub::new("switch", "HUB001", &["FIT002"])],
            "another subject's",
        ),
        (
            vec![Hub::new("launcher", "HUB001", &["VOID01", "NEVER1"])],
            "its only holders its own and a refused one",
        ),
        (
            vec![Hub::new("launcher", "GONE01", &["FIT002"])],
            "its hub gone",
        ),
    ] {
        let place = Place::new("hub-none");
        place.routes();
        a_day(&place);
        let asked = asked_in(&ears_with(&place, hubs), HELD, |_| Sent::Went);
        let to: Vec<&str> = asked
            .iter()
            .filter(|(_, text)| text.contains(VOIDS))
            .map(|(to, _)| to.as_str())
            .collect();
        assert_eq!(to, ["ORCH01"], "{why}: not to the fallback: {asked:?}");
        assert!(
            place.needs().is_empty(),
            "{why}: a need was kept for the fallback"
        );
    }
}

#[test]
fn only_a_send_to_a_holder_that_failed_spends_a_try() {
    for (answer, tries) in [
        (Sent::Failed, 1),
        (Sent::Late, 1),
        (Sent::Held, 0),
        (Sent::OutOfTime, 0),
    ] {
        let place = Place::new("hub-tries");
        place.routes();
        a_day(&place);
        let ears = ears_with(&place, vec![Hub::new("launcher", "HUB001", &["FIT002"])]);
        let _ = asked_in(&ears, HELD, |to| {
            if to == "FIT002" { answer } else { Sent::Went }
        });
        let heard = place.heard();
        let void = heard
            .iter()
            .find(|h| h.words.contains(VOIDS))
            .expect("the void's pain heard");
        assert_eq!(
            (void.tries, void.to.as_deref()),
            (tries, None),
            "{answer:?} to its holder spent the wrong tries, or was taken as sent: {void:?}"
        );
        assert!(
            place.needs().is_empty(),
            "{answer:?}: a need was kept for a send that didn't go"
        );
    }
}

#[test]
fn a_retry_goes_to_another_holder_than_the_one_it_failed_at_however_they_reorder() {
    // Named the other way round, a retry that counted its failures into
    // the list would land on FIT002 again; named the same way, one that
    // forgot where it failed would.
    for (n, order) in [["FIT003", "FIT002"], ["FIT002", "FIT003"]]
        .into_iter()
        .enumerate()
    {
        let retried = retried_after(&format!("hub-retry-{n}"), &order, Sent::Failed);
        assert_eq!(
            retried,
            ["FIT003"],
            "named {order:?}, the retry went back to the holder it failed at"
        );
    }
}

#[test]
fn a_retry_after_a_send_that_ran_late_goes_to_the_same_holder() {
    // The late send may have gone, so a second holder would work on the
    // pain beside the first; named either way, the first keeps it.
    for (n, order) in [["FIT003", "FIT002"], ["FIT002", "FIT003"]]
        .into_iter()
        .enumerate()
    {
        let retried = retried_after(&format!("hub-late-{n}"), &order, Sent::Late);
        assert_eq!(
            retried,
            ["FIT002"],
            "named {order:?}, the retry after a late send went to a second holder"
        );
    }
}

#[test]
fn a_retry_after_a_late_send_then_a_failed_one_goes_to_another_holder() {
    let place = a_launcher_day("hub-late-failed");
    let ears = launcher_ears(&place, &["FIT002", "FIT003"]);
    let mut runs = [Sent::Late, Sent::Failed].into_iter().map(|first| {
        let tried = asked_in(&ears, LAUNCHER_CELLS, |to| {
            if to == "FIT002" { first } else { Sent::Went }
        });
        owners_of(&tried, VOIDS)
            .into_iter()
            .map(str::to_owned)
            .collect::<Vec<_>>()
    });
    assert_eq!(runs.next().expect("late"), ["FIT002"], "the first send");
    assert_eq!(
        runs.next().expect("failed"),
        ["FIT002"],
        "the retry after a late send went to a second holder"
    );
    let retried = asked_in(&ears, LAUNCHER_CELLS, |_| Sent::Went);
    assert_eq!(
        owners_of(&retried, VOIDS),
        ["FIT003"],
        "once its send failed, the holder it ran late at kept the pain"
    );
}

/// The node's cells for a launcher's hub, HUB001, beside its holders
/// FIT002 and FIT003, a live session, the void and a cell never sent to.
const LAUNCHER_CELLS: &str = r#"{"Ok":{"Sessions":[
    {"id":"s-live","address":"ABC123","state":"busy"},
    {"id":"s-void","address":"VOID01","state":"idle"},
    {"id":"s-never","address":"NEVER1","state":"idle"},
    {"id":"s-fit","address":"FIT002","state":"idle"},
    {"id":"s-fit3","address":"FIT003","state":"idle"},
    {"id":"s-hub","address":"HUB001","state":"idle"}]}}"#;

/// A day of his at a place named `name`, routed as usual.
fn a_launcher_day(name: &str) -> Place {
    let place = Place::new(name);
    place.routes();
    a_day(&place);
    place
}

/// The ears at `place` with the launcher's hub, HUB001, naming its
/// holders in `order`.
fn launcher_ears(place: &Place, order: &[&str]) -> Ears {
    ears_with(place, vec![Hub::new("launcher", "HUB001", order)])
}

/// A run whose send to FIT002 answers `first`, then one whose hub names
/// its holders in `order`: the owners the retry gave the void's pain to.
fn retried_after(name: &str, order: &[&str], first: Sent) -> Vec<String> {
    let place = a_launcher_day(name);
    let once = launcher_ears(&place, &["FIT002", "FIT003"]);
    let tried = asked_in(&once, LAUNCHER_CELLS, |to| {
        if to == "FIT002" { first } else { Sent::Went }
    });
    assert_eq!(
        owners_of(&tried, VOIDS),
        ["FIT002"],
        "the void's pain didn't go first to the launcher's first holder: {tried:?}"
    );
    let then = launcher_ears(&place, order);
    let retried = asked_in(&then, LAUNCHER_CELLS, |_| Sent::Went);
    owners_of(&retried, VOIDS)
        .into_iter()
        .map(str::to_owned)
        .collect()
}

#[test]
fn pains_put_to_a_hub_in_one_run_spread_by_least_held_each_need_its_own_id() {
    let place = Place::new("hub-spread");
    place.routes();
    a_day(&place);
    let froze = "the launcher froze again, wtf";
    place.log(
        "void",
        "s-void",
        &place.root.join("void"),
        &[
            user("v1", "2026-11-16T19:50:00.000Z", VOIDS),
            user("v2", "2026-11-16T19:52:00.000Z", froze),
        ],
    );
    let cells = r#"{"Ok":{"Sessions":[
        {"id":"s-live","address":"ABC123","state":"busy"},
        {"id":"s-void","address":"VOID01","state":"idle"},
        {"id":"s-fit","address":"FIT002","state":"idle"},
        {"id":"s-fit3","address":"FIT003","state":"idle"},
        {"id":"s-hub","address":"HUB001","state":"idle"}]}}"#;
    let ears = ears_with(
        &place,
        vec![Hub::new("launcher", "HUB001", &["FIT002", "FIT003"])],
    );
    let asked = asked_in(&ears, cells, |_| Sent::Went);
    let mut owners = [owners_of(&asked, VOIDS), owners_of(&asked, froze)].concat();
    owners.sort_unstable();
    assert_eq!(
        owners,
        ["FIT002", "FIT003"],
        "two pains in one run weren't spread one to each holder: {asked:?}"
    );
    let needs = place.needs();
    let ids: BTreeSet<&str> = needs.iter().filter_map(|n| n["need"].as_str()).collect();
    assert_eq!(
        (needs.len(), ids.len()),
        (2, 2),
        "two needs put in one run didn't each keep an id of its own: {needs:?}"
    );
}

#[test]
fn a_need_that_couldnt_be_kept_is_a_trouble_and_the_pain_still_sent() {
    let place = Place::new("hub-unkept");
    place.routes();
    a_day(&place);
    // A file where the mesh's folder goes, so no needs folder can be made.
    fs::write(place.root.join("mesh"), "").expect("a file in the folder's place");
    let ears = ears_with(&place, vec![Hub::new("launcher", "HUB001", &["FIT002"])]);
    let hour = hear_putting(&ears, HELD, &mut |_, _| Sent::Went).expect("a run");
    assert!(
        hour.troubles
            .iter()
            .any(|t| t.starts_with("the needs put to hubs couldn't be kept: ")),
        "a need lost wasn't said: {hour:?}"
    );
    let heard = place.heard();
    let void = heard
        .iter()
        .find(|h| h.words.contains(VOIDS))
        .expect("the void's pain heard");
    assert_eq!(
        void.to.as_deref(),
        Some("FIT002"),
        "a need not kept unsent its pain: {void:?}"
    );
}

#[test]
fn a_need_is_kept_before_the_next_owners_send() {
    let place = Place::new("hub-kept-each");
    place.routes();
    a_day(&place);
    // The holder sorts before ABC123, whose own pain is sent after it, so
    // a run stopped at that send has kept the holder's need already.
    let cells = r#"{"Ok":{"Sessions":[
        {"id":"s-live","address":"ABC123","state":"busy"},
        {"id":"s-void","address":"VOID01","state":"idle"},
        {"id":"s-never","address":"NEVER1","state":"idle"},
        {"id":"s-fit","address":"A0FIT2","state":"idle"},
        {"id":"s-hub","address":"HUB001","state":"idle"}]}}"#;
    let ears = ears_with(&place, vec![Hub::new("launcher", "HUB001", &["A0FIT2"])]);
    let mut kept_by_then = None;
    hear_putting(&ears, cells, &mut |to, text| {
        if to == "ABC123" && text.contains("broken again") {
            kept_by_then.get_or_insert_with(|| place.needs().len());
        }
        Sent::Went
    })
    .expect("a run");
    assert_eq!(
        kept_by_then,
        Some(1),
        "the holder's need wasn't kept before the next send"
    );
    assert_eq!(place.needs().len(), 1, "a need was kept twice");
}

#[test]
fn a_need_that_couldnt_be_kept_stays_a_trouble_for_the_hour() {
    let place = Place::new("hub-unkept-hour");
    place.routes();
    a_day(&place);
    fs::write(place.root.join("mesh"), "").expect("a file in the folder's place");
    let hubs = || vec![Hub::new("launcher", "HUB001", &["FIT002"])];
    let ears = ears_with(&place, hubs());
    hear_putting(&ears, HELD, &mut |_, _| Sent::Went).expect("the run that lost it");
    // The folder can be made now, and nothing new is put to a hub.
    fs::remove_file(place.root.join("mesh")).expect("the file gone");
    let said_at = |at: i64| {
        let ears = Ears {
            at,
            ..ears_with(&place, hubs())
        };
        hear_putting(&ears, HELD, &mut |_, _| Sent::Went)
            .expect("a later run")
            .troubles
            .iter()
            .any(|t| t.starts_with("the needs put to hubs couldn't be kept: "))
    };
    let minute = 60_000;
    assert!(said_at(ears.at + 5 * minute), "the next run forgot it");
    assert!(said_at(ears.at + 59 * minute), "forgotten within the hour");
    assert!(!said_at(ears.at + 61 * minute), "still said past its hour");
}

#[test]
fn a_need_unkept_ahead_of_the_run_is_no_trouble() {
    let place = Place::new("hub-unkept-ahead");
    let ears = place.ears();
    let ahead = Hour {
        at: ears.at,
        unkept: Some(Unkept {
            at: ears.at + 60_000,
            why: "read-only".into(),
        }),
        ..Hour::default()
    };
    fs::write(
        place.root.join("state/hour.json"),
        serde_json::to_string(&ahead).expect("an hour"),
    )
    .expect("hour.json");
    assert_eq!(
        crate::hear::troubles::unkept(&ears.state, ears.at, None),
        None,
        "one dated ahead was carried"
    );
}

/// read's state of one session's turn begun at `enter` whose first call
/// failed at the provider and was tried again three minutes on.
pub(super) fn failed_at_the_provider(place: &Place, session: &str, enter: i64) {
    let turns = json!([{"offset": 0, "enter": enter, "delivered": enter,
        "calls": [{"start": enter + 500, "ms": 2000, "stop": "error"},
                  {"start": enter + 180_000, "ms": 3000, "stop": "done"}],
        "again": false, "correction": false, "status": false}]);
    let name = format!("2026-11-16T10-00-00-000Z_{session}.jsonl");
    let kept = json!({"reader": "r", "logs": {name: {"end": 0, "open": false, "turns": turns}}});
    fs::write(place.root.join("state/pi-logs.json"), kept.to_string()).expect("written");
}

/// A stall the model's provider caused is its owner's, whichever session
/// it hit: on 27 November two went to the sessions they stalled, and each
/// answered that it couldn't fix a provider.
#[test]
fn a_stall_the_provider_caused_goes_to_the_providers_holder_not_its_session() {
    for (hubs, to, why) in [
        (
            vec![Hub::new("provider", "HUB001", &["FIT002"])],
            "FIT002",
            "a hub holds the provider",
        ),
        (vec![], "ORCH01", "no hub holds the provider"),
    ] {
        let place = Place::new("hub-provider");
        place.routes();
        let said = [user("a", "2026-11-16T19:50:00.000Z", "make the bar green")];
        place.log("src", "s-live", Path::new("/home/j/src"), &said);
        failed_at_the_provider(&place, "s-live", 1_794_858_600_000);
        let asked = asked_in(&ears_with(&place, hubs), HELD, |_| Sent::Went);
        assert_eq!(
            owners_of(&asked, "the provider failing"),
            [to],
            "{why}: the provider's stall went to another than its owner: {asked:?}"
        );
    }
}
