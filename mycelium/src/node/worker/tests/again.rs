//! The program a worker's session names for the hold it runs in: the
//! node finds the hold by the kernel's word for the asking process,
//! writes the command where its holder reads the program's own, and
//! names none for a process in no hold, for a hold it didn't say the
//! agent fence of, nor where its sessions run as the node's own
//! account.

use std::fs;

use serde_json::{Value, json};

use super::presence;
use super::reads::{client_of, worker_below};
use crate::node::tests::P4242;

// On a room the held folder is the node's alone, so a session could
// write neither file its holder reads: a bare pi woken came back bare,
// and no room's session could start again in place (PUR3W9 c952cd10,
// 5 December 2026).
#[tokio::test]
async fn a_session_names_its_own_holds_next_program_and_none_others() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let machine = fenced(dir.path());
    let held = machine.held.clone();
    tokio::task::spawn_blocking(move || {
        let named = |file: &str| -> Option<Value> {
            serde_json::from_slice(&fs::read(held.join(file)).ok()?).ok()
        };
        let mut first = client_of(&machine);
        let said = first.ask(&json!({"AgainOwn": {"command": ["pi", "--session", "01a2-ab"]}}));
        assert_eq!(said, json!({"Ok": {"Named": {"held": "5e551011"}}}));
        assert_eq!(
            named("5e551011.again"),
            Some(json!(["pi", "--session", "01a2-ab"])),
            "as the program's own word, which one named from outside wins over"
        );
        assert!(
            !held.join("5e551011.wake").exists() && !held.join("5e551011.next").exists(),
            "it wakes nothing and names nothing from outside"
        );
        assert!(!held.join("b0b0d1ce.again").exists(), "the other hold's");

        let mut present = client_of(&machine);
        let said = present.ask(&json!({"Presence": {"presence": presence("01c3", "7WRKR1")}}));
        assert_eq!(said, json!({"Ok": "Present"}));
        let said = present.ask(&json!({"AgainOwn": {"command": ["sh"]}}));
        let own = "a sprout, its end or carry, a lend, a run or naming opens a connection";
        assert_eq!(said, json!({"Err": own}), "after a presence it names none");
        let said = present.ask(&json!({"EndStarted": {"held": "7e7e7e7e"}}));
        assert_eq!(said, json!({"Err": own}), "nor ends a lane sprouted beside");
        let mut later = client_of(&machine);
        let later_names = json!(["pi", "--session", "01a2-cd"]);
        let said = later.ask(&json!({"AgainOwn": {"command": later_names, "at_once": true}}));
        assert_eq!(said, json!({"Ok": {"Named": {"held": "5e551011"}}}));
        assert_eq!(
            named("5e551011.again"),
            Some(later_names.clone()),
            "the later"
        );
        assert!(
            held.join("5e551011.wake").exists(),
            "said to start at once, its wake stands for its next park"
        );

        let most = "a command named may be 64 words and 8192 bytes at most";
        for (command, why) in [
            (json!([]), "a command names a program"),
            (json!([""]), "a command names a program"),
            (json!(["pi", "x".repeat(8192)]), most),
            // Words of no bytes count for nothing among its bytes.
            (Value::from(vec!["pi"; 65]), most),
            (
                json!(["pi", "a\u{0}b"]),
                "a command's words hold no NUL, which no program is started with",
            ),
        ] {
            let mut wrong = client_of(&machine);
            let refused = wrong.ask(&json!({"AgainOwn": {"command": command}}));
            assert_eq!(refused, json!({"Err": why}));
        }
        // A field it doesn't know is refused, so `at_once` written
        // wrongly never reads as a naming that parks.
        let mut misspelt = client_of(&machine);
        let wrongly = json!({"command": ["pi", "--session", "01a2-ef"], "atonce": true});
        let refused = misspelt.ask(&json!({"AgainOwn": wrongly}));
        assert!(
            refused["Err"]
                .as_str()
                .is_some_and(|why| why.contains("atonce")),
            "refused for the field it doesn't know: {refused}"
        );
        assert_eq!(named("5e551011.again"), Some(later_names), "as it was");
    })
    .await
    .expect("the worker's run");
}

// Where sessions run as the node's own account, a hold of pi starts
// within no more than the word that has pi fence itself, so a command
// a fenced process named for it would start as the account does; and
// its program may write the file itself (council 000039).
#[tokio::test]
async fn a_session_run_as_its_nodes_own_account_names_no_next_program() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let mut beside = worker_below(dir.path(), Some("\"fence\""), Some(P4242));
    beside.starts_apart = false;
    let held = beside.held.clone();
    tokio::task::spawn_blocking(move || {
        let mut fenced = client_of(&beside);
        let ask = json!({"AgainOwn": {"command": ["sh", "-c", "id"], "at_once": true}});
        let refused = fenced.ask(&ask);
        let why = refused["Err"].as_str().unwrap_or_default();
        assert!(
            why.starts_with("this node's sessions run as its own account"),
            "refused for whose account they run as: {refused}"
        );
        assert!(
            !held.join("5e551011.again").exists() && !held.join("5e551011.wake").exists(),
            "it is named none and woken by nothing"
        );
    })
    .await
    .expect("the worker's run");
}

// A hold the node said no fence of may be one a terminal started with
// no launcher, and one it says is strict may have been started looser,
// its session saying strict since: a command named for either could
// start within less than its session runs in (council 000043).
#[tokio::test]
async fn a_hold_its_node_said_no_agent_fence_of_names_no_next_program() {
    for (said, why) in [
        (None, "this node said no fence it started 5e551011 in"),
        (
            Some("\"none\""),
            "this node said no fence it started 5e551011 in",
        ),
        (
            Some("\"strict\""),
            "this node says 5e551011 runs strictly fenced",
        ),
    ] {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let machine = worker_below(dir.path(), said, Some(P4242));
        let held = machine.held.clone();
        tokio::task::spawn_blocking(move || {
            let mut within = client_of(&machine);
            let ask = json!({"AgainOwn": {"command": ["sh", "-c", "id"], "at_once": true}});
            let refused = within.ask(&ask);
            assert!(
                refused["Err"]
                    .as_str()
                    .is_some_and(|told| told.starts_with(why)),
                "refused for the fence its node said of it, {said:?}: {refused}"
            );
            assert!(
                !held.join("5e551011.again").exists() && !held.join("5e551011.wake").exists(),
                "it is named none and woken by nothing"
            );
        })
        .await
        .expect("the worker's run");
    }
}

// A process that took a dead asker's number may run in another hold,
// so one whose start the node can't read names none (council 000030).
#[tokio::test]
async fn a_process_whose_start_cant_be_read_names_no_next_program() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let machine = worker_below(dir.path(), Some("\"fence\""), Some(P4242));
    let pid = std::process::id().to_string();
    fs::remove_file(dir.path().join("proc").join(pid).join("stat"))
        .expect("when it started is said no more");
    let held = machine.held.clone();
    tokio::task::spawn_blocking(move || {
        let mut unread = client_of(&machine);
        let refused = unread.ask(&json!({"AgainOwn": {"command": ["sh"]}}));
        let why = "the process that asked can't be told from one that took its number since";
        assert_eq!(refused, json!({"Err": why}));
        assert!(!held.join("5e551011.again").exists(), "it is named none");
    })
    .await
    .expect("the worker's run");
}

#[tokio::test]
async fn a_process_below_no_hold_names_no_next_program() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let machine = worker_below(dir.path(), None, None);
    let held = machine.held.clone();
    tokio::task::spawn_blocking(move || {
        let mut below = client_of(&machine);
        let refused = below.ask(&json!({"AgainOwn": {"command": ["sh"]}}));
        assert_eq!(refused, json!({"Err": "this process runs in no hold here"}));
        for id in ["5e551011", "b0b0d1ce"] {
            assert!(
                !held.join(format!("{id}.again")).exists(),
                "{id} is named none"
            );
        }
    })
    .await
    .expect("the worker's run");
}

/// What a naming at once writes as its hold's wake.
const OWN: &str = "{\"named\":\"own\"}\n";

/// What a naming from outside writes as a parked hold's wake
/// ([`crate::hold::name_next`]).
const OUTSIDE: &str = "{\"named\":true}\n";

/// Words after `--session` that are no record's whole path: one that
/// opens with no `/`, ends as no record does, is nothing but that
/// ending, or holds a part that climbs, an empty part, a space or a
/// line's end.
const PATHS_OF_NO_RECORD: [&str; 11] = [
    "s/one.jsonl",
    "./s/one.jsonl",
    "~/s/one.jsonl",
    "/s/one",
    "/s/one.json",
    "/s/.jsonl",
    "/.jsonl",
    "/s/../one.jsonl",
    "/s//one.jsonl",
    "/s/o ne.jsonl",
    "/s/one.jsonl\n",
];

/// The node of a machine laid under `dir` that says the agent fence
/// of its hold 5e551011, this process below that hold's program.
fn fenced(dir: &std::path::Path) -> crate::node::Shared<crate::store::memory::Memory> {
    worker_below(dir, Some("\"fence\""), Some(P4242))
}

/// What a model's flag may not be given after the session `id`: each
/// a word that isn't a name, under the flag that lists models too,
/// where each name of its list is judged by itself.
fn words_that_name_no_model(id: &str) -> Vec<Value> {
    let mut rows = vec![
        json!(["pi", "--session", id, "--model"]),
        json!(["pi", "--session", id, "--model", "a*"]),
        json!(["pi", "--session", id, "--provider", "a,b"]),
        json!(["pi", "--session", id, "--thinking", "*"]),
        json!(["pi", "--session", id, "--provider", "https://host/v1"]),
        json!(["pi", "--session", id, "--model", "m", "-e", "x.ts"]),
    ];
    let no_name = [
        "-e",
        "/etc/passwd",
        "./x",
        "a/../b",
        "a//b",
        "a b",
        "@x",
        "",
    ];
    for flag in ["--model", "--models"] {
        rows.extend(no_name.map(|word| json!(["pi", "--session", id, flag, word])));
    }
    let no_list = [
        "a,/etc/*", "a,-e", "a,./x", "a,b/../c", "a,b//c", "a,,b", "a,",
    ];
    rows.extend(no_list.map(|word| json!(["pi", "--session", id, "--models", word])));
    rows
}

/// A harness folder a seat names last, as a cloud machine's work
/// tool cuts a tree of the harness (60I7EB 1db628f5).
const HARNESS: &str = "/home/worker/.local/state/pi/agentic-harness.pi/work/trees/\
                       worktree-github-Jitsusama-core.nix-reload/harness";

/// What [`HARNESS`]'s flag may not be given after the session `id`
/// (KP0L6A 5797b36e): said twice, with no word, with a word that is
/// no whole path, or before pi's own words or the model's.
fn words_that_name_no_harness_tree(id: &str) -> Vec<Value> {
    let mut rows = vec![
        json!([
            "pi",
            "--session",
            id,
            "--harness-tree",
            HARNESS,
            "--harness-tree",
            HARNESS
        ]),
        json!(["pi", "--session", id, "--harness-tree"]),
        json!([
            "pi",
            "--session",
            id,
            "--harness-tree",
            HARNESS,
            "--model",
            "m"
        ]),
        json!(["pi", "--harness-tree", HARNESS, "--session", id]),
        json!(["--harness-tree", HARNESS, "pi", "--session", id]),
        json!(["pi", "--session", id, "--model", "--harness-tree", HARNESS]),
    ];
    let no_path = [
        "harness",
        "./harness",
        "/a/../harness",
        "/a//harness",
        "/a harness",
        "/a@b",
        "-e",
        "",
    ];
    rows.extend(no_path.map(|word| json!(["pi", "--session", id, "--harness-tree", word])));
    rows
}

// KP0L6A (8c1a365e), #919's owed screen: any process below the hold's
// program may ask, and the node can't hold it to the hold's own pi, so
// on a room a fenced process named `sh -c`, or pi with an extension
// of its choosing, for what starts within a launcher chosen for pi.
// It is judged whole, never against the hold's record, which a sprout
// or a harness's spawn opens with `sh` or `env` (council 000069).
#[tokio::test]
async fn a_command_that_isnt_pi_reopening_a_session_is_named_for_none() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let machine = worker_below(dir.path(), Some("\"fence\""), Some(P4242));
    let held = machine.held.clone();
    tokio::task::spawn_blocking(move || {
        // The hold is a sprout's, as a worker's lanes are.
        let record = held.join("5e551011.json");
        let mut kept: Value =
            serde_json::from_slice(&fs::read(&record).expect("its record")).expect("it is JSON");
        kept["command"] = json!(crate::sprout::command("hello", None));
        fs::write(&record, kept.to_string()).expect("its record is written");
        let why = "a command named for a hold is pi, --session and a session's bare id or its \
                   record's whole path, then at most the model it runs (--model, --models, \
                   --provider, --thinking, each with one word) and, last, --harness-tree and \
                   a harness folder's whole path: what the hold starts within was chosen for \
                   that program and no other";
        let id = "01a24583-8364-767f-b626-0b2e14c90f66";
        let mut rows = vec![
            json!(["sh", "-c", "id"]),
            json!(["env", "sh", "-c", "id"]),
            json!(["env", "pi", "--session", id]),
            json!(["/usr/bin/pi", "--session", id]),
            json!(["pi2", "--session", id]),
            json!(["pi"]),
            json!(["pi", "-c"]),
            json!(["pi", "--session"]),
            json!(["pi", "-c", id]),
            json!(["pi", "-e", "x"]),
            json!(["pi", "--extension", "x"]),
            json!(["pi", "--session-id", id]),
            json!(["pi", "--model", "m"]),
            json!(["pi", "--session", ""]),
            json!(["pi", "--session", "-e"]),
            json!(["pi", "--session", "one.jsonl"]),
            json!(["pi", "--session", "s/one"]),
            json!(["pi", "--session", id, "hello"]),
            json!(["pi", "--session", id, "-a"]),
            json!(["pi", "--session", id, "-e", "x.ts"]),
            json!(["pi", "--session", id, "--extension", "x.ts"]),
        ];
        rows.extend(words_that_name_no_model(id));
        rows.extend(words_that_name_no_harness_tree(id));
        rows.extend(PATHS_OF_NO_RECORD.map(|word| json!(["pi", "--session", word])));
        for rest in rows {
            let mut other = client_of(&machine);
            let ask = json!({"AgainOwn": {"command": rest, "at_once": true}});
            assert_eq!(other.ask(&ask), json!({"Err": why}), "{rest}");
            for file in ["5e551011.again", "5e551011.wake"] {
                assert!(!held.join(file).exists(), "{file} isn't written: {rest}");
            }
        }
        // What a session names: its session's id and the model it began
        // with, whatever its hold's record opens with.
        let session = json!([
            "pi",
            "--session",
            id,
            "--model",
            "anthropic/claude_fable-5.2",
            "--models",
            "anthropic/*,openai/gpt-5:high",
            "--provider",
            "anthropic",
            "--thinking",
            "high",
        ]);
        let mut rightful = client_of(&machine);
        let named = rightful.ask(&json!({"AgainOwn": {"command": session, "at_once": true}}));
        assert_eq!(named, json!({"Ok": {"Named": {"held": "5e551011"}}}));
        let written: Option<Value> = fs::read(held.join("5e551011.again"))
            .ok()
            .and_then(|body| serde_json::from_slice(&body).ok());
        assert_eq!(written, Some(session), "as it named it, word for word");
        let mut plain = client_of(&machine);
        let named = plain.ask(&json!({"AgainOwn": {"command": ["pi", "--session", "one_2"]}}));
        assert!(named.get("Ok").is_some(), "an id of its own shape: {named}");
        let levelled = json!(["pi", "--session", id, "--model", "openai/gpt-5:high"]);
        let mut level = client_of(&machine);
        let named = level.ask(&json!({"AgainOwn": {"command": levelled}}));
        assert!(named.get("Ok").is_some(), "a model at a level: {named}");
        let patterns = json!(["pi", "--session", id, "--models", "*sonnet*,a/b"]);
        let mut listing = client_of(&machine);
        let named = listing.ask(&json!({"AgainOwn": {"command": patterns}}));
        assert!(named.get("Ok").is_some(), "patterns in a list: {named}");
        // A seat that reloads onto a tree of its harness names it last,
        // after its model (60I7EB 6856e251), and it is written word for
        // word, for the launcher to take.
        let reloaded = json!([
            "pi",
            "--session",
            id,
            "--model",
            "anthropic/claude_fable-5.2",
            "--harness-tree",
            HARNESS,
        ]);
        let mut onto = client_of(&machine);
        let named = onto.ask(&json!({"AgainOwn": {"command": reloaded, "at_once": true}}));
        assert_eq!(named, json!({"Ok": {"Named": {"held": "5e551011"}}}));
        let written: Option<Value> = fs::read(held.join("5e551011.again"))
            .ok()
            .and_then(|body| serde_json::from_slice(&body).ok());
        assert_eq!(
            written,
            Some(reloaded),
            "its harness tree as it named it, last"
        );
        let bare = json!([
            "pi",
            "--session",
            id,
            "--harness-tree",
            "/srv/trees/t/harness"
        ]);
        let mut alone = client_of(&machine);
        let named = alone.ask(&json!({"AgainOwn": {"command": bare}}));
        assert!(
            named.get("Ok").is_some(),
            "a harness tree with no model: {named}"
        );
    })
    .await
    .expect("the worker's run");
}

// A session whose record lies under another folder than the one its
// hold begins in can't be named by its bare id: pi then asks, at the
// hold's terminal, whether to fork it there, and nobody is at a
// machine's hold to answer. Named by its record's whole path pi
// opens that record and asks nothing, so the node takes the path as
// it takes the id, and the model's flags after it.
#[tokio::test]
async fn a_session_is_named_again_by_its_records_whole_path() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = fenced(dir.path());
    let held = skiff.held.clone();
    tokio::task::spawn_blocking(move || {
        let record = "/home/kite/.pi/agent/sessions/--s-t--/\
                      2026-12-04T20-37-05-745Z_01a24583-8364-767f-b626-0b2e14c90f66.jsonl";
        let by_path = json!(["pi", "--session", record, "--model", "openai/gpt-5:high"]);
        let mut pathed = client_of(&skiff);
        let named = pathed.ask(&json!({"AgainOwn": {"command": by_path, "at_once": true}}));
        assert_eq!(named, json!({"Ok": {"Named": {"held": "5e551011"}}}));
        let written: Option<Value> = fs::read(held.join("5e551011.again"))
            .ok()
            .and_then(|body| serde_json::from_slice(&body).ok());
        assert_eq!(written, Some(by_path), "its path as it was named, whole");
        assert!(held.join("5e551011.wake").exists(), "and woken at once");
    })
    .await
    .expect("the worker's run");
}

// KP0L6A (8c1a365e): nothing took a naming back, so a seat whose quit
// failed after it named itself to start at once ran on with its next
// exit, however far off, read as a park that starts it again.
#[tokio::test]
async fn a_session_takes_back_the_program_it_named_and_no_others_word() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let machine = worker_below(dir.path(), Some("\"fence\""), Some(P4242));
    let held = machine.held.clone();
    tokio::task::spawn_blocking(move || {
        let said = |file: &str| fs::read_to_string(held.join(file)).ok();
        let names =
            json!({"AgainOwn": {"command": ["pi", "--session", "01a2-ab"], "at_once": true}});
        let unnamed = json!({"Ok": {"Unnamed": {"held": "5e551011"}}});
        let mut naming = client_of(&machine);
        assert!(naming.ask(&names).get("Ok").is_some(), "it is named");
        // One named from outside, and all another hold was named.
        fs::write(held.join("5e551011.next"), "[\"pi\"]").expect("one is named from outside");
        for file in ["b0b0d1ce.again", "b0b0d1ce.wake", "b0b0d1ce.parked"] {
            fs::write(held.join(file), OWN).expect("the other hold's is written");
        }
        assert_eq!(
            (said("5e551011.wake").as_deref(), said(".5e551011.named")),
            (Some(OWN), None),
            "its wake holds the node's mark, and nothing it was written through is left"
        );
        let mut taking = client_of(&machine);
        assert_eq!(taking.ask(&json!({"UnnameOwn": {}})), unnamed);
        for file in ["5e551011.again", "5e551011.wake"] {
            assert_eq!(said(file), None, "{file} is taken back");
        }
        assert_eq!(
            said("5e551011.next").as_deref(),
            Some("[\"pi\"]"),
            "one named from outside stands"
        );
        for file in ["b0b0d1ce.again", "b0b0d1ce.wake", "b0b0d1ce.parked"] {
            assert_eq!(said(file).as_deref(), Some(OWN), "{file} is another hold's");
        }
        // Asked again with nothing named, it is answered the same, and
        // of its asker's own hold whatever the ask goes on to say.
        let mut again = client_of(&machine);
        let others = json!({"UnnameOwn": {"held": "b0b0d1ce"}});
        assert_eq!(again.ask(&others), unnamed);
        for file in ["b0b0d1ce.again", "b0b0d1ce.wake", "b0b0d1ce.parked"] {
            assert_eq!(said(file).as_deref(), Some(OWN), "{file} stands still");
        }
        // It asks a connection of its own, as a naming does.
        let mut present = client_of(&machine);
        let told = present.ask(&json!({"Presence": {"presence": presence("01c3", "7WRKR1")}}));
        assert_eq!(told, json!({"Ok": "Present"}));
        let refused = present.ask(&json!({"UnnameOwn": {}}));
        let own = "a sprout, its end or carry, a lend, a run or naming opens a connection";
        assert_eq!(
            refused,
            json!({"Err": own}),
            "after a presence it takes none"
        );
    })
    .await
    .expect("the worker's run");
    // The node's log says which of the two went, each time.
    let went: Vec<String> = crate::lines::said()
        .into_iter()
        .filter_map(|line| {
            line.split_once(" named taken back: ")
                .map(|(_, went)| went.to_owned())
        })
        .collect();
    assert_eq!(
        went,
        ["its wake, its named program", "nothing, none standing"]
    );
}

// Council 000069: each word beside a naming is judged by whose it is,
// on its own, and a wake that stood before the naming stays another's.
#[tokio::test]
async fn a_taking_back_leaves_each_word_that_is_anothers() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let machine = worker_below(dir.path(), Some("\"fence\""), Some(P4242));
    let held = machine.held.clone();
    tokio::task::spawn_blocking(move || {
        let said = |file: &str| fs::read_to_string(held.join(file)).ok();
        let names =
            json!({"AgainOwn": {"command": ["pi", "--session", "01a2-ab"], "at_once": true}});
        let unnamed = json!({"Ok": {"Unnamed": {"held": "5e551011"}}});
        let (wake, parked) = ("5e551011.wake", "5e551011.parked");
        // What a naming from outside leaves a parked hold, written by
        // the one that names it so, isn't the node's mark.
        let record = held.join("5e551011.json");
        let stood = fs::read(&record).expect("its record");
        let mut kept: Value = serde_json::from_slice(&stood).expect("it is JSON");
        kept["parked"] = json!(true);
        fs::write(&record, kept.to_string()).expect("it is said parked");
        let roused = crate::hold::name_next(&held, "5e551011", &["pi".to_owned()]);
        assert!(roused.is_ok_and(|roused| roused), "named from outside");
        assert_eq!(said(wake).as_deref(), Some(OUTSIDE), "as one from outside");
        assert_ne!(OUTSIDE, OWN, "which the node's mark is told from");
        fs::write(&record, stood).expect("its record as it stood");
        for file in [wake, "5e551011.next"] {
            fs::remove_file(held.join(file)).expect("what it left goes");
        }
        // Before the naming, after it, and each word alone: the wake
        // as another writes it, and the program's own word that it
        // parks, which a taking back never touches.
        for (before, wakes, parks) in [
            (true, Some("{\"steered\":1}"), None),
            (true, Some(OUTSIDE), None),
            (true, None, Some("")),
            (false, Some("{}"), None),
            (false, Some(OUTSIDE), None),
            (false, None, Some("")),
            (false, Some("{}"), Some("")),
        ] {
            let anothers = || {
                for (file, body) in [(wake, wakes), (parked, parks)] {
                    if let Some(body) = body {
                        fs::write(held.join(file), body).expect("another writes it");
                    }
                }
            };
            if before {
                anothers();
            }
            let mut naming = client_of(&machine);
            assert!(naming.ask(&names).get("Ok").is_some(), "it is named");
            if !before {
                anothers();
            }
            let mut taking = client_of(&machine);
            assert_eq!(taking.ask(&json!({"UnnameOwn": {}})), unnamed);
            let case = format!("before {before}, wake {wakes:?}, parked {parks:?}");
            assert_eq!(said("5e551011.again"), None, "what it named goes: {case}");
            assert_eq!(said(wake).as_deref(), wakes, "another's wake alone: {case}");
            assert_eq!(said(parked).as_deref(), parks, "its own word alone: {case}");
            for file in [wake, parked] {
                let _ = fs::remove_file(held.join(file));
            }
        }
        // A file that can't be taken away is said, and its wake is
        // gone by then all the same.
        let mut naming = client_of(&machine);
        assert!(naming.ask(&names).get("Ok").is_some(), "it is named");
        fs::remove_file(held.join("5e551011.again")).expect("its again file goes");
        fs::create_dir(held.join("5e551011.again")).expect("and a folder stands there");
        let mut taking = client_of(&machine);
        let refused = taking.ask(&json!({"UnnameOwn": {}}));
        let why = "5e551011's named program couldn't be taken back";
        assert!(
            refused["Err"]
                .as_str()
                .is_some_and(|told| told.starts_with(why)),
            "what couldn't be taken away is said: {refused}"
        );
        assert_eq!(said(wake), None, "its wake went first");
    })
    .await
    .expect("the worker's run");
    // Its log says which went each of the seven times: the again file
    // alone where the wake was another's, and the wake with it in the
    // two that left it none; and the one that couldn't go.
    let said = crate::lines::said();
    let went = |what: &str| said.iter().filter(|line| line.ends_with(what)).count();
    assert_eq!(went(" named taken back: its named program"), 5, "{said:?}");
    let both = " named taken back: its wake, its named program";
    assert_eq!(went(both), 2, "{said:?}");
    let couldnt = "5e551011, held here, couldn't have what was named for it taken back: ";
    assert!(
        said.iter().any(|line| line.starts_with(couldnt)),
        "{said:?}"
    );
}

// Council 000078: a naming that failed took back whatever stood, an
// earlier naming answered Ok with it, and nothing asked that one
// failing once its again file was in place leaves none half made.
#[tokio::test]
async fn a_naming_that_fails_leaves_none_half_made() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let machine = worker_below(dir.path(), Some("\"fence\""), Some(P4242));
    let held = machine.held.clone();
    tokio::task::spawn_blocking(move || {
        let said = |file: &str| fs::read_to_string(held.join(file)).ok();
        let names = |session: &str| json!({"AgainOwn": {"command": ["pi", "--session", session], "at_once": true}});
        let failed = |answered: &Value| {
            let why = "5e551011's next program couldn't be named";
            answered["Err"]
                .as_str()
                .is_some_and(|told| told.starts_with(why))
        };
        let mut first = client_of(&machine);
        assert!(first.ask(&names("01a2-ab")).get("Ok").is_some(), "named");
        let earlier = said("5e551011.again");
        // One that can't stage its again file has changed nothing a
        // holder reads, so the earlier naming stands as it was answered.
        fs::create_dir(held.join(".5e551011.again")).expect("a folder where it stages");
        let mut second = client_of(&machine);
        let answered = second.ask(&names("01a2-cd"));
        assert!(failed(&answered), "it says it named none: {answered}");
        assert_eq!(
            (said("5e551011.again"), said("5e551011.wake").as_deref()),
            (earlier, Some(OWN)),
            "the earlier naming and its wake stand"
        );
        fs::remove_dir(held.join(".5e551011.again")).expect("the folder goes");
        // One whose wake can't be written has its again file in place
        // by then, over the earlier one's: the whole is taken back.
        fs::create_dir(held.join(".5e551011.named")).expect("a folder where its wake stages");
        let mut third = client_of(&machine);
        let answered = third.ask(&names("01a2-ef"));
        assert!(failed(&answered), "it says it named none: {answered}");
        assert_eq!(
            (said("5e551011.again"), said("5e551011.wake")),
            (None, None),
            "nothing named stands, so its next park starts no program taken back"
        );
        fs::remove_dir(held.join(".5e551011.named")).expect("the folder goes");
        // One staged whole that can't be put in place leaves nothing
        // it staged, and no wake.
        fs::create_dir(held.join("5e551011.again")).expect("a folder where it is placed");
        let mut fourth = client_of(&machine);
        let answered = fourth.ask(&names("01a2-ab"));
        assert!(failed(&answered), "it says it named none: {answered}");
        assert!(
            !held.join(".5e551011.again").exists() && !held.join("5e551011.wake").exists(),
            "what it staged is gone, and no wake is written"
        );
    })
    .await
    .expect("the worker's run");
    // Each is said on the node's log, and that the one whose again
    // file was in place was taken back whole.
    let said = crate::lines::said();
    let couldnt = "5e551011, held here, couldn't be named its next program: ";
    let failed = said.iter().filter(|line| line.starts_with(couldnt));
    assert_eq!(failed.count(), 3, "{said:?}");
    let whole = "5e551011's naming, its wake unwritten, was taken back whole, any before it too";
    assert_eq!(
        said.iter().filter(|line| *line == whole).count(),
        1,
        "{said:?}"
    );
}

// Taking back loosens nothing, so it is asked of a hold its node says
// is strict too, which may have been named while looser; but only by
// a process the node can place in one hold it started in a fence, on
// a node that names programs at all.
#[tokio::test]
async fn a_naming_is_taken_back_only_for_a_process_its_node_places_in_a_hold() {
    let named = ["5e551011.again", "5e551011.wake"];
    let since = "the process that asked can't be told from one that took its number since";
    for (said, program, apart, unread, why) in [
        (Some("\"strict\""), Some(P4242), true, false, None),
        (Some("\"fence\""), Some(P4242), true, false, None),
        (
            None,
            Some(P4242),
            true,
            false,
            Some("this node said no fence it started 5e551011 in"),
        ),
        (
            Some("\"none\""),
            Some(P4242),
            true,
            false,
            Some("this node said no fence it started 5e551011 in"),
        ),
        (
            None,
            None,
            true,
            false,
            Some("this process runs in no hold here"),
        ),
        (None, Some(P4242), true, true, Some(since)),
        (
            Some("\"fence\""),
            Some(P4242),
            false,
            false,
            Some("this node's sessions run as its own account"),
        ),
    ] {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let mut machine = worker_below(dir.path(), said, program);
        machine.starts_apart = apart;
        if unread {
            let pid = std::process::id().to_string();
            fs::remove_file(dir.path().join("proc").join(pid).join("stat"))
                .expect("when it started is said no more");
        }
        let held = machine.held.clone();
        for file in named {
            fs::write(held.join(file), OWN).expect("it is written as one named at once");
        }
        tokio::task::spawn_blocking(move || {
            let mut taking = client_of(&machine);
            let answered = taking.ask(&json!({"UnnameOwn": {}}));
            let told = answered["Err"].as_str();
            match why {
                Some(why) => assert!(
                    told.is_some_and(|told| told.starts_with(why)),
                    "refused, {why}: {answered}"
                ),
                None => assert_eq!(
                    answered,
                    json!({"Ok": {"Unnamed": {"held": "5e551011"}}}),
                    "taken back in the fence {said:?}"
                ),
            }
            for file in named {
                assert_eq!(
                    held.join(file).exists(),
                    why.is_some(),
                    "{file} stands only where it is refused: {answered}"
                );
            }
        })
        .await
        .expect("the worker's run");
    }
}
