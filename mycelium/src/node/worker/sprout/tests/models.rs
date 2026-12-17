//! A worker's session's sprout that says which models the person
//! named: its lane's session is handed them in a seed, behind a
//! sprout's own guard below its asker's hold as beside it, and only
//! where the node keeps what that asker says of the person; what
//! the log says where it keeps none of them, or where the lane is
//! handed no seed that holds them; and that a list of any other
//! shape is no sprout.
//!
//! A session runs a model other than its usual one only where the
//! person named it, and a lane a cell started for that work was told
//! nothing of what the person named to its asker.

use super::beside::{a_machine, skiff_beside_machines, sprouts};
use super::made_as::{SEED, on_tern, seed_of, sprouts_own};
use super::typed::{asks_as, its_harness, stands};
use super::*;

/// The key a sprout says the models under, and its seed holds them
/// under.
const KEY: &str = crate::wire::PersonsModel::KEY;

/// The id one sprout below names for its lane's quest to be made
/// under, and another as the quest its lane works.
const QUEST: &str = "QEST-20261207-K3STR1";

/// What a sprout is refused in where its models are of any other
/// shape, whole.
const REFUSED: &str = "`persons_model` on a sprout takes a list of one to eight {\"model\": a \
                       model's name in small letters, \"at\": when the person typed it, in \
                       milliseconds}, so nothing was started: say it so, or leave it out";

/// What the node's log says, after naming the asker, of the models
/// said by a process it can't tell is its session's harness.
const DROPPED: &str = "said which models the person named, and none of it is kept: the node \
                       can't tell the asking process is one its pi started itself that may \
                       still gain privileges, which it can tell of no fenced command, and of \
                       no process where the kernel doesn't say; its sprout goes on as one \
                       that said nothing of the models the person named";

/// What the node's log says, after naming the asker, of the models
/// said from a hold whose terminals nothing counted.
const UNCOUNTED: &str = "asked a sprout from a hold that counts no terminals joined to it, as \
                         one whose holder is from before the count, so nothing is kept of how \
                         that hold stood, nor of the models it said the person named";

/// What the node's log says, after naming the asker, of the models
/// a lane that names the quest it works is handed none of.
const QUESTED: &str = "sprouts a lane and says which models the person named: its lane works \
                       a hypha the sprout names, and a session started so is handed no seed \
                       to hold them, so its session is told of none";

/// What the node's log says of the models a sprout at its own
/// socket said, where its command hands its session no seed of the
/// shape that holds them.
const OWN_UNSEEDED: &str = "a sprout at the node's own socket said which models the person \
                            named, and its command hands its session no seed that holds them, \
                            so its session is told of none";

/// Two models the person named, and when they typed each.
fn named() -> Value {
    json!([
        {"model": "opus", "at": 1_795_000_000_000_i64},
        {"model": "claude-fable-5-2", "at": 1_795_000_000_500_i64},
    ])
}

/// Has the hold `5e551011` under `dir` count one terminal joined,
/// and this process, which asks, be one its pi started by itself and
/// fenced in nothing: the asker a node keeps the person's words of.
fn asked_by_its_harness(dir: &Path) {
    stands(dir, 1, None);
    asks_as(dir, &its_harness());
}

/// How many of `logged` are `line`, said of the cell 4UHC5Q in its
/// hold.
fn times(logged: &[String], line: &str) -> usize {
    let line = format!("4UHC5Q in 5e551011 {line}");
    logged.iter().filter(|said| **said == line).count()
}

// A cell's harness carries which models the person named to the
// session it starts, and a worker socket's sprout took no word of
// them. The lane's session is handed them as the id for its quest
// is: in a seed of the first shape, behind a sprout's own command,
// and nowhere else of its start, which a machine beside reads no
// name of.
#[tokio::test]
async fn a_lane_beside_is_handed_the_models_its_asker_said_the_person_named_in_its_seed_alone() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, given, _book) = skiff_beside_machines(dir.path());
    asked_by_its_harness(dir.path());
    let tern = skiff.asks.starting_as("tern", "7e7e7e7e");
    let words = ["tidy", "the", "rows"];
    for more in [
        json!({KEY: named()}),
        json!({KEY: named(), "quest_as": QUEST}),
    ] {
        sprouts(&skiff, on_tern(&words, &more))
            .await
            .unwrap_or_else(|why| panic!("saying {more}, it sprouts on tern: {why}"));
    }
    let starts = tern.lock().expect("what tern was asked").clone();
    let [models, under] = starts.as_slice() else {
        panic!("tern is asked two starts: {starts:?}");
    };

    let seed = seed_of(&models.command).expect("a lane whose asker named models is handed a seed");
    let id = seed["id"].clone();
    assert_eq!(
        seed,
        json!({"v": 1, "words": "tidy the rows", "from": "4UHC5Q", "id": id, KEY: named()}),
        "of the first shape, its words as asked, the cell that asked and the models as said"
    );
    assert!(
        crate::sprout::is_a_sprouts(&models.command),
        "its command is a sprout's own, which a machine beside can tell: {models:?}"
    );
    let said = serde_json::to_value(models).expect("a start is JSON");
    assert_eq!(
        (said.get(KEY), said["asked"].get(KEY)),
        (None, None),
        "its start has no such key, nor has what it says of its asking: {said}"
    );
    let asked = models.asked.as_ref().expect("it says who asked");
    assert_eq!(
        asked.words,
        Some(crate::sprout::hash_of("tidy the rows", "")),
        "it is counted by its seed's words and link, which the models move nothing of"
    );
    assert_eq!(
        asked.asker.as_ref().map(|stood| stood.joined),
        Some(1),
        "beside how its asking hold stood, as the node read it"
    );
    let seed = seed_of(&under.command).expect("a seed");
    assert_eq!(
        (&seed["quest_as"], &seed[KEY]),
        (&json!(QUEST), &named()),
        "one that names the id for its quest too is handed both in the one seed: {seed}"
    );
    assert!(!given.exists(), "nothing was started on skiff");
}

// Below its asker's hold a lane whose asker named models runs a
// sprout's own command, the models in its seed, as one naming the
// id for its quest holds that id there.
#[tokio::test]
async fn a_lane_below_its_hold_whose_asker_named_models_runs_a_sprouts_own_command_with_them() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, given, _book) = a_machine(dir.path(), "skiff");
    asked_by_its_harness(dir.path());

    sprouts(
        &skiff,
        json!({"words": ["tidy", "the", "rows"], KEY: named()}),
    )
    .await
    .expect("a lane whose asker named models begins below its hold");

    let command = sprouts_own(&given);
    let seed = seed_of(&command).expect("a seed");
    let id = seed["id"].clone();
    assert_eq!(
        seed,
        json!({"v": 1, "words": "tidy the rows", "from": "4UHC5Q", "id": id, KEY: named()}),
        "its holder's command hands its session the models in a seed of the first shape"
    );
    assert!(
        crate::sprout::is_a_sprouts(&command),
        "and is a sprout's own, word for word: {command:?}"
    );
}

/// What the log said while `sprouting`, the sprout of one `how`,
/// ran to its end, which starts all the same: its holder, which
/// keeps `given`, is handed no model.
async fn handed_none<Lane>(
    sprouting: impl Future<Output = Result<Lane, String>>,
    given: &Path,
    how: &str,
) -> Vec<String> {
    let before = crate::lines::said().len();
    sprouting
        .await
        .unwrap_or_else(|why| panic!("one {how} sprouts all the same: {why}"));
    let logged = crate::lines::said().split_off(before);
    let ran = fs::read_to_string(given).expect("the holder was started");
    assert!(!ran.contains(KEY), "one {how} is handed no model: {ran}");
    logged
}

// A command a session fenced reaches the socket as its harness
// does, and a model writes its commands, so a model could name
// itself the person's choice. The models are kept only of a process
// that session's pi started itself and fenced in nothing, as what
// was typed is: of any other the lane starts as one that said none,
// its seed holding no model, and the log says which words went.
#[tokio::test]
async fn a_lane_keeps_the_models_only_from_a_process_its_pi_started_unfenced() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, given, _book) = a_machine(dir.path(), "skiff");
    stands(dir.path(), 1, None);
    let asked = json!({"words": ["tidy", "the", "rows"], KEY: named()});
    for (how, status) in not_its_harness() {
        asks_as(dir.path(), &status);
        let logged = handed_none(sprouts(&skiff, asked.clone()), &given, how).await;
        assert_eq!(
            times(&logged, DROPPED),
            1,
            "said once of one {how}: {logged:?}"
        );
    }
}

// How a hold stood and what its session said of the person are
// kept together or not at all, so of a hold whose holder is from
// before the count the models go with the rest, said in the one
// line, its seed holding none; and a lane that names the quest it
// works makes none, so it is handed no seed of the shape a harness
// reads them of, and the log says its session is told of none.
#[tokio::test]
async fn a_lane_handed_no_seed_that_holds_the_models_starts_and_the_log_says_it_is_told_of_none() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, given, _book) = a_machine(dir.path(), "skiff");
    asks_as(dir.path(), &its_harness());
    let words = ["tidy", "the", "rows"];
    for (how, counted, more, line) in [
        ("from a hold nothing counts", false, json!({}), UNCOUNTED),
        ("naming its quest", true, json!({"quest": QUEST}), QUESTED),
    ] {
        if counted {
            stands(dir.path(), 1, None);
        }
        let mut asked = json!({"words": words, KEY: named()});
        let said = asked.as_object_mut().expect("an object");
        said.extend(more.as_object().expect("an object").clone());
        let logged = handed_none(sprouts(&skiff, asked), &given, how).await;
        assert_eq!(
            times(&logged, line),
            1,
            "said once of one {how}: {logged:?}"
        );
        let ran = fs::read_to_string(&given).expect("the holder was started");
        let last = ran.lines().rfind(|word| word.starts_with(SEED));
        assert_eq!(
            last.is_some(),
            !counted,
            "only one naming its quest is handed no seed, and this is one {how}: {ran}"
        );
    }
}

// A list read in part would hand a session fewer models than the
// person named with nothing said, so one of any other shape is no
// sprout: it is refused whole, in the words that say the shape, and
// nothing starts.
#[tokio::test]
async fn a_lane_whose_models_are_of_any_other_shape_is_refused_whole_and_nothing_starts() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, given, _book) = a_machine(dir.path(), "skiff");
    asked_by_its_harness(dir.path());
    let one = json!({"model": "opus", "at": 1});
    for other in [
        json!([]),
        json!(vec![one.clone(); 9]),
        json!([{"model": "o".repeat(65), "at": 1}]),
        json!([{"model": "Opus", "at": 1}]),
        json!([{"model": "opus", "at": -1}]),
        json!([{"model": "opus", "at": 1.5}]),
        json!([{"model": "opus", "at": 1, "by": "the person"}]),
        json!([{"model": "opus"}]),
        json!(["opus"]),
        json!(one),
        json!(null),
    ] {
        let asked = json!({"words": ["tidy", "the", "rows"], KEY: other});
        let refused = sprouts(&skiff, asked.clone()).await.err();
        assert_eq!(
            refused.as_deref(),
            Some(REFUSED),
            "wanted {asked} refused in the words that say the shape"
        );
    }
    assert!(!given.exists(), "nothing was started");
}

/// Each word a node's starter is given, in order, for a sprout a
/// process proved `01b2`'s asks at the node's own socket from a hold
/// that counts one terminal, saying the models the person named, and
/// what the node's log said meanwhile. The process is one that
/// session's pi started itself, or with `fenced` one it fenced, and
/// with `hypha` the sprout names it as the one its lane works. The
/// node is stopped once the words are read.
#[cfg(target_os = "linux")]
async fn told_at_its_own_socket(fenced: bool, hypha: Option<&str>) -> (Vec<String>, Vec<String>) {
    use super::typed::at_its_own_socket_given;
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("mycelium").join("work.sock");
    let store = Memory::default();
    let (mut node_given, given) = sprouting(dir.path(), &socket, None);
    let logs = dir.path().join("logs");
    node_given.logs.clone_from(&logs);
    let (stop, node) = at_its_own_socket_given(dir.path(), &socket, &store, node_given).await;
    asker::proved_as_its_pis(dir.path(), &socket, &store, &logs).await;
    stands(dir.path(), 1, None);
    if fenced {
        let status = format!("Name:\tmycelium\nPPid:\t{P4242}\nNoNewPrivs:\t1\n");
        asks_as(dir.path(), &status);
    }
    let whole = move || {
        let told = fs::read_to_string(&given).unwrap_or_default();
        let ended = told.ends_with("\npi\n");
        ended.then(|| told.lines().map(str::to_owned).collect::<Vec<_>>())
    };
    let mut sprout = json!({"words": ["review", "harbour#12"], "on": "skiff",
                            "folder": dir.path().join("harbour"), KEY: named()});
    if let Some(hypha) = hypha {
        sprout["quest"] = json!(hypha);
    }
    let before = crate::lines::said().len();
    let asked = json!({"Sprout": sprout});
    let told = asked_until(&socket, asked, "its starter was told a command", whole).await;
    let logged = crate::lines::said().split_off(before);
    stop.send(())
        .expect("wanted the node running still, to be stopped");
    node.await.expect("the node's task").expect("the node ends");
    (told, logged)
}

// Every session on the person's own machine asks its node's own
// socket, where a sprout took no word of the models either. The
// node reads the asking hold there as it does at a worker socket,
// and hands the lane's session the models on the same terms: in its
// seed, from a process that session's pi started itself, and none
// from one it fenced, the log saying which words went. Held to
// Linux, as every case of a start at the node's own socket: off it
// no such sprout starts.
#[cfg(target_os = "linux")]
#[tokio::test]
async fn a_sprout_at_the_nodes_own_socket_hands_its_session_the_models_on_the_same_terms() {
    let (told, _logged) = told_at_its_own_socket(false, None).await;
    let seed = seed_of(&told).expect("wanted a seed among the words its starter was told");
    assert_eq!(
        (&seed["v"], &seed[KEY]),
        (&json!(1), &named()),
        "wanted the models in a seed of the first shape: {seed}"
    );
    let holding = told.iter().filter(|word| word.contains(KEY)).count();
    assert_eq!(holding, 1, "wanted them in its seed alone: {told:?}");

    let (told, logged) = told_at_its_own_socket(true, None).await;
    assert!(
        !told.iter().any(|word| word.contains(KEY)),
        "wanted no model handed on from a fenced one: {told:?}"
    );
    let dropped = format!("the asker in 5e551011, at the node's own socket, {DROPPED}");
    let times = logged.iter().filter(|line| **line == dropped).count();
    assert_eq!(times, 1, "wanted it said once of a fenced one: {logged:?}");
}

// A lane that names the hypha it works is handed a seed of another
// shape, which a harness reads no model of, at the node's own socket
// as at a worker's: the lane starts, its seed holds none of them,
// and the log says its session is told of none. Held to Linux, as
// the case above is and for its reason.
#[cfg(target_os = "linux")]
#[tokio::test]
async fn a_sprout_at_the_nodes_own_socket_naming_its_hypha_is_told_of_no_model_and_the_log_says() {
    let (told, logged) = told_at_its_own_socket(false, Some(QUEST)).await;
    let seed = seed_of(&told).expect("wanted a seed among the words its starter was told");
    assert_eq!(
        (&seed["v"], &seed["quest"]),
        (&json!(2), &json!(QUEST)),
        "wanted a seed of the shape that names the hypha its lane works: {seed}"
    );
    assert!(
        !told.iter().any(|word| word.contains(KEY)),
        "wanted no model handed to a lane that names its hypha: {told:?}"
    );
    let said = logged.iter().filter(|line| **line == OWN_UNSEEDED).count();
    assert_eq!(
        said, 1,
        "wanted it said once that it is told of none: {logged:?}"
    );
}
