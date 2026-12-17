//! `mycelium receptors list`, run as its own process against a
//! stand-in node: the rows `mycelium cells` draws under its receptors
//! through a pipe, the lines it prints for them with `-o json`, a
//! table at a terminal, and one line where no receptor says how it
//! stands. What the group says typed with none of its commands is
//! `asked.rs`'s and `helped.rs`'s.

use std::io::{BufRead as _, BufReader, Write as _};
use std::os::unix::net::UnixListener;
use std::path::Path;
use std::process::{Command, Stdio};
use std::time::Duration;

use serde_json::Value;

mod terminal;

/// How long a list at a terminal is given to end.
const PATIENCE: Duration = Duration::from_secs(30);

/// The realm's one session and its machine.
const SESSION: &str = concat!(
    r#"{"key":"session:HERE01","id":"01a1d045-d581-7000-8000-00000000aaaa","address":"HERE01","#,
    r#""title":"Mend the harbour wall","state":"busy","machine":"skiff"}"#
);
const MACHINES: &str = r#"{"name":"skiff","state":"ready"}"#;

/// The realm's two receptors, as a node serves them: Slack's, reading,
/// with each count a node says of one, and GitHub's, off, with none.
const RECEPTORS: &str = concat!(
    r#"{"key":"receptor:slack","kind":"receptor","heard":1794694471264,"source":"slack","#,
    r#""realm":"work","state":"reading","since":"2026-11-14T21:00:00Z","#,
    r#""read_at":"2026-11-14T22:14:31.264Z","every":300,"pid":4242,"machine":"skiff","#,
    r#""counts":{"hour":2,"today":15,"addressed":1},"wanted":3,"sensed_by":4,"#,
    r#""fed":{"hour":1,"today":12}},"#,
    r#"{"key":"receptor:github","kind":"receptor","heard":1794694471264,"source":"github","#,
    r#""realm":"work","state":"off","since":"2026-11-14T21:00:00Z","every":300,"pid":4243,"#,
    r#""machine":"skiff"}"#
);

/// The rows `mycelium cells` draws under its receptors, of
/// [`RECEPTORS`], through a pipe.
const ROWS: [&str; 2] = [
    "  slack@skiff   reading · 2 this hour · 15 today, 1 to you · 3 units wanted · sensed by 4 \
     cells, fed them 1 this hour, 12 today",
    "  github@skiff  off",
];

/// The lines `mycelium cells -o json` prints for [`RECEPTORS`].
const LINES: [&str; 2] = [
    concat!(
        r#"{"kind":"cell","name":"slack@skiff","type":"receptor","title":"Slack","#,
        r#""machine":"skiff","since":"2026-11-14T21:00:00Z","state":"reading","#,
        r#""counts":{"hour":2,"today":15,"addressed":1},"wanted":3,"sensed_by":4,"#,
        r#""fed":{"hour":1,"today":12},"networks":["outside.slack"]}"#
    ),
    concat!(
        r#"{"kind":"cell","name":"github@skiff","type":"receptor","title":"GitHub","#,
        r#""machine":"skiff","since":"2026-11-14T21:00:00Z","state":"off","#,
        r#""networks":["outside.github"]}"#
    ),
];

/// What is said where no receptor says how it stands.
const NONE: &str = "no receptor says how it stands here\n";

/// What the stand-in answers `line` by the daemon interface, its
/// receptors being `receptors`: its hello, then the realm's session,
/// machine and receptors, and no record of any other kind.
fn answer(line: &str, receptors: &str) -> String {
    let asked: Value = serde_json::from_str(line).expect("a line of JSON is asked");
    let id = &asked["id"];
    if asked["ask"] == "hello" {
        return format!(
            r#"{{"id":{id},"version":1,"domain":"node","state":"answering","kinds":{{}}}}"#
        );
    }
    let records = [
        (r#""kind":"session""#, SESSION),
        (r#""kind":"machine""#, MACHINES),
        (r#""kind":"receptor""#, receptors),
    ]
    .into_iter()
    .find_map(|(kind, records)| line.contains(kind).then_some(records))
    .unwrap_or_default();
    format!(r#"{{"id":{id},"records":[{records}],"took":0}}"#)
}

/// A home whose realm's own socket a stand-in node answers at, with
/// `receptors`, for as long as the test runs.
fn realm_with(receptors: &'static str) -> tempfile::TempDir {
    let home = tempfile::tempdir_in("/tmp").expect("a short folder for a socket");
    let runtime = home.path().join("mycelium");
    std::fs::create_dir(&runtime).expect("the node's folder in the runtime folder");
    let listener = UnixListener::bind(runtime.join("work.sock")).expect("the stand-in's socket");
    std::thread::spawn(move || {
        for stream in listener.incoming() {
            let stream = stream.expect("a connection to the stand-in");
            let mut writing = stream.try_clone().expect("the socket clones");
            for line in BufReader::new(stream).lines() {
                let Ok(line) = line else { break };
                if writeln!(writing, "{}", answer(&line, receptors)).is_err() {
                    break;
                }
            }
        }
    });
    home
}

/// `mycelium --realm work` and `words`, asked as a person at the
/// machine whose node serves `home`'s realm, nothing inked.
fn asking(home: &Path, words: &[&str]) -> Command {
    let mut command = Command::new(env!("CARGO_BIN_EXE_mycelium"));
    command
        .args(["--realm", "work"])
        .args(words)
        .env("HOME", home)
        .env("XDG_RUNTIME_DIR", home)
        .env("XDG_STATE_HOME", home)
        .env("NO_COLOR", "1")
        .env_remove("AGENTS_RUNTIME_DIR")
        .env_remove("MYCELIUM_REALM")
        .env_remove("MYCELIUM_WORKER_SOCKET")
        .env_remove("COLUMNS")
        .stdin(Stdio::null());
    command
}

/// What `words` print into a pipe, asked of a realm with `receptors`,
/// how the command ended, and what it said beside.
fn piped(receptors: &'static str, words: &[&str]) -> (Option<i32>, String, String) {
    let home = realm_with(receptors);
    let ran = asking(home.path(), words).output().expect("mycelium runs");
    let text = |bytes: &[u8]| String::from_utf8_lossy(bytes).into_owned();
    (ran.status.code(), text(&ran.stdout), text(&ran.stderr))
}

/// The rows of `cells`' answer under its receptors' heading, as far
/// as the empty line that closes them.
fn under_receptors(cells: &str) -> Vec<&str> {
    let after = cells.lines().skip_while(|line| *line != "receptors");
    after.skip(1).take_while(|line| !line.is_empty()).collect()
}

/// The lines of `cells -o json`'s answer that are a receptor's.
fn receptors_of(cells: &str) -> Vec<&str> {
    let lines = cells.lines();
    lines
        .filter(|line| line.contains(r#""type":"receptor""#))
        .collect()
}

#[test]
fn the_cells_draw_each_receptor_under_their_heading_and_print_a_line_of_json_for_each() {
    let (code, cells, said) = piped(RECEPTORS, &["cells"]);
    assert_eq!(code, Some(0), "{said}");
    assert_eq!(under_receptors(&cells), ROWS, "{cells}");

    let (code, cells, said) = piped(RECEPTORS, &["cells", "-o", "json"]);
    assert_eq!(code, Some(0), "{said}");
    assert_eq!(receptors_of(&cells), LINES, "{cells}");
}

#[test]
fn the_list_is_the_rows_the_cells_draw_under_their_receptors() {
    for words in [&["receptors", "list"], &["receptor", "list"]] {
        let (code, listed, said) = piped(RECEPTORS, words);

        assert_eq!(code, Some(0), "{words:?} ends well: {said}");
        assert_eq!(
            listed,
            format!("{}\n{}\n", ROWS[0], ROWS[1]),
            "{words:?} prints those rows and no line more"
        );
    }
}

#[test]
fn asked_for_json_it_prints_the_lines_the_cells_print_for_their_receptors() {
    let of_the_cells = format!("{}\n{}\n", LINES[0], LINES[1]);
    for words in [
        &["receptors", "list", "-o", "json"][..],
        &["receptors", "list", "--json"],
    ] {
        let (code, listed, said) = piped(RECEPTORS, words);

        assert_eq!(code, Some(0), "{words:?} ends well: {said}");
        assert_eq!(listed, of_the_cells, "{words:?}, byte for byte");
    }
}

#[test]
fn where_no_receptor_says_how_it_stands_it_says_so_in_one_line() {
    let (code, listed, said) = piped("", &["receptors", "list"]);
    assert_eq!((code, listed.as_str()), (Some(0), NONE), "{said}");

    let (code, listed, said) = piped("", &["receptors", "list", "-o", "json"]);
    assert_eq!(
        (code, listed.as_str()),
        (Some(0), ""),
        "and to a program no line: {said}"
    );

    let home = realm_with("");
    let command = asking(home.path(), &["receptors", "list"]);
    let (code, shown) = terminal::ran(command, Some(100), PATIENCE);
    assert_eq!((code, shown.as_str()), (Some(0), NONE), "at a terminal too");
}

#[test]
fn at_a_terminal_the_receptors_are_a_table_each_count_under_its_words() {
    let home = realm_with(RECEPTORS);
    let command = asking(home.path(), &["receptors", "list"]);

    let (code, shown) = terminal::ran(command, Some(100), PATIENCE);

    assert_eq!(code, Some(0), "{shown}");
    assert_eq!(
        shown,
        "RECEPTOR      STATE    THIS HOUR  TODAY  TO YOU  WANTED  SENSED BY  FED THIS HOUR  FED TODAY\n\
         slack@skiff   reading          2     15       1       3          4              1         12\n\
         github@skiff  off\n"
    );
}

#[test]
fn at_a_narrow_terminal_what_it_fed_this_hour_goes_first() {
    let home = realm_with(RECEPTORS);
    let command = asking(home.path(), &["receptors", "list"]);

    let (code, shown) = terminal::ran(command, Some(80), PATIENCE);

    assert_eq!(code, Some(0), "{shown}");
    assert_eq!(
        shown.lines().next(),
        Some("RECEPTOR      STATE    THIS HOUR  TODAY  TO YOU  WANTED  SENSED BY  FED TODAY"),
        "{shown}"
    );
}
