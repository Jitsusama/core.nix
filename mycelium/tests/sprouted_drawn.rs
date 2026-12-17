//! How `mycelium sprout` says its lines: through a pipe each after the
//! command's name, as every program that reads them has them, and at a
//! terminal, where a person reads them, where it started under the
//! done mark, what opens it parted under that with the line to type
//! alone on a line of its own, the line that said it was asking given
//! way, and every word kept in its order.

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

/// A terminal narrower than the line that opens the session.
const NARROW: u16 = 24;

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

/// The words of `lines`, in their order, but for the marks a terminal
/// draws and the brackets a pipe's line holds.
fn words_of<S: AsRef<str>>(lines: &[S]) -> Vec<String> {
    lines
        .iter()
        .flat_map(|line| line.as_ref().split_whitespace())
        .filter(|word| !matches!(*word, "\u{2713}" | "\u{2192}"))
        .map(|word| word.trim_matches(['(', ')']).to_owned())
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

#[test]
fn at_a_terminal_where_it_started_stands_under_the_done_mark() {
    let (home, rows) = asked_of(|rows| present_as(rows, Some("TEA001")));

    let (_, shown, sent) = at_a_terminal(home.path(), &rows, &[], WIDE);

    assert_eq!(
        shown.first().map(String::as_str),
        Some(format!("\u{2713} {}", started_in(&rows)).as_str()),
        "the first line it leaves: {sent}"
    );
}

#[test]
fn at_a_terminal_no_line_opens_with_the_commands_name() {
    let (home, _) = asked_of(|rows| present_as(rows, Some("TEA001")));
    // From a folder that is no repository, so it says on the way that
    // it begins with none.
    let notes = home.path().join("notes");

    let (_, shown, sent) = at_a_terminal(home.path(), &notes, &[], WIDE);

    let named: Vec<&String> = shown.iter().filter(|line| line.contains(NAMED)).collect();
    assert!(named.is_empty(), "{named:#?} of {sent}");
    let on_the_way = "  it names no place and was asked from no repository, so it begins with \
                      none, in a folder of its own";
    assert_eq!(
        shown.first().map(String::as_str),
        Some(on_the_way),
        "what it says on the way is two cells in, under no mark: {sent}"
    );
}

#[test]
fn what_opens_it_is_parted_under_where_it_started_the_line_to_type_alone() {
    let (home, rows) = asked_of(|rows| present_as(rows, Some("TEA001")));

    let (_, shown, sent) = at_a_terminal(home.path(), &rows, &[], WIDE);

    assert_eq!(
        shown[1..],
        [
            "  it is present as TEA001",
            "  open it with:",
            "    portal --realm work TEA001",
            "  inside a portal of that realm: :e TEA001",
        ],
        "{sent}"
    );
}

#[test]
fn what_joins_a_session_that_says_no_address_stands_alone_on_its_line() {
    let (home, rows) = asked_of(|rows| present_as(rows, None));

    let (_, shown, sent) = at_a_terminal(home.path(), &rows, &[], WIDE);

    assert_eq!(
        shown,
        [
            format!("\u{2713} {}", started_in(&rows)).as_str(),
            "  join it with:",
            "    mycelium --realm work attach 5e55",
            "  no address is said for it: the node that answered is from before a sprout's \
             answer says one, or lists more than one session in its hold",
            "  join it with the words above",
        ],
        "{sent}"
    );
}

#[test]
fn a_line_that_draws_other_than_it_was_written_is_no_line_to_type() {
    let (home, rows) = asked_of(|rows| {
        let mut answer = present_as(rows, None);
        answer["Ok"]["Started"]["attach"] = serde_json::json!(["mycelium", "attach", "5e  55"]);
        answer
    });

    let (_, shown, sent) = at_a_terminal(home.path(), &rows, &[], WIDE);

    assert_eq!(
        shown.get(1).map(String::as_str),
        Some("  join it with: mycelium attach 5e 55"),
        "two blanks draw as one, naming another thing, so it is set on no line of its own \
         as one to type and stays in its sentence: {sent}"
    );
}

#[test]
fn the_line_that_says_it_is_asking_gives_way_to_what_came_of_it() {
    let (home, rows) = asked_of(|rows| present_as(rows, Some("TEA001")));
    let (_, shown, sent) = at_a_terminal(home.path(), &rows, &[], WIDE);
    assert!(
        sent.contains(&format!("\u{2192} {ASKING}")),
        "it says it is asking, under the running mark: {sent}"
    );
    let left: Vec<&String> = shown.iter().filter(|line| line.contains(ASKING)).collect();
    assert!(left.is_empty(), "and the line gives way: {left:#?}");

    let (home, rows) = asked_of(|_| serde_json::json!({"Err": "the kettle is dry"}));
    let (_, shown, sent) = at_a_terminal(home.path(), &rows, &[], WIDE);
    assert_eq!(
        shown,
        ["\u{2715} the kettle is dry"],
        "a refusal stands alone, the asking line given way: {sent}"
    );
}

#[test]
fn every_word_a_pipe_reads_is_said_at_a_terminal_in_its_order() {
    for address in [Some("TEA001"), None] {
        let (home, rows) = asked_of(|rows| present_as(rows, address));
        let (_, piped) = worker_sprouts(home.path(), &rows, None, &[]);
        // Each line but the first, which a terminal shows only while
        // it waits, without the command's name.
        let piped: Vec<&str> = piped
            .lines()
            .skip(1)
            .map(|line| line.strip_prefix(NAMED).expect("a line after its name"))
            .collect();

        let (home, rows) = asked_of(|rows| present_as(rows, address));
        let (_, shown, sent) = at_a_terminal(home.path(), &rows, &[], WIDE);

        // The two homes differ, so the folder's own word is set aside.
        let but_the_folder = |words: Vec<String>| -> Vec<String> {
            words
                .into_iter()
                .filter(|word| !word.contains('/'))
                .map(|word| word.trim_end_matches(';').to_owned())
                .collect()
        };
        assert_eq!(
            but_the_folder(words_of(&shown)),
            but_the_folder(words_of(&piped)),
            "present as {address:?}: {sent}"
        );
    }
}

#[test]
fn at_a_narrow_terminal_its_words_wrap_under_their_own_and_the_line_to_type_is_whole() {
    let (home, rows) = asked_of(|rows| present_as(rows, Some("TEA001")));

    let (_, shown, sent) = at_a_terminal(home.path(), &rows, &[], NARROW);

    let to_type = "    portal --realm work TEA001";
    assert!(
        shown.iter().any(|line| line == to_type),
        "the line to type is whole, though wider than the terminal: {sent}"
    );
    let wider: Vec<&String> = shown
        .iter()
        .filter(|line| *line != to_type && line.chars().count() > usize::from(NARROW))
        .collect();
    assert!(wider.is_empty(), "no other line runs past it: {wider:#?}");
    assert!(
        shown[1..].iter().all(|line| line.starts_with("  ")),
        "each line after the first is two cells in: {sent}"
    );
    assert!(shown.len() > 5, "and its words wrap: {sent}");
}
