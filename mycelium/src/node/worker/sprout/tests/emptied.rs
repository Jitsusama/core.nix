//! A sprout asked on a cloud machine being emptied, one that says
//! `cordoned` as a taint it never takes work past: a lane with no
//! repository that names no machine begins on a cloud machine beside
//! it that a sprout there may name, and the log says why; one that
//! names a folder of its asker's tree, or the machine itself, is
//! refused in words that name no flag and end on what its asker can
//! do, as is one from a hold that may sprout nothing looser than
//! strict and one no machine beside takes, among them one whose agent
//! fence runs no command. A lane asked on a machine beside begins
//! there as asked; one that tolerates the mark, one on a machine that
//! would only rather not, and one on a worker that costs nothing are
//! left to the judge that places every start.

use super::super::super::super::Shared;
use super::beside::{a_machine, skiff_beside_machines, sprouts};
use super::unlike::{counted, keeps_in};
use super::*;
use crate::declared::{Declared, Effect, Kind, Taint};
use crate::placement::CORDONED;

/// Has `machine` declare whether it is a `cloud` machine, one that
/// costs money, and the mark of a machine being emptied as `effect`.
pub(super) fn marked(machine: &Shared<Memory>, cloud: bool, effect: Effect) {
    let mut said = crate::declared::read(&machine.declared).expect("it declares");
    said.costs_money = cloud;
    said.taints.push(Taint {
        key: CORDONED.to_owned(),
        effect,
        why: "it is being emptied".to_owned(),
    });
    let said = serde_json::to_vec(&said).expect("JSON");
    fs::write(&machine.declared, said).expect("written");
}

/// Keeps the record of `name` on `skiff` with `change` made to what
/// it declares.
fn declares(skiff: &Shared<Memory>, name: &str, change: impl FnOnce(&mut Declared)) {
    let mut one = (skiff.store.machines().into_iter())
        .find(|one| one.name == name)
        .expect("its record");
    change(one.declared.as_mut().expect("it declares"));
    skiff.store.put_machine(&one).expect("its record is kept");
}

/// A lane with no repository, naming no machine.
fn with_no_repository() -> Value {
    json!({"words": ["plan the trip"], "folder": "none"})
}

// A lane with no repository is nowhere yet, so one a session on a
// cloud machine being emptied sprouts begins on a cloud machine
// beside, one a sprout there may name, and never on the one that
// made its asker's machine: its start names no machine, where one
// naming its asker's own, which takes no work, is refused.
#[tokio::test]
async fn a_lane_with_no_repository_asked_on_a_machine_being_emptied_begins_beside_it() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, given, _) = skiff_beside_machines(dir.path());
    let tern = skiff.asks.starting_as("tern", "7e7e7e7e");
    let wren = skiff.asks.starting_as("wren", "3e3e3e3e");
    let kestrel = skiff.asks.starting_as("kestrel", "0f0f0f0f");
    marked(&skiff, true, Effect::Never);
    let sprouted = match sprouts(&skiff, with_no_repository()).await {
        Ok(sprouted) => sprouted,
        Err(why) => panic!("a lane with no repository begins beside skiff: {why}"),
    };
    let asked = match sprouted.machine.as_str() {
        "tern" => tern.lock().expect("what tern was asked").clone(),
        "wren" => wren.lock().expect("what wren was asked").clone(),
        other => panic!("it begins on tern or wren, the cloud machines beside: {other}"),
    };
    let [start] = asked.as_slice() else {
        panic!("{} is asked one start: {asked:?}", sprouted.machine);
    };
    let own = start.folder.as_deref().and_then(crate::sprout::own_id);
    assert!(
        own.is_some(),
        "named a folder of the lane's own, by a sprout's id: {start:?}"
    );
    assert_eq!(
        start.zone, None,
        "and no zone, so no tree is cut: {start:?}"
    );
    assert!(
        kestrel.lock().expect("what kestrel was asked").is_empty(),
        "the machine that made skiff is asked nothing"
    );
    assert!(!given.exists(), "and nothing is started on skiff");
    let line = format!(
        "4UHC5Q in 5e551011 sprouts a lane on {}, with no repository, since skiff is being \
         emptied",
        sprouted.machine
    );
    let log = crate::lines::said();
    assert!(
        log.contains(&line),
        "the log says where the lane went and why: {log:?}"
    );
}

// A folder of the asker's tree is on its own machine alone, so a lane
// asked in one there can begin nowhere else: refused, never begun
// beside, in words that name no flag past the mark and end on what
// the asker can do.
#[tokio::test]
async fn a_lane_in_its_askers_tree_on_a_machine_being_emptied_is_refused_with_what_to_do() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, given, _) = skiff_beside_machines(dir.path());
    let tern = skiff.asks.starting_as("tern", "7e7e7e7e");
    let wren = skiff.asks.starting_as("wren", "3e3e3e3e");
    marked(&skiff, true, Effect::Never);
    let refused = sprouts(&skiff, json!({"words": ["plan the trip"]}))
        .await
        .expect_err("a lane in the asker's tree begins nowhere while skiff is emptied");
    assert_eq!(
        refused,
        format!(
            "skiff is being emptied and 5e551011's tree is on it alone, so nothing sprouts in \
             {}: sprout with no repository (--in none), or ask again once its session has \
             moved",
            dir.path().canonicalize().expect("the folder").display()
        ),
        "it says why nothing begins in the folder asked, and ends on what its asker can do"
    );
    assert!(
        !refused.contains("--tolerate"),
        "and names no flag past the mark: {refused}"
    );
    assert!(
        tern.lock().expect("what tern was asked").is_empty(),
        "tern is asked nothing"
    );
    assert!(
        wren.lock().expect("what wren was asked").is_empty(),
        "wren is asked nothing"
    );
    assert!(!given.exists(), "and nothing is started on skiff");
}

// A machine an asker names is never changed for another: a lane
// asked on the machine being emptied, by its name, is refused.
#[tokio::test]
async fn a_lane_that_names_the_machine_being_emptied_is_refused_and_never_moved() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, given, _) = skiff_beside_machines(dir.path());
    let tern = skiff.asks.starting_as("tern", "7e7e7e7e");
    let wren = skiff.asks.starting_as("wren", "3e3e3e3e");
    marked(&skiff, true, Effect::Never);
    let asked = json!({"words": ["plan the trip"], "on": "skiff", "folder": "none"});
    let refused = sprouts(&skiff, asked)
        .await
        .expect_err("a lane that names skiff begins nowhere while it is emptied");
    assert_eq!(
        refused,
        "skiff is being emptied, so 5e551011 sprouts nothing on it by name: name no machine \
         and no repository (--in none), or a machine beside it with a zone (--on MACHINE \
         --zone ZONE)",
        "it says the machine named takes nothing, and what to do"
    );
    assert!(
        tern.lock().expect("what tern was asked").is_empty(),
        "tern is asked nothing"
    );
    assert!(
        wren.lock().expect("what wren was asked").is_empty(),
        "wren is asked nothing"
    );
    assert!(!given.exists(), "and nothing is started on skiff");
}

// A strict lane begins on no machine beside, so a hold that may
// sprout nothing looser has nowhere to begin one while its own
// machine is emptied, and is told so, not that it sprouts below
// itself. It is refused for its fence as it is on a machine that
// stays, so it is counted as that refusal is.
#[tokio::test]
async fn a_strict_holds_lane_on_a_machine_being_emptied_is_refused_until_it_has_moved() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (mut skiff, given, _) = skiff_beside_machines(dir.path());
    let state = dir.path().join("state");
    keeps_in(&mut skiff, &state);
    let tern = skiff.asks.starting_as("tern", "7e7e7e7e");
    crate::hold::say_fenced(&skiff.held, "5e551011", Kind::Strict).expect("said strict");
    marked(&skiff, true, Effect::Never);
    let refused = sprouts(&skiff, with_no_repository())
        .await
        .expect_err("a strict hold's lane begins nowhere while skiff is emptied");
    assert!(
        refused.ends_with(
            "so its lane would be strict, which no machine beside skiff begins, and that one \
             is being emptied: ask again once 5e551011's session has moved"
        ),
        "it says to ask again once the hold's session has moved: {refused}"
    );
    assert_eq!(
        counted(&state),
        [("socket:sprout-fence".to_owned(), 1)],
        "counted as a sprout refused for its hold's fence"
    );
    assert!(
        tern.lock().expect("what tern was asked").is_empty(),
        "tern is asked nothing"
    );
    assert!(!given.exists(), "and nothing is started on skiff");
}

// Only a cloud machine a sprout may name takes the lane: where the
// one cloud machine beside is the one that made the asker's, which
// no sprout names, the lane is refused and that machine asked
// nothing.
#[tokio::test]
async fn a_lane_no_cloud_machine_beside_takes_is_refused_and_asks_nothing() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, given, _) = skiff_beside_machines(dir.path());
    let tern = skiff.asks.starting_as("tern", "7e7e7e7e");
    let kestrel = skiff.asks.starting_as("kestrel", "0f0f0f0f");
    for name in ["tern", "wren"] {
        declares(&skiff, name, |said| said.costs_money = false);
    }
    marked(&skiff, true, Effect::Never);
    let refused = sprouts(&skiff, with_no_repository())
        .await
        .expect_err("no cloud machine a sprout may name is beside skiff");
    assert_eq!(
        refused,
        "skiff is being emptied and no machine beside it that a sprout on it may name takes \
         a lane now, so 5e551011 sprouts nothing: ask again once one does, or once its \
         session has moved",
        "it says no machine beside takes the lane, and what to do"
    );
    assert!(
        kestrel.lock().expect("what kestrel was asked").is_empty(),
        "the machine that made skiff is asked nothing"
    );
    assert!(
        tern.lock().expect("what tern was asked").is_empty(),
        "tern, no cloud machine, is asked nothing"
    );
    assert!(!given.exists(), "and nothing is started on skiff");
}

// The lane is a held start of an agent's, so it goes only where the
// agent fence runs a command, as every such start does: the one
// cloud machine beside whose fence runs none is asked nothing.
#[tokio::test]
async fn a_lane_is_sent_to_no_machine_beside_whose_agent_fence_runs_nothing() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, given, _) = skiff_beside_machines(dir.path());
    let tern = skiff.asks.starting_as("tern", "7e7e7e7e");
    declares(&skiff, "wren", |said| said.costs_money = false);
    declares(&skiff, "tern", |said| {
        let fences = said.fence.as_mut().expect("it declares its fences");
        let agents = fences.get_mut(&Kind::Fence).expect("the agent fence");
        agents.runs.clear();
    });
    marked(&skiff, true, Effect::Never);
    let refused = sprouts(&skiff, with_no_repository())
        .await
        .expect_err("the one cloud machine beside runs nothing in the agent fence");
    assert_eq!(
        refused,
        "skiff is being emptied and no machine beside it that a sprout on it may name takes \
         a lane now, so 5e551011 sprouts nothing: ask again once one does, or once its \
         session has moved",
        "refused as a lane no machine beside takes, with what to do"
    );
    assert!(
        tern.lock().expect("what tern was asked").is_empty(),
        "tern is asked nothing"
    );
    assert!(!given.exists(), "and nothing is started on skiff");
}

// A lane asked on a machine beside begins nowhere near the one being
// emptied, so it begins there as asked: in a tree cut for its zone,
// or with no repository.
#[tokio::test]
async fn a_lane_asked_on_a_machine_beside_one_being_emptied_begins_there_as_asked() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, given, _) = skiff_beside_machines(dir.path());
    let tern = skiff.asks.starting_as("tern", "7e7e7e7e");
    let wren = skiff.asks.starting_as("wren", "3e3e3e3e");
    marked(&skiff, true, Effect::Never);
    let asked = json!({"words": ["plan the trip"], "on": "tern", "zone": "areas/rows"});
    let sprouted = sprouts(&skiff, asked).await.expect("it sprouts on tern");
    assert_eq!(sprouted.machine, "tern", "in a tree tern cuts for the zone");
    let asked = json!({"words": ["plan the trip"], "on": "wren", "zone": "none"});
    let sprouted = sprouts(&skiff, asked).await.expect("it sprouts on wren");
    assert_eq!(sprouted.machine, "wren", "with no repository, on wren");
    let starts = |asks: &Mutex<Vec<_>>| asks.lock().expect("what it was asked").len();
    assert_eq!(
        (starts(&tern), starts(&wren)),
        (1, 1),
        "each machine named is asked its one start"
    );
    assert!(!given.exists(), "and nothing is started on skiff");
}

// A lane that says it tolerates the mark, and one on a machine that
// would only rather take no work, begin where they were asked: the
// judge that places every start weighs both, and neither is sent on.
#[tokio::test]
async fn a_lane_that_tolerates_the_mark_or_meets_one_only_preferred_begins_where_asked() {
    for tolerates in [true, false] {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let (skiff, given, _) = a_machine(dir.path(), "skiff");
        let mut asked = with_no_repository();
        if tolerates {
            marked(&skiff, true, Effect::Never);
            asked["tolerates"] = json!([CORDONED]);
        } else {
            marked(&skiff, true, Effect::PreferNot);
        }
        let sprouted = match sprouts(&skiff, asked).await {
            Ok(sprouted) => sprouted,
            Err(why) => panic!("tolerating the mark ({tolerates}), it begins on skiff: {why}"),
        };
        assert_eq!(
            sprouted.machine, "skiff",
            "tolerating the mark ({tolerates}), it begins where it was asked"
        );
        assert!(
            given.exists(),
            "tolerating the mark ({tolerates}), its start is made on skiff"
        );
        let log = crate::lines::said();
        assert!(
            !log.iter()
                .any(|said| said.contains("since skiff is being emptied")),
            "tolerating the mark ({tolerates}), the log says of no lane sent on: {log:?}"
        );
    }
}

// A worker that costs nothing keeps what was lent with it, which no
// cloud machine may reach, so its lanes are sent nowhere: the judge
// that places every start refuses one while it is emptied.
#[tokio::test]
async fn a_lane_on_a_worker_that_costs_nothing_is_sent_nowhere_while_it_is_emptied() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, given, _) = skiff_beside_machines(dir.path());
    let tern = skiff.asks.starting_as("tern", "7e7e7e7e");
    let wren = skiff.asks.starting_as("wren", "3e3e3e3e");
    marked(&skiff, false, Effect::Never);
    let refused = sprouts(&skiff, with_no_repository())
        .await
        .expect_err("skiff takes no work while it is emptied");
    assert_eq!(
        refused,
        "nowhere: skiff refuses: it is being emptied; work that names no machine goes \
         wherever one takes it",
        "refused by the judge that places every start, in its words"
    );
    assert!(
        tern.lock().expect("what tern was asked").is_empty(),
        "tern is asked nothing"
    );
    assert!(
        wren.lock().expect("what wren was asked").is_empty(),
        "wren is asked nothing"
    );
    assert!(!given.exists(), "and nothing is started on skiff");
}

// A lane that asks for the strict fence begins on no machine beside
// either, so while its own machine is emptied it has nowhere to
// begin, and is told that and why, not that it sprouts below itself.
#[tokio::test]
async fn a_lane_that_asks_for_the_strict_fence_on_a_machine_being_emptied_is_refused() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, given, _) = skiff_beside_machines(dir.path());
    let tern = skiff.asks.starting_as("tern", "7e7e7e7e");
    marked(&skiff, true, Effect::Never);
    let asked = json!({"words": ["plan the trip"], "folder": "none", "fence": "strict"});
    let refused = sprouts(&skiff, asked)
        .await
        .expect_err("a lane asked strict begins nowhere while skiff is emptied");
    assert!(
        refused.starts_with("its sprout asks for the strict fence, so its lane would be strict")
            && refused.ends_with("ask again once 5e551011's session has moved"),
        "it says what it asked and to ask again once the session has moved: {refused}"
    );
    assert!(
        tern.lock().expect("what tern was asked").is_empty(),
        "tern is asked nothing"
    );
    assert!(!given.exists(), "and nothing is started on skiff");
}
