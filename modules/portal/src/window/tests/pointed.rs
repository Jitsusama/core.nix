//! The list of looks: what cells point him at, opened, answered and told seen.

use super::*;
use crate::looks::whole::{Carried, Kept, Whole};

#[test]
fn looks_lists_what_cells_point_him_at_and_return_says_what_one_points_at() {
    let mut opened = opened_in("echo ready; sleep 30", (80, 31));
    opened.until("ready");
    opened.press(KeyCode::Esc, KeyModifiers::NONE);
    opened.asked();
    // The list asks the node for its sessions, and says that no
    // look has come until the node has listed them.
    runs(&mut opened, "Looks");
    assert_eq!(opened.gathers(), 1, ":Looks asked the node for none");
    let said = |opened: &Opened, words: &str| {
        let rows = opened.rows();
        rows.iter().any(|row| row.trim() == words)
    };
    let unread = "no look has come from the node";
    assert!(said(&opened, unread), "{:#?}", opened.rows());
    let pull = "https://git.example/tern/nest/pull/12";
    let wanting = |id: &str, hour: u8, look: Value| {
        json!({"key": format!("session:{id}"), "wants": {"ask": {"look": look},
            "since": format!("2026-12-08T{hour:02}:00:00Z")}})
    };
    let sessions = vec![
        wanting(
            "s2",
            9,
            json!({"title": "Mirror rebuilt", "kind": "pr", "target": pull}),
        ),
        wanting(
            "s9",
            11,
            json!({"title": "The plan", "kind": "file",
            "target": "/work/plan.md", "text": "# The plan\n\nfirst the mirror\n",
            "cut": true}),
        ),
        json!({"key": "session:s1", "wants": {"since": "2026-12-08T11:30:00Z",
            "said": "Which rooms?", "asked": "Which rooms?"}}),
    ];
    let heard = Told::Reach(Answered::Lines(Some(sessions)));
    opened.window.hear(heard).expect("it hears");
    assert_eq!(opened.gathers(), 0, "an answer was asked for again");
    // The newest is first, each a row of its title, and under
    // the list the cell that wants it, by its name where the
    // node holds its cell; a want that points at nothing is no
    // row.
    let titled = opened.starting("Looks  ");
    assert!(titled.ends_with("  2 of 2"), "two looks: {titled}");
    let first = opened.rested_on();
    assert!(
        first.contains(" The plan  ") && !first.contains("s9") && said(&opened, "s9"),
        "the newest isn't first, or isn't said its session's under the list: {first}"
    );
    assert!(said(&opened, "first the mirror"), "its words aren't shown");
    opened.type_in("j");
    let second = opened.rested_on();
    assert!(
        second.contains(" Mirror rebuilt  ") && said(&opened, "The Mirror Builds"),
        "the older isn't second, or isn't said its cell's under the list: {second}"
    );
    // Return on a look where the portal runs on no desk opens
    // nothing and asks the node nothing: the line says the
    // address it points at, and the list stays.
    let went = Instant::now();
    opened.returns(went);
    assert_eq!(opened.asked(), [""; 0], "Return on a look asked the node");
    assert_eq!(opened.browsed.try_iter().count(), 0, "a page was opened");
    assert_eq!(under(&opened).trim(), pull);
    // On a desk the page is handed to its opener, once, and the
    // line says so; the list stays, for the next.
    opened.window.opener = Some("opens-it");
    opened.returns(went + Duration::from_secs(2));
    let sent: Vec<Open> = opened.browsed.try_iter().collect();
    let asked = Open {
        with: "opens-it",
        target: pull.to_owned(),
        whole: None,
    };
    assert_eq!(sent, [asked]);
    assert_eq!(under(&opened).trim(), format!("opening {pull}"));
    assert_eq!(opened.asked(), [""; 0], "opening a page asked the node");
    // An opener that fails is said, with the address after it,
    // and one that went well leaves the line as it was.
    let ended = |went| {
        let target = pull.to_owned();
        let code = None;
        Told::Opened(Pointed::Page(opener::Opened { target, went, code }))
    };
    opened.window.hear(ended(Ok(()))).expect("it hears");
    assert_eq!(under(&opened).trim(), format!("opening {pull}"));
    let failed = Err("opens-it ended with 3".to_owned());
    opened.window.hear(ended(failed)).expect("it hears");
    let said = under(&opened);
    assert!(
        said.trim()
            .starts_with("couldn't open it: opens-it ended with 3"),
        "{said}"
    );
    assert!(said.contains(pull), "the address isn't said: {said}");
    // The start of a file's words isn't a page: nothing is
    // handed over.
    opened.type_in("k");
    opened.returns(went + Duration::from_secs(4));
    assert_eq!(opened.browsed.try_iter().count(), 0, "a file was opened");
    assert!(
        under(&opened)
            .trim()
            .starts_with("nothing opens a file's words"),
        "{}",
        under(&opened)
    );
    opened.type_in("j");
    let titled = opened.starting("Looks  ");
    assert!(titled.ends_with("  2 of 2"), "the list went: {titled}");
    // A level out names the list with how many it holds.
    opened.type_in("-");
    let counted = opened.starting("Looks  ");
    assert!(counted.ends_with("  2"), "two looks: {counted}");
}

// A short file's look named no copy and carried every word of
// it, and `g x` said nothing opened a file's words whole: two
// rooms' looks at his home read so (K205V7, 12 December 2026).
#[test]
fn a_file_s_words_carried_to_their_end_are_handed_over_to_be_written_out() {
    // Wide enough that the line says a why to its end.
    let mut opened = opened_in("echo ready; sleep 30", (120, 31));
    opened.until("ready");
    opened.press(KeyCode::Esc, KeyModifiers::NONE);
    runs(&mut opened, "Looks");
    let far = "/work/quests/U30BT9/attachments/plan.md";
    let says = "# The plan\n\nfirst the mirror\n";
    let look = json!({"title": "The plan", "kind": "file", "target": far, "text": says});
    let session = json!({"key": "session:s2", "here": false,
        "wants": {"ask": {"look": look}, "since": "2026-12-08T11:00:00Z"}});
    let heard = Told::Reach(Answered::Lines(Some(vec![session])));
    opened.window.hear(heard).expect("it hears");
    opened.asked();
    // On a desk the opener's thread is handed the words and how
    // their file's name ends, and the line calls them by it.
    let went = Instant::now() + Duration::from_secs(2);
    opened.window.opener = Some("opens-it");
    opened.returns(went);
    let sent: Vec<Open> = opened.browsed.try_iter().collect();
    let words = Whole::Words(Carried {
        ending: "md".to_owned(),
        words: says.to_owned(),
    });
    let asked = Open {
        with: "opens-it",
        target: far.to_owned(),
        whole: Some(words),
    };
    assert_eq!(sent, [asked]);
    assert_eq!(under(&opened).trim(), "opening plan.md");
    assert_eq!(opened.asked(), [""; 0], "its words asked the node");
    // Words that couldn't be opened are said with why, and with
    // where they are read all the same.
    let why = "its words wouldn't open as words to read: they are whole beside the list";
    let ended = Pointed::Page(opener::Opened {
        target: far.to_owned(),
        went: Err(why.to_owned()),
        code: None,
    });
    opened.window.hear(Told::Opened(ended)).expect("it hears");
    let said = under(&opened);
    assert!(
        said.trim().starts_with(&format!("couldn't open it: {why}")),
        "{said}"
    );
    // On no desk nothing opens them: the line says where they
    // are read whole, and nothing is handed over.
    opened.window.opener = None;
    opened.returns(went + Duration::from_secs(2));
    assert_eq!(opened.browsed.try_iter().count(), 0, "a file was opened");
    let unopened = "nothing here opens a file's words: they are whole beside the list";
    assert_eq!(under(&opened).trim(), unopened);
}

#[test]
fn return_on_a_look_nothing_here_opens_shows_the_cell_that_points_at_it() {
    let mut opened = opened_in("echo ready; sleep 30", (80, 31));
    opened.until("ready");
    opened.press(KeyCode::Esc, KeyModifiers::NONE);
    runs(&mut opened, "Looks");
    // Each says its look in its presence: a session's own screen,
    // by a session whose cell the node holds, and a diff on its
    // machine, by one the node holds no cell for.
    let stands = |by: &str, hour: u8, kind: &str, title: &str| {
        let at = format!("2026-12-08T{hour:02}:00:00Z");
        let look = json!({"id": format!("of-{by}"), "at": at, "title": title,
            "kind": kind, "target": by, "state": "waiting"});
        json!({"key": format!("session:{by}"), "presence": {"looks": [look]}})
    };
    let told = |opened: &Opened| opened.lowered.try_iter().collect::<Vec<Tell>>();
    let sessions = vec![
        stands("s2", 11, "terminal", "Its window"),
        stands("s9", 9, "diff", "What changed"),
    ];
    let heard = Told::Reach(Answered::Lines(Some(sessions)));
    opened.window.hear(heard).expect("it hears");
    opened.asked();
    // With no cell to go to, the line says where it is to be
    // read, the node is asked nothing and the list stays.
    opened.type_in("j");
    let rested = opened.rested_on();
    assert!(
        rested.contains(" What changed  "),
        "not the older: {rested}"
    );
    let went = Instant::now();
    opened.returns(went);
    assert_eq!(
        opened.asked(),
        [""; 0],
        "a look with no cell asked the node"
    );
    let said = under(&opened);
    assert!(said.trim().starts_with("nothing to open here"), "{said}");
    assert_eq!(told(&opened), [], "told he saw what he was shown none of");
    let titled = opened.starting("Looks  ");
    assert!(titled.ends_with("  2 of 2"), "the list went: {titled}");
    // A session's own screen is read on its cell: Return asks
    // the node how that cell is joined, as on a row of a list of
    // cells, on a desk as off one, and no opener is handed it.
    opened.window.opener = Some("opens-it");
    opened.type_in("k");
    let rested = opened.rested_on();
    assert!(rested.contains(" Its window  "), "not the newer: {rested}");
    opened.returns(went + Duration::from_secs(2));
    assert_eq!(opened.asked(), ["join MIRROR"]);
    assert_eq!(
        opened.browsed.try_iter().count(),
        0,
        "an opener was handed it"
    );
    let said = under(&opened);
    assert!(said.contains("opening The Mirror Builds"), "{said}");
    // Shown its cell, he has gone where the look sent him: its
    // session is told he saw it, as his launcher's Return tells
    // one, so a look he went to isn't one he goes to again.
    let answer = answer::Answer {
        address: "MIRROR".to_owned(),
        names: answer::Names::Look("of-s2".to_owned()),
        raised: None,
        picked: None,
    };
    let by = "The Mirror Builds".to_owned();
    assert_eq!(told(&opened), [Tell { answer, by }], "its session, once");
}

#[test]
fn a_file_a_session_on_this_machine_points_at_is_opened_by_the_desk_s_opener() {
    let state = State::of("a-file-look-here");
    std::fs::create_dir_all(&state.0).expect("a folder is made");
    let plan = state.0.join("plan.md");
    std::fs::write(&plan, "# The plan\n").expect("a file is written");
    let plan = plan.to_str().expect("a path in letters").to_owned();
    let mut opened = opened_in("echo ready; sleep 30", (80, 31));
    opened.until("ready");
    opened.press(KeyCode::Esc, KeyModifiers::NONE);
    runs(&mut opened, "Looks");
    // A session says its looks in its presence alone at home,
    // each a file by its path, and the node says whether the
    // session runs on this machine.
    let saying = |id: &str, here: bool, minute: u8| {
        let look = json!({"id": format!("L{minute}"), "title": "The plan",
            "kind": "file", "target": plan, "state": "waiting", "asks": true,
            "raised": 3, "at": format!("2026-12-08T11:{minute:02}:00Z")});
        json!({"key": format!("session:{id}"), "here": here,
            "presence": {"looks": [look]}})
    };
    let sessions = vec![saying("s2", true, 30), saying("s9", false, 10)];
    let heard = Told::Reach(Answered::Lines(Some(sessions)));
    opened.window.hear(heard).expect("it hears");
    opened.asked();
    let first = opened.rested_on();
    let rows = opened.rows();
    let names = rows.iter().any(|row| row.trim() == "The Mirror Builds");
    assert!(first.contains(" The plan  ") && names, "{first}: {rows:#?}");
    // Through ssh, or on no desk, the line says its path.
    let at = Instant::now() + Duration::from_secs(2);
    opened.returns(at);
    assert_eq!(opened.browsed.try_iter().count(), 0, "a file was opened");
    // A path longer than the row is cut in its middle.
    let said = under(&opened);
    let whole = said.trim().starts_with('/') && said.trim().ends_with("/plan.md");
    assert!(whole, "the line doesn't say its path: {said}");
    // On a desk it is handed to the opener by its path, once,
    // and nothing is asked of the node. Once it has opened, its
    // session is told he saw it, by the look's id and raising:
    // no want stands behind a look only a presence says.
    opened.window.opener = Some("opens-it");
    opened.returns(at + Duration::from_secs(2));
    let sent: Vec<Open> = opened.browsed.try_iter().collect();
    let (with, target, whole) = ("opens-it", plan.clone(), None);
    let asked = Open {
        with,
        target,
        whole,
    };
    assert_eq!(sent, [asked]);
    assert_eq!(under(&opened).trim(), "opening plan.md");
    let (target, went, code) = (plan.clone(), Ok(()), None);
    let ended = Pointed::Page(opener::Opened { target, went, code });
    assert_eq!(
        opened.lowered.try_iter().count(),
        0,
        "told before it opened"
    );
    opened.window.hear(Told::Opened(ended)).expect("it hears");
    let answer = answer::Answer {
        address: "MIRROR".to_owned(),
        names: answer::Names::Look("L30".to_owned()),
        raised: Some(3),
        picked: None,
    };
    let by = "The Mirror Builds".to_owned();
    let told: Vec<Tell> = opened.lowered.try_iter().collect();
    assert_eq!(told, [Tell { answer, by }], "its session wasn't told");
    assert_eq!(opened.asked(), [""; 0], "opening a file asked the node");
    // The same file of a session on another machine is none of
    // this machine's: nothing is handed over.
    opened.type_in("j");
    opened.returns(at + Duration::from_secs(4));
    assert_eq!(
        opened.browsed.try_iter().count(),
        0,
        "a file elsewhere opened"
    );
    let said = under(&opened);
    assert!(said.trim().starts_with("nothing to open here"), "{said}");
}

#[test]
fn dd_on_a_look_tells_its_session_he_saw_it_with_nothing_opened_and_nothing_asked() {
    let mut opened = opened_in("echo ready; sleep 30", (80, 31));
    opened.until("ready");
    opened.press(KeyCode::Esc, KeyModifiers::NONE);
    runs(&mut opened, "Looks");
    // Three looks said in presences alone, newest first: one
    // that asks only to be seen, one that offers him a choice,
    // and one of a session the node holds no cell for.
    let saying = |id: &str, minute: u8, choices: Value| {
        let asks = choices != json!([]);
        let look = json!({"id": format!("L{minute}"), "title": "The plan",
            "kind": "page", "target": "https://git.example/plan", "state": "waiting",
            "asks": asks, "choices": choices, "raised": 3,
            "at": format!("2026-12-08T11:{minute:02}:00Z")});
        json!({"key": format!("session:{id}"), "presence": {"looks": [look]}})
    };
    let picks = json!([{"value": "keep"}, {"value": "drop"}]);
    let sessions = vec![
        saying("s2", 30, json!([])),
        saying("s1", 20, picks),
        saying("s9", 10, json!([])),
    ];
    let heard = Told::Reach(Answered::Lines(Some(sessions)));
    opened.window.hear(heard).expect("it hears");
    opened.asked();
    opened.window.opener = Some("opens-it");
    // His launcher's Clear: the session is told by the look's id
    // and raising at once, and the line says so.
    opened.type_in("dd");
    let mirror = || Tell {
        answer: answer::Answer {
            address: "MIRROR".to_owned(),
            names: answer::Names::Look("L30".to_owned()),
            raised: Some(3),
            picked: None,
        },
        by: "The Mirror Builds".to_owned(),
    };
    let told: Vec<Tell> = opened.lowered.try_iter().collect();
    assert_eq!(told, [mirror()], "its session wasn't told");
    assert_eq!(under(&opened), "telling The Mirror Builds you saw it");
    // One that wants more than to be seen stays, and so does
    // one whose session the node holds no cell for.
    opened.type_in("jdd");
    let wants = "it wants an answer of yours: Return lists them";
    assert_eq!(under(&opened), wants);
    opened.type_in("jdd");
    assert_eq!(under(&opened), "nothing here can tell s9 you saw it");
    let told = opened.lowered.try_iter().count();
    assert_eq!(told, 0, "a look that stays was answered");
    // A count takes that many rows: those that ask only to be
    // seen are told, and how many stay is said.
    opened.type_in("gg3dd");
    let told: Vec<Tell> = opened.lowered.try_iter().collect();
    assert_eq!(told, [mirror()], "one of three asks only to be seen");
    let several = "telling 1 of 3 looks' sessions you saw them \u{b7} 2 left listed";
    assert_eq!(under(&opened), several);
    opened.type_in("j2dd");
    let none = "no look among these rows asks only to be seen";
    assert_eq!(under(&opened), none);
    // Nothing was opened, the node was asked nothing, and the
    // line asked nothing: Return still opens the chosen look.
    let opens = opened.browsed.try_iter().count();
    assert_eq!(opens, 0, "a cleared look was opened");
    assert_eq!(opened.asked(), [""; 0], "clearing a look asked the node");
    opened.type_in("gg");
    opened.returns(Instant::now() + Duration::from_secs(2));
    let opens = opened.browsed.try_iter().count();
    assert_eq!(opens, 1, "Return answered an ask no look made");
}

#[test]
fn return_on_a_look_that_offers_choices_lists_them_and_a_pick_tells_its_session() {
    let mut opened = opened_in("echo ready; sleep 30", (80, 31));
    opened.until("ready");
    opened.press(KeyCode::Esc, KeyModifiers::NONE);
    runs(&mut opened, "Looks");
    // One look a presence says, as it is raised the `raised`th
    // time, and another under it that asks only to be seen.
    let listing = |raised: u64, choices: Value| {
        let look = |id: &str, minute: u8, asks: Value| {
            json!({"id": id, "title": format!("The plan {id}"), "kind": "page",
            "target": "https://tern.example/plan", "state": "waiting",
            "asks": asks != json!([]), "choices": asks, "raised": raised,
            "at": format!("2026-12-08T11:{minute:02}:00Z")})
        };
        let looks = [look("L30", 30, choices), look("L20", 20, json!([]))];
        let session = json!({"key": "session:s2", "presence": {"looks": looks}});
        Told::Reach(Answered::Lines(Some(vec![session])))
    };
    let picks = json!([{"label": "Keep It"}, {"label": "Roll It Back"}]);
    let heard = listing(3, picks.clone());
    opened.window.hear(heard).expect("it hears");
    opened.window.opener = Some("opens-it");
    let told = |opened: &Opened| opened.lowered.try_iter().collect::<Vec<Tell>>();
    let pick = |raised: u64, label: &str| Tell {
        answer: answer::Answer {
            address: "MIRROR".to_owned(),
            names: answer::Names::Look("L30".to_owned()),
            raised: Some(raised),
            picked: Some(Box::new(answer::Pick {
                value: label.to_owned(),
                label: label.to_owned(),
            })),
        },
        by: "The Mirror Builds".to_owned(),
    };
    // Return goes a level in: the float is titled by the look,
    // its first row opens it and its choices stand under that,
    // so a Return pressed twice tells nobody a thing.
    let went = Instant::now() + Duration::from_secs(2);
    opened.returns(went);
    let titled = opened.starting("The plan L30");
    assert!(titled.ends_with("  3 of 3"), "titled by the look: {titled}");
    assert_eq!(opened.rested_on(), "Open it");
    opened.returns(went + Duration::from_secs(2));
    assert_eq!(opened.browsed.try_iter().count(), 1, "it wasn't opened");
    assert_eq!(told(&opened), [], "opening it answered it");
    // A choice is told to its session by the look's id and the
    // raising he read, and he is back in the list of looks, on
    // its row.
    opened.type_in("jj");
    assert_eq!(opened.rested_on(), "Roll It Back");
    opened.returns(went + Duration::from_secs(4));
    assert_eq!(told(&opened), [pick(3, "Roll It Back")]);
    let telling = "telling The Mirror Builds you picked \"Roll It Back\"";
    assert_eq!(under(&opened), telling);
    let rests = |opened: &Opened| opened.rested_on().contains("The plan L30");
    assert!(rests(&opened), "left its row: {}", opened.rested_on());
    let lowered = |went| {
        let by = "The Mirror Builds".to_owned();
        let picked = Some("Roll It Back".to_owned());
        Told::Opened(Pointed::Seen(answer::Lowered { by, went, picked }))
    };
    opened.window.hear(lowered(Ok(()))).expect("it hears");
    let is_told = "The Mirror Builds is told you picked \"Roll It Back\"";
    notes(&opened, &[is_told]);
    let refused = Err("MIRROR asks something else now".to_owned());
    opened.window.hear(lowered(refused)).expect("it hears");
    let unsaid = "couldn't tell The Mirror Builds you picked \"Roll It Back\": \
                  MIRROR asks something else now";
    notes(&opened, &[unsaid]);
    // `-` goes out with nothing sent.
    opened.returns(went + Duration::from_secs(6));
    opened.type_in("j-");
    assert!(rests(&opened), "left its row: {}", opened.rested_on());
    assert_eq!(told(&opened), [], "going out answered it");
    // A look raised again while he reads its answers, or one
    // that has gone, is another: nothing is sent, and it says so.
    opened.returns(went + Duration::from_secs(8));
    opened.window.hear(listing(4, picks)).expect("it hears");
    opened.type_in("j");
    assert_eq!(opened.rested_on(), "Keep It");
    opened.returns(went + Duration::from_secs(10));
    let another = "The Mirror Builds asks something else now: nothing was sent";
    assert_eq!(under(&opened), another);
    opened.returns(went + Duration::from_secs(12));
    opened.window.hear(listing(4, json!([]))).expect("it hears");
    opened.type_in("j");
    opened.returns(went + Duration::from_secs(14));
    assert_eq!(under(&opened), another, "it offers no choice now");
    assert_eq!(told(&opened), [], "a look he didn't read was answered");
}

#[test]
fn shift_and_an_arrow_page_a_look_s_side_and_it_is_at_its_top_wherever_he_goes() {
    let mut opened = opened_in("echo ready; sleep 30", (80, 31));
    opened.until("ready");
    opened.press(KeyCode::Esc, KeyModifiers::NONE);
    runs(&mut opened, "Looks");
    // A look that says thirty lines, each a word too long to
    // share a row, over one that says none.
    let word = |nth: usize| format!("word-{nth:02}-{}", "x".repeat(32));
    let happened = (1..=30).map(word).collect::<Vec<String>>().join(" ");
    let look = |id: &str, minute: u8, more: Value| {
        let mut look = json!({"id": id, "title": format!("The plan {id}"),
            "kind": "page", "target": "https://tern.example/plan", "state": "waiting",
            "raised": 3, "at": format!("2026-12-08T11:{minute:02}:00Z")});
        for (field, said) in more.as_object().expect("fields") {
            look[field] = said.clone();
        }
        look
    };
    let wordy = json!({"happened": happened, "asks": true,
        "choices": [{"label": "Keep It"}]});
    let other = [look("L25", 25, wordy.clone()), look("L20", 20, json!({}))];
    let looks = [look("L30", 30, wordy), look("L20", 20, json!({}))];
    let session = json!({"key": "session:s2", "presence": {"looks": looks}});
    let listing = || Told::Reach(Answered::Lines(Some(vec![session.clone()])));
    opened.window.hear(listing()).expect("it hears");
    let counted = |opened: &Opened, of: &str| {
        let rows = floated(opened);
        rows.iter().find(|row| row.ends_with(of)).cloned()
    };
    let above = |opened: &Opened| counted(opened, "lines above");
    let more = |opened: &Opened| counted(opened, "more lines");
    let shows = |opened: &Opened, nth: usize| floated(opened).contains(&word(nth));
    let (on, back) = (KeyCode::Down, KeyCode::Up);
    // Forty lines in the fifteen rows its side has under the
    // list: fourteen shown, and the rest counted.
    assert_eq!(above(&opened), None, "it began paged");
    assert_eq!(more(&opened).as_deref(), Some("26 more lines"));
    assert!(shows(&opened, 11) && !shows(&opened, 12), "its rows moved");
    // Shift+Down begins at the first line not yet shown, the
    // choice where it was, and says how many are above.
    opened.press(on, KeyModifiers::SHIFT);
    assert!(
        opened.rested_on().contains("The plan L30"),
        "the choice moved"
    );
    assert_eq!(above(&opened).as_deref(), Some("14 lines above"));
    assert_eq!(more(&opened).as_deref(), Some("13 more lines"));
    assert!(
        shows(&opened, 12) && !shows(&opened, 11),
        "a line was skipped"
    );
    // The last page ends on its last line, however many more
    // times the key is pressed, and Shift+Up goes back a page.
    for _ in 0..9 {
        opened.press(on, KeyModifiers::SHIFT);
    }
    assert_eq!(more(&opened), None, "it passed its end");
    assert_eq!(above(&opened).as_deref(), Some("26 lines above"));
    let points = "https://tern.example/plan".to_owned();
    assert!(
        floated(&opened).contains(&points),
        "its last line isn't shown"
    );
    assert!(
        shows(&opened, 30),
        "a line under the last page's first is gone"
    );
    opened.press(back, KeyModifiers::SHIFT);
    assert!(
        more(&opened).is_some() && above(&opened).is_some(),
        "a page back from the last didn't count lines above and under"
    );
    // The node listing the looks again leaves it where he reads.
    let paged = above(&opened);
    opened.window.hear(listing()).expect("it hears");
    assert_eq!(above(&opened), paged, "a listing moved what he reads");
    // The look he leaves and comes back to is at its top, no
    // other key pressed between.
    opened.type_in("jk");
    assert!(opened.rested_on().contains("The plan L30"), "left its row");
    assert_eq!(above(&opened), None, "it kept a page he left");
    // On a look that says no more than its side holds the keys
    // do nothing and say nothing.
    opened.type_in("j");
    opened.press(on, KeyModifiers::SHIFT);
    assert_eq!((above(&opened), more(&opened)), (None, None));
    assert_eq!(under(&opened), "", "it said something");
    opened.type_in("k");
    // A level in is at its top, paged there too, and so is the
    // list he comes out to.
    opened.press(on, KeyModifiers::SHIFT);
    let went = Instant::now() + Duration::from_secs(2);
    opened.returns(went);
    assert_eq!(opened.rested_on(), "Open it");
    assert_eq!(above(&opened), None, "a level in began paged");
    opened.press(on, KeyModifiers::SHIFT);
    assert!(above(&opened).is_some(), "a level in has no pages");
    opened.type_in("-");
    assert!(opened.rested_on().contains("The plan L30"), "left its row");
    assert_eq!(above(&opened), None, "going out kept a page");
    // A window of another size begins it at its top: the row it
    // was paged to would begin no page there.
    opened.press(on, KeyModifiers::SHIFT);
    assert!(above(&opened).is_some(), "it has no pages");
    let sized = Told::Terminal(Event::Resize(80, 29), Instant::now());
    opened.window.hear(sized).expect("it hears");
    assert_eq!(above(&opened), None, "a new size kept the page");
    assert!(more(&opened).is_some(), "its lines went");
    // A look the list comes to by itself, the one he paged gone
    // from it, is at its top as well: the page was that look's.
    opened.press(on, KeyModifiers::SHIFT);
    assert!(above(&opened).is_some(), "it has no pages");
    let session = json!({"key": "session:s2", "presence": {"looks": other}});
    let relisted = Told::Reach(Answered::Lines(Some(vec![session])));
    opened.window.hear(relisted).expect("it hears");
    assert!(opened.rested_on().contains("The plan L25"), "chose no look");
    assert_eq!(above(&opened), None, "another look took the page");
    assert!(more(&opened).is_some(), "its lines went");
}

#[test]
fn a_file_on_another_machine_is_copied_here_where_its_look_names_a_copy() {
    let mut opened = opened_in("echo ready; sleep 30", (80, 31));
    opened.until("ready");
    opened.press(KeyCode::Esc, KeyModifiers::NONE);
    runs(&mut opened, "Looks");
    // A room's session says where a copy of its file lies in its
    // quest's folder, which the node's share brings to every
    // machine the quest is on, and the sum of its bytes.
    let sum = "9f86d081884c7d659a2feaa0c55ad015a3bf4f1b2b0b822cd15d6c15b0f00a08";
    let far = "/work/quests/U30BT9/attachments/as-said.md";
    let copy = json!({"quest": "U30BT9", "path": "attachments/plan.md", "sha256": sum});
    let look = json!({"id": "L30", "title": "The plan", "kind": "file", "target": far,
        "state": "waiting", "raised": 3, "at": "2026-12-08T11:30:00Z", "copy": copy});
    let session = json!({"key": "session:s2", "here": false,
        "presence": {"looks": [look]}});
    let heard = Told::Reach(Answered::Lines(Some(vec![session])));
    opened.window.hear(heard).expect("it hears");
    opened.asked();
    // On a desk the opener's thread is handed what the look
    // names, by its path there and the three parts of its copy.
    let at = Instant::now() + Duration::from_secs(2);
    opened.window.opener = Some("opens-it");
    opened.returns(at);
    let sent: Vec<Open> = opened.browsed.try_iter().collect();
    let whole = Some(Whole::Copy(Kept {
        quest: "U30BT9".to_owned(),
        path: "attachments/plan.md".to_owned(),
        sum: sum.to_owned(),
    }));
    let asked = Open {
        with: "opens-it",
        target: far.to_owned(),
        whole,
    };
    assert_eq!(sent, [asked]);
    // What opens is the copy, so the line calls it by its name.
    assert_eq!(under(&opened).trim(), "opening plan.md");
    // A copy that couldn't be made is said with why, and its
    // session is told nothing: he hasn't seen it.
    let went = Err("it isn't in the quest's folder here yet".to_owned());
    let (target, code) = (far.to_owned(), None);
    let ended = Pointed::Page(opener::Opened { target, went, code });
    opened.window.hear(Told::Opened(ended)).expect("it hears");
    let said = under(&opened);
    let why = "couldn't open it: it isn't in the quest's folder here yet";
    assert!(said.trim().starts_with(why), "{said}");
    assert_eq!(opened.lowered.try_iter().count(), 0, "told he saw it");
    assert_eq!(opened.asked(), [""; 0], "a copy asked the node");
    // On no desk nothing copies it: Return shows the cell of
    // the session that names it, where the file is read.
    opened.window.opener = None;
    opened.returns(at + Duration::from_secs(2));
    assert_eq!(opened.browsed.try_iter().count(), 0, "a copy was asked for");
    assert_eq!(opened.asked(), ["join MIRROR"]);
}

#[test]
fn a_look_that_asks_only_to_be_seen_is_answered_once_its_page_has_opened() {
    let mut opened = opened_in("echo ready; sleep 30", (80, 31));
    opened.until("ready");
    opened.press(KeyCode::Esc, KeyModifiers::NONE);
    runs(&mut opened, "Looks");
    // The mirror's look asks only to be seen, and is the newer;
    // the gate's offers him a choice.
    let (page, pull) = (
        "https://tern.example/plan",
        "https://git.example/t/n/pull/12",
    );
    let wanting = |id: &str, hour: u8, target: &str, choices: Value| {
        let look = json!({"title": "A look", "target": target});
        json!({"key": format!("session:{id}"), "wants": {"kind": "look",
            "since": format!("2026-12-08T{hour:02}:00:00Z"),
            "ask": {"look": look, "choices": choices, "raised": 2}}})
    };
    let sessions = vec![
        wanting("s2", 11, page, json!([{"value": "seen"}])),
        wanting("s1", 9, pull, json!([{"value": "keep"}, {"value": "drop"}])),
    ];
    let heard = Told::Reach(Answered::Lines(Some(sessions)));
    opened.window.hear(heard).expect("it hears");
    opened.window.opener = Some("opens-it");
    let ended = |target: &str, went| {
        let target = target.to_owned();
        let code = None;
        Told::Opened(Pointed::Page(opener::Opened { target, went, code }))
    };
    let told = |opened: &Opened| opened.lowered.try_iter().collect::<Vec<Tell>>();
    // Nothing is told while the opener runs, nor where it fails:
    // he saw nothing, and the look stays his. Each Return is a
    // press of its own, well after the one that ran the command.
    let went = Instant::now() + Duration::from_secs(2);
    opened.returns(went);
    assert_eq!(
        opened.browsed.try_iter().count(),
        1,
        "the page wasn't opened"
    );
    let failed = Err("opens-it ended with 3".to_owned());
    opened.window.hear(ended(page, failed)).expect("it hears");
    assert_eq!(told(&opened), [], "told of a page that didn't open");
    // Once its page has opened its session is told he saw it,
    // once, as the want the session named and by its cell.
    opened.returns(went + Duration::from_secs(2));
    assert_eq!(told(&opened), [], "told before the page opened");
    opened.window.hear(ended(page, Ok(()))).expect("it hears");
    let answer = answer::Answer {
        address: "MIRROR".to_owned(),
        names: answer::Names::Want("look@2026-12-08T11:00:00.000Z".to_owned()),
        raised: Some(2),
        picked: None,
    };
    let by = "The Mirror Builds".to_owned();
    assert_eq!(told(&opened), [Tell { answer, by }]);
    opened.window.hear(ended(page, Ok(()))).expect("it hears");
    assert_eq!(told(&opened), [], "told twice of one opening");
    // How telling it went is said by the cell's name.
    let lowered = |went| {
        let (by, picked) = ("The Mirror Builds".to_owned(), None);
        Told::Opened(Pointed::Seen(answer::Lowered { by, went, picked }))
    };
    // Told, the list is asked for again, so the row leaves once
    // the node no longer says it; refused, it stands as it was.
    let _ = opened.gathers();
    opened.window.hear(lowered(Ok(()))).expect("it hears");
    notes(&opened, &["The Mirror Builds is told you saw it"]);
    assert_eq!(opened.gathers(), 1, "the list wasn't asked for again");
    let refused = Err("MIRROR asks something else now".to_owned());
    opened.window.hear(lowered(refused)).expect("it hears");
    assert_eq!(
        opened.gathers(),
        0,
        "a look not told of was asked for again"
    );
    let unsaid = "couldn't tell The Mirror Builds you saw it: MIRROR asks something else now";
    notes(&opened, &[unsaid]);
    // A look that offers him a choice waits for it, opened or
    // not: Return lists its answers, and on the first row of
    // those opens it as it did.
    opened.type_in("j");
    opened.returns(went + Duration::from_secs(4));
    opened.returns(went + Duration::from_secs(5));
    opened.window.hear(ended(pull, Ok(()))).expect("it hears");
    assert_eq!(
        opened.browsed.try_iter().count(),
        2,
        "its page wasn't opened"
    );
    assert_eq!(told(&opened), [], "a look with choices was answered");
    // Two presses of one row are two openings, each answered by
    // its own end: the first's failing tells nothing, though the
    // second's page has yet to open, and the second's is told.
    opened.type_in("-k");
    opened.returns(went + Duration::from_secs(6));
    opened.returns(went + Duration::from_secs(8));
    let failed = Err("opens-it ended with 3".to_owned());
    opened.window.hear(ended(page, failed)).expect("it hears");
    assert_eq!(told(&opened), [], "one opening's end told of another's");
    opened.window.hear(ended(page, Ok(()))).expect("it hears");
    assert_eq!(
        told(&opened).len(),
        1,
        "the page that opened wasn't told of"
    );
    // And where nothing here opens a page, nothing is told.
    opened.window.opener = None;
    opened.returns(went + Duration::from_secs(10));
    opened.window.hear(ended(page, Ok(()))).expect("it hears");
    assert_eq!(told(&opened), [], "told of a page only said");
}
