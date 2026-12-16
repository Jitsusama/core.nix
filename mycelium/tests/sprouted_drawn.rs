//! How `mycelium sprout` says its lines: through a pipe each after the
//! command's name, as every program that reads them has them, at a
//! terminal too where JSON is asked for, and ending the same at a
//! terminal as through a pipe.

use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Duration;

mod sprout;
mod terminal;

use sprout::{always, checkout_on_tern, node_answering, worker_sprout, worker_sprouts};

/// How long a sprout at a terminal is given to end.
const PATIENCE: Duration = Duration::from_secs(30);

/// A terminal wider than any line here, wherever the tests' folders
/// stand.
const WIDE: u16 = 500;

/// What the command names itself by, ahead of each line through a pipe.
const NAMED: &str = "mycelium sprout: ";

/// What a sprout says before its node answers.
const ASKING: &str = "asking the node, which answers once a session of it is present";

/// What a terminal is told to clear the line it is on.
const CLEARED: &str = "\u{1b}[2K";

/// What a node answers a sprout whose session was present as
/// `address`, in a tree cut for `folder`, as a sprout from a checkout
/// is begun; or, told none, as one that says none.
fn present_as(folder: &Path, address: Option<&str>) -> serde_json::Value {
    let mut started = serde_json::json!({
        "machine": "tern",
        "held": "5e55",
        "folder": folder,
        "attach": ["mycelium", "--realm", "work", "attach", "5e55"],
        "tree": {"name": "make-tea", "zone": folder},
    });
    if let Some(address) = address {
        started["address"] = address.into();
    }
    serde_json::json!({"Ok": {"Started": started}})
}

/// What a sprout says of where the session [`present_as`] answers
/// started, the checkout being `rows`.
fn started_in(rows: &Path) -> String {
    let zone = rows.display();
    format!("started on tern in a tree make-tea cut for {zone}")
}

/// A home with a checkout in it and, at its realm's own socket, a
/// node that answers one ask with `answer` given the checkout.
fn asked_of(answer: impl FnOnce(&Path) -> serde_json::Value) -> (tempfile::TempDir, PathBuf) {
    let (home, rows) = checkout_on_tern();
    let sockets = home.path().join("r/mycelium");
    std::fs::create_dir_all(&sockets).expect("the folder a realm's socket stands in");
    let _asked = node_answering(&sockets.join("work.sock"), vec![always(answer(&rows))]);
    (home, rows)
}

/// `mycelium sprout` asked from `cwd` with `named`, nothing inked and
/// no width told it but its terminal's.
fn sprout(home: &Path, cwd: &Path, named: &[&str]) -> Command {
    let mut sprout = worker_sprout(home, cwd, None, named);
    sprout.env("NO_COLOR", "1").env_remove("COLUMNS");
    sprout
}

/// What a terminal `columns` wide shows once a sprout from `cwd` has
/// ended, line by line, how it ended, and all it was sent.
fn at_a_terminal(
    home: &Path,
    cwd: &Path,
    named: &[&str],
    columns: u16,
) -> (Option<i32>, Vec<String>, String) {
    let (code, sent) = terminal::ran(sprout(home, cwd, named), Some(columns), PATIENCE);
    (code, shown(&sent), sent)
}

/// The lines a terminal shows of what it was `sent`: of each line,
/// what was written since it was last cleared.
fn shown(sent: &str) -> Vec<String> {
    sent.lines()
        .map(|line| line.rsplit(CLEARED).next().unwrap_or(line).to_owned())
        .collect()
}

#[test]
fn through_a_pipe_a_sprout_says_each_line_after_its_name() {
    let (home, rows) = asked_of(|rows| present_as(rows, Some("TEA001")));

    let (ran, said) = worker_sprouts(home.path(), &rows, None, &[]);

    assert!(ran, "it started: {said}");
    assert_eq!(
        said.lines().collect::<Vec<_>>(),
        [
            format!("{NAMED}{ASKING}"),
            format!("{NAMED}{}", started_in(&rows)),
            format!(
                "{NAMED}it is present as TEA001; open it with: portal --realm work TEA001 \
                 (inside a portal of that realm: :e TEA001)"
            ),
        ],
        "its three lines, as a program reads them"
    );
}

#[test]
fn asked_for_json_at_a_terminal_a_sprout_says_its_lines_as_through_a_pipe() {
    let (home, rows) = asked_of(|rows| present_as(rows, Some("TEA001")));

    let (code, shown, sent) = at_a_terminal(home.path(), &rows, &["-o", "json"], WIDE);

    assert_eq!(code, Some(0), "it started: {sent}");
    assert_eq!(
        shown.first().map(String::as_str),
        Some(format!("{NAMED}{ASKING}").as_str()),
        "what it says on the way is said as a program reads it: {sent}"
    );
    let answer = shown.last().expect("its answer");
    let answer: serde_json::Value = serde_json::from_str(answer).expect("one line of JSON");
    assert_eq!(answer["Ok"]["Started"]["address"], "TEA001", "{sent}");
}

#[test]
fn a_sprout_at_a_terminal_ends_as_it_does_through_a_pipe() {
    let (home, rows) = asked_of(|rows| present_as(rows, Some("TEA001")));
    let (code, _, sent) = at_a_terminal(home.path(), &rows, &[], WIDE);
    assert_eq!(code, Some(0), "one that started: {sent}");

    let (home, rows) = asked_of(|_| serde_json::json!({"Err": "the kettle is dry"}));
    let (code, _, sent) = at_a_terminal(home.path(), &rows, &[], WIDE);
    assert_eq!(code, Some(1), "one its node refused: {sent}");
}
