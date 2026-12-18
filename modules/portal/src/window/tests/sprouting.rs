//! New work started from the command line and its cell once the node holds it.

use std::os::unix::net::UnixDatagram;

use super::*;

/// What the window has asked of new work since this was last
/// read, each thing in a few words.
fn sprouts_asked(opened: &Opened) -> Vec<String> {
    let said = |asked| match asked {
        Sprouting::Start(new, from) => {
            let within = new.place.unwrap_or_default();
            format!("start [{}] in [{within}] from {}", new.words, from.address)
        }
        Sprouting::Find(started) => format!("find {}", started.held),
        Sprouting::Places(typed, back) => format!("places [{typed}] back {back}"),
        Sprouting::Fit(typed) => format!("fit [{typed}]"),
    };
    opened.sprouted.try_iter().map(said).collect()
}

/// Hears what became of work he said to start from the gate in
/// a zone that names none, asked in the reef in its place.
fn hears_taken(opened: &mut Opened, started: Result<Started, Vec<String>>) {
    let gate = cells::at(&opened.window.held, "GATE01").expect("it's held");
    let asked = Sprout {
        words: "mend it".to_owned(),
        place: Some(" //shore/strait/reef".to_owned()),
    };
    let took = Some("//strait/reef".to_owned());
    let heard = Told::Reach(Answered::Sprouted(Box::new(gate), asked, took, started));
    opened.window.hear(heard).expect("it hears");
}

/// Hears the node refuse the hinge's mending for want of a
/// repository to begin in, asked from the gate with `place`.
fn hears_unplaced(opened: &mut Opened, place: Option<&str>) {
    let gate = cells::at(&opened.window.held, "GATE01").expect("it's held");
    let asked = Sprout {
        words: "mend the gate's hinge".to_owned(),
        place: place.map(str::to_owned),
    };
    let why = UNPLACED.map(str::to_owned).to_vec();
    let heard = Told::Reach(Answered::Sprouted(Box::new(gate), asked, None, Err(why)));
    opened.window.hear(heard).expect("it hears");
}

/// What the line says of work with nowhere to begin though a
/// place was named for it.
const UNPLACED: [&str; 2] = [
    "not sprouted: it needs a repository to work in",
    "a //zone or ~/folder before the words names one",
];

#[test]
fn a_sprout_with_nowhere_to_begin_starts_with_no_repository_and_a_bang_asks_where() {
    let mut opened = opened_in("echo ready; sleep 30", (60, 15));
    opened.until("ready");
    opened.press(KeyCode::Esc, KeyModifiers::NONE);
    runs(&mut opened, "Sprout mend the gate's hinge");
    let unplaced = "start [mend the gate's hinge] in [] from GATE01";
    assert_eq!(sprouts_asked(&opened), [unplaced]);
    // The node has no repository to begin it in: it is asked
    // again with none, the line says so, and he is asked nothing.
    hears_unplaced(&mut opened, None);
    let unhoused = "start [mend the gate's hinge] in [none] from GATE01";
    assert_eq!(sprouts_asked(&opened), [unhoused]);
    let says = [
        "sprouting with no repository",
        "its cell opens once it's here",
    ];
    notes(&opened, &says);
    assert_eq!(opened.window.modes.mode, Mode::Normal);
    // A second on, that note gives way to the count, which says
    // the same.
    let tick = opened.window.awaited.ticks().expect("it's counted on");
    opened.window.hear(Told::Woke(tick)).expect("it hears");
    let counted = "sprouting with no repository \u{b7} 1 s \u{b7} mend the gate's hinge";
    assert_eq!(under(&opened), counted);
    // Refused again for want of one, it is said and asked no more.
    hears_unplaced(&mut opened, Some("none"));
    notes(&opened, &UNPLACED);
    assert_eq!(sprouts_asked(&opened), [""; 0], "asked a third time");
    // A `!` has the line ask where before the node is asked,
    // with a prompt of its own and the work beside it.
    runs(&mut opened, "Sprout! mend the gate's hinge");
    assert_eq!(sprouts_asked(&opened), [""; 0], "the node was asked first");
    assert_eq!(opened.window.modes.mode, Mode::Command(String::new()));
    assert!(!in_normal(&opened), "a place being typed reads as Normal");
    let asks = [
        "it needs a place: a zone as //PATH, or none",
        "for: mend the gate's hinge",
        "Esc leaves it",
    ];
    notes(&opened, &asks);
    opened.type_in("~/src/reef");
    let rows = opened.rows();
    assert_eq!(
        (parted(&rows[13]).0, rows[14].as_str()),
        ("CMD", "in: ~/src/reef"),
        "the line over the place typed: {rows:?}"
    );
    let fits = sprouts_asked(&opened).len();
    assert_eq!(fits, 10, "each letter asks what fits the place");
    // Return starts the same work there, and nothing was typed
    // twice.
    opened.press(KeyCode::Enter, KeyModifiers::NONE);
    let placed = "start [mend the gate's hinge] in [~/src/reef] from GATE01";
    assert_eq!(sprouts_asked(&opened), [placed]);
    notes(&opened, &["sprouting", "its cell opens once it's here"]);
    assert_eq!(opened.window.modes.mode, Mode::Normal);
    // The next command line is a command's again.
    opened.type_in(":");
    assert_eq!(opened.rows()[14], ":", "the row under the line after");
}

#[test]
fn tab_on_the_ask_finishes_the_place_from_those_the_node_lists() {
    let mut opened = opened_in("echo ready; sleep 30", (60, 15));
    opened.until("ready");
    opened.press(KeyCode::Esc, KeyModifiers::NONE);
    runs(&mut opened, "Sprout! mend the gate's hinge");
    opened.type_in("co");
    // Each letter asks for the places that fit the line, which
    // are listed over it as they come, none of them written.
    assert_eq!(sprouts_asked(&opened), ["fit [c]", "fit [co]"]);
    let places = ["~/src/core", "~/src/core.nix"].map(str::to_owned).to_vec();
    let fit = Answered::Fit("co".to_owned(), Ok(places.clone()));
    opened.window.hear(Told::Reach(fit)).expect("it hears");
    let rows = opened.rows();
    assert_eq!(rows[10..12], ["    ~/src/core", "    ~/src/core.nix"]);
    assert_eq!(rows[14], "in: co", "listing them wrote one");
    opened.press(KeyCode::Tab, KeyModifiers::NONE);
    assert_eq!(sprouts_asked(&opened), ["places [co] back false"]);
    // The places come from the thread that asked the node, and
    // the first is written on the line with which of them it is.
    let found = Answered::Places("co".to_owned(), false, Ok(places));
    opened.window.hear(Told::Reach(found)).expect("it hears");
    notes(&opened, &["1 of 2", "for: mend the gate's hinge"]);
    // They're listed over the line, their words over the place
    // typed, and the line still says what the place is for,
    // which nothing else on the window does.
    let rows = opened.rows();
    assert_eq!(rows[10..12], ["    ~/src/core", "    ~/src/core.nix"]);
    let said = "1 of 2 \u{b7} for: mend the gate's hinge";
    assert_eq!(at_right(&rows[13]), said, "the list took the note");
    opened.press(KeyCode::Tab, KeyModifiers::NONE);
    assert_eq!(opened.rows()[14], "in: ~/src/core.nix");
    assert_eq!(sprouts_asked(&opened), [""; 0], "it asked the node again");
    // Return starts the work in the one written.
    opened.press(KeyCode::Enter, KeyModifiers::NONE);
    let begun = "start [mend the gate's hinge] in [~/src/core.nix] from GATE01";
    assert_eq!(sprouts_asked(&opened), [begun]);
    // Places that come once the ask is over are nobody's.
    let late = Answered::Places(String::new(), false, Ok(vec!["//strait".to_owned()]));
    opened.window.hear(Told::Reach(late)).expect("it hears");
    assert_eq!(opened.window.modes.mode, Mode::Normal);
    notes(&opened, &["sprouting", "its cell opens once it's here"]);
}

#[test]
fn a_sprout_with_nowhere_to_begin_takes_no_line_of_his_whatever_his_hands_are_on() {
    let mut opened = opened_in("echo ready; sleep 30", (60, 15));
    opened.until("ready");
    opened.press(KeyCode::Esc, KeyModifiers::NONE);
    node_says(
        &mut opened,
        &[says("ROOMS1", "Rooms Link to Rooms", "moving")],
    );
    // A place he named that the node takes for none is his to
    // mend: asking again would ask what he already answered.
    hears_unplaced(&mut opened, Some("reef"));
    notes(&opened, &UNPLACED);
    assert_eq!(opened.window.modes.mode, Mode::Normal);
    // Any other refusal is said as the node said it.
    let refused = ["not sprouted", "kestrel is over its room"];
    hears_sprouted(&mut opened, Err(refused.map(str::to_owned).to_vec()));
    notes(&opened, &refused);
    assert_eq!(opened.window.modes.mode, Mode::Normal);
    // While another cell is being opened it is asked again with
    // no repository all the same, and the line is not taken.
    let unhoused = "start [mend the gate's hinge] in [none] from GATE01";
    runs(&mut opened, "e ROOMS1");
    hears_unplaced(&mut opened, None);
    assert_eq!(sprouts_asked(&opened), [unhoused]);
    assert_eq!(opened.window.modes.mode, Mode::Normal);
    asked_for_and_shown(&mut opened, "ROOMS1");
    // So it is while a command of his is half typed, which
    // stays his.
    opened.type_in(":ls");
    hears_unplaced(&mut opened, None);
    assert_eq!(opened.window.modes.mode, Mode::Command("ls".to_owned()));
    assert_eq!(opened.rows()[14], ":ls");
    // And once the keys are the cell's again.
    opened.press(KeyCode::Esc, KeyModifiers::NONE);
    opened.type_in("i");
    hears_unplaced(&mut opened, None);
    assert_eq!(opened.window.modes.mode, Mode::Cell);
    let asked = sprouts_asked(&opened);
    let from = "start [mend the gate's hinge] in [none] from ROOMS1";
    assert_eq!(asked, [from, from], "each was asked again");
}

#[test]
fn work_asked_in_another_zone_than_the_one_he_misnamed_says_both_first() {
    let mut opened = opened_in("echo ready; sleep 30", (60, 15));
    opened.until("ready");
    opened.press(KeyCode::Esc, KeyModifiers::NONE);
    // Started: which zone he named and which it was asked in
    // come before where it started.
    let took = "no zone is named //shore/strait/reef: asked in //strait/reef";
    hears_taken(&mut opened, Ok(started(Some("nearby"))));
    let says = [took, "sprouted on kestrel", "its cell opens once it's here"];
    notes(&opened, &says);
    // Refused: the same before the node's own words, since the
    // refusal is of the zone asked and not of the one he typed.
    hears_taken(&mut opened, Err(vec!["not sprouted".to_owned()]));
    notes(&opened, &[took, "not sprouted"]);
}

/// Hears which session the node says holds that start.
fn hears_held_by(opened: &mut Opened, session: Option<&str>) {
    let holder = session.map(str::to_owned);
    let heard = Told::Reach(Answered::Held(started(None), holder));
    opened.window.hear(heard).expect("it hears");
}

#[test]
fn sprout_starts_new_work_and_opens_its_cell_once_the_node_holds_it() {
    let mut opened = opened_in("echo ready; sleep 30", (60, 15));
    opened.until("ready");
    opened.press(KeyCode::Esc, KeyModifiers::NONE);
    runs(&mut opened, "Sprout ++in=reef mend the gate's hinge");
    // Each letter of the place the line names asks what fits
    // it, as the prompt's does, and Return starts the work.
    let start = "start [mend the gate's hinge] in [reef] from GATE01";
    let asked = ["fit [r]", "fit [re]", "fit [ree]", "fit [reef]", start];
    assert_eq!(sprouts_asked(&opened), asked);
    notes(&opened, &["sprouting", "its cell opens once it's here"]);
    assert_eq!(opened.window.modes.mode, Mode::Normal);
    // It started, and the node said the address its session is
    // present as: no hold is asked after, and nothing is opened
    // until the node holds that cell, whatever case it said.
    hears_sprouted(&mut opened, Ok(started(Some("nearby"))));
    notes(
        &opened,
        &["sprouted on kestrel", "its cell opens once it's here"],
    );
    node_says(
        &mut opened,
        &[says("ROOMS1", "Rooms Link to Rooms", "moving")],
    );
    assert_eq!(opened.asked(), [""; 0], "another cell came");
    // The node's cells moved and none is of that address: the
    // session that holds the start is asked after as well, once.
    assert_eq!(sprouts_asked(&opened), ["find fc4a5671"]);
    node_says(&mut opened, &[says("NEARBY", "lanes Are Woven", "quiet")]);
    asked_for_and_shown(&mut opened, "NEARBY");
    assert_eq!(sprouts_asked(&opened), [""; 0], "an address names it");
    // It came at no key of his, who may not be looking: nothing
    // is asked of what it points him at, so no look is told.
    assert_eq!(opened.gathers(), 0, "a sprout's cell asked of a look");
    // It is shown once: what the node says of it after opens
    // nothing again, though he has gone back to the gate.
    runs(&mut opened, "b 1");
    asked_for_and_shown(&mut opened, "GATE01");
    node_says(&mut opened, &[says("NEARBY", "lanes Are Woven", "moving")]);
    assert_eq!(opened.asked(), [""; 0], "it was opened again");
}

#[test]
fn work_asked_stays_said_with_how_long_it_has_been_on_its_way_until_it_is_answered_for() {
    let mut opened = opened_in("echo ready; sleep 30", (60, 15));
    opened.until("ready");
    opened.press(KeyCode::Esc, KeyModifiers::NONE);
    runs(&mut opened, "sprout mend it");
    notes(&opened, &["sprouting", "its cell opens once it's here"]);
    // A second on, the note that it was asked gives way to the
    // count, which is counted on each second from then.
    let second = Duration::from_secs(1);
    let first = opened.window.awaited.ticks().expect("it's counted on");
    let woken = opened.window.wakes().is_some_and(|at| at <= first);
    assert!(woken, "the window isn't woken to count on");
    opened.window.hear(Told::Woke(first)).expect("it hears");
    assert_eq!(under(&opened), "sprouting \u{b7} 1 s \u{b7} mend it");
    assert_eq!(opened.window.awaited.ticks(), Some(first + second));
    // A wake-up before its second has passed counts nothing on.
    let early = first + second / 2;
    opened.window.hear(Told::Woke(early)).expect("it hears");
    assert_eq!(under(&opened), "sprouting \u{b7} 1 s \u{b7} mend it");
    // No key of his takes it down, as one takes a note down.
    opened
        .window
        .hear(Told::Woke(first + second * 13))
        .expect("it hears");
    opened.type_in("jk");
    assert_eq!(under(&opened), "sprouting \u{b7} 14 s \u{b7} mend it");
    // Work asked behind it is counted with it, and a note of
    // another kind stands over the count while it stands.
    runs(&mut opened, "sprout mend it");
    opened
        .window
        .hear(Told::Woke(first + second * 14))
        .expect("it hears");
    let behind = "sprouting, 1 more after it \u{b7} 15 s \u{b7} mend it";
    assert_eq!(under(&opened), behind);
    hears_sprouted(&mut opened, Ok(started(Some("nearby"))));
    notes(
        &opened,
        &["sprouted on kestrel", "its cell opens once it's here"],
    );
    // The one answered for is counted no more, and the other is
    // from when it was asked.
    opened.type_in("jk");
    assert_eq!(under(&opened), "sprouting \u{b7} 0 s \u{b7} mend it");
    // Once the last is answered for, the cell started and not here
    // is what is counted, from when it started.
    let refused = ["not sprouted", "kestrel is over its room"];
    hears_sprouted(&mut opened, Err(refused.map(str::to_owned).to_vec()));
    notes(&opened, &refused);
    opened.type_in("jk");
    let awaited = "sprouted on kestrel \u{b7} its cell isn't here yet \u{b7} ";
    let after = under(&opened);
    let counted = after.starts_with(awaited);
    assert!(counted, "the row under the line: {after}");
    let ticks = opened.window.awaited.ticks();
    assert!(ticks.is_some(), "a cell awaited isn't counted on");
}

#[test]
fn a_sprout_whose_address_names_no_cell_is_found_by_the_session_that_holds_it() {
    let mut opened = opened_in("echo ready; sleep 30", (60, 15));
    opened.until("ready");
    opened.press(KeyCode::Esc, KeyModifiers::NONE);
    runs(&mut opened, "sprout mend it");
    sprouts_asked(&opened);
    // The node said an address: nothing more is asked of it until
    // its cells move with no cell of that address among them.
    hears_sprouted(&mut opened, Ok(started(Some("ELSEWHERE"))));
    assert_eq!(sprouts_asked(&opened), [""; 0], "asked with nothing moved");
    node_says(&mut opened, &[says("NEARBY", "lanes Are Woven", "quiet")]);
    assert_eq!(sprouts_asked(&opened), ["find fc4a5671"]);
    assert_eq!(opened.asked(), [""; 0], "a cell was opened");
    // A session no cell here is yet holds it: the node is asked
    // no more as its cells move, and that session's cell is the
    // one once it's here, whatever address the node had said.
    let holder = Some("LATER1".to_owned());
    let heard = Told::Reach(Answered::Held(started(Some("ELSEWHERE")), holder));
    opened.window.hear(heard).expect("it hears");
    node_says(&mut opened, &[says("NEARBY", "lanes Are Woven", "moving")]);
    assert_eq!(sprouts_asked(&opened), [""; 0], "asked, its session known");
    assert_eq!(opened.asked(), [""; 0], "a cell was opened");
    node_says(&mut opened, &[says("LATER1", "Mend It", "quiet")]);
    asked_for_and_shown(&mut opened, "LATER1");
    node_says(&mut opened, &[says("NEARBY", "lanes Are Woven", "quiet")]);
    assert_eq!(sprouts_asked(&opened), [""; 0], "it was looked for still");
}

#[test]
fn a_sprout_the_node_named_no_cell_for_is_found_by_the_session_that_holds_it() {
    let mut opened = opened_in("echo ready; sleep 30", (60, 15));
    opened.until("ready");
    opened.press(KeyCode::Esc, KeyModifiers::NONE);
    runs(&mut opened, "sprout mend it");
    assert_eq!(
        sprouts_asked(&opened),
        ["start [mend it] in [] from GATE01"]
    );
    // A node from before it said an address says the hold alone:
    // which session holds it is asked at once, and once.
    hears_sprouted(&mut opened, Ok(started(None)));
    assert_eq!(sprouts_asked(&opened), ["find fc4a5671"]);
    node_says(&mut opened, &[says("NEARBY", "lanes Are Woven", "quiet")]);
    assert_eq!(sprouts_asked(&opened), [""; 0], "asked while it's asked");
    // None holds it yet, and the cells moved meanwhile: asked
    // again. None again, and nothing moved: not until they do.
    hears_held_by(&mut opened, None);
    assert_eq!(sprouts_asked(&opened), ["find fc4a5671"]);
    hears_held_by(&mut opened, None);
    assert_eq!(sprouts_asked(&opened), [""; 0], "asked with nothing moved");
    assert_eq!(opened.asked(), [""; 0], "a cell was opened");
    node_says(&mut opened, &[says("NEARBY", "lanes Are Woven", "moving")]);
    assert_eq!(sprouts_asked(&opened), ["find fc4a5671"]);
    // The lanes' session holds it: that cell is the one.
    hears_held_by(&mut opened, Some("NEARBY"));
    asked_for_and_shown(&mut opened, "NEARBY");
    node_says(&mut opened, &[says("NEARBY", "lanes Are Woven", "quiet")]);
    assert_eq!(sprouts_asked(&opened), [""; 0], "it was looked for still");
}

#[test]
fn a_sprout_s_cell_is_said_and_not_opened_once_he_is_elsewhere_or_typing() {
    let mut opened = opened_in("echo ready; sleep 30", (60, 15));
    opened.until("ready");
    opened.press(KeyCode::Esc, KeyModifiers::NONE);
    node_says(
        &mut opened,
        &[says("ROOMS1", "Rooms Link to Rooms", "moving")],
    );
    // He gives the keys back to the cell before it is there:
    // what he types is the gate's, so nothing moves under it.
    runs(&mut opened, "Sprout mend it");
    hears_sprouted(&mut opened, Ok(started(Some("NEARBY"))));
    opened.type_in("i");
    assert_eq!(opened.window.modes.mode, Mode::Cell);
    node_says(&mut opened, &[says("NEARBY", "lanes Are Woven", "quiet")]);
    assert_eq!(opened.asked(), [""; 0], "it opened under his typing");
    notes(&opened, &["sprouted NEARBY", ":e NEARBY opens it"]);
    assert_eq!(opened.window.modes.mode, Mode::Cell);
    // He goes to another cell before it is there: while that one
    // is being opened no other is, and once he is there he is no
    // longer where he asked from.
    opened.press(KeyCode::Esc, KeyModifiers::NONE);
    runs(&mut opened, "Sprout mend the other");
    hears_sprouted(&mut opened, Ok(started(Some("LANES2"))));
    runs(&mut opened, "e ROOMS1");
    node_says(&mut opened, &[says("LANES2", "More Lanes", "quiet")]);
    notes(&opened, &["sprouted LANES2", ":e LANES2 opens it"]);
    asked_for_and_shown(&mut opened, "ROOMS1");
    hears_sprouted(&mut opened, Ok(started(Some("LANES4"))));
    node_says(&mut opened, &[says("LANES4", "Lanes Anew", "quiet")]);
    assert_eq!(opened.asked(), [""; 0], "it opened from another cell");
    notes(&opened, &["sprouted LANES4", ":e LANES4 opens it"]);
    assert_eq!(opened.window.cell.address, "ROOMS1");
    // A start refused is said as the node said it, and awaits
    // nothing.
    let refused = ["not sprouted", "kestrel is over its room"];
    hears_sprouted(&mut opened, Err(refused.map(str::to_owned).to_vec()));
    notes(&opened, &refused);
    node_says(&mut opened, &[says("LANES3", "Lanes Again", "quiet")]);
    assert_eq!(opened.asked(), [""; 0], "a refusal opened a cell");
    // Nothing is asked where he says no work.
    let starts = sprouts_asked(&opened).len();
    runs(&mut opened, "Sprout");
    assert_eq!((starts, sprouts_asked(&opened).len()), (2, 0));
}

#[test]
fn a_sprout_the_command_was_asked_for_says_so_and_one_agents_was_says_no_road() {
    let mut opened = opened_in("echo ready; sleep 30", (60, 15));
    opened.until("ready");
    opened.press(KeyCode::Esc, KeyModifiers::NONE);
    runs(&mut opened, "Sprout mend it");
    let by_command = Started {
        by: Road::Command,
        ..started(Some("nearby"))
    };
    hears_sprouted(&mut opened, Ok(by_command));
    let opens = "its cell opens once it's here";
    let by = "by the command, not through agents";
    // The road is the working, said last: it is the part a narrow
    // row sheds, and what he does next stays.
    notes(&opened, &["sprouted on kestrel", opens, by]);
    // The daemon is the road it goes by where one listens, and
    // that says nothing more than where it started.
    runs(&mut opened, "Sprout mend it");
    hears_sprouted(&mut opened, Ok(started(Some("lanes2"))));
    notes(&opened, &["sprouted on kestrel", opens]);
    // So does the node itself, asked where no daemon listens: it
    // was told the window asked, as the daemon tells it.
    runs(&mut opened, "Sprout mend it");
    let by_node = Started {
        by: Road::Node,
        ..started(Some("lanes3"))
    };
    hears_sprouted(&mut opened, Ok(by_node));
    notes(&opened, &["sprouted on kestrel", opens]);
}

#[test]
fn a_sprout_s_cell_opens_under_no_selection_or_list_nor_where_he_is_in_it() {
    let mut opened = opened_in("echo ready; sleep 30", (60, 15));
    opened.until("ready");
    opened.press(KeyCode::Esc, KeyModifiers::NONE);
    let joins = |opened: &Opened| {
        let asked = opened.asked();
        asked
            .iter()
            .filter(|asked| asked.starts_with("join"))
            .count()
    };
    // A selection standing would end under his hands.
    hears_sprouted(&mut opened, Ok(started(Some("LANES1"))));
    opened.type_in("v");
    node_says(&mut opened, &[says("LANES1", "The First Lanes", "quiet")]);
    assert_eq!(joins(&opened), 0, "it opened under a selection");
    notes(&opened, &["sprouted LANES1", ":e LANES1 opens it"]);
    opened.press(KeyCode::Esc, KeyModifiers::NONE);
    // Over a list the keys are the list's, where its row comes.
    hears_sprouted(&mut opened, Ok(started(Some("LANES2"))));
    runs(&mut opened, "Ex");
    node_says(&mut opened, &[says("LANES2", "More Lanes", "quiet")]);
    assert_eq!(joins(&opened), 0, "it opened under a list");
    runs(&mut opened, "q");
    assert_eq!(joins(&opened), 0, "it opened as the list closed");
    assert_eq!(opened.window.modes.mode, Mode::Normal);
    // A cell he opened himself before the node's command answered
    // is where he is: it is neither opened again nor said.
    node_says(&mut opened, &[says("LANES3", "Lanes Again", "quiet")]);
    runs(&mut opened, "e LANES3");
    asked_for_and_shown(&mut opened, "LANES3");
    hears_sprouted(&mut opened, Ok(started(Some("LANES3"))));
    assert_eq!(joins(&opened), 0, "the cell he is in was opened");
    notes(
        &opened,
        &["sprouted on kestrel", "its cell opens once it's here"],
    );
}

#[test]
fn a_started_cell_that_hasn_t_come_is_counted_then_said_once_and_never_opened_late() {
    let (mut opened, heard) = on_the_gate_told("sprout-unseen");
    runs(&mut opened, "Sprout mend it");
    opened.window.clock = || NOW + 7;
    hears_sprouted(&mut opened, Ok(started(Some("nearby"))));
    notes(
        &opened,
        &["sprouted on kestrel", "its cell opens once it's here"],
    );
    // A second on, the note gives way to a count of how long its
    // cell has been awaited, which no key of his takes down.
    let second = Duration::from_secs(1);
    let first = opened.window.awaited.ticks();
    let first = first.expect("a cell awaited isn't counted on");
    opened.window.hear(Told::Woke(first)).expect("it hears");
    let awaited = "sprouted on kestrel \u{b7} its cell isn't here yet \u{b7} 1 s";
    assert_eq!(under(&opened), awaited, "a second on");
    let late = first + second * 178;
    opened.window.hear(Told::Woke(late)).expect("it hears");
    opened.type_in("jk");
    let awaited = "sprouted on kestrel \u{b7} its cell isn't here yet \u{b7} 179 s";
    assert_eq!(under(&opened), awaited, "under his keys");
    assert_eq!(ends_told(&heard), [""; 0], "a wait said as an end");
    // At three minutes it is said once that none came, with what
    // opens it once one does, and it is counted no more.
    opened.window.clock = || NOW + 187;
    let bound = first + second * 179;
    opened.window.hear(Told::Woke(bound)).expect("it hears");
    let opens = ":e NEARBY opens it once it's here";
    let none = "no cell after 180 s";
    notes(&opened, &["sprouted on kestrel", none, opens]);
    let ticks = opened.window.awaited.ticks();
    assert_eq!(ticks, None, "still counted on past its bound");
    let unseen = "MESSAGE=new work asked 187 s before started on kestrel: its cell hasn't come\n\
         PRIORITY=6\nSYSLOG_IDENTIFIER=portal\nPORTAL_SPROUT_END=unseen\n\
         PORTAL_SPROUT_SECONDS=187\nPORTAL_SPROUT_MACHINE=kestrel\n";
    assert_eq!(ends_told(&heard), [unseen], "the journal's entry");
    opened.type_in("jk");
    assert_eq!(under(&opened), "", "the row under the line after");
    // One that comes after that is said by its address and never
    // opened under him, though he is where he asked it from.
    opened.window.clock = || NOW + 400;
    node_says(&mut opened, &[says("NEARBY", "lanes Are Woven", "quiet")]);
    assert_eq!(opened.asked(), [""; 0], "a late cell opened under him");
    notes(&opened, &["sprouted NEARBY", ":e NEARBY opens it"]);
    let said = ("said", "its address is said, nothing moved under him");
    let told = ends_told(&heard);
    assert_eq!(told, [came(400, "NEARBY", said)], "said when it came");
}

#[test]
fn a_cell_awaited_is_counted_no_more_once_here_and_one_with_no_address_is_said_listed() {
    let (mut opened, _heard) = on_the_gate_told("sprout-awaited");
    runs(&mut opened, "Sprout mend it");
    hears_sprouted(&mut opened, Ok(started(Some("nearby"))));
    let first = opened.window.awaited.ticks();
    let first = first.expect("a cell awaited isn't counted on");
    opened.window.hear(Told::Woke(first)).expect("it hears");
    let awaited = "sprouted on kestrel \u{b7} its cell isn't here yet \u{b7} 1 s";
    assert_eq!(under(&opened), awaited, "a second on");
    // Its cell here, the row says it's awaited no more, that second.
    node_says(&mut opened, &[says("NEARBY", "lanes Are Woven", "quiet")]);
    let after = under(&opened);
    let awaits = after.contains("isn't here yet");
    assert!(!awaits, "a cell that is here is still awaited: {after}");
    let ticks = opened.window.awaited.ticks();
    assert_eq!(ticks, None, "still counted on once it is here");
    // One the node gave no address is said, at its bound, to be
    // listed once it is here: there is no name to give `:e`.
    asked_for_and_shown(&mut opened, "NEARBY");
    runs(&mut opened, "b 1");
    asked_for_and_shown(&mut opened, "GATE01");
    runs(&mut opened, "Sprout mend it");
    hears_sprouted(&mut opened, Ok(started(None)));
    let first = opened.window.awaited.ticks();
    let first = first.expect("a cell with no address isn't counted on");
    let bound = first + Duration::from_secs(179);
    opened.window.hear(Told::Woke(bound)).expect("it hears");
    let none = "no cell after 180 s";
    let listed = "it's listed once it's here";
    notes(&opened, &["sprouted on kestrel", none, listed]);
}

/// What the journal was told of how new work ended since it was
/// last read, an entry each, whole.
fn ends_told(heard: &UnixDatagram) -> Vec<String> {
    let entries = std::iter::from_fn(|| journal::tests::next(heard));
    let of_an_end = |entry: &String| entry.starts_with("MESSAGE=new work asked ");
    entries.filter(of_an_end).collect()
}

/// A window on the gate with the keys its own, and the journal it
/// tells from here on.
fn on_the_gate_told(test: &str) -> (Opened, UnixDatagram) {
    let mut opened = opened_in("echo ready; sleep 30", (60, 15));
    opened.until("ready");
    opened.press(KeyCode::Esc, KeyModifiers::NONE);
    let (heard, journal, _folder) = journal::tests::listening(test);
    opened.window.journal = journal;
    (opened, heard)
}

/// The entry of new work that stands as the cell at `address` on
/// the kestrel, `seconds` from his ask, with the journal's word for
/// `how` it came to him and what it says of that.
fn came(seconds: u32, address: &str, (end, how): (&str, &str)) -> String {
    format!(
        "MESSAGE=new work asked {seconds} s before is {address} on kestrel: {how}\n\
         PRIORITY=6\nSYSLOG_IDENTIFIER=portal\nPORTAL_SPROUT_END={end}\n\
         PORTAL_SPROUT_SECONDS={seconds}\nPORTAL_SPROUT_MACHINE=kestrel\n\
         PORTAL_SPROUT_ADDRESS={address}\n"
    )
}

#[test]
fn a_sprout_s_cell_is_one_journal_entry_with_its_seconds_and_how_it_came_to_him() {
    let (mut opened, heard) = on_the_gate_told("sprout-came");
    // Started seven seconds from his ask: a start is no end. Its
    // cell comes two seconds on, he typing to the gate by then.
    runs(&mut opened, "Sprout mend it");
    opened.window.clock = || NOW + 7;
    hears_sprouted(&mut opened, Ok(started(Some("LANES2"))));
    assert_eq!(ends_told(&heard), [""; 0], "a start said as an end");
    opened.type_in("i");
    opened.window.clock = || NOW + 9;
    node_says(&mut opened, &[says("LANES2", "More Lanes", "quiet")]);
    let said = ("said", "its address is said, nothing moved under him");
    let told = ends_told(&heard);
    assert_eq!(told, [came(9, "LANES2", said)], "one said by its address");
    opened.press(KeyCode::Esc, KeyModifiers::NONE);
    // Asked again where he stays: its cell is opened for him, and
    // what the node says of it after is no second end.
    opened.window.clock = || NOW + 20;
    runs(&mut opened, "Sprout mend it");
    hears_sprouted(&mut opened, Ok(started(Some("nearby"))));
    opened.window.clock = || NOW + 32;
    node_says(&mut opened, &[says("NEARBY", "lanes Are Woven", "quiet")]);
    let opening = ("opening", "its cell is opened where he is");
    let told = ends_told(&heard);
    assert_eq!(told, [came(12, "NEARBY", opening)], "one opened for him");
    asked_for_and_shown(&mut opened, "NEARBY");
    node_says(&mut opened, &[says("NEARBY", "lanes Are Woven", "moving")]);
    assert_eq!(ends_told(&heard), [""; 0], "an end said twice");
    // A cell he opened himself before its start was answered for.
    node_says(&mut opened, &[says("LANES3", "Lanes Again", "quiet")]);
    runs(&mut opened, "Sprout mend it");
    runs(&mut opened, "e LANES3");
    asked_for_and_shown(&mut opened, "LANES3");
    opened.window.clock = || NOW + 35;
    hears_sprouted(&mut opened, Ok(started(Some("LANES3"))));
    let his = ("his", "he had opened its cell himself");
    let told = ends_told(&heard);
    assert_eq!(told, [came(3, "LANES3", his)], "one he opened himself");
}

#[test]
fn a_sprout_refused_is_one_journal_entry_with_its_seconds_and_why() {
    let (mut opened, heard) = on_the_gate_told("sprout-refused");
    let refused = |seconds: u32, why: &str| {
        format!(
            "MESSAGE=new work asked {seconds} s before wasn't started: {why}\n\
             PRIORITY=6\nSYSLOG_IDENTIFIER=portal\nPORTAL_SPROUT_END=refused\n\
             PORTAL_SPROUT_SECONDS={seconds}\nPORTAL_SPROUT_WHY={why}\n"
        )
    };
    runs(&mut opened, "Sprout mend it");
    opened.window.clock = || NOW + 50;
    let full = ["not sprouted", "kestrel takes no more for now"];
    hears_sprouted(&mut opened, Err(full.map(str::to_owned).to_vec()));
    let over = "not sprouted \u{b7} kestrel takes no more for now";
    assert_eq!(ends_told(&heard), [refused(50, over)], "a start refused");
    // Work with nowhere to begin is asked again with no repository,
    // which is no end; refused again, it is one, counted from his
    // own ask and not from the window's.
    runs(&mut opened, "Sprout mend the gate's hinge");
    opened.window.clock = || NOW + 54;
    hears_unplaced(&mut opened, None);
    assert_eq!(ends_told(&heard), [""; 0], "work asked again said ended");
    opened.window.clock = || NOW + 59;
    hears_unplaced(&mut opened, Some("none"));
    let why = format!("{} \u{b7} {}", UNPLACED[0], UNPLACED[1]);
    let told = ends_told(&heard);
    assert_eq!(told, [refused(9, &why)], "one refused a second time");
    // A clock set back meanwhile counts no seconds, never fewer.
    runs(&mut opened, "Sprout mend it");
    opened.window.clock = || NOW;
    hears_sprouted(&mut opened, Err(full.map(str::to_owned).to_vec()));
    assert_eq!(ends_told(&heard), [refused(0, over)], "a clock set back");
}
