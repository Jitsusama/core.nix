//! Readings through a tool gateway: what a reading asks of one and
//! says of its answers, over a stand-in that answers each read from
//! what a case tells it; what the gateway itself is sent, over a
//! stand-in listening on a port of its own; and the built command run
//! whole against that one, as sense-reader runs it on a machine that
//! reads an owner's changes this way.

use std::collections::BTreeMap;
use std::fs;
use std::io::{BufRead, BufReader, Read as _, Write};
use std::net::TcpListener;
use std::process::{Command, Stdio};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

use changes_github::asking::{LEAST, OUT_OF_TIME, TIME};
use changes_github::ending::ending;
use changes_github::gateway::reading::{AT_ONCE, NO_REPOSITORY, Time, read};
use changes_github::gateway::{Gateway, Pull, Read, Refused};
use changes_github::read::{Ended, Reading};
use sense_reader::line::Line;
use sense_reader::unit::Unit;
use serde_json::{Value, json};

const TERN: &str = "changes/github.com/jsama/tern";
const HEAD: &str = "9b98d2170bd1fcecad010cf1f98c00bfc5474fd6";

/// The change `number` of tern, open, as the gateway's read answers.
fn open(number: u64) -> Value {
    json!({
        "number": number, "state": "open", "merged": false, "draft": false,
        "head": {"sha": HEAD}, "updated_at": "2026-12-05T04:50:41Z",
        "mergeable": true, "comments": 1, "review_comments": 0,
        "requested_reviewers": [{"login": "ada"}], "requested_teams": [],
    })
}

/// The change `number` of tern, merged.
fn merged(number: u64) -> Value {
    let mut pull = open(number);
    pull["state"] = json!("closed");
    pull["merged"] = json!(true);
    pull
}

/// One passing check of the head, as the gateway's tool answers.
fn passing() -> Value {
    json!({
        "head_sha": HEAD, "check_runs_total": 1, "status_contexts_total": 0,
        "checks": [{
            "source": "check_run", "name": "build", "status": "completed",
            "conclusion": "success",
        }],
        "pagination": {"has_more": false, "complete": true},
    })
}

/// A page of review threads, `more` naming the mark of the next.
fn threads(all: u64, resolved: &[bool], more: Option<&str>) -> Value {
    let threads: Vec<Value> = resolved
        .iter()
        .map(|resolved| json!({"is_resolved": resolved}))
        .collect();
    json!({
        "api_total_count": all, "threads": threads,
        "page_info": {"has_next_page": more.is_some(), "next_after": more},
    })
}

/// What an untouched open change answers to `read`.
fn untouched(pull: &Pull, read: &Read) -> Value {
    match read {
        Read::Change => open(pull.number),
        Read::Reviews(_) => json!([]),
        Read::Checks => passing(),
        Read::Threads(_) => threads(0, &[], None),
    }
}

/// A reading of `wanted` over `answer`, with every read it asked, and
/// the time a reading has unless a case gives another.
fn read_of(
    wanted: &[&str],
    time: Time,
    answer: impl Fn(&Pull, &Read) -> Result<Value, Refused> + Sync,
) -> (Reading, Vec<(u64, Read)>) {
    let asked = Mutex::new(Vec::new());
    let ask = |pull: &Pull, read: &Read, _: Duration| {
        asked
            .lock()
            .expect("the asked")
            .push((pull.number, read.clone()));
        answer(pull, read)
    };
    let units = wanted
        .iter()
        .map(|said| Unit::parse(said).unwrap_or_else(|| panic!("{said} is a unit")))
        .collect();
    let reading = read(units, &ask, time);
    // Whatever a case is of, each line is one the reader takes.
    for line in &reading.lines {
        assert!(
            Line::parse(&line.to_string()).is_some(),
            "sense-reader would take nothing of {line}"
        );
    }
    (reading, asked.into_inner().expect("the asked"))
}

fn whole() -> Time {
    Time::new(TIME, LEAST)
}

fn refused(unit: &str, why: &str) -> Value {
    json!({"unit": unit, "refused": why})
}

#[test]
fn an_open_change_is_read_by_four_reads_and_says_what_each_holds() {
    let (reading, asked) = read_of(&[&format!("{TERN}/12")], whole(), |pull, read| {
        Ok(untouched(pull, read))
    });
    assert_eq!(
        asked,
        [
            (12, Read::Change),
            (12, Read::Reviews(1)),
            (12, Read::Checks),
            (12, Read::Threads(None)),
        ]
    );
    assert_eq!(
        reading.lines,
        [json!({
            "unit": format!("{TERN}/12"), "ends": false,
            "fields": {
                "state": "open", "draft": "no", "head": HEAD,
                "updated": "2026-12-05T04:50:41Z", "review": "asked", "conflicts": "no",
                "comments": 1, "threads": 0,
                "checks": "passing", "passing": 1, "failing": 0, "pending": 0,
            },
        })]
    );
    assert_eq!(reading.ended(0), Ended::Whole);
}

#[test]
fn a_change_that_has_ended_costs_its_one_read() {
    let (reading, asked) = read_of(&[&format!("{TERN}/12")], whole(), |pull, read| {
        assert_eq!(*read, Read::Change, "an ended change is read no further");
        Ok(merged(pull.number))
    });
    assert_eq!(asked, [(12, Read::Change)]);
    assert_eq!(reading.lines[0]["ends"], true);
    assert_eq!(reading.lines[0]["fields"]["state"], "merged");
}

#[test]
fn a_repository_s_unit_and_one_that_is_no_change_s_are_refused_unasked() {
    let wanted = [TERN, "changes/github.com/jsama", &format!("{TERN}/12")];
    let (reading, asked) = read_of(&wanted, whole(), |pull, read| Ok(untouched(pull, read)));
    assert_eq!(
        reading.lines[..2],
        [
            refused("changes/github.com/jsama", "too many beneath it"),
            refused(TERN, NO_REPOSITORY),
        ]
    );
    assert!(asked.iter().all(|(number, _)| *number == 12), "{asked:?}");
    assert_eq!((reading.answered, reading.refused), (1, 2));
    assert_eq!(reading.ended(0), Ended::Short);
}

#[test]
fn a_change_github_can_t_answer_is_refused_in_our_words_and_the_others_read() {
    let wanted = [
        format!("{TERN}/12"),
        format!("{TERN}/13"),
        format!("{TERN}/14"),
    ];
    let wanted: Vec<&str> = wanted.iter().map(String::as_str).collect();
    let (reading, _) = read_of(&wanted, whole(), |pull, read| match pull.number {
        13 => Err(Refused::Gone),
        14 => Err(Refused::Unread("GitHub answered 403".to_owned())),
        _ => Ok(untouched(pull, read)),
    });
    assert_eq!(reading.lines[0]["fields"]["state"], "open");
    assert_eq!(
        reading.lines[1..],
        [
            refused(&format!("{TERN}/13"), "not there, or not readable here"),
            refused(&format!("{TERN}/14"), "GitHub answered 403"),
        ]
    );
    assert_eq!(reading.unasked, None, "the gateway was asked throughout");
}

#[test]
fn a_read_beside_the_change_that_fails_leaves_unsaid_what_it_would_say() {
    let failing = Refused::Unread("GitHub answered 502".to_owned());
    for (failed, unsaid) in [
        (Read::Reviews(1), "review"),
        (Read::Checks, "checks"),
        (Read::Threads(None), "threads"),
    ] {
        let (reading, _) = read_of(&[&format!("{TERN}/12")], whole(), |pull, read| {
            if *read == failed {
                Err(failing.clone())
            } else {
                Ok(untouched(pull, read))
            }
        });
        let fields = &reading.lines[0]["fields"];
        assert_eq!(fields["state"], "open", "{failed:?}");
        for field in ["review", "checks", "threads"] {
            assert_eq!(
                fields.get(field).is_none(),
                field == unsaid,
                "{field} with {failed:?} failing"
            );
        }
        if unsaid == "checks" {
            for count in ["passing", "failing", "pending"] {
                assert_eq!(fields.get(count), None, "{count} with the checks unread");
            }
        }
        assert_eq!(reading.ended(0), Ended::Whole, "the change was read");
    }
}

#[test]
fn reviews_and_threads_are_read_page_after_page_and_left_unsaid_past_what_is_read() {
    let approved = json!({"user": {"id": 1}, "state": "APPROVED"});
    let comments: Vec<Value> = (0..100)
        .map(|_| json!({"user": {"id": 2}, "state": "COMMENTED"}))
        .collect();
    let (reading, asked) = read_of(&[&format!("{TERN}/12")], whole(), |pull, read| {
        Ok(match read {
            Read::Reviews(1) => json!(comments),
            Read::Reviews(_) => json!([approved]),
            Read::Threads(None) => threads(3, &[false, true], Some("then")),
            Read::Threads(Some(mark)) => {
                assert_eq!(mark, "then", "the next page is asked by the mark given");
                threads(3, &[false], None)
            }
            _ => untouched(pull, read),
        })
    });
    assert!(asked.contains(&(12, Read::Reviews(2))), "{asked:?}");
    assert!(!asked.contains(&(12, Read::Reviews(3))), "{asked:?}");
    let fields = &reading.lines[0]["fields"];
    assert_eq!(
        (&fields["review"], &fields["threads"]),
        (&json!("approved"), &json!(2))
    );

    // Reviews and threads that never end are left at a few pages each.
    let (reading, asked) = read_of(&[&format!("{TERN}/12")], whole(), |pull, read| {
        Ok(match read {
            Read::Reviews(_) => json!(comments),
            Read::Threads(_) => threads(1000, &[false; 20], Some("then")),
            _ => untouched(pull, read),
        })
    });
    let pages = |of: fn(&Read) -> bool| asked.iter().filter(|(_, read)| of(read)).count();
    assert_eq!(pages(|read| matches!(read, Read::Reviews(_))), 3);
    assert_eq!(pages(|read| matches!(read, Read::Threads(_))), 5);
    let fields = &reading.lines[0]["fields"];
    assert_eq!((fields.get("review"), fields.get("threads")), (None, None));
    assert_eq!(fields["checks"], "passing", "what was read whole is said");
}

#[test]
fn once_the_gateway_can_t_be_asked_nothing_more_is_and_each_change_is_refused() {
    let wanted: Vec<String> = (1..=40).map(|number| format!("{TERN}/{number}")).collect();
    let wanted: Vec<&str> = wanted.iter().map(String::as_str).collect();
    let down = "the tool gateway wasn't reached: a stand-in";
    let (reading, asked) = read_of(&wanted, whole(), |_, _| {
        Err(Refused::Unasked(down.to_owned()))
    });
    assert!(
        asked.len() <= AT_ONCE,
        "{} reads were asked of a gateway that is down",
        asked.len()
    );
    assert_eq!(reading.refused, 40);
    for line in &reading.lines {
        assert_eq!(line["refused"], "GitHub couldn't be asked");
    }
    assert_eq!(reading.unasked.as_deref(), Some(down));
    assert_eq!(reading.ended(0), Ended::Unasked);
    // It ends as a GitHub that couldn't be asked, and nobody is sent to
    // a broker that wasn't.
    let failure = ending(&reading, 0, true).expect_err("nothing was read");
    assert_eq!(failure.code(), terminal_kit::Exit::Unavailable.code());
}

#[test]
fn a_gateway_that_stops_answering_part_way_leaves_what_it_answered_said() {
    let down = "the tool gateway answered 503";
    let (reading, _) = read_of(&[&format!("{TERN}/12")], whole(), |pull, read| match read {
        Read::Threads(_) => Err(Refused::Unasked(down.to_owned())),
        _ => Ok(untouched(pull, read)),
    });
    assert_eq!(reading.answered, 1, "a change under way is still said");
    let fields = &reading.lines[0]["fields"];
    assert_eq!(fields["checks"], "passing");
    assert_eq!(fields.get("threads"), None);
    assert_eq!(reading.unasked.as_deref(), Some(down));
    assert_eq!(reading.ended(0), Ended::Short, "its lines are to be taken");
}

#[test]
fn no_change_is_begun_with_less_time_to_go_than_the_least() {
    let short = Time::new(Duration::from_secs(3), Duration::from_secs(5));
    let (reading, asked) = read_of(&[&format!("{TERN}/12")], short, |pull, read| {
        Ok(untouched(pull, read))
    });
    assert_eq!(asked, []);
    assert_eq!(
        reading.lines,
        [refused(&format!("{TERN}/12"), "GitHub couldn't be asked")]
    );
    assert_eq!(reading.unasked.as_deref(), Some(OUT_OF_TIME));
}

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

#[test]
fn the_gateway_is_asked_one_call_with_the_token_its_file_holds_at_each_ask() {
    let stand_in = StandIn::of_tern();
    let (_folder, token) = lent("first-lent\n");
    let gateway = Gateway::new(&stand_in.address, &token);
    let within = Duration::from_secs(20);

    let change = gateway.ask(&tern(12), &Read::Change, within);
    assert_eq!(change.map(|change| change["number"].clone()), Ok(json!(12)));
    // A token lent anew is taken at the next ask.
    fs::write(&token, "then-lent").expect("a token lent anew");
    assert_eq!(
        gateway.ask(&tern(13), &Read::Change, within),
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
fn no_token_lent_asks_the_gateway_nothing() {
    let stand_in = StandIn::of_tern();
    let folder = tempfile::tempdir().expect("a folder");
    for (name, held) in [("none", None), ("empty", Some("\n")), ("two", Some("a b"))] {
        let token = folder.path().join(name);
        if let Some(held) = held {
            fs::write(&token, held).expect("a file");
        }
        let gateway = Gateway::new(&stand_in.address, &token);
        let refused = gateway
            .ask(&tern(12), &Read::Change, Duration::from_secs(20))
            .expect_err("no token is lent");
        let Refused::Unasked(why) = refused else {
            panic!("{refused:?} would be read as GitHub's refusal");
        };
        assert!(
            why.starts_with("no token for the tool gateway is lent in "),
            "{why}"
        );
    }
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
        let (_folder, token) = lent("lent");
        let gateway = Gateway::new(&stand_in.address, &token);
        assert_eq!(
            gateway.ask(&tern(12), &Read::Change, Duration::from_secs(20)),
            Err(Refused::Unasked(why.to_owned())),
            "{status}"
        );
        assert_eq!(stand_in.sent().len(), 1, "{status} was asked once");
    }
}

/// How the command ended and what it said.
struct Ran {
    code: Option<i32>,
    lines: Vec<Value>,
    errors: String,
}

/// Runs the built command as the reader starts it on a machine with no
/// broker, told `told` beside its folders, with `wanted` on its input.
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
    let lines = String::from_utf8_lossy(&ran.stdout)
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
        errors: String::from_utf8_lossy(&ran.stderr).into_owned(),
    }
}

#[test]
fn the_command_reads_an_owner_s_changes_through_the_gateway_and_asks_no_broker() {
    let stand_in = StandIn::of_tern();
    let (_folder, token) = lent("lent");
    let told = [
        // Owners match whatever their case, as GitHub matches them.
        ("CHANGES_GITHUB_THROUGH_GATEWAY", "someone JSama"),
        ("CHANGES_GITHUB_GATEWAY", stand_in.address.as_str()),
        (
            "CHANGES_GITHUB_GATEWAY_TOKEN",
            token.to_str().expect("a path"),
        ),
    ];
    let ran = run(&told, &[&format!("{TERN}/12")]);
    assert_eq!(ran.code, Some(0), "{}", ran.errors);
    assert_eq!(ran.lines.len(), 1, "{:?}", ran.lines);
    assert_eq!(ran.lines[0]["unit"], format!("{TERN}/12"));
    assert_eq!(ran.lines[0]["fields"]["checks"], "passing");
    assert_eq!(stand_in.sent().len(), 4, "a change is four reads");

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
fn the_command_with_no_token_lent_ends_as_unavailable_and_blames_no_broker() {
    let stand_in = StandIn::of_tern();
    let folder = tempfile::tempdir().expect("a folder");
    let token = folder.path().join("token");
    let told = [
        ("CHANGES_GITHUB_THROUGH_GATEWAY", "jsama"),
        ("CHANGES_GITHUB_GATEWAY", stand_in.address.as_str()),
        (
            "CHANGES_GITHUB_GATEWAY_TOKEN",
            token.to_str().expect("a path"),
        ),
    ];
    let ran = run(&told, &[&format!("{TERN}/12")]);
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
    let (_folder, token) = lent("lent");
    let token = token.to_str().expect("a path");
    for told in [
        vec![("CHANGES_GITHUB_GATEWAY_TOKEN", token)],
        vec![("CHANGES_GITHUB_GATEWAY", "http://127.0.0.1:1/mcp")],
    ] {
        let mut told = told;
        told.push(("CHANGES_GITHUB_THROUGH_GATEWAY", "jsama"));
        let ran = run(&told, &[&format!("{TERN}/12")]);
        assert_eq!(ran.code, Some(78), "{}", ran.errors);
        assert_eq!(ran.lines, Vec::<Value>::new());
    }
    // With none of that owner's wanted, no gateway is needed.
    let ran = run(&[("CHANGES_GITHUB_THROUGH_GATEWAY", "jsama")], &[]);
    assert_eq!(ran.code, Some(0), "{}", ran.errors);
}

#[test]
fn an_owner_gh_s_list_names_too_is_read_through_gh_and_never_the_gateway() {
    let stand_in = StandIn::of_tern();
    let (folder, token) = lent("lent");
    // A gh with no sign-in.
    let gh = folder.path().join("gh");
    fs::write(&gh, "#!/bin/sh\nexit 1\n").expect("a gh");
    let mut runs = fs::metadata(&gh).expect("it is there").permissions();
    std::os::unix::fs::PermissionsExt::set_mode(&mut runs, 0o755);
    fs::set_permissions(&gh, runs).expect("it runs");
    let told = [
        ("CHANGES_GITHUB_THROUGH_GATEWAY", "jsama"),
        ("CHANGES_GITHUB_THROUGH_GH", "jsama"),
        ("CHANGES_GITHUB_GH", gh.to_str().expect("a path")),
        ("CHANGES_GITHUB_GATEWAY", stand_in.address.as_str()),
        (
            "CHANGES_GITHUB_GATEWAY_TOKEN",
            token.to_str().expect("a path"),
        ),
    ];
    let ran = run(&told, &[&format!("{TERN}/12")]);
    assert_eq!(ran.code, Some(69), "{}", ran.errors);
    assert!(
        ran.errors.contains("gh has no sign-in for github.com"),
        "{}",
        ran.errors
    );
    assert!(stand_in.sent().is_empty(), "the gateway was asked");
}
