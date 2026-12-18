//! calls-senses, the program the calls' reader runs: it asks
//! call-transcripts' daemon for the calls it holds and says each wanted
//! unit as times, a count, fixed words and stamps, with no word of a
//! call. A stand-in answers as the daemon on a socket made here.

use std::io::{ErrorKind, Read, Write};
use std::os::unix::net::UnixListener;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::mpsc::{self, Receiver};

use serde_json::{Value, json};

/// Noon on Wed 16 Dec 2026, in milliseconds.
const NOON: u64 = 1_797_422_400_000;

/// A folder of this test's own, gone once it's dropped.
struct Folder(PathBuf);

impl Folder {
    fn new() -> Self {
        static MADE: AtomicU32 = AtomicU32::new(0);
        let folder = std::env::temp_dir().join(format!(
            "calls-senses-{}-{}",
            std::process::id(),
            MADE.fetch_add(1, Ordering::Relaxed)
        ));
        let _ = std::fs::remove_dir_all(&folder);
        std::fs::create_dir_all(&folder).expect("a folder for the test");
        Self(folder)
    }

    fn socket(&self) -> PathBuf {
        self.0.join("calls.sock")
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// A stand-in for call-transcripts' daemon at `socket`, which answers
/// the one ask it is sent with `answer` under the ask's own id, and
/// hands on what it was asked. It hangs up only once the program has,
/// as the daemon does: one that hung up first could close on a
/// program still writing, which fails that program by chance.
fn daemon(socket: &Path, answer: Value) -> Receiver<Value> {
    let listener = UnixListener::bind(socket).expect("the calls' socket is made");
    let (heard, asked) = mpsc::channel();
    std::thread::spawn(move || {
        let Ok((mut stream, _)) = listener.accept() else {
            return;
        };
        let ask = serde_json::Deserializer::from_reader(&stream)
            .into_iter::<Value>()
            .next()
            .and_then(Result::ok)
            .unwrap_or(Value::Null);
        let mut answer = answer;
        answer["id"] = ask["id"].clone();
        // A line of its own first, as a daemon telling a watch would.
        let _ = writeln!(stream, "{}", json!({"id": "another", "records": []}));
        let _ = writeln!(stream, "{answer}");
        let _ = heard.send(ask);
        let _ = std::io::copy(&mut stream, &mut std::io::sink());
    });
    asked
}

/// A stand-in at `socket` that takes whatever the program's first
/// write brought, answers that there are no calls and hangs up at
/// once, handing on what that first write held.
fn hasty(socket: &Path) -> Receiver<String> {
    let listener = UnixListener::bind(socket).expect("the calls' socket is made");
    let (heard, first) = mpsc::channel();
    std::thread::spawn(move || {
        let Ok((mut stream, _)) = listener.accept() else {
            return;
        };
        let mut held = [0_u8; 4096];
        let read = stream.read(&mut held).unwrap_or(0);
        let _ = writeln!(stream, "{}", json!({"id": "senses", "records": []}));
        let _ = heard.send(String::from_utf8_lossy(&held[..read]).into_owned());
    });
    first
}

/// A call's record as the daemon serves one, started `started` and
/// ended `ended`, written down and summed up, planted with words no
/// reading may hold.
fn record(started: u64, ended: Option<u64>) -> Value {
    json!({
        "key": format!("call:at:{started}"), "kind": "call", "title": "planted title",
        "started": started, "ended": ended, "event": "plantedevent",
        "person": "someone@planted.example", "folder": "/calls/planted folder",
        "transcript": "/calls/planted folder/transcript.md",
        "opening": "planted opening", "summary": "planted summary",
        "transcribing": false, "recording": false,
    })
}

/// calls-senses run with `args`, `wanted` on its input and the runtime
/// folder `runtime`.
fn run(args: &[&str], wanted: &[&str], runtime: Option<&Path>) -> Output {
    started(args, wanted, runtime, &std::env::temp_dir())
}

/// The same, started in the folder `within`.
fn started(args: &[&str], wanted: &[&str], runtime: Option<&Path>, within: &Path) -> Output {
    let mut command = Command::new(env!("CARGO_BIN_EXE_calls-senses"));
    command
        .args(args)
        .current_dir(within)
        .env_remove("XDG_RUNTIME_DIR")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    if let Some(runtime) = runtime {
        command.env("XDG_RUNTIME_DIR", runtime);
    }
    let mut child = command.spawn().expect("calls-senses starts");
    let mut input = child.stdin.take().expect("its input");
    for unit in wanted {
        // calls-senses refuses a wrong word or socket before it reads, so
        // on a busy machine it may have ended by now. A closed pipe is no
        // fault of the rig: each case asserts how the run ended.
        match writeln!(input, "{}", json!({"unit": unit, "fields": {}})) {
            Err(error) if error.kind() == ErrorKind::BrokenPipe => break,
            wrote => wrote.expect("a unit is wanted"),
        }
    }
    drop(input);
    child.wait_with_output().expect("calls-senses ends")
}

/// calls-senses reading `wanted` of the calls `desk` from the daemon in
/// `folder`.
fn read(folder: &Folder, wanted: &[&str]) -> Output {
    let socket = folder.socket();
    run(
        &["read", "desk", socket.to_str().expect("a plain path")],
        wanted,
        None,
    )
}

/// Each line `output` said, as JSON.
fn lines(output: &Output) -> Vec<Value> {
    serde_json::Deserializer::from_slice(&output.stdout)
        .into_iter()
        .collect::<Result<_, _>>()
        .expect("every line it said is JSON")
}

/// What it wrote to its output.
fn wrote(output: &Output) -> String {
    String::from_utf8_lossy(&output.stdout).into_owned()
}

/// What it wrote to its error output.
fn erred(output: &Output) -> String {
    String::from_utf8_lossy(&output.stderr).into_owned()
}

#[test]
fn each_wanted_unit_is_said_from_the_daemons_calls_and_no_word_of_one() {
    let folder = Folder::new();
    let mut on = record(NOON + 3_600_000, None);
    on["transcript"] = Value::Null;
    on["summary"] = Value::Null;
    on["recording"] = json!(true);
    let records = [
        record(NOON, Some(NOON + 1_800_000)),
        on,
        json!({"key": "ring:1", "kind": "ring", "started": NOON}),
    ];
    let asked = daemon(&folder.socket(), json!({"records": records}));
    let wanted = [
        "calls/desk/calls",
        "calls/desk/calls/1797422400.000",
        "calls/desk/calls/1797426000.000",
        "calls/desk/calls/1.000",
        "calls/other/calls",
    ];

    let output = read(&folder, &wanted);

    assert!(output.status.success(), "{}", erred(&output));
    let ask = asked.recv().expect("the daemon was asked");
    assert_eq!(ask["ask"], "list");
    assert_eq!(ask["kind"], "call");
    assert_eq!(
        lines(&output),
        [
            json!({"unit": "calls/desk/calls", "fields": {
                "underway": 1, "latest": "1797422400.000", "sort": "meet",
                "ended": "2026-12-16T12:30:00Z", "summed": "1797422400.000",
            }}),
            json!({"unit": "calls/desk/calls/1797422400.000", "fields": {
                "state": "summed", "sort": "meet", "starts": "2026-12-16T12:00:00Z",
                "ends": "2026-12-16T12:30:00Z",
            }}),
            json!({"unit": "calls/desk/calls/1797426000.000", "fields": {
                "state": "on", "sort": "meet", "starts": "2026-12-16T13:00:00Z",
            }}),
            json!({"unit": "calls/desk/calls/1.000", "fields": {"state": "gone"}}),
        ]
    );
    let all = format!("{}{}", wrote(&output), erred(&output));
    assert!(!all.contains("planted"), "a call's word was said: {all}");
}

#[test]
fn a_socket_is_never_looked_for_in_the_folder_it_was_started_in() {
    let folder = Folder::new();
    let asked = daemon(&folder.socket(), json!({"records": []}));
    for runtime in [None, Some(Path::new("")), Some(Path::new("."))] {
        let output = started(
            &["read", "desk", "calls.sock"],
            &["calls/desk"],
            runtime,
            &folder.0,
        );
        assert_eq!(output.status.code(), Some(69), "{}", erred(&output));
        assert_eq!(wrote(&output), "");
    }
    assert!(asked.try_recv().is_err(), "the socket beside it was asked");
}

#[test]
fn a_daemon_that_doesnt_answer_is_unavailable() {
    let folder = Folder::new();
    let none = read(&folder, &["calls/desk/calls"]);
    assert_eq!(none.status.code(), Some(69), "{}", erred(&none));
    assert_eq!(wrote(&none), "");

    let _refuses = daemon(
        &folder.socket(),
        json!({"error": {"code": "unknown-kind", "message": "planted"}}),
    );
    let refused = read(&folder, &["calls/desk/calls"]);
    assert_eq!(refused.status.code(), Some(69), "{}", erred(&refused));
    assert_eq!(wrote(&refused), "");
    assert!(!erred(&refused).contains("planted"), "{}", erred(&refused));
}

#[test]
fn a_socket_named_from_the_runtime_folder_is_found_there() {
    let folder = Folder::new();
    let _asked = daemon(&folder.socket(), json!({"records": []}));

    let output = run(
        &["read", "desk", "calls.sock"],
        &["calls/desk"],
        Some(&folder.0),
    );

    assert!(output.status.success(), "{}", erred(&output));
    assert_eq!(
        lines(&output),
        [json!({"unit": "calls/desk/calls", "fields": {"underway": 0}})]
    );
}

// The daemon answers an ask the moment its line is whole. An ask sent
// a piece at a time could be answered and hung up on between two
// pieces, and the program would end as though no daemon were there:
// on a loaded machine one did, at the line's end.
#[test]
fn the_ask_is_sent_whole_so_a_daemon_that_answers_at_once_is_heard() {
    let folder = Folder::new();
    let first = hasty(&folder.socket());

    let output = read(&folder, &["calls/desk/calls"]);

    let sent = first.recv().expect("the stand-in was asked");
    assert!(
        sent.ends_with('\n'),
        "the first write stopped short of the line's end: {sent:?}"
    );
    let ask: Value = serde_json::from_str(&sent).expect("the ask is one line of JSON");
    assert_eq!(ask, json!({"id": "senses", "ask": "list", "kind": "call"}));
    assert!(output.status.success(), "{}", erred(&output));
    assert_eq!(
        lines(&output),
        [json!({"unit": "calls/desk/calls", "fields": {"underway": 0}})]
    );
}

#[test]
fn it_takes_read_a_word_and_a_socket_and_a_unit_a_line() {
    let folder = Folder::new();
    for args in [
        &["read", "desk"][..],
        &["write", "desk", "calls.sock"],
        &["read", "desk", "calls.sock", "more"],
    ] {
        let output = run(args, &[], None);
        assert_eq!(output.status.code(), Some(64), "{args:?}");
    }
    // Typed bare it reads nothing and says how it is run.
    let bare = run(&[], &[], None);
    assert_eq!(bare.status.code(), Some(0), "{}", erred(&bare));
    let help = String::from_utf8_lossy(&bare.stdout).into_owned();
    assert!(help.contains("calls-senses read"), "{help}");

    let _asked = daemon(&folder.socket(), json!({"records": []}));
    let socket = folder.socket();
    let mut command = Command::new(env!("CARGO_BIN_EXE_calls-senses"));
    command
        .args(["read", "desk", socket.to_str().expect("a plain path")])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    let mut child = command.spawn().expect("calls-senses starts");
    let mut input = child.stdin.take().expect("its input");
    writeln!(input, "calls/desk/calls").expect("a line that is no JSON");
    drop(input);
    let output = child.wait_with_output().expect("calls-senses ends");
    assert_eq!(output.status.code(), Some(65), "{}", erred(&output));
    assert_eq!(wrote(&output), "");
}
