use std::io::{BufRead, BufReader, Write};
use std::os::unix::net::UnixListener;
use std::path::PathBuf;

use serde_json::{Value, json};
use terminal_kit::Exit;

use super::{answered, asked, asked_of, reaches_at};

const ID: &str = "mac:02:00:00:00:00:0a";

/// A folder of its own for one case's sockets, empty.
fn sockets_for(case: &str) -> PathBuf {
    let folder = std::env::temp_dir().join(format!("net-through-{case}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&folder);
    std::fs::create_dir_all(&folder).expect("a case's folder is made");
    folder
}

#[test]
fn each_act_the_daemon_takes_is_asked_as_a_rows_act_is() {
    let cases: [(&[&str], Value); 8] = [
        (
            &["heat", "21.5"],
            json!({"do": "set", "control": "heat", "to": "21.5"}),
        ),
        (
            &["mode", "auto"],
            json!({"do": "set", "control": "mode", "to": "auto"}),
        ),
        (
            &["power", "standby"],
            json!({"do": "set", "control": "power", "to": "standby"}),
        ),
        (
            &["wake"],
            json!({"do": "set", "control": "power", "to": "on"}),
        ),
        (
            &["lock"],
            json!({"do": "set", "control": "bolt", "to": "locked"}),
        ),
        (
            &["unlock", "--yes"],
            json!({"do": "set", "control": "bolt", "to": "unlocked"}),
        ),
        (&["press", "ok"], json!({"do": "press", "key": "ok"})),
        (
            &["apps", "open", "Prime", "Video"],
            json!({"do": "open", "app": "Prime Video"}),
        ),
    ];
    for (act, wanted) in cases {
        let mut wanted = wanted;
        wanted["ask"] = json!("home");
        wanted["device"] = json!(ID);
        assert_eq!(
            asked(act, ID),
            Some(wanted),
            "{act:?} is asked as a row's act"
        );
    }
}

#[test]
fn what_the_daemon_takes_no_ask_for_is_left_to_the_command() {
    let left: [&[&str]; 9] = [
        &["read"],
        &["pair"],
        &["forget"],
        &["apps"],
        &["code"],
        &["heat"],
        &["heat", "21", "--yes"],
        &["press", "--yes"],
        &["unlock", "--now"],
    ];
    for act in left {
        assert_eq!(asked(act, ID), None, "{act:?} is the command's to answer");
    }
}

#[test]
fn devices_are_reached_here_only_where_both_sockets_answer() {
    let folder = sockets_for("reach");
    let (credentials, bus) = (folder.join("credentials"), folder.join("bus"));
    let _credentials = UnixListener::bind(&credentials).expect("a stand-in service listens");
    assert!(
        !reaches_at(&credentials, &bus),
        "a missing bus keeps the devices out of reach"
    );
    let _bus = UnixListener::bind(&bus).expect("a stand-in bus listens");
    assert!(
        reaches_at(&credentials, &bus),
        "both answering, the devices are reached here"
    );
    let _ = std::fs::remove_dir_all(folder);
}

#[test]
fn the_daemons_answer_is_read_past_lines_answering_other_asks() {
    let folder = sockets_for("ask");
    let socket = folder.join("net.sock");
    let listener = UnixListener::bind(&socket).expect("a stand-in daemon listens");
    let daemon = std::thread::spawn(move || {
        let (stream, _) = listener.accept().expect("the command connects");
        let mut line = String::new();
        BufReader::new(&stream)
            .read_line(&mut line)
            .expect("the ask is read");
        let asked: Value = serde_json::from_str(&line).expect("the ask is JSON");
        let mut writer = &stream;
        writeln!(writer, "{}", json!({"id": 7, "changed": {}})).expect("another answer goes");
        writeln!(writer, "{}", json!({"id": asked["id"], "done": true})).expect("its answer goes");
        asked
    });
    let ask = json!({"ask": "home", "do": "press", "device": ID, "key": "ok"});
    let answer = asked_of(&socket, &ask).unwrap_or_else(|failure| panic!("{}", failure.what));
    let heard = daemon.join().expect("the stand-in daemon ends");
    assert_eq!(heard["key"], "ok", "the ask reached the daemon whole");
    assert_eq!(answer["done"], true, "its own answer is the one read");
    let _ = std::fs::remove_dir_all(folder);
}

#[test]
fn a_daemon_not_listening_is_said_unavailable() {
    let folder = sockets_for("gone");
    let failure = asked_of(&folder.join("net.sock"), &json!({})).expect_err("nobody answers");
    assert_eq!(failure.exit, Exit::Unavailable, "no daemon is unavailable");
    let _ = std::fs::remove_dir_all(folder);
}

#[test]
fn each_answer_comes_to_done_or_its_refusal_with_the_exit_it_means() {
    assert!(answered(&json!({"done": true})).is_ok(), "done is done");
    let refusals = [
        ("not-the-persons", Exit::Refused),
        ("bad-ask", Exit::Usage),
        ("no-record", Exit::Failed),
    ];
    for (code, exit) in refusals {
        let answer = json!({"error": {"code": code, "message": "no", "said": "it said no"}});
        let failure = answered(&answer).expect_err("a refusal fails");
        assert_eq!(failure.exit, exit, "{code} ends as {exit:?}");
        assert_eq!(failure.what, "it said no", "{code} says the daemon's words");
    }
}
