//! A to-do a session waits on him for: a row among the looks, with
//! the cell it waits for and that it is done a level in.

use super::super::*;

/// What the node lists of the mirror's session, of the quest
/// QEST-1, which holds the to-dos named `held`: one to-do, to sign
/// in, at its third saying.
fn mirror_holds(held: &[&str]) -> Told {
    mirror_says(held, 3)
}

/// The same, the to-do at its `said`th saying.
fn mirror_says(held: &[&str], said: u64) -> Told {
    let item = json!({"quest": "QEST-1", "id": "sign-in", "said": said, "done": "person",
        "title": "Sign in to the registry", "why": "The push waits on your key.",
        "ready": true, "raisedAt": "2026-12-08T11:30:00.000Z"});
    let presence = json!({"quest": "QEST-1", "toDos": [item], "toDosHeld": held});
    let session = json!({"key": "session:s2", "state": "working", "presence": presence});
    Told::Reach(Answered::Lines(Some(vec![session])))
}

/// A window with its looks listed, the mirror's session saying
/// that to-do and holding it still.
fn lists_the_to_do() -> Opened {
    let mut opened = opened_in("echo ready; sleep 30", (80, 31));
    opened.until("ready");
    opened.press(KeyCode::Esc, KeyModifiers::NONE);
    runs(&mut opened, "Looks");
    let listed = mirror_holds(&["QEST-1:sign-in"]);
    opened.window.hear(listed).expect("it hears");
    opened
}

#[test]
fn a_to_do_is_listed_among_the_looks_and_done_a_level_in_tells_its_session() {
    let mut opened = lists_the_to_do();
    let row = opened.rested_on();
    assert!(
        row.contains("To do: Sign in to the registry"),
        "its row: {row}"
    );
    // Return goes a level in: the cell it waits for first, so a
    // Return pressed twice settles nothing, and Done under it.
    let went = Instant::now() + Duration::from_secs(2);
    opened.returns(went);
    let titled = opened.starting("To do: Sign in to the registry");
    assert!(
        titled.ends_with("  2 of 2"),
        "titled by the to-do: {titled}"
    );
    assert_eq!(opened.rested_on(), "Go to its cell");
    opened.type_in("j");
    assert_eq!(opened.rested_on(), "Done");
    opened.returns(went + Duration::from_secs(2));
    // Its session is told as his launcher tells one: the to-do by
    // its quest and its id, at the saying he read.
    let done = Tell {
        answer: answer::Answer {
            address: "MIRROR".to_owned(),
            names: answer::Names::Want("to-do:QEST-1:sign-in".to_owned()),
            raised: Some(3),
            picked: Some(Box::new(answer::Pick::Choice {
                value: "done".to_owned(),
                label: "Done".to_owned(),
            })),
        },
        by: "The Mirror Builds".to_owned(),
    };
    let told: Vec<Tell> = opened.lowered.try_iter().collect();
    assert_eq!(told, [done]);
    let telling = "telling The Mirror Builds you picked \"Done\"";
    assert_eq!(under(&opened), telling);
}

/// Goes a level in to the to-do listed and says it is done, by
/// keys pressed `after` seconds from now and two on: its session's
/// thread is handed the word.
fn says_it_is_done(opened: &mut Opened, after: u64) {
    let went = Instant::now() + Duration::from_secs(after);
    opened.returns(went);
    opened.type_in("j");
    opened.returns(went + Duration::from_secs(2));
    assert_eq!(opened.lowered.try_iter().count(), 1, "its session is told");
}

/// Whether the to-do is a row of the list that floats.
fn is_listed(opened: &Opened) -> bool {
    let rows = opened.rows();
    rows.iter().any(|row| row.contains("To do: Sign in"))
}

#[test]
fn a_to_do_he_said_is_done_is_listed_no_more_unless_its_session_says_it_a_minute_on() {
    let mut opened = lists_the_to_do();
    says_it_is_done(&mut opened, 2);
    assert!(!is_listed(&opened), "listed still: {:#?}", opened.rows());
    // Its session may be that long in taking his word, the node
    // listing the to-do all the while.
    opened.window.clock = || NOW + 59;
    let held = || mirror_holds(&["QEST-1:sign-in"]);
    opened.window.hear(held()).expect("it hears");
    assert!(!is_listed(&opened), "his again too soon");
    // One listed still a minute on had a word that reached nobody.
    opened.window.clock = || NOW + 60;
    opened.window.hear(held()).expect("it hears");
    assert!(is_listed(&opened), "gone for good: {:#?}", opened.rows());
}

/// Whether a row says he said the to-do is done and nothing has
/// become of that.
fn says_untaken(opened: &Opened) -> bool {
    let rows = opened.rows();
    rows.iter().any(|row| row.contains("Said Done"))
}

#[test]
fn a_to_do_back_a_minute_on_with_his_done_untaken_says_so_and_the_journal_is_told_once() {
    let mut opened = lists_the_to_do();
    let (heard, journal, folder) = journal::tests::listening("to-do-back");
    opened.window.journal = journal;
    // What the journal was told of to-dos back since it was asked.
    let backs = || -> Vec<String> {
        let entries = std::iter::from_fn(|| journal::tests::next(&heard));
        let back = |entry: &String| entry.contains("\nPORTAL_TODO_BACK=untaken\n");
        entries.filter(back).collect()
    };
    assert!(!says_untaken(&opened), "said of one he never pressed");
    says_it_is_done(&mut opened, 2);
    // Its session neither takes his word nor turns it back, and
    // the node lists the to-do still a minute on.
    opened.window.clock = || NOW + 60;
    let held = || mirror_holds(&["QEST-1:sign-in"]);
    opened.window.hear(held()).expect("it hears");
    let rows = opened.rows();
    assert!(is_listed(&opened), "gone for good: {rows:#?}");
    assert!(says_untaken(&opened), "back as never pressed: {rows:#?}");
    let untaken = "its session has not taken it yet";
    let says = rows.iter().any(|row| row.contains(untaken));
    assert!(says, "it doesn't say what became of it: {rows:#?}");
    let told = backs();
    assert_eq!(told.len(), 1, "the journal heard {told:#?}");
    let on = told[0].contains("\nPORTAL_TODO_SECONDS=60\n");
    assert!(on, "how long on: {told:#?}");
    // Listed again as the node says it again, it is told of no more.
    opened.window.hear(held()).expect("it hears");
    assert!(says_untaken(&opened), "said once and no more");
    assert_eq!(backs(), [""; 0], "told of a second time");
    journal::tests::gone(&folder);
}

#[test]
fn a_to_do_its_session_says_anew_inside_the_minute_is_his_at_once_and_no_done_of_his() {
    let mut opened = lists_the_to_do();
    says_it_is_done(&mut opened, 2);
    assert!(!is_listed(&opened), "listed still: {:#?}", opened.rows());
    // Its fourth saying is another than the third he said is done.
    opened.window.clock = || NOW + 10;
    let anew = mirror_says(&["QEST-1:sign-in"], 4);
    opened.window.hear(anew).expect("it hears");
    assert!(is_listed(&opened), "kept from him: {:#?}", opened.rows());
    assert!(!says_untaken(&opened), "a Done he never said of it");
}

#[test]
fn a_done_the_node_didn_t_take_lists_its_to_do_as_one_whose_done_was_never_said() {
    let mut opened = lists_the_to_do();
    says_it_is_done(&mut opened, 2);
    let lowered = answer::Lowered {
        by: "The Mirror Builds".to_owned(),
        went: Err("the node is gone".to_owned()),
        picked: Some("Done".to_owned()),
    };
    let handed = Pointed::Done(lowered, "to-do:QEST-1:sign-in".to_owned());
    opened.window.hear(Told::Opened(handed)).expect("it hears");
    // The line says it went nowhere: his Done reached no session
    // to take it or not, and the to-do is his as the node next
    // lists it.
    let held = mirror_holds(&["QEST-1:sign-in"]);
    opened.window.hear(held).expect("it hears");
    assert!(is_listed(&opened), "his word is lost");
    assert!(!says_untaken(&opened), "untaken: {:#?}", opened.rows());
}

/// Hears the node hand his Done on with the talk `talk`, and then
/// say of that talk what its session `made` of it.
fn hears_what_became(opened: &mut Opened, talk: &str, made: (&str, Value)) {
    let lowered = answer::Lowered {
        by: "The Mirror Builds".to_owned(),
        went: Ok(talk.to_owned()),
        picked: Some("Done".to_owned()),
    };
    let handed = Pointed::Done(lowered, "to-do:QEST-1:sign-in".to_owned());
    opened.window.hear(Told::Opened(handed)).expect("it hears");
    assert!(!is_listed(opened), "listed while its session is told");
    let mut record = json!({"key": format!("said:{talk}"), "kind": "said", "id": talk,
        "address": "MIRROR", "act": "answer", "at": "2026-12-08T11:42:00Z"});
    record[made.0] = made.1;
    let heard = Told::Node(Heard::Said(json!({"changed": [record]})));
    opened.window.hear(heard).expect("it hears");
}

/// What a session says of a Done it turns back.
fn failed() -> (&'static str, Value) {
    let failed = json!({"at": "2026-12-08T11:42:09Z", "why": "the key isn't on the ring"});
    ("failed", failed)
}

#[test]
fn a_done_its_session_turned_back_lists_its_to_do_again_and_its_row_says_so() {
    let mut opened = lists_the_to_do();
    says_it_is_done(&mut opened, 2);
    // The node hands it on, and its session refuses it.
    hears_what_became(&mut opened, "t-9", failed());
    let said = "The Mirror Builds turned your Done back: the key isn't on the ring";
    notes(&opened, &[said]);
    // It is his again at once, and says what became of his word
    // over all else it says: when is as his machine reads it.
    let rows = opened.rows();
    assert!(is_listed(&opened), "his word is lost: {rows:#?}");
    let says = |words: &str| rows.iter().any(|row| row.contains(words));
    assert!(says("Turned Back: "), "its row doesn't say so: {rows:#?}");
    let why = "Its Session Said: the key isn't on the ring";
    assert!(says(why), "its row doesn't say why: {rows:#?}");
    assert!(!says("Said Done"), "untaken too: {rows:#?}");
}

#[test]
fn a_done_its_session_took_after_one_it_turned_back_is_said_turned_back_no_more() {
    let mut opened = lists_the_to_do();
    says_it_is_done(&mut opened, 2);
    hears_what_became(&mut opened, "t-8", failed());
    let turned = |opened: &Opened| {
        let rows = opened.rows();
        rows.iter().any(|row| row.contains("Turned Back"))
    };
    assert!(turned(&opened), "its row doesn't say so");
    // He says it again, and this time its session takes it.
    says_it_is_done(&mut opened, 8);
    hears_what_became(
        &mut opened,
        "t-9",
        ("answered", json!("2026-12-08T11:43:00Z")),
    );
    // The same to-do said again later is one never turned back.
    opened.window.clock = || NOW + 60;
    let held = mirror_holds(&["QEST-1:sign-in"]);
    opened.window.hear(held).expect("it hears");
    assert!(is_listed(&opened), "said again and not listed");
    assert!(!turned(&opened), "turned back still: {:#?}", opened.rows());
    assert!(!says_untaken(&opened), "a Done taken, said untaken");
}

#[test]
fn the_first_row_a_level_in_goes_to_the_cell_a_to_do_waits_for() {
    let mut opened = lists_the_to_do();
    let joined = |opened: &Opened| opened.asked().iter().any(|asked| asked.starts_with("join"));
    let went = Instant::now() + Duration::from_secs(2);
    opened.returns(went);
    assert_eq!(opened.rested_on(), "Go to its cell");
    assert!(!joined(&opened), "going a level in opened its cell");
    // The mirror's cell is opened, and its session is told nothing.
    opened.returns(went + Duration::from_secs(2));
    assert!(joined(&opened), "the cell it waits for wasn't opened");
    let told: Vec<Tell> = opened.lowered.try_iter().collect();
    assert_eq!(told, [], "going to its cell said it was done");
}

#[test]
fn done_on_a_to_do_its_session_holds_no_more_tells_nobody_and_says_it_is_gone() {
    let mut opened = lists_the_to_do();
    let went = Instant::now() + Duration::from_secs(2);
    opened.returns(went);
    // Its session settles it while he reads what it says.
    opened.window.hear(mirror_holds(&[])).expect("it hears");
    opened.type_in("j");
    opened.returns(went + Duration::from_secs(2));
    let told: Vec<Tell> = opened.lowered.try_iter().collect();
    assert_eq!(told, [], "a to-do that is gone was said done");
    assert_eq!(under(&opened), "that to-do is gone: nothing was sent");
}
