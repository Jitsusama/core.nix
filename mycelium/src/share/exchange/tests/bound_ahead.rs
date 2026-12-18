//! A session's ahead file crossing between two workers of one maker
//! over their own link, on the mark the node of the machine the
//! session leaves lays beside it: what the mark binds, what the
//! machine it names takes and by which word of its own, what never
//! crosses so, and what takes the mark away.

mod landed;

use super::beside_record::{link_home, made_two, talk_beside, told_by};
use super::*;

/// The ahead file of skiff's session `s1`, in skiff's own folder of
/// the handover, and the mark that binds it.
const FILE: &str = "handover/skiff/s1.ahead.json";
const MARK: &str = "handover/skiff/s1.ahead.bound";

/// What the session's first pass wrote there, and its second.
const FIRST: &[u8] = br#"{"session":"s1","ahead":1,"scratch":{"parts":[]}}"#;
const SECOND: &[u8] = br#"{"session":"s1","ahead":22,"scratch":{"parts":[]}}"#;

/// Another file of skiff's own folder of the handover.
const TALK: &str = "handover/skiff/s1.jsonl";

/// Skiff's session writes its ahead file as `bytes`, whole, in a
/// handover the hypha shares there.
fn passed(skiff: &Machine, bytes: &[u8]) {
    left_in_scratch(skiff, QUEST, FILE, bytes);
    skiff.places.name_scratch(QUEST, HANDOVER).expect("named");
}

/// Skiff's node binds the session's ahead file to `to`.
fn bound(skiff: &Machine, to: &str) {
    let bound = skiff.places.bind_ahead("skiff", QUEST, "s1", to);
    bound.expect("bound, the file standing whole");
}

/// Skiff and tern look and talk twice over their own link.
fn talk_twice(ends: &mut (Exchange, Exchange)) {
    talk_beside(ends);
    talk_beside(ends);
}

/// Osprey, which shares [`QUEST`], made skiff and tern and gave
/// skiff the hypha to write; tern holds nothing of it, and osprey
/// said nothing of tern and the hypha. Each worker has talked with
/// osprey once.
fn tern_given_nothing() -> (Machine, Machine, Machine) {
    let osprey = Machine::new("osprey");
    let (skiff, tern) = (Machine::new("skiff"), Machine::new("tern"));
    shared(&osprey, QUEST, "# Shared\n");
    let given = osprey.places.give_to_write("skiff", QUEST);
    given.expect("given to skiff");
    told_by(&osprey, &skiff);
    told_by(&osprey, &tern);
    (osprey, skiff, tern)
}

// The harm, seen as a cloud machine was emptied: a session's scratch
// goes ahead only once the landing machine holds the ahead file, and that
// file crossed by the machine that made both alone. Here that
// machine says nothing after it gave both the hypha, skiff gives
// tern nothing, and the one file crosses on its mark.
#[test]
fn an_ahead_file_crosses_beside_on_its_mark_with_no_gift_and_alone() {
    let (_osprey, skiff, tern) = made_two(true);
    passed(&skiff, FIRST);
    left_in_scratch(&skiff, QUEST, TALK, b"its talk\n");
    let mut ends = beside(&skiff, &tern);
    talk_beside(&mut ends);
    assert_eq!(
        in_scratch(&tern, QUEST, FILE),
        None,
        "the control: bound to no machine, the ahead file stays on skiff"
    );

    let held = tern.places.hold_for_a_pass("skiff", QUEST);
    assert_eq!(
        held,
        Ok(()),
        "tern takes skiff's writing of the hypha already, by their maker's kept word"
    );
    bound(&skiff, "tern");
    talk_twice(&mut ends);
    assert_eq!(
        in_scratch(&tern, QUEST, FILE).as_deref(),
        Some(FIRST),
        "bound to tern, the ahead file stands on tern as skiff's session wrote it"
    );
    assert_eq!(
        (
            in_scratch(&tern, QUEST, TALK),
            in_scratch(&tern, QUEST, MARK)
        ),
        (None, None),
        "and no other file of skiff's folder rides the mark, the mark least of all"
    );
    assert!(
        !skiff.places.given("tern", QUEST),
        "skiff gave tern nothing for it"
    );
    let (by_skiff, _) = talk_heard(&mut ends.0, &mut ends.1);
    assert_eq!(
        files_named(&by_skiff),
        BTreeSet::new(),
        "and it is said once: a look that finds nothing changed names no file again"
    );
}

// The machine that made both asleep, and a worker it never gave the
// hypha: that worker holds it on the own word of the machine the
// session leaves, as
// a lane that machine sprouts there is let, and takes the ahead
// file by that word. The carry that follows the pass is let on the
// same word, where the scratch the pass laid would else refuse it.
#[test]
fn an_ahead_file_is_taken_where_the_hypha_is_held_on_its_machines_own_word() {
    let (_osprey, skiff, tern) = tern_given_nothing();
    passed(&skiff, FIRST);
    let held = tern.places.hold_for_a_pass("skiff", QUEST);
    assert_eq!(held, Ok(()), "tern holds nothing of the hypha");
    let marked = tern.places.held_on_its_word("skiff", QUEST);
    assert!(
        marked.expect("the mark is looked for"),
        "tern holds the hypha on skiff's own word from then"
    );

    bound(&skiff, "tern");
    let mut ends = beside(&skiff, &tern);
    talk_twice(&mut ends);
    assert_eq!(
        in_scratch(&tern, QUEST, FILE).as_deref(),
        Some(FIRST),
        "the ahead file stands on tern, their maker having said nothing of tern"
    );
    assert_eq!(
        tern.read("README.md"),
        None,
        "and nothing of the hypha's record crossed with it"
    );
    assert!(
        tern.places.takes_on_its_word("skiff", QUEST).is_ok(),
        "a carry after the pass is let on skiff's word still, with the scratch laid"
    );
}

// The file is bound before the worker it is bound to holds a word
// to take it by: what
// skiff said is kept on tern's link, one entry a session, and heard
// once tern holds the hypha on skiff's word, since skiff says
// nothing twice.
#[test]
fn an_ahead_file_said_before_a_word_stood_to_take_it_by_is_taken_once_one_stands() {
    let (_osprey, skiff, tern) = tern_given_nothing();
    passed(&skiff, FIRST);
    bound(&skiff, "tern");
    let mut ends = beside(&skiff, &tern);
    talk_twice(&mut ends);
    assert!(
        !tern.places.scratch.join(QUEST).exists() && !tern.places.ledgers().shares(QUEST),
        "the control: tern, which takes none of skiff's writing, takes nothing on a mark alone"
    );

    let held = tern.places.hold_for_a_pass("skiff", QUEST);
    assert_eq!(held, Ok(()), "tern holds nothing of the hypha");
    talk_twice(&mut ends);
    assert_eq!(
        in_scratch(&tern, QUEST, FILE).as_deref(),
        Some(FIRST),
        "what skiff said before tern's word stood lands once it stands"
    );
}

// What tern kept of a file said before any word stood is kept no
// more once the handover is marked as taken for a carry, on the
// ground that the carry's gift has the file said again with the
// rest. So it is: skiff, which said the hypha to tern with no
// folder until the gift, says every file whole at the gift, the
// ahead file among them though nothing changed in it.
#[test]
fn a_bound_ahead_file_tern_kept_unasked_crosses_at_the_carrys_gift() {
    let (_osprey, skiff, tern) = tern_given_nothing();
    passed(&skiff, FIRST);
    left_in_scratch(&skiff, QUEST, TALK, b"its talk\n");
    bound(&skiff, "tern");
    let mut ends = beside(&skiff, &tern);
    talk_twice(&mut ends);
    assert_eq!(
        in_scratch(&tern, QUEST, FILE),
        None,
        "the control: no word standing on tern, the ahead file is kept and not asked for"
    );

    let given = skiff.places.give("tern", QUEST);
    given.expect("given, as a carry gives it");
    let marking = tern.places.marking("skiff", QUEST, None, true);
    let marked = marking.on_its_word().make();
    marked.expect("marked, as an arrival let on skiff's own word marks it");
    talk_twice(&mut ends);
    talk_twice(&mut ends);
    assert_eq!(
        (
            in_scratch(&tern, QUEST, FILE).as_deref(),
            in_scratch(&tern, QUEST, TALK).as_deref()
        ),
        (Some(FIRST), Some(&b"its talk\n"[..])),
        "the ahead file lands with the rest of skiff's folder, by the carry's road"
    );
}

// A link to the machine that made a worker is no link between two
// workers. That machine, which asked a carry back, takes a bound
// ahead file as it takes any file the worker hands over, and says
// of it what it says of the file beside it, word for word in kind
// and number: nothing is said there of where an ahead file landed.
#[test]
fn the_machine_that_made_a_worker_says_of_its_ahead_file_what_it_says_of_any() {
    let (osprey, skiff, _tern) = tern_given_nothing();
    passed(&skiff, FIRST);
    left_in_scratch(&skiff, QUEST, TALK, b"its talk\n");
    bound(&skiff, "tern");
    asked_back(&osprey, "skiff");
    let (mut near, mut far) = link_home(&osprey, &skiff);
    let (mut by_osprey, _) = talk_heard(&mut near, &mut far);
    by_osprey.extend(talk_heard(&mut near, &mut far).0);
    assert_eq!(
        (
            in_scratch(&osprey, QUEST, FILE).as_deref(),
            in_scratch(&osprey, QUEST, TALK).as_deref()
        ),
        (Some(FIRST), Some(&b"its talk\n"[..])),
        "the control: both files of skiff's folder stand on the machine that made it"
    );
    let said = |file: &str| {
        let key = (QUEST.to_owned(), format!("scratch/{file}"));
        let names = |say: &&Say| files_named(std::slice::from_ref(*say)).contains(&key);
        let kinds = by_osprey.iter().filter(names).map(std::mem::discriminant);
        kinds.collect::<Vec<_>>()
    };
    assert!(
        !said(TALK).is_empty(),
        "the control: that machine names a file it takes as it asks for it"
    );
    assert_eq!(
        said(FILE),
        said(TALK),
        "it says of the ahead file what it says of the file beside it, and no more"
    );
}

// A later pass writes the file again and the node binds it again
// after. Between the two the mark holds the older hash, and the
// file as it stands is bound to nothing.
#[test]
fn an_ahead_file_written_again_crosses_only_under_the_hash_its_mark_holds() {
    let (_osprey, skiff, tern) = made_two(true);
    passed(&skiff, FIRST);
    bound(&skiff, "tern");
    let mut ends = beside(&skiff, &tern);
    talk_twice(&mut ends);
    left_in_scratch(&skiff, QUEST, FILE, SECOND);
    talk_twice(&mut ends);
    assert_eq!(
        in_scratch(&tern, QUEST, FILE).as_deref(),
        Some(FIRST),
        "written again under a mark that holds the first pass's hash, it isn't said"
    );

    bound(&skiff, "tern");
    talk_twice(&mut ends);
    assert_eq!(
        in_scratch(&tern, QUEST, FILE).as_deref(),
        Some(SECOND),
        "bound again, the second pass's file stands on tern over the first's"
    );
}

// The mark names one worker. Bound to heron, the file is said to
// heron's link alone; bound to tern and then to heron again, tern
// keeps what it took and is said the newer no more.
#[test]
fn an_ahead_file_is_said_only_to_the_machine_its_mark_names() {
    let (_osprey, skiff, tern) = made_two(true);
    passed(&skiff, FIRST);
    bound(&skiff, "heron");
    let mut ends = beside(&skiff, &tern);
    talk_twice(&mut ends);
    assert_eq!(
        in_scratch(&tern, QUEST, FILE),
        None,
        "bound to heron, the file isn't said to tern"
    );

    bound(&skiff, "tern");
    talk_twice(&mut ends);
    left_in_scratch(&skiff, QUEST, FILE, SECOND);
    bound(&skiff, "heron");
    talk_twice(&mut ends);
    assert_eq!(
        in_scratch(&tern, QUEST, FILE).as_deref(),
        Some(FIRST),
        "tern holds the pass bound to it, and none of the pass bound to heron after"
    );
}

// The handover is a session's to write, so a mark there is no word
// of the node's by standing there: one skiff's node didn't lay
// binds nothing, and the same lines laid by the node do.
#[test]
fn a_mark_the_node_did_not_lay_binds_no_ahead_file() {
    let (_osprey, skiff, tern) = made_two(true);
    passed(&skiff, FIRST);
    let lines = format!("s1\ntern\n{}\n", content(FIRST).hash);
    left_in_scratch(&skiff, QUEST, MARK, lines.as_bytes());
    let mut ends = beside(&skiff, &tern);
    talk_twice(&mut ends);
    assert_eq!(
        in_scratch(&tern, QUEST, FILE),
        None,
        "a mark a session wrote itself sends its file nowhere"
    );

    bound(&skiff, "tern");
    assert_eq!(
        in_scratch(&skiff, QUEST, MARK).as_deref(),
        Some(lines.as_bytes()),
        "the node lays the session, the worker bound to and the file's hash, a line each"
    );
    talk_twice(&mut ends);
    assert_eq!(
        in_scratch(&tern, QUEST, FILE).as_deref(),
        Some(FIRST),
        "laid by skiff's node, the same mark binds the file to tern"
    );
}

// What the node binds is a small plain file of a hypha shared with
// its handover, and a mark is laid for nothing else.
#[test]
fn no_mark_is_laid_for_a_file_past_the_bound_or_a_handover_not_shared() {
    let (_osprey, skiff, _tern) = made_two(true);
    left_in_scratch(&skiff, QUEST, FILE, FIRST);
    let unshared = skiff.places.bind_ahead("skiff", QUEST, "s1", "tern");
    assert!(
        unshared.is_err() && in_scratch(&skiff, QUEST, MARK).is_none(),
        "the hypha's handover isn't shared on skiff, so nothing is bound: {unshared:?}"
    );

    let large = vec![b' '; 256 << 10];
    passed(&skiff, &large);
    let past = skiff.places.bind_ahead("skiff", QUEST, "s1", "tern");
    assert!(
        past.is_err() && in_scratch(&skiff, QUEST, MARK).is_none(),
        "a file of 256 KiB is past what crosses on a mark, so none is laid: {past:?}"
    );
    for (session, to) in [("../s1", "tern"), ("s1", "tern/x"), ("s1", "")] {
        let unnamed = skiff.places.bind_ahead("skiff", QUEST, session, to);
        assert!(
            unnamed.is_err(),
            "{session:?} to {to:?} names no session and machine"
        );
    }
}

// A worker that holds some of the hypha with no word that the
// machine the session leaves writes it takes the hypha by its
// maker's word
// alone, as a lane's start is held: no mark is made for a pass.
#[test]
fn a_pass_is_held_on_no_word_where_the_worker_holds_some_of_the_hypha_already() {
    let (_osprey, _skiff, tern) = tern_given_nothing();
    left_in_scratch(&tern, QUEST, "notes/own.md", b"tern's own\n");
    let held = tern.places.hold_for_a_pass("skiff", QUEST);
    assert_eq!(
        held,
        Err("this machine holds that hypha's scratch already".to_owned()),
        "tern holds the hypha's scratch, so it takes none of it on skiff's word"
    );
    let marked = tern.places.held_on_its_word("skiff", QUEST);
    assert!(
        !marked.expect("the mark is looked for"),
        "and no mark was made"
    );
}

/// Skiff and tern, each given the hypha by osprey, which made
/// both: the three machines, and the two ends of skiff's and tern's
/// link once the first pass's ahead file, bound to tern, crossed.
fn crossed_to_tern() -> ((Machine, Machine, Machine), (Exchange, Exchange)) {
    let (osprey, skiff, tern) = made_two(true);
    passed(&skiff, FIRST);
    bound(&skiff, "tern");
    let mut ends = beside(&skiff, &tern);
    talk_twice(&mut ends);
    assert_eq!(
        in_scratch(&tern, QUEST, FILE).as_deref(),
        Some(FIRST),
        "the control: bound to tern, the ahead file crossed"
    );
    ((osprey, skiff, tern), ends)
}

// The mark leaves with what it binds, so no folder of them grows on
// a machine many sessions leave: the look that finds the ahead file
// gone takes its mark away, and a mark no link looked at is taken
// away as its folder is next bound in.
#[test]
fn a_bound_mark_leaves_once_its_ahead_file_stands_no_more() {
    let ((_osprey, skiff, tern), mut ends) = crossed_to_tern();

    let file = skiff.places.scratch.join(QUEST).join(FILE);
    fs::remove_file(file).expect("the session takes its ahead file away");
    talk_twice(&mut ends);
    assert_eq!(
        in_scratch(&skiff, QUEST, MARK),
        None,
        "the look that finds the ahead file gone takes its mark away"
    );
    assert_eq!(
        in_scratch(&tern, QUEST, FILE).as_deref(),
        Some(FIRST),
        "and tern keeps the file it took"
    );

    let older = "handover/skiff/s0.ahead.bound";
    let lines = format!("s0\ntern\n{}\n", content(FIRST).hash);
    left_in_scratch(&skiff, QUEST, older, lines.as_bytes());
    passed(&skiff, SECOND);
    bound(&skiff, "tern");
    assert_eq!(
        in_scratch(&skiff, QUEST, older),
        None,
        "a mark whose ahead file stands no more is taken away as the folder is bound in"
    );
    assert!(
        in_scratch(&skiff, QUEST, MARK).is_some(),
        "and the mark just laid stands, its ahead file beside it"
    );
}

// What the node keeps of a pass is let go with the mark once the
// mark binds no more: the hypha given to that worker, as a carry's
// share gives it, which says the whole folder from then; and the
// hypha shared here no longer.
#[test]
fn a_bound_mark_leaves_once_the_hypha_is_given_there_or_shared_no_more() {
    for given in [true, false] {
        let ((_osprey, skiff, _tern), mut ends) = crossed_to_tern();

        if given {
            let gift = skiff.places.give("tern", QUEST);
            gift.expect("given to tern, as a carry's share gives it");
        } else {
            let stopped = skiff.places.ledgers().stop(QUEST);
            stopped.expect("shared on skiff no longer");
        }
        talk_twice(&mut ends);
        assert_eq!(
            in_scratch(&skiff, QUEST, MARK),
            None,
            "given there ({given}) or shared no more, the mark binds nothing and is taken away"
        );
        assert!(
            in_scratch(&skiff, QUEST, FILE).is_some(),
            "and the ahead file, the session's own, stands where it was"
        );
    }
}

// The node keeps what it bound in memory, so it is held to a count:
// as many sessions a worker as a link names hyphae. A session bound
// already binds again at the count, and one whose ahead file was
// taken away leaves its place.
#[test]
fn no_more_sessions_are_bound_to_one_worker_than_the_node_keeps() {
    let (_osprey, skiff, _tern) = made_two(true);
    passed(&skiff, FIRST);
    for session in 0..MOST_NAMED {
        let file = format!("handover/skiff/n{session}.ahead.json");
        left_in_scratch(&skiff, QUEST, &file, FIRST);
        let session = format!("n{session}");
        let bound = skiff.places.bind_ahead("skiff", QUEST, &session, "tern");
        bound.expect("bound, inside the count");
    }
    let past = skiff.places.bind_ahead("skiff", QUEST, "s1", "tern");
    assert!(
        past.is_err() && in_scratch(&skiff, QUEST, MARK).is_none(),
        "{MOST_NAMED} sessions are bound to tern, so one more lays no mark: {past:?}"
    );
    let again = skiff.places.bind_ahead("skiff", QUEST, "n7", "tern");
    assert!(
        again.is_ok(),
        "a session bound already binds again: {again:?}"
    );
    let elsewhere = skiff.places.bind_ahead("skiff", QUEST, "s1", "heron");
    assert!(
        elsewhere.is_ok(),
        "and the count is one worker's, so heron takes one: {elsewhere:?}"
    );

    let file = skiff.places.scratch.join(QUEST);
    let file = file.join("handover/skiff/n7.ahead.json");
    fs::remove_file(file).expect("a session takes its ahead file away");
    let next = skiff.places.bind_ahead("skiff", QUEST, "s1", "tern");
    assert!(
        next.is_ok(),
        "one let go as its ahead file went, the next session is bound: {next:?}"
    );
}

/// Skiff's session passed its scratch ahead to tern, which holds
/// the hypha on skiff's own word for that pass and nothing else of
/// it: the three machines, and the two ends of skiff's and tern's
/// link, the ahead file standing on tern.
fn passed_ahead_to_tern() -> ((Machine, Machine, Machine), (Exchange, Exchange)) {
    let (osprey, skiff, tern) = tern_given_nothing();
    passed(&skiff, FIRST);
    let held = tern.places.hold_for_a_pass("skiff", QUEST);
    held.expect("tern holds nothing of the hypha");
    bound(&skiff, "tern");
    let mut ends = beside(&skiff, &tern);
    talk_twice(&mut ends);
    assert_eq!(
        in_scratch(&tern, QUEST, FILE).as_deref(),
        Some(FIRST),
        "the control: the ahead file crossed to tern on skiff's own word"
    );
    ((osprey, skiff, tern), ends)
}

// The harm, read from the counts: a pass no carry follows left tern
// holding the hypha on skiff's own word for good, since the ledger
// and the scratch the pass laid kept the mark from ever reading as
// left behind, and each such pass took one of the 32 hyphae tern
// holds on skiff's word. The node that drops the pass's parts lets
// the hypha go after, and nothing of it stands on tern.
#[test]
fn a_word_held_for_a_pass_alone_is_let_go_with_what_the_pass_left() {
    let ((_osprey, skiff, tern), mut ends) = passed_ahead_to_tern();
    let pair = tern.places.state.join("siblings/skiff").join(QUEST);
    assert!(
        pair.join("on-its-word").is_file() && tern.places.ledgers().shares(QUEST),
        "the control: tern keeps the mark of skiff's word, and shares the hypha by it"
    );

    let let_go = tern.places.let_go_of_a_pass("skiff", QUEST);
    assert_eq!(
        let_go,
        Ok(true),
        "held for a pass and nothing more, the hypha is let go"
    );
    let marked = tern.places.held_on_its_word("skiff", QUEST);
    assert!(
        !marked.expect("the mark is looked for") && !pair.exists(),
        "tern holds the hypha on skiff's word no more, and keeps nothing between the two of it"
    );
    assert!(
        !tern.places.ledgers().shares(QUEST) && !tern.places.scratch.join(QUEST).exists(),
        "nor its ledger, nor the scratch the pass laid"
    );
    let taken_back = tern.places.taken_back("skiff", QUEST);
    assert_eq!(
        taken_back.expect("read").map(|at| at.to_string()),
        None,
        "and no taking back is written: the hypha may come on skiff's word again"
    );

    talk_twice(&mut ends);
    assert_eq!(
        (
            in_scratch(&skiff, QUEST, FILE).as_deref(),
            in_scratch(&tern, QUEST, FILE)
        ),
        (Some(FIRST), None),
        "the file stands on skiff as its session wrote it, and comes to tern by nothing"
    );
}

// The harm, read from the programs that lay a pass and none run:
// this machine's node makes the hypha's `tmp` for each run of the
// harness that lays or drops a pass, and the harness takes a
// dropped pass's parts out of `bulk/skiff` and leaves the folders.
// So where a pass was really laid the scratch never held the
// handover alone, and the hypha was never let go. Folders that hold
// nothing are what the pass left, and go with its ahead file.
#[test]
fn a_pass_let_go_takes_the_empty_folders_its_laying_left() {
    let ((_osprey, _skiff, tern), _ends) = passed_ahead_to_tern();
    let scratch = tern.places.scratch.join(QUEST);
    for left in ["tmp", "bulk/skiff", "bulk/heron"] {
        fs::create_dir_all(scratch.join(left)).expect("a folder a pass's laying left");
    }

    let let_go = tern.places.let_go_of_a_pass("skiff", QUEST);
    assert_eq!(
        let_go,
        Ok(true),
        "a `tmp` and a `bulk` that hold no file are what a pass left, and the hypha is let go"
    );
    let marked = tern.places.held_on_its_word("skiff", QUEST);
    assert!(
        !marked.expect("the mark is looked for") && !tern.places.ledgers().shares(QUEST),
        "tern holds the hypha on skiff's word no more, and shares it no more"
    );
    assert!(
        !scratch.exists(),
        "and the folders go with the ahead file: none of the hypha's scratch stands on tern"
    );
}

// What is let go with no person's word is only what holds
// nothing. A part of another session's pass, or a file a run left
// in the hypha's `tmp`, is more than this pass left, and all of it
// stays: the word, the file found and the ahead file.
#[test]
fn a_file_in_a_folder_a_pass_left_keeps_the_hypha_from_being_let_go() {
    let files = [
        "tmp/a-run-left",
        "bulk/skiff/s2.ahead.1.1.tar",
        "bulk/skiff/s2.ahead/talk.jsonl",
        "bulk/heron/s3.scratch.1.tar",
        "bulk/kept.json",
    ];
    for file in files {
        let ((_osprey, _skiff, tern), _ends) = passed_ahead_to_tern();
        let at = tern.places.scratch.join(QUEST).join(file);
        fs::create_dir_all(at.parent().expect("it lies in a folder")).expect("its folder");
        fs::write(&at, b"kept\n").expect("a file left there");

        let let_go = tern.places.let_go_of_a_pass("skiff", QUEST);
        let why = format!(
            "{QUEST} is held on skiff's own word still: this machine holds more in that \
             hypha's scratch than a pass's ahead files"
        );
        assert_eq!(
            let_go,
            Err(why),
            "with {file} in the hypha's scratch on tern, nothing is let go"
        );
        let marked = tern.places.held_on_its_word("skiff", QUEST);
        assert!(
            marked.expect("the mark is looked for") && at.is_file(),
            "with {file} on tern, the word and that file stand"
        );
        assert_eq!(
            in_scratch(&tern, QUEST, FILE).as_deref(),
            Some(FIRST),
            "with {file} on tern, the ahead file stands"
        );
    }
}

// A session whose pass was dropped may pass again, to the same
// machine: tern holds the hypha on skiff's word anew, inside the
// same counts, and the file crosses as it did the first time.
#[test]
fn a_hypha_let_go_after_a_pass_is_held_and_passed_ahead_again() {
    let ((_osprey, skiff, tern), mut ends) = passed_ahead_to_tern();
    let let_go = tern.places.let_go_of_a_pass("skiff", QUEST);
    assert_eq!(let_go, Ok(true), "held for a pass alone, it is let go");
    talk_twice(&mut ends);

    let held = tern.places.hold_for_a_pass("skiff", QUEST);
    assert_eq!(held, Ok(()), "tern holds nothing of the hypha again");
    bound(&skiff, "tern");
    talk_twice(&mut ends);
    assert_eq!(
        in_scratch(&tern, QUEST, FILE).as_deref(),
        Some(FIRST),
        "bound anew, the ahead file stands on tern again"
    );
}

// Letting go takes a ledger and files away with no person's word,
// so it does so only where a pass alone stands. Anything more of
// the hypha on tern, and all of it stays: the word, the ledger and
// the file.
#[test]
fn nothing_is_let_go_where_more_than_a_pass_stands_of_the_hypha() {
    type Stands = fn(&Machine, &mut (Exchange, Exchange));
    let more: [(&str, Stands); 5] = [
        ("another word of that hypha and machine", |tern, _| {
            let carried = tern.places.take_for_a_carry("skiff", QUEST);
            carried.expect("marked, as an arrival marks it");
        }),
        (
            "a word of that hypha and another machine beside it",
            |tern, _| {
                let carried = tern.places.take_for_a_carry("heron", QUEST);
                carried.expect("marked, as an arrival from heron marks it");
            },
        ),
        ("that hypha's record", |tern, _| {
            fs::create_dir_all(tern.places.record(QUEST)).expect("a record of it");
        }),
        ("more ", |tern, _| {
            left_in_scratch(tern, QUEST, TALK, b"its talk\n");
        }),
        ("more ", |tern, ends| {
            left_in_scratch(tern, QUEST, "handover/tern/t1.jsonl", b"its own\n");
            talk_twice(ends);
        }),
    ];
    for (what, stands) in more {
        let ((_osprey, _skiff, tern), mut ends) = passed_ahead_to_tern();
        stands(&tern, &mut ends);
        let let_go = tern.places.let_go_of_a_pass("skiff", QUEST);
        let why = format!("{QUEST} is held on skiff's own word still: this machine holds {what}");
        assert!(
            matches!(&let_go, Err(said) if said.starts_with(&why)),
            "with {what} on tern, nothing is let go, and the log is told what: {let_go:?}"
        );
        let marked = tern.places.held_on_its_word("skiff", QUEST);
        assert!(
            marked.expect("the mark is looked for") && tern.places.ledgers().shares(QUEST),
            "with {what} on tern, the word and the ledger stand"
        );
        assert_eq!(
            in_scratch(&tern, QUEST, FILE).as_deref(),
            Some(FIRST),
            "with {what} on tern, the ahead file stands"
        );
    }

    let (_osprey, skiff, tern) = made_two(true);
    passed(&skiff, FIRST);
    let held = tern.places.hold_for_a_pass("skiff", QUEST);
    held.expect("tern takes skiff's writing by their maker's kept word");
    let let_go = tern.places.let_go_of_a_pass("skiff", QUEST);
    assert_eq!(
        (let_go, tern.places.ledgers().shares(QUEST)),
        (Ok(false), true),
        "and a hypha tern holds on no word of skiff's own is let be, with nothing said"
    );
}
