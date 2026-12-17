//! A question of a session this machine only hears of: its row
//! among the cells that need him says where it is answered, and
//! Return there is the way to its cell, with no answers a level in.

use super::super::*;

#[test]
fn a_cell_whose_session_is_only_heard_of_says_where_it_is_answered_and_return_goes_to_it() {
    let mut opened = opened_in("echo ready; sleep 30", (80, 31));
    opened.until("ready");
    opened.press(KeyCode::Esc, KeyModifiers::NONE);
    let went = Instant::now();
    opened.finds();
    opened.press(KeyCode::Esc, KeyModifiers::NONE);
    opened.type_in("-j");
    opened.returns(went);
    let titled = opened.starting("Needs you  ");
    assert!(titled.ends_with("  1 of 1"), "one needs him: {titled}");
    // The mirror's session is one a link only told this node of:
    // it asks a question with answers, as any session's is listed.
    let ask = json!({"choices": [{"value": "yes", "label": "Yes"}], "raised": 2});
    let wants = json!({"kind": "question", "since": "2026-12-08T11:00:00.250Z",
        "said": "Run it now?", "asked": "Run it now?", "ask": ask});
    let session = json!({"key": "session:s2", "here": false, "wants": wants,
        "presence": {"relayedFrom": "kestrel"}});
    let listed = Told::Reach(Answered::Lines(Some(vec![session])));
    opened.window.hear(listed).expect("it hears");
    let row = opened.rested_on();
    let says = "needs your answer \u{b7} on kestrel";
    assert!(row.contains(says), "its row doesn't say where: {row}");
    // Return goes to its cell: no answer of it is picked from here.
    opened.asked();
    opened.returns(went + Duration::from_secs(2));
    assert_eq!(opened.asked(), ["look away", "join MIRROR"], "it went in");
    let told: Vec<Tell> = opened.lowered.try_iter().collect();
    assert_eq!(told, [], "its session was told an answer");
}
