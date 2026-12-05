//! Proves what a link's log says of a quest this machine can't say an
//! end reaches, since a ledger or a README of its own on the way
//! couldn't be read, or a worker's mark of a quest it began couldn't
//! be looked at: the end is refused as for any quest it doesn't
//! reach, the node is asked nothing, and the log says which of them
//! and why, cut short, once a minute a mark and on a count of its own.

use std::fs;
use std::os::unix::fs::symlink;

use super::*;
use crate::share::exchange::Begun;

/// The log's line for tern's ask for `quest`'s record, for `by`, as
/// far as why this machine can't say tern reaches it.
fn cant_say(quest: &str, by: &str) -> String {
    format!(
        "mycelium: tern asked skiff for {quest}'s record, for {by:?}, which it can't say it \
         reaches ("
    )
}

/// How such a line ends.
const REFUSED: &str = "), and was refused";

/// Writes `words` over the ledger of the quest `id`, as every writer
/// of a ledger does: by rename, so the file is another one and no
/// ledger kept as read before stands for it.
fn spoil(places: &Places, id: &str, words: &str) {
    let shared = places.state.join("shared");
    let (new, ledger) = (shared.join("spoilt"), shared.join(format!("{id}.json")));
    fs::write(&new, words).expect("what holds no ledger written");
    fs::rename(&new, &ledger).expect("and put where the ledger was");
}

/// Asks, as tern does for `by`, for the record of `quest`, which is
/// refused as any quest tern doesn't reach.
async fn refused(asking: (&Answering, &Path, &Places), quest: &str, by: &str) {
    let (answering, socket, places) = asking;
    let (replies, mut answers) = mpsc::unbounded_channel();
    ask(answering, Ok((socket, places)), (quest, None, by), &replies);
    assert_eq!(
        next(&mut answers).await,
        Err(UNREACHED.to_owned()),
        "an end is told the same of {quest} whatever this machine couldn't read"
    );
}

// KP0L6A 3671d782, on our council's round of 5 December 2026: a ledger
// this machine couldn't read reached nothing, and a README it couldn't
// read ended the walk up, and the log said of each only that the end
// doesn't reach the quest. So a fault of this machine's own disk read,
// to whoever keeps it, as a quest never given.
#[tokio::test]
async fn a_reach_this_machine_cant_read_is_refused_alike_and_the_log_says_why() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (places, socket) = (kept(dir.path()), dir.path().join("node.sock"));
    let mut asks = answering_node(&socket, "what the plan says");
    let answering = Answering::new();
    let asking = (&answering, socket.as_path(), &places);
    let by = "5e551011";

    // A README on the way up that no account opens, root's neither:
    // one that links to itself.
    let readme = places.record(UNDER).join("README.md");
    fs::remove_file(&readme).expect("its README taken away");
    symlink("README.md", &readme).expect("and linked to itself");
    refused(asking, DEEPER, by).await;
    // One that opens and can't be read as the text a README is.
    fs::remove_file(&readme).expect("the link taken away");
    let mut bytes = format!("---\nparent: {GIVEN}\n---\n").into_bytes();
    bytes.push(0xff);
    fs::write(&readme, bytes).expect("a README that is no text");
    refused(asking, DEEPER, by).await;
    // One read whole that can't be read for its mark is a mark, as it
    // was: every mark was read, so this is no fault to say.
    fs::write(&readme, format!("---\nparent: {GIVEN}\n---\n# No\0text\n")).expect("written");
    refused(asking, DEEPER, by).await;
    quest(&places, UNDER, Some(GIVEN));

    // The ledger of the quest tern was given holds no ledger, and
    // says so in more of its own words than the log has room for. The
    // quest under it stops at the same mark, said once.
    spoil(
        &places,
        GIVEN,
        &format!("{{\"files\": {:?}}}", "x".repeat(4096)),
    );
    refused(asking, GIVEN, by).await;
    refused(asking, UNDER, by).await;
    // A quest tern plainly doesn't reach is still said as that.
    refused(asking, STRANGER, by).await;
    assert!(
        asks.try_recv().is_err(),
        "the node is asked for none of them"
    );

    let lines = told();
    let unreached = "which it doesn't reach, and was refused";
    let stopped = format!("{}{UNDER}'s README can't be read: ", cant_say(DEEPER, by));
    let unread = format!("{}{GIVEN}'s ledger can't be read: ", cant_say(GIVEN, by));
    assert_eq!(lines.len(), 5, "a line a mark, and one an ask: {lines:?}");
    assert!(
        lines[..2]
            .iter()
            .all(|line| line.starts_with(&stopped) && line.ends_with(REFUSED))
            && lines[0] != lines[1],
        "the log says which README ended the walk and why, opened or not: {lines:?}"
    );
    assert!(
        lines[2].ends_with(unreached) && lines[4].ends_with(unreached),
        "a quest unreached by marks that were read is said as before: {lines:?}"
    );
    let most = cant_say(GIVEN, by).chars().count() + 200 + REFUSED.len();
    assert!(
        lines[3].starts_with(&unread) && lines[3].ends_with(REFUSED),
        "the log says which ledger couldn't be read: {:?}",
        lines[3]
    );
    assert_eq!(
        lines[3].chars().count(),
        most,
        "and no more than 200 letters of why, whatever the ledger held"
    );
}

// Our council's round on the line above (000036, 5 December 2026): it
// was counted among the refusals an end sends for nothing, and said
// once for each asker, so an end could keep a fault of this machine's
// own out of the log, or have it said ten times over.
#[tokio::test(start_paused = true)]
async fn a_mark_unread_is_said_once_a_minute_whoever_asks_on_a_count_of_its_own() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (places, socket) = (kept(dir.path()), dir.path().join("node.sock"));
    let _asks = answering_node(&socket, "words");
    let answering = Answering::new();
    let asking = (&answering, socket.as_path(), &places);
    let (replies, mut answers) = mpsc::unbounded_channel();
    let no_link = "skiff answers no quest over this link";
    spoil(&places, GIVEN, "no ledger\n");

    // An end spends every line of its refused asks.
    for lane in 0..12 {
        let lane = format!("lane {lane}");
        ask(
            &answering,
            Err(no_link),
            (GIVEN, None, lane.as_str()),
            &replies,
        );
        assert_eq!(next(&mut answers).await, Err(no_link.to_owned()));
    }
    assert_eq!(told().len(), 10, "ten lines a minute of asks refused");
    // The mark this machine can't read is said all the same, and once
    // for every asker and every quest that stops at it.
    refused(asking, GIVEN, "lane 0").await;
    refused(asking, GIVEN, "lane 1").await;
    refused(asking, UNDER, "lane 2").await;
    let said = told();
    let opens = format!(
        "{}{GIVEN}'s ledger can't be read: ",
        cant_say(GIVEN, "lane 0")
    );
    assert!(
        said.len() == 11 && said[10].starts_with(&opens) && said[10].ends_with(REFUSED),
        "one line of the mark, past the refused asks' most: {said:?}"
    );
    // A minute on it is said again, with nothing of the refused asks'
    // count.
    tokio::time::advance(Duration::from_secs(61)).await;
    refused(asking, UNDER, "lane 3").await;
    let said = told();
    assert!(
        said.len() == 12 && said[11].ends_with(REFUSED),
        "a mark still unread is said again a minute on: {said:?}"
    );
    // Eleven more marks unread: with the one just said, two past the
    // ten a minute said of them.
    for mark in 0..11 {
        let id = format!("QEST-20261116-MARK{mark:02}");
        quest(&places, &id, None);
        shared(&places, &id);
        places.give("tern", &id).expect("given to tern");
        spoil(&places, &id, "no ledger\n");
        refused(asking, &id, "lane 0").await;
    }
    assert_eq!(
        told().len(),
        12 + 9,
        "no more than ten marks a minute are said"
    );
    drop(answering);
    assert_eq!(
        told().last().map(String::as_str),
        Some("mycelium: 4 asks for quests over a link went unsaid as it ended"),
        "and those unsaid are counted with the refused asks unsaid"
    );
}

/// The log's line for tern's ask for `quest`'s record, for `by`, as
/// far as which of the workers' marks of quests they began couldn't
/// be looked at: `mark`, as it lies under this machine's state.
fn unlooked(quest: &str, by: &str, mark: &str) -> String {
    format!(
        "{}a worker's mark of a quest it began can't be looked at: {mark}: ",
        cant_say(quest, by)
    )
}

// KP0L6A fc9e046d, on what our council's round 000036 left: a quest a
// worker began is here by that worker's word alone and anchors
// nothing under it, and the mark that says so was looked at only for
// whether it is there. One this machine couldn't look at read as no
// mark, so the quest under it was answered: a reach that failed open
// on a fault of this machine's own disk.
#[tokio::test]
async fn a_begun_mark_this_machine_cant_look_at_reaches_nothing_and_the_log_says_why() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (places, socket) = (kept(dir.path()), dir.path().join("node.sock"));
    let mut asks = answering_node(&socket, "what the plan says");
    let answering = Answering::new();
    let asking = (&answering, socket.as_path(), &places);
    let by = "5e551011";
    let begun = places.state.join("begun");

    // Workers' marks that name other quests, and a file among their
    // folders that is none, are all read: no mark of these quests.
    fs::create_dir_all(begun.join("osprey")).expect("a worker's marks");
    fs::create_dir_all(begun.join("kestrel")).expect("another worker's marks");
    fs::write(begun.join("osprey").join(STRANGER), "").expect("a mark of another quest");
    fs::write(begun.join("stray"), "").expect("a file that is no worker's folder");
    assert!(reaches(&places, "tern", DEEPER), "reached as before");
    // A mark of the quest between that no account opens, root's
    // neither: one that links to itself.
    let mark = begun.join("osprey").join(UNDER);
    symlink(UNDER, &mark).expect("a mark linked to itself");
    assert!(!places.begun(UNDER), "the share reads it as it did: none");
    refused(asking, DEEPER, by).await;
    // A mark found is the answer whatever else failed, whichever of
    // the two workers' folders is listed first.
    for (unread, found) in [("osprey", "kestrel"), ("kestrel", "osprey")] {
        let (unread, found) = (
            begun.join(unread).join(UNDER),
            begun.join(found).join(UNDER),
        );
        fs::remove_file(&mark).ok();
        fs::remove_file(&found).ok();
        symlink(UNDER, &unread).expect("one worker's mark linked to itself");
        fs::write(&found, "").expect("and another's that reads");
        assert!(
            places.begun(UNDER) && !reaches(&places, "tern", DEEPER),
            "a mark that reads beside one that doesn't is a mark, to the share too"
        );
        fs::remove_file(&unread).expect("the link taken away");
        fs::remove_file(&found).expect("and the mark");
    }
    assert!(
        reaches(&places, "tern", DEEPER),
        "and reached once every mark reads"
    );
    // The quest tern was given is its own by the gift, whatever a
    // worker began.
    symlink(UNDER, &mark).expect("the mark linked to itself again");
    assert!(reaches(&places, "tern", GIVEN), "the quest given stands");
    assert!(
        asks.try_recv().is_err(),
        "the node is asked for none refused"
    );

    let lines = told();
    let said = unlooked(DEEPER, by, &format!("begun/osprey/{UNDER}"));
    assert!(
        lines.len() == 1 && lines[0].starts_with(&said) && lines[0].ends_with(REFUSED),
        "the log says which mark couldn't be looked at, and why: {lines:?}"
    );
}

// Our council's round 000053: where the fault is in the listing and in
// no one mark, the why named the quest asked for, which is the asker's
// word. So one folder that couldn't be listed was said once for each
// id an end chose, and could fill the ten lines a minute kept for
// marks unread ahead of another mark's.
#[tokio::test]
async fn begun_marks_that_cant_be_listed_are_one_mark_whichever_quest_is_asked_for() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (places, socket) = (kept(dir.path()), dir.path().join("node.sock"));
    let mut asks = answering_node(&socket, "what the plan says");
    let answering = Answering::new();
    let asking = (&answering, socket.as_path(), &places);
    let by = "5e551011";
    let begun = places.state.join("begun");

    // One worker's folder of marks that can't be looked into: a link
    // to itself. Every quest that isn't given to tern is refused by
    // it, one held nowhere here among them, and it is said once.
    fs::create_dir_all(&begun).expect("the workers' marks");
    symlink("osprey", begun.join("osprey")).expect("a worker's folder linked to itself");
    for quest in [DEEPER, UNDER, ABSENT] {
        refused(asking, quest, by).await;
    }
    let lines = told();
    let said = unlooked(DEEPER, by, "begun/osprey");
    assert!(
        lines.len() == 1 && lines[0].starts_with(&said) && lines[0].ends_with(REFUSED),
        "a folder of marks unread is one mark, named for itself: {lines:?}"
    );

    // The marks of every worker can't be listed: a file where their
    // folders are kept. It is another mark, and one again.
    fs::remove_file(begun.join("osprey")).expect("the link taken away");
    assert!(reaches(&places, "tern", DEEPER), "reached once it reads");
    fs::remove_dir_all(&begun).expect("the marks taken away");
    fs::write(&begun, "").expect("a file in their place");
    for quest in [UNDER, DEEPER, ABSENT] {
        refused(asking, quest, by).await;
    }
    assert!(reaches(&places, "tern", GIVEN), "the quest given stands");
    assert!(
        asks.try_recv().is_err(),
        "the node is asked for none refused"
    );
    let lines = told();
    let said = unlooked(UNDER, by, "begun");
    assert!(
        lines.len() == 2 && lines[1].starts_with(&said) && lines[1].ends_with(REFUSED),
        "marks that can't be listed are one mark, named for themselves: {lines:?}"
    );
}

// Our council's round 000053: the reach looks at the mark twice, and
// the walk's look was the only one a test met with a mark unread. The
// other is the one the mark is for: a quest a worker began is given
// to it, so the mark alone keeps it from anchoring what names it.
#[tokio::test]
async fn a_quest_tern_began_whose_mark_cant_be_looked_at_anchors_nothing_that_names_it() {
    const BEGUN: &str = "QEST-20261116-BEGUN1";
    const NAMES: &str = "QEST-20261116-NAMES1";
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (places, socket) = (kept(dir.path()), dir.path().join("node.sock"));
    let mut asks = answering_node(&socket, "what the plan says");
    let answering = Answering::new();
    let asking = (&answering, socket.as_path(), &places);
    let by = "5e551011";

    assert!(matches!(places.begin_for("tern", BEGUN), Ok(Begun::Taken)));
    quest(&places, BEGUN, Some(GIVEN));
    quest(&places, NAMES, Some(BEGUN));
    assert!(
        reaches(&places, "tern", BEGUN) && !reaches(&places, "tern", NAMES),
        "the quest tern began is its own, and anchors nothing that names it"
    );
    // Its mark is one no account opens: a link to itself.
    let mark = places.state.join("begun").join("tern").join(BEGUN);
    fs::remove_file(&mark).expect("the mark taken away");
    symlink(BEGUN, &mark).expect("and linked to itself");
    refused(asking, NAMES, by).await;
    assert!(
        reaches(&places, "tern", BEGUN),
        "the quest it began is its own by the gift still"
    );
    assert!(
        asks.try_recv().is_err(),
        "the node is asked for none refused"
    );

    let lines = told();
    let said = unlooked(NAMES, by, &format!("begun/tern/{BEGUN}"));
    assert!(
        lines.len() == 1 && lines[0].starts_with(&said) && lines[0].ends_with(REFUSED),
        "the log says which mark couldn't be looked at, and why: {lines:?}"
    );
}
