//! `mycelium claims` as its own process: which trees cut for
//! sessions are still claimed, read from a folder of claims and
//! asked of the node at the socket named, each session by its id.
//! It says of each claim that its tree is kept, may go or is
//! neither and why, and counts them; it removes nothing; and
//! whatever it can't read or the node can't say keeps the tree.
//!
//! Long because each test writes a folder of claims of its own,
//! stands a node in to answer for their sessions, and says the
//! whole answer it expects, a line for each claim.

use std::io::{BufRead as _, BufReader, Write as _};
use std::os::unix::net::UnixListener;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};
use std::sync::{Arc, Mutex};

use serde_json::{Value, json};

mod room;

/// Long before any grace: an end a node first saw then.
const LONG_AGO: &str = "2026-01-01T00:00:00Z";

/// A socket at `path` that answers the first line asked on each
/// connection as a node answers how sessions stand and hangs up, as
/// a worker socket does, keeping every line it was asked.
fn stand_in(path: &Path) -> Arc<Mutex<Vec<Value>>> {
    let listener = UnixListener::bind(path).expect("a socket");
    let asked = Arc::new(Mutex::new(Vec::new()));
    let heard = asked.clone();
    std::thread::spawn(move || {
        for stream in listener.incoming() {
            let Ok(stream) = stream else { return };
            let mut writing = stream.try_clone().expect("the socket clones");
            let Some(Ok(line)) = BufReader::new(stream).lines().next() else {
                continue;
            };
            let asked: Value = serde_json::from_str(&line).expect("a line of JSON is asked");
            let answer = node(&asked);
            heard.lock().expect("what was asked").push(asked);
            let _ = writeln!(writing, "{answer}");
        }
    });
    asked
}

/// What a node answers `asked`: each session it knows one way, one
/// whose id begins `0f` as ended long ago by `own`, `seen` and
/// `leaving`, as a node says of a session it watched, `0c5a` by
/// `own` alone, as a node older than
/// `seen` noted it, `0c5b` by the two the other way about, `0c5c`
/// to `0c5f` by lists near the two that aren't them, `0c6a` by
/// `own` alone as this is asked and `0c6b` so with no time that
/// reads, `0c70` by `own`, `seen` then `leaving`, as a node says of
/// a session it watched, `0c71` by `own` then `seen` and no more,
/// as it says of one it didn't, `0c72` so as this is asked, `0c73`
/// by `own` then `leaving`, `0c74` by `own`, `seen` then a word
/// that is no rule of these, `0c75` by `session` then `spoke`, as
/// a node is to say the rules `0c57` ends by, any other as
/// not known, `0c9a` left out of its answer, and an ask naming
/// `0bad` or `0zad` refused.
fn node(asked: &Value) -> Value {
    let Some(ids) = asked["Stands"].as_array() else {
        return json!({"Err": "not a request: no ask of how sessions stand"});
    };
    if ids.iter().any(|id| id == "0bad" || id == "0zad") {
        return json!({"Err": "this node says nothing of how sessions stand"});
    }
    let now = jiff::Timestamp::now();
    let two_days = (now - jiff::SignedDuration::from_hours(48)).to_string();
    let now = now.to_string();
    let stands: serde_json::Map<String, Value> = (ids.iter())
        .filter_map(Value::as_str)
        .filter(|id| *id != "0c9a")
        .map(|id| {
            let stands = match id {
                "0c51" => json!({"is": "runs"}),
                "0c52" => json!({"is": "parked"}),
                "0c53" => json!({"is": "carried", "to": "kestrel"}),
                "0c00" | "0c54" | "0c64" | "0c70" | "0cff" => {
                    json!({"is": "ended", "since": LONG_AGO, "by": ["own", "seen", "leaving"]})
                }
                "0c48" => {
                    json!({"is": "ended", "since": two_days, "by": ["own", "seen", "leaving"]})
                }
                "0c55" => json!({"is": "ended", "since": now, "by": ["own", "seen", "leaving"]}),
                "0c56" => json!({"is": "ended", "since": LONG_AGO}),
                "0c57" => json!({"is": "ended", "since": LONG_AGO, "by": ["seat", "spoke"]}),
                "0c58" => {
                    json!({"is": "ended", "since": LONG_AGO,
                           "by": ["own", "seen", "leaving", "later"]})
                }
                "0c59" => {
                    json!({"is": "ended", "since": "no time", "by": ["own", "seen", "leaving"]})
                }
                "0c5a" => json!({"is": "ended", "since": LONG_AGO, "by": ["own"]}),
                "0c5b" => json!({"is": "ended", "since": LONG_AGO, "by": ["seen", "own"]}),
                "0c5c" => json!({"is": "ended", "since": LONG_AGO, "by": ["seen"]}),
                "0c5d" => json!({"is": "ended", "since": LONG_AGO, "by": ["own", "later"]}),
                "0c5e" => {
                    json!({"is": "ended", "since": LONG_AGO,
                           "by": ["later", "own", "seen", "leaving"]})
                }
                "0c5f" => {
                    json!({"is": "ended", "since": LONG_AGO,
                           "by": ["own", "seen", "leaving", "leaving"]})
                }
                "0c6a" => json!({"is": "ended", "since": now, "by": ["own"]}),
                "0c6b" => json!({"is": "ended", "since": "no time", "by": ["own"]}),
                "0c71" => json!({"is": "ended", "since": LONG_AGO, "by": ["own", "seen"]}),
                "0c72" => json!({"is": "ended", "since": now, "by": ["own", "seen"]}),
                "0c73" => json!({"is": "ended", "since": LONG_AGO, "by": ["own", "leaving"]}),
                "0c74" => json!({"is": "ended", "since": LONG_AGO, "by": ["own", "seen", "later"]}),
                "0c75" => json!({"is": "ended", "since": LONG_AGO, "by": ["session", "spoke"]}),
                ended if ended.starts_with("0f") => {
                    json!({"is": "ended", "since": LONG_AGO, "by": ["own", "seen", "leaving"]})
                }
                _ => json!({"is": "unknown"}),
            };
            (id.to_owned(), stands)
        })
        .collect();
    json!({"Ok": {"Stands": stands}})
}

/// What `mycelium claims` and `words` did with what it printed,
/// naming no socket: the caller's words say which it asks.
fn on_a_machine(home: &Path, words: &[&str]) -> (Output, String) {
    let ran = Command::new(env!("CARGO_BIN_EXE_mycelium"))
        .args(["--realm", "work", "claims"])
        .args(words)
        .env("HOME", home)
        .env("XDG_RUNTIME_DIR", home)
        .env("XDG_STATE_HOME", home)
        .env_remove("AGENTS_RUNTIME_DIR")
        .env_remove("MYCELIUM_WORKER_SOCKET")
        .stdin(Stdio::null())
        .output()
        .expect("mycelium runs");
    let printed = String::from_utf8_lossy(&ran.stdout).into_owned();
    (ran, printed)
}

/// A home with a socket's path and an empty folder of claims in it.
fn home() -> (tempfile::TempDir, PathBuf, PathBuf) {
    let home = tempfile::tempdir().expect("a home");
    let socket = home.path().join("stand-in.sock");
    let claims = home.path().join("cut");
    std::fs::create_dir(&claims).expect("a folder of claims");
    (home, socket, claims)
}

/// A claim kept in `claims` as `name`, saying `said`.
fn claim(claims: &Path, name: &str, said: &Value) {
    std::fs::write(claims.join(name), said.to_string()).expect("a claim is kept");
}

/// A claim kept as `name.json` on the tree `/trees/name`, in the
/// name of each of `sessions`.
fn claimed(claims: &Path, name: &str, sessions: &[&str]) {
    let said = json!({
        "identity": {"key": name}, "path": format!("/trees/{name}"),
        "owners": [{"pid": 2, "startedAt": 1}], "sessions": sessions,
    });
    claim(claims, &format!("{name}.json"), &said);
}

/// The words `mycelium claims` takes to read `claims` and ask the
/// node at `socket`, as JSON lines.
fn words<'a>(claims: &'a Path, socket: &'a Path) -> [&'a str; 5] {
    let text = |path: &'a Path| path.to_str().expect("a path of text");
    [text(claims), "--socket", text(socket), "-o", "json"]
}

/// Each line `printed` holds, as JSON.
fn lines(printed: &str) -> Vec<Value> {
    (printed.lines())
        .map(|line| serde_json::from_str(line).expect("a line of JSON"))
        .collect()
}

// The lead's ruling of 9 December 2026: a node says `leaving` after
// `own` and `seen` only of a session it watched, so the end by those
// two alone became the unsure one, of a session the node never saw
// running or couldn't read at a look since. A reader that took the
// two would keep the watched end by its rules and free the unsure
// one. It takes all three and no fewer: two words are said apart,
// neither kept nor free, and free no tree.
#[test]
fn a_tree_is_freed_only_by_an_end_its_node_watched() {
    let (home, socket, claims) = home();
    let _asked = stand_in(&socket);
    claimed(&claims, "a-watched", &["0c70"]);
    claimed(&claims, "b-unwatched", &["0c71"]);
    claimed(&claims, "c-unwatched-fresh", &["0c72"]);
    claimed(&claims, "d-no-seen", &["0c73"]);
    claimed(&claims, "e-one-unwatched", &["0c70", "0c71"]);

    let (ran, printed) = on_a_machine(home.path(), &words(&claims, &socket));
    let failed = String::from_utf8_lossy(&ran.stderr);
    assert!(ran.status.success(), "{failed}");
    let lines = lines(&printed);
    let said: Vec<(&str, &str)> = (lines.iter())
        .take(5)
        .map(|line| {
            let word = |key: &str| line[key].as_str().expect("a word");
            (word("is"), word("why"))
        })
        .collect();
    assert_eq!(
        said,
        [
            ("free", "ended"),
            ("lesser", "lesser"),
            ("kept", "grace"),
            ("kept", "rules"),
            ("lesser", "lesser"),
        ],
        "{printed}"
    );
}

// Joel's words of 7 December 2026: "a tree has to be claimed by one
// or more cells, once none lay claim, they get purged." Nothing read
// the claims against how their sessions stand. HBZALA's conditions
// on what does (323d7b21): a tree may go only on `ended`; `runs`,
// `parked`, `carried` and `unknown` each keep it; an end with no
// rule it was judged by is no end; an end gets a grace of its own.
// And its bar on a room (ea8a8850): an end judged by `seat` and
// `spoke` frees nothing yet.
#[test]
fn a_tree_may_go_only_where_each_session_that_claims_it_ended_past_the_grace() {
    let (home, socket, claims) = home();
    let asked = stand_in(&socket);
    let tree = home.path().join("a tree");
    std::fs::create_dir(&tree).expect("a tree");
    std::fs::write(tree.join("work"), "unsaved").expect("work in it");
    claim(
        &claims,
        "a-ended.json",
        &json!({"path": tree, "sessions": ["0c54"]}),
    );
    claimed(&claims, "b-both-ended", &["0c64", "0c54"]);
    claimed(&claims, "c-one-runs", &["0c54", "0c51"]);
    claimed(&claims, "d-parked", &["0c52"]);
    claimed(&claims, "e-carried", &["0c53"]);
    claimed(&claims, "f-unknown", &["0c99"]);
    claimed(&claims, "g-unanswered", &["0c9a"]);
    claimed(&claims, "h-fresh", &["0c55"]);
    claimed(&claims, "i-no-rule", &["0c56"]);
    claimed(&claims, "j-seat", &["0c57"]);
    claimed(&claims, "k-later-rule", &["0c58"]);
    claimed(&claims, "l-no-time", &["0c59"]);
    claimed(&claims, "m-own-alone", &["0c5a"]);
    claimed(&claims, "n-other-order", &["0c5b"]);

    let (ran, printed) = on_a_machine(home.path(), &words(&claims, &socket));
    let failed = String::from_utf8_lossy(&ran.stderr);
    assert!(ran.status.success(), "{failed}");
    let lines = lines(&printed);
    let said: Vec<(&str, &str, &str)> = (lines.iter())
        .take(14)
        .map(|line| {
            let word = |key: &str| line[key].as_str().expect("a word");
            (word("claim"), word("is"), word("why"))
        })
        .collect();
    assert_eq!(
        said,
        [
            ("a-ended.json", "free", "ended"),
            ("b-both-ended.json", "free", "ended"),
            ("c-one-runs.json", "kept", "runs"),
            ("d-parked.json", "kept", "parked"),
            ("e-carried.json", "kept", "carried"),
            ("f-unknown.json", "kept", "unknown"),
            ("g-unanswered.json", "kept", "unknown"),
            ("h-fresh.json", "kept", "grace"),
            ("i-no-rule.json", "kept", "unjudged"),
            ("j-seat.json", "kept", "seat"),
            ("k-later-rule.json", "kept", "rules"),
            ("l-no-time.json", "kept", "unjudged"),
            ("m-own-alone.json", "lesser", "lesser"),
            ("n-other-order.json", "kept", "rules"),
        ],
        "a line each, in the order of the claims' names: {printed}"
    );
    assert_eq!(
        (&lines[0]["tree"], &lines[1]["tree"], &lines[2]["sessions"]),
        (
            &json!(tree),
            &json!("/trees/b-both-ended"),
            &json!({"0c51": {"is": "runs"},
                    "0c54": {"is": "ended", "since": LONG_AGO,
                             "by": ["own", "seen", "leaving"]}})
        ),
        "each names its tree, and each session as the node said it stands"
    );
    assert_eq!(
        lines[14],
        json!({"claims": 14, "free": 2, "lesser": 1, "kept": 11, "runs": 1, "parked": 1,
               "carried": 1, "unknown": 2, "grace": 1, "unjudged": 2, "seat": 1,
               "rules": 2, "shared": 0, "unnamed": 0, "unread": 0}),
        "the count of each last, those kept by unknown and carried among them, and an \
         end by lesser rules counted as neither kept nor free"
    );
    assert_eq!(lines.len(), 15, "{printed}");
    let ids = ["0c51", "0c52", "0c53", "0c54", "0c55", "0c56", "0c57"];
    let ids = [
        ids,
        ["0c58", "0c59", "0c5a", "0c5b", "0c64", "0c99", "0c9a"],
    ]
    .concat();
    assert_eq!(
        *asked.lock().expect("what was asked"),
        [json!({"Stands": ids})],
        "one line is asked, naming each session once"
    );
    assert_eq!(
        std::fs::read_to_string(tree.join("work")).ok().as_deref(),
        Some("unsaved"),
        "a tree that may go is left as it was: nothing is removed"
    );
    assert_eq!(
        std::fs::read_dir(&claims).expect("the claims").count(),
        14,
        "nor is any claim"
    );
}

// HBZALA's row of 8 December 2026 (965b45ca): one session that
// keeps a tree keeps it wherever its id falls among those that
// ended, the first, the last or between them.
#[test]
fn one_session_that_keeps_among_ended_ones_keeps_the_tree() {
    let (home, socket, claims) = home();
    let _asked = stand_in(&socket);
    let keeps = [
        ("0c51", "runs"),
        ("0c52", "parked"),
        ("0c53", "carried"),
        ("0c55", "grace"),
        ("0c56", "unjudged"),
        ("0c57", "seat"),
        ("0c58", "rules"),
        ("0c59", "unjudged"),
        ("0c5b", "rules"),
        ("0c5c", "rules"),
        ("0c5d", "rules"),
        ("0c5e", "rules"),
        ("0c5f", "rules"),
        ("0c74", "rules"),
        ("0c99", "unknown"),
        ("0c9a", "unknown"),
    ];
    for (keeper, _) in keeps {
        claimed(
            &claims,
            &format!("{keeper}-between"),
            &["0c00", keeper, "0cff"],
        );
        claimed(&claims, &format!("{keeper}-first"), &[keeper, "0cff"]);
        claimed(&claims, &format!("{keeper}-last"), &["0c00", keeper]);
    }
    // An end by `own` alone frees none either, and keeps none: its
    // tree is said apart wherever its id falls among those ended.
    claimed(&claims, "0c5a-between", &["0c00", "0c5a", "0cff"]);
    claimed(&claims, "0c5a-first", &["0c5a", "0cff"]);
    claimed(&claims, "0c5a-last", &["0c00", "0c5a"]);
    claimed(&claims, "all-ended", &["0c00", "0c54", "0cff"]);

    let (ran, printed) = on_a_machine(home.path(), &words(&claims, &socket));
    let failed = String::from_utf8_lossy(&ran.stderr);
    assert!(ran.status.success(), "{failed}");
    let mut lines = lines(&printed);
    let counts = lines.pop().expect("the counts");
    assert_eq!(
        (&counts["claims"], &counts["free"], &counts["lesser"]),
        (&json!(52), &json!(1), &json!(3))
    );
    for line in lines {
        let claim = line["claim"].as_str().expect("its claim");
        let said = (line["is"].as_str(), line["why"].as_str());
        let keeper = keeps.iter().find(|(keeper, _)| claim.starts_with(keeper));
        match keeper {
            Some((_, why)) => assert_eq!(said, (Some("kept"), Some(*why)), "{line}"),
            None if claim.starts_with("0c5a") => {
                assert_eq!(said, (Some("lesser"), Some("lesser")), "{line}");
            }
            None => assert_eq!(said, (Some("free"), Some("ended")), "{line}"),
        }
    }
}

// A node whose sessions run as another account is to say `session`
// for the rule it judges an end by, where it says the word `0c57`
// ends by here, and no build may meet a word it can't read. So this
// reads either as the one rule before any node says the new one. A
// reader from before this took the new word for a rule not taken
// here, which keeps the tree too, so neither order of the two frees
// one.
#[test]
fn an_end_by_a_sessions_rule_is_one_rule_by_either_word() {
    let (home, socket, claims) = home();
    let _asked = stand_in(&socket);
    claimed(&claims, "a-old-word", &["0c57"]);
    claimed(&claims, "b-new-word", &["0c75"]);
    claimed(&claims, "c-new-among-ended", &["0c00", "0c75", "0cff"]);

    let (ran, printed) = on_a_machine(home.path(), &words(&claims, &socket));
    let failed = String::from_utf8_lossy(&ran.stderr);
    assert!(ran.status.success(), "{failed}");
    let mut lines = lines(&printed);
    let counts = lines.pop().expect("the counts");
    let said = |line: &Value| (line["is"].clone(), line["why"].clone());
    let old = said(&lines[0]);
    assert_eq!(
        old.0,
        json!("kept"),
        "the old word keeps its tree: {printed}"
    );
    assert_eq!(
        said(&lines[1]),
        old,
        "the new is read as the old is: {printed}"
    );
    assert_eq!(said(&lines[2]), old, "among ended ones too: {printed}");
    assert_eq!(
        (&counts["claims"], &counts["kept"], &counts["rules"]),
        (&json!(3), &json!(3), &json!(0)),
        "and neither is counted as a rule not taken here: {printed}"
    );
}

// KP0L6A's ruling of 9 December 2026 (40acbbed): an end by fewer
// rules than are taken is said apart from a kept tree and a free
// one, so nothing reads it as free and what removes trees can weigh
// it by what else it reads. It is no end taken: whatever keeps a
// tree keeps it over such an end, a grace and a time that doesn't
// read among them, and it is one claim's for every claim of its
// tree, of one around it and of one within it.
#[test]
fn an_end_by_fewer_rules_is_said_apart_from_a_kept_tree_and_a_free_one() {
    let (home, socket, claims) = home();
    let _asked = stand_in(&socket);
    let tree = |name: &str, path: &str, sessions: &[&str]| {
        claim(
            &claims,
            &format!("{name}.json"),
            &json!({"path": path, "sessions": sessions}),
        );
    };
    tree("a-alone", "/trees/a", &["0c5a"]);
    tree("b-runs-too", "/trees/b", &["0c5a", "0c51"]);
    tree("c-fresh", "/trees/c", &["0c6a"]);
    tree("d-no-time", "/trees/d", &["0c6b"]);
    tree("e-seat-too", "/trees/e", &["0c57", "0c5a"]);
    tree("f-rules-too", "/trees/f", &["0c5a", "0c58"]);
    tree("g-same", "/trees/g", &["0c5a"]);
    tree("h-same-ended", "/trees/g/", &["0c54"]);
    tree("i-around", "/trees/i", &["0c54"]);
    tree("j-within", "/trees/i/inner", &["0c5a"]);
    tree("k-within-ended", "/trees/k/inner", &["0c54"]);
    tree("l-around", "/trees/k", &["0c5a"]);
    tree("m-kept-around", "/trees/m", &["0c51"]);
    tree("n-within-kept", "/trees/m/inner", &["0c5a"]);
    tree("o-beside", "/trees/gh", &["0c54"]);

    let (ran, printed) = on_a_machine(home.path(), &words(&claims, &socket));
    let failed = String::from_utf8_lossy(&ran.stderr);
    assert!(ran.status.success(), "{failed}");
    let lines = lines(&printed);
    let said: Vec<(&str, &str)> = (lines.iter())
        .take(15)
        .map(|line| {
            let word = |key: &str| line[key].as_str().expect("a word");
            (word("is"), word("why"))
        })
        .collect();
    assert_eq!(
        said,
        [
            ("lesser", "lesser"),
            ("kept", "runs"),
            ("kept", "grace"),
            ("kept", "unjudged"),
            ("kept", "seat"),
            ("kept", "rules"),
            ("lesser", "lesser"),
            ("lesser", "lesser"),
            ("lesser", "lesser"),
            ("lesser", "lesser"),
            ("lesser", "lesser"),
            ("lesser", "lesser"),
            ("kept", "runs"),
            ("kept", "shared"),
            ("free", "ended"),
        ],
        "{printed}"
    );
    assert_eq!(
        (&lines[15]["free"], &lines[15]["lesser"], &lines[15]["kept"]),
        (&json!(1), &json!(7), &json!(7)),
        "each counted once, a tree neither kept nor free in neither count: {printed}"
    );
}

// Beside a claim that names no tree that reads, which may claim
// any, a tree whose session ended by fewer rules is kept as one
// said free is.
#[test]
fn a_claim_that_cant_be_read_keeps_a_tree_ended_by_fewer_rules() {
    let (home, socket, claims) = home();
    let _asked = stand_in(&socket);
    claimed(&claims, "a-own-alone", &["0c5a"]);
    std::fs::write(claims.join("b-torn.json"), "{\"path\": ").expect("a torn claim");

    let (ran, printed) = on_a_machine(home.path(), &words(&claims, &socket));
    let failed = String::from_utf8_lossy(&ran.stderr);
    assert!(ran.status.success(), "{failed}");
    let lines = lines(&printed);
    assert_eq!(
        (lines[0]["is"].as_str(), lines[0]["why"].as_str()),
        (Some("kept"), Some("shared")),
        "{printed}"
    );
    assert_eq!(lines[2]["lesser"], json!(0), "{printed}");
}

// The council on the lesser word (000086 F3, F14, F20) and the one
// that answers for this machine's safety (e5cd3590): a line that is
// lesser by another claim's end lists only ends by the rules taken,
// so whoever weighs that line's sessions alone weighs nothing. Each
// lesser line names the claims it is so by: those lesser in their
// own right of its tree, then of each tree around it, then of each
// within it. One that a keeper beside it keeps still makes a free
// tree beside it lesser, and is named; a tree lesser only by a
// neighbour makes no third so.
#[test]
fn a_tree_neither_kept_nor_free_names_the_claims_it_is_so_by() {
    let (home, socket, claims) = home();
    let _asked = stand_in(&socket);
    let tree = |name: &str, path: &str, sessions: &[&str]| {
        claim(
            &claims,
            &format!("{name}.json"),
            &json!({"path": path, "sessions": sessions}),
        );
    };
    tree("a-alone", "/trees/a", &["0c5a"]);
    tree("b-same", "/trees/b", &["0c5a"]);
    tree("c-same-ended", "/trees/b/", &["0c54"]);
    tree("d-around", "/trees/d", &["0c54"]);
    tree("e-within", "/trees/d/inner", &["0c5a"]);
    tree("f-beside-within", "/trees/d/other", &["0c54"]);
    tree("g-kept-by-inner", "/trees/g", &["0c5a"]);
    tree("h-runs", "/trees/g/x", &["0c51"]);
    tree("i-beside-runs", "/trees/g/y", &["0c54"]);
    tree("j-two", "/trees/j", &["0c5a"]);
    tree("k-two-within", "/trees/j/in", &["0c5a"]);

    let (ran, printed) = on_a_machine(home.path(), &words(&claims, &socket));
    let failed = String::from_utf8_lossy(&ran.stderr);
    assert!(ran.status.success(), "{failed}");
    let lines = lines(&printed);
    let said: Vec<(&str, Value)> = (lines.iter())
        .take(11)
        .map(|line| (line["is"].as_str().expect("a word"), line["from"].clone()))
        .collect();
    assert_eq!(
        said,
        [
            ("lesser", json!(["a-alone.json"])),
            ("lesser", json!(["b-same.json"])),
            ("lesser", json!(["b-same.json"])),
            ("lesser", json!(["e-within.json"])),
            ("lesser", json!(["e-within.json"])),
            ("free", Value::Null),
            ("kept", Value::Null),
            ("kept", Value::Null),
            ("lesser", json!(["g-kept-by-inner.json"])),
            ("lesser", json!(["j-two.json", "k-two-within.json"])),
            ("lesser", json!(["k-two-within.json", "j-two.json"])),
        ],
        "{printed}"
    );
    assert!(
        lines.iter().all(|line| line.get("more").is_none()),
        "none is lesser by more than it names: {printed}"
    );
}

// Each tree around it and each within it is named, however far:
// those around from the nearest out, then those within by their
// paths, and none of a tree only beside it whose name starts as
// its own does (council 000087 F5).
#[test]
fn a_lesser_line_names_each_tree_around_it_then_each_within_it() {
    let (home, socket, claims) = home();
    let _asked = stand_in(&socket);
    let tree = |name: &str, path: &str, session: &str| {
        claim(
            &claims,
            &format!("{name}.json"),
            &json!({"path": path, "sessions": [session]}),
        );
    };
    tree("a-free", "/trees/p", "0c54");
    tree("b-in", "/trees/p/a", "0c5a");
    tree("c-deep", "/trees/p/a/deep", "0c5a");
    tree("d-in-too", "/trees/p/b", "0c5a");
    tree("e-beside", "/trees/pa", "0c5a");
    tree("f-outer", "/trees/q", "0c5a");
    tree("g-mid", "/trees/q/r", "0c5a");
    tree("h-free", "/trees/q/r/s", "0c54");
    tree("i-below", "/trees/q/r/s/t", "0c5a");

    let (ran, printed) = on_a_machine(home.path(), &words(&claims, &socket));
    let failed = String::from_utf8_lossy(&ran.stderr);
    assert!(ran.status.success(), "{failed}");
    let lines = lines(&printed);
    let from: Vec<&Value> = lines.iter().take(9).map(|line| &line["from"]).collect();
    assert_eq!(
        from,
        [
            &json!(["b-in.json", "c-deep.json", "d-in-too.json"]),
            &json!(["b-in.json", "c-deep.json"]),
            &json!(["c-deep.json", "b-in.json"]),
            &json!(["d-in-too.json"]),
            &json!(["e-beside.json"]),
            &json!(["f-outer.json", "g-mid.json", "i-below.json"]),
            &json!(["g-mid.json", "f-outer.json", "i-below.json"]),
            &json!(["g-mid.json", "f-outer.json", "i-below.json"]),
            &json!(["i-below.json", "g-mid.json", "f-outer.json"]),
        ],
        "{printed}"
    );
    assert_eq!(lines[9]["lesser"], json!(9), "{printed}");
}

// A line names sixteen claims at most, and says where there are
// more, so a folder of claims all of one tree prints no more than
// it holds times that. Sixteen are all named, and of them no more
// is said (council 000087 F4, F8).
#[test]
fn a_tree_lesser_by_more_claims_than_a_line_names_says_there_are_more() {
    let (home, socket, claims) = home();
    let _asked = stand_in(&socket);
    let names: Vec<String> = (0..17).map(|n| format!("c{n:02}.json")).collect();
    let said = |count: usize| {
        for name in &names[..count] {
            claim(
                &claims,
                name,
                &json!({"path": "/trees/one", "sessions": ["0c5a"]}),
            );
        }
        let (ran, printed) = on_a_machine(home.path(), &words(&claims, &socket));
        let failed = String::from_utf8_lossy(&ran.stderr);
        assert!(ran.status.success(), "{failed}");
        let mut lines = lines(&printed);
        let counts = lines.pop().expect("the counts");
        assert_eq!(counts["lesser"], json!(count), "{printed}");
        lines
    };
    for line in said(16) {
        assert_eq!(line["from"], json!(names[..16]), "{line}");
        assert_eq!(line.get("more"), None, "all sixteen are named: {line}");
    }
    for line in said(17) {
        assert_eq!(
            (&line["from"], &line["more"]),
            (&json!(names[..16]), &json!(true)),
            "{line}"
        );
    }
}

// What the words say of them: each name quoted and escaped, so
// nothing a claim's file is named steers a terminal or reads as
// two claims, another claim's name on a line lesser by it, and
// that there are more where there are (council 000087 F2, F6, F7,
// F12, F13).
#[test]
fn the_words_name_the_claims_quoted_and_say_where_there_are_more() {
    let (home, socket, claims) = home();
    let _asked = stand_in(&socket);
    let one = |name: &str, path: &str, session: &str| {
        claim(&claims, name, &json!({"path": path, "sessions": [session]}));
    };
    one("a\u{1b}[2J, b.json", "/trees/few", "0c5a");
    one("c-within.json", "/trees/few/in", "0c54");
    for n in 0..17 {
        one(&format!("m{n:02}.json"), "/trees/many", "0c5a");
    }
    let text = |path: &Path| path.to_str().expect("a path of text").to_owned();
    let (ran, printed) = on_a_machine(home.path(), &[&text(&claims), "--socket", &text(&socket)]);
    let failed = String::from_utf8_lossy(&ran.stderr);
    assert!(ran.status.success(), "{failed}");
    let lines: Vec<&str> = printed.lines().collect();
    let few = "didn't watch that session (see \"a\\u{1b}[2J, b.json\"): no other";
    assert!(lines[0].contains(few), "its own, escaped: {printed}");
    assert!(
        lines[1].starts_with("/trees/few/in is neither kept nor free") && lines[1].contains(few),
        "its neighbour's: {printed}"
    );
    let many: Vec<String> = (0..16).map(|n| format!("\"m{n:02}.json\"")).collect();
    let many = format!("(see {} and more): no other", many.join(", "));
    for line in &lines[2..19] {
        assert!(line.contains(&many), "sixteen, and more: {printed}");
    }
}

// A grace is the caller's to say, in hours, a day unsaid and an
// hour at least: an end two days old may go by a grace an hour
// shorter and is kept by one an hour longer.
#[test]
fn an_end_younger_than_the_grace_asked_keeps_its_tree() {
    let (home, socket, claims) = home();
    let _asked = stand_in(&socket);
    claimed(&claims, "a-two-days", &["0c48"]);
    let said = |grace: &str| {
        let mut asked: Vec<&str> = words(&claims, &socket).to_vec();
        asked.extend(["--grace", grace]);
        let (ran, printed) = on_a_machine(home.path(), &asked);
        let first = lines(&printed).into_iter().next();
        (ran.status.success(), first.map(|line| line["why"].clone()))
    };
    assert_eq!(said("47"), (true, Some(json!("ended"))), "past its grace");
    assert_eq!(said("49"), (true, Some(json!("grace"))), "within it");
    assert_eq!(said("0"), (false, None), "no grace at all is refused");
}

// A tree is one thing however many claims name it: one a claim
// keeps is kept for every claim of it, with a slash after its path
// or none, and so is a tree it is within and one within it, a kept
// tree beside it whose name sorts between them aside. A tree kept
// only by another's claim keeps no third in its turn.
#[test]
fn a_tree_one_claim_keeps_is_kept_for_every_claim_of_it() {
    let (home, socket, claims) = home();
    let _asked = stand_in(&socket);
    let tree = |name: &str, path: &str, session: &str| {
        claim(
            &claims,
            &format!("{name}.json"),
            &json!({"path": path, "sessions": [session]}),
        );
    };
    tree("a-same", "/trees/x", "0c54");
    tree("b-same", "/trees/x/", "0c51");
    tree("c-around", "/trees/y", "0c54");
    tree("d-within", "/trees/y/inner/most", "0c52");
    tree("e-within", "/trees/z/inner", "0c54");
    tree("f-around", "/trees/z", "0c99");
    tree("g-both", "/trees/w", "0c54");
    tree("h-both", "/trees/w/", "0c64");
    tree("i-beside", "/trees/xy", "0c54");
    tree("j-sorts-between", "/trees/y-old", "0c51");
    tree("k-kept-by-inner", "/u/a", "0c54");
    tree("l-inner", "/u/a/b", "0c51");
    tree("m-beside-inner", "/u/a/c", "0c54");

    let (ran, printed) = on_a_machine(home.path(), &words(&claims, &socket));
    let failed = String::from_utf8_lossy(&ran.stderr);
    assert!(ran.status.success(), "{failed}");
    let lines = lines(&printed);
    let said: Vec<(&str, &str)> = (lines.iter())
        .take(13)
        .map(|line| {
            let word = |key: &str| line[key].as_str().expect("a word");
            (word("is"), word("why"))
        })
        .collect();
    assert_eq!(
        said,
        [
            ("kept", "shared"),
            ("kept", "runs"),
            ("kept", "shared"),
            ("kept", "parked"),
            ("kept", "shared"),
            ("kept", "unknown"),
            ("free", "ended"),
            ("free", "ended"),
            ("free", "ended"),
            ("kept", "runs"),
            ("kept", "shared"),
            ("kept", "runs"),
            ("free", "ended"),
        ],
        "{printed}"
    );
    assert_eq!(
        (&lines[13]["shared"], &lines[13]["free"]),
        (&json!(4), &json!(4)),
        "{printed}"
    );
}

// A claim that can't be read, that names no tree whole, no session
// or one that is no text, keeps its tree, and is counted; a pipe
// in a claim's place holds nothing up; what is no claim is passed
// over; and beside a claim that names no tree that reads, which
// may claim any, no tree is said free.
#[test]
fn a_claim_that_cant_be_read_or_names_no_session_keeps_its_tree() {
    let (home, socket, claims) = home();
    let asked = stand_in(&socket);
    claimed(&claims, "a-ended", &["0c54"]);
    claimed(&claims, "b-none", &[]);
    claim(
        &claims,
        "c-older.json",
        &json!({"path": "/trees/c-older", "owners": [{"pid": 2}]}),
    );
    std::fs::write(claims.join("d-torn.json"), "{\"path\": \"/trees/d").expect("a torn claim");
    claim(&claims, "e-no-tree.json", &json!({"sessions": ["0c61"]}));
    claim(
        &claims,
        "f-number.json",
        &json!({"path": "/trees/f-number", "sessions": ["0c62", 7]}),
    );
    std::fs::create_dir(claims.join("g-folder.json")).expect("a folder");
    std::fs::write(claims.join("h-being-written.json.tmp"), "{").expect("no claim");
    let made = Command::new("mkfifo")
        .arg(claims.join("i-pipe.json"))
        .status()
        .expect("mkfifo runs");
    assert!(made.success(), "a pipe is made");
    claim(
        &claims,
        "j-from-nowhere.json",
        &json!({"path": "trees/j", "sessions": ["0c63"]}),
    );
    claim(
        &claims,
        "k-by-way-of.json",
        &json!({"path": "/trees/k/../a-ended", "sessions": ["0c65"]}),
    );
    claim(
        &claims,
        "l-root.json",
        &json!({"path": "/", "sessions": ["0c54"]}),
    );

    let (ran, printed) = on_a_machine(home.path(), &words(&claims, &socket));
    let failed = String::from_utf8_lossy(&ran.stderr);
    assert!(ran.status.success(), "{failed}");
    let lines = lines(&printed);
    let said: Vec<(&Value, &str, &str)> = (lines.iter())
        .take(11)
        .map(|line| {
            let word = |key: &str| line[key].as_str().expect("a word");
            (&line["claim"], word("is"), word("why"))
        })
        .collect();
    assert_eq!(
        said,
        [
            (&json!("a-ended.json"), "kept", "shared"),
            (&json!("b-none.json"), "kept", "unnamed"),
            (&json!("c-older.json"), "kept", "unnamed"),
            (&json!("d-torn.json"), "kept", "unread"),
            (&json!("e-no-tree.json"), "kept", "unread"),
            (&json!("f-number.json"), "kept", "unread"),
            (&json!("g-folder.json"), "kept", "unread"),
            (&json!("i-pipe.json"), "kept", "unread"),
            (&json!("j-from-nowhere.json"), "kept", "unread"),
            (&json!("k-by-way-of.json"), "kept", "unread"),
            (&json!("l-root.json"), "kept", "unread"),
        ],
        "{printed}"
    );
    assert_eq!(
        (
            &lines[11]["claims"],
            &lines[11]["unnamed"],
            &lines[11]["unread"],
            &lines[11]["shared"],
            &lines[11]["free"]
        ),
        (&json!(11), &json!(2), &json!(8), &json!(1), &json!(0)),
        "{printed}"
    );
    assert_eq!(
        *asked.lock().expect("what was asked"),
        [json!({"Stands": ["0c54"]})],
        "only a session a claim that reads names is asked of"
    );
}

// A claim whose sessions can't be read still names its tree, and
// keeps it for every claim of that tree, of one within it and of
// one around it, though no node is asked of what it names; a claim
// named `.json` alone is a claim; and one torn before its tree may
// claim any tree, so none is said free beside it.
#[test]
fn a_claim_that_cant_be_read_keeps_what_another_claim_would_free() {
    let (home, socket, claims) = home();
    let asked = stand_in(&socket);
    let tree = |name: &str, path: &str, sessions: Value| {
        claim(&claims, name, &json!({"path": path, "sessions": sessions}));
    };
    tree("a-same.json", "/trees/x", json!(["0c54"]));
    tree("b-within.json", "/trees/x/inner", json!(["0c54"]));
    tree("c-around.json", "/trees", json!(["0c54"]));
    tree("d-other.json", "/other/y", json!(["0c54"]));
    tree("e-apart.json", "/apart/z", json!(["0c54"]));
    tree("f-number.json", "/trees/x", json!(["0c51", 7]));
    let said = || {
        let (ran, printed) = on_a_machine(home.path(), &words(&claims, &socket));
        let failed = String::from_utf8_lossy(&ran.stderr);
        assert!(ran.status.success(), "{failed}");
        let mut lines = lines(&printed);
        lines.pop().expect("the counts");
        let why = |line: &Value| line["why"].as_str().expect("why").to_owned();
        lines.iter().map(why).collect::<Vec<String>>()
    };

    assert_eq!(
        said(),
        ["shared", "shared", "shared", "ended", "ended", "unread"],
        "a claim unread for its sessions keeps the tree it names"
    );
    assert_eq!(
        *asked.lock().expect("what was asked"),
        [json!({"Stands": ["0c54"]})],
        "no session of a claim that can't be read is asked of"
    );

    tree(".json", "/other/y", json!(["0c51"]));
    assert_eq!(
        said(),
        [
            "runs", "shared", "shared", "shared", "shared", "ended", "unread"
        ],
        "a claim named `.json` alone is read"
    );

    std::fs::write(claims.join("z-torn.json"), "{\"pa").expect("a torn claim");
    assert_eq!(
        said(),
        [
            "runs", "shared", "shared", "shared", "shared", "shared", "unread", "unread"
        ],
        "a claim that names no tree that reads may claim any"
    );
}

// The node answers 256 ids an ask at most, and a worker socket
// only a connection's first ask, so more are asked in as many asks
// as that takes, each on a connection of its own and each id once,
// and what a later ask answers reaches its claims.
#[test]
fn more_sessions_than_one_ask_takes_are_asked_in_several() {
    let (home, socket, claims) = home();
    let asked = stand_in(&socket);
    for each in 0..300 {
        let kind = if each % 2 == 0 { "0f" } else { "0d" };
        claimed(
            &claims,
            &format!("t{each:03}"),
            &[&format!("{kind}{each:03}")],
        );
    }
    let (ran, printed) = on_a_machine(home.path(), &words(&claims, &socket));
    let failed = String::from_utf8_lossy(&ran.stderr);
    assert!(ran.status.success(), "{failed}");
    let asked = asked.lock().expect("what was asked");
    let counts: Vec<usize> = (asked.iter())
        .map(|ask| ask["Stands"].as_array().expect("ids").len())
        .collect();
    assert_eq!(counts, [256, 44], "256 at most an ask");
    assert_eq!(
        (&asked[0]["Stands"][255], &asked[1]["Stands"][0]),
        (&json!("0f210"), &json!("0f212")),
        "each id once, in order"
    );
    let lines = lines(&printed);
    assert_eq!(
        (
            &lines[300]["claims"],
            &lines[300]["unknown"],
            &lines[300]["free"]
        ),
        (&json!(300), &json!(150), &json!(150)),
        "{printed}"
    );
    for each in [0, 210, 212, 298] {
        assert_eq!(lines[each]["is"], json!("free"), "t{each:03}: {printed}");
    }
    assert_eq!(lines[299]["why"], json!("unknown"), "{printed}");
}

// A node that answers one ask and refuses a later one has said
// nothing of some sessions, so nothing is printed of any.
#[test]
fn a_node_that_refuses_a_later_ask_frees_nothing() {
    let (home, socket, claims) = home();
    let asked = stand_in(&socket);
    for each in 0..256 {
        claimed(&claims, &format!("t{each:03}"), &[&format!("0f{each:03}")]);
    }
    claimed(&claims, "u-refused", &["0zad"]);
    let (ran, printed) = on_a_machine(home.path(), &words(&claims, &socket));
    assert_eq!(asked.lock().expect("what was asked").len(), 2, "two asks");
    assert!(!ran.status.success(), "a later refusal fails");
    assert!(printed.is_empty(), "nothing is printed: {printed}");
}

// What it says in words: a line for each claim, then the counts.
#[test]
fn each_claim_is_said_in_a_line_and_the_counts_last() {
    let (home, socket, claims) = home();
    let _asked = stand_in(&socket);
    claimed(&claims, "a-ended", &["0c54"]);
    claimed(&claims, "b-carried", &["0c53"]);
    claimed(&claims, "c\u{1b}[2J", &["0c99"]);
    claimed(&claims, "d-own-alone", &["0c5a"]);
    let text = |path: &Path| path.to_str().expect("a path of text").to_owned();
    let (ran, printed) = on_a_machine(home.path(), &[&text(&claims), "--socket", &text(&socket)]);
    let failed = String::from_utf8_lossy(&ran.stderr);
    assert!(ran.status.success(), "{failed}");
    let lines: Vec<&str> = printed.lines().collect();
    assert_eq!(
        lines,
        [
            "/trees/a-ended may go: each session that claims it ended here for good more than \
             24 hours ago",
            "/trees/b-carried is kept: a session that claims it was carried to another machine, \
             whose node says how it stands",
            "/trees/c\\u{1b}[2J is kept: this node doesn't know that a session that claims it \
             ended",
            "/trees/d-own-alone is neither kept nor free: each session that claims it ended \
             here more than 24 hours ago, and one that claims it, a tree it is within or one \
             within it by fewer rules than are taken here, as an older node noted it or one \
             that didn't watch that session (see \"d-own-alone.json\"): no other machine's \
             record of that session is held here, and what removes the tree reads its \
             quest's handover first",
            "4 claims: 1 may go, 1 neither kept nor free, 2 kept (0 run, 0 parked, 1 carried, \
             1 unknown, 0 in grace, 0 unjudged, 0 by a seat's end, 0 by rules not taken, 0 \
             by another claim, 0 unnamed, 0 unread)",
        ],
        "what a claim names is escaped"
    );
}

// HBZALA's condition (323d7b21): the socket asked is named, always.
// Where a process is told a worker socket, any process of its
// account can say the same variable, and the place a realm's socket
// goes may be that account's own to write.
#[test]
fn it_asks_no_socket_it_isnt_named() {
    let (home, socket, claims) = home();
    let asked = stand_in(&socket);
    claimed(&claims, "a-ended", &["0c54"]);
    let folder = claims.to_str().expect("a path of text");

    let ran = room::roomed(home.path(), &socket, "work", &["claims", folder], "");
    assert!(!ran.status.success(), "it fails");
    assert!(ran.stdout.is_empty(), "nothing is printed");
    let failed = String::from_utf8_lossy(&ran.stderr);
    assert!(
        failed.contains("--socket"),
        "it says what to name: {failed}"
    );
    assert!(
        asked.lock().expect("what was asked").is_empty(),
        "the socket it was told is asked nothing"
    );

    let (ran, printed) = on_a_machine(home.path(), &[folder]);
    assert!(!ran.status.success(), "it fails on a machine too");
    assert!(printed.is_empty(), "{printed}");
    let failed = String::from_utf8_lossy(&ran.stderr);
    assert!(
        failed.contains("--socket"),
        "by what it is to name, not by finding no node where a realm's goes: {failed}"
    );
}

// What the node refuses, a node that isn't there and a folder that
// isn't fail and print nothing, so nothing reads as free to go.
#[test]
fn a_node_that_refuses_or_isnt_there_frees_nothing() {
    let (home, socket, claims) = home();
    let _asked = stand_in(&socket);
    claimed(&claims, "a-ended", &["0c54"]);
    claimed(&claims, "b-refused", &["0bad"]);
    let (ran, printed) = on_a_machine(home.path(), &words(&claims, &socket));
    assert!(!ran.status.success(), "a refusal fails");
    assert!(printed.is_empty(), "nothing is printed: {printed}");
    let failed = String::from_utf8_lossy(&ran.stderr);
    assert!(
        failed.contains("says nothing of how sessions stand"),
        "{failed}"
    );

    let nowhere = home.path().join("no.sock");
    let (ran, printed) = on_a_machine(home.path(), &words(&claims, &nowhere));
    assert!(!ran.status.success(), "no node fails");
    assert!(printed.is_empty(), "{printed}");

    let no_folder = home.path().join("none");
    let (ran, printed) = on_a_machine(home.path(), &words(&no_folder, &socket));
    assert!(!ran.status.success(), "no folder fails");
    assert!(printed.is_empty(), "{printed}");
}
