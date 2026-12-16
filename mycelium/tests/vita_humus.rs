//! `mycelium vita` counting the realm's ends from the humus, the folder
//! each machine's necromass is kept in, a file a day for each machine
//! and a line for each session that ended: the sessions that ended in
//! the last day on every machine whose lines this one holds, by how
//! each ended in the mycelium's words, where the node's own ends are
//! one machine's and say only what became of a process.

use std::path::{Path, PathBuf};

use serde_json::{Value, json};

mod one_line;
mod socket_home;
mod vita_asked;
mod vita_node;

use one_line::line;
use socket_home::home;
use vita_asked::asked;
use vita_node::{Held, stand_in};

/// The instant `hours` hours and half an hour more before now, as a
/// necromass writes one, so an end falls the same side of the day's
/// edge however long a busy machine takes to ask the command.
fn ended(hours: i64) -> String {
    let ago = jiff::SignedDuration::from_secs(hours * 60 * 60 + 30 * 60);
    (jiff::Timestamp::now() - ago)
        .strftime("%Y-%m-%dT%H:%M:%S+00:00")
        .to_string()
}

/// The line a necromass is, of `session` ended `hours` ago, `how`.
fn left(session: &str, hours: i64, how: Option<&str>) -> String {
    let line = json!({
        "v": "3", "cell": "HARBOR", "session": session, "hypha": "QEST-20261214-HARBOR",
        "born": ended(hours + 5), "ended": ended(hours), "how": how,
        "end_reason": "quit", "learnt": [], "undone": [],
    });
    line.to_string()
}

/// Lays `lines` in the humus at `humus` as `machine`'s file of the day
/// `days` days ago.
fn laid(humus: &Path, machine: &str, days: i32, lines: &[String]) {
    let today = jiff::Timestamp::now()
        .to_zoned(jiff::tz::TimeZone::UTC)
        .date();
    let day = today.saturating_sub(jiff::Span::new().days(days));
    let folder = humus.join(machine);
    std::fs::create_dir_all(&folder).expect("a machine's folder of the humus");
    std::fs::write(folder.join(format!("{day}.jsonl")), lines.join("\n") + "\n")
        .expect("a day's file");
}

/// A humus of two machines' lines: on kestrel a session for each way
/// a necromass says one ended, one it says nothing of and one in a word
/// not known here, one that ended twice, one gone over a day and a line
/// that is none; on osprey one, filed under the day before.
fn a_humus(humus: &Path) {
    let kestrel = [
        left("0a01", 10, Some("lost")),
        left("0a01", 1, Some("septum")),
        left("0a02", 2, Some("landed")),
        left("0a03", 3, Some("ended by tending")),
        left("0a04", 4, Some("lost")),
        left("0a05", 5, None),
        left("0a06", 6, Some("autolysis")),
        left("0a07", 7, Some("dieback")),
        left("0a08", 8, Some("moulted")),
        left("0a09", 30, Some("septum")),
        "no line of a necromass".to_owned(),
    ];
    laid(humus, "kestrel", 0, &kestrel);
    laid(humus, "osprey", 1, &[left("0b01", 20, Some("septum"))]);
    std::fs::create_dir_all(humus.join("skiff")).expect("a machine that kept none");
    std::fs::write(humus.join("notes.txt"), "no machine's\n").expect("a file beside them");
}

/// A home, and the socket in it of a node that holds nothing, so what
/// a count of it says of ends is the humus's alone.
fn a_realm() -> (tempfile::TempDir, PathBuf) {
    let (home, socket) = home();
    stand_in(&socket, Held::new());
    (home, socket)
}

/// What `mycelium vita` and `words` printed, asked of the node at
/// `socket`, in a home whose state is `home`.
fn vita(home: &Path, socket: &Path, words: &[&str]) -> String {
    let ran = asked(home, socket, words).output().expect("mycelium runs");
    assert!(
        ran.status.success(),
        "a count is said whatever the node holds: {}",
        String::from_utf8_lossy(&ran.stderr)
    );
    String::from_utf8_lossy(&ran.stdout).into_owned()
}

#[test]
fn the_realms_ends_are_counted_from_the_humus_by_how_each_ended() {
    let (home, socket) = a_realm();
    a_humus(&home.path().join("humus"));
    let count = line(&vita(home.path(), &socket, &["-o", "json"]));
    assert_eq!(
        count["necromass"],
        json!({
            "at": count["at"], "unread": null, "hours": 24, "n": 9, "machines": 2,
            "septum": 2, "landed": 1, "autolysis": 1, "tended": 1, "lost": 1, "dieback": 1,
            "other": 1, "unsaid": 1, "lines_unread": 1,
        }),
        "each session once, by the last its lines say of it, within the day, on every \
         machine whose lines are held"
    );
}

#[test]
fn a_humus_named_is_read_in_place_of_the_one_beside_its_state() {
    let (home, socket) = a_realm();
    a_humus(&home.path().join("humus"));
    let elsewhere = home.path().join("elsewhere");
    laid(&elsewhere, "tern", 0, &[left("0c01", 1, Some("landed"))]);
    let named = elsewhere.to_str().expect("a path of plain words");
    let count = line(&vita(
        home.path(),
        &socket,
        &["--humus", named, "-o", "json"],
    ));
    assert_eq!(count["necromass"]["n"], 1, "the one named: {count}");
    assert_eq!(count["necromass"]["landed"], 1, "{count}");
}

#[test]
fn a_machine_that_keeps_no_humus_says_so_and_never_that_none_ended() {
    let (home, socket) = a_realm();
    let count = line(&vita(home.path(), &socket, &["-o", "json"]));
    let humus = home.path().join("humus");
    assert_eq!(
        count["necromass"],
        json!({
            "at": count["at"],
            "unread": format!("no humus is kept at {}", humus.display()),
            "hours": 24, "n": null, "machines": null,
            "septum": null, "landed": null, "autolysis": null, "tended": null, "lost": null,
            "dieback": null, "other": null, "unsaid": null, "lines_unread": null,
        }),
        "no number is said where none was read"
    );
    let drawn = vita(home.path(), &socket, &[]);
    let row = format!(
        "necromass  not read: no humus is kept at {}",
        humus.display()
    );
    assert!(
        drawn.lines().any(|line| line == row),
        "it says «{row}»:\n{drawn}"
    );
}

#[test]
fn a_person_reads_the_realms_ends_on_a_row_of_their_own() {
    let (home, socket) = a_realm();
    a_humus(&home.path().join("humus"));
    let drawn = vita(home.path(), &socket, &[]);
    let row = "necromass  9 ended in the last day on 2 machines · 2 septum · 1 landed · \
               1 autolysis · 1 ended by tending · 1 lost · 1 dieback · 1 otherwise · \
               1 not said · 1 line not read";
    assert!(
        drawn.lines().any(|line| line == row),
        "it says «{row}»:\n{drawn}"
    );
}

// A count a follower keeps is what a surface reads, so the realm's ends
// are in it as they are in one asked for by hand.
#[test]
fn a_follower_keeps_the_realms_ends_in_each_count() {
    let (home, socket) = a_realm();
    a_humus(&home.path().join("humus"));
    let mut follower = asked(home.path(), &socket, &["--follow", "-o", "json"])
        .stdout(std::process::Stdio::piped())
        .spawn()
        .expect("mycelium runs");
    let mut printed = String::new();
    let mut said = std::io::BufReader::new(follower.stdout.take().expect("what it prints"));
    std::io::BufRead::read_line(&mut said, &mut printed).expect("its first count");
    follower.kill().expect("the follower is stopped");
    follower.wait().expect("the follower ends");
    let count: Value = serde_json::from_str(&printed).expect("a count a line");
    assert_eq!(count["necromass"]["n"], 9, "{count}");
}
