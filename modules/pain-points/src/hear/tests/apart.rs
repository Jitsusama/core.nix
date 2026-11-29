//! Pains said in a cell kept apart from the keeper, as his own errands:
//! sent to that cell alone, tried as often as any other though hours
//! apart, given up when no one can take them, and never the keeper's nor the misses ledger's.

use super::*;

mod unread;

/// A place whose routes keep ABC123 apart, with `said` in its session.
fn apart_place(name: &str, said: &[String]) -> Place {
    let place = Place::new(name);
    routed(&place, r#""apart":["abc123"]"#);
    place.log("src", "s-live", Path::new("/home/j/src"), said);
    place
}

/// A run at `place` over `cells`, each send to ABC123 going when `went`
/// and every other going, with what was sent to whom.
fn run(place: &Place, cells: &str, went: bool) -> (Hour, Vec<(String, String)>) {
    run_at(place, cells, went, AT)
}

/// A run as [`run`] does, at `at`.
fn run_at(place: &Place, cells: &str, went: bool, at: i64) -> (Hour, Vec<(String, String)>) {
    let mut sent = Vec::new();
    let ears = Ears { at, ..place.ears() };
    let hour = hear(&ears, cells, &mut |to, text| {
        sent.push((to.to_owned(), text.to_owned()));
        to != "ABC123" || went
    })
    .expect("a run");
    (hour, sent)
}

/// Whether the hour says pains were given up on.
fn given_up(hour: &Hour) -> bool {
    hour.troubles.iter().any(|t| t.contains("gave up"))
}

#[test]
fn a_pain_hours_old_in_a_cell_kept_apart_still_goes_to_its_owner_alone() {
    let said = [user("old", "2026-11-16T15:00:00.000Z", "no, that's broken")];
    let place = apart_place("stale-apart", &said);
    let (hour, sent) = run(&place, CELLS, false);
    assert!(
        sent.len() == 1 && sent[0].0 == "ABC123",
        "a stale pain kept apart went past its owner as its send failed: {sent:?}"
    );
    let heard = place.heard();
    assert!(
        heard.len() == 1
            && heard[0].tries == 1
            && heard[0].routed_at.is_none()
            && heard[0].to.is_none(),
        "a failed send to its owner wasn't kept to be tried again: {heard:?}"
    );
    assert!(
        !given_up(&hour),
        "a pain still being tried was given up: {hour:?}"
    );
    // Five hours old, its hour left is cut in three for its two tries left.
    let (_, sent) = run(&place, CELLS, true);
    assert!(
        sent.is_empty(),
        "a pain kept apart was tried again in the run after a failed send: {sent:?}"
    );
    let (_, sent) = run_at(&place, CELLS, true, AT + HOUR_MS / 2);
    assert!(
        sent.iter()
            .any(|(to, text)| to == "ABC123" && text.contains("broken"))
            && !sent.iter().any(|(to, _)| to == "ORCH01"),
        "a stale pain kept apart went to nobody, or to the keeper: {sent:?}"
    );
    assert!(
        place.heard().iter().all(|h| h.routed_at.is_some()),
        "the stale pain wasn't marked sent: {:?}",
        place.heard()
    );
    assert_eq!(
        fs::read_to_string(place.root.join("misses.jsonl")).unwrap_or_default(),
        "",
        "a pain sent to a cell kept apart was written into the misses ledger"
    );
}

#[test]
fn a_pain_in_a_cell_kept_apart_is_never_the_keepers_carried_though_a_ledger_quotes_it() {
    let said = [user(
        "e1",
        "2026-11-16T19:30:00.000Z",
        "the budget sheet is broken again",
    )];
    let place = apart_place("quoted-apart", &said);
    fs::write(
        place.root.join("asks.jsonl"),
        r#"{"at":"x","words":"the budget sheet is broken again","owner":"Y"}"#,
    )
    .expect("a ledger");
    let (_, sent) = run(&place, CELLS, true);
    assert!(
        place.heard().iter().all(|h| !h.carried),
        "a pain kept apart was read as carried by another's ledger line"
    );
    assert!(
        sent.iter()
            .any(|(to, text)| to == "ABC123" && text.contains("budget")),
        "a pain kept apart that a ledger quotes wasn't sent to its own cell: {sent:?}"
    );
}

#[test]
fn a_pain_in_a_cell_kept_apart_is_tried_three_times_hours_apart_then_given_up_never_the_keepers() {
    let said = [user(
        "e1",
        "2026-11-16T19:30:00.000Z",
        "no, that's broken again",
    )];
    let place = apart_place("tries-apart", &said);
    // A node failing every run, as one stalled through a switch, spends
    // one try, not all three (#6842's round, F110). What's left of the
    // pain's `APART_MS` from each try is cut into one share more than the
    // tries left, so on a five-minute timer they land at the run, 1h50m
    // on and 3h40m on, and it's given up once the third is spent (F133,
    // F136, F143, F150).
    let five_minutes = 5 * 60_000;
    let mut tried_at = Vec::new();
    let mut first_given_up = None;
    let mut at = AT;
    while at <= AT + APART_MS {
        let (hour, sent) = run_at(&place, CELLS, false, at);
        assert!(
            !sent.iter().any(|(to, _)| to == "ORCH01"),
            "the keeper was sent a pain kept apart at {at}: {sent:?}"
        );
        tried_at.extend(sent.iter().map(|_| (at - AT) / 60_000));
        if given_up(&hour) {
            first_given_up.get_or_insert((at - AT) / 60_000);
        }
        at += five_minutes;
    }
    assert_eq!(
        tried_at,
        [0, 110, 220],
        "its owner wasn't asked at the run, 110 and 220 minutes on"
    );
    assert_eq!(
        first_given_up,
        Some(220),
        "it wasn't first said given up as its third try was spent"
    );
}

/// How many times a run every five minutes from `from` to `until` asked
/// ABC123, each send failing, and whether any run said it gave up.
fn tried_every_five_minutes(place: &Place, from: i64, until: i64) -> (usize, bool) {
    let five_minutes = 5 * 60_000;
    let mut asked = 0;
    let mut gave_up = false;
    let mut at = from;
    while at <= until {
        let (hour, sent) = run_at(place, CELLS, false, at);
        asked += sent.iter().filter(|(to, _)| to == "ABC123").count();
        gave_up |= given_up(&hour);
        at += five_minutes;
    }
    (asked, gave_up)
}

/// A first try made late leaves its last inside its time, never on the
/// edge a five-minute timer steps past (#6842's round, F115).
#[test]
fn a_pain_in_a_cell_kept_apart_first_tried_late_still_gets_its_three_tries() {
    let said = [user(
        "e1",
        "2026-11-16T19:30:00.000Z",
        "no, that's broken again",
    )];
    let place = apart_place("late-tries-apart", &said);
    let first = AT + 4 * HOUR_MS + 2 * 60_000;
    let (asked, gave_up) = tried_every_five_minutes(&place, first, AT + APART_MS);
    assert_eq!(
        asked, 3,
        "a pain kept apart first tried late was asked {asked} times in its time, not 3"
    );
    assert!(gave_up, "its tries spent, it was never said given up");
}

/// A stall is sent only while fresh, so its tries are spread over that,
/// never held past it after one failed send (#6842's round, F116).
#[test]
fn a_stall_in_a_cell_kept_apart_gets_its_three_tries_while_fresh() {
    let place = apart_place("stall-tries-apart", &[]);
    // Ten minutes before the run, and a three-minute wait.
    timed(&place, "s-live", AT - 600_000, 180_000);
    let (asked, gave_up) = tried_every_five_minutes(&place, AT, AT + FRESH_MS);
    assert!(
        place.heard().iter().any(stalled::is),
        "the stall wasn't heard at all, so this case proves nothing"
    );
    assert_eq!(
        asked, 3,
        "a stall kept apart was asked {asked} times while fresh, not 3"
    );
    assert!(gave_up, "its tries spent, it was never said given up");
    let (hour, _) = run_at(&place, CELLS, false, AT + FRESH_MS);
    assert!(
        hour.troubles.iter().any(|t| t.contains("node never took"))
            && !hour.troubles.iter().any(|t| t.contains("no live cell")),
        "a stall whose tries were spent wasn't said as the node refusing alone: {hour:?}"
    );
}

#[test]
fn a_pain_sent_to_a_cell_kept_apart_with_no_line_leaves_at_a_fortnight_though_open() {
    let said = [user(
        "e1",
        "2026-11-16T19:30:00.000Z",
        "no, that's broken again",
    )];
    let place = apart_place("kept-apart", &said);
    let (_, sent) = run(&place, CELLS, true);
    assert_eq!(sent.len(), 1, "its own cell wasn't sent it: {sent:?}");
    // No ledger carries it and its fix may never be core's, so only its
    // age lets it go (#6842's round, F102).
    let (hour, _) = run_at(&place, CELLS, true, AT + heard::KEPT_MS + DAY_MS);
    assert!(
        place.heard().is_empty(),
        "a pain kept apart was kept past a fortnight: {:?}",
        place.heard()
    );
    assert_eq!(
        (hour.open, hour.lost, hour.taken),
        (0, 0, 0),
        "the card still counted a pain kept apart past a fortnight: {hour:?}"
    );
}

#[test]
fn a_pain_in_a_cell_kept_apart_that_ended_goes_to_no_one_and_is_given_up_once_old() {
    let ended = r#"{"Ok":{"Sessions":[
        {"id":"s-live","address":"ABC123","state":"ended"},
        {"id":"s-void","address":"VOID01","state":"idle"}]}}"#;
    let said = [user(
        "e1",
        "2026-11-16T19:30:00.000Z",
        "no, that's broken again",
    )];
    let place = apart_place("ended-apart", &said);
    let (hour, sent) = run(&place, ended, true);
    assert!(
        sent.is_empty(),
        "a pain said in a cell kept apart went elsewhere once its session ended: {sent:?}"
    );
    assert!(!given_up(&hour), "a fresh pain was given up: {hour:?}");
    // Past a stall's time, inside its own: not given up yet, as its cell
    // may come back within `APART_MS` (#6842's round, F71).
    let (hour, _) = run_at(&place, ended, true, AT + 3 * HOUR_MS);
    assert!(
        !given_up(&hour),
        "an ended cell's pain was given up three hours on, inside its time: {hour:?}"
    );
    let later = Ears {
        at: AT + APART_MS,
        ..place.ears()
    };
    let mut sent: Vec<String> = Vec::new();
    let hour = hear(&later, ended, &mut |to, _| {
        sent.push(to.to_owned());
        true
    })
    .expect("a later run");
    assert!(
        sent.is_empty() && given_up(&hour),
        "an ended cell's pain past its time went somewhere, or wasn't given up: {sent:?} {hour:?}"
    );
    // Said as no cell to take it, which wants nothing done, never as the
    // node refusing sends, which does (#6842's round, F156).
    assert!(
        hour.troubles.iter().any(|t| t.contains("no live cell"))
            && !hour.troubles.iter().any(|t| t.contains("node never took")),
        "an ended cell's pain given up wasn't said as no cell to take it alone: {hour:?}"
    );
    // Said for an hour, not failing the unit all day over a pain nobody
    // can take (#6842's round, F75).
    let after = Ears {
        at: AT + APART_MS + 3_600_000,
        ..place.ears()
    };
    let hour = hear(&after, ended, &mut |_, _| true).expect("a run after");
    assert!(
        !given_up(&hour),
        "a pain given up an hour ago was still said given up: {hour:?}"
    );
}

#[test]
fn a_cell_no_longer_kept_apart_has_its_pains_ledgered_as_before() {
    // The mark outlives neither routes that keep nothing apart nor routes
    // that keep only another cell apart (#6842's rounds, F63, F81, F98).
    for (now, why) in [
        (r#""apart":[]"#, "kept nothing apart"),
        (r#""apart":["def456"]"#, "kept only another cell apart"),
    ] {
        let said = [user("e1", "2026-11-16T19:50:00.000Z", "no, that's broken")];
        let place = apart_place("no-longer-apart", &said);
        run(&place, CELLS, true);
        assert!(
            place.heard().iter().all(|h| h.apart_at.is_some()),
            "the pain wasn't marked kept apart, so this case proves nothing"
        );
        routed(&place, now);
        let (hour, _) = run(&place, CELLS, true);
        // The run that lets them out says so, as what it ledgers can't be
        // taken back (#6842's round, F155).
        assert!(
            hour.troubles
                .iter()
                .any(|t| t.contains("1 pains of ABC123 are kept apart no more")),
            "the run that let a cell's pains out of apart didn't say so, once the routes {why}: \
             {hour:?}"
        );
        let (hour, _) = run(&place, CELLS, true);
        assert!(
            !hour
                .troubles
                .iter()
                .any(|t| t.contains("kept apart no more")),
            "a run after said again what the one before let out: {hour:?}"
        );
        assert!(
            fs::read_to_string(place.root.join("misses.jsonl"))
                .unwrap_or_default()
                .contains("broken"),
            "a pain marked kept apart stayed out of the misses ledger once the routes {why}"
        );
        // Its miss open, it's kept past a fortnight as any other's is,
        // not let go as one kept apart (#6842's round, F117).
        run_at(&place, CELLS, true, AT + heard::KEPT_MS + DAY_MS);
        assert!(
            place.heard().iter().any(|h| h.is_miss() && !h.closed()),
            "an open miss was let go at a fortnight though the routes {why}: {:?}",
            place.heard()
        );
    }
}

/// A misses ledger whose folder isn't there gives no answer, as one that
/// can't be read gives none, so no open miss kept apart is let go at a
/// fortnight for a line it may hold (#6842's round, F153).
#[test]
fn a_misses_ledger_whose_folder_is_gone_lets_no_miss_kept_apart_go() {
    let said = [user("e1", "2026-11-16T19:50:00.000Z", "no, that's broken")];
    let place = apart_place("ledger-folder-gone", &said);
    run(&place, CELLS, true);
    let first = place.heard();
    assert!(
        first.len() == 1 && first[0].routed_at.is_some() && first[0].apart_in.is_some(),
        "the pain wasn't sent and marked kept apart, so this case proves nothing: {first:?}"
    );
    let ears = Ears {
        at: AT + heard::KEPT_MS + DAY_MS,
        misses: place.root.join("gone/misses.jsonl"),
        ..place.ears()
    };
    // The run goes to its end, keeping what it heard, and says the ledger
    // it couldn't write as a trouble.
    let hour = hear(&ears, CELLS, &mut |_, _| true).expect("a run");
    assert!(
        hour.troubles
            .iter()
            .any(|t| t.contains("gone/misses.jsonl")),
        "the run never said its misses ledger's folder was gone: {hour:?}"
    );
    assert!(
        place.heard().iter().any(|h| h.is_miss() && !h.closed()),
        "an open miss kept apart was let go with its ledger's folder gone: {:?}",
        place.heard()
    );
}

/// An open miss whose line the ledger gained before its cell was kept
/// apart stays kept past a fortnight, so a landing still checks that
/// line; and one of a cell let out of apart while no run came stays kept
/// though its mark is still there (#6842's round, F131, F132, F142).
#[test]
fn an_open_miss_with_a_line_or_let_out_of_apart_is_kept_past_a_fortnight() {
    let said = [user("e1", "2026-11-16T19:50:00.000Z", "no, that's broken")];
    let place = apart_place("ledgered-then-apart", &said);
    routed(&place, r#""apart":[]"#);
    run(&place, CELLS, true);
    assert!(
        fs::read_to_string(place.root.join("misses.jsonl"))
            .unwrap_or_default()
            .contains("broken"),
        "the miss gained no line before its cell was kept apart, so this case proves nothing"
    );
    routed(&place, r#""apart":["abc123"]"#);
    run_at(&place, CELLS, true, AT + 600_000);
    assert!(
        place.heard().iter().all(|h| h.apart_at.is_some()),
        "the pain wasn't marked kept apart, so this case proves nothing"
    );
    run_at(&place, CELLS, true, AT + heard::KEPT_MS + DAY_MS);
    assert!(
        place.heard().iter().any(|h| h.is_miss() && !h.closed()),
        "an open miss with a line in the ledger was let go at a fortnight: {:?}",
        place.heard()
    );

    let place = apart_place("let-out-unheard", &said);
    run(&place, CELLS, true);
    routed(&place, r#""apart":[]"#);
    run_at(&place, CELLS, true, AT + heard::KEPT_MS + DAY_MS);
    assert!(
        place.heard().iter().any(|h| h.is_miss() && !h.closed()),
        "an open miss of a cell let out of apart was let go before its mark was: {:?}",
        place.heard()
    );
}

/// A pain a ledger came to carry while no cell was kept apart is its own
/// cell's again once that cell is kept apart anew, never left carried by a
/// keeper it is kept from (#6842's round, F100).
#[test]
fn a_pain_carried_between_two_spells_apart_is_its_own_cells_again() {
    let place = carried_while_none_apart("apart-again");
    routed(&place, r#""apart":["abc123"]"#);
    let (_, sent) = run_at(&place, CELLS, true, AT + APART_TRY_GAP_MS);
    assert!(
        sent.iter()
            .any(|(to, text)| to == "ABC123" && text.contains("budget")),
        "a pain kept apart anew stayed carried and went to no one: {sent:?}"
    );
}

/// But one past the time its cell could be sent it stays carried, never
/// back on the card as open with nobody to send it to or close it
/// (#6842's round, F119).
#[test]
fn a_pain_carried_between_two_spells_apart_past_its_time_stays_carried() {
    let place = carried_while_none_apart("apart-again-late");
    routed(&place, r#""apart":["abc123"]"#);
    let (hour, sent) = run_at(&place, CELLS, true, AT + APART_MS);
    assert!(
        sent.is_empty() && hour.open == 0 && place.heard().iter().all(|h| h.carried),
        "a pain past its time was put back on the card when its cell was kept apart anew: \
         {sent:?} {hour:?}"
    );
}

/// A place whose pain in ABC123's session, unsent, a ledger came to carry
/// while the routes kept no cell apart.
fn carried_while_none_apart(name: &str) -> Place {
    let said = [user(
        "e1",
        "2026-11-16T19:30:00.000Z",
        "the budget sheet is broken again",
    )];
    let place = apart_place(name, &said);
    run(&place, CELLS, false);
    routed(&place, r#""apart":[]"#);
    fs::write(
        place.root.join("asks.jsonl"),
        r#"{"at":"x","words":"the budget sheet is broken again","owner":"Y"}"#,
    )
    .expect("a ledger");
    run(&place, CELLS, false);
    assert!(
        place
            .heard()
            .iter()
            .all(|h| h.carried && h.apart_at.is_none()),
        "the pain wasn't carried, its mark gone, while no cell was kept apart, so this case \
         proves nothing: {:?}",
        place.heard()
    );
    place
}

#[test]
fn a_pain_marked_apart_and_carried_on_into_another_cell_never_reaches_the_keeper() {
    // Carried on into a live session, it is that session's, as the work
    // is; into one since ended, it is no one's to be sent to, and never
    // late for the keeper (#6842's round, F87, F88).
    for (state, owners) in [("busy", vec!["DEF456"]), ("ended", vec![])] {
        let said = [user(
            "e1",
            "2026-11-16T19:30:00.000Z",
            "no, that's broken again",
        )];
        let place = apart_place("carried-on-apart", &said);
        let (_, sent) = run(&place, CELLS, false);
        assert!(
            sent.iter().any(|(to, _)| to == "ABC123"),
            "the pain wasn't tried at its own cell, so this case proves nothing: {sent:?}"
        );
        // Carried on into a session of a cell the routes don't keep apart.
        place.log_from("11", "src", "s-next", Path::new("/home/j/src"), &said);
        let cells = format!(
            r#"{{"Ok":{{"Sessions":[
            {{"id":"s-live","address":"ABC123","state":"ended"}},
            {{"id":"s-next","address":"DEF456","state":"{state}"}},
            {{"id":"s-void","address":"VOID01","state":"idle"}}]}}}}"#
        );
        let mut sent = Vec::new();
        for later in [AT + 600_000, AT + 3 * 3_600_000] {
            let ears = Ears {
                at: later,
                ..place.ears()
            };
            hear(&ears, &cells, &mut |to, text| {
                sent.push((to.to_owned(), text.to_owned()));
                true
            })
            .expect("a run");
        }
        assert!(
            place.heard().iter().all(|h| h.session == "s-next"),
            "the pain wasn't carried on, so this case proves nothing: {:?}",
            place.heard()
        );
        let to: Vec<&str> = sent
            .iter()
            .filter(|(_, text)| text.contains("broken again"))
            .map(|(to, _)| to.as_str())
            .collect();
        assert_eq!(
            to, owners,
            "a pain found in a cell kept apart, carried on into a {state} cell, went \
             elsewhere than its owner: {sent:?}"
        );
    }
}

#[test]
fn a_pain_in_a_cell_kept_apart_past_its_time_is_given_up_unsent() {
    let said = [user("old", "2026-11-16T11:00:00.000Z", "no, that's broken")];
    let place = apart_place("old-apart", &said);
    let (hour, sent) = run(&place, CELLS, true);
    assert!(
        sent.is_empty(),
        "a pain nine hours old went to a cell kept apart: {sent:?}"
    );
    assert!(
        given_up(&hour),
        "a pain no one will be sent wasn't said as given up: {hour:?}"
    );
}

/// Listings that don't name the session a pain was said in: a node that
/// blinked and named no cells, and one that named others but not it yet.
const UNPLACED: [(&str, &str); 2] = [
    ("", "named no cells"),
    (
        r#"{"Ok":{"Sessions":[{"id":"s-void","address":"VOID01","state":"idle"}]}}"#,
        "named other cells but not its session",
    ),
];

#[test]
fn a_session_never_named_is_held_while_no_cells_are_named_then_carried_once_others_are() {
    let (none, _) = UNPLACED[0];
    let (others, _) = UNPLACED[1];
    // Half an hour before the run, past the wait for a blink.
    let said = [user(
        "e1",
        "2026-11-16T19:30:00.000Z",
        "the budget sheet is broken again",
    )];
    let place = apart_place("never-named", &said);
    fs::write(
        place.root.join("asks.jsonl"),
        r#"{"at":"x","words":"the budget sheet is broken again","owner":"Y"}"#,
    )
    .expect("a ledger");
    // A blink that began after the pain was said tells nothing of its
    // session, however old the pain (#6842's round, F50).
    run(&place, none, true);
    assert!(
        place.heard().iter().all(|h| !h.carried),
        "a run whose node named no cells judged a pain half an hour old carried: {:?}",
        place.heard()
    );
    run(&place, others, true);
    assert!(
        place.heard().iter().any(|h| h.carried),
        "a pain half an hour old, said where the node named other cells but not its \
         session, wasn't carried by the ledger line quoting it: {:?}",
        place.heard()
    );
    // Named at last as a cell kept apart, its pain is its own cell's
    // again, not lost as carried (#6842's round, F74, F79).
    let (_, sent) = run(&place, CELLS, true);
    assert!(
        sent.iter()
            .any(|(to, text)| to == "ABC123" && text.contains("budget")),
        "a pain carried before its cell was found kept apart wasn't sent to it: {sent:?}"
    );
    // The line the run judging it as before wrote under the carrying
    // line's owner stays, so a landing still checks it: the cost of
    // judging a session no listing names past a blink as before cells
    // were kept apart, pinned so a change to it shows (#6842's round,
    // F86, F90).
    let misses = fs::read_to_string(place.root.join("misses.jsonl")).unwrap_or_default();
    let lines: Vec<Value> = misses
        .lines()
        .map(|line| serde_json::from_str(line).expect("a misses line"))
        .filter(|line: &Value| line["pain"] == "s-live/e1")
        .collect();
    assert!(
        lines.len() == 1 && lines[0]["owner"] == "Y",
        "the misses ledger didn't keep the one line written while the pain was carried: \
         {misses}"
    );
}

#[test]
fn a_run_not_naming_its_session_writes_no_pain_sent_to_a_cell_kept_apart() {
    for (n, (cells, how)) in UNPLACED.iter().enumerate() {
        // Ten minutes before the run, inside the wait for a blink.
        let said = [user("e1", "2026-11-16T19:50:00.000Z", "no, that's broken")];
        let place = apart_place(&format!("blink-after-apart-{n}"), &said);
        let (_, sent) = run(&place, CELLS, true);
        assert!(
            sent.iter().any(|(to, _)| to == "ABC123"),
            "the pain wasn't sent to its cell, so this case proves nothing: {sent:?}"
        );
        run(&place, cells, true);
        assert_eq!(
            fs::read_to_string(place.root.join("misses.jsonl")).unwrap_or_default(),
            "",
            "a run whose node {how} wrote a pain sent to a cell kept apart into the misses \
             ledger"
        );
    }
}

/// A pain first heard inside a blink, its session unnamed, is held then
/// and judged as before once the blink is past: carried by the line
/// quoting it, which the misses ledger then gains (#6842's round, F51,
/// F58).
#[test]
fn a_pain_held_through_a_blink_is_judged_as_before_once_the_blink_is_past() {
    let words = "the budget sheet is broken again";
    let place = apart_place(
        "held-then-judged",
        &[user("e1", "2026-11-16T19:50:00.000Z", words)],
    );
    fs::write(
        place.root.join("asks.jsonl"),
        format!(r#"{{"at":"x","words":"{words}","owner":"Y"}}"#),
    )
    .expect("a ledger");
    let (others, _) = UNPLACED[1];
    run(&place, others, true);
    assert!(
        place.heard().iter().all(|h| !h.carried),
        "a pain ten minutes old was carried inside the blink: {:?}",
        place.heard()
    );
    run_at(&place, others, true, AT + 20 * 60_000);
    let heard = place.heard();
    assert!(
        heard.len() == 1 && heard[0].carried,
        "a pain held through a blink wasn't carried once it was past: {heard:?}"
    );
    assert!(
        fs::read_to_string(place.root.join("misses.jsonl"))
            .unwrap_or_default()
            .contains(r#""owner":"Y""#),
        "a pain held through a blink gained no misses line under its carrying owner"
    );
}

/// A pain marked apart and never sent, its session named no more past a
/// blink, is kept apart by its mark alone: no ledger carries it and the
/// misses ledger gains no line of it (#6842's round, F61, F67).
#[test]
fn a_pain_marked_apart_unsent_is_kept_apart_by_its_mark_once_its_session_goes_unnamed() {
    let words = "the budget sheet is broken again";
    let place = apart_place(
        "marked-unsent-unnamed",
        &[user("e1", "2026-11-16T19:50:00.000Z", words)],
    );
    run(&place, CELLS, false);
    let heard = place.heard();
    assert!(
        heard.len() == 1
            && heard[0].apart_in.as_deref() == Some("ABC123")
            && heard[0].routed_at.is_none(),
        "the pain wasn't marked apart and left unsent, so this case proves nothing: {heard:?}"
    );
    fs::write(
        place.root.join("asks.jsonl"),
        format!(r#"{{"at":"x","words":"{words}","owner":"Y"}}"#),
    )
    .expect("a ledger");
    let (others, _) = UNPLACED[1];
    run_at(&place, others, true, AT + 30 * 60_000);
    let heard = place.heard();
    assert!(
        heard.len() == 1 && !heard[0].carried,
        "a ledger carried a pain kept apart by its mark alone: {heard:?}"
    );
    assert_eq!(
        fs::read_to_string(place.root.join("misses.jsonl")).unwrap_or_default(),
        "",
        "a pain kept apart by its mark alone was written into the misses ledger"
    );
}

#[test]
fn a_run_not_naming_its_session_leaves_a_pain_kept_apart_its_own_cells() {
    for (n, (cells, how)) in UNPLACED.iter().enumerate() {
        // Ten minutes before the run, inside the wait for a blink.
        let said = [user(
            "e1",
            "2026-11-16T19:50:00.000Z",
            "the budget sheet is broken again",
        )];
        let place = apart_place(&format!("blink-before-apart-{n}"), &said);
        fs::write(
            place.root.join("asks.jsonl"),
            r#"{"at":"x","words":"the budget sheet is broken again","owner":"Y"}"#,
        )
        .expect("a ledger");
        // Twice, so the second judges a pain already kept, not one new.
        run(&place, cells, true);
        run(&place, cells, true);
        assert!(
            place.heard().iter().all(|h| !h.carried),
            "a run whose node {how} marked a pain kept apart carried by another's ledger line"
        );
        let (_, sent) = run(&place, CELLS, true);
        assert!(
            place.heard().iter().all(|h| !h.carried),
            "a pain kept apart heard while its node {how} was carried once it named it"
        );
        assert!(
            sent.iter()
                .any(|(to, text)| to == "ABC123" && text.contains("budget")),
            "a pain kept apart heard while its node {how} wasn't sent to its own cell \
             after: {sent:?}"
        );
        assert_eq!(
            fs::read_to_string(place.root.join("misses.jsonl")).unwrap_or_default(),
            "",
            "a pain kept apart heard while its node {how} was written into the misses ledger"
        );
    }
}

/// A provider's stall goes by its subject, but one in a cell kept apart
/// stays that cell's, so nothing of an errand kept apart reaches a hub.
#[test]
fn a_stall_the_provider_caused_in_a_cell_kept_apart_stays_its_own() {
    let said = [user("a", "2026-11-16T19:50:00.000Z", "make the bar green")];
    let place = apart_place("provider-apart", &said);
    super::hubs::failed_at_the_provider(&place, "s-live", AT - 600_000);
    let (_, sent) = run(&place, CELLS, true);
    assert!(
        place.heard().iter().any(route::the_providers),
        "no provider stall was heard, so this case proves nothing"
    );
    assert!(
        sent.iter()
            .any(|(to, text)| to == "ABC123" && text.contains("the provider failing"))
            && sent.iter().all(|(to, _)| to == "ABC123"),
        "a provider's stall in a cell kept apart left it, or went nowhere: {sent:?}"
    );
}

#[test]
fn a_stall_hours_old_in_a_cell_kept_apart_goes_to_no_one() {
    let said = [user("a", "2026-11-16T17:00:00.000Z", "make the bar green")];
    let place = apart_place("stall-apart", &said);
    // 17:00 UTC, three hours before the run, and a three-minute wait.
    timed(&place, "s-live", AT - 3 * 3_600_000, 180_000);
    let (hour, sent) = run(&place, CELLS, true);
    assert!(
        place.heard().iter().any(stalled::is),
        "the stall wasn't heard at all, so this case proves nothing"
    );
    assert!(
        sent.is_empty(),
        "a stall three hours old was sent to a cell kept apart: {sent:?}"
    );
    assert!(
        !given_up(&hour),
        "a stall heard late was given up, though no one carries one: {hour:?}"
    );
}
