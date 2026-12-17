//! A worker's session's sprout that names the id its lane's quest is
//! made under, as a sprout at the node's own socket may: the lane's
//! session is handed that id in a seed, behind a sprout's own guard
//! below its asker's hold as beside it, and told first what a lane
//! naming none is; the id is held and refused as the node's own socket
//! holds and refuses it; that a lane of the most words this socket
//! takes keeps its seed; and what is said where a machine places no
//! lane in its fence.
//!
//! Whoever starts a cell learns its address only once its session is
//! up and has made its quest. An asker that mints the quest's id and
//! names it says the address at once, and most sprouts are asked by
//! cells on worker machines.

use super::beside::{a_machine, fenced_by, skiff_beside_machines, sprouts};
use super::typed::line_of;
use super::*;

/// The id the sprouts below name for their lanes' quests to be made
/// under.
const UNDER: &str = "QEST-20261207-K3STR1";

/// The variable a lane's command hands its session its seed in, with
/// its `=`.
pub(super) const SEED: &str = "QUEST_WORKFLOW_SPROUT=";

/// The variable a sprout's own command hands its session its first
/// words in, with its `=`.
const FIRST: &str = "QUEST_WORKFLOW_FIRST_TEXT=";

/// The seed `command` hands its session, where it hands one.
pub(super) fn seed_of(command: &[String]) -> Option<Value> {
    let seed = command.iter().find_map(|word| word.strip_prefix(SEED))?;
    Some(serde_json::from_str(seed).expect("a seed is JSON"))
}

/// The words of `command` with the `id` its seed says taken out of
/// that seed, since each sprout mints its own.
pub(super) fn less_its_id(command: &[String]) -> Vec<String> {
    let unminted = |word: &String| {
        let Some(seed) = word.strip_prefix(SEED) else {
            return word.clone();
        };
        let mut seed: Value = serde_json::from_str(seed).expect("a seed is JSON");
        seed.as_object_mut().expect("an object").remove("id");
        format!("{SEED}{seed}")
    };
    command.iter().map(unminted).collect()
}

/// The first words `command`, a sprout's own, tells its session.
fn first_of(command: &[String]) -> &str {
    (command.iter())
        .find_map(|word| word.strip_prefix(FIRST))
        .expect("a sprout's command tells its lane its first words")
}

/// The words the stand-in holder that keeps `given` was last told to
/// run, where they are a sprout's own: from the shell its guard runs
/// in to the last.
pub(super) fn sprouts_own(given: &Path) -> Vec<String> {
    let told = fs::read_to_string(given).expect("what its holder was given");
    let words: Vec<String> = told.lines().map(ToOwned::to_owned).collect();
    let named = words.iter().rposition(|word| word == "sprout");
    let named = named.unwrap_or_else(|| panic!("its holder runs a sprout's own command: {told}"));
    words[named.saturating_sub(3)..].to_vec()
}

/// A sprout of `words` on tern, beside skiff, that says `more` too.
pub(super) fn on_tern(words: &[&str], more: &Value) -> Value {
    let mut asked = json!({"words": words, "on": "tern", "zone": "areas/rows"});
    let said = asked.as_object_mut().expect("an object");
    said.extend(more.as_object().expect("an object").clone());
    asked
}

/// What the node's log says of a lane the cell 4UHC5Q sprouts from
/// its hold naming an id, of what its seed left out for `why`.
fn left_out(why: &str) -> String {
    format!("4UHC5Q in 5e551011 sprouts a lane naming an id for its hypha: {why}")
}

// The harness takes the id from a seed alone. A lane that names the
// id carries the seed a sprout at the node's own socket naming its
// asker does, of the first shape, with the cell that asked as the one
// it came from where the sprout names no other, the id laid in it, and
// nothing else of its start moves from the lane naming none: the same
// first words, fence, folder and count, and no such key on the start.
#[tokio::test]
async fn a_lane_beside_that_names_the_id_for_its_quest_is_handed_it_in_a_seed_and_nowhere_else() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, given, _book) = skiff_beside_machines(dir.path());
    let tern = skiff.asks.starting_as("tern", "7e7e7e7e");
    let words = ["tidy", "the", "rows"];
    let before = crate::lines::said().len();
    for more in [
        json!({}),
        json!({"quest_as": UNDER}),
        json!({"quest_as": UNDER, "from": "OTHER1"}),
        json!({"quest_as": UNDER, "from": "QEST-20261116-42P0R4"}),
    ] {
        sprouts(&skiff, on_tern(&words, &more))
            .await
            .unwrap_or_else(|why| panic!("saying {more}, it sprouts on tern: {why}"));
    }
    let logged = crate::lines::said().split_off(before);
    let starts = tern.lock().expect("what tern was asked").clone();
    let [plain, named, from, by_quest] = starts.as_slice() else {
        panic!("tern is asked four starts: {starts:?}");
    };

    let unnamed = seed_of(&plain.command).expect("a lane naming no id is handed a seed");
    assert_eq!(
        unnamed.get("quest_as"),
        None,
        "a lane naming no id is handed a seed that names none: {unnamed}"
    );
    let seed = seed_of(&named.command).expect("a lane naming the id is handed a seed");
    let id = seed["id"].clone();
    assert!(
        id.as_str().is_some_and(crate::sprout::is_sprout_id),
        "which says an id of the sprout's own: {seed}"
    );
    assert_eq!(
        seed,
        json!({"v": 1, "words": "tidy the rows", "from": "4UHC5Q", "id": id, "quest_as": UNDER}),
        "of the first shape, its words as asked, the cell that asked and the id named"
    );
    assert_eq!(
        first_of(&named.command),
        first_of(&plain.command),
        "its session is told first what one naming no id is, word for word"
    );
    assert!(
        crate::sprout::is_a_sprouts(&named.command),
        "its command is a sprout's own, which a machine beside can tell: {named:?}"
    );
    let said = serde_json::to_value(named).expect("a start is JSON");
    assert_eq!(
        said.get("quest_as"),
        None,
        "its start has no such key: {said}"
    );
    let hashed = |start: &Start| start.asked.as_ref().and_then(|asked| asked.words.clone());
    assert_eq!(
        hashed(named),
        Some(crate::sprout::hash_of("tidy the rows", "")),
        "one handed a seed is counted by that seed's words and link, as its session hashes it"
    );
    assert_eq!(
        hashed(plain),
        hashed(named),
        "which the id is no part of, so the lane naming none is counted alike"
    );
    let less_its_seed = |start: &Start| {
        let mut start = start.clone();
        (start.command, start.asked) = (Vec::new(), None);
        start
    };
    assert_eq!(
        less_its_seed(named),
        less_its_seed(plain),
        "and nothing else of its start moves: its work, fence, zone and maker are as asked"
    );

    let seed = seed_of(&from.command).expect("a seed");
    assert_eq!(
        seed["from"], "OTHER1",
        "a cell named as where the work comes from is the one its seed names: {seed}"
    );
    let seed = seed_of(&by_quest.command).expect("a seed");
    assert_eq!(
        (seed.get("from"), &seed["quest_as"]),
        (None, &json!(UNDER)),
        "a quest's id named so is no address, so its seed names no cell and the id still: {seed}"
    );
    let its_own: Vec<&String> = (logged.iter())
        .filter(|line| line.contains("naming an id for its hypha"))
        .collect();
    assert_eq!(
        its_own,
        [&left_out(
            "its seed leaves out the cell it came from: \"QEST-20261116-42P0R4\" isn't an \
             address, so only its first words name that cell"
        )],
        "the log says what that seed left out, and nothing of a seed that left nothing out"
    );
    assert!(!given.exists(), "nothing was started on skiff");
}

// Below its asker's hold a lane that names the id runs a sprout's own
// command, the id in its seed, within the launcher of the fence its
// hold sprouts in, as the lane naming none does; one asked for with no
// repository is told so in its seed as in its first words, since a
// harness handed a seed writes its session's first words from the
// seed alone.
#[tokio::test]
async fn a_lane_below_its_hold_that_names_the_id_runs_a_sprouts_own_command_with_its_seed() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, given, _book) = a_machine(dir.path(), "skiff");
    let words = ["tidy", "the", "rows"];
    sprouts(&skiff, json!({"words": words}))
        .await
        .expect("a lane naming no id begins below its hold");
    let unnamed = sprouts_own(&given);
    let plain = first_of(&unnamed).to_owned();
    let seed = seed_of(&unnamed).expect("a lane naming no id is handed a seed");
    assert_eq!(
        seed.get("quest_as"),
        None,
        "a lane naming no id is handed a seed that names none: {seed}"
    );
    let fenced = fenced_by(&given);

    sprouts(&skiff, json!({"words": words, "quest_as": UNDER}))
        .await
        .expect("a lane naming the id begins below its hold");
    let command = sprouts_own(&given);
    assert!(
        crate::sprout::is_a_sprouts(&command),
        "its holder runs a sprout's own command, word for word: {command:?}"
    );
    let seed = seed_of(&command).expect("a seed");
    let id = seed["id"].clone();
    assert_eq!(
        seed,
        json!({"v": 1, "words": "tidy the rows", "from": "4UHC5Q", "id": id, "quest_as": UNDER}),
        "which hands its session the id in a seed of the first shape"
    );
    assert_eq!(
        first_of(&command),
        plain,
        "and tells it first what the lane naming no id was told, word for word"
    );
    assert_eq!(
        (fenced_by(&given), fenced),
        (Some("FENCED=fence"), Some("FENCED=fence")),
        "within the launcher of the fence its hold sprouts in, as the lane naming none"
    );

    let none = json!({"words": words, "folder": "none", "quest_as": UNDER});
    sprouts(&skiff, none)
        .await
        .expect("one with no repository begins");
    let command = sprouts_own(&given);
    let seed = seed_of(&command).expect("a seed");
    assert_eq!(
        (&seed["told"], &seed["quest_as"]),
        (&json!(crate::sprout::NO_REPOSITORY), &json!(UNDER)),
        "a lane with no repository is told so in its seed, beside the id: {seed}"
    );
    assert!(
        first_of(&command).ends_with(crate::sprout::NO_REPOSITORY),
        "as in its first words: {command:?}"
    );
}

// The id goes into what a harness reads as a quest's id and says in an
// address, so a worker socket holds it as the node's own does: one
// that is none, and one said beside a quest that stands, are refused
// before the asker's hold is read, in the words the node's own socket
// says, its machine first, and the log says one line of each, a clause
// in the place of what the asker typed.
#[tokio::test]
async fn an_id_that_may_not_be_named_is_refused_at_a_worker_socket_as_at_the_nodes_own() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, given, _book) = skiff_beside_machines(dir.path());
    let tern = skiff.asks.starting_as("tern", "7e7e7e7e");
    let typed = "Typed;By its asker";
    let line = "a sprout is refused at a worker socket: the id it names for its hypha to be made \
                under isn't one it may name";
    for (more, wanted) in [
        (
            json!({"quest_as": typed}),
            "skiff makes no hypha under \"Typed;By its asker\", so nothing was started: \
             `quest_as` is one to 40 letters, digits and dashes, no dash first. Name one so \
             written, or leave it out and the session mints its own",
        ),
        (
            json!({"quest_as": UNDER, "quest": "QEST-20261116-42P0R4"}),
            "skiff takes `quest` or `quest_as` on a sprout, never both, so nothing was started: \
             leave one out",
        ),
    ] {
        let before = crate::lines::said_holding("sprout").len();
        let refused = sprouts(&skiff, on_tern(&["hello"], &more))
            .await
            .expect_err("an id it may not name");
        assert_eq!(refused, wanted, "saying {more}, in these words whole");
        assert_eq!(
            crate::lines::said_holding("sprout")[before..],
            [line.to_owned()],
            "saying {more}, the log says one line, the socket and a clause"
        );
    }
    // A quest that is no id is said first, as at the node's own socket.
    let neither = json!({"quest_as": typed, "quest": "no id"});
    let refused = sprouts(&skiff, on_tern(&["hello"], &neither))
        .await
        .expect_err("a quest that is no id");
    assert!(
        refused.starts_with("\"no id\" isn't a hypha's id"),
        "the quest it names is held before the id it is made under: {refused}"
    );
    assert!(
        tern.lock().expect("what tern was asked").is_empty() && !given.exists(),
        "nothing is started for an id that may not be named, on tern or here"
    );

    // A machine made for sessions is named in 34 letters, and each
    // refusal is one line under 240 characters there, whatever was said.
    let dir = tempfile::tempdir().expect("a temporary folder");
    let machine = "osprey-osprey-osprey-osprey-osprey";
    let (osprey, _given, _book) = a_machine(dir.path(), machine);
    for more in [
        json!({"quest_as": "x".repeat(200)}),
        json!({"quest_as": "`".repeat(200)}),
        json!({"quest_as": UNDER, "quest": "QEST-20261116-42P0R4"}),
    ] {
        let mut asked = json!({"words": ["hello"]});
        let said = asked.as_object_mut().expect("an object");
        said.extend(more.as_object().expect("an object").clone());
        let refused = sprouts(&osprey, asked).await.expect_err("no id to name");
        let long = refused.chars().count();
        assert!(
            refused.starts_with(&format!("{machine} ")) && long < 240,
            "saying {more}, its machine opens it and it is {long} characters: {refused}"
        );
    }
}

// A cell says its brief to this socket, which takes 8192 bytes of
// words and refuses a byte more, and a seed holds twice that. So no
// lane's seed goes for its words, and the id never with it: a lane of
// the most words this socket takes runs a sprout's own command, its
// seed saying those words whole and the id named, and the log says
// nothing was left out.
#[tokio::test]
async fn a_lane_of_the_most_words_a_worker_socket_takes_is_handed_the_id_in_its_seed() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, given, _book) = a_machine(dir.path(), "skiff");
    let most = "a".repeat(8192);
    let before = crate::lines::said().len();

    sprouts(&skiff, json!({"words": [most.as_str()], "quest_as": UNDER}))
        .await
        .expect("it begins");

    let logged = crate::lines::said().split_off(before);
    let ran = fs::read_to_string(&given).expect("the holder was started");
    assert!(
        ran.lines().any(|word| word == "sprout"),
        "a lane of the most words runs a sprout's own command, never a bare pi's"
    );
    let seed = seed_of(&sprouts_own(&given)).expect("which hands its session a seed");
    assert_eq!(
        (seed["words"].as_str().map(str::len), &seed["quest_as"]),
        (Some(8192), &json!(UNDER)),
        "that says its words whole and the id named"
    );
    let its_own: Vec<&String> = (logged.iter())
        .filter(|line| line.contains("naming an id for its hypha"))
        .collect();
    assert!(
        its_own.is_empty(),
        "and the log says nothing was left out: {its_own:?}"
    );

    let longer = json!({"words": [format!("{most}a")], "quest_as": UNDER});
    let refused = sprouts(&skiff, longer)
        .await
        .expect_err("a byte more than a worker socket takes");
    assert!(
        refused.contains("8192 bytes at most and these are 8193"),
        "a byte more is refused whole, so no seed is weighed for it: {}",
        &refused[..refused.len().min(200)]
    );
}

/// A node a case runs: what stops it, and its task.
type Node = (
    tokio::sync::oneshot::Sender<()>,
    tokio::task::JoinHandle<io::Result<()>>,
);

/// A node at `socket` under `dir` on a machine a person works on,
/// whose pi fences itself, its strict fence's launcher declared or
/// not as `launcher` says; the session `01b2`, answering to `7WRKR1`,
/// present below hold `5e551011`; and the file its stand-in holder
/// writes what it was given to.
async fn where_pi_fences_itself(
    dir: &Path,
    socket: &Path,
    launcher: bool,
) -> (Node, Client, PathBuf) {
    let store = Memory::default();
    let (node_given, given) = sprouting(dir, socket, None);
    declares_runs(socket, launcher);
    let node = alone_with(&store, socket, node_given);
    let present = present_in_its_hold(&dir.join("worker").join("socket"), socket).await;
    (node, present, given)
}

// Where pi lays its own fence, a bare pi is started told the strict
// fence, and a sprout's own command is not such a pi: it runs within
// the strict fence's launcher, so a lane naming the id begins there,
// no looser than the lane naming none. Its start says the hash of its
// seed, which its session hashes as handed.
#[tokio::test]
async fn a_lane_naming_the_id_where_pi_fences_itself_begins_within_the_strict_launcher() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("mycelium").join("work.sock");
    let worker = dir.path().join("worker").join("socket");
    let ((stop, node), present, given) = where_pi_fences_itself(dir.path(), &socket, true).await;

    let asked = json!({"Sprout": {"words": ["Read the change"], "quest_as": UNDER}});
    let sprouted = asks(&worker, asked).await;

    assert_eq!(
        sprouted["Ok"]["Sprouted"]["fence"], "strict",
        "it begins, declared the strict fence: {sprouted}"
    );
    let line = line_of(&socket, &sprouted);
    assert_eq!(
        line["asked"]["words"],
        json!(crate::sprout::hash_of("Read the change", "")),
        "its line says the hash of its seed's words and link: {line}"
    );
    let ran = fs::read_to_string(&given).expect("the holder was started");
    assert!(
        crate::sprout::is_a_sprouts(&sprouts_own(&given)),
        "its holder runs a sprout's own command: {ran}"
    );
    assert!(
        ran.contains("FENCED=strict") && !ran.contains("PI_SANDBOX="),
        "within the strict fence's launcher, and never as a pi fencing itself: {ran}"
    );
    drop(present);
    let _ = stop.send(());
    node.await.expect("the node's task").expect("the node ends");
}

// A machine that declares no launcher for its strict fence is placed
// no agent's held start in it, whatever that start runs: the lane
// naming no id is refused there before anything begins, and the one
// naming it is refused in the same words, so the key adds no refusal
// and none of its own to end on another way.
#[tokio::test]
async fn a_lane_naming_the_id_where_no_launcher_is_declared_is_refused_as_the_lane_naming_none() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("mycelium").join("work.sock");
    let worker = dir.path().join("worker").join("socket");
    let ((stop, node), present, given) = where_pi_fences_itself(dir.path(), &socket, false).await;

    let plain = asks(&worker, json!({"Sprout": {"words": ["Read the change"]}})).await;
    let asked = json!({"Sprout": {"words": ["Read the change"], "quest_as": UNDER}});
    let refused = asks(&worker, asked).await;

    let why = plain["Err"].as_str().unwrap_or_default();
    assert!(
        why.contains("so it starts only where that fence runs a command: "),
        "the lane naming no id is placed nowhere for want of a launcher: {plain}"
    );
    assert_eq!(refused, plain, "and the one naming it in those words");
    assert!(!given.exists(), "nothing was started");
    drop(present);
    let _ = stop.send(());
    node.await.expect("the node's task").expect("the node ends");
}
