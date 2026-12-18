//! The tests of a start that names a folder this machine hasn't: one
//! that resumes a session is refused that folder, since pi would open
//! the session's log in home and ask whether to fork it there; one
//! that brings a session back naming no folder is refused nothing; a
//! cell's fresh one begun under another account's home, as an agents'
//! machine begins it, is refused that folder too; and any other fresh one
//! begins at home as it did, the log saying so.

use super::*;

/// The session the starts below resume.
const SESSION: &str = "s-x";

/// Skiff, holding what it starts with a stand-in holder in `dir`, its
/// fence running a command, and knowing [`SESSION`] as one that ended
/// on it, whose presence says it ran in `ran_in` where it says one.
fn skiff_knowing_one_ended(dir: &Path, ran_in: Option<&Path>) -> Shared<Memory> {
    let processes = Processes::Folder("/nowhere/proc".into());
    let mut link = holding_skiff(dir, Memory::default(), None, processes);
    runs_commands(&mut link, dir);
    link.client = Some(1);
    let mut ended = json!({
        "id": SESSION,
        "address": "KESTRL1",
        "machine": "skiff",
        "groups": [],
        "state": "ended",
        "at": "2026-11-18T08:00:00Z",
        "quest": "QEST-20261118-KESTRL",
    });
    if let Some(ran_in) = ran_in {
        ended["cwd"] = json!(ran_in);
    }
    let ended: Session = serde_json::from_value(ended).expect("a session");
    link.lock().state.set_sessions(vec![ended]);
    link
}

/// A start on skiff of `command`, naming `folder`.
fn on_skiff(command: &[&str], folder: Option<&Path>) -> Start {
    Start {
        folder: folder.map(Path::to_owned),
        command: command.iter().map(|&word| word.to_owned()).collect(),
        ..unfenced_pi(vec![Need::Machine("skiff".to_owned())], None)
    }
}

// A lead's order of 9 December 2026: a start naming a folder this
// machine hasn't began at home, said by nothing. Where its command
// resumed a session, pi found the session's log under another folder
// and asked, of a terminal nobody was at, whether to fork it into
// home, so the seat sat on that question. Asked at this node's own
// socket, such a start needs the folder it names, as a strict one
// does, and is refused it in the words placement reads as a miss.
#[tokio::test]
async fn a_resume_naming_a_folder_this_machine_lacks_is_refused_that_folder() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let link = skiff_knowing_one_ended(dir.path(), None);
    let gone = dir.path().join("gone");
    for resuming in [
        ["pi", "--session", SESSION].as_slice(),
        ["pi", "--session", SESSION, "--model", "a/b"].as_slice(),
    ] {
        match link.started(on_skiff(resuming, Some(&gone)), 0).await {
            Err(why) => assert!(
                start::lacks_folder(&why, "skiff", &gone),
                "{resuming:?} is refused the folder it names: {why}"
            ),
            other => panic!("{resuming:?} naming a folder skiff lacks is refused: {other:?}"),
        }
    }
    assert!(
        !dir.path().join("given").exists(),
        "and no holder was started for either"
    );
}

// A fresh start naming a folder this machine hasn't begins at home as
// it did, since refusing an agent's would send it to a machine with
// less room; the log says so once a start, so a day of them can be
// counted before any is refused.
#[tokio::test]
async fn the_log_says_a_fresh_start_began_at_home_for_want_of_its_folder() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let link = skiff_knowing_one_ended(dir.path(), None);
    let gone = dir.path().join("gone");
    let home = std::env::home_dir().expect("the tests run with a home");
    let before = crate::lines::said().len();
    let started = link.started(on_skiff(&["pi"], Some(&gone)), 0).await;
    let Ok(Response::Started(started)) = started else {
        panic!("a fresh start naming a folder skiff lacks starts: {started:?}");
    };
    assert_eq!(started.folder, home, "it begins at home");
    let said = crate::lines::said();
    let told = format!(
        "skiff has no folder {gone:?}, which a start names, so it begins in {}, its home",
        home.display()
    );
    assert_eq!(
        said[before..]
            .iter()
            .filter(|line| line.contains(&told))
            .count(),
        1,
        "the log says so once: {:?}",
        &said[before..]
    );
}

// What stays as it was. A resume naming a folder this machine has
// begins in it. One bringing a session back that names no folder is
// held to none: the node pins the folder the session ran in, and where
// that one is gone it begins at home, as before, since a rescue that
// is refused leaves its session closed.
#[tokio::test]
async fn a_resume_naming_a_folder_here_or_none_is_refused_nothing() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let gone = dir.path().join("gone");
    let link = skiff_knowing_one_ended(dir.path(), Some(&gone));
    let resuming = ["pi", "--session", SESSION];
    let there = link.started(on_skiff(&resuming, Some(dir.path())), 0).await;
    let Ok(Response::Started(there)) = there else {
        panic!("a resume naming a folder skiff has starts: {there:?}");
    };
    assert_eq!(there.folder, dir.path(), "it begins in the folder it names");
    // Its holder stands in for none that runs on, so the session is
    // the node's to bring back again.
    let home = std::env::home_dir().expect("the tests run with a home");
    let back = link.started(on_skiff(&resuming, None), 0).await;
    let Ok(Response::Started(back)) = back else {
        panic!("a session brought back naming no folder starts: {back:?}");
    };
    assert_eq!(
        back.folder, home,
        "one whose own folder is gone begins at home, as before"
    );
}

/// A cell's start of `command` on skiff, naming `folder`: in the agent
/// fence the node it was asked of placed it in, as only a cell's start
/// comes.
fn a_cells(command: &[&str], folder: Option<&Path>) -> Start {
    Start {
        work: Work {
            fence: Some(DeclaredFence {
                kind: FenceKind::Fence,
                from: FenceFrom::Default,
            }),
            ..work(vec![Need::Machine("skiff".to_owned())])
        },
        ..on_skiff(command, folder)
    }
}

/// How many lines the log gained since it held `before` that say a
/// start naming `named` fell to a home.
fn fell_home_since(before: usize, named: &Path) -> usize {
    let told = format!("skiff has no folder {named:?}, which a start names, so it begins in ");
    crate::lines::said()[before..]
        .iter()
        .filter(|line| line.contains(&told))
        .count()
}

// A lead's order of 10 December 2026: a cell's start on a room named a
// folder the room hadn't, was answered as started in the worker's
// home, and ran there with nothing saying so to its asker. Home stands
// in for a folder a start names because a checkout kept at the same
// place under its asker's home on each machine is found on either;
// under another account's home there is none of the asker's, so that
// reason never held there. Such a start is refused the folder it
// names, as a strict one is, with nothing begun; one naming a folder
// the room has, or none, begins as it did.
#[tokio::test]
async fn a_cells_start_begun_under_another_accounts_home_is_refused_a_folder_it_lacks() {
    for fences_held in [true, false] {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let (link, theirs) = skiff_apart(dir.path(), fences_held);
        declares_agent_fence(&link.declared, |_| {});
        let before = crate::lines::said().len();
        let elsewhere = dir.path().join("gone");
        for gone in [Path::new("src/gone"), elsewhere.as_path()] {
            match link.relayed("tern", a_cells(&["pi"], Some(gone))).await {
                Err(why) => assert!(
                    start::lacks_folder(&why, "skiff", gone),
                    "it is refused the folder it names: {fences_held} {why}"
                ),
                other => panic!("a cell's start naming {gone:?} is refused: {other:?}"),
            }
            assert_eq!(
                fell_home_since(before, gone),
                0,
                "and the log says of none that it fell to a home: {fences_held} {gone:?}"
            );
        }
        assert!(
            !dir.path().join("given").exists(),
            "and no holder was started for either: {fences_held}"
        );
        for (folder, began) in [
            (Some(Path::new("src/reef")), theirs.join("src").join("reef")),
            (None, theirs.clone()),
        ] {
            match link.relayed("tern", a_cells(&["pi"], folder)).await {
                Ok(Response::Started(started)) => assert_eq!(
                    started.folder, began,
                    "one naming a folder the room has, or none, begins as it did: {folder:?}"
                ),
                other => panic!("a cell's start naming {folder:?} starts: {other:?}"),
            }
        }
    }
}

// What stays as it was on a machine that begins sessions under another
// account's home. The person's own start comes there in no fence, and
// their launcher's start of a session on a machine names their quest's
// folder, which no machine has, leaning on home: it begins in the worker's
// home as it did, the log saying so, until that caller names none. And a
// session brought back carries the folder a node pinned as where it ran,
// never one its asker named, so it isn't strict: where that folder is gone
// it begins at home there too, since a rescue that is refused leaves its
// session closed.
#[tokio::test]
async fn the_persons_start_and_a_session_brought_back_still_begin_in_a_machines_home() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (link, theirs) = skiff_apart(dir.path(), false);
    declares_agent_fence(&link.declared, |_| {});
    let gone = Path::new("quests/shoal-gone");
    let before = crate::lines::said().len();
    match link.relayed("tern", on_skiff(&["pi"], Some(gone))).await {
        Ok(Response::Started(started)) => assert_eq!(
            started.folder, theirs,
            "the person's own, in no fence, begins in the worker's home"
        ),
        other => panic!("the person's start naming a folder skiff lacks starts: {other:?}"),
    }
    assert_eq!(fell_home_since(before, gone), 1, "and the log says so once");
    // Asked of the start itself, as its node pinned it: a relayed one
    // is judged a step sooner by whether its session ended here.
    let back = a_cells(&["pi", "--session", SESSION], Some(gone));
    let fence = Some(crate::declared::Kind::Fence);
    match link.start_here("skiff".to_owned(), back, fence, true).await {
        Ok(Response::Started(started)) => assert_eq!(
            started.folder, theirs,
            "a session brought back to a folder that is gone begins there too"
        ),
        other => panic!("a session brought back, held to no folder, starts: {other:?}"),
    }
}
