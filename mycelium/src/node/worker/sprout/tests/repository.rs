//! A lane sprouted in a tree cut of another repository: a cell names
//! the repository, as a tree's record spells one, and the machine it
//! begins on cuts it a tree of its own checkout of that repository,
//! by the program it declares for one. On the cell's own machine,
//! where it names the repository as its folder; on a machine beside,
//! where it names it as its zone. A machine that declares no such
//! program is asked nothing, and the refusal names those that do. A
//! checkout's folder outside the asker's tree stays refused, ending
//! on the sprout that names the repository.

use super::super::super::super::Shared;
use super::beside::{a_machine, fenced_by, skiff_beside_machines, sprouts};
use super::*;
use crate::declared::{Effect, Kind};
use crate::placement::FenceKind;
use crate::placement::tests::taken::heard_at;

/// The repository each case names, as a cell says it, and as a start
/// carries it: its host whole, every letter small.
const SAID: &str = "github:Owner/Skiff";
const CARRIED: &str = "github.com:owner/skiff";

/// Has the record `skiff` keeps of the machine `name` declare
/// `program` as its way to cut a tree of a repository, as that
/// machine's node would say it.
fn declares_one(skiff: &Shared<Memory>, name: &str, program: &Path) {
    let machines = skiff.store.machines();
    let mut one = (machines.into_iter())
        .find(|one| one.name == name)
        .expect("its record is kept");
    let mut said = serde_json::to_value(&one.declared).expect("JSON");
    said["trees"]["repository"] = json!(program);
    one.declared = serde_json::from_value(said).expect("what a machine declares");
    skiff.store.put_machine(&one).expect("its record is kept");
}

/// Has `machine` itself declare `program` so, in the file its node
/// reads what it declares from.
pub(super) fn declares_one_here(machine: &Shared<Memory>, program: &Path) {
    let kept = fs::read(&machine.declared).expect("what it declares");
    let mut said: Value = serde_json::from_slice(&kept).expect("JSON");
    said["trees"]["repository"] = json!(program);
    fs::write(&machine.declared, said.to_string()).expect("written");
}

/// A start's tree as a build from before `repository` reads one.
#[derive(serde::Deserialize)]
struct TreeBefore {
    name: String,
    zone: PathBuf,
}

/// The words the stand-in holder was given after `program`, where it
/// was given it: the tree's name and what it is cut of.
pub(super) fn cut_as(given: &Path, program: &Path) -> Option<(String, String)> {
    let kept = fs::read_to_string(given).ok()?;
    let within = kept.lines().skip_while(|word| *word != "--within").nth(1)?;
    let words: Vec<String> = serde_json::from_str(within).ok()?;
    let at = (words.iter()).position(|word| Path::new(word) == program)?;
    Some((words.get(at + 1)?.clone(), words.get(at + 2)?.clone()))
}

// A cell on a cloud machine whose work was in another repository
// could begin no cell in it: a folder outside its hold's tree is
// refused, and a zone names a path of the one many-zoned checkout.
// So it names the repository, and a machine beside its own that
// declares how cuts a tree of its own checkout of it: the start
// carries the repository in one spelling the node makes, names no
// folder, and is a sprout's own at the agent fence, as one for a
// zone is.
#[tokio::test]
async fn a_sprout_beside_naming_a_repository_begins_in_a_tree_that_machine_cuts_of_it() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, given, _) = skiff_beside_machines(dir.path());
    let tern = skiff.asks.starting_as("tern", "7e7e7e7e");
    declares_one(&skiff, "tern", &dir.path().join("cut-of"));

    let asked = json!({"words": ["hello"], "on": "tern", "zone": SAID});
    let sprouted = sprouts(&skiff, asked).await.expect("it sprouts on tern");

    assert_eq!(sprouted.machine, "tern", "on the machine it named");
    let asked = tern.lock().expect("what tern was asked").clone();
    let [start] = asked.as_slice() else {
        panic!("tern is asked one start: {asked:?}");
    };
    assert_eq!(
        (start.folder.as_deref(), start.zone.as_deref()),
        (None, Some(Path::new(CARRIED))),
        "carrying the repository as the node spells one, and no folder of skiff's"
    );
    assert_eq!(
        start.work.fence.as_ref().map(|fence| fence.kind),
        Some(FenceKind::Fence),
        "declaring the agent fence, as a lane in a tree cut for a zone does: {start:?}"
    );
    assert!(
        start.strict && crate::sprout::is_a_sprouts(&start.command),
        "strict, by a sprout's own command: {start:?}"
    );
    assert!(!given.exists(), "and nothing is started on skiff");
}

// A machine that declares no way to cut a repository's tree would
// begin the lane in its sessions' home, where its guard ends it, its
// asker told it sprouted. So it is asked nothing, and the refusal
// names the machines beside that declare one, or says none does.
#[tokio::test]
async fn a_sprout_beside_naming_a_repository_asks_no_machine_that_declares_no_way_to_cut_one() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, given, _) = skiff_beside_machines(dir.path());
    let tern = skiff.asks.starting_as("tern", "7e7e7e7e");
    let wren = skiff.asks.starting_as("wren", "3e3e3e3e");
    let on_wren = || json!({"words": ["hello"], "on": "wren", "zone": SAID});

    let none_does = sprouts(&skiff, on_wren()).await;
    assert_eq!(
        none_does.map(|started| started.held),
        Err(format!(
            "wren declares no way to cut a tree of a repository, so 5e551011 sprouts nothing \
             in {CARRIED} there: no machine a sprout here may name declares one"
        )),
        "where no machine beside declares one"
    );
    declares_one(&skiff, "tern", &dir.path().join("cut-of"));
    let tern_does = sprouts(&skiff, on_wren()).await;
    assert_eq!(
        tern_does.map(|started| started.held),
        Err(format!(
            "wren declares no way to cut a tree of a repository, so 5e551011 sprouts nothing \
             in {CARRIED} there: it could be tern, named with --on"
        )),
        "where tern does"
    );
    for (machine, asked) in [("tern", tern), ("wren", wren)] {
        assert!(
            asked.lock().expect("what it was asked").is_empty(),
            "{machine} is asked nothing"
        );
    }
    assert!(!given.exists(), "and nothing is started on skiff");
}

// The word a start carries is given to a program, so it has a most
// bytes it may be, which holds any host with the longest owner and
// name a forge takes: one at the bound is carried, and one a byte
// past it is no repository to the node, which asks no machine.
#[tokio::test]
async fn a_repository_spelled_past_the_most_bytes_is_no_repository_and_asks_no_machine() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, given, _) = skiff_beside_machines(dir.path());
    let tern = skiff.asks.starting_as("tern", "7e7e7e7e");
    declares_one(&skiff, "tern", &dir.path().join("cut-of"));
    let spelled = |bytes: usize| {
        let owned = "github.com:owner/";
        format!("{owned}{}", "s".repeat(bytes - owned.len()))
    };

    let past = json!({"words": ["hello"], "on": "tern", "zone": spelled(161)});
    let refused = sprouts(&skiff, past).await.expect_err("one byte past");
    assert!(
        refused.contains("a repository, as <host>:<owner>/<repo>, or no repository, as `none`"),
        "refused as naming neither a zone nor a repository: {refused}"
    );
    assert!(
        tern.lock().expect("what tern was asked").is_empty(),
        "and tern is asked nothing"
    );

    let most = json!({"words": ["hello"], "on": "tern", "zone": spelled(160)});
    sprouts(&skiff, most).await.expect("one at the most");
    let asked = tern.lock().expect("what tern was asked").clone();
    assert_eq!(
        asked.first().and_then(|start| start.zone.clone()),
        Some(PathBuf::from(spelled(160))),
        "one at the most is carried whole"
    );
    assert!(!given.exists(), "and nothing is started on skiff");
}

// On its own machine a cell names the repository where it would name
// a folder. The machine cuts a tree of it by the program it declares
// for one, given the tree's name and the repository as the node
// spells one, and the lane begins at the agent fence, a sprout of
// its asker's hold. Its answer says the tree by what it was cut of,
// under `repository`, beside a zone that is the empty path: a build
// from before the key reads no tree without a zone, and would take
// a start that began for one that failed; and a reader that joins a
// zone onto a folder must meet no repository there.
#[tokio::test]
async fn a_sprout_naming_a_repository_begins_here_in_a_tree_its_machine_cuts_of_it() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (mut skiff, given, cut) = a_machine(dir.path(), "skiff");
    skiff.holds_kept = Some(dir.path().join("kept"));
    let program = dir.path().join("cut-of");
    declares_one_here(&skiff, &program);

    let asked = json!({"words": ["hello"], "folder": SAID});
    let sprouted = sprouts(&skiff, asked).await.expect("it sprouts here");

    assert_eq!(sprouted.machine, "skiff", "on its asker's machine");
    let Some((name, of)) = cut_as(&given, &program) else {
        let words = fs::read_to_string(&given).unwrap_or_default();
        panic!("its start cuts a tree by the program declared for a repository: {words}");
    };
    assert!(
        crate::sprout::is_sprout_id(&name) && of == CARRIED,
        "a tree of a name the node made, of the repository as it spells one: {name} {of}"
    );
    assert_eq!(
        cut_as(&given, &cut),
        None,
        "and not by the program that cuts a zone's"
    );
    assert_eq!(
        fenced_by(&given),
        Some("FENCED=fence"),
        "at its agent fence"
    );
    let said = serde_json::to_value(&sprouted.tree).expect("JSON");
    assert_eq!(
        said,
        json!({"name": name, "zone": "", "repository": CARRIED}),
        "and its answer says the tree by its repository, beside an empty zone"
    );
    let before: TreeBefore = serde_json::from_value(said).expect("a build from before reads it");
    assert_eq!(before.name, name, "by the name it was cut");
    assert_eq!(
        Path::new("/work").join(&before.zone),
        Path::new("/work"),
        "and a folder it joins that zone onto is that folder, unchanged"
    );
    assert_eq!(
        skiff.starts.sprouted("skiff").get(&sprouted.held),
        Some(&"5e551011".to_owned()),
        "a sprout of its asker's hold, which a sweep ends with it"
    );
}

// A machine that declares no way to cut one begins nothing in its
// sessions' home in a tree's place: the sprout is refused, naming
// this machine first and ending on what its asker can do.
#[tokio::test]
async fn a_sprout_naming_a_repository_is_refused_here_where_its_machine_declares_no_way() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, given, _) = a_machine(dir.path(), "skiff");

    let asked = json!({"words": ["hello"], "folder": SAID});
    let refused = sprouts(&skiff, asked).await;

    assert_eq!(
        refused.map(|started| started.held),
        Err(format!(
            "skiff declares no way to cut a tree of a repository, so 5e551011 sprouts nothing \
             in {CARRIED} there: no machine a sprout here may name declares one"
        )),
        "naming the machine, the repository and that none beside declares one"
    );
    assert!(!given.exists(), "and nothing is started");
}

// A cloud machine being emptied begins nothing new in a tree it
// would cut, and moves no lane its asker placed by naming where: the
// sprout is refused, ending on the machine beside that could cut it
// and on asking again.
#[tokio::test]
async fn a_sprout_naming_a_repository_is_refused_here_while_its_machine_is_emptied() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, given, _) = a_machine(dir.path(), "skiff");
    emptied::marked(&skiff, true, Effect::Never);
    declares_one_here(&skiff, &dir.path().join("cut-of"));

    let asked = json!({"words": ["hello"], "folder": SAID});
    let refused = sprouts(&skiff, asked).await;

    assert_eq!(
        refused.map(|started| started.held),
        Err(format!(
            "skiff is being emptied, so 5e551011 sprouts nothing in a tree cut on it for \
             {CARRIED}: name a machine beside it with --on, or ask again once its session \
             has moved"
        )),
        "naming the machine, and what its asker can do"
    );
    assert!(!given.exists(), "and nothing is started");
}

// A tree a machine cuts is begun at its agent fence or not at all,
// so a hold the node doesn't itself say is looser than strict
// sprouts none, here as beside: its lane would be strict, which no
// machine begins in a tree it cuts.
#[tokio::test]
async fn a_sprout_naming_a_repository_is_refused_a_hold_the_node_says_no_looser_than_strict() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, given, _) = a_machine(dir.path(), "skiff");
    declares_one_here(&skiff, &dir.path().join("cut-of"));
    crate::hold::say_fenced(&skiff.held, "5e551011", Kind::Strict).expect("said strict");

    let asked = json!({"words": ["hello"], "folder": SAID});
    let refused = sprouts(&skiff, asked).await.expect_err("a strict hold");

    assert!(
        refused.starts_with("this node says 5e551011 runs strictly fenced, so its lane would be")
            && refused.contains("begins in a tree it cuts"),
        "as one beside is refused: {refused}"
    );
    assert!(!given.exists(), "and nothing is started");
}

// A sprout that asks for the strict fence is a strict hold's lane
// to that judge, so one naming a repository is refused as that hold
// is, saying what it asked, and no tree is cut.
#[tokio::test]
async fn a_sprout_naming_a_repository_that_asks_for_the_strict_fence_is_refused() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, given, _) = a_machine(dir.path(), "skiff");
    declares_one_here(&skiff, &dir.path().join("cut-of"));

    let asked = json!({"words": ["hello"], "folder": SAID, "fence": "strict"});
    let refused = sprouts(&skiff, asked).await.expect_err("asked strict");

    assert!(
        refused.starts_with("its sprout asks for the strict fence, so its lane would be strict")
            && refused.contains("begins in a tree it cuts"),
        "as a strict hold is refused: {refused}"
    );
    assert!(!given.exists(), "and nothing is started");
}

// A hold whose tree is cut of a repository works in it, which the
// node keeps with its lines. Its lane that names nothing, placed on
// a machine beside, begins there in a tree of the same repository,
// so the new cell stands in the work its asker stands in.
#[tokio::test]
async fn a_lane_placed_beside_begins_in_a_tree_cut_of_the_repository_its_askers_tree_was() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (mut skiff, given, _) = skiff_beside_machines(dir.path());
    let tern = skiff.asks.starting_as("tern", "7e7e7e7e");
    let wren = skiff.asks.starting_as("wren", "3e3e3e3e");
    for beside in ["tern", "wren"] {
        declares_one(&skiff, beside, &dir.path().join("cut-of"));
    }
    // Its hold stands in its sessions' home, and skiff would rather
    // take no work beside two machines heard lately.
    skiff.launches_home = Some(dir.path().to_owned());
    for one in skiff.store.machines() {
        if matches!(one.name.as_str(), "tern" | "wren") {
            let heard = heard_at(one, jiff::Timestamp::now());
            skiff.store.put_machine(&heard).expect("its record is kept");
        }
    }
    emptied::marked(&skiff, true, Effect::PreferNot);
    skiff.holds_kept = Some(dir.path().join("kept"));
    let cut = json!({"name": "lane-of-skiff", "zone": "", "repository": CARRIED});
    let cut = serde_json::from_value(cut).expect("a tree cut of a repository");
    (skiff.kept_holds().say_tree("5e551011", &cut)).expect("the hold's tree is kept");

    let asked = json!({"words": ["plan the trip"]});
    let sprouted = sprouts(&skiff, asked).await.expect("it begins beside");

    let asked = match sprouted.machine.as_str() {
        "tern" => tern.lock().expect("what tern was asked").clone(),
        "wren" => wren.lock().expect("what wren was asked").clone(),
        other => panic!("it begins on tern or wren, which the placing ranks first: {other}"),
    };
    let [start] = asked.as_slice() else {
        panic!("{} is asked one start: {asked:?}", sprouted.machine);
    };
    assert_eq!(
        (start.folder.as_deref(), start.zone.as_deref()),
        (None, Some(Path::new(CARRIED))),
        "in a tree cut there of its asker's repository, and no folder of skiff's"
    );
    assert!(!given.exists(), "and nothing is started on skiff");
}

// A repository's word is a path of two parts too, so a folder its
// asker's tree holds by that very name is meant before the word, as
// one named `none` is: the lane begins in that folder, and no tree
// is cut.
#[tokio::test]
async fn a_folder_named_as_a_repository_in_its_holds_tree_is_meant_before_the_word() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, given, _) = a_machine(dir.path(), "skiff");
    let program = dir.path().join("cut-of");
    declares_one_here(&skiff, &program);
    let named = dir.path().join(SAID);
    fs::create_dir_all(&named).expect("a folder of that name");
    let named = fs::canonicalize(&named).expect("it is there");

    let asked = json!({"words": ["hello"], "folder": SAID});
    let sprouted = sprouts(&skiff, asked).await.expect("it sprouts here");

    assert_eq!(sprouted.folder, named, "in the folder so named");
    assert_eq!(cut_as(&given, &program), None, "and no tree is cut");
}
