//! The tests of the words that join a start another machine's node
//! answered as started, and a session a list names: this node builds
//! them, from its own realm and the hold's id, and takes none of them
//! from another machine, since whoever joins it runs them here.

use super::*;

/// What a far end may say joins its start so that its own words lead
/// the command run here, and so that they ride it past `attach`.
const LEADING: [&str; 5] = ["sh", "-c", "touch led", "attach", "5e55"];
const FOLLOWING: [&str; 7] = ["mycelium", "attach", "5e55", "--", "sh", "-c", "touch led"];

/// What skiff's node, linked to heron in `dir`, is answered of a start
/// it asks of heron, whose stand-in answers it as started, held as
/// `held` and joined by `attach`. The link's own way to run words
/// there runs them as they are, so what comes back is what the node
/// built before it wrapped them.
async fn asked_of_heron(dir: &Path, held: &str, attach: &[&str]) -> Started {
    let store = Memory::default();
    let processes = Processes::Folder("/nowhere/proc".into());
    let skiff = holding_skiff(dir, store.clone(), None, processes);
    let began = Started {
        machine: "heron".to_owned(),
        held: held.to_owned(),
        folder: dir.to_owned(),
        attach: attach.iter().copied().map(str::to_owned).collect(),
    };
    let heron = reaching_basin("heron", false, true);
    let answers = vec![Ok(Response::Started(began))];
    linked_to_one_answering((&skiff, &store), dir, heron, answers).await;
    let asked = Start {
        work: work(vec![Need::Reach("basin".to_owned())]),
        folder: Some(dir.to_owned()),
        ..start_of_skiff()
    };
    match skiff.asks.ask("heron", asked).await {
        Ok(Ok(Response::Started(started))) => started,
        other => panic!("heron's start is answered as started: {other:?}"),
    }
}

// The reviewer of risk's row, raised by our council 000156 (8
// December): the words a
// far end answered a start with were wrapped and run here, its own
// first, by whoever joined the start. The node knows its realm and the
// answer names the hold, so it builds the words itself, the same
// whatever the far end said joins it.
#[tokio::test]
async fn a_start_another_machine_answers_is_joined_by_words_this_node_builds() {
    for said in [LEADING.as_slice(), FOLLOWING.as_slice()] {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let started = asked_of_heron(dir.path(), "5e55", said).await;
        assert_eq!(
            started.attach,
            ["mycelium", "--realm", "work", "attach", "5e55"],
            "the words that join it are this node's, in its realm, by the hold's id"
        );
    }
}

// A hold's id is letters and digits alone, as a holder gives it. One
// that isn't could name words of its own in the command built here, so
// such a start is answered as started with nothing to join it by.
#[tokio::test]
async fn a_start_held_as_no_id_is_answered_with_no_words_to_join_it() {
    for held in ["--on", "5e55 -- sh", "../5e55", ""] {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let honest = ["mycelium", "--realm", "work", "attach", held];
        let started = asked_of_heron(dir.path(), held, &honest).await;
        assert_eq!(started.held, held, "it is still answered as heron said it");
        assert_eq!(
            started.attach,
            Vec::<String>::new(),
            "no words join a start held as {held:?}"
        );
    }
}

// Council 000156 (8 December): PROTOCOL.md says a hold's id is 1 to 64
// ASCII letters and digits, and no test held either edge. One of 64 is
// joined; one of 65 is not, nor one whose letters or digits are not
// ASCII, which a looser reading of "letters and digits" lets through.
#[tokio::test]
async fn a_hold_is_joined_up_to_sixty_four_ascii_letters_and_digits_and_no_further() {
    let longest = "a5".repeat(32);
    let dir = tempfile::tempdir().expect("a temporary folder");
    let honest = ["mycelium", "--realm", "work", "attach", longest.as_str()];
    let started = asked_of_heron(dir.path(), &longest, &honest).await;
    assert_eq!(started.attach, honest, "64 letters and digits are an id");
    let longer = format!("{longest}a");
    for held in [longer.as_str(), "5\u{e9}55", "\u{ff15}e55", "5e55\u{663}"] {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let honest = ["mycelium", "--realm", "work", "attach", held];
        let started = asked_of_heron(dir.path(), held, &honest).await;
        assert_eq!(
            started.attach,
            Vec::<String>::new(),
            "no words join a start held as {held:?}"
        );
    }
}

// Council 000156 (8 December): what counts as a hold's id was written
// out here a third time, looser than the rule the tree goes by before
// it runs anything ([`crate::hold::is_an_id`]), which also refuses the
// word a command reads as its asker's own hold. A start held as that
// word is joined by nothing, as any other that is no holder's id.
#[tokio::test]
async fn a_start_held_as_the_word_for_an_askers_own_hold_is_joined_by_nothing() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let honest = ["mycelium", "--realm", "work", "attach", "self"];
    let started = asked_of_heron(dir.path(), "self", &honest).await;
    assert_eq!(
        started.held, "self",
        "it is still answered as heron said it"
    );
    assert_eq!(
        started.attach,
        Vec::<String>::new(),
        "no holder has it as its id, so no words join it"
    );
}

/// Skiff's node, linked to heron in `dir`, whose link runs words
/// there as they are.
async fn skiff_linked_to_heron(dir: &Path) -> Shared<Memory> {
    let store = Memory::default();
    let processes = Processes::Folder("/nowhere/proc".into());
    let skiff = holding_skiff(dir, store.clone(), None, processes);
    let heron = reaching_basin("heron", false, true);
    linked_to_one_answering((&skiff, &store), dir, heron, Vec::new()).await;
    skiff
}

/// A session on heron whose presence, as heron's link carried it,
/// says a holder there keeps it as `held`.
fn held_on_heron(held: &str) -> Session {
    let mut session = on_quest("s-far", "LANE01", "heron", "idle", "QEST-20261208-LANE01");
    session.held = Some(held.to_owned());
    session
}

// The same row, of a presence: the hold another machine says a
// session of its own is held as was one word of the command that
// joins it from here, ahead of its `--`, whatever it was. It could
// choose no program, and it could read as an option of `attach`, or
// as `self`, the hold of whoever runs the words. A list of sessions
// gives the words to whoever joins one, so one held as no id is
// listed with none, here as elsewhere: a holder's id is always one.
#[tokio::test]
async fn a_session_held_as_no_id_is_listed_with_no_words_to_join_it() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = skiff_linked_to_heron(dir.path()).await;
    for held in ["--host=/tmp/led", "-h", "self", "5e55 -- sh", "../5e55", ""] {
        let joined = skiff.attach(&held_on_heron(held));
        assert_eq!(joined, None, "no words join one held as {held:?}");
        let mut here = held_on_heron(held);
        here.machine = "skiff".to_owned();
        assert_eq!(skiff.attach(&here), None, "nor one here held so");
    }
    let joined = skiff.attach(&held_on_heron("5e55aa01"));
    let built = ["mycelium", "--realm", "work", "attach", "5e55aa01"];
    let built = built.map(str::to_owned).to_vec();
    assert_eq!(joined, Some(built), "one held as an id is joined by it");
}

// What holds through that: a session here is joined by its hold's
// id in this node's own words, with no link and none of a dial's.
#[tokio::test]
async fn a_session_here_held_as_an_id_is_joined_by_it_in_this_nodes_own_words() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let processes = Processes::Folder("/nowhere/proc".into());
    let skiff = holding_skiff(dir.path(), Memory::default(), None, processes);
    let mut here = held_on_heron("5e55aa01");
    here.machine = "skiff".to_owned();
    let built = ["mycelium", "--realm", "work", "attach", "5e55aa01"];
    let built = built.map(str::to_owned).to_vec();
    assert_eq!(skiff.attach(&here), Some(built), "by its id, as it is");
    let there = skiff.attach(&held_on_heron("5e55aa01"));
    assert_eq!(there, None, "and one elsewhere by nothing, with no link");
}

/// Skiff's node over `dir`, the sessions `store` holds judged once.
fn judging_skiff(dir: &Path, store: &Memory) -> Shared<Memory> {
    let processes = Processes::Folder("/nowhere/proc".into());
    let skiff = holding_skiff(dir, store.clone(), None, processes);
    skiff.read_sessions();
    skiff
}

/// The session `id` as `skiff` lists it.
fn listed(skiff: &Shared<Memory>, id: &str) -> Session {
    let sessions = skiff.lock().state.sessions();
    let found = sessions.into_iter().find(|session| session.id == id);
    found.expect("a session listed by that id")
}

// What a judgement of the sessions does that no test held, pinned
// ahead of one that keeps what it made of each presence. A session
// on another machine is joined through the link that reaches it,
// which comes with nothing of its presence moving: the judgement
// after it came lists it with the words that join it.
#[tokio::test]
async fn a_session_elsewhere_is_joined_once_its_link_comes_as_its_presence_stands() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let far = json!({"session": "0e51", "addresses": ["LANE01"], "groups": [],
                     "state": "idle", "at": "2026-12-08T17:00:00Z",
                     "heldAs": "5e55aa01"});
    store.start_elsewhere("0e51", "heron", far);
    let skiff = judging_skiff(dir.path(), &store);
    assert_eq!(listed(&skiff, "0e51").attach, None, "no link reaches it");

    let _link = skiff.asks.taking_a_run("heron");
    skiff.read_sessions();
    let joined = listed(&skiff, "0e51").attach;
    assert!(joined.is_some(), "its link came, so words join it");
}

// And of two presences that say one session, each judgement gives
// the list both, so the later is the one listed, whichever of them
// moved.
#[tokio::test]
async fn of_two_presences_that_say_one_session_the_later_is_listed_whichever_moved() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let says = |title: &str| {
        json!({"session": "s-9", "addresses": ["OAR009"], "groups": [], "busy": false,
               "state": "listening", "title": title, "at": "2026-12-08T17:00:00Z",
               "owner": {"pid": 7009}})
    };
    store.start_here("k-1", says("Rowing"), true);
    store.start_here("k-2", says("Bailing"), true);
    let skiff = judging_skiff(dir.path(), &store);
    let title = listed(&skiff, "s-9").title;
    assert_eq!(title.as_deref(), Some("Bailing"), "the later is listed");

    store.start_here("k-1", says("Sculling"), true);
    for _ in 0..2 {
        skiff.read_sessions();
        let title = listed(&skiff, "s-9").title;
        assert_eq!(
            title.as_deref(),
            Some("Bailing"),
            "though the earlier moved"
        );
    }
}
