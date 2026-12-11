//! `mycelium attach --on MACHINE`, as a window on a session elsewhere runs
//! it: joined again each time SSH drops, ending as the join there ends or
//! once the node says the session has, and staying, where somebody is at
//! its terminal, on a session still running whose join ended otherwise.
//!
//! Long because each case runs the command whole, on a terminal of its
//! own with stand-ins for SSH and for the node, and what one window does
//! at each key and each kind of terminal reads best in one place.

use std::fs;
use std::io::{BufRead, BufReader, Read, Write};
use std::os::unix::net::UnixListener;
use std::path::Path;
use std::process::{Child, Command, Output, Stdio};
use std::sync::{Arc, Mutex, mpsc};
use std::time::{Duration, Instant};

/// Puts `body` in place as the program `name` in `dir`, by a child
/// process, since another test's fork holding the file open for writing
/// would keep it from running.
fn program(dir: &Path, name: &str, body: &str) {
    let text = dir.join(format!("{name}.sh"));
    fs::write(&text, format!("#!/bin/sh\n{body}")).expect("the program is written");
    let put = Command::new("install")
        .args(["-m", "755"])
        .arg(&text)
        .arg(dir.join(name))
        .status()
        .expect("install runs");
    assert!(put.success(), "{name} is put in place");
}

/// An `ssh` in `dir` that keeps the words it was given and drops the
/// first `drops` times it runs, as SSH ends when its link does, then runs
/// its words past `-t -- MACHINE` as that machine would; and a `mycelium`
/// there that joins by saying so and ending 3.
fn stand_ins(dir: &Path, drops: u32) {
    stand_ins_ending(
        dir,
        drops,
        "echo 'Connection to skiff closed.' >&2\nexit 255",
    );
}

/// The stand-ins of [`stand_ins_ending`], whose `mycelium` joins by
/// saying so and ending 9: a join that failed, where 3 says its pi
/// host let the conversation go.
fn stand_ins_failing(dir: &Path, times: u32, ends: &str) {
    stand_ins_ending(dir, times, ends);
    program(dir, "mycelium", "echo \"joined by $*\"\nexit 9\n");
}

/// The stand-ins of [`stand_ins`], whose `ssh` ends as the shell's
/// words `ends` say the first `times` times it runs.
fn stand_ins_ending(dir: &Path, times: u32, ends: &str) {
    program(
        dir,
        "ssh",
        &format!(
            "printf '%s\\n' \"$*\" >> '{asked}'\n\
             tries=$(($(wc -l < '{asked}')))\n\
             if [ \"$tries\" -le {times} ]; then\n\
             {ends}\n\
             fi\n\
             while [ \"$1\" != -- ]; do shift; done\n\
             shift 2\n\
             exec \"$@\"\n",
            asked = dir.join("asked").display()
        ),
    );
    program(dir, "mycelium", "echo \"joined by $*\"\nexit 3\n");
}

/// What `mycelium --realm work attach ...` asked as `words`, with the
/// stand-ins in `dir` first on its `PATH` and its node at `node`.
fn attaching(dir: &Path, node: &Path, words: &[&str]) -> Command {
    let path = format!(
        "{}:{}",
        dir.display(),
        std::env::var("PATH").unwrap_or_default()
    );
    let mut command = Command::new(env!("CARGO_BIN_EXE_mycelium"));
    command
        .args(["--realm", "work", "--socket"])
        .arg(node)
        .arg("attach")
        .args(words)
        .env("PATH", path)
        .stdin(Stdio::null());
    command
}

/// The words SSH was given, a line each try.
fn asked(dir: &Path) -> String {
    fs::read_to_string(dir.join("asked")).expect("ssh was run")
}

/// What opens the one line a join keeps of a link to skiff it lost.
const LOST: &str = "Lost the link to skiff at ";

/// The line a join keeps of a link to skiff it lost, at the try
/// numbered `tries` since, the time of day it says blanked and its
/// two rows a new line apart.
fn lost(tries: u32) -> String {
    format!("{LOST}HH:MM:SS.\nTrying again (try {tries}). Ctrl+C closes this window.")
}

/// `said` with the time of day blanked in each line a join keeps of a
/// link to skiff it lost, as [`lost`] says it: a time is two digits
/// three times over with a colon between, and anything else is left
/// as it was said.
fn clockless(said: &str) -> String {
    let mut parts = said.split(LOST);
    let mut blanked = parts.next().unwrap_or_default().to_owned();
    for part in parts {
        let (clock, after) = part.split_at_checked(8).unwrap_or((part, ""));
        let a_time = clock.len() == 8
            && (clock.bytes().enumerate()).all(|(at, byte)| match at % 3 {
                2 => byte == b':',
                _ => byte.is_ascii_digit(),
            });
        blanked.push_str(LOST);
        blanked.push_str(if a_time { "HH:MM:SS" } else { clock });
        blanked.push_str(after);
    }
    blanked
}

#[test]
fn a_join_whose_link_drops_joins_again_and_ends_as_the_join_there_does() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    stand_ins(dir.path(), 2);
    let began = Instant::now();

    let joined: Output = attaching(
        dir.path(),
        &dir.path().join("no-node.sock"),
        &[
            "--on",
            "skiff",
            "--first-wait",
            "2000",
            "5e55",
            "--",
            "ssh",
            "-t",
            "--",
            "skiff",
            "mycelium",
            "--realm",
            "work",
            "attach",
            "5e55",
        ],
    )
    .output()
    .expect("mycelium runs");

    assert_eq!(
        clockless(&String::from_utf8_lossy(&joined.stderr)),
        format!(
            "Connection to skiff closed.\n{}\nConnection to skiff closed.\n{}\n",
            lost(1),
            lost(2)
        ),
        "each drop is said once, with when the link was lost and the tries since"
    );
    assert_eq!(
        String::from_utf8_lossy(&joined.stdout),
        "joined by --realm work attach 5e55\n",
        "it joined on the third try"
    );
    assert_eq!(
        joined.status.code(),
        Some(3),
        "passing on how the join there ended"
    );
    let words = "-o ServerAliveInterval=5 -o ServerAliveCountMax=3 -o ConnectTimeout=15 -t -- \
                 skiff mycelium --realm work attach 5e55\n";
    assert_eq!(
        asked(dir.path()),
        words.repeat(3),
        "each try runs the words it was given, kept alive so a way that dies unsaid drops, \
         and bound in connecting so a try into a way that is down ends"
    );
    // Told to wait two seconds, then four, it can't end before six
    // however loaded the machine; a window's own second and two would
    // end in three, so a lower bound tells them apart where an upper one
    // loses to load.
    assert!(
        began.elapsed() >= Duration::from_secs(6),
        "waiting as it was told to, not the second and two of a window's"
    );
}

/// Answers each ask at `socket` as a node listing `sessions` does.
fn node_listing(socket: &Path, sessions: &serde_json::Value) {
    drop(node_relisting(socket, sessions));
}

/// What a node listing `sessions` answers.
fn listing(sessions: &serde_json::Value) -> String {
    serde_json::json!({"Ok": {"Sessions": sessions}}).to_string()
}

/// Answers each ask at `socket` as a node listing `sessions` does,
/// until the answer this hands back is put another, as [`listing`]
/// says one.
fn node_relisting(socket: &Path, sessions: &serde_json::Value) -> Arc<Mutex<String>> {
    let listener = UnixListener::bind(socket).expect("the node's socket");
    let reply = Arc::new(Mutex::new(listing(sessions)));
    let says = Arc::clone(&reply);
    std::thread::spawn(move || {
        for client in listener.incoming() {
            let Ok(client) = client else { return };
            let mut asked = String::new();
            let _ = BufReader::new(&client).read_line(&mut asked);
            let reply = says.lock().expect("what it answers").clone();
            let _ = writeln!(&client, "{reply}");
        }
    });
    reply
}

#[test]
fn a_join_ends_well_once_the_node_says_the_session_has_ended() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    stand_ins(dir.path(), 1000);
    let node = dir.path().join("work.sock");
    node_listing(
        &node,
        &serde_json::json!([{
            "id": "0e50",
            "address": "HARBOR",
            "machine": "skiff",
            "title": "Harbour work",
            "groups": [],
            "state": "ended",
            "held": "5e55",
            "at": "2026-11-16T10:00:00Z",
        }]),
    );

    let joined = attaching(dir.path(), &node, &["--on", "skiff", "5e55"])
        .output()
        .expect("mycelium runs");

    assert_eq!(
        String::from_utf8_lossy(&joined.stderr),
        "Connection to skiff closed.\nHarbour work has ended.\n",
        "saying which session ended, and never reconnecting"
    );
    assert_eq!(
        joined.status.code(),
        Some(0),
        "an ended session ends it well"
    );
    assert_eq!(
        asked(dir.path()),
        "-o ConnectTimeout=15 -t -o ServerAliveInterval=5 -o ServerAliveCountMax=3 -- skiff \
         mycelium --realm work attach 5e55\n",
        "with no words given, it joins over SSH to the machine by its name, kept alive and \
         bound in connecting"
    );
}

#[test]
fn ctrl_c_while_waiting_to_join_again_ends_it() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    stand_ins(dir.path(), 1000);
    let mut joining = attaching(
        dir.path(),
        &dir.path().join("no-node.sock"),
        &["--on", "skiff", "--first-wait", "60000", "5e55"],
    )
    .stderr(Stdio::piped())
    .spawn()
    .expect("mycelium runs");
    let mut said = BufReader::new(joining.stderr.take().expect("its error output"));
    let mut line = String::new();
    // The line of a lost link is said only as the next try begins, a
    // minute on, so what tells of the wait is the drop before it.
    while line != "Connection to skiff closed.\n" {
        line.clear();
        assert_ne!(
            said.read_line(&mut line).expect("it says"),
            0,
            "it waits to join again"
        );
    }

    let pressed = Command::new("kill")
        .args(["-INT", &joining.id().to_string()])
        .status()
        .expect("kill runs");
    assert!(pressed.success(), "Ctrl+C is pressed");
    let ended = joining.wait().expect("it ends");

    assert_eq!(ended.code(), Some(130), "as a shell says Ctrl+C");
    assert_eq!(asked(dir.path()).lines().count(), 1, "never trying again");
}

/// What clears a window from its first row down, the cursor put
/// there, as a join does before each line it keeps of a lost link.
const CLEARED: &str = "\u{1b}[H\u{1b}[J";

// Joel's home (9 December 2026): with the network down some three
// minutes, each try of each window said SSH's own line of why it
// could not connect and the join's line beneath it, a column of
// them. A window there reaches its session through a tunnel's own
// program, which says a line each time it starts, at no level of
// SSH's, so a line kept in place on its row has each of those
// written after it, a column still. So what the window
// showed is moved up whole, once, and the line is kept alone at its
// top, all beneath it cleared before each count: what a try says
// shows beneath the line while that try is the last, and is gone at
// the next. SSH is told to say no less than it would, and nothing
// the window showed before its link went is erased.
#[test]
fn what_a_try_says_beneath_the_line_of_a_lost_link_is_gone_at_the_next_count() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let says = "[ \"$tries\" = 1 ] && stty rows 24 cols 80\n\
                echo \"tunnel: starting, try $tries\" >&2\n\
                echo 'Connection closed.' >&2\nexit 255";
    stand_ins_ending(dir.path(), 3, says);
    program(dir.path(), "mycelium", "echo \"joined by $*\"\nexit 0\n");

    let mut window = Window::on(attaching(
        dir.path(),
        &dir.path().join("no-node.sock"),
        &["--on", "skiff", "--first-wait", "10", "5e55"],
    ));

    let said = window.said_before("joined by");
    let said = said.expect("the fourth try joins").replace('\r', "");
    let mut screens = said.split(CLEARED);
    let before = screens.next().unwrap_or_default();
    assert!(
        before.starts_with("tunnel: starting, try 1\nConnection closed.\n")
            && !before.contains(LOST),
        "the first try's words are said where the window was, before any line is kept: \
         {before:?}"
    );
    let up = format!("{WHOLE}{TO_THE_LAST_ROW}{}", "\n".repeat(24));
    assert!(
        before.ends_with(&up) && said.matches(&up).count() == 1,
        "what the window showed is moved up by its 24 rows from the last, at the first \
         count alone: {said:?}"
    );
    // What each screen showed before the terminal was put back, whose
    // first byte is a control.
    let shown: Vec<String> = screens
        .map(|screen| clockless(screen.split('\u{1b}').next().unwrap_or_default()))
        .collect();
    assert_eq!(
        shown,
        [
            format!("{}\ntunnel: starting, try 2\nConnection closed.\n", lost(1)),
            format!("{}\ntunnel: starting, try 3\nConnection closed.\n", lost(2)),
            format!("{}\n", lost(3)),
        ],
        "each screen holds the one line, ended, and what the try after it said, and no \
         try's before"
    );
    assert!(
        !asked(dir.path()).contains("LogLevel"),
        "and SSH is told nothing of what to say"
    );
    assert_eq!(window.ends(), Some(0), "ending as the join there did");
}

// A machine's name is the node's word of another machine, and a line
// kept in place is written to the terminal as it is, past what
// escapes each line said otherwise. Our council (000099): the line
// said with its name's controls as they came passed every test.
#[test]
fn a_control_in_a_machines_name_is_escaped_in_the_line_kept_of_its_lost_link() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    stand_ins_ending(dir.path(), 1, "stty rows 24 cols 80\nexit 255");
    program(dir.path(), "mycelium", "echo \"joined by $*\"\nexit 0\n");

    let mut window = Window::on(attaching(
        dir.path(),
        &dir.path().join("no-node.sock"),
        &["--on", "ski\u{7}ff", "--first-wait", "10", "5e55"],
    ));

    let said = window.said_before("joined by");
    let said = said.expect("the second try joins");
    let kept = said.split(CLEARED).nth(1).unwrap_or_default();
    assert!(
        kept.starts_with("Lost the link to ski\\u{7}ff at "),
        "the line names the machine with its control spelt out: {kept:?}"
    );
    assert!(
        !kept.contains('\u{7}'),
        "and no control of the name reaches the terminal: {kept:?}"
    );
    assert_eq!(window.ends(), Some(0), "ending as the join there did");
}

/// What a join writes last as it puts a terminal back, which it does
/// once a try has dropped.
const PUT_BACK: &str = "\u{1b}[?2004l";

// Our council (000099, three of its reviewers): the line was said as
// a try ended, so what that try had said was cleared the moment it
// failed, a refused host key among it, and a window that could never
// join again showed its count alone. The line is said as each try
// begins: what the try before said stands beneath the last line
// through the wait, where its person can read it.
#[test]
fn what_a_failed_try_says_stands_beneath_the_line_until_the_next_try_begins() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let says = "[ \"$tries\" = 1 ] && stty rows 24 cols 80\n\
                [ \"$tries\" = 2 ] && echo 'Host key verification failed.' >&2\n\
                exit 255";
    stand_ins_ending(dir.path(), 1000, says);

    let mut window = Window::on(attaching(
        dir.path(),
        &dir.path().join("no-node.sock"),
        &["--on", "skiff", "--first-wait", "5000", "5e55"],
    ));

    assert!(
        window.says("Host key verification failed."),
        "the first try again says why it failed"
    );
    assert!(window.says(PUT_BACK), "and drops, its terminal put back");
    // Told to wait five seconds and then ten, the join is ten seconds
    // from its next try: Ctrl+C reaches it waiting, however loaded
    // the machine.
    window.press("\u{3}");
    assert_eq!(window.ends(), Some(130), "Ctrl+C closes it as it waits");
    assert!(
        !window.said.contains(LOST) && !window.said.contains(CLEARED),
        "nothing was cleared and no line said once the try had failed: {:?}",
        window.said
    );
    assert_eq!(asked(dir.path()).lines().count(), 2, "and no try followed");
}

/// What gives a window its whole height back: origin mode turned off,
/// the left and right margins turned off, the scroll margins put back
/// to the first and last rows, and colour and style put back, in that
/// order.
const WHOLE: &str = "\u{1b}[?6l\u{1b}[?69l\u{1b}[r\u{1b}[m";

/// What puts the cursor on a window's last row, however many it has.
const TO_THE_LAST_ROW: &str = "\u{1b}[9999;1H";

// Our council (000099, three of its reviewers): a program that set
// scroll margins or origin mode, whose link dropped before it put
// them back, left a window where new lines at the last row moved
// nothing up, and the clear that followed erased all it showed. So
// the window is given its whole height back before it is moved up,
// and the cursor sent to its last row by no count of rows, which
// origin mode would have counted from the margin.
#[test]
fn a_window_left_with_margins_set_has_its_whole_height_back_before_it_is_moved_up() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let says = "stty rows 24 cols 80\nprintf '\\033[2;10r\\033[?6h' >&2\nexit 255";
    stand_ins_ending(dir.path(), 1, says);
    program(dir.path(), "mycelium", "echo \"joined by $*\"\nexit 0\n");

    let mut window = Window::on(attaching(
        dir.path(),
        &dir.path().join("no-node.sock"),
        &["--on", "skiff", "--first-wait", "10", "5e55"],
    ));

    let said = window.said_before("joined by");
    let said = said.expect("the second try joins").replace('\r', "");
    let before = said.split(CLEARED).next().unwrap_or_default();
    let up = format!("{WHOLE}{TO_THE_LAST_ROW}{}", "\n".repeat(24));
    assert!(
        before.ends_with(&up),
        "its margins and origin mode are put back, then it is moved up from its last row \
         by its 24 rows, all before the clear: {before:?}"
    );
    assert_eq!(window.ends(), Some(0), "ending as the join there did");
}

// Our council (000099, two of its reviewers): the window was moved
// up at the first try alone, by the height it said then. One that
// said no height until a later try was cleared with nothing moved up;
// one made taller while its link was lost, on a terminal that fills
// the new rows from its scrollback, had those rows erased. So it is
// moved up whenever it is taller than it was last moved up at: moving
// up erases nothing.
#[test]
fn a_window_is_moved_up_whenever_it_is_taller_than_it_was_last_moved_up_at() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let says = "case \"$tries\" in\n\
                1) stty rows 0 cols 0 ;;\n\
                2) stty rows 24 cols 80 ;;\n\
                4) stty rows 40 cols 80 ;;\n\
                esac\nexit 255";
    stand_ins_ending(dir.path(), 5, says);
    program(dir.path(), "mycelium", "echo \"joined by $*\"\nexit 0\n");

    let mut window = Window::on(attaching(
        dir.path(),
        &dir.path().join("no-node.sock"),
        &["--on", "skiff", "--first-wait", "10", "5e55"],
    ));

    let said = window.said_before("joined by");
    let said = said.expect("the sixth try joins").replace('\r', "");
    let mut parts = said.split(TO_THE_LAST_ROW);
    let unmoved = parts.next().unwrap_or_default();
    assert!(
        unmoved.contains(LOST) && !unmoved.contains(CLEARED),
        "while it says no height the line is a line of its own and nothing is cleared: \
         {unmoved:?}"
    );
    let moved: Vec<usize> = parts
        .map(|part| part.bytes().take_while(|&byte| byte == b'\n').count())
        .collect();
    assert_eq!(
        moved,
        [24, 40],
        "moved up by its 24 rows once it says them, and by its 40 once it is taller: {said:?}"
    );
    assert_eq!(
        said.matches(CLEARED).count(),
        4,
        "and cleared before each line kept since, moved up or not"
    );
    assert_eq!(window.ends(), Some(0), "ending as the join there did");
}

// A terminal that says no height can't be told how far to move up
// what it shows, and clearing it would erase that. There the line is
// said as it is where no terminal reads it: its two rows anew each
// try, each on a row cleared from its left edge and ended. The terminal
// is told to say none, so the case is its own whatever height a new
// one says.
#[test]
fn a_terminal_that_says_no_height_is_said_the_line_of_a_lost_link_anew_each_try() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let says = "[ \"$tries\" = 1 ] && stty rows 0 cols 0\nexit 255";
    stand_ins_ending(dir.path(), 2, says);
    program(dir.path(), "mycelium", "echo \"joined by $*\"\nexit 0\n");

    let mut window = Window::on(attaching(
        dir.path(),
        &dir.path().join("no-node.sock"),
        &["--on", "skiff", "--first-wait", "10", "5e55"],
    ));

    for tries in 1..=2 {
        let before = window.said_before(LOST);
        let before = before.expect("the window says its link is lost");
        assert!(
            before.ends_with("\r\u{1b}[K") && !before.contains(CLEARED),
            "on a row cleared from its left edge, and nothing else cleared: {before:?}"
        );
        let when = window.said_before("\n").expect("its first row is ended");
        let between = window.said_before("Trying again");
        assert_eq!(
            between.as_deref(),
            Some("\r\u{1b}[K"),
            "its second row on a row cleared from its left edge too"
        );
        let counts = window.said_before("\n").expect("its second row is ended");
        let line = format!(
            "{LOST}{}\nTrying again{}",
            when.trim_end_matches('\r'),
            counts.trim_end_matches('\r')
        );
        assert_eq!(
            clockless(&line),
            lost(tries),
            "the line whole, counting the try"
        );
    }
    assert!(window.says("joined by"), "the third try joins");
    assert_eq!(window.ends(), Some(0), "ending as the join there did");
}

/// Answers the asks at `socket` in turn, as a node that lists each of
/// `listed` does, and every ask past them as the last of them. Its
/// folder is made its account's alone, as a node makes its own: a
/// join takes words said at no other socket.
fn node_listing_in_turn(socket: &Path, listed: &[serde_json::Value]) {
    use std::os::unix::fs::PermissionsExt as _;

    let folder = socket.parent().expect("the socket is in a folder");
    fs::set_permissions(folder, fs::Permissions::from_mode(0o700))
        .expect("the folder is made this account's alone");
    let listener = UnixListener::bind(socket).expect("the node's socket");
    let mut replies: Vec<String> = listed.iter().rev().map(listing).collect();
    std::thread::spawn(move || {
        for client in listener.incoming() {
            let Ok(client) = client else { return };
            let mut asked = String::new();
            let _ = BufReader::new(&client).read_line(&mut asked);
            let reply = match replies.len() {
                0 | 1 => replies.last().cloned(),
                _ => replies.pop(),
            };
            let _ = writeln!(&client, "{}", reply.unwrap_or_default());
        }
    });
}

/// The session Harbour work, held as 5e55 on skiff and running, as
/// a node lists it that says `attach` are the words that join it from
/// a terminal here, or says none.
fn harbour_work_joined_by(attach: Option<&[&str]>) -> serde_json::Value {
    serde_json::json!([{
        "id": "0e50",
        "address": "HARBOR",
        "machine": "skiff",
        "title": "Harbour work",
        "groups": [],
        "state": "idle",
        "held": "5e55",
        "at": "2026-11-16T10:00:00Z",
        "attach": attach,
    }])
}

/// The words a node serves that join the hold `held` on `on` from a
/// terminal here by SSH to the port `port` of skiff.
fn served_by_port<'a>(on: &'a str, held: &'a str, port: &'a str) -> Vec<&'a str> {
    let mut words = vec!["mycelium", "--realm", "work", "attach", "--on", on, held];
    words.extend(["--", "ssh", "-p", port, "-t", "--", "skiff", "mycelium"]);
    words.extend(["--realm", "work", "attach", "5e55"]);
    words
}

/// What SSH is given a try by a join of the hold 5e55 on skiff that
/// was given no words: SSH to the machine by its name.
const BY_NAME: &str = "-o ConnectTimeout=15 -t -o ServerAliveInterval=5 -o ServerAliveCountMax=3 \
                       -- skiff mycelium --realm work attach 5e55\n";

/// What a join says as it first dials by words its node says now.
const BY_THE_NODES_WORDS: &str = "Joining by the node's words of now.";

// A join runs words on this machine, so it takes none but a node's
// own that join the very hold it joins on the very machine: words
// that name another hold, or another machine, or run nothing, are
// another session's or no join, and it goes on by the words it has.
#[test]
fn words_a_node_says_that_join_another_hold_or_machine_or_run_nothing_are_never_run() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    stand_ins(dir.path(), 4);
    let node = dir.path().join("work.sock");
    let mut nothing = served_by_port("skiff", "5e55", "2222");
    nothing.truncate(8);
    node_listing_in_turn(
        &node,
        &[
            harbour_work_joined_by(Some(&served_by_port("skiff", "9999", "2222"))),
            harbour_work_joined_by(Some(&served_by_port("tern", "5e55", "2222"))),
            harbour_work_joined_by(Some(&nothing)),
            harbour_work_joined_by(Some(&["ssh", "-p", "2222", "skiff"])),
        ],
    );

    let joined = attaching(
        dir.path(),
        &node,
        &["--on", "skiff", "--first-wait", "10", "5e55"],
    )
    .output()
    .expect("mycelium runs");

    assert_eq!(joined.status.code(), Some(3), "the fifth try joins");
    assert_eq!(
        asked(dir.path()),
        BY_NAME.repeat(5),
        "every try runs the words the join had"
    );
    let said = String::from_utf8_lossy(&joined.stderr);
    assert!(
        !said.contains(BY_THE_NODES_WORDS),
        "and it says nothing of the node's words: {said}"
    );
}

// A window's join was served its words once, by the provider its
// node ran then, and ran those same words again at every drop: a
// window that stood through its node's restart dialled by the old
// provider's words until its person made a new one (Joel's home, 9
// December 2026, where a cure to the provider's words reached only
// the windows made after it). The node says the words that join
// each session in the listing a join already asks for at every drop,
// so the try after a drop runs the words it says now, said once as
// they change.
#[test]
fn a_join_dials_by_the_words_its_node_says_now_from_the_try_after_a_drop() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    stand_ins(dir.path(), 3);
    let node = dir.path().join("work.sock");
    let first = harbour_work_joined_by(Some(&served_by_port("skiff", "5e55", "2222")));
    let later = harbour_work_joined_by(Some(&served_by_port("skiff", "5e55", "2200")));
    node_listing_in_turn(&node, &[first.clone(), first, later]);

    let joined = attaching(
        dir.path(),
        &node,
        &["--on", "skiff", "--first-wait", "10", "5e55"],
    )
    .output()
    .expect("mycelium runs");

    let by_port = |port: &str| {
        format!(
            "-o ServerAliveInterval=5 -o ServerAliveCountMax=3 -o ConnectTimeout=15 -p {port} \
             -t -- skiff mycelium --realm work attach 5e55\n"
        )
    };
    assert_eq!(
        asked(dir.path()),
        [
            BY_NAME,
            &by_port("2222"),
            &by_port("2222"),
            &by_port("2200")
        ]
        .concat(),
        "the first try runs the words it was given, and each try after a drop the words the \
         node said at that drop, kept alive and bound in connecting as its own are"
    );
    let closed = "Connection to skiff closed.\n";
    assert_eq!(
        clockless(&String::from_utf8_lossy(&joined.stderr)),
        format!(
            "{closed}{}\n{BY_THE_NODES_WORDS}\n{closed}{}\n{closed}{}\n{BY_THE_NODES_WORDS}\n",
            lost(1),
            lost(2),
            lost(3)
        ),
        "it says so beneath the line of the lost link as the try that first runs them \
         begins, and never where they are the words it ran last"
    );
    assert_eq!(joined.status.code(), Some(3), "the fourth try joins");
}

// A node says no words that join a session while no link of its own
// reaches the session's machine, which is often what a drop is; and
// one that is down says nothing. The words last taken of it stand.
#[test]
fn words_taken_of_a_node_stand_while_it_says_none_or_lists_the_session_no_more() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    stand_ins(dir.path(), 3);
    let node = dir.path().join("work.sock");
    node_listing_in_turn(
        &node,
        &[
            harbour_work_joined_by(Some(&served_by_port("skiff", "5e55", "2222"))),
            harbour_work_joined_by(None),
            serde_json::json!([]),
        ],
    );

    let joined = attaching(
        dir.path(),
        &node,
        &["--on", "skiff", "--first-wait", "10", "5e55"],
    )
    .output()
    .expect("mycelium runs");

    let taken = "-o ServerAliveInterval=5 -o ServerAliveCountMax=3 -o ConnectTimeout=15 -p 2222 \
                 -t -- skiff mycelium --realm work attach 5e55\n";
    assert_eq!(
        asked(dir.path()),
        [BY_NAME, taken, taken, taken].concat(),
        "each try after the first drop runs the words the node said then"
    );
    let said = String::from_utf8_lossy(&joined.stderr);
    assert_eq!(
        said.matches(BY_THE_NODES_WORDS).count(),
        1,
        "said once, as they were taken: {said}"
    );
    assert_eq!(joined.status.code(), Some(3), "the fourth try joins");
}

// A session joined by its host and its conversation is joined so on
// the other machine too. The words a node says join it by its hold
// would join another thing than the window was made for, so that
// join keeps the words it was given, whatever its node lists.
#[test]
fn a_join_by_host_and_conversation_keeps_its_words_whatever_its_node_lists() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    stand_ins(dir.path(), 2);
    let node = dir.path().join("work.sock");
    let mut listed = harbour_work_joined_by(Some(&served_by_port("skiff", "5e55", "2222")));
    listed[0]["host"] = "work-attended".into();
    listed[0]["conversation"] = "0e50".into();
    node_listing_in_turn(&node, &[listed]);

    let joined = attaching(
        dir.path(),
        &node,
        &[
            "--on",
            "skiff",
            "--first-wait",
            "10",
            "--host",
            "work-attended",
            "--session",
            "0e50",
        ],
    )
    .output()
    .expect("mycelium runs");

    assert_eq!(joined.status.code(), Some(3), "the third try joins");
    let asked = asked(dir.path());
    let tries: Vec<&str> = asked.lines().collect();
    assert_eq!(tries.len(), 3, "three tries: {asked}");
    assert!(
        tries[0].ends_with("--host work-attended --session 0e50"),
        "it joins by its host and conversation: {asked}"
    );
    assert!(
        tries.iter().all(|words| *words == tries[0]),
        "and every try runs the words the first did: {asked}"
    );
    let said = String::from_utf8_lossy(&joined.stderr);
    assert!(
        !said.contains(BY_THE_NODES_WORDS),
        "saying nothing of the node's words: {said}"
    );
}

// Our council (000100, four of its reviewers): the height a window
// was last moved up at was the tallest it had been, so one made
// shorter while its link was lost and then taller again, on a
// terminal that fills the new rows from its scrollback, had those
// rows erased; and one that stopped saying its height, whose lines
// were then said beneath what it showed, had those erased once it
// said a height again. So it is moved up whenever it is taller than
// it was at the try before, a terminal that says no height counted
// as no rows.
#[test]
fn a_window_made_shorter_or_of_no_height_is_moved_up_again_once_it_is_taller() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let says = "case \"$tries\" in\n\
                1) stty rows 40 cols 80 ;;\n\
                3) stty rows 24 cols 80 ;;\n\
                4) stty rows 40 cols 80 ;;\n\
                5) stty rows 0 cols 0 ;;\n\
                6) stty rows 40 cols 80 ;;\n\
                esac\nexit 255";
    stand_ins_ending(dir.path(), 6, says);
    program(dir.path(), "mycelium", "echo \"joined by $*\"\nexit 0\n");

    let mut window = Window::on(attaching(
        dir.path(),
        &dir.path().join("no-node.sock"),
        &["--on", "skiff", "--first-wait", "10", "5e55"],
    ));

    let said = window.said_before("joined by");
    let said = said.expect("the seventh try joins").replace('\r', "");
    let moved: Vec<usize> = said
        .split(TO_THE_LAST_ROW)
        .skip(1)
        .map(|part| part.bytes().take_while(|&byte| byte == b'\n').count())
        .collect();
    assert_eq!(
        moved,
        [40, 40, 40],
        "moved up by its 40 rows at first, again once it is 40 after 24, and again once it \
         is 40 after saying no height: {said:?}"
    );
    assert_eq!(
        said.matches(CLEARED).count(),
        5,
        "and cleared before each line kept, but the one said while it said no height"
    );
    assert_eq!(window.ends(), Some(0), "ending as the join there did");
}

/// What turns a window's left and right margins off, so a new line at
/// its last row moves all it shows up.
const NO_SIDE_MARGINS: &str = "\u{1b}[?69l";

// Our council (000100, three of its reviewers): a program that set
// left and right margins, whose link dropped before it put them
// back, left a window where a new line at the last row moved up only
// the columns between them, and the clear that followed erased the
// rest. So they are turned off with the rest that gives a window its
// whole height back, before it is moved up.
#[test]
fn a_window_left_with_side_margins_set_has_them_off_before_it_is_moved_up() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    stand_ins_ending(dir.path(), 1, "stty rows 24 cols 80\nexit 255");
    program(dir.path(), "mycelium", "echo \"joined by $*\"\nexit 0\n");

    let mut window = Window::on(attaching(
        dir.path(),
        &dir.path().join("no-node.sock"),
        &["--on", "skiff", "--first-wait", "10", "5e55"],
    ));

    let said = window.said_before("joined by");
    let said = said.expect("the second try joins");
    let before = said.split(TO_THE_LAST_ROW).next().unwrap_or_default();
    assert!(
        said.contains(TO_THE_LAST_ROW) && before.contains(NO_SIDE_MARGINS),
        "its side margins are turned off before it is moved up from its last row: {before:?}"
    );
    assert_eq!(window.ends(), Some(0), "ending as the join there did");
}

/// What puts colour, style and the character set back: all attributes
/// off, the first set named the plain one and shifted in.
const PLAIN: &str = "\u{1b}[m\u{1b}(B\u{f}";

// Our council (000100, five of its reviewers): colour and style were
// put back only where a line is kept at the window's top, and a
// shifted character set nowhere, so where a terminal says no height,
// or the join through a room ends cut off, the lines said after a
// program that drew in colour or in the line-drawing set were said
// in them. They are put back with the rest of a terminal's modes,
// whatever follows.
#[test]
fn a_dropped_link_has_colour_and_the_character_set_put_back_where_no_line_is_kept() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    stand_ins_ending(dir.path(), 1, "stty rows 0 cols 0\nexit 255");
    program(dir.path(), "mycelium", "echo \"joined by $*\"\nexit 0\n");

    let mut window = Window::on(attaching(
        dir.path(),
        &dir.path().join("no-node.sock"),
        &["--on", "skiff", "--first-wait", "10", "5e55"],
    ));

    let before = window.said_before(LOST);
    let before = before.expect("the window says its link is lost");
    assert!(
        before.contains(PLAIN) && !before.contains(CLEARED),
        "colour, style and the character set are put back before the line, where nothing \
         is cleared: {before:?}"
    );
    assert!(window.says("joined by"), "the second try joins");
    assert_eq!(window.ends(), Some(0), "ending as the join there did");
}

// A node's words of now may name a program this terminal can't
// start, as a provider's own that only the node's account finds.
// The try that took them started nothing and the window ended with
// it, where the words it had run until then still reached the
// machine (our council 000102 of 9 December 2026). Those stand,
// which is said once, and the node's words are taken again only
// once it says others.
#[test]
fn words_a_node_says_that_start_nothing_here_leave_the_join_on_the_words_it_ran_last() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    stand_ins(dir.path(), 3);
    let node = dir.path().join("work.sock");
    let nowhere = dir.path().join("no-such-reach");
    let nowhere = nowhere.to_str().expect("a path in plain words");
    let mut unstartable = served_by_port("skiff", "5e55", "2222");
    unstartable[8] = nowhere;
    let unstartable = harbour_work_joined_by(Some(&unstartable));
    let later = harbour_work_joined_by(Some(&served_by_port("skiff", "5e55", "2200")));
    node_listing_in_turn(&node, &[unstartable.clone(), unstartable, later]);

    let joined = attaching(
        dir.path(),
        &node,
        &["--on", "skiff", "--first-wait", "10", "5e55"],
    )
    .output()
    .expect("mycelium runs");

    let by_the_nodes = "-o ServerAliveInterval=5 -o ServerAliveCountMax=3 -o ConnectTimeout=15 \
                        -p 2200 -t -- skiff mycelium --realm work attach 5e55\n";
    assert_eq!(
        asked(dir.path()),
        [BY_NAME, BY_NAME, BY_NAME, by_the_nodes].concat(),
        "each try after a drop at which the node said words that start nothing runs the \
         words the join ran last, and the try after it says others runs those"
    );
    let closed = "Connection to skiff closed.\n";
    let unstarted = format!(
        "{nowhere} can't be started here (No such file or directory (os error 2)), so this \
         join runs the words it ran last.\n"
    );
    assert_eq!(
        clockless(&String::from_utf8_lossy(&joined.stderr)),
        format!(
            "{closed}{}\n{BY_THE_NODES_WORDS}\n{unstarted}{closed}{}\n{closed}{}\n\
             {BY_THE_NODES_WORDS}\n",
            lost(1),
            lost(2),
            lost(3)
        ),
        "it says once what couldn't be started, nothing while the node says the same, and \
         the node's words of now as it takes others"
    );
    assert_eq!(joined.status.code(), Some(3), "the fourth try joins");
}

/// What SSH is given a try by a join of the hold 5e55 on skiff that
/// runs the words a node serves by the port 2200
/// ([`served_by_port`]).
const BY_PORT_2200: &str = "-o ServerAliveInterval=5 -o ServerAliveCountMax=3 -o ConnectTimeout=15 \
                            -p 2200 -t -- skiff mycelium --realm work attach 5e55\n";

// Our council on the change that judged a socket by its folder
// (000103 of 9 December 2026) and the seat that reads risk: a folder
// says nothing of what is connected to in it, a link stood as one
// reads as the folder it names, and a login that names no runtime
// folder has its node's socket in one others may open, so its join
// took no words of its own node. What a join is connected to is
// judged instead, by the account the system says its far end runs
// as: a node of this account's is taken at its word wherever its
// socket stands.
#[test]
fn a_join_takes_the_words_of_a_node_of_its_own_account_in_a_folder_others_may_open() {
    use std::os::unix::fs::PermissionsExt as _;

    let dir = tempfile::tempdir().expect("a temporary folder");
    stand_ins(dir.path(), 2);
    let node = dir.path().join("work.sock");
    let listed = harbour_work_joined_by(Some(&served_by_port("skiff", "5e55", "2200")));
    node_listing_in_turn(&node, &[listed]);
    fs::set_permissions(dir.path(), fs::Permissions::from_mode(0o755))
        .expect("the folder is opened to others");

    let joined = attaching(
        dir.path(),
        &node,
        &["--on", "skiff", "--first-wait", "10", "5e55"],
    )
    .output()
    .expect("mycelium runs");

    assert_eq!(joined.status.code(), Some(3), "the third try joins");
    assert_eq!(
        asked(dir.path()),
        [BY_NAME, BY_PORT_2200, BY_PORT_2200].concat(),
        "each try after the first drop runs the words its own account's node says"
    );
    let said = String::from_utf8_lossy(&joined.stderr);
    assert_eq!(
        said.matches(BY_THE_NODES_WORDS).count(),
        1,
        "saying so once: {said}"
    );
}

// The same council (F6, F18 of 000103): the folder was judged once,
// as the join started, so a join begun before its node stood, as a
// window opened while the node is started again into a runtime
// folder not yet made, took no words for as long as it stood. What
// answers is judged at each taking, so a node of this account's that
// stands later is taken at its word from the first drop after.
#[test]
fn a_join_begun_before_its_node_stood_takes_its_words_once_it_stands() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let stood = dir.path().join("stood");
    // The first try stays until the node below stands, then drops.
    stand_ins_ending(
        dir.path(),
        1,
        &format!(
            "while [ ! -e '{stood}' ]; do sleep 0.01; done\n\
             echo 'Connection to skiff closed.' >&2\nexit 255",
            stood = stood.display()
        ),
    );
    let later = dir.path().join("later");
    let node = later.join("work.sock");
    let joining = attaching(
        dir.path(),
        &node,
        &["--on", "skiff", "--first-wait", "10", "5e55"],
    )
    .stdout(Stdio::piped())
    .stderr(Stdio::piped())
    .spawn()
    .expect("mycelium runs");
    let began = Instant::now();
    while !dir.path().join("asked").exists() {
        assert!(began.elapsed() < PATIENCE, "the first try never ran");
        std::thread::sleep(Duration::from_millis(10));
    }

    fs::create_dir(&later).expect("the folder is made once the join stands");
    let listed = harbour_work_joined_by(Some(&served_by_port("skiff", "5e55", "2200")));
    let listener = UnixListener::bind(&node).expect("the node's socket");
    let reply = listing(&listed);
    std::thread::spawn(move || {
        for client in listener.incoming().map_while(Result::ok) {
            let mut asked = String::new();
            let _ = BufReader::new(&client).read_line(&mut asked);
            let _ = writeln!(&client, "{reply}");
        }
    });
    fs::write(&stood, "").expect("the first try is let drop");

    let joined = joining.wait_with_output().expect("the join ends");
    assert_eq!(joined.status.code(), Some(3), "the second try joins");
    assert_eq!(
        asked(dir.path()),
        [BY_NAME, BY_PORT_2200].concat(),
        "and it runs the words the node that stood later says"
    );
    let said = String::from_utf8_lossy(&joined.stderr);
    assert_eq!(
        said.matches(BY_THE_NODES_WORDS).count(),
        1,
        "saying so once: {said}"
    );
}

/// How long a window has to say what a step waits for, however loaded
/// the machine: a bound that ends a test gone wrong, never waited out
/// by one that goes right.
const PATIENCE: Duration = Duration::from_secs(120);

/// The last line a window that stays says. Our council (000091, F10
/// and F17): a test that asserts the line was never said held its
/// words written out, and passed in silence once they moved. The
/// tests that hold the window's lines whole write them out still.
const CLOSES: &str = "Ctrl+C or Ctrl+D closes this window.";

/// A command run on a terminal of its own, as a window runs it, with
/// somebody at its keys.
struct Window {
    runs: Child,
    terminal: Arc<pty_process::blocking::Pty>,
    heard: mpsc::Receiver<Vec<u8>>,
    said: String,
}

impl Window {
    /// `command` run with a terminal as its input, output and error
    /// output, what it says there read on a thread of its own so a
    /// wait for it can end.
    fn on(command: Command) -> Self {
        Self::on_a_terminal(command, false)
    }

    /// [`Window::on`], where `at_once` on a terminal that answers a
    /// read at once though nothing is typed, as a program that joined
    /// may leave the one it shares with what ran it.
    fn on_a_terminal(command: Command, at_once: bool) -> Self {
        let (terminal, its) = pty_process::blocking::open().expect("a terminal");
        if at_once {
            let flags = rustix::fs::fcntl_getfl(&its).expect("the terminal's flags");
            rustix::fs::fcntl_setfl(&its, flags | rustix::fs::OFlags::NONBLOCK)
                .expect("the terminal answers at once");
        }
        let runs = pty_process::blocking::Command::from(command)
            .spawn(its)
            .expect("mycelium runs");
        let terminal = Arc::new(terminal);
        let read = Arc::clone(&terminal);
        let (tell, heard) = mpsc::channel();
        std::thread::spawn(move || {
            let mut some = [0u8; 1024];
            // Ends once the command and all it started have ended, as
            // the terminal then reads as closed.
            while let Ok(count @ 1..) = (&*read).read(&mut some) {
                if tell.send(some[..count].to_vec()).is_err() {
                    return;
                }
            }
        });
        Self {
            runs,
            terminal,
            heard,
            said: String::new(),
        }
    }

    /// Whether the window says `words`, past whatever it was last
    /// waited to say, before it ends or [`PATIENCE`] does.
    fn says(&mut self, words: &str) -> bool {
        self.said_before(words).is_some()
    }

    /// What the window said before `words`, past whatever it was
    /// last waited to say, or none where it ends or [`PATIENCE`]
    /// does before it says them.
    fn said_before(&mut self, words: &str) -> Option<String> {
        let until = Instant::now() + PATIENCE;
        loop {
            if let Some(at) = self.said.find(words) {
                let before = self.said[..at].to_owned();
                self.said.drain(..at + words.len());
                return Some(before);
            }
            let left = until.saturating_duration_since(Instant::now());
            let more = self.heard.recv_timeout(left).ok()?;
            self.said.push_str(&String::from_utf8_lossy(&more));
        }
    }

    /// Whether its terminal hands Ctrl+C on as a key, as one a join
    /// left raw does, and not as a signal.
    fn hands_ctrl_c_on_as_a_key(&self) -> bool {
        let modes = rustix::termios::tcgetattr(&*self.terminal).expect("the terminal's modes");
        !(modes.local_modes).contains(rustix::termios::LocalModes::ISIG)
    }

    /// Whether its terminal is read by the character, as one a join
    /// left raw is, so that Ctrl+D comes as a byte there and ends
    /// nothing typed.
    fn reads_by_the_character(&self) -> bool {
        let modes = rustix::termios::tcgetattr(&*self.terminal).expect("the terminal's modes");
        !(modes.local_modes).contains(rustix::termios::LocalModes::ICANON)
    }

    /// Types `keys` at the window.
    fn press(&self, keys: &str) {
        (&*self.terminal)
            .write_all(keys.as_bytes())
            .expect("the keys are typed");
    }

    /// The code the window's command ended with, or none where it
    /// hasn't ended, with all it started, before [`PATIENCE`] does: a
    /// window that fails to close fails its test, and hangs none.
    fn ends(&mut self) -> Option<i32> {
        let until = Instant::now() + PATIENCE;
        loop {
            let left = until.saturating_duration_since(Instant::now());
            match self.heard.recv_timeout(left) {
                Ok(more) => self.said.push_str(&String::from_utf8_lossy(&more)),
                // Its terminal reads as closed: nothing runs on it.
                Err(mpsc::RecvTimeoutError::Disconnected) => break,
                Err(mpsc::RecvTimeoutError::Timeout) => {
                    let _ = self.runs.kill();
                    return None;
                }
            }
        }
        self.runs.wait().ok()?.code()
    }
}

// Joel (2026-12-09): two windows on sessions in rooms closed themselves,
// the sessions still running, and nothing was left to say which
// sessions they had been.
#[test]
fn a_window_stays_on_a_session_still_running_whose_join_ended_and_return_joins_it_again() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    stand_ins_failing(dir.path(), 1, "exit 7");
    let node = dir.path().join("work.sock");
    node_listing(
        &node,
        &serde_json::json!([{
            "id": "0e50",
            "address": "HARBOR",
            "machine": "skiff",
            "title": "Harbour work",
            "groups": [],
            "state": "idle",
            "held": "5e55",
            "at": "2026-11-16T10:00:00Z",
        }]),
    );

    let mut window = Window::on(attaching(dir.path(), &node, &["--on", "skiff", "5e55"]));

    assert!(
        window.says(
            "\"Harbour work\" is still listed on skiff, and its join ended with 7.\r\n\
             \r\u{1b}[KReturn joins it again.\r\n\r\u{1b}[KCtrl+C or Ctrl+D closes this window.\r\n"
        ),
        "the window says which session it was and how its join ended, then what Return \
         does and what Ctrl+C or Ctrl+D does, a line each, and stays: {:?}",
        window.said
    );
    assert_eq!(
        asked(dir.path()).lines().count(),
        1,
        "joining again only once asked to"
    );
    window.press("\r");
    assert!(
        window.says("joined by --realm work attach 5e55"),
        "Return joins it again: {:?}",
        window.said
    );
    assert!(
        window.says("\"Harbour work\" is still listed on skiff, and its join ended with 9."),
        "it stays again as that join ends, the session running still: {:?}",
        window.said
    );
    // Ctrl+C as the terminal hands it on: a signal to what runs there.
    window.press("\u{3}");
    let ended = window.ends();

    assert_eq!(ended, Some(130), "as a shell says Ctrl+C");
    assert_eq!(
        asked(dir.path()).lines().count(),
        2,
        "joined once more, as Return was pressed once"
    );
}

// What runs in a window next reads a release by a join's ending with
// 3 alone, as one whose pi host let the conversation go ends. A
// window on such a join stayed while its node listed the session,
// said Return joins it again, and kept the code from what started it
// until a key (the lead's ruling of 11 December 2026). It ends at
// once with 3, as a join on this machine does, one line said.
#[test]
fn a_window_closes_at_once_on_a_join_that_ended_as_a_release_does_and_says_so() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    stand_ins(dir.path(), 0);
    let node = dir.path().join("work.sock");
    node_listing_harbour_work(&node);

    let mut window = Window::on(attaching(dir.path(), &node, &["--on", "skiff", "5e55"]));

    // The line says what happened first, for its person, and the
    // code last, which alone says it (the lead's word of 11 December
    // 2026). It is read to its end; a window that says other words
    // closes before it comes.
    let first = window.said_before("says so.\r\n").unwrap_or_default();
    assert!(
        first.ends_with(
            "\r\u{1b}[KThe pi host on skiff let the conversation go back to plain pi, so \
             this window isn't kept to join it again: its join ended with 3, which is how \
             the host "
        ),
        "it says why it closes, a line of its own, and offers no join again: {first:?}"
    );
    assert_eq!(
        window.ends(),
        Some(3),
        "as its join ended, no key pressed: {:?}",
        window.said
    );
    assert_eq!(asked(dir.path()).lines().count(), 1, "joined once");
}

/// What `join` asks, run behind its terminal: by a `behind` put in
/// `dir`, a shell that runs its words as one with job control runs
/// a command ended with `&`, in a group of their own with the
/// terminal's foreground left to the shell, and says the code they
/// ended with. Of a command the terminal stopped it says the 128 and
/// the signal's number only under a shell that hears a job stop: the
/// `sh` of a Mac (bash 3.2, read there 11 December 2026) hears none
/// where no person types at it and says nothing until the job ends.
fn behind(dir: &Path, join: &Command) -> Command {
    program(
        dir,
        "behind",
        "set -m\n\"$@\" &\nwait $!\necho \"behind: ended with $?\"\n",
    );
    let mut behind = Command::new(dir.join("behind"));
    behind.arg(join.get_program()).args(join.get_args());
    for (name, value) in join.get_envs() {
        if let Some(value) = value {
            behind.env(name, value);
        }
    }
    behind
}

// Our council 000016 of 11 December 2026 (F13, F19): the drop of
// what was typed, at a join that ended as a release does, was made
// by a join behind its person's terminal too, and a terminal stops
// a group behind it that sets it. That join was stopped where it had
// ended, its line unsaid, until its person brought it forward. It
// drops nothing there, says its line and ends as its join did.
#[test]
fn a_window_behind_its_terminal_ends_on_a_join_that_ended_as_a_release_does() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    stand_ins(dir.path(), 0);
    let node = dir.path().join("work.sock");
    node_listing_harbour_work(&node);
    let join = attaching(dir.path(), &node, &["--on", "skiff", "5e55"]);

    let mut window = Window::on(behind(dir.path(), &join));

    let first = window
        .said_before("behind: ended with 3\r\n")
        .unwrap_or_default();
    assert!(
        first.contains("its join ended with 3, which is how the host says so.\r\n"),
        "it says why it ends, then ends as its join did, stopped by nothing: {first:?}, then {:?}",
        window.said
    );
    assert_eq!(window.ends(), Some(0), "and its shell after it");
}

// Our council 000017 of 11 December 2026 (F11, F20): the case above
// held nothing under a shell that runs none of its words behind its
// terminal, where a join that dropped what was typed would have
// ended as one that dropped nothing. This holds `behind` to what it
// says of itself: a command that sets the terminal from behind it
// is stopped there, by the signal a terminal sends for that (TTOU,
// the 22nd). The terminal sends it to the command's whole group, so
// the case reads it by a `sets` of that group that takes the signal
// and says so, whenever it comes, then ends the `stty` it started,
// which the same signal stops. Where the `stty` ends, as one in front
// of its terminal or one handed no terminal does, `sets` says what it
// ended with and never that line. Until 11 December 2026 the case
// read the stop by `behind`'s own shell, which the `sh` of a Mac
// never hears, so it failed there. Our council 000024 of that day:
// a `sets` that read the signal by its `wait` alone waited for ever
// where the signal came before the `wait` began.
#[test]
fn a_command_behind_its_terminal_is_stopped_where_it_sets_that_terminal() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    // A command a shell starts with `&` and no job control reads
    // nothing, so `stty` is handed the terminal `sets` reads.
    program(
        dir.path(),
        "sets",
        "trap 'echo \"sets: sent the signal for setting it\"; kill -9 $!; exit 0' TTOU\n\
         exec 3<&0\n\
         stty -echo <&3 &\n\
         wait $!\n\
         echo \"sets: ended with $?\"\n",
    );
    let sets = Command::new(dir.path().join("sets"));

    let mut window = Window::on(behind(dir.path(), &sets));

    assert!(
        window.says("sets: sent the signal for setting it\r\n"),
        "stopped for setting it, by the signal a terminal sends for that: {:?}",
        window.said
    );
    assert!(
        window.says("behind: ended with 0\r\n"),
        "and `sets` ends, which `behind` says: {:?}",
        window.said
    );
    assert_eq!(window.ends(), Some(0), "and its shell after it");
}

// Round council-20261209T032200000-000021 (F2, F9): the key that closes
// a window that stays was proved only on a terminal that hands Ctrl+C
// on as a signal, and a join whose way dropped leaves it handing each
// key on as typed. That key then closed the window with the code its
// join ended with, so the person's own choice to close it read, to
// whatever started the window, as the join's failure (Joel, 9
// December 2026: a window he closed himself must not be offered him
// again as one lost). It closes as Ctrl+C does, whatever the join
// ended with.
#[test]
fn ctrl_c_handed_on_as_a_key_closes_a_window_that_stays_as_ctrl_c_does() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    stand_ins_ending(dir.path(), 1, "stty -isig -icanon -echo\nexit 7");
    let node = dir.path().join("work.sock");
    node_listing(
        &node,
        &serde_json::json!([{
            "id": "0e50",
            "address": "HARBOR",
            "machine": "skiff",
            "title": "Harbour work",
            "groups": [],
            "state": "idle",
            "held": "5e55",
            "at": "2026-11-16T10:00:00Z",
        }]),
    );

    let mut window = Window::on(attaching(dir.path(), &node, &["--on", "skiff", "5e55"]));

    assert!(
        window.says(
            "its join ended with 7.\r\n\r\u{1b}[KReturn joins it again.\r\n\r\u{1b}[KCtrl+C or Ctrl+D closes this window."
        ),
        "the window stays, saying how its join ended: {:?}",
        window.said
    );
    // Ctrl+C as a signal ends it 130 too (council 000066, F1), so
    // this holds only where the key is read as a key.
    assert!(
        window.hands_ctrl_c_on_as_a_key(),
        "the join left the terminal handing Ctrl+C on as a key"
    );
    window.press("\u{3}");

    assert_eq!(
        window.ends(),
        Some(130),
        "as a shell says Ctrl+C, not as the join there ended: {:?}",
        window.said
    );
    assert_eq!(asked(dir.path()).lines().count(), 1, "never joined again");
}

/// Whether `modes`, as `stty -a` says a terminal's, are of one
/// read by the line that takes its signals' keys and echoes: each
/// of the three said as set, a word of its own, and none as unset.
fn by_the_line(modes: &str) -> bool {
    let said = |mode: &str| {
        modes
            .split(|at: char| at.is_whitespace() || at == ';')
            .any(|word| word == mode)
    };
    ["icanon", "isig", "echo"]
        .iter()
        .all(|mode| said(mode) && !said(&format!("-{mode}")))
}

// A join at a terminal of its person's, in no hold, set nothing on
// that terminal and so put nothing back: after a program that
// ended as a link that dropped does and put nothing back, the try
// after it began on a terminal that read no line and echoed no
// key, and the join there began with those modes (our council
// 000145, 10 December 2026).
#[test]
fn a_join_at_a_terminal_tried_again_after_an_ssh_left_it_raw_starts_on_it_as_it_began() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    stand_ins_ending(dir.path(), 1, "stty -isig -icanon -echo\nexit 255");
    let modes = dir.path().join("modes");
    program(
        dir.path(),
        "mycelium",
        &format!("stty -a > '{}' 2>&1\nexit 0\n", modes.display()),
    );
    let words = [
        "--on",
        "skiff",
        "--first-wait",
        "5",
        "5e55",
        "--",
        "ssh",
        "-t",
        "--",
        "skiff",
        "mycelium",
        "attach",
        "5e55",
    ];

    let mut window = Window::on(attaching(
        dir.path(),
        &dir.path().join("no-node.sock"),
        &words,
    ));

    assert_eq!(window.ends(), Some(0), "joined again: {:?}", window.said);
    let said = fs::read_to_string(&modes).expect("the join there says its terminal's modes");
    assert!(
        by_the_line(&said),
        "the try after the drop reads its terminal by the line: {said}"
    );
}

// And it left the terminal so as the command ended, for whatever
// its person ran there next (our council 000145). On Linux alone:
// there a terminal's modes can be read after all that ran on it
// has ended.
#[cfg(target_os = "linux")]
#[test]
fn a_join_at_a_terminal_its_ssh_left_raw_leaves_it_as_the_command_began() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    stand_ins_ending(dir.path(), 1, "stty -isig -icanon -echo\nexit 7");

    let mut window = Window::on(attaching(
        dir.path(),
        &dir.path().join("no-node.sock"),
        &["--on", "skiff", "5e55"],
    ));

    assert_eq!(window.ends(), Some(7), "as its join: {:?}", window.said);
    assert!(
        !window.hands_ctrl_c_on_as_a_key(),
        "the terminal takes Ctrl+C for its signal's key again"
    );
    assert!(
        !window.reads_by_the_character(),
        "and is read by the line again"
    );
    let modes = rustix::termios::tcgetattr(&*window.terminal).expect("the terminal's modes");
    assert!(
        (modes.local_modes).contains(rustix::termios::LocalModes::ECHO),
        "and echoes what is typed again"
    );
}

// Round council-20261209T032200000-000021 (F16, F27; F23): a join's
// program shares the window's terminal, and one that left it answering
// a read at once closed the window as it said it stayed, the first
// read of a key failing; and a session on another machine is listed
// until its end is carried out and then listed no more, never as
// ended, so a window that stayed went on saying it was listed.
#[test]
fn a_window_stays_on_a_terminal_left_answering_at_once_and_says_once_its_session_is_unlisted() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    stand_ins_failing(dir.path(), 1, "exit 7");
    let node = dir.path().join("work.sock");
    let lists = node_relisting(
        &node,
        &serde_json::json!([{
            "id": "0e50",
            "address": "HARBOR",
            "machine": "skiff",
            "title": "Harbour work",
            "groups": [],
            "state": "idle",
            "held": "5e55",
            "at": "2026-11-16T10:00:00Z",
        }]),
    );
    let words = attaching(dir.path(), &node, &["--on", "skiff", "5e55"]);

    let mut window = Window::on_a_terminal(words, true);

    assert!(window.says(CLOSES), "the window stays: {:?}", window.said);
    *lists.lock().expect("what the node answers") = listing(&serde_json::json!([]));
    assert!(
        window.says(
            "This machine's node no longer says whether \"Harbour work\" runs on skiff; it may \
             have ended.\r\n\r\u{1b}[KReturn joins it again.\r\n\r\u{1b}[KCtrl+C or Ctrl+D closes this window.\r\n"
        ),
        "it is there still, no key read, and takes back what it said: {:?}",
        window.said
    );
    window.press("\r");
    assert!(
        window.says("joined by --realm work attach 5e55"),
        "Return joins it again: {:?}",
        window.said
    );
    assert_eq!(
        window.ends(),
        Some(9),
        "as that join ended, the node saying nothing of its session: {:?}",
        window.said
    );
}

/// `command` run with the hang-up signal set aside, as a shell runs
/// one under `nohup`, so a terminal that goes ends it by no signal.
fn unhung(command: &Command) -> Command {
    let mut unhung = Command::new("sh");
    unhung
        .args(["-c", "trap '' HUP; exec \"$@\"", "sh"])
        .arg(command.get_program())
        .args(command.get_args());
    for (name, value) in command.get_envs() {
        if let Some(value) = value {
            unhung.env(name, value);
        }
    }
    unhung
}

/// How `command` ends, run on a terminal of its own that goes once it
/// has said it stays, or none where it says no such thing or doesn't
/// end before [`PATIENCE`] does.
fn ends_as_its_terminal_goes(command: Command) -> Option<std::process::ExitStatus> {
    use rustix::event::{PollFd, PollFlags, Timespec, poll};
    let (terminal, its) = pty_process::blocking::open().expect("a terminal");
    let mut runs = pty_process::blocking::Command::from(command)
        .spawn(its)
        .expect("mycelium runs");
    let until = Instant::now() + PATIENCE;
    let mut said = String::new();
    let mut some = [0u8; 1024];
    while !said.contains(CLOSES) {
        let left = until.saturating_duration_since(Instant::now());
        let left = Timespec {
            tv_sec: i64::try_from(left.as_secs()).unwrap_or(0),
            tv_nsec: 0,
        };
        let mut heard = [PollFd::new(&terminal, PollFlags::IN)];
        let more = match poll(&mut heard, Some(&left)) {
            Ok(1..) => (&terminal).read(&mut some).unwrap_or(0),
            _ => 0,
        };
        if more == 0 {
            let _ = runs.kill();
            let _ = runs.wait();
            return None;
        }
        said.push_str(&String::from_utf8_lossy(&some[..more]));
    }
    drop(terminal);
    let id = runs.id();
    let (tell, ended) = mpsc::channel();
    std::thread::spawn(move || tell.send(runs.wait()));
    if let Ok(Ok(ended)) = ended.recv_timeout(PATIENCE) {
        return Some(ended);
    }
    let _ = Command::new("kill")
        .args(["-KILL", &id.to_string()])
        .status();
    None
}

// Council 000066 (F7, F12, F16): no test let a terminal go under a
// window that stays, so one that read a terminal gone as Ctrl+C
// would end 130 with every test passing. The hang-up signal a
// terminal sends as it goes is set aside here, since it ends a
// window that hears it before the window can end itself: what is
// held is the reading of a terminal that answers no more, which
// ends the window as its join ended.
#[test]
fn a_window_whose_terminal_goes_as_it_stays_ends_as_its_join_did() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    stand_ins_ending(dir.path(), 1, "exit 7");
    let node = dir.path().join("work.sock");
    node_listing(
        &node,
        &serde_json::json!([{
            "id": "0e50",
            "address": "HARBOR",
            "machine": "skiff",
            "title": "Harbour work",
            "groups": [],
            "state": "idle",
            "held": "5e55",
            "at": "2026-11-16T10:00:00Z",
        }]),
    );
    let words = attaching(dir.path(), &node, &["--on", "skiff", "5e55"]);

    let ended = ends_as_its_terminal_goes(unhung(&words));

    let Some(ended) = ended else {
        panic!("the window stays and then ends");
    };
    assert_eq!(ended.code(), Some(7), "as the join there ended: {ended:?}");
    assert_eq!(asked(dir.path()).lines().count(), 1, "never joined again");
}

// Council 000066 (F7): the test above sets the hang-up signal aside,
// so nothing held what a window does that hears it, as every window
// a person closes does: the signal ends it, before it reads its
// terminal as gone, and what started it reads no code of a join's
// but the signal.
#[test]
fn a_window_whose_terminal_goes_as_it_stays_is_ended_by_the_hang_up_signal_it_hears() {
    use std::os::unix::process::ExitStatusExt as _;
    let dir = tempfile::tempdir().expect("a temporary folder");
    stand_ins_ending(dir.path(), 1, "exit 7");
    let node = dir.path().join("work.sock");
    node_listing_harbour_work(&node);
    let words = attaching(dir.path(), &node, &["--on", "skiff", "5e55"]);

    let ended = ends_as_its_terminal_goes(words);

    let Some(ended) = ended else {
        panic!("the window stays and then ends");
    };
    assert_eq!(
        ended.signal(),
        Some(rustix::process::Signal::HUP.as_raw()),
        "by the hang-up signal: {ended:?}"
    );
    assert_eq!(asked(dir.path()).lines().count(), 1, "never joined again");
}

// Council 000066 (F14): a join's program may leave the terminal it
// shares answering a read with nothing where nothing is typed, as
// one read by the character with no least count does. That read as
// a terminal gone, so the window said it stayed and closed with its
// join's code before any key. Nothing typed is waited on, and a
// terminal gone is told by its hang-up.
#[test]
fn a_window_stays_on_a_terminal_left_answering_nothing_where_nothing_is_typed() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    stand_ins_failing(dir.path(), 1, "stty -icanon min 0 time 0\nexit 7");
    let node = dir.path().join("work.sock");
    node_listing(
        &node,
        &serde_json::json!([{
            "id": "0e50",
            "address": "HARBOR",
            "machine": "skiff",
            "title": "Harbour work",
            "groups": [],
            "state": "idle",
            "held": "5e55",
            "at": "2026-11-16T10:00:00Z",
        }]),
    );

    let mut window = Window::on(attaching(dir.path(), &node, &["--on", "skiff", "5e55"]));

    assert!(
        window.says(
            "its join ended with 7.\r\n\r\u{1b}[KReturn joins it again.\r\n\r\u{1b}[KCtrl+C or Ctrl+D closes this window."
        ),
        "the window stays, saying how its join ended: {:?}",
        window.said
    );
    window.press("\r");
    assert!(
        window.says("joined by --realm work attach 5e55"),
        "it is there still, and Return joins it again: {:?}",
        window.said
    );
    assert!(
        window.says("\"Harbour work\" is still listed on skiff, and its join ended with 9."),
        "it stays again as that join ends: {:?}",
        window.said
    );
    // Ctrl+C as the terminal hands it on: a signal to what runs there.
    window.press("\u{3}");

    assert_eq!(window.ends(), Some(130), "as a shell says Ctrl+C");
    assert_eq!(
        asked(dir.path()).lines().count(),
        2,
        "joined once more, as Return was pressed once"
    );
}

/// A node at `socket` that lists the session Harbour work, held as
/// 5e55 on skiff and running.
fn node_listing_harbour_work(socket: &Path) {
    node_listing(
        socket,
        &serde_json::json!([{
            "id": "0e50",
            "address": "HARBOR",
            "machine": "skiff",
            "title": "Harbour work",
            "groups": [],
            "state": "idle",
            "held": "5e55",
            "at": "2026-11-16T10:00:00Z",
        }]),
    );
}

// Joel's laptop (2026-12-09): a window that stayed, 76 columns wide,
// showed its session's name and none of what Return and Ctrl+C do.
// The program joined had turned off the terminal's wrap at its last
// column and its join, killed, never turned it on again, so each
// character past that column was written over it. No terminal made
// here keeps such a mode, so what is held is what the window writes:
// the control that turns wrap on, before the line that says it
// stays.
#[test]
fn a_window_that_stays_turns_its_terminals_wrap_on_before_it_says_so() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    stand_ins_ending(dir.path(), 1, "exit 7");
    let node = dir.path().join("work.sock");
    node_listing_harbour_work(&node);

    let mut window = Window::on(attaching(dir.path(), &node, &["--on", "skiff", "5e55"]));

    let before = window.said_before("\"Harbour work\" is still listed on skiff");
    let before = before.expect("the window stays");
    assert!(
        before.contains("\u{1b}[?7h"),
        "wrap is turned on before the line is said: {before:?}"
    );
    // Ctrl+C as the terminal hands it on: a signal to what runs there.
    window.press("\u{3}");
    assert_eq!(window.ends(), Some(130), "as a shell says Ctrl+C");
}

// The same window: a join that was killed leaves the terminal as it
// set it, where a new line goes down and not back to the left edge,
// so what Return and Ctrl+C do would start wherever the line before
// ended. Each line the window says starts at the left edge all the
// same, which is what gives each a line of its own.
#[test]
fn a_window_that_stays_on_a_terminal_left_raw_starts_each_line_at_its_left_edge() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    stand_ins_ending(dir.path(), 1, "stty -opost\nexit 7");
    let node = dir.path().join("work.sock");
    node_listing_harbour_work(&node);

    let mut window = Window::on(attaching(dir.path(), &node, &["--on", "skiff", "5e55"]));

    let before = window.said_before("Ctrl+C or Ctrl+D closes this window.\n");
    let before = before.expect("the window stays");
    assert!(
        before.ends_with(
            "\r\u{1b}[K\"Harbour work\" is still listed on skiff, and its join ended with 7.\n\
             \r\u{1b}[KReturn joins it again.\n\r\u{1b}[K"
        ),
        "each line starts with a return to the left edge: {before:?}"
    );
    // Ctrl+C as the terminal hands it on: a signal to what runs there.
    window.press("\u{3}");
    assert_eq!(window.ends(), Some(130), "as a shell says Ctrl+C");
}

// The keeper's read of the change before this one: the carriage
// return that starts each line a window says puts it at the left
// edge and clears nothing, so where a join left words on that row
// longer than the line said, their tail stayed to its right and
// read as the window's. The row is cleared before the line is said.
#[test]
fn a_window_that_stays_clears_what_its_join_left_on_the_row_it_speaks_on() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    stand_ins_ending(
        dir.path(),
        1,
        "printf 'words a join left on its row, longer than any act said'\nexit 7",
    );
    let node = dir.path().join("work.sock");
    node_listing_harbour_work(&node);

    let mut window = Window::on(attaching(dir.path(), &node, &["--on", "skiff", "5e55"]));

    let before = window.said_before("\"Harbour work\" is still listed on skiff");
    let before = before.expect("the window stays");
    assert!(
        before.ends_with("\r\u{1b}[K"),
        "the row is cleared from its left edge before the line: {before:?}"
    );
    let before = window.said_before("Return joins it again.");
    let before = before.expect("it says what Return does");
    assert!(
        before.ends_with("\r\u{1b}[K"),
        "and before each line after it: {before:?}"
    );
    // Ctrl+C as the terminal hands it on: a signal to what runs there.
    window.press("\u{3}");
    assert_eq!(window.ends(), Some(130), "as a shell says Ctrl+C");
}

/// A node at `socket` that lists Harbour work as
/// [`node_listing_harbour_work`] does, and tells each time it is
/// asked: the first ask is a window finding out whether its session
/// still runs, before it says whether it stays.
fn node_telling_of_asks(socket: &Path) -> mpsc::Receiver<()> {
    let listener = UnixListener::bind(socket).expect("the node's socket");
    let reply = listing(&serde_json::json!([{
        "id": "0e50",
        "address": "HARBOR",
        "machine": "skiff",
        "title": "Harbour work",
        "groups": [],
        "state": "idle",
        "held": "5e55",
        "at": "2026-11-16T10:00:00Z",
    }]));
    let (tell, asked) = mpsc::channel();
    std::thread::spawn(move || {
        for client in listener.incoming() {
            let Ok(client) = client else { return };
            let mut ask = String::new();
            let _ = BufReader::new(&client).read_line(&mut ask);
            let _ = tell.send(());
            let _ = writeln!(&client, "{reply}");
        }
    });
    asked
}

// Council 000066 (F5): what is typed while a window finds out whether
// its session still runs answers nothing it has asked, so a Return
// typed then must join nothing, however the window comes to hear
// keys before it says it stays.
#[test]
fn a_return_typed_before_a_window_says_it_stays_joins_nothing() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    stand_ins_ending(dir.path(), 1, "exit 7");
    let node = dir.path().join("work.sock");
    let asks = node_telling_of_asks(&node);

    let mut window = Window::on(attaching(dir.path(), &node, &["--on", "skiff", "5e55"]));

    asks.recv_timeout(PATIENCE)
        .expect("the window asks whether its session runs");
    window.press("\r");
    let before = window.said_before(CLOSES);
    let before = before.expect("the window stays");
    assert!(
        before.contains("its join ended with 7.") && !before.contains("joined by"),
        "it stays on the join that ended, joined again by nothing: {before:?}"
    );
    assert_eq!(asked(dir.path()).lines().count(), 1, "never joined again");
    // Ctrl+C as the terminal hands it on: a signal to what runs there.
    window.press("\u{3}");
    assert_eq!(window.ends(), Some(130), "as a shell says Ctrl+C");
}

// Council 000066 (F9): a terminal left spelling keys out may tell of
// a key let go as well as of one pressed. Ctrl+C let go closes
// nothing, as before any spelling was read: the window is there
// still, and Return joins again.
#[test]
fn ctrl_c_spelt_out_as_let_go_closes_no_window_that_stays() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    stand_ins_failing(dir.path(), 1, "stty -isig -icanon -echo\nexit 7");
    let node = dir.path().join("work.sock");
    node_listing_harbour_work(&node);

    let mut window = Window::on(attaching(dir.path(), &node, &["--on", "skiff", "5e55"]));

    assert!(window.says(CLOSES), "the window stays: {:?}", window.said);
    window.press("\u{1b}[99;5:3u");
    window.press("\r");
    assert!(
        window.says("joined by --realm work attach 5e55"),
        "it is there still, and Return joins it again: {:?}",
        window.said
    );
    assert!(
        window.says(CLOSES),
        "it stays again as that join ends: {:?}",
        window.said
    );
    window.press("\u{3}");
    assert_eq!(window.ends(), Some(130), "as a shell says Ctrl+C");
}

// Council 000066 (F5): a window finds out for two seconds whether
// its session still runs before it says it stays, and on a terminal
// a join left handing Ctrl+C on as a key, a Ctrl+C typed then was
// dropped with all else typed before the line was said: the person
// had closed the window and it stayed. The window hears keys from
// the moment its join has ended, and Ctrl+C then closes it as
// Ctrl+C does.
#[test]
fn ctrl_c_handed_on_as_a_key_before_a_window_says_it_stays_closes_it() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    stand_ins_ending(dir.path(), 1, "stty -isig -icanon -echo\nexit 7");
    let node = dir.path().join("work.sock");
    let asks = node_telling_of_asks(&node);

    let mut window = Window::on(attaching(dir.path(), &node, &["--on", "skiff", "5e55"]));

    asks.recv_timeout(PATIENCE)
        .expect("the window asks whether its session runs");
    window.press("\u{3}");

    assert_eq!(
        window.ends(),
        Some(130),
        "as a shell says Ctrl+C, not staying: {:?}",
        window.said
    );
    assert!(
        !window.said.contains(CLOSES),
        "closed while it found out, it never said it stays: {:?}",
        window.said
    );
    assert_eq!(asked(dir.path()).lines().count(), 1, "never joined again");
}

// Council 000066 (F9): a program joined may leave the terminal
// spelling keys out, each as a control sequence, where the window
// could not take that mode back or was not yet told to: Ctrl+C then
// comes as no single byte, and the window passed it over and stayed.
// The spelling one keyboard protocol gives Ctrl+C closes it as
// Ctrl+C does.
#[test]
fn ctrl_c_spelt_out_by_a_keyboard_protocol_closes_a_window_that_stays() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    stand_ins_ending(dir.path(), 1, "stty -isig -icanon -echo\nexit 7");
    let node = dir.path().join("work.sock");
    node_listing_harbour_work(&node);

    let mut window = Window::on(attaching(dir.path(), &node, &["--on", "skiff", "5e55"]));

    assert!(window.says(CLOSES), "the window stays: {:?}", window.said);
    window.press("\u{1b}[99;5u");

    assert_eq!(
        window.ends(),
        Some(130),
        "as a shell says Ctrl+C: {:?}",
        window.said
    );
    assert_eq!(asked(dir.path()).lines().count(), 1, "never joined again");
}

// The same, as the other way of spelling keys out gives Ctrl+C: the
// key's code after its modifiers, where the first gives it before.
#[test]
fn ctrl_c_spelt_out_with_its_modifiers_first_closes_a_window_that_stays() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    stand_ins_ending(dir.path(), 1, "stty -isig -icanon -echo\nexit 7");
    let node = dir.path().join("work.sock");
    node_listing_harbour_work(&node);

    let mut window = Window::on(attaching(dir.path(), &node, &["--on", "skiff", "5e55"]));

    assert!(window.says(CLOSES), "the window stays: {:?}", window.said);
    window.press("\u{1b}[27;5;99~");

    assert_eq!(
        window.ends(),
        Some(130),
        "as a shell says Ctrl+C: {:?}",
        window.said
    );
    assert_eq!(asked(dir.path()).lines().count(), 1, "never joined again");
}

// The same key with a lock on: a spelling counts Caps Lock and Num
// Lock among a key's modifiers, and neither is a key held, so Ctrl+C
// under one is Ctrl+C still. With Shift held it is another key, as
// it is to a terminal that spells nothing out, and closes nothing.
#[test]
fn ctrl_c_spelt_out_under_a_lock_closes_a_window_that_stays_and_with_shift_does_not() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    // Each of the two joins leaves the terminal handing keys over
    // as typed, so a spelling is read as it is typed after either:
    // a terminal read by the line hands one over only at Return.
    let ends = "stty -isig -icanon -echo\necho \"join $tries ended\"\nexit 7";
    stand_ins_ending(dir.path(), 2, ends);
    let node = dir.path().join("work.sock");
    node_listing_harbour_work(&node);

    let mut window = Window::on(attaching(dir.path(), &node, &["--on", "skiff", "5e55"]));

    assert!(window.says(CLOSES), "the window stays: {:?}", window.said);
    window.press("\u{1b}[99;6u");
    window.press("\r");
    assert!(
        window.says("join 2 ended"),
        "with Shift held it closes nothing, and Return joins again: {:?}",
        window.said
    );
    assert!(
        window.says(CLOSES),
        "it stays again as that join ends: {:?}",
        window.said
    );
    window.press("\u{1b}[99;69u");

    assert_eq!(
        window.ends(),
        Some(130),
        "as a shell says Ctrl+C: {:?}",
        window.said
    );
    assert_eq!(
        asked(dir.path()).lines().count(),
        2,
        "joined once more, as Return was pressed once"
    );
}

// Council 000073 on the change before this one: a window that hears
// keys from the moment its join has ended must still drop what was
// typed at the join itself, which was meant for the program joined.
// A Ctrl+C typed there and never read by that program closes no
// window that then stays.
#[test]
fn ctrl_c_typed_at_a_join_that_never_read_it_closes_no_window_that_stays() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let go = dir.path().join("go");
    // The join waits to be told to end, so the key is typed at it.
    stand_ins_ending(dir.path(), 1, &join_told_to_end(&go));
    let node = dir.path().join("work.sock");
    node_listing_harbour_work(&node);

    let mut window = Window::on(attaching(dir.path(), &node, &["--on", "skiff", "5e55"]));

    assert!(window.says("typing"), "the join runs: {:?}", window.said);
    window.press("\u{3}");
    let _open = told_to_end(&go);

    // Read from what the window said before it stays, so a join
    // that went before it was told fails here at once and not after
    // the wait for words that never come (000089, F20).
    let before = window.said_before(CLOSES);
    assert!(
        (before.as_deref()).is_some_and(|before| before.contains(TOLD_TO_END)),
        "the join ran until it was told, past the key, and the window stays: {before:?}, {:?}",
        window.said
    );
    window.press("\u{3}");
    assert_eq!(window.ends(), Some(130), "as a shell says Ctrl+C");
    assert_eq!(asked(dir.path()).lines().count(), 1, "never joined again");
}

// What the window does with a spelling it can't read, pinned before
// any is read: one longer than any key's closes nothing, though its
// end would spell Ctrl+C, so the window is there still and Return
// joins again; and a Ctrl+C handed on as a key in the middle of one
// broken off is read for itself and closes the window.
#[test]
fn a_spelling_too_long_closes_nothing_and_ctrl_c_as_a_key_inside_one_closes() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    // Each of the two joins leaves the terminal handing keys over
    // as typed, so the Ctrl+C after the second comes as a key: one
    // that takes it for its signal's ends the window so too
    // (council 000066, F1), and proves nothing of a key read.
    let ends = "stty -isig -icanon -echo\necho \"join $tries ended\"\nexit 7";
    stand_ins_ending(dir.path(), 2, ends);
    let node = dir.path().join("work.sock");
    node_listing_harbour_work(&node);

    let mut window = Window::on(attaching(dir.path(), &node, &["--on", "skiff", "5e55"]));

    assert!(window.says(CLOSES), "the window stays: {:?}", window.said);
    window.press(&format!("\u{1b}[{}99;5u", "0".repeat(30)));
    window.press("\r");
    assert!(
        window.says("join 2 ended"),
        "it is there still, and Return joins it again: {:?}",
        window.said
    );
    assert!(
        window.says(CLOSES),
        "it stays again as that join ends: {:?}",
        window.said
    );
    assert!(
        window.hands_ctrl_c_on_as_a_key(),
        "the second join left the terminal handing Ctrl+C on as a key"
    );
    window.press("\u{1b}[99");
    window.press("\u{3}");
    assert_eq!(window.ends(), Some(130), "as a shell says Ctrl+C");
}

// The keeper's read of the change before this one: a spelling's
// modifiers count six keys held, Hyper and Meta the last two, and
// the window read four, so Ctrl+C with Hyper or with Meta held read
// as Ctrl+C alone and closed it. With either held it is another
// key, as with Shift, and closes nothing.
#[test]
fn ctrl_c_spelt_out_with_hyper_or_meta_held_closes_no_window_that_stays() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    stand_ins_failing(dir.path(), 1, "stty -isig -icanon -echo\nexit 7");
    let node = dir.path().join("work.sock");
    node_listing_harbour_work(&node);

    let mut window = Window::on(attaching(dir.path(), &node, &["--on", "skiff", "5e55"]));

    assert!(window.says(CLOSES), "the window stays: {:?}", window.said);
    // Control is 4, Hyper 16 and Meta 32, each said one more than held.
    window.press("\u{1b}[99;21u");
    window.press("\u{1b}[99;37u");
    window.press("\r");
    assert!(
        window.says("joined by --realm work attach 5e55"),
        "with either held it closes nothing, and Return joins again: {:?}",
        window.said
    );
    assert!(
        window.says(CLOSES),
        "it stays again as that join ends: {:?}",
        window.said
    );
    window.press("\u{3}");
    assert_eq!(window.ends(), Some(130), "as a shell says Ctrl+C");
    assert_eq!(
        asked(dir.path()).lines().count(),
        2,
        "joined once more, as Return was pressed once"
    );
}

// Council 000073 (F17): a join's program may leave the terminal
// answering a read only once several keys are typed, by a least
// count above one, and such a terminal says it has nothing to read
// until then: one Ctrl+C handed on as a key waited for two keys
// more, the window staying. The window reads each key as it comes.
#[test]
fn one_key_closes_a_window_that_stays_on_a_terminal_left_waiting_for_three() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    stand_ins_ending(
        dir.path(),
        1,
        "stty -isig -icanon -echo min 3 time 0\nexit 7",
    );
    let node = dir.path().join("work.sock");
    node_listing_harbour_work(&node);

    let mut window = Window::on(attaching(dir.path(), &node, &["--on", "skiff", "5e55"]));

    assert!(window.says(CLOSES), "the window stays: {:?}", window.said);
    window.press("\u{3}");

    assert_eq!(
        window.ends(),
        Some(130),
        "at the one key, as a shell says Ctrl+C: {:?}",
        window.said
    );
    assert_eq!(asked(dir.path()).lines().count(), 1, "never joined again");
}

// Council 000073 (F5 and F24): Ctrl+D at a terminal read by the line
// ends what is typed there, and the window closed with its join's
// code, a failure, as where its terminal had gone. But the person
// pressed it: closing the window was their own choice, as at
// Ctrl+C, and what started the window must not read a join lost.
#[test]
fn ctrl_d_at_a_window_that_stays_on_a_terminal_read_by_the_line_closes_it_as_ctrl_c_does() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    stand_ins_ending(dir.path(), 1, "exit 7");
    let node = dir.path().join("work.sock");
    node_listing_harbour_work(&node);

    let mut window = Window::on(attaching(dir.path(), &node, &["--on", "skiff", "5e55"]));

    assert!(window.says(CLOSES), "the window stays: {:?}", window.said);
    window.press("\u{4}");

    assert_eq!(
        window.ends(),
        Some(130),
        "the person's own close, whatever the join ended with: {:?}",
        window.said
    );
    assert_eq!(asked(dir.path()).lines().count(), 1, "never joined again");
}

// Joel's home, 9 December 2026 (the key read at main's 888th): a join
// whose SSH was killed leaves the terminal handing keys on as they
// are typed, and Ctrl+D pressed at the window that stayed there said
// nothing and closed nothing for twenty seconds, where the same key
// at a terminal read by the line closes it. A window whose join was
// killed is the one a person is left looking at, and Ctrl+D there is
// their own close as Ctrl+C is.
#[test]
fn ctrl_d_handed_on_as_a_key_closes_a_window_that_stays_as_ctrl_c_does() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    stand_ins_ending(dir.path(), 1, "stty -isig -icanon -echo\nexit 7");
    let node = dir.path().join("work.sock");
    node_listing_harbour_work(&node);

    let mut window = Window::on(attaching(dir.path(), &node, &["--on", "skiff", "5e55"]));

    assert!(window.says(CLOSES), "the window stays: {:?}", window.said);
    // Read by the character is what makes Ctrl+D a byte: our
    // council on this test (000084) found it asked of Ctrl+C alone.
    assert!(
        window.hands_ctrl_c_on_as_a_key() && window.reads_by_the_character(),
        "the join left the terminal handing keys on as they are typed"
    );
    window.press("\u{4}");

    assert_eq!(
        window.ends(),
        Some(130),
        "the person's own close, whatever the join ended with: {:?}",
        window.said
    );
    assert_eq!(asked(dir.path()).lines().count(), 1, "never joined again");
}

// The same where the join left the terminal spelling each key out:
// Ctrl+D then comes as no single byte, by either way of spelling.
#[test]
fn ctrl_d_spelt_out_by_either_keyboard_protocol_closes_a_window_that_stays() {
    for spelt in ["\u{1b}[100;5u", "\u{1b}[27;5;100~"] {
        let dir = tempfile::tempdir().expect("a temporary folder");
        stand_ins_ending(dir.path(), 1, "stty -isig -icanon -echo\nexit 7");
        let node = dir.path().join("work.sock");
        node_listing_harbour_work(&node);

        let mut window = Window::on(attaching(dir.path(), &node, &["--on", "skiff", "5e55"]));

        assert!(window.says(CLOSES), "the window stays: {:?}", window.said);
        window.press(spelt);

        assert_eq!(
            window.ends(),
            Some(130),
            "the person's own close at {spelt:?}: {:?}",
            window.said
        );
        assert_eq!(asked(dir.path()).lines().count(), 1, "never joined again");
    }
}

/// What a join that waits to be told to end says once it is told
/// ([`join_told_to_end`]), in the word [`told_to_end`] writes it.
const TOLD_TO_END: &str = "told to end";

/// The script of a join that leaves the terminal handing keys on as
/// bytes, says `typing` and then waits on the fifo `go` it makes,
/// says what it was told there and ends with 7. It is written here
/// alone, beside what tells it and what its tests read of it (our
/// council on these pins, 000089, F6).
fn join_told_to_end(go: &Path) -> String {
    format!(
        "stty -isig -icanon -echo\nmkfifo '{go}'\nprintf 'typing'\nread -r end < '{go}' && printf 'told to %s' \"$end\"\nexit 7",
        go = go.display()
    )
}

/// Tells the join that waits on the fifo `go` to end. The fifo is
/// opened to read as well, so the open waits on no join: one that is
/// gone leaves the test to fail at what the window says, not to hang
/// here (our council on these pins, 000086, F24). What it answers
/// keeps the fifo open until the join has read it, so it is held
/// until the join has said what it was told (000087, F1 and F7).
#[must_use = "dropped, the fifo closes before the join has read it"]
fn told_to_end(go: &Path) -> fs::File {
    let mut fifo = fs::OpenOptions::new()
        .read(true)
        .write(true)
        .open(go)
        .expect("the join's fifo opens");
    fifo.write_all(b"end\n").expect("the join is told to end");
    fifo
}

// Our council on Ctrl+D as a key (000084, F2 and F8): a window hears
// keys from the moment its join has ended, so Ctrl+D handed on as a
// key closes it in the two seconds before it says it stays, as
// Ctrl+C does there, and no test stood on it.
#[test]
fn ctrl_d_handed_on_as_a_key_before_a_window_says_it_stays_closes_it() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    stand_ins_ending(dir.path(), 1, "stty -isig -icanon -echo\nexit 7");
    let node = dir.path().join("work.sock");
    let asks = node_telling_of_asks(&node);

    let mut window = Window::on(attaching(dir.path(), &node, &["--on", "skiff", "5e55"]));

    asks.recv_timeout(PATIENCE)
        .expect("the window asks whether its session runs");
    assert!(
        window.reads_by_the_character(),
        "the join left the terminal handing Ctrl+D on as a byte"
    );
    window.press("\u{4}");

    assert_eq!(
        window.ends(),
        Some(130),
        "the person's own close, not staying: {:?}",
        window.said
    );
    assert!(
        !window.said.contains(CLOSES),
        "closed while it found out, it never said it stays: {:?}",
        window.said
    );
    assert_eq!(asked(dir.path()).lines().count(), 1, "never joined again");
}

// The same council (F2 and F8): a Ctrl+D typed at the join and never
// read by its program is dropped with all else typed there as the
// window comes to hear keys, as a Ctrl+C is, so it closes no window
// that then stays.
#[test]
fn ctrl_d_typed_at_a_join_that_never_read_it_closes_no_window_that_stays() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let go = dir.path().join("go");
    // The join waits to be told to end, so the key is typed at it.
    stand_ins_ending(dir.path(), 1, &join_told_to_end(&go));
    let node = dir.path().join("work.sock");
    node_listing_harbour_work(&node);

    let mut window = Window::on(attaching(dir.path(), &node, &["--on", "skiff", "5e55"]));

    assert!(window.says("typing"), "the join runs: {:?}", window.said);
    window.press("\u{4}");
    let _open = told_to_end(&go);

    // Read from what the window said before it stays, so a join
    // that went before it was told fails here at once and not after
    // the wait for words that never come (000089, F20).
    let before = window.said_before(CLOSES);
    assert!(
        (before.as_deref()).is_some_and(|before| before.contains(TOLD_TO_END)),
        "the join ran until it was told, past the key, and the window stays: {before:?}, {:?}",
        window.said
    );
    window.press("\u{4}");
    assert_eq!(window.ends(), Some(130), "the person's own close");
    assert_eq!(asked(dir.path()).lines().count(), 1, "never joined again");
}

// The same council (F22): the one test that pressed a lone control
// byte saying nothing went with the rule it held, Ctrl+D passed
// over. Another such byte, Ctrl+A, is still passed over: the window
// is there still, and Return joins again.
#[test]
fn a_control_byte_that_says_nothing_closes_no_window_that_stays() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    stand_ins_failing(dir.path(), 1, "stty -isig -icanon -echo\nexit 7");
    let node = dir.path().join("work.sock");
    node_listing_harbour_work(&node);

    let mut window = Window::on(attaching(dir.path(), &node, &["--on", "skiff", "5e55"]));

    assert!(window.says(CLOSES), "the window stays: {:?}", window.said);
    window.press("\u{1}");
    window.press("\r");
    assert!(
        window.says("joined by --realm work attach 5e55"),
        "it is there still, and Return joins it again: {:?}",
        window.said
    );
    assert!(
        window.says(CLOSES),
        "it stays again as that join ends: {:?}",
        window.said
    );
    window.press("\u{4}");
    assert_eq!(window.ends(), Some(130), "the person's own close");
}

/// Answers each ask at `socket` as a node listing Harbour work, held
/// on skiff as 5e55, does, but for a join's word of its window
/// ([`node_hearing_windows_of`]).
fn node_hearing_windows(socket: &Path) -> (mpsc::Receiver<String>, mpsc::Receiver<()>) {
    node_hearing_windows_of(
        socket,
        &serde_json::json!([{
            "id": "0e50",
            "address": "HARBOR",
            "machine": "skiff",
            "title": "Harbour work",
            "groups": [],
            "state": "idle",
            "held": "5e55",
            "at": "2026-11-16T10:00:00Z",
        }]),
    )
}

/// Answers each ask at `socket` as a node listing `sessions` does,
/// but for a join's word of its window: that is answered as heard
/// and kept, its line sent on the first channel this hands back, and
/// the second told once its connection closes.
fn node_hearing_windows_of(
    socket: &Path,
    sessions: &serde_json::Value,
) -> (mpsc::Receiver<String>, mpsc::Receiver<()>) {
    let listener = UnixListener::bind(socket).expect("the node's socket");
    let reply = listing(sessions);
    let (tell, heard) = mpsc::channel();
    let (tell_closed, closed) = mpsc::channel();
    std::thread::spawn(move || {
        for client in listener.incoming() {
            let Ok(client) = client else { return };
            let mut reading = BufReader::new(&client);
            let mut ask = String::new();
            let _ = reading.read_line(&mut ask);
            if !ask.starts_with(r#"{"Joined""#) {
                let _ = writeln!(&client, "{reply}");
                continue;
            }
            let _ = writeln!(&client, r#"{{"Ok":"Joined"}}"#);
            let _ = tell.send(ask.trim_end().to_owned());
            let (tell_closed, client) = (tell_closed.clone(), client.try_clone());
            std::thread::spawn(move || {
                let Ok(client) = client else { return };
                let mut rest = Vec::new();
                let _ = (&client).read_to_end(&mut rest);
                let _ = tell_closed.send(());
            });
        }
    });
    (heard, closed)
}

// KP0L6A's dafc194f, 9 December 2026: a portal showing a cloud room's
// cell sent the talk line to nobody, since nothing told the node here
// which window a join of a session elsewhere runs in.
#[test]
fn a_join_tells_the_node_here_its_window_for_as_long_as_it_joins() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let go = dir.path().join("go");
    let made = Command::new("mkfifo")
        .arg(&go)
        .status()
        .expect("mkfifo runs");
    assert!(made.success(), "the join's fifo is made");
    stand_ins_ending(
        dir.path(),
        1,
        &format!("read -r end < '{go}'\nexit 0", go = go.display()),
    );
    let node = dir.path().join("work.sock");
    let (heard, closed) = node_hearing_windows(&node);

    let mut attach = attaching(dir.path(), &node, &["--on", "skiff", "5e55"]);
    attach
        .env("KITTY_WINDOW_ID", "7")
        .env("KITTY_LISTEN_ON", "unix:@kitty-41")
        .env("MYCELIUM_APP_ID", "portal-1")
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    let mut joining = attach.spawn().expect("mycelium runs");

    let said = heard.recv_timeout(Duration::from_secs(30));
    let told = told_to_end(&go);
    let ended = joining.wait().expect("the join ends");
    drop(told);
    let said: serde_json::Value =
        serde_json::from_str(&said.expect("the join tells the node its window")).expect("JSON");
    assert_eq!(
        said,
        serde_json::json!({"Joined": {"on": "skiff", "held": "5e55", "window": {
            "terminal": "kitty", "id": "7", "within": "unix:@kitty-41", "app_id": "portal-1",
        }}}),
        "which machine and hold it joins, and the window its terminal says it is"
    );
    assert_eq!(ended.code(), Some(0), "the join ends as its try did");
    assert!(
        closed.recv_timeout(Duration::from_secs(30)).is_ok(),
        "the word goes as the join ends"
    );
}

/// A hold Harbour work stood in before skiff booted, and the hold it
/// stands in since.
const WAS: &str = "0e500e50";
const NOW: &str = "7bf12940";

/// Harbour work as a node lists it on `on` in the hold `held`, having
/// stood in [`WAS`] before, joined from a terminal here by `attach`.
fn harbour_work_back(on: &str, held: &str, attach: Option<&[&str]>) -> serde_json::Value {
    serde_json::json!({
        "id": "0e50",
        "address": "HARBOR",
        "machine": on,
        "title": "Harbour work",
        "groups": [],
        "state": "idle",
        "held": held,
        "held_before": [WAS],
        "at": "2026-11-16T10:00:00Z",
        "attach": attach,
    })
}

/// The words a node serves that join the hold `held` on `on` from a
/// terminal here by SSH to skiff.
fn served_by_ssh<'a>(on: &'a str, held: &'a str) -> Vec<&'a str> {
    let mut words = vec!["mycelium", "--realm", "work", "attach", "--on", on, held];
    words.extend(["--", "ssh", "-t", "--", "skiff", "mycelium"]);
    words.extend(["--realm", "work", "attach", held]);
    words
}

/// An `ssh` in `dir` that keeps the words it was given and runs those
/// past `-t -- MACHINE` as that machine would; and a `mycelium` there
/// that finds nothing held as [`WAS`], ending 1 as a join of a hold
/// that is gone does, and joins any other hold by saying so, saying
/// after it the line typed at it, and ending well.
fn stand_ins_holding_it_no_more(dir: &Path) {
    stand_ins_ending(dir, 0, "exit 255");
    program(
        dir,
        "mycelium",
        "case \"$*\" in\n\
         *0e500e50) echo 'mycelium: nothing is held as 0e500e50' >&2; exit 1;;\n\
         esac\n\
         echo \"joined by $*\"\n\
         read typed\n\
         echo \"heard $typed\"\n\
         exit 0\n",
    );
}

// A join by the id of a hold its session stands in no more ends its
// window with the join's code, and joins no other hold, wherever its
// node's listing is not one row alone, on the machine joined, saying
// words that join the hold that row stands in: two rows that say the
// hold, a row of another machine, though its words join a hold on
// the machine joined, a row that says no words, a row
// whose words join another hold, a row listed in the hold still
// beside the one that says it, and a row held as what no holder
// names a hold.
#[test]
fn a_window_on_a_hold_gone_ends_where_no_one_row_there_says_words_that_join_its_hold() {
    let second = serde_json::json!({
        "id": "0e51",
        "address": "HARBR2",
        "machine": "skiff",
        "title": "Harbour work too",
        "groups": [],
        "state": "idle",
        "held": "9c9c9c9c",
        "held_before": [WAS],
        "at": "2026-11-16T10:00:00Z",
        "attach": served_by_ssh("skiff", "9c9c9c9c"),
    });
    let listings = [
        serde_json::json!([
            harbour_work_back("skiff", NOW, Some(&served_by_ssh("skiff", NOW))),
            second
        ]),
        serde_json::json!([harbour_work_back(
            "tern",
            NOW,
            Some(&served_by_ssh("skiff", NOW))
        )]),
        serde_json::json!([harbour_work_back("skiff", NOW, None)]),
        serde_json::json!([harbour_work_back(
            "skiff",
            NOW,
            Some(&served_by_ssh("skiff", "9c9c9c9c"))
        )]),
        serde_json::json!([
            {
                "id": "0e4f",
                "address": "HARBR0",
                "machine": "skiff",
                "title": "Harbour work, ended",
                "groups": [],
                "state": "ended",
                "held": WAS,
                "at": "2026-11-16T10:00:00Z",
            },
            harbour_work_back("skiff", NOW, Some(&served_by_ssh("skiff", NOW)))
        ]),
        serde_json::json!([harbour_work_back(
            "skiff",
            "7b.f1",
            Some(&served_by_ssh("skiff", "7b.f1"))
        )]),
    ];
    for listed in listings {
        let dir = tempfile::tempdir().expect("a temporary folder");
        stand_ins_holding_it_no_more(dir.path());
        let node = dir.path().join("work.sock");
        node_listing(&node, &listed);

        let mut window = Window::on(attaching(dir.path(), &node, &["--on", "skiff", WAS]));

        assert_eq!(window.ends(), Some(1), "as its join ended: {listed}");
        assert!(
            window.said.contains("nothing is held as 0e500e50") && !window.said.contains("Joining"),
            "what the join said, and nothing of another hold: {:?}",
            window.said
        );
        assert_eq!(
            asked(dir.path()).lines().count(),
            1,
            "one try, of the hold it named: {listed}"
        );
    }
}

// Nobody at its terminal, a join by the id of a hold its session
// stands in no more ends with the join's code, whatever its node
// lists: it asks the node nothing of a session then, as ever.
#[test]
fn a_join_nobody_is_at_of_a_hold_gone_ends_with_its_code_whatever_its_node_lists() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    stand_ins_holding_it_no_more(dir.path());
    let node = dir.path().join("work.sock");
    node_listing(
        &node,
        &serde_json::json!([harbour_work_back(
            "skiff",
            NOW,
            Some(&served_by_ssh("skiff", NOW))
        )]),
    );

    let joined = attaching(dir.path(), &node, &["--on", "skiff", WAS])
        .output()
        .expect("mycelium runs");

    assert_eq!(joined.status.code(), Some(1), "as its join ended");
    let said = String::from_utf8_lossy(&joined.stderr);
    assert!(
        said.contains("nothing is held as 0e500e50") && !said.contains("Joining"),
        "what the join said, and nothing of another hold: {said}"
    );
    assert_eq!(asked(dir.path()).lines().count(), 1, "one try");
}

// Seen on a room on 11 December 2026: a join from another machine by
// the id of a hold a boot had ended said nothing is held as it and
// closed its window, though its session was back in another hold and
// its row said both. The join there runs as the provider's account,
// which that machine's node leads nowhere; this machine's node says
// the row, so the window is led on here: it says where, and joins
// the hold the session stands in by the words its node says join it.
/// What a window says as it is led on from [`WAS`] to [`NOW`] on
/// skiff, the session Harbour work.
const LED_ON: &str = "Joining 7bf12940 on skiff in place of 0e500e50: \"Harbour work\" stood in \
                      0e500e50 before, and this machine's node says it is held as 7bf12940 now.";

#[test]
fn a_window_on_a_hold_gone_joins_the_hold_its_node_says_its_session_stands_in_now() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    stand_ins_holding_it_no_more(dir.path());
    let node = dir.path().join("work.sock");
    node_listing(
        &node,
        &serde_json::json!([harbour_work_back(
            "skiff",
            NOW,
            Some(&served_by_ssh("skiff", NOW))
        )]),
    );

    let mut window = Window::on(attaching(dir.path(), &node, &["--on", "skiff", WAS]));

    assert!(
        window.says(LED_ON),
        "it says where it is led, by both ids: {:?}",
        window.said
    );
    assert!(
        window.says("joined by --realm work attach 7bf12940"),
        "and joins that hold: {:?}",
        window.said
    );
    // What is typed from then is that join's, whole: nothing of the
    // window that waited on a key reads the terminal still.
    window.press("aye aye\r");
    assert!(
        window.says("heard aye aye"),
        "the join is typed at whole: {:?}",
        window.said
    );
    assert_eq!(window.ends(), Some(0), "ending as that join did");
    let asked = asked(dir.path());
    assert_eq!(asked.lines().count(), 2, "one try of each hold: {asked}");
    assert!(
        asked
            .lines()
            .last()
            .is_some_and(|words| words.ends_with("-- skiff mycelium --realm work attach 7bf12940")),
        "the second by the words its node says: {asked}"
    );
}

// From the line that leads it on, it is the hold it was led to that
// the window joins, and asks its node of: where the join there
// fails, the session listed in that hold, the window stays as any
// does on a session still listed, and is led nowhere again.
#[test]
fn a_window_led_on_stays_on_the_hold_it_was_led_to_where_its_join_there_fails() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    stand_ins_holding_it_no_more(dir.path());
    program(
        dir.path(),
        "mycelium",
        "case \"$*\" in\n\
         *0e500e50) echo 'mycelium: nothing is held as 0e500e50' >&2; exit 1;;\n\
         esac\n\
         echo \"joined by $*\"\n\
         exit 9\n",
    );
    let node = dir.path().join("work.sock");
    node_listing(
        &node,
        &serde_json::json!([harbour_work_back(
            "skiff",
            NOW,
            Some(&served_by_ssh("skiff", NOW))
        )]),
    );

    let mut window = Window::on(attaching(dir.path(), &node, &["--on", "skiff", WAS]));

    let first = window
        .said_before("\"Harbour work\" is still listed on skiff, and its join ended with 9.")
        .unwrap_or_default();
    assert_eq!(
        first.matches(LED_ON).count(),
        1,
        "led on once, it stays on the session, listed in the hold it was led to: {first:?}, \
         then {:?}",
        window.said
    );
    window.press("\u{3}");
    assert_eq!(window.ends(), Some(130), "closed by its person");
    assert!(
        !window.said.contains(LED_ON),
        "and led nowhere again: {:?}",
        window.said
    );
    assert_eq!(asked(dir.path()).lines().count(), 2, "one try of each hold");
}

// The node here is told which window a join of a session elsewhere
// runs in, by the hold joined (9 December 2026). A window led on is
// in the hold it was led to from then, so its node is told that
// hold: told the old one still, a talk line for the session would
// find no window.
#[test]
fn a_window_led_on_tells_its_node_the_hold_it_was_led_to() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    stand_ins_holding_it_no_more(dir.path());
    let node = dir.path().join("work.sock");
    let (heard, _closed) = node_hearing_windows_of(
        &node,
        &serde_json::json!([harbour_work_back(
            "skiff",
            NOW,
            Some(&served_by_ssh("skiff", NOW))
        )]),
    );
    let mut attach = attaching(dir.path(), &node, &["--on", "skiff", WAS]);
    attach
        .env("KITTY_WINDOW_ID", "7")
        .env("KITTY_LISTEN_ON", "unix:@kitty-41")
        .env("MYCELIUM_APP_ID", "portal-1");

    let mut window = Window::on(attach);

    // The join it was led to waits for a line, so the window stands
    // until the node has heard of it.
    let told = loop {
        let told = heard
            .recv_timeout(Duration::from_secs(60))
            .expect("the node is told the hold it was led to");
        if told.contains(NOW) {
            break told;
        }
    };
    let told: serde_json::Value = serde_json::from_str(&told).expect("JSON");
    assert_eq!(
        told,
        serde_json::json!({"Joined": {"on": "skiff", "held": NOW, "window": {
            "terminal": "kitty", "id": "7", "within": "unix:@kitty-41", "app_id": "portal-1",
        }}}),
        "the same window, in the hold it joins now"
    );
    window.press("\r");
    assert_eq!(window.ends(), Some(0), "ending as that join did");
}
