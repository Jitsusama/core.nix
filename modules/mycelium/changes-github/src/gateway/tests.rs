use serde_json::{Value, json};

use super::{Gateway, Pull, Read, Refused, call, said, sealed, status};

fn tern() -> Pull {
    Pull {
        owner: "jsama".to_owned(),
        name: "tern".to_owned(),
        number: 12,
    }
}

/// A tool's answer as the gateway sends one, GitHub's as its text.
fn answered(text: &str, failed: bool) -> String {
    let mut result = json!({"content": [{"type": "text", "text": text}]});
    if failed {
        result["isError"] = json!(true);
    }
    json!({"jsonrpc": "2.0", "id": 1, "result": result}).to_string()
}

#[test]
fn each_read_asks_one_of_three_tools_that_only_read_with_the_arguments_written_here() {
    let asked = |read| call(&tern(), &read);
    assert_eq!(
        asked(Read::Change),
        json!({"name": "github_pull_request_read", "arguments": {
            "owner": "jsama", "repo": "tern", "pullNumber": 12, "method": "get",
        }})
    );
    assert_eq!(
        asked(Read::Reviews(2)),
        json!({"name": "github_pull_request_read", "arguments": {
            "owner": "jsama", "repo": "tern", "pullNumber": 12,
            "method": "get_reviews", "page": 2, "perPage": 100,
        }})
    );
    assert_eq!(
        asked(Read::Checks(3)),
        json!({"name": "github_checks_read", "arguments": {
            "owner": "jsama", "repo": "tern", "pullNumber": 12, "page": 3, "perPage": 100,
        }})
    );
    assert_eq!(
        asked(Read::Threads(None)),
        json!({"name": "github_review_threads_read", "arguments": {
            "owner": "jsama", "repo": "tern", "pullNumber": 12, "method": "list", "perPage": 20,
        }})
    );
    assert_eq!(
        asked(Read::Threads(Some("mark".to_owned())))["arguments"]["after"],
        "mark"
    );
}

#[test]
fn what_a_unit_names_chooses_no_tool_and_adds_no_argument() {
    // A name written as a tool's argument would be, or as JSON, goes
    // as the one string it is.
    let pull = Pull {
        owner: "jsama\",\"method\":\"merge".to_owned(),
        name: "github_merge_pull_request".to_owned(),
        number: 12,
    };
    let tools = [
        "github_pull_request_read",
        "github_checks_read",
        "github_review_threads_read",
    ];
    let written = [
        "owner",
        "repo",
        "pullNumber",
        "method",
        "page",
        "perPage",
        "after",
    ];
    for read in [
        Read::Change,
        Read::Reviews(1),
        Read::Checks(1),
        Read::Threads(None),
        Read::Threads(Some("\",\"method\":\"merge".to_owned())),
    ] {
        let asked = call(&pull, &read);
        let tool = asked["name"].as_str().expect("a tool");
        assert!(tools.contains(&tool), "{tool} is none of the three reads");
        assert_eq!(asked["arguments"]["owner"], pull.owner);
        assert_eq!(asked["arguments"]["repo"], pull.name);
        assert_eq!(asked["arguments"]["pullNumber"], 12);
        let arguments = asked["arguments"].as_object().expect("arguments");
        for argument in arguments.keys() {
            assert!(
                written.contains(&argument.as_str()),
                "{argument} is an argument this program doesn't write"
            );
        }
        let method = &asked["arguments"]["method"];
        assert!(
            [
                json!("get"),
                json!("get_reviews"),
                json!("list"),
                Value::Null
            ]
            .contains(method),
            "{method} is no reading of a change"
        );
    }
}

#[test]
fn github_s_answer_is_the_text_of_the_gateway_s_sent_whole_or_as_events() {
    let whole = answered(r#"{"number": 12}"#, false);
    assert_eq!(said(&whole), Ok(json!({"number": 12})));
    let events = format!("event: message\ndata: {whole}\n\n");
    assert_eq!(said(&events), Ok(json!({"number": 12})));
    assert_eq!(said(&answered("[]", false)), Ok(json!([])));
}

#[test]
fn a_change_github_answers_404_of_is_gone_and_another_refusal_says_its_digits_alone() {
    let gone = r#"GitHub API error: GitHub API 404: {"message":"Not Found","status":"404"}"#;
    assert_eq!(said(&answered(gone, true)), Err(Refused::Gone));
    let forbidden =
        r#"GitHub API error: GitHub API 403: {"message":"Resource protected by SAML for ada"}"#;
    assert_eq!(
        said(&answered(forbidden, true)),
        Err(Refused::Unread("GitHub answered 403".to_owned())),
        "GitHub's own sentence is never said on"
    );
    assert_eq!(
        said(&answered("the tool lost its way to 404", true)),
        Err(Refused::Unread("the tool gateway's tool failed".to_owned()))
    );
}

#[test]
fn github_refusing_for_how_much_it_is_asked_stops_the_asking() {
    let resting = Err(Refused::Unasked(
        "GitHub is refusing for how much it is asked".to_owned(),
    ));
    for text in [
        r#"GitHub API error: GitHub API 429: {"message":"slow down"}"#,
        r#"GitHub API error: GitHub API 403: {"message":"API rate limit exceeded for ada"}"#,
        r#"GitHub API error: GitHub API 403: {"message":"a secondary Rate Limit"}"#,
    ] {
        assert_eq!(said(&answered(text, true)), resting, "{text}");
    }
}

#[test]
fn a_token_is_sent_only_by_https_or_to_this_machine() {
    for origin in [
        "https://gateway.example/mcp",
        "http://127.0.0.1:8080/mcp",
        "http://localhost/mcp",
        "http://[::1]:9",
        "http://127.0.0.1",
    ] {
        assert!(sealed(origin), "{origin} carries no token in the clear");
        assert!(Gateway::new(origin, "/nowhere").is_some(), "{origin}");
    }
    for origin in [
        "http://gateway.example/mcp",
        "http://127.0.0.1.example/mcp",
        "http://localhost.example",
        // This machine's name as the sign-in of an address elsewhere.
        "http://127.0.0.1:80@gateway.example/mcp",
        "http://localhost:@gateway.example",
        "http://[::1]@gateway.example/mcp",
        "http://127.0.0.1:",
        "gateway.example",
        "ftp://127.0.0.1",
        "",
    ] {
        assert!(!sealed(origin), "{origin} would carry a token in the clear");
        assert!(Gateway::new(origin, "/nowhere").is_none(), "{origin}");
    }
}

#[test]
fn only_three_digits_marked_as_github_s_status_are_read_as_one() {
    for (text, read) in [
        ("GitHub API 404: gone", Some(404)),
        ("GitHub API error: GitHub API 502", Some(502)),
        ("GitHub API 4040: no status", None),
        ("GitHub API 200: no failure", None),
        ("GitHub API é", None),
        ("404", None),
    ] {
        assert_eq!(status(text), read, "{text}");
    }
}

#[test]
fn an_answer_that_is_none_of_github_s_or_none_to_the_call_is_refused_in_our_words() {
    assert_eq!(
        said(&answered("a page of prose about ada's change", false)),
        Err(Refused::Unread(
            "the tool gateway's answer holds none of GitHub's".to_owned()
        ))
    );
    assert_eq!(
        said(&answered("12", false)),
        Err(Refused::Unread(
            "the tool gateway's answer holds none of GitHub's".to_owned()
        )),
        "a bare number is no answer of GitHub's"
    );
    // An error to one call is that call's alone, so the others are
    // still asked.
    let own = json!({"jsonrpc": "2.0", "id": 1, "error": {"code": -32000, "message": "ada"}});
    assert_eq!(
        said(&own.to_string()),
        Err(Refused::Unread(
            "the tool gateway answered an error of its own".to_owned()
        ))
    );
    for body in [
        "",
        "<html>sign in</html>",
        r#"{"jsonrpc": "2.0", "id": 7, "result": {}}"#,
    ] {
        assert_eq!(
            said(body),
            Err(Refused::Unread(
                "the tool gateway's answer is no answer to the call".to_owned()
            )),
            "{body}"
        );
    }
}
