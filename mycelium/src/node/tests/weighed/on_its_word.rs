//! A session's own carry to a worker machine beside the one it runs
//! on, of a quest the machine that made both gave that machine
//! nothing of: made on its own machine's word, with that maker
//! saying nothing.
//!
//! Until this a session carried itself only to a machine its maker
//! had said was given its quest, so with the maker's node silent a
//! quest it gave one machine alone could go nowhere. Skiff here
//! keeps kestrel as the machine that made it and holds no link with
//! it at all: kestrel answers nothing from before the carry is
//! asked until it is told. Heron stands beside skiff as a worker
//! machine, and kestrel never said it was given the quest. The
//! cases hold skiff's node to three things: the quest is shown to
//! be its realm's before heron is asked anything, heron is asked
//! first with the session still running, and only its yes lets the
//! carry be kept and told.

use super::*;

/// A README that names the realm skiff's node is of.
pub(super) const OF_THE_REALM: &str = "---\nrealm: work\n---\n# Carried\n";

/// Lays `readme` as the README of the quest skiff's session is held
/// in, in the store of quests skiff keeps in `dir`.
pub(in crate::node::tests) fn quest_reads(dir: &Path, readme: &str) {
    let quest = dir.join("places").join("quests").join(QUEST);
    fs::create_dir_all(&quest).expect("the quest's folder");
    fs::write(quest.join("README.md"), readme).expect("its README");
}

#[tokio::test]
async fn a_session_carries_itself_on_its_machines_word_to_a_machine_its_maker_gave_nothing() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let machine = skiff_given_a_session_alone(dir.path(), &store).await;
    quest_reads(dir.path(), OF_THE_REALM);
    let mut asks = weighs_beside(&machine, "heron", Some(WEIGHED)).await;
    let before = crate::lines::said().len();
    let said = session_asks(&machine, carry_to("heron")).await;
    stopped(&machine);
    assert_eq!(
        said,
        json!({"Ok": {"Carrying": {"quest": QUEST, "to": "heron"}}}),
        "its node carries it on, kestrel having said nothing of heron"
    );
    let asked = handed(&mut asks).await.expect("heron is asked first");
    let command = &asked["asked"]["Weigh"]["start"]["command"];
    assert_eq!(
        (
            &command[3],
            &command[4],
            &command[5],
            &command[6],
            &command[8]
        ),
        (
            &json!("pi-carry"),
            &json!(QUEST),
            &json!("skiff"),
            &json!("01b2"),
            &json!("7WRKR1")
        ),
        "with the arrival its carry will ask, as its session's own: {asked}"
    );
    let told = told_its_session(dir.path());
    let [steer] = told.as_slice() else {
        panic!("its session is told once, after heron's yes: {told:?}");
    };
    assert_eq!(
        (&steer["act"], &steer["to"], &steer["by"]),
        (&json!("ordered-carry"), &json!("heron"), &json!("7WRKR1")),
        "told to carry itself to heron: {steer}"
    );
    let kept = fs::read_to_string(dir.path().join("carries.jsonl")).expect("the carry is kept");
    // The carry goes on by itself and may have kept how it went since.
    let first = kept.lines().next().expect("the carry's own line");
    let line: Value = serde_json::from_str(first).expect("a JSON line");
    assert_eq!(
        (&line["from"], &line["to"], &line["quest"], &line["itself"]),
        (
            &json!("skiff"),
            &json!("heron"),
            &json!(QUEST),
            &json!(true)
        ),
        "and its carry is kept: {line}"
    );
    let on_its_word =
        format!("7WRKR1 in 5e551011 asks its own carry to heron for {QUEST}, on skiff's own word");
    assert!(
        crate::lines::said()[before..].contains(&on_its_word),
        "the log says on whose word it goes"
    );
}

// One realm: a quest that names another realm, keeps its documents
// home, or has no README here to say either goes on no word of this
// machine's own, and the machine beside is asked nothing of it.
#[tokio::test]
async fn a_quest_not_shown_to_be_its_realms_goes_on_no_machines_own_word_and_asks_nothing() {
    let stays = "skiff doesn't carry 7WRKR1: its node finds it on no hypha its realm shares, so \
                 nothing shows its words may leave: start a new session on heron instead";
    for readme in [
        None,
        Some("# A quest whose README names no realm\n"),
        Some("---\nrealm: personal\n---\n"),
        Some("---\nrealm: work\ndocuments: home\n---\n"),
    ] {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let store = Memory::default();
        let machine = skiff_given_a_session_alone(dir.path(), &store).await;
        if let Some(readme) = readme {
            quest_reads(dir.path(), readme);
        }
        let mut asks = weighs_beside(&machine, "heron", Some(WEIGHED)).await;
        let said = session_asks(&machine, carry_to("heron")).await;
        stopped(&machine);
        assert_eq!(
            said["Err"].as_str(),
            Some(stays),
            "refused in the one line a carry is, for {readme:?}: {said}"
        );
        assert!(stays.chars().count() < 240, "in under 240 characters");
        assert!(
            asks.try_recv().is_err(),
            "heron is asked nothing: {readme:?}"
        );
        assert!(untold(dir.path()), "and nothing is told or kept");
    }
}

#[tokio::test]
async fn a_no_from_the_machine_asked_on_its_neighbours_word_tells_the_session_nothing() {
    const NO: &str = r#"{"Err":"heron would start no arrival for skiff: it holds that quest"}"#;
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let machine = skiff_given_a_session_alone(dir.path(), &store).await;
    quest_reads(dir.path(), OF_THE_REALM);
    let mut asks = weighs_beside(&machine, "heron", Some(NO)).await;
    let said = session_asks(&machine, carry_to("heron")).await;
    stopped(&machine);
    let refused = "7WRKR1 isn't carried to heron, and still runs on skiff: heron was asked first \
                   whether it would let its arrival, and didn't say it would: heron would start \
                   no arrival for skiff: it holds that quest";
    assert_eq!(
        said["Err"].as_str(),
        Some(refused),
        "heron's no refuses the carry, in its words: {said}"
    );
    assert!(
        handed(&mut asks).await.is_some(),
        "heron was asked, with the session still running"
    );
    assert!(untold(dir.path()), "and nothing is told or kept");
}

// A machine that doesn't say its launcher makes an arrival a session
// is carried no session, on the word of the machine beside it or any
// other: the session would end on skiff and start nowhere.
#[tokio::test]
async fn a_machine_that_declares_no_arrival_is_carried_no_session_on_its_neighbours_word() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let machine = skiff_given_a_session_alone(dir.path(), &store).await;
    quest_reads(dir.path(), OF_THE_REALM);
    let mut heron = (store.machines().into_iter())
        .find(|one| one.name == "heron")
        .expect("skiff holds heron's facts");
    let mut declares = serde_json::to_value(heron.declared.take()).expect("written");
    if let Some(declares) = declares.as_object_mut() {
        declares.remove("arrives_fenced");
    }
    heron.declared = Some(serde_json::from_value(declares).expect("read again"));
    store.put_machine(&heron).expect("what it says now is kept");
    let mut asks = weighs_beside(&machine, "heron", Some(WEIGHED)).await;
    let said = session_asks(&machine, carry_to("heron")).await;
    stopped(&machine);
    assert!(said["Err"].is_string(), "it is refused: {said}");
    assert!(asks.try_recv().is_err(), "heron is asked nothing");
    assert!(untold(dir.path()), "and nothing is told or kept");
}
