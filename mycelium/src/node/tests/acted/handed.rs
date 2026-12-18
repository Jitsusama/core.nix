//! An act whose row says it hands a file (`hands`): run with a
//! folder of its own named to it, and the file its last line names
//! taken as a send to the machine whose link brought the ask, for
//! the hypha this node holds of its asker there; refused before it
//! runs where the file could reach nobody, and ended in words where
//! its program left none to send.

use super::super::bulk_sent::line_to;
use super::super::runs_beside::{heard, refused};
use super::super::runs_dialled::{WORKER, a_machine_that_dialled};
use super::dialled::{ACT, ASKER, act_from};
use super::*;
use crate::acts::unhanded;
use crate::bulk::sends::Of;
use crate::link::dial::bulk::{Asked, Through, Unborne};

/// The hypha the asking session works, as its presence says it.
const HYPHA: &str = "QEST-20261216-KESTRL";

/// The file the cases' act leaves, and what it holds.
const NAME: &str = "0a1b2c3d.bundle";
const HELD: &str = "a bundle of one commit";

/// A program's words that leave [`HELD`] as [`NAME`] in the folder
/// named to them, say a line, and name the file on their last.
fn leaves_its_file() -> String {
    let sum = crate::bulk::lines::sum_of(HELD.as_bytes());
    let named = json!({"file": NAME, "bytes": HELD.len(), "sha256": sum, "commit": "0a1b2c3d"});
    format!("printf '%s' '{HELD}' > \"$MYCELIUM_ACT_HANDS/{NAME}\"; echo bundled; echo '{named}'")
}

/// A way in to [`WORKER`] that carries a bulk stream, over a
/// program that reads until its stream is let go and says nothing:
/// a send dialled over it stays in hand for as long as a case runs.
fn a_way_that_says_nothing() -> given::Line {
    let asked = |_: &str| {
        Ok(Asked {
            through: Through::Program(stored("sh")),
            words: vec!["-c".to_owned(), "cat >/dev/null".to_owned()],
            destination: format!("{WORKER}.example"),
        })
    };
    given::Line {
        words: None,
        by_file: true,
        pinned: Box::new(|| Some(WORKER.to_owned())),
        bulk: Some(Box::new(asked)),
    }
}

/// Has skiff hold [`WORKER`] as a machine that declares it lands a
/// bulk stream where `lands`, and nothing of that where not.
fn worker_declares(link: &Shared<Memory>, lands: bool) {
    let mut worker = fenced(WORKER, &[]);
    if let Some(declared) = &mut worker.declared
        && lands
    {
        declared.takes_bulk = crate::declared::TakesBulk::Said;
    }
    link.store.put_machine(&worker).expect("the worker is kept");
}

/// Skiff, which dialled [`WORKER`], declaring [`ACT`] as `script`
/// run by a shell, an act that hands a file. It keeps its state and
/// its holds under `dir`, holds the session at [`ASKER`] as working
/// [`HYPHA`] on the worker, which declares it lands a bulk stream,
/// and keeps a way to it that carries one, for as long as what is
/// given with it is kept.
fn a_machine_that_hands(dir: &Path, script: &str) -> (Shared<Memory>, given::Way) {
    let mut link = a_machine_that_dialled(dir);
    let said = fs::read(&link.declared).expect("skiff declares");
    let mut said: Value = serde_json::from_slice(&said).expect("it is JSON");
    said["acts"] = json!({ACT: {"runs": [stored("sh"), "-c", script], "hands": true}});
    fs::write(&link.declared, said.to_string()).expect("its acts are declared");
    let mut keeps = (*link.keeps)
        .clone()
        .expect("it says where it keeps its folders");
    keeps.state = dir.join("state");
    link.keeps = Arc::new(Ok(keeps));
    link.held = dir.join("held");
    worker_declares(&link, true);
    let asker = on_quest("s-asker", ASKER, WORKER, "busy", HYPHA);
    link.lock().state.set_sessions(vec![asker]);
    let way = link.run.ways.keeping(a_way_that_says_nothing());
    (link, way)
}

/// The folders skiff's runs hold under `dir`, each to leave a file
/// in.
fn run_folders(dir: &Path) -> Vec<PathBuf> {
    let Ok(held) = fs::read_dir(dir.join("state").join("handed")) else {
        return Vec::new();
    };
    held.map(|one| one.expect("a folder there").path())
        .collect()
}

/// The send of the cases' file to the worker, for the asker's hypha.
fn the_send() -> Of {
    Of {
        quest: HYPHA.to_owned(),
        session: format!("{NAME}.handed"),
        to: WORKER.to_owned(),
        pass: None,
    }
}

// A session on a worker asks an act of the machine that dialled it,
// and what it asks for is a file too large for an answer. No word of
// the ask says where the file goes and no word of the program does:
// the node that runs the act sends it to the machine its own link
// proved the ask came from, for the hypha it holds of the asker.
#[tokio::test]
async fn an_act_that_hands_a_file_runs_with_its_folder_named_and_its_node_sends_the_file() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (link, _way) = a_machine_that_hands(dir.path(), &leaves_its_file());

    let (on, said) = (link.run(act_from(WORKER, "skiff")).await).expect("skiff runs it");
    let (out, ended) = heard(said).await;

    assert_eq!(
        (on.as_str(), ended),
        ("skiff", Ran::Exited(0)),
        "an act that left the file it names didn't end well on skiff"
    );
    let out = String::from_utf8_lossy(&out).into_owned();
    assert!(
        out.starts_with("bundled\n{") && out.contains(NAME),
        "its asker hears other than all the act wrote, the line that names its file too: {out}"
    );
    let fared = link.run.sends.fared(&the_send());
    let fared: Vec<_> = fared.iter().flatten().collect();
    assert_eq!(
        fared
            .iter()
            .map(|part| (part.file.as_str(), part.bytes))
            .collect::<Vec<_>>(),
        [(format!("{NAME}.handed").as_str(), HELD.len() as u64)],
        "the file isn't taken as a send to the worker for its asker's hypha"
    );
    assert_eq!(
        (
            link.run.sends.in_hand(),
            hold::in_hand::counted(&dir.path().join("held"))
        ),
        (1, 1),
        "a file being sent isn't counted once among what skiff holds"
    );
    let folders = run_folders(dir.path());
    assert_eq!(
        folders.len(),
        1,
        "a send in hand keeps other than its run's one folder"
    );
    assert_eq!(
        fs::read_to_string(folders[0].join(NAME)).ok().as_deref(),
        Some(HELD),
        "the file lies elsewhere than in the folder named to the act, or as another"
    );
}

// What this node knows before the act runs refuses it then, so no
// program runs whose file could reach nobody: each in the words that
// name the cause, and no folder is made for it.
#[tokio::test]
async fn where_an_acts_file_goes_is_settled_by_the_node_before_it_runs_or_it_is_refused() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (link, way) = a_machine_that_hands(dir.path(), &leaves_its_file());
    let from_worker = json!({"from": WORKER});
    let settled = |from: Option<&str>, cell: Option<&str>, started: &Value| {
        link.hands(ACT, (from, cell), started).err()
    };
    let asker = Some(ASKER);

    assert_eq!(
        settled(None, asker, &json!({"from": "skiff"})),
        Some(unhanded::asked_here("skiff", ACT)),
        "an act asked on skiff itself has its file sent somewhere"
    );
    // An ask another node handed on came from that node, whatever
    // it says of where it was asked: the link proves the nearest
    // end alone.
    assert_eq!(
        settled(
            Some(WORKER),
            asker,
            &json!({"from": WORKER, "asked_on": "tern"})
        ),
        Some(unhanded::handed_on("skiff", ACT, WORKER)),
        "an act handed on for another machine has its file sent to the node that handed it on"
    );
    let no_hypha = Some(unhanded::no_hypha("skiff", ACT, WORKER));
    assert_eq!(
        settled(Some(WORKER), None, &from_worker),
        no_hypha,
        "an asker no session was proved for is of a hypha"
    );
    assert_eq!(
        settled(Some(WORKER), Some("7XK2PD"), &from_worker),
        no_hypha,
        "a session skiff holds nothing of is of a hypha"
    );
    link.lock()
        .state
        .set_sessions(vec![on_quest("s-asker", ASKER, "tern", "busy", HYPHA)]);
    assert_eq!(
        settled(Some(WORKER), asker, &from_worker),
        no_hypha,
        "a session of that address on tern lends its hypha to an ask from the worker"
    );
    link.lock().state.set_sessions(vec![on_quest(
        "s-asker",
        ASKER,
        WORKER,
        "busy",
        "../QEST-20261216-KESTRL",
    )]);
    assert_eq!(
        settled(Some(WORKER), asker, &from_worker),
        no_hypha,
        "a hypha that is no plain name is one a file is sent for"
    );
    link.lock()
        .state
        .set_sessions(vec![on_quest("s-asker", ASKER, WORKER, "busy", HYPHA)]);

    worker_declares(&link, false);
    assert_eq!(
        settled(Some(WORKER), asker, &from_worker),
        Some(unhanded::lands_none("skiff", ACT, WORKER)),
        "a file is sent to a machine that doesn't declare it lands a bulk stream"
    );
    worker_declares(&link, true);

    drop(way);
    let no_stream = Some(unhanded::no_stream("skiff", ACT, WORKER));
    assert_eq!(
        settled(Some(WORKER), asker, &from_worker),
        no_stream,
        "a file is sent to a machine skiff keeps no way to"
    );
    let way = (link.run.ways).keeping(line_to(WORKER, Err(Unborne::KeepsCopies)));
    assert_eq!(
        settled(Some(WORKER), asker, &from_worker),
        no_stream,
        "a file is sent over a way that carries no bulk stream"
    );
    drop(way);
    assert_eq!(
        run_folders(dir.path()),
        Vec::<PathBuf>::new(),
        "a folder was made for an act that was refused"
    );

    let _way = link.run.ways.keeping(a_way_that_says_nothing());
    let handing = link.hands(ACT, (Some(WORKER), asker), &from_worker);
    assert!(
        handing.is_ok(),
        "an act asked over the worker's own link by a session of a hypha skiff holds is refused"
    );
    assert_eq!(
        run_folders(dir.path()).len(),
        1,
        "an act that may run is given other than one folder"
    );
    drop(handing);
    assert_eq!(
        run_folders(dir.path()),
        Vec::<PathBuf>::new(),
        "the folder of an act that never ran stays"
    );
}

#[tokio::test]
async fn an_act_whose_file_could_reach_nobody_is_refused_and_nothing_of_it_runs() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let ran = dir.path().join("ran");
    let script = format!(": > '{}'; {}", ran.display(), leaves_its_file());
    let (link, _way) = a_machine_that_hands(dir.path(), &script);
    link.lock().state.set_sessions(Vec::new());
    let before = crate::lines::said().len();

    let why = refused(&link, act_from(WORKER, "skiff")).await;

    assert_eq!(
        why,
        unhanded::no_hypha("skiff", ACT, WORKER),
        "an act asked by a session skiff holds no hypha of is refused otherwise"
    );
    assert!(
        !ran.exists() && !link.runs.journal.exists(),
        "its program ran, or the record of runs keeps it"
    );
    assert!(
        crate::lines::said()[before..].contains(&format!("a run is refused: {why}")),
        "the log keeps nothing of the refusal as its asker heard it"
    );
    assert_eq!(
        (run_folders(dir.path()).len(), link.run.sends.in_hand()),
        (0, 0),
        "a folder or a send is kept for an act that was refused"
    );
}

// The act ran, so its asker hears all it wrote; and it is told the
// act ended well only once its file is taken as a send. A program
// that names no file, or one that doesn't lie in its folder as
// named, ends as an act that didn't start does, in the words that
// say why, and its folder goes before its asker hears.
#[tokio::test]
async fn an_act_that_ran_and_left_no_file_to_send_ends_in_words_and_its_folder_goes() {
    let sum = crate::bulk::lines::sum_of(HELD.as_bytes());
    let named = json!({"file": NAME, "bytes": HELD.len(), "sha256": sum});
    let leaves = format!("printf '%s' '{HELD}' > \"$MYCELIUM_ACT_HANDS/{NAME}\"");
    let cases = [
        (
            format!("{leaves}; echo bundled"),
            Ran::Failed(unhanded::unnamed("skiff", ACT)),
            "names no file",
        ),
        (
            format!("echo '{named}'"),
            Ran::Failed(unhanded::unlike(
                "skiff",
                ACT,
                NAME,
                "the folder of its run holds no such file",
            )),
            "names a file it never left",
        ),
        (
            format!("{leaves}; echo '{named}'; exit 3"),
            Ran::Exited(3),
            "ends otherwise than well",
        ),
    ];
    for (script, ends, which) in cases {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let (link, _way) = a_machine_that_hands(dir.path(), &script);

        let (_, said) = (link.run(act_from(WORKER, "skiff")).await).expect("skiff runs it");
        let (_, ended) = heard(said).await;

        assert_eq!(ended, ends, "an act that {which} ends otherwise");
        assert_eq!(
            (run_folders(dir.path()).len(), link.run.sends.in_hand()),
            (0, 0),
            "a folder or a send is kept for an act that {which}"
        );
    }
}
