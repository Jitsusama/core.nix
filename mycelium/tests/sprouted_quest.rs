//! `mycelium sprout --quest`, which names the quest a sprouted
//! session works: said to the node's own socket and to a worker
//! socket alike, and only where it is named; held to a quest's id by
//! the command before either is asked; and of a node from before the
//! word, asked once and no more, the command saying what that node
//! does take. And `--give` beside it, which asks that the machine
//! the session starts on be given that quest: said to either socket
//! only where it is asked, never without `--quest`, and of a node
//! from before it asked once, the command saying what that node
//! does take.
//!
//! The lead's ruling of 11 December 2026: a harness never writes a
//! socket, it runs this command, so a quest a cell has made for work
//! reaches the lane it starts for it by this option or not at all.

use std::path::Path;

mod sprout;
mod sprout_before;

use sprout::{always, checkout_on_tern, node_answering, worker_sprouts};
use sprout_before::{
    NOT_A_REQUEST, NOT_AN_ASK, Read, a_sprout_read_before, answered_as_json, as_a_node_reading,
    sprouted, started_in, the_one_ask,
};

/// The quest the sprouts below name.
const QUEST: &str = "QEST-20261207-K3STR1";

/// What the command says where its node is from before a sprout
/// named its quest.
const BEFORE_QUEST: &str = "the node here is older than --quest, so nothing was started: \
                            `mycelium sprout -- WORDS`, with no --quest, starts a lane that \
                            makes a hypha of its own";

/// Runs the call `words` say between their backticks, letter for
/// letter, from `cwd` as a worker's session held in the realm `work`
/// and told the worker socket `worker` runs it; whether it ran well
/// and what it said on its error stream. The words hold that one
/// thing in backticks and no other: a reader, or a cell handed a
/// refusal, runs the first it finds, so a second would be a call
/// no case ran.
fn the_call_lettered_runs(words: &str, home: &Path, cwd: &Path, worker: &Path) -> (bool, String) {
    let ticked: Vec<&str> = words.split('`').collect();
    let [_, call, _] = ticked.as_slice() else {
        panic!("one call between backticks and no other thing in any: {words}");
    };
    let mut said = call.split(' ');
    assert_eq!(
        said.next(),
        Some("mycelium"),
        "a call of the command: {call}"
    );
    let ran = std::process::Command::new(env!("CARGO_BIN_EXE_mycelium"))
        .args(said)
        .current_dir(cwd)
        .env("MYCELIUM_WORKER_SOCKET", worker)
        .env("HOME", home)
        .env("XDG_RUNTIME_DIR", home.join("r"))
        .env("XDG_STATE_HOME", home.join("s"))
        .env("MYCELIUM_REALM", "work")
        .env_remove("AGENTS_RUNTIME_DIR")
        .output()
        .expect("mycelium runs");
    let said = String::from_utf8_lossy(&ran.stderr).into_owned();
    (ran.status.success(), said)
}

/// What a node of the realm `work` refuses, at either of its sockets,
/// a sprout whose quest is no quest's id, as the cases beside each
/// socket hold it to, letter for letter.
const AT_A_SOCKET: &str = "\"not a quest\" isn't a hypha's id, so nothing was started: the key \
                           quest takes one to 40 letters, digits and dashes with no dash \
                           first, as a hypha's id is written: `mycelium --realm work hyphae \
                           list` lists them";

/// What an agents' machine's node answers an ask for the quests it holds:
/// one.
fn a_page_of_quests() -> serde_json::Value {
    serde_json::json!({"Ok": {"Hyphae": {"records": [{"id": QUEST}], "more": 0}}})
}

// A node from before the word refuses any sprout that says the key,
// so one that names no quest never says it: such a sprout starts on
// every node, as it did.
#[test]
fn a_sprout_naming_no_quest_says_no_such_key_to_either_socket() {
    let (home, rows) = checkout_on_tern();
    let own = home.path().join("now.sock");
    let asked = node_answering(&own, vec![always(started_in(&rows))]);
    let named = ["--socket", own.to_str().expect("a socket said in words")];
    let (ran, said) = worker_sprouts(home.path(), &rows, None, &named);
    assert!(ran, "it started at the node's own socket: {said}");
    let ask = the_one_ask(&asked);
    assert_eq!(ask["Sprout"].get("quest"), None, "no such key: {ask}");

    let worker = home.path().join("worker.sock");
    let asked = node_answering(&worker, vec![always(sprouted())]);
    let (ran, said) = worker_sprouts(home.path(), &rows, Some(&worker), &[]);
    assert!(ran, "it started below its hold: {said}");
    let ask = the_one_ask(&asked);
    assert_eq!(ask["Sprout"].get("quest"), None, "no such key: {ask}");
}

a_sprout_read_before!(
    /// At a node's own socket, before a sprout said what was typed
    /// or named its quest.
    OwnBeforeTyped { words, folder, from, on, needs, cwd, model, surface }
);
a_sprout_read_before!(
    /// At a node's own socket, before a sprout named its quest.
    OwnBeforeQuest { words, folder, from, on, needs, cwd, model, typed, surface }
);
a_sprout_read_before!(
    /// At a worker socket, before a sprout named its quest.
    BelowBeforeQuest { words, folder, on, zone, once, model, needs, from, typed }
);
a_sprout_read_before!(
    /// At a worker socket, before a sprout said what was typed or
    /// named its quest.
    BelowBeforeTyped { words, folder, on, zone, once, model, needs, from }
);

#[test]
fn a_sprout_naming_a_quest_says_it_to_its_nodes_own_socket() {
    let (home, rows) = checkout_on_tern();
    let own = home.path().join("now.sock");
    let asked = node_answering(&own, vec![always(started_in(&rows))]);
    let named = [
        "--socket",
        own.to_str().expect("a socket said in words"),
        "--quest",
        QUEST,
    ];

    let (ran, said) = worker_sprouts(home.path(), &rows, None, &named);

    assert!(ran, "it started: {said}");
    let ask = the_one_ask(&asked);
    assert_eq!(ask["Sprout"]["quest"], QUEST, "{ask}");
    assert_eq!(
        ask["Sprout"]["words"],
        serde_json::json!(["make", "tea"]),
        "it is none of its words"
    );
}

#[test]
fn a_sprout_naming_a_quest_says_it_to_a_worker_socket_below_its_hold_and_on_a_machine_beside() {
    let (home, rows) = checkout_on_tern();
    for (n, where_named) in [&[][..], &["--on", "wren", "--in", "areas/rows"]]
        .into_iter()
        .enumerate()
    {
        let worker = home.path().join(format!("worker-{n}.sock"));
        let asked = node_answering(&worker, vec![always(sprouted())]);
        let named = [where_named, &["--quest", QUEST]].concat();

        let (ran, said) = worker_sprouts(home.path(), &rows, Some(&worker), &named);

        assert!(ran, "it started, named {where_named:?}: {said}");
        let ask = the_one_ask(&asked);
        assert_eq!(
            ask["Sprout"]["quest"], QUEST,
            "named {where_named:?}: {ask}"
        );
    }
}

// The word goes into what the session is told and a command it is
// told to run, so the command holds it to a quest's id itself, in
// its option's own name, and asks no socket for what none takes.
#[test]
fn a_quest_that_is_no_id_is_refused_by_the_command_before_either_socket_is_asked() {
    let (home, rows) = checkout_on_tern();
    let takes = "isn't a hypha's id, so nothing was started: --quest takes one to 40 letters, \
                 digits and dashes with no dash first, as a hypha's id is written: `mycelium \
                 hyphae list` lists them";
    let wide = "x".repeat(200);
    let cases = [
        ("not a quest", "not a quest".to_owned()),
        (wide.as_str(), "x".repeat(80)),
    ];
    for (n, (quest, shown)) in cases.iter().enumerate() {
        let refusal = format!("{shown:?} {takes}");
        let own = home.path().join(format!("now-{n}.sock"));
        let worker = home.path().join(format!("worker-{n}.sock"));
        let asked_own = node_answering(&own, vec![always(started_in(&rows))]);
        let asked_below = node_answering(&worker, vec![always(sprouted())]);
        let own = own.to_str().expect("a socket said in words");
        let quest = format!("--quest={quest}");
        for (below, named) in [
            (None, &["--socket", own, &quest][..]),
            (Some(worker.as_path()), &[quest.as_str()]),
        ] {
            let (ran, said) = worker_sprouts(home.path(), &rows, below, named);
            assert!(!ran, "it is refused, below {below:?}: {said}");
            assert!(
                said.contains(&refusal),
                "saying how much of it and what works, below {below:?}: {said}"
            );
            let (ran, answer) = answered_as_json(home.path(), &rows, below, named);
            assert!(
                !ran,
                "with -o json the command fails too, below {below:?}: {answer}"
            );
            assert_eq!(
                answer,
                serde_json::json!({"Err": refusal}),
                "and answers as a socket answers a failure, below {below:?}"
            );
        }
        let asks = |asked: &std::sync::Mutex<Vec<String>>| asked.lock().expect("kept").len();
        assert_eq!(asks(&asked_own), 0, "the node's own socket was not asked");
        assert_eq!(asks(&asked_below), 0, "nor was the worker socket");
    }

    // The lead's term of 12 December 2026: a case runs the call each
    // refusal ends on, as lettered: the command's own, and the one a
    // socket's refusal says in its node's realm.
    let own = format!("\"not a quest\" {takes}");
    for (n, refusal) in [own.as_str(), AT_A_SOCKET].into_iter().enumerate() {
        let lists = home.path().join(format!("lists-{n}.sock"));
        let asked = node_answering(&lists, vec![always(a_page_of_quests())]);
        let (ran, said) = the_call_lettered_runs(refusal, home.path(), &rows, &lists);
        assert!(ran, "the call {refusal:?} ends on runs as lettered: {said}");
        assert_eq!(
            the_one_ask(&asked),
            serde_json::json!({"Hyphae": {}}),
            "and asks for the quests held, of {refusal:?}"
        );
    }
}

// A node from before the word refuses the whole ask, so nothing
// began. The same ask without the quest would start a lane that
// makes a quest of its own where one was named, so the command asks
// nothing more and ends on the call that node does take.
#[test]
fn a_node_from_before_a_sprout_named_its_quest_is_asked_once_and_the_command_says_what_works() {
    let (home, rows) = checkout_on_tern();
    for (n, json) in [false, true].into_iter().enumerate() {
        let own = home.path().join(format!("old-{n}.sock"));
        let worker = home.path().join(format!("old-worker-{n}.sock"));
        let before = || as_a_node_reading::<OwnBeforeQuest>(NOT_A_REQUEST, started_in(&rows));
        let below = || as_a_node_reading::<BelowBeforeQuest>(NOT_AN_ASK, sprouted());
        let asked_own = node_answering(&own, vec![before(), before()]);
        let asked_below = node_answering(&worker, vec![below(), below()]);
        let own = own.to_str().expect("a socket said in words");
        for (below, named, asked) in [
            (None, &["--socket", own, "--quest", QUEST][..], &asked_own),
            (Some(worker.as_path()), &["--quest", QUEST], &asked_below),
        ] {
            if json {
                let (ran, answer) = answered_as_json(home.path(), &rows, below, named);
                assert!(
                    !ran,
                    "with -o json the command fails too, below {below:?}: {answer}"
                );
                assert_eq!(
                    answer,
                    serde_json::json!({"Err": BEFORE_QUEST}),
                    "and answers as a socket answers a failure, below {below:?}"
                );
            } else {
                let (ran, said) = worker_sprouts(home.path(), &rows, below, named);
                assert!(!ran, "nothing started, below {below:?}: {said}");
                assert!(
                    said.trim_end().ends_with(BEFORE_QUEST),
                    "it ends on the call that node takes, below {below:?}: {said}"
                );
            }
            let ask = the_one_ask(asked);
            assert_eq!(ask["Sprout"]["quest"], QUEST, "which named it: {ask}");
        }
    }

    // The call it ends on runs as lettered, and that node takes it:
    // it names no quest, so the sprout is read whole and starts.
    let worker = home.path().join("old-worker-takes.sock");
    let below = as_a_node_reading::<BelowBeforeQuest>(NOT_AN_ASK, sprouted());
    let asked = node_answering(&worker, vec![below]);
    let (ran, said) = the_call_lettered_runs(BEFORE_QUEST, home.path(), &rows, &worker);
    assert!(
        ran,
        "the call it ends on starts a lane on that node: {said}"
    );
    let ask = the_one_ask(&asked);
    assert_eq!(
        ask["Sprout"]["words"],
        serde_json::json!(["WORDS"]),
        "asked as lettered: {ask}"
    );
    assert_eq!(ask["Sprout"].get("quest"), None, "naming no quest: {ask}");
}

/// What the command says where its node is from before a sprout
/// asked that its quest be given.
const BEFORE_GIVE: &str = "the node here is older than --give, so nothing was started: \
                           `mycelium sprout -- WORDS`, with no --quest and no --give, starts \
                           a lane that makes a hypha of its own";

a_sprout_read_before!(
    /// At a node's own socket, before a sprout asked that its quest
    /// be given.
    OwnBeforeGive {
        words, folder, from, asker, on, needs, tolerates, fence, cwd, model, typed, behind,
        quest, unattended, once, surface, typed_here, screen, quest_as, persons_model, kind
    }
);
a_sprout_read_before!(
    /// At a worker socket, before a sprout asked that its quest be
    /// given.
    BelowBeforeGive {
        words, folder, on, zone, once, model, needs, tolerates, from, quest, quest_as, typed,
        behind, unattended, fence, persons_model, kind
    }
);

// A harness that made a ramus for a lane's work asks, by one word,
// that the machine the lane starts on be given it. The word goes to
// the socket asked beside the quest, as a yes, and a sprout that
// says no such word says no such key, so it starts on every node as
// it did.
#[test]
fn a_sprout_that_asks_its_quest_be_given_says_so_to_either_socket_and_only_where_asked() {
    let (home, rows) = checkout_on_tern();
    for (n, give) in [true, false].into_iter().enumerate() {
        let own = home.path().join(format!("now-{n}.sock"));
        let worker = home.path().join(format!("worker-{n}.sock"));
        let asked_own = node_answering(&own, vec![always(started_in(&rows))]);
        let asked_below = node_answering(&worker, vec![always(sprouted())]);
        let own = own.to_str().expect("a socket said in words");
        let said: &[&str] = if give { &["--give"] } else { &[] };
        for (below, named, asked) in [
            (None, &["--socket", own, "--quest", QUEST][..], &asked_own),
            (Some(worker.as_path()), &["--quest", QUEST], &asked_below),
        ] {
            let named = [named, said].concat();
            let (ran, said) = worker_sprouts(home.path(), &rows, below, &named);
            assert!(ran, "it started, below {below:?}, give {give}: {said}");
            let ask = the_one_ask(asked);
            assert_eq!(ask["Sprout"]["quest"], QUEST, "which names it: {ask}");
            let wanted = give.then_some(serde_json::Value::Bool(true));
            assert_eq!(
                ask["Sprout"].get("give"),
                wanted.as_ref(),
                "a yes where it is asked and no key where it isn't, below {below:?}: {ask}"
            );
        }
    }
}

// The word asks that a machine be given the hypha `--quest` names,
// so the command takes it only beside that option and asks no
// socket for a gift of nothing.
#[test]
fn a_sprout_that_asks_a_gift_and_names_no_quest_is_refused_before_either_socket_is_asked() {
    let (home, rows) = checkout_on_tern();
    let own = home.path().join("now.sock");
    let worker = home.path().join("worker.sock");
    let asked_own = node_answering(&own, vec![always(started_in(&rows))]);
    let asked_below = node_answering(&worker, vec![always(sprouted())]);
    let own = own.to_str().expect("a socket said in words");
    for (below, named) in [
        (None, &["--socket", own, "--give"][..]),
        (Some(worker.as_path()), &["--give"]),
    ] {
        let (ran, said) = worker_sprouts(home.path(), &rows, below, named);
        assert!(!ran, "it is refused, below {below:?}: {said}");
        assert!(
            said.contains("--quest <ID>"),
            "naming the option it goes beside, below {below:?}: {said}"
        );
    }
    let asks = |asked: &std::sync::Mutex<Vec<String>>| asked.lock().expect("kept").len();
    assert_eq!(asks(&asked_own), 0, "the node's own socket was not asked");
    assert_eq!(asks(&asked_below), 0, "nor was the worker socket");
}

// A node from before the word refuses the whole ask, so nothing
// began. The same ask without the word would start a session where
// its quest isn't held, so the command asks nothing more and ends
// on the call that node does take.
#[test]
fn a_node_from_before_a_sprout_asked_a_gift_is_asked_once_and_the_command_says_what_works() {
    let (home, rows) = checkout_on_tern();
    for (n, json) in [false, true].into_iter().enumerate() {
        let own = home.path().join(format!("old-{n}.sock"));
        let worker = home.path().join(format!("old-worker-{n}.sock"));
        let before = || as_a_node_reading::<OwnBeforeGive>(NOT_A_REQUEST, started_in(&rows));
        let below = || as_a_node_reading::<BelowBeforeGive>(NOT_AN_ASK, sprouted());
        let asked_own = node_answering(&own, vec![before(), before()]);
        let asked_below = node_answering(&worker, vec![below(), below()]);
        let own = own.to_str().expect("a socket said in words");
        for (below, named, asked) in [
            (
                None,
                &["--socket", own, "--quest", QUEST, "--give"][..],
                &asked_own,
            ),
            (
                Some(worker.as_path()),
                &["--quest", QUEST, "--give"],
                &asked_below,
            ),
        ] {
            if json {
                let (ran, answer) = answered_as_json(home.path(), &rows, below, named);
                assert!(
                    !ran,
                    "with -o json the command fails too, below {below:?}: {answer}"
                );
                assert_eq!(
                    answer,
                    serde_json::json!({"Err": BEFORE_GIVE}),
                    "and answers as a socket answers a failure, below {below:?}"
                );
            } else {
                let (ran, said) = worker_sprouts(home.path(), &rows, below, named);
                assert!(!ran, "nothing started, below {below:?}: {said}");
                assert!(
                    said.trim_end().ends_with(BEFORE_GIVE),
                    "it ends on the call that node takes, below {below:?}: {said}"
                );
            }
            let ask = the_one_ask(asked);
            assert_eq!(ask["Sprout"]["give"], true, "which asked it: {ask}");
        }
    }

    // The call it ends on runs as lettered, and that node takes it:
    // it names no quest and asks no gift, so the sprout is read whole
    // and starts.
    let worker = home.path().join("old-worker-takes.sock");
    let below = as_a_node_reading::<BelowBeforeGive>(NOT_AN_ASK, sprouted());
    let asked = node_answering(&worker, vec![below]);
    let (ran, said) = the_call_lettered_runs(BEFORE_GIVE, home.path(), &rows, &worker);
    assert!(
        ran,
        "the call it ends on starts a lane on that node: {said}"
    );
    let ask = the_one_ask(&asked);
    assert_eq!(ask["Sprout"].get("quest"), None, "naming no quest: {ask}");
    assert_eq!(ask["Sprout"].get("give"), None, "asking no gift: {ask}");
}

// A node's own socket reads `typed` before `quest`, so one from
// before both refuses for the first: that ask goes once more without
// what was typed, as it did, and the refusal for the quest is the
// sprout's answer. A worker socket is told the quest first, and is
// asked once.
#[test]
fn a_node_from_before_what_was_typed_too_is_asked_again_for_that_alone_and_starts_nothing() {
    let (home, rows) = checkout_on_tern();
    let typed = serde_json::json!({"line": "7e".repeat(32), "at": 1_796_999_880_000_i64,
                                   "changes": ["harbour#12"]})
    .to_string();
    let own = home.path().join("older.sock");
    let older = || as_a_node_reading::<OwnBeforeTyped>(NOT_A_REQUEST, started_in(&rows));
    let asked = node_answering(&own, vec![older(), older(), older()]);
    let own = own.to_str().expect("a socket said in words");
    let named = ["--socket", own, "--typed", &typed, "--quest", QUEST];

    let (ran, said) = worker_sprouts(home.path(), &rows, None, &named);

    assert!(!ran, "nothing started: {said}");
    assert!(said.trim_end().ends_with(BEFORE_QUEST), "{said}");
    {
        let asked = asked.lock().expect("the asks kept");
        assert_eq!(asked.len(), 2, "asked, and once more: {asked:?}");
        let first: serde_json::Value = serde_json::from_str(&asked[0]).expect("an ask is JSON");
        let second: serde_json::Value = serde_json::from_str(&asked[1]).expect("an ask is JSON");
        assert!(first["Sprout"].get("typed").is_some(), "{first}");
        assert_eq!(second["Sprout"].get("typed"), None, "{second}");
        assert_eq!(
            second["Sprout"]["quest"], QUEST,
            "the quest is never left out"
        );
    }

    let worker = home.path().join("older-worker.sock");
    let older = || as_a_node_reading::<BelowBeforeTyped>(NOT_AN_ASK, sprouted());
    let asked = node_answering(&worker, vec![older(), older()]);
    let named = ["--typed", &typed, "--quest", QUEST];

    let (ran, said) = worker_sprouts(home.path(), &rows, Some(&worker), &named);

    assert!(!ran, "nothing started below either: {said}");
    assert!(said.trim_end().ends_with(BEFORE_QUEST), "{said}");
    let ask = the_one_ask(&asked);
    assert_eq!(ask["Sprout"]["quest"], QUEST, "{ask}");
}
