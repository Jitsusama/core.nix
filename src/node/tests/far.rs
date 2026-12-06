//! The tests of a start another machine's node answered as started:
//! what this node, which asked it, says on its own log where no session
//! of it is ever present there.

use super::*;

/// The quest of the cell whose starts these tests ask.
const QUEST: &str = "QEST-20261118-KESTRL";

/// The start tern's stand-in answers the ask it holds as `held` with.
fn began_on_tern(dir: &Path, held: &str) -> Started {
    Started {
        machine: "tern".to_owned(),
        held: held.to_owned(),
        folder: dir.to_owned(),
        attach: Vec::new(),
    }
}

/// The fence a machine that fences agents declares for them, as skiff
/// and tern both do here, so an agent's start on tern lands no looser
/// than it would on skiff and is relayed there.
fn fencing_agents() -> BTreeMap<crate::declared::Kind, crate::declared::Doors> {
    use crate::declared::Kind;
    let said = fenced("skiff", &[]).declared.and_then(|said| said.fence);
    let doors = said.and_then(|mut fences| fences.remove(&Kind::Strict));
    BTreeMap::from([(Kind::Fence, doors.expect("it fences strictly"))])
}

/// Skiff's node in `dir`, keeping what it hears in `store`, linked to
/// tern, whose stand-in answers the starts relayed to it as started, in
/// turn, as each of `holds`, with the session of the cell on [`QUEST`]
/// that asks present on skiff.
async fn skiff_asking_tern(dir: &Path, store: &Memory, holds: &[&str]) -> Shared<Memory> {
    use crate::declared::Declared;
    let processes = Processes::Folder("/nowhere/proc".into());
    let mut skiff = holding_skiff(dir, store.clone(), None, processes);
    let here = Declared {
        fence: Some(fencing_agents()),
        ..Declared::default()
    };
    skiff.declared = dir.join("declared.json");
    fs::write(&skiff.declared, serde_json::to_vec(&here).expect("JSON")).expect("declared");
    let mut tern = reaching_basin("tern", false, true);
    let said = tern.declared.get_or_insert_with(Declared::default);
    said.fence = Some(fencing_agents());
    let began = |held: &&str| Ok(Response::Started(began_on_tern(dir, held)));
    let answers = holds.iter().map(began).collect();
    linked_to_one_answering((&skiff, store), dir, tern, answers).await;
    skiff.lock().state.set_sessions(vec![asker()]);
    skiff
}

/// The session of the cell on [`QUEST`] that asks, present on skiff.
fn asker() -> Session {
    on_quest("s-asker", "KESTRL1", "skiff", "idle", QUEST)
}

/// Asks `skiff`'s node for a start of `command` pinned to tern: as the
/// cell on [`QUEST`], whose its book keeps it as, or as the person where
/// `person`. What tern's node answered.
async fn started_on_tern(skiff: &Shared<Memory>, command: &[&str], person: bool) -> Started {
    let asked = Start {
        work: work(vec![Need::Machine("tern".to_owned())]),
        command: command.iter().map(|&word| word.to_owned()).collect(),
        ..start_of_skiff()
    };
    let by = if person {
        (By::Person, None)
    } else {
        let by = By::Agent(crate::declared::Kind::None);
        (by, Some("s-asker".to_owned()))
    };
    let started = skiff.counted(by, asked, 0, Whither::Placed, None).await;
    let Ok(Response::Started(started)) = started else {
        panic!("tern's node answers {command:?} as started: {started:?}");
    };
    started
}

/// The lines skiff's log holds of the start held as `held`.
fn said_of(held: &str) -> Vec<String> {
    let held = format!("held as {held}");
    crate::lines::said()
        .into_iter()
        .filter(|line| line.contains(&held))
        .collect()
}

// PUR3W9 3f740a7c, 6 December: four starts asked of home's node for a
// room were each answered as started, no session of any was ever present,
// and home's log held no line of them, so nothing but the asker's own
// watching told a start that came to nothing from one at work. The node
// that asked says it once, a sprout's patience on, naming the machine,
// the hold and the quest, and ends nothing. It says none of a start
// whose session it saw there, nor of one that was to show none so soon:
// a program that is no agent's, and a session resumed, which waits its
// turn (council 000061 F1, F3, F13, F18).
#[tokio::test]
async fn a_start_answered_elsewhere_whose_session_is_never_present_is_said_once() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let holds = ["5e55", "5e56", "5e57", "5e58", "5e59"];
    let skiff = skiff_asking_tern(dir.path(), &store, &holds).await;
    let started = started_on_tern(&skiff, &["pi"], false).await;
    assert_eq!(started, began_on_tern(dir.path(), "5e55"));
    // One whose session is present there, one the person asked, one of
    // a program that is no agent's and one that resumes a session.
    started_on_tern(&skiff, &["pi"], false).await;
    started_on_tern(&skiff, &["pi"], true).await;
    started_on_tern(&skiff, &["true"], true).await;
    started_on_tern(&skiff, &["pi", "--session", "s-asker"], true).await;
    let mut shown = on_quest("s-shown", "KESTRL2", "tern", "idle", QUEST);
    shown.held = Some("5e56".to_owned());
    {
        // Told to each watch, as the node tells what it reads.
        let mut inner = skiff.lock();
        for event in inner.state.set_sessions(vec![asker(), shown]) {
            inner.send_all(&event);
        }
    }
    // Each watch begins before the clock is stopped and moved on.
    tokio::task::yield_now().await;
    tokio::time::pause();
    tokio::time::sleep(SPROUT_PRESENT_WITHIN / 2).await;
    assert!(said_of("5e5").is_empty(), "nothing is said early");
    tokio::time::sleep(SPROUT_PRESENT_WITHIN).await;
    let said = said_of("5e55");
    let [line] = &said[..] else {
        panic!("it is said once, the patience over: {said:?}");
    };
    let patience = format!("{}s on", SPROUT_PRESENT_WITHIN.as_secs());
    for names in ["on tern", "held as 5e55", QUEST, &patience, "ended nothing"] {
        assert!(line.contains(names), "it names {names}: {line}");
    }
    // The person's is said too, as no cell's.
    let said = said_of("5e57");
    let [line] = &said[..] else {
        panic!("the person's is said once: {said:?}");
    };
    assert!(!line.contains("asked for"), "it names no quest: {line}");
    // Each is said the once, however long none is present after, and
    // the others never.
    tokio::time::sleep(SPROUT_PRESENT_WITHIN * 3).await;
    skiff.each_minute();
    assert_eq!(
        said_of("5e5").len(),
        2,
        "and never again: {:?}",
        said_of("5e5")
    );
    for (held, why) in [
        ("5e56", "its session was seen there"),
        ("5e58", "it starts no session"),
        ("5e59", "one resumed waits its turn"),
    ] {
        assert!(said_of(held).is_empty(), "{why}, so nothing is said of it");
    }
    tokio::time::resume();
}
