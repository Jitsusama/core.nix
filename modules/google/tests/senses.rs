//! google-senses, the program the calendar's reader runs: it asks
//! google's daemon for the meetings it holds, says each wanted unit as
//! times, counts and fixed words, and says nothing of an account the
//! machine didn't declare. A stand-in answers as the daemon on a socket
//! made here.

use std::io::{BufRead, BufReader, ErrorKind, Write};
use std::os::unix::net::UnixListener;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::mpsc::{self, Receiver};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use serde_json::{Value, json};

/// An hour, in milliseconds.
const HOUR: i64 = 3_600_000;

/// The account the machine declares.
const DECLARED: &str = "someone@work.example";

/// A folder of this test's own, gone once it's dropped.
struct Folder(PathBuf);

impl Folder {
    fn new() -> Self {
        static MADE: AtomicU32 = AtomicU32::new(0);
        let folder = std::env::temp_dir().join(format!(
            "google-senses-{}-{}",
            std::process::id(),
            MADE.fetch_add(1, Ordering::Relaxed)
        ));
        let _ = std::fs::remove_dir_all(&folder);
        std::fs::create_dir_all(folder.join("state")).expect("a folder for the test");
        Self(folder)
    }

    fn socket(&self) -> PathBuf {
        self.0.join("google.sock")
    }

    fn state(&self) -> PathBuf {
        self.0.join("state")
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn now() -> i64 {
    let since = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("a clock past 1970");
    i64::try_from(since.as_millis()).expect("a time that fits")
}

/// A stand-in for google's daemon at `socket`, which answers the one
/// ask it is sent with `answer` under the ask's own id, and hands on
/// what it was asked.
fn daemon(socket: &Path, answer: Value) -> Receiver<Value> {
    let listener = UnixListener::bind(socket).expect("google's socket is made");
    let (heard, asked) = mpsc::channel();
    std::thread::spawn(move || {
        let Ok((mut stream, _)) = listener.accept() else {
            return;
        };
        let mut line = String::new();
        let _ = BufReader::new(&stream).read_line(&mut line);
        let ask: Value = serde_json::from_str(&line).unwrap_or(Value::Null);
        let mut answer = answer;
        answer["id"] = ask["id"].clone();
        // A line of its own first, as a daemon telling a watch would.
        let _ = writeln!(stream, "{}", json!({"id": "another", "records": []}));
        let _ = writeln!(stream, "{answer}");
        let _ = heard.send(ask);
    });
    asked
}

/// A meeting's record of `kind`, as the daemon tells one, planted with
/// words no reading may hold.
fn record(kind: &str, id: &str, start: i64, end: i64) -> Value {
    json!({"key": format!("{kind}:{id}"), "kind": kind, kind: {
        "id": id, "title": "planted title", "start": start, "end": end, "allDay": false,
        "answer": "yes", "guestsCounted": 2, "place": "planted place",
        "about": "planted words", "link": "https://planted.example/call",
        "organizer": {"name": "planted holder", "email": "holder@planted.example"},
        "guests": [{"name": "planted guest", "email": "guest@planted.example"}],
    }})
}

/// The account's record, standing `standing` and signed in as `address`.
fn account(standing: &str, address: Option<&str>) -> Value {
    json!({"key": "account:google", "kind": "account",
           "account": {"standing": standing, "address": address, "unread": 3}})
}

/// What the daemon answers: `records`, read at `read`.
fn answer(records: &[Value], read: Option<i64>) -> Value {
    json!({"records": records, "read": read, "sources": {"google": "ready"}})
}

/// google-senses run with `args`, `wanted` on its input and what
/// `surroundings` sets.
fn run(args: &[&str], wanted: &[&str], surroundings: &[(&str, &Path)]) -> Output {
    started(args, wanted, surroundings, &std::env::temp_dir())
}

/// The same, started in the folder `within`.
fn started(
    args: &[&str],
    wanted: &[&str],
    surroundings: &[(&str, &Path)],
    within: &Path,
) -> Output {
    let mut command = Command::new(env!("CARGO_BIN_EXE_google-senses"));
    command
        .args(args)
        .current_dir(within)
        .env_remove("MYCELIUM_ACCOUNT")
        .env_remove("STATE_DIRECTORY")
        .env_remove("XDG_RUNTIME_DIR")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    for (name, value) in surroundings {
        command.env(name, value);
    }
    let mut child = command.spawn().expect("google-senses starts");
    let mut input = child.stdin.take().expect("its input");
    for unit in wanted {
        // A run google-senses refuses ends before its input is read, and
        // under load that end can come first. The pipe being closed then
        // is not the rig failing, since a case judges the run's end.
        match writeln!(input, "{}", json!({"unit": unit, "fields": {}})) {
            Err(error) if error.kind() == ErrorKind::BrokenPipe => break,
            wrote => wrote.expect("a unit is wanted"),
        }
    }
    drop(input);
    child.wait_with_output().expect("google-senses ends")
}

/// google-senses reading `wanted` of the calendar `work` from the
/// daemon in `folder`, as its unit runs it.
fn read(folder: &Folder, wanted: &[&str]) -> Output {
    let socket = folder.socket();
    run(
        &["read", "work", socket.to_str().expect("a plain path")],
        wanted,
        &[
            ("MYCELIUM_ACCOUNT", Path::new(DECLARED)),
            ("STATE_DIRECTORY", &folder.state()),
        ],
    )
}

/// A piece of mail's record of `kind`, as the daemon tells one, planted
/// with words no reading may hold.
fn letter(kind: &str, id: &str, thread: &str, at: i64, done: bool) -> Value {
    let mut told = json!({
        "id": id, "from": "planted sender", "address": "sender@planted.example",
        "to": "planted reader", "cc": "", "others": ["other@planted.example"],
        "subject": "planted subject", "at": at,
        "page": format!("https://mail.google.com/mail/u/0/#inbox/{thread}"),
        "body": "planted words", "attachments": [{"name": "planted.pdf"}],
    });
    if done {
        told["done"] = json!({"how": "read", "at": at});
    }
    if kind == "lately" {
        told["sent"] = json!(true);
        told["went"] = json!(["planted reader"]);
    }
    json!({"key": format!("{kind}:{id}"), "kind": kind, kind: told})
}

/// google-senses reading `wanted` of the mail `work` from the daemon in
/// `folder`, as its unit runs it: with the account and no folder.
fn read_mail(folder: &Folder, wanted: &[&str]) -> Output {
    let socket = folder.socket();
    run(
        &["read-mail", "work", socket.to_str().expect("a plain path")],
        wanted,
        &[("MYCELIUM_ACCOUNT", Path::new(DECLARED))],
    )
}

/// Each line `output` said, as JSON.
fn lines(output: &Output) -> Vec<Value> {
    wrote(output)
        .lines()
        .map(|line| serde_json::from_str(line).expect("a line of JSON"))
        .collect()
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
fn each_wanted_unit_is_said_from_the_daemons_meetings_and_no_word_of_one() {
    let folder = Folder::new();
    let at = now();
    let records = vec![
        record("meeting", "abc123", at + HOUR, at + 2 * HOUR),
        record(
            "held",
            "weekly_20261209T150000Z",
            at - 3 * HOUR,
            at - 2 * HOUR,
        ),
        account("ready", Some("Someone@Work.Example")),
    ];
    let asked = daemon(&folder.socket(), answer(&records, Some(at - 5000)));
    let wanted = [
        "calendar/work/events",
        "calendar/work/events/ABC123",
        "calendar/work/events/WEEKLY/20261209.150000",
        "calendar/work/events/NEVER",
        "calendar/home/events",
    ];
    let output = read(&folder, &wanted);
    assert!(
        output.status.success(),
        "it ended {:?}: {}",
        output.status,
        erred(&output)
    );
    let ask = asked
        .recv_timeout(Duration::from_secs(10))
        .expect("it asked");
    assert_eq!(ask["ask"], "list");
    assert_eq!(ask["kind"], json!(["meeting", "held", "account"]));

    let said = lines(&output);
    assert_eq!(said.len(), 3, "the three units held are said: {said:?}");
    assert_eq!(said[0]["unit"], wanted[0]);
    assert_eq!(said[0]["fields"]["events"], 1);
    assert_eq!(said[0]["fields"]["underway"], 0);
    assert_eq!(said[0]["fields"]["soon"], 0);
    let moved = said[0]["fields"]["moved"].as_str().expect("when it moved");
    assert!(
        moved.ends_with('Z') && moved.len() == 20,
        "a time to the second: {moved}"
    );
    assert_eq!(said[1]["unit"], wanted[1]);
    assert_eq!(said[1]["fields"]["state"], "coming");
    assert_eq!(said[1]["fields"]["guests"], 2);
    assert_eq!(said[1]["fields"]["answer"], "yes");
    assert_eq!(said[2]["unit"], wanted[2]);
    assert_eq!(said[2]["fields"]["state"], "over");

    let marks = std::fs::read_to_string(folder.state().join("calendar.json")).expect("its marks");
    for written in [wrote(&output), erred(&output), marks] {
        let lower = written.to_lowercase();
        assert!(
            !lower.contains("planted") && !lower.contains("someone@"),
            "a word of a meeting or the account was written: {written}"
        );
    }
    let kept: Vec<_> = std::fs::read_dir(folder.state())
        .expect("the state folder")
        .map(|entry| entry.expect("an entry").file_name())
        .collect();
    assert_eq!(kept, ["calendar.json"], "the marks alone are kept, whole");
}

#[test]
fn whether_a_meeting_is_near_is_said_alone_under_its_own_word() {
    let folder = Folder::new();
    let at = now();
    let records = vec![
        record("meeting", "abc123", at + 5 * 60_000, at + HOUR),
        record("held", "def456", at - 3 * HOUR, at - 2 * HOUR),
        account("ready", Some("someone@work.example")),
    ];
    let _asked = daemon(&folder.socket(), answer(&records, Some(at - 5000)));
    let output = read(&folder, &["calendar/work-near", "calendar/home-near"]);
    assert!(
        output.status.success(),
        "it ended {:?}: {}",
        output.status,
        erred(&output)
    );
    let said = lines(&output);
    assert_eq!(said.len(), 1, "the one unit of its word is said: {said:?}");
    assert_eq!(said[0]["unit"], "calendar/work-near");
    let fields = said[0]["fields"].as_object().expect("its fields");
    let named: Vec<&str> = fields.keys().map(String::as_str).collect();
    assert_eq!(
        named,
        ["near", "since"],
        "no count, id or other time is said"
    );
    assert_eq!(fields["near"], "yes");
    let written = wrote(&output);
    assert!(
        !written.contains("ABC123") && !written.contains("abc123"),
        "a meeting's id was written: {written}"
    );
}

// The cell told whether a meeting is near is on another machine, where
// it can't see that this reader has stopped: a round that can't read
// tells it so, where every other round says nothing and fails.
#[test]
fn a_round_that_cant_read_says_whether_one_is_near_is_unknown() {
    let unknown = [json!({"unit": "calendar/work-near", "fields": {"near": "unknown"}})];
    let near = &["calendar/work-near"][..];
    let at = now();

    let absent = Folder::new();
    let output = read(&absent, near);
    assert!(output.status.success(), "no daemon: {}", erred(&output));
    assert_eq!(lines(&output), unknown, "with no daemon to ask");

    let unheard = Folder::new();
    let records = [account("ready", Some("someone@work.example"))];
    let _asked = daemon(&unheard.socket(), answer(&records, None));
    let output = read(&unheard, near);
    assert!(output.status.success(), "unheard: {}", erred(&output));
    assert_eq!(lines(&output), unknown, "before Google is heard");

    let stale = Folder::new();
    let records = [
        record("meeting", "abc123", at - HOUR, at + HOUR),
        account("unreachable", Some("someone@work.example")),
    ];
    let _asked = daemon(&stale.socket(), answer(&records, Some(at - HOUR)));
    let output = read(&stale, near);
    assert!(output.status.success(), "stale: {}", erred(&output));
    assert_eq!(lines(&output), unknown, "with Google unheard for an hour");
    assert!(
        !stale.state().join("calendar.json").exists()
            || std::fs::read(stale.state().join("calendar.json"))
                .is_ok_and(|kept| !String::from_utf8_lossy(&kept).contains("abc123")),
        "a mark was kept of a meeting no round said"
    );

    let both = Folder::new();
    let output = read(&both, &["calendar/work-near", "calendar/work/events"]);
    assert_eq!(output.status.code(), Some(69), "{}", erred(&output));
    assert_eq!(
        wrote(&output),
        "",
        "asked the calendar too, nothing is said"
    );
}

// Google's daemon starts again at each update of the machine, and for
// some seconds can't be read. Said unknown then, every cell holding off
// for a meeting stands off and is woken twice inside two minutes.
#[test]
fn a_round_that_cant_read_says_nothing_while_the_last_word_still_tells() {
    let near = &["calendar/work-near"][..];
    let folder = Folder::new();
    let at = now();
    let records = [
        record("meeting", "abc123", at + 5 * 60_000, at + HOUR),
        account("ready", Some(DECLARED)),
    ];
    let _asked = daemon(&folder.socket(), answer(&records, Some(at - 5000)));
    let first = read(&folder, near);
    assert_eq!(lines(&first)[0]["fields"]["near"], "yes", "it is read");

    // The daemon gone, as one that is stopping to start again.
    std::fs::remove_file(folder.socket()).expect("the daemon's socket goes");
    let output = read(&folder, near);
    assert_eq!(output.status.code(), Some(69), "{}", erred(&output));
    assert_eq!(wrote(&output), "", "so the last word stands");

    // And back, with Google not heard yet.
    let starting = [account("ready", Some(DECLARED))];
    let _asked = daemon(&folder.socket(), answer(&starting, None));
    let output = read(&folder, near);
    assert_eq!(output.status.code(), Some(75), "{}", erred(&output));
    assert_eq!(wrote(&output), "", "nor is anything said as it starts");

    // What the round before read grown old, it is unknown as before.
    let marks = folder.state().join("calendar.json");
    let old = json!({"heard": at - 16 * 60_000});
    std::fs::write(&marks, old.to_string()).expect("older marks are planted");
    std::fs::remove_file(folder.socket()).expect("the daemon's socket goes");
    let output = read(&folder, near);
    assert!(output.status.success(), "old: {}", erred(&output));
    assert_eq!(
        lines(&output),
        [json!({"unit": "calendar/work-near", "fields": {"near": "unknown"}})],
        "sixteen minutes on, a cell is told the calendar can't be read"
    );
}

#[test]
fn each_wanted_unit_of_the_mail_is_said_and_no_word_of_a_piece() {
    let folder = Folder::new();
    // Noon on Wed 16 Dec 2026, in milliseconds.
    let noon = 1_797_422_400_000;
    let records = vec![
        letter("mail", "m1", "19b2c3d4e5f60718", noon, false),
        letter("mail", "m2", "29b2c3d4e5f60718", noon + 60_000, true),
        letter("lately", "m3", "19b2c3d4e5f60718", noon - 60_000, false),
        account("ready", Some("Someone@Work.Example")),
    ];
    let asked = daemon(&folder.socket(), answer(&records, Some(noon)));
    let wanted = [
        "mail/work",
        "mail/work/threads/19B2C3D4E5F60718",
        "mail/work/threads/29B2C3D4E5F60718",
        "mail/work/threads/NEVER",
        "mail/home/inbox",
        "calendar/work/events",
    ];
    let output = read_mail(&folder, &wanted);
    assert!(
        output.status.success(),
        "it ended {:?}: {}",
        output.status,
        erred(&output)
    );
    let ask = asked
        .recv_timeout(Duration::from_secs(10))
        .expect("it asked");
    assert_eq!(ask["ask"], "list");
    assert_eq!(ask["kind"], json!(["mail", "lately", "account"]));

    assert_eq!(
        lines(&output),
        [
            json!({"unit": "mail/work/inbox", "fields": {
                "waiting": 1, "latest": "2026-12-16T12:00:00Z", "thread": "19B2C3D4E5F60718",
            }}),
            json!({"unit": wanted[1], "fields": {
                "messages": 2, "latest": "2026-12-16T12:00:00Z", "from": "other",
                "state": "waiting",
            }}),
            json!({"unit": wanted[2], "fields": {
                "messages": 1, "latest": "2026-12-16T12:01:00Z", "from": "other",
                "state": "quiet",
            }}),
            json!({"unit": wanted[3], "fields": {"state": "none"}}),
        ]
    );
    for written in [wrote(&output), erred(&output)] {
        let lower = written.to_lowercase();
        assert!(
            !lower.contains("planted") && !lower.contains("someone@"),
            "a word of a piece or the account was written: {written}"
        );
    }
    assert!(
        !folder.state().join("calendar.json").exists(),
        "the mail kept marks"
    );
}

#[test]
fn nothing_is_said_of_the_mail_of_an_account_the_machine_didnt_declare() {
    let noon = 1_797_422_400_000;
    let piece = letter("mail", "m1", "19b2c3d4e5f60718", noon, false);
    let cases = [
        (account("ready", Some("someone@home.example")), Some(noon)),
        (account("ready", None), Some(noon)),
        (account("signedOut", Some(DECLARED)), Some(noon)),
        (account("none", None), Some(noon)),
        (account("ready", Some(DECLARED)), None),
    ];
    for (account, read) in cases {
        let folder = Folder::new();
        let records = vec![piece.clone(), account.clone()];
        let _asked = daemon(&folder.socket(), answer(&records, read));
        let output = read_mail(&folder, &["mail/work/inbox"]);
        assert_eq!(
            output.status.code(),
            Some(75),
            "{account}: {}",
            erred(&output)
        );
        assert_eq!(wrote(&output), "", "{account}");
        let told = erred(&output).to_lowercase();
        assert!(
            !told.contains("planted") && !told.contains("someone@"),
            "{told}"
        );
    }
    let folder = Folder::new();
    let socket = folder.socket();
    let undeclared = run(
        &["read-mail", "work", socket.to_str().expect("a plain path")],
        &[],
        &[],
    );
    assert_eq!(undeclared.status.code(), Some(78), "{}", erred(&undeclared));
}

#[test]
fn a_socket_is_never_looked_for_in_the_folder_it_was_started_in() {
    let folder = Folder::new();
    let records = vec![account("ready", Some(DECLARED))];
    let asked = daemon(&folder.socket(), answer(&records, Some(now())));
    let state = folder.state();
    let declared = ("MYCELIUM_ACCOUNT", Path::new(DECLARED));
    let kept = ("STATE_DIRECTORY", state.as_path());
    for verb in ["read", "read-mail"] {
        for runtime in [None, Some(""), Some(".")] {
            let mut surroundings = vec![declared, kept];
            surroundings.extend(runtime.map(|runtime| ("XDG_RUNTIME_DIR", Path::new(runtime))));
            let output = started(
                &[verb, "work", "google.sock"],
                &["calendar/work/events", "mail/work/inbox"],
                &surroundings,
                &folder.0,
            );
            assert_eq!(
                output.status.code(),
                Some(69),
                "{verb} {runtime:?}: {}",
                erred(&output)
            );
            assert_eq!(wrote(&output), "");
        }
    }
    assert!(asked.try_recv().is_err(), "the socket beside it was asked");
}

#[test]
fn a_second_round_reads_the_marks_the_first_kept() {
    let folder = Folder::new();
    let at = now();
    let held = |read| {
        let records = vec![
            record("meeting", "abc123", at + HOUR, at + 2 * HOUR),
            account("ready", Some(DECLARED)),
        ];
        answer(&records, Some(read))
    };
    let wanted = ["calendar/work/events", "calendar/work/events/ABC123"];
    let _first_asked = daemon(&folder.socket(), held(at - 120_000));
    let first = lines(&read(&folder, &wanted));
    std::fs::remove_file(folder.socket()).expect("the first daemon's socket goes");
    let _second_asked = daemon(&folder.socket(), held(at));
    let second = lines(&read(&folder, &wanted));
    assert_eq!(
        first[0]["fields"]["moved"], second[0]["fields"]["moved"],
        "nothing moved between the rounds, so when it last did holds"
    );

    // The meeting gone from what the daemon holds, a third says so.
    std::fs::remove_file(folder.socket()).expect("the second daemon's socket goes");
    let gone = answer(&[account("ready", Some(DECLARED))], Some(at));
    let _third_asked = daemon(&folder.socket(), gone);
    let third = lines(&read(&folder, &wanted));
    assert_eq!(third[1]["fields"], json!({"state": "gone"}));
    assert_ne!(first[0]["fields"]["moved"], third[0]["fields"]["moved"]);
}

#[test]
fn the_marks_are_never_written_through_a_link_left_in_their_folder() {
    let folder = Folder::new();
    let at = now();
    let records = vec![
        record("meeting", "abc123", at + HOUR, at + 2 * HOUR),
        account("ready", Some(DECLARED)),
    ];
    let _asked = daemon(&folder.socket(), answer(&records, Some(at)));
    let another = folder.0.join("another");
    std::fs::write(&another, "another's own").expect("a file of another's");
    let partial = folder.state().join("calendar.partial");
    std::os::unix::fs::symlink(&another, &partial).expect("a link is left");

    let output = read(&folder, &["calendar/work/events"]);

    assert!(output.status.success(), "{}", erred(&output));
    assert_eq!(
        std::fs::read_to_string(&another).expect("another's file"),
        "another's own",
        "the marks went through the link"
    );
    let marks = std::fs::symlink_metadata(folder.state().join("calendar.json"))
        .expect("the marks are kept");
    assert!(marks.file_type().is_file(), "the marks are a link");
    assert!(!partial.exists(), "the file written first is left behind");
}

#[test]
fn nothing_is_said_of_an_account_the_machine_didnt_declare_or_one_unheard() {
    let at = now();
    let meeting = || record("meeting", "abc123", at + HOUR, at + 2 * HOUR);
    for (records, read, why) in [
        (
            vec![meeting(), account("ready", Some("another@home.example"))],
            Some(at),
            "isn't the one declared",
        ),
        (
            vec![meeting(), account("ready", None)],
            Some(at),
            "isn't the one declared",
        ),
        (
            vec![meeting(), account("signedOut", Some(DECLARED))],
            Some(at),
            "no account is signed in",
        ),
        (
            vec![meeting(), account("none", Some(DECLARED))],
            Some(at),
            "no account is signed in",
        ),
        (vec![meeting()], Some(at), "says nothing of the account"),
        (
            vec![meeting(), account("ready", Some(DECLARED))],
            None,
            "hasn't heard Google",
        ),
    ] {
        let folder = Folder::new();
        let _asked = daemon(&folder.socket(), answer(&records, read));
        let output = read_units(&folder);
        assert_eq!(output.status.code(), Some(75), "{why}: {}", erred(&output));
        assert_eq!(wrote(&output), "", "{why}: something was said");
        assert!(erred(&output).contains(why), "{why}: {}", erred(&output));
        assert!(!erred(&output).contains('@'), "an address was written");
        assert!(
            !folder.state().join("calendar.json").exists(),
            "{why}: marks were kept of what wasn't read"
        );
    }
}

/// google-senses asked for the calendar and its one meeting.
fn read_units(folder: &Folder) -> Output {
    read(
        folder,
        &["calendar/work/events", "calendar/work/events/ABC123"],
    )
}

#[test]
fn an_account_google_cant_be_reached_for_is_said_as_last_heard() {
    let folder = Folder::new();
    let at = now();
    let records = vec![
        record("meeting", "abc123", at - HOUR, at + HOUR),
        account("unreachable", Some(DECLARED)),
    ];
    let _asked = daemon(&folder.socket(), answer(&records, Some(at - 600_000)));
    let said = lines(&read_units(&folder));
    assert_eq!(said.len(), 2);
    assert_eq!(said[0]["fields"]["underway"], 1);
    assert_eq!(said[1]["fields"]["state"], "on");
}

#[test]
fn a_daemon_that_doesnt_answer_is_unavailable() {
    let folder = Folder::new();
    let absent = read_units(&folder);
    assert_eq!(absent.status.code(), Some(69), "{}", erred(&absent));
    assert_eq!(wrote(&absent), "");

    let _asked = daemon(&folder.socket(), json!({"error": {"code": "unknown-kind"}}));
    let refused = read_units(&folder);
    assert_eq!(refused.status.code(), Some(69), "{}", erred(&refused));
    assert!(
        erred(&refused).contains("refused the ask"),
        "{}",
        erred(&refused)
    );

    // One that hangs up with no answer of the ask's own id.
    let hung = Folder::new();
    let listener = UnixListener::bind(hung.socket()).expect("a socket");
    std::thread::spawn(move || {
        if let Ok((mut stream, _)) = listener.accept() {
            let _ = BufReader::new(&stream).read_line(&mut String::new());
            let _ = writeln!(stream, "{}", json!({"id": "another", "records": []}));
        }
    });
    let output = read_units(&hung);
    assert_eq!(output.status.code(), Some(69), "{}", erred(&output));
    assert!(
        erred(&output).contains("hung up before it answered"),
        "{}",
        erred(&output)
    );
}

#[test]
fn it_reads_only_as_its_unit_runs_it() {
    let folder = Folder::new();
    let socket = folder.socket();
    let socket = socket.to_str().expect("a plain path");
    let state = folder.state();
    let declared = ("MYCELIUM_ACCOUNT", Path::new(DECLARED));
    let kept = ("STATE_DIRECTORY", state.as_path());
    for args in [
        &["read", "work"][..],
        &["read", "work", socket, "more"],
        &["write", "work", socket],
        &["read-mail", "work"],
        &["read-mail", "work", socket, "more"],
    ] {
        let output = run(args, &[], &[declared, kept]);
        assert_eq!(
            output.status.code(),
            Some(64),
            "{args:?}: {}",
            erred(&output)
        );
    }
    // Typed bare it reads nothing and says how it is run.
    let bare = run(&[], &[], &[declared, kept]);
    assert_eq!(bare.status.code(), Some(0), "{}", erred(&bare));
    assert!(
        wrote(&bare).contains("google-senses read"),
        "{}",
        wrote(&bare)
    );
    let undeclared = run(&["read", "work", socket], &[], &[kept]);
    assert_eq!(undeclared.status.code(), Some(78), "{}", erred(&undeclared));
    assert!(
        erred(&undeclared).contains("MYCELIUM_ACCOUNT"),
        "{}",
        erred(&undeclared)
    );
    let empty = run(
        &["read", "work", socket],
        &[],
        &[("MYCELIUM_ACCOUNT", Path::new("")), kept],
    );
    assert_eq!(empty.status.code(), Some(78), "{}", erred(&empty));
    let unkept = run(&["read", "work", socket], &[], &[declared]);
    assert_eq!(unkept.status.code(), Some(78), "{}", erred(&unkept));
    assert!(
        erred(&unkept).contains("STATE_DIRECTORY"),
        "{}",
        erred(&unkept)
    );
}

#[test]
fn a_socket_named_from_the_runtime_folder_is_found_there() {
    let folder = Folder::new();
    let at = now();
    let records = vec![account("ready", Some(DECLARED))];
    let _asked = daemon(&folder.socket(), answer(&records, Some(at)));
    let output = run(
        &["read", "work", "google.sock"],
        &["calendar/work/events"],
        &[
            ("MYCELIUM_ACCOUNT", Path::new(DECLARED)),
            ("STATE_DIRECTORY", &folder.state()),
            ("XDG_RUNTIME_DIR", &folder.0),
        ],
    );
    assert!(output.status.success(), "{}", erred(&output));
    assert_eq!(lines(&output)[0]["fields"]["events"], 0);
}

#[test]
fn what_is_wanted_must_be_a_unit_a_line() {
    let folder = Folder::new();
    let _asked = daemon(&folder.socket(), answer(&[], Some(now())));
    let socket = folder.socket();
    let mut child = Command::new(env!("CARGO_BIN_EXE_google-senses"))
        .args(["read", "work", socket.to_str().expect("a plain path")])
        .env("MYCELIUM_ACCOUNT", DECLARED)
        .env("STATE_DIRECTORY", folder.state())
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("google-senses starts");
    let mut input = child.stdin.take().expect("its input");
    writeln!(input, "\n{}", json!({"fields": {}})).expect("a line is written");
    drop(input);
    let output = child.wait_with_output().expect("google-senses ends");
    assert_eq!(output.status.code(), Some(65), "{}", erred(&output));
    assert!(
        erred(&output).contains("names no unit"),
        "{}",
        erred(&output)
    );
}
