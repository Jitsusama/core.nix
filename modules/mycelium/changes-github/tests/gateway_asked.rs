//! What a tool gateway itself is sent, over a stand-in listening on a
//! port of its own, and the built command run whole against that one,
//! as sense-reader runs it on a machine that reads an owner's changes
//! this way. What a reading asks and says is `gateway.rs`'s.

use std::collections::BTreeMap;
use std::fs;
use std::io::{BufRead, BufReader, Read as _, Write};
use std::net::TcpListener;
use std::process::{Command, Stdio};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

use changes_github::gateway::reading::{LEFT_OUT, NO_REPOSITORY, NO_SHAPE};
use changes_github::gateway::{Gateway, Pull, Read, Refused};
use sense_reader::line::Line;
use serde_json::{Value, json};

mod answers;

use answers::{TERN, open, passing, refused, threads};

/// The token a case lends: nothing the command says may hold it.
const TOKEN: &str = "lent-4f1c9e07-never-to-be-said";

/// How long a read is waited for where a case has the gateway answer.
const WITHIN: Duration = Duration::from_secs(20);

/// How long a gateway that never answers is waited for.
const UNANSWERED: Duration = Duration::from_millis(300);

/// How long a late gateway takes to answer: several times what the
/// read it answers is given, so an ask that kept to its time has
/// long left, and one that didn't is answered and seen to wait.
const LATE: Duration = Duration::from_secs(3);

/// What a stand-in gateway was sent in one request.
#[derive(Debug, Clone)]
struct Sent {
    authorization: String,
    accept: String,
    asked: Value,
}

/// A stand-in gateway listening on a port of its own, which answers
/// each request with the status and body `answer` gives its params.
struct StandIn {
    address: String,
    sent: Arc<Mutex<Vec<Sent>>>,
}

impl StandIn {
    fn answering(answer: impl Fn(&Value) -> (u16, String) + Send + 'static) -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").expect("the stand-in listens");
        let address = format!("http://{}/mcp", listener.local_addr().expect("its port"));
        let sent = Arc::new(Mutex::new(Vec::new()));
        let kept = Arc::clone(&sent);
        thread::spawn(move || {
            for caller in listener.incoming() {
                let mut caller = caller.expect("a caller");
                let mut reader = BufReader::new(caller.try_clone().expect("its other end"));
                let mut headers = BTreeMap::new();
                let mut line = String::new();
                while reader.read_line(&mut line).is_ok_and(|read| read > 2) {
                    if let Some((name, value)) = line.split_once(':') {
                        headers.insert(name.to_ascii_lowercase(), value.trim().to_owned());
                    }
                    line.clear();
                }
                let length = headers
                    .get("content-length")
                    .and_then(|length| length.parse().ok())
                    .unwrap_or(0);
                let mut body = vec![0; length];
                reader.read_exact(&mut body).expect("the request's body");
                let asked: Value = serde_json::from_slice(&body).unwrap_or_default();
                let (status, body) = answer(&asked["params"]);
                kept.lock().expect("the sent").push(Sent {
                    authorization: headers.remove("authorization").unwrap_or_default(),
                    accept: headers.remove("accept").unwrap_or_default(),
                    asked,
                });
                let _ = write!(
                    caller,
                    "HTTP/1.1 {status} Said\r\ncontent-type: application/json\r\n\
                     location: http://127.0.0.1:1/elsewhere\r\n\
                     content-length: {}\r\nconnection: close\r\n\r\n{body}",
                    body.len()
                );
            }
        });
        Self { address, sent }
    }

    /// A gateway whose tools answer what `github` gives the read a
    /// call's tool and method name, of the change it names.
    fn of(github: impl Fn(&str, Option<&str>, u64) -> Value + Send + 'static) -> Self {
        Self::answering(move |params| {
            let arguments = &params["arguments"];
            let number = arguments["pullNumber"].as_u64().unwrap_or_default();
            let tool = params["name"].as_str().unwrap_or_default();
            let said = github(tool, arguments["method"].as_str(), number);
            (200, tool_said(&said.to_string(), false))
        })
    }

    /// A gateway whose tools answer tern's changes as untouched and
    /// open, but for 13, which GitHub says isn't there.
    fn of_tern() -> Self {
        Self::answering(|params| {
            let arguments = &params["arguments"];
            let number = arguments["pullNumber"].as_u64().unwrap_or_default();
            let github = match (params["name"].as_str(), arguments["method"].as_str()) {
                (Some("github_pull_request_read"), Some("get")) if number == 13 => {
                    let gone = r#"GitHub API error: GitHub API 404: {"message":"Not Found"}"#;
                    return (200, tool_said(gone, true));
                }
                (Some("github_pull_request_read"), Some("get")) => open(number),
                (Some("github_pull_request_read"), Some("get_reviews")) => json!([]),
                (Some("github_checks_read"), None) => passing(),
                (Some("github_review_threads_read"), Some("list")) => threads(0, &[], None),
                other => panic!("{other:?} is no read of a change"),
            };
            (200, tool_said(&github.to_string(), false))
        })
    }

    fn sent(&self) -> Vec<Sent> {
        self.sent.lock().expect("the sent").clone()
    }
}

/// A tool's answer as a gateway sends one, as an event.
fn tool_said(text: &str, failed: bool) -> String {
    let mut result = json!({"content": [{"type": "text", "text": text}]});
    if failed {
        result["isError"] = json!(true);
    }
    let answer = json!({"jsonrpc": "2.0", "id": 1, "result": result});
    format!("event: message\ndata: {answer}\n\n")
}

fn tern(number: u64) -> Pull {
    Pull {
        owner: "jsama".to_owned(),
        name: "tern".to_owned(),
        number,
    }
}

/// A folder holding a token's file, lent `token`.
fn lent(token: &str) -> (tempfile::TempDir, std::path::PathBuf) {
    let folder = tempfile::tempdir().expect("a folder");
    let file = folder.path().join("token");
    fs::write(&file, token).expect("a token");
    (folder, file)
}

/// What a gateway answered one read it was recorded at
/// (answers/recorded.json).
fn recorded(read: &str) -> Value {
    let all: Value =
        serde_json::from_str(include_str!("answers/recorded.json")).expect("the record");
    all[read].clone()
}

/// The gateway at `address`, asked with the token `token` holds.
fn gateway(address: &str, token: &std::path::Path) -> Gateway {
    Gateway::new(address, token).expect("an address a token may be sent to")
}

#[test]
fn the_gateway_is_asked_one_call_with_the_token_its_file_holds_at_each_ask() {
    let stand_in = StandIn::of_tern();
    let (_folder, token) = lent("first-lent\n");
    let gateway = gateway(&stand_in.address, &token);

    let change = gateway.ask(&tern(12), &Read::Change, WITHIN);
    assert_eq!(change.map(|change| change["number"].clone()), Ok(json!(12)));
    // A token lent anew is taken at the next ask.
    fs::write(&token, "then-lent").expect("a token lent anew");
    assert_eq!(
        gateway.ask(&tern(13), &Read::Change, WITHIN),
        Err(Refused::Gone)
    );

    let sent = stand_in.sent();
    assert_eq!(
        sent.iter()
            .map(|sent| sent.authorization.as_str())
            .collect::<Vec<_>>(),
        ["Bearer first-lent", "Bearer then-lent"]
    );
    assert_eq!(sent[0].accept, "application/json, text/event-stream");
    assert_eq!(
        sent[0].asked,
        json!({
            "jsonrpc": "2.0", "id": 1, "method": "tools/call",
            "params": {"name": "github_pull_request_read", "arguments": {
                "owner": "jsama", "repo": "tern", "pullNumber": 12, "method": "get",
            }},
        })
    );
}

#[test]
fn no_token_lent_asks_the_gateway_nothing_and_one_unreadable_is_said_apart() {
    let stand_in = StandIn::of_tern();
    let folder = tempfile::tempdir().expect("a folder");
    let unasked = |token: &std::path::Path| {
        let refused = gateway(&stand_in.address, token)
            .ask(&tern(12), &Read::Change, WITHIN)
            .expect_err("no token is lent");
        let Refused::Unasked(why) = refused else {
            panic!("{refused:?} would be read as GitHub's refusal");
        };
        why
    };
    for (name, held) in [("none", None), ("empty", Some("\n")), ("two", Some("a b"))] {
        let token = folder.path().join(name);
        if let Some(held) = held {
            fs::write(&token, held).expect("a file");
        }
        let why = unasked(&token);
        assert!(
            why.starts_with("no token for the tool gateway is lent in "),
            "{name}: {why}"
        );
    }
    // A folder where the file should be: there, and not to be read.
    let why = unasked(folder.path());
    assert!(
        why.starts_with("the token for the tool gateway in ") && why.contains("couldn't be read"),
        "{why}"
    );
    assert!(stand_in.sent().is_empty(), "the gateway was asked");
}

#[test]
fn a_gateway_that_refuses_redirects_or_fails_is_said_in_our_words_and_never_followed() {
    for (status, why) in [
        (401, "the tool gateway refused the token"),
        (403, "the tool gateway refused the token"),
        (429, "the tool gateway asked to be left alone"),
        (302, "the tool gateway answered 302"),
        (503, "the tool gateway answered 503"),
    ] {
        let stand_in =
            StandIn::answering(move |_| (status, "ada's change is beyond you".to_owned()));
        let (_folder, token) = lent(TOKEN);
        let gateway = gateway(&stand_in.address, &token);
        assert_eq!(
            gateway.ask(&tern(12), &Read::Change, WITHIN),
            Err(Refused::Unasked(why.to_owned())),
            "{status}"
        );
        assert_eq!(stand_in.sent().len(), 1, "{status} was asked once");
    }
}

#[test]
fn a_gateway_that_never_answers_is_left_as_slow_once_the_read_s_time_is_up() {
    // It takes the caller and says nothing: a read that waited on it
    // past the time it was given would never end, and the case with it.
    let listener = TcpListener::bind("127.0.0.1:0").expect("the stand-in listens");
    let address = format!("http://{}/mcp", listener.local_addr().expect("its port"));
    let (_folder, token) = lent(TOKEN);
    let answer = gateway(&address, &token).ask(&tern(12), &Read::Change, UNANSWERED);
    assert_eq!(answer, Err(Refused::Slow));

    // One that answers late, with the change whole: an ask that
    // waited past the time it was given would be answered, not slow.
    let late = StandIn::answering(|_| {
        thread::sleep(LATE);
        (200, tool_said(&open(12).to_string(), false))
    });
    let answer = gateway(&late.address, &token).ask(&tern(12), &Read::Change, UNANSWERED);
    assert_eq!(answer, Err(Refused::Slow));
}

#[test]
fn a_gateway_that_isn_t_reached_is_said_so_and_stops_the_asking() {
    // A port nothing listens on: one a listener held and let go.
    let address = {
        let listener = TcpListener::bind("127.0.0.1:0").expect("a port");
        format!("http://{}/mcp", listener.local_addr().expect("its port"))
    };
    let (_folder, token) = lent(TOKEN);
    let failed = gateway(&address, &token)
        .ask(&tern(12), &Read::Change, WITHIN)
        .expect_err("nothing listens");
    let Refused::Unasked(why) = failed else {
        panic!("{failed:?} would be read as one change's failure");
    };
    assert!(
        why.starts_with("the tool gateway wasn't reached: "),
        "{why}"
    );
    assert!(!why.contains(TOKEN), "{why}");

    let ran = run(&told(&address, &token), &[&format!("{TERN}/12")]);
    assert_eq!(ran.code, Some(69), "{}", ran.errors);
    assert_eq!(
        ran.lines,
        [refused(&format!("{TERN}/12"), "GitHub couldn't be asked")]
    );
    assert!(
        ran.errors.contains("the tool gateway wasn't reached"),
        "{}",
        ran.errors
    );
}

/// How the command ended and what it said.
struct Ran {
    code: Option<i32>,
    lines: Vec<Value>,
    errors: String,
}

/// Runs the built command as the reader starts it on a machine with no
/// broker, told `told` beside its folders, with `wanted` on its input.
/// Whatever the case, it never says the token a case lends.
fn run(told: &[(&str, &str)], wanted: &[&str]) -> Ran {
    let folder = tempfile::tempdir().expect("a folder");
    let mut running = Command::new(env!("CARGO_BIN_EXE_changes-github"))
        .arg("read")
        .env_clear()
        .env("STATE_DIRECTORY", folder.path())
        .env("XDG_RUNTIME_DIR", folder.path())
        .envs(told.iter().copied())
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("the command runs");
    let input = wanted.iter().fold(String::new(), |all, unit| {
        all + &json!({"unit": unit, "fields": {}}).to_string() + "\n"
    });
    running
        .stdin
        .take()
        .expect("its input")
        .write_all(input.as_bytes())
        .expect("it is told what is wanted");
    let ran = running.wait_with_output().expect("it ends");
    let (said, errors) = (
        String::from_utf8_lossy(&ran.stdout).into_owned(),
        String::from_utf8_lossy(&ran.stderr).into_owned(),
    );
    assert!(
        !said.contains(TOKEN) && !errors.contains(TOKEN),
        "the command said the token it was lent: {said}{errors}"
    );
    let lines = said
        .lines()
        .map(|line| {
            assert!(
                Line::parse(line).is_some(),
                "the reader takes none of {line}"
            );
            serde_json::from_str(line).expect("a line of JSON")
        })
        .collect();
    Ran {
        code: ran.status.code(),
        lines,
        errors,
    }
}

/// What the command is told to read jsama's changes through the
/// gateway at `address` with the token in `token`.
fn told<'a>(address: &'a str, token: &'a std::path::Path) -> [(&'a str, &'a str); 3] {
    [
        ("CHANGES_GITHUB_THROUGH_GATEWAY", "jsama"),
        ("CHANGES_GITHUB_GATEWAY", address),
        (
            "CHANGES_GITHUB_GATEWAY_TOKEN",
            token.to_str().expect("a path"),
        ),
    ]
}

#[test]
fn the_command_reads_an_owner_s_changes_through_the_gateway_and_asks_no_broker() {
    let stand_in = StandIn::of_tern();
    let (_folder, token) = lent(TOKEN);
    let mut told = told(&stand_in.address, &token);
    // Owners match whatever their case, as GitHub matches them.
    told[0].1 = "someone JSama";
    let ran = run(&told, &[&format!("{TERN}/12")]);
    assert_eq!(ran.code, Some(0), "{}", ran.errors);
    assert_eq!(ran.lines.len(), 1, "{:?}", ran.lines);
    assert_eq!(ran.lines[0]["unit"], format!("{TERN}/12"));
    assert_eq!(ran.lines[0]["fields"]["checks"], "passing");
    let sent = stand_in.sent();
    assert_eq!(sent.len(), 4, "a change is four reads");
    for sent in sent {
        assert_eq!(sent.authorization, format!("Bearer {TOKEN}"));
    }

    // One GitHub says isn't there and a repository's unit are refused
    // on a line each, and the change read is still said.
    let ran = run(&told, &[&format!("{TERN}/12"), &format!("{TERN}/13"), TERN]);
    assert_eq!(ran.code, Some(1), "{}", ran.errors);
    assert_eq!(ran.lines.len(), 3, "{:?}", ran.lines);
    assert_eq!(ran.lines[0], refused(TERN, NO_REPOSITORY));
    assert_eq!(ran.lines[1]["fields"]["state"], "open");
    assert_eq!(
        ran.lines[2],
        refused(&format!("{TERN}/13"), "not there, or not readable here")
    );
    assert!(!ran.errors.contains("broker"), "{}", ran.errors);
}

#[test]
fn what_a_gateway_answered_of_a_change_is_said_as_it_stood() {
    // The four answers as a gateway sent them, each key and shape kept.
    let stand_in = StandIn::of(|tool, method, _| {
        recorded(match (tool, method) {
            ("github_pull_request_read", Some("get")) => "change",
            ("github_pull_request_read", Some("get_reviews")) => "reviews",
            ("github_checks_read", None) => "checks",
            ("github_review_threads_read", Some("list")) => "threads",
            other => panic!("{other:?} is no read of a change"),
        })
    });
    let (_folder, token) = lent(TOKEN);
    let ran = run(&told(&stand_in.address, &token), &[&format!("{TERN}/12")]);
    assert_eq!(ran.code, Some(0), "{}", ran.errors);
    assert_eq!(
        ran.lines,
        [json!({
            "unit": format!("{TERN}/12"), "ends": false,
            "fields": {
                "state": "open", "draft": "no",
                "head": "71437df22b4a37d4a63ec152d29f31b65a23056b",
                "updated": "2026-12-17T02:02:04Z", "review": "approved", "conflicts": "no",
                "comments": 1, "threads": 0,
                "checks": "failing", "passing": 21, "failing": 3, "pending": 0,
                "failed": ["check 4", "check 10", "check 11"],
            },
        })]
    );
    assert_eq!(stand_in.sent().len(), 4, "it held no second page of any");
}

#[test]
fn the_threads_a_gateway_answered_of_a_change_are_counted_as_they_stood() {
    // The review threads a gateway sent of another change, one of them
    // and unresolved, with a mark for a next page it says there isn't.
    let stand_in = StandIn::of(|tool, method, number| match (tool, method) {
        ("github_review_threads_read", Some("list")) => recorded("threads_of_another"),
        ("github_pull_request_read", Some("get")) => open(number),
        ("github_pull_request_read", Some("get_reviews")) => json!([]),
        _ => passing(),
    });
    let (_folder, token) = lent(TOKEN);
    let ran = run(&told(&stand_in.address, &token), &[&format!("{TERN}/13")]);
    assert_eq!(ran.code, Some(0), "{}", ran.errors);
    assert_eq!(ran.lines[0]["fields"]["threads"], 1);
    assert_eq!(ran.errors, "");
    assert_eq!(stand_in.sent().len(), 4, "no page follows a mark alone");
}

#[test]
fn a_gateway_on_this_machine_is_asked_through_no_proxy_the_environment_names() {
    let stand_in = StandIn::of_tern();
    // A proxy would be sent the ask whole, the token with it.
    let proxy = StandIn::answering(|_| (502, String::new()));
    let proxy_at = proxy.address.trim_end_matches("/mcp").to_owned();
    let (_folder, token) = lent(TOKEN);
    let mut told = told(&stand_in.address, &token).to_vec();
    for name in ["HTTP_PROXY", "http_proxy", "ALL_PROXY", "all_proxy"] {
        told.push((name, &proxy_at));
    }
    let ran = run(&told, &[&format!("{TERN}/12")]);
    assert_eq!(ran.code, Some(0), "{}", ran.errors);
    assert_eq!(stand_in.sent().len(), 4, "the gateway was asked itself");
    assert!(proxy.sent().is_empty(), "a proxy was sent the token");
}

#[test]
fn a_read_beside_the_change_that_fails_is_said_on_a_line_of_its_errors() {
    let stand_in = StandIn::answering(|params| {
        if params["name"] == "github_checks_read" {
            let failed = r#"GitHub API error: GitHub API 502: {"message":"ada's proxy"}"#;
            return (200, tool_said(failed, true));
        }
        let number = params["arguments"]["pullNumber"]
            .as_u64()
            .unwrap_or_default();
        let github = match params["arguments"]["method"].as_str() {
            Some("get") => open(number),
            Some("get_reviews") => json!([]),
            _ => threads(0, &[], None),
        };
        (200, tool_said(&github.to_string(), false))
    });
    let (_folder, token) = lent(TOKEN);
    let ran = run(&told(&stand_in.address, &token), &[&format!("{TERN}/12")]);
    assert_eq!(ran.code, Some(0), "{}", ran.errors);
    assert_eq!(ran.lines[0]["fields"]["threads"], 0);
    assert_eq!(ran.lines[0]["fields"].get("checks"), None);
    assert_eq!(
        ran.errors.trim(),
        "changes-github: jsama/tern#12: its checks went unread: GitHub answered 502"
    );

    // Reads answered, in no shape read: threads by another key, and
    // checks the tool sums in a word of no meaning here.
    let stand_in = StandIn::of(|tool, method, number| match (tool, method) {
        ("github_review_threads_read", _) => json!({
            "api_total_count": 1, "threads": [{"isResolved": false}],
            "page_info": {"has_next_page": false},
        }),
        ("github_checks_read", _) => {
            let mut checks = passing();
            checks["check_runs_total"] = json!(140);
            checks["overall_state"] = json!("unknown");
            checks
        }
        (_, Some("get")) => open(number),
        _ => json!([]),
    });
    let ran = run(&told(&stand_in.address, &token), &[&format!("{TERN}/12")]);
    assert_eq!(ran.code, Some(0), "{}", ran.errors);
    let fields = &ran.lines[0]["fields"];
    assert_eq!((fields.get("threads"), fields.get("checks")), (None, None));
    assert_eq!(fields["review"], "asked");
    let said: Vec<&str> = ran.errors.lines().collect();
    assert_eq!(
        said,
        [
            format!("changes-github: jsama/tern#12: its review threads went unread: {NO_SHAPE}"),
            format!("changes-github: jsama/tern#12: its checks went unread: {LEFT_OUT}"),
        ]
    );
}

#[test]
fn the_command_says_the_gateway_s_changes_beside_those_another_asking_left() {
    // Another owner's change is the broker's, and this machine has
    // none: it is left unread on its line, and the gateway's is said.
    let stand_in = StandIn::of_tern();
    let (_folder, token) = lent(TOKEN);
    let wren = "changes/github.com/ada/wren/3";
    let ran = run(
        &told(&stand_in.address, &token),
        &[wren, &format!("{TERN}/12")],
    );
    assert_eq!(ran.code, Some(1), "{}", ran.errors);
    assert_eq!(ran.lines.len(), 2, "{:?}", ran.lines);
    assert_eq!(ran.lines[0], refused(wren, "GitHub couldn't be asked"));
    assert_eq!(ran.lines[1]["unit"], format!("{TERN}/12"));
    assert_eq!(ran.lines[1]["fields"]["state"], "open");
}

#[test]
fn the_command_with_no_token_lent_ends_as_unavailable_and_blames_no_broker() {
    let stand_in = StandIn::of_tern();
    let folder = tempfile::tempdir().expect("a folder");
    let token = folder.path().join("token");
    let ran = run(&told(&stand_in.address, &token), &[&format!("{TERN}/12")]);
    assert_eq!(ran.code, Some(69), "{}", ran.errors);
    assert_eq!(
        ran.lines,
        [refused(&format!("{TERN}/12"), "GitHub couldn't be asked")]
    );
    assert!(
        ran.errors
            .contains("no token for the tool gateway is lent in"),
        "{}",
        ran.errors
    );
    assert!(!ran.errors.contains("broker"), "{}", ran.errors);
    assert!(stand_in.sent().is_empty(), "the gateway was asked");
}

#[test]
fn owners_read_through_a_gateway_the_machine_names_none_of_end_it_as_misconfigured() {
    let (_folder, token) = lent(TOKEN);
    let token = token.to_str().expect("a path");
    let here = "http://127.0.0.1:1/mcp";
    for (told, blamed) in [
        (
            vec![("CHANGES_GITHUB_GATEWAY_TOKEN", token)],
            "CHANGES_GITHUB_GATEWAY isn't set",
        ),
        (
            vec![("CHANGES_GITHUB_GATEWAY", here)],
            "CHANGES_GITHUB_GATEWAY_TOKEN isn't set",
        ),
        // One set to nothing, as a machine that names none writes it.
        (
            vec![
                ("CHANGES_GITHUB_GATEWAY", ""),
                ("CHANGES_GITHUB_GATEWAY_TOKEN", token),
            ],
            "CHANGES_GITHUB_GATEWAY isn't set",
        ),
        // An address the token would cross a network to in the clear.
        (
            vec![
                ("CHANGES_GITHUB_GATEWAY", "http://gateway.example/mcp"),
                ("CHANGES_GITHUB_GATEWAY_TOKEN", token),
            ],
            "names neither an https address nor this machine",
        ),
    ] {
        let mut told = told;
        told.push(("CHANGES_GITHUB_THROUGH_GATEWAY", "jsama"));
        let ran = run(&told, &[&format!("{TERN}/12")]);
        assert_eq!(ran.code, Some(78), "{blamed}: {}", ran.errors);
        assert_eq!(ran.lines, Vec::<Value>::new());
        assert!(ran.errors.contains(blamed), "{blamed}: {}", ran.errors);
    }
    // With none of that owner's wanted, no gateway is needed.
    let ran = run(&[("CHANGES_GITHUB_THROUGH_GATEWAY", "jsama")], &[]);
    assert_eq!(ran.code, Some(0), "{}", ran.errors);
}

#[test]
fn an_owner_gh_s_list_names_too_is_read_through_gh_and_never_the_gateway() {
    let stand_in = StandIn::of_tern();
    let (folder, token) = lent(TOKEN);
    // A gh with no sign-in.
    let gh = folder.path().join("gh");
    fs::write(&gh, "#!/bin/sh\nexit 1\n").expect("a gh");
    let mut runs = fs::metadata(&gh).expect("it is there").permissions();
    std::os::unix::fs::PermissionsExt::set_mode(&mut runs, 0o755);
    fs::set_permissions(&gh, runs).expect("it runs");
    let mut told = told(&stand_in.address, &token).to_vec();
    told.push(("CHANGES_GITHUB_THROUGH_GH", "jsama"));
    told.push(("CHANGES_GITHUB_GH", gh.to_str().expect("a path")));
    let ran = run(&told, &[&format!("{TERN}/12")]);
    assert_eq!(ran.code, Some(69), "{}", ran.errors);
    assert!(
        ran.errors.contains("gh has no sign-in for github.com"),
        "{}",
        ran.errors
    );
    assert!(stand_in.sent().is_empty(), "the gateway was asked");
}
