//! `mycelium hyphae list`, and `mycelium hyphae` alone, which is the
//! same asked in fewer words, to each of its readers, run as its own
//! process against a stand-in node: a program, through a pipe or
//! asking for JSON by name, every quest the node holds, a row or the
//! page's one line, byte for byte; and a person at a terminal a table
//! set to its width, of the quests that haven't ended, the one
//! changed last at its end and the rest counted under it, each status
//! and priority in the word the hypha tool says for the record's.

use std::io::{BufRead as _, BufReader, Write as _};
use std::os::unix::net::{UnixListener, UnixStream};
use std::path::Path;
use std::process::{Command, Stdio};
use std::time::Duration;

mod socket_home;
mod terminal;

use socket_home::home;

/// How long a list at a terminal is given to end.
const PATIENCE: Duration = Duration::from_secs(30);

/// Five quests as a node's index holds them, in the order of their
/// ids: the first changed last of all, the second with no priority
/// and a title a terminal would follow, the third concluded, the
/// fourth retired, and the fifth blocked, under a title longer than a
/// terminal of 100 cells has room for.
const RECORDS: [&str; 5] = [
    concat!(
        r#"{"documents":[{"name":"README.md","size":38}],"heard":1796115600000,"#,
        r#""id":"QEST-20261101-KESTRL","key":"hypha:QEST-20261101-KESTRL","kind":"hypha","#,
        r#""parent":null,"priority":"driving","status":"active","#,
        r#""title":"Teach Kestrel to Hover"}"#
    ),
    concat!(
        r#"{"documents":[{"name":"README.md","size":80}],"heard":1795161600000,"#,
        r#""id":"QEST-20261105-OSPREY","key":"hypha:QEST-20261105-OSPREY","kind":"hypha","#,
        r#""parent":"QEST-20261101-KESTRL","priority":null,"status":"paused","#,
        r#""title":"Ospreys \u001b[2JDive"}"#
    ),
    concat!(
        r#"{"documents":[],"heard":1794477600000,"#,
        r#""id":"QEST-20261110-SKIFFS","key":"hypha:QEST-20261110-SKIFFS","kind":"hypha","#,
        r#""parent":null,"priority":"someday","status":"concluded","#,
        r#""title":"Skiffs Mended"}"#
    ),
    concat!(
        r#"{"documents":[],"heard":1794567600000,"#,
        r#""id":"QEST-20261112-TERNSS","key":"hypha:QEST-20261112-TERNSS","kind":"hypha","#,
        r#""parent":null,"priority":"queued","status":"retired","#,
        r#""title":"Count the Terns' Nests"}"#
    ),
    concat!(
        r#"{"documents":[],"heard":1795625100000,"#,
        r#""id":"QEST-20261114-HARBOR","key":"hypha:QEST-20261114-HARBOR","kind":"hypha","#,
        r#""parent":null,"priority":"bench","status":"blocked","#,
        r#""title":"Mend the Harbour Wall Before the Winter Storms Reach It and the Boats "#,
        r#"Are Hauled Out for the Year"}"#
    ),
];

/// The rows a pipe gets of [`RECORDS`]: every quest, in the order of
/// their ids, each word but the last as wide as the widest in its
/// column, and nothing above them.
const ROWS: &str = "\
QEST-20261101-KESTRL  active     driving  Teach Kestrel to Hover
QEST-20261105-OSPREY  paused     -        Ospreys \\u{1b}[2JDive
QEST-20261110-SKIFFS  concluded  someday  Skiffs Mended
QEST-20261112-TERNSS  retired    queued   Count the Terns' Nests
QEST-20261114-HARBOR  blocked    bench    Mend the Harbour Wall Before the Winter Storms Reach It \
and the Boats Are Hauled Out for the Year
";

/// What is said where the node lists no quest.
const NONE: &str = "The node lists no quest.\n";

/// The one line `-o json` prints of `records`: the page, its keys in
/// the order of their letters and each record as the node gave it.
fn page_of(records: &[&str]) -> String {
    format!("{{\"more\":0,\"records\":[{}]}}\n", records.join(","))
}

/// What a machine's node answers `line` by the daemon interface, its
/// quests being `records`: its hello, then its list of them, the
/// last first, as no order is promised of a node.
fn answer(line: &str, records: &[String]) -> String {
    let asked: serde_json::Value = serde_json::from_str(line).unwrap_or_default();
    let id = &asked["id"];
    if asked["ask"] == "hello" {
        let said = r#""version":1,"domain":"node","state":"answering","kinds":{}"#;
        return format!(r#"{{"id":{id},{said}}}"#);
    }
    let listed: Vec<&str> = records.iter().rev().map(String::as_str).collect();
    format!(r#"{{"id":{id},"records":[{}],"took":0}}"#, listed.join(","))
}

/// A home and a socket in it that answers each line asked of it as
/// `answer` does, for as long as the test runs.
fn stand_in(
    answer: impl Fn(&str) -> String + Send + 'static,
) -> (tempfile::TempDir, std::path::PathBuf) {
    let (home, socket) = home();
    let listener = UnixListener::bind(&socket).expect("the stand-in's socket");
    std::thread::spawn(move || {
        for stream in listener.incoming().map_while(Result::ok) {
            // An asker that hangs up before its answer ends the
            // answering of it, and the next is taken.
            let _ = answered(&stream, &answer);
        }
    });
    (home, socket)
}

/// Answers each line asked over `stream` as `answer` does, until its
/// asker hangs up.
fn answered(stream: &UnixStream, answer: &impl Fn(&str) -> String) -> std::io::Result<()> {
    let mut writing = stream.try_clone()?;
    for line in BufReader::new(stream).lines() {
        writeln!(writing, "{}", answer(&line?))?;
    }
    Ok(())
}

/// A home and the socket in it of a stand-in for a machine's node
/// that holds `records`.
fn node_with(records: &[&str]) -> (tempfile::TempDir, std::path::PathBuf) {
    let records: Vec<String> = records.iter().map(|record| (*record).to_owned()).collect();
    stand_in(move |line| answer(line, &records))
}

/// `mycelium hyphae` and `words` as a person types them, nothing
/// inked and each moment said in one zone, with no socket named yet.
fn typed(home: &Path, words: &[&str]) -> Command {
    let mut command = Command::new(env!("CARGO_BIN_EXE_mycelium"));
    command
        .args(["--realm", "work", "hyphae"])
        .args(words)
        .env("HOME", home)
        .env("XDG_RUNTIME_DIR", home)
        .env("XDG_STATE_HOME", home)
        .env("NO_COLOR", "1")
        .env("TZ", "UTC")
        .env_remove("AGENTS_RUNTIME_DIR")
        .env_remove("MYCELIUM_REALM")
        .env_remove("MYCELIUM_WORKER_SOCKET")
        .env_remove("COLUMNS")
        .stdin(Stdio::null());
    command
}

/// `mycelium hyphae` and `words`, asked of the node's socket at
/// `socket` by name as a person at its machine.
fn asking(home: &Path, socket: &Path, words: &[&str]) -> Command {
    let mut command = typed(home, words);
    command.arg("--socket").arg(socket);
    command
}

/// `mycelium hyphae` and `words`, asked as a session on a worker
/// machine told the worker socket at `socket` and held in its realm.
fn asking_a_worker(home: &Path, socket: &Path, words: &[&str]) -> Command {
    let mut command = typed(home, words);
    command
        .env("MYCELIUM_WORKER_SOCKET", socket)
        .env("MYCELIUM_REALM", "work");
    command
}

/// What `command` printed into a pipe, how it ended, and what it
/// said beside.
fn ran(mut command: Command) -> (Option<i32>, String, String) {
    let ran = command.output().expect("mycelium runs");
    let text = |bytes: &[u8]| String::from_utf8_lossy(bytes).into_owned();
    (ran.status.code(), text(&ran.stdout), text(&ran.stderr))
}

/// What `words` print into a pipe, asked of a node with `records`,
/// how the command ended, and what it said beside.
fn piped(records: &[&str], words: &[&str]) -> (Option<i32>, String, String) {
    let (home, socket) = node_with(records);
    ran(asking(home.path(), &socket, words))
}

/// What `words` show at a terminal `columns` wide, asked of a node
/// with `records`, and how the command ended.
fn at_a_terminal(records: &[&str], words: &[&str], columns: u16) -> (Option<i32>, String) {
    let (home, socket) = node_with(records);
    let command = asking(home.path(), &socket, words);
    terminal::ran(command, Some(columns), PATIENCE)
}

/// A home and the worker socket in it of a stand-in for a worker
/// machine's node: its page holds the first of [`RECORDS`] with three
/// more to come, and the second and third as it read them from tern.
fn worker() -> (tempfile::TempDir, std::path::PathBuf) {
    stand_in(|line| {
        if line != r#"{"Hyphae":{}}"# {
            return r#"{"Err":"it answers the first page of its quests alone"}"#.to_owned();
        }
        format!(
            concat!(
                r#"{{"Ok":{{"Hyphae":{{"records":[{}],"more":3,"elsewhere":["#,
                r#"{{"from":"tern","record":{}}},{{"from":"tern","record":{}}}]}}}}}}"#
            ),
            RECORDS[0], RECORDS[1], RECORDS[2]
        )
    })
}

/// What a pipe gets of [`worker`]'s page: its row, how many more and
/// how to ask on, and under their sentence the rows read elsewhere.
const WORKER_ROWS: &str = "\
QEST-20261101-KESTRL  active  driving  Teach Kestrel to Hover
3 more: mycelium hyphae list --after QEST-20261101-KESTRL
Read from other machines, each as it was last read:
tern  QEST-20261105-OSPREY  paused     -        Ospreys \\u{1b}[2JDive
tern  QEST-20261110-SKIFFS  concluded  someday  Skiffs Mended
";

#[test]
fn through_a_pipe_every_quest_is_a_row_in_the_order_of_its_id() {
    let (code, listed, said) = piped(&RECORDS, &["list"]);

    assert_eq!(code, Some(0), "{said}");
    assert_eq!(listed, ROWS, "every row, and no line more");
}

#[test]
fn asked_for_json_the_page_is_one_line_with_every_record_as_the_node_gave_it() {
    for words in [&["list", "-o", "json"][..], &["list", "--json"]] {
        let (code, listed, said) = piped(&RECORDS, words);

        assert_eq!(code, Some(0), "{words:?} ends well: {said}");
        assert_eq!(listed, page_of(&RECORDS), "{words:?}, byte for byte");
    }
}

#[test]
fn from_after_a_quest_a_pipe_gets_the_rows_and_the_line_of_those_after_it() {
    let after = ["list", "--after", "QEST-20261110-SKIFFS"];
    let (code, listed, said) = piped(&RECORDS, &after);
    assert_eq!(code, Some(0), "{said}");
    assert_eq!(
        listed,
        "QEST-20261112-TERNSS  retired  queued  Count the Terns' Nests\n\
         QEST-20261114-HARBOR  blocked  bench   Mend the Harbour Wall Before the Winter Storms \
         Reach It and the Boats Are Hauled Out for the Year\n"
    );

    let after = ["list", "--after", "QEST-20261110-SKIFFS", "-o", "json"];
    let (code, listed, said) = piped(&RECORDS, &after);
    assert_eq!(code, Some(0), "{said}");
    assert_eq!(listed, page_of(&RECORDS[3..]), "byte for byte");
}

#[test]
fn where_the_node_lists_no_quest_it_says_so_in_one_line() {
    let (code, listed, said) = piped(&[], &["list"]);
    assert_eq!((code, listed.as_str()), (Some(0), NONE), "{said}");

    let (code, listed, said) = piped(&[], &["list", "-o", "json"]);
    assert_eq!(
        (code, listed.as_str()),
        (Some(0), "{\"more\":0,\"records\":[]}\n"),
        "and to a program an empty page: {said}"
    );

    let (code, shown) = at_a_terminal(&[], &["list"], 100);
    assert_eq!((code, shown.as_str()), (Some(0), NONE), "at a terminal too");
}

#[test]
fn through_a_pipe_a_worker_machine_s_page_says_how_many_more_and_what_it_read_elsewhere() {
    let (home, socket) = worker();

    let (code, listed, said) = ran(asking_a_worker(home.path(), &socket, &["list"]));

    assert_eq!(code, Some(0), "{said}");
    assert_eq!(listed, WORKER_ROWS, "each line as it always was");
}

/// The quests of [`RECORDS`] that have ended.
const ENDED: [&str; 2] = [RECORDS[2], RECORDS[3]];

/// The closing line that counts those two.
const TWO_MORE: &str = "2 more autolysed or regressed: mycelium hyphae list --all\n";

/// The words said at a terminal for those a record keeps, as the
/// crate's copy of them holds them.
fn pairs() -> serde_json::Value {
    let copy = concat!(env!("CARGO_MANIFEST_DIR"), "/src/hyphae/said.json");
    let read = std::fs::read_to_string(copy).expect("the crate's copy of the pairs");
    serde_json::from_str(&read).expect("the pairs are JSON")
}

#[test]
fn at_a_terminal_the_quests_that_have_not_ended_are_a_table_the_one_changed_last_at_its_end() {
    let (code, shown) = at_a_terminal(&RECORDS, &["list"], 100);

    assert_eq!(code, Some(0), "{shown}");
    assert_eq!(
        shown,
        format!(
            "ID                    STATUS   PRIORITY    CHANGED  TITLE\n\
             QEST-20261105-OSPREY  paused   -            20 Nov  Ospreys \\u{{1b}}[2JDive\n\
             QEST-20261114-HARBOR  blocked  sclerotial   25 Nov  Mend the Harbour Wall Before the \
             Winter Storms…\n\
             QEST-20261101-KESTRL  growing  apical        1 Dec  Teach Kestrel to Hover\n\
             \n\
             {TWO_MORE}"
        )
    );
    let widest = shown.lines().map(|line| line.chars().count()).max();
    assert!(widest <= Some(100), "no line runs past the terminal's edge");
}

#[test]
fn as_a_terminal_narrows_when_it_changed_goes_first_then_its_priority_then_its_status() {
    for (columns, heads) in [
        (70, "ID                    STATUS   PRIORITY    TITLE"),
        (60, "ID                    STATUS   TITLE"),
        (50, "ID                    TITLE"),
    ] {
        let (code, shown) = at_a_terminal(&RECORDS, &["list"], columns);

        assert_eq!(code, Some(0), "{shown}");
        assert_eq!(shown.lines().next(), Some(heads), "at {columns}: {shown}");
        let widest = shown.lines().map(|line| line.chars().count()).max();
        assert!(
            widest <= Some(usize::from(columns)),
            "no line runs past the edge at {columns}: {shown}"
        );
        assert_eq!(
            shown
                .lines()
                .filter(|line| line.starts_with("QEST-"))
                .count(),
            3,
            "each quest that hasn't ended keeps its line at {columns}: {shown}"
        );
    }
}

#[test]
fn asked_for_all_a_terminal_lists_the_ended_too_and_counts_none() {
    let (code, shown) = at_a_terminal(&RECORDS, &["list", "--all"], 100);

    assert_eq!(code, Some(0), "{shown}");
    assert_eq!(
        shown,
        "ID                    STATUS     PRIORITY    CHANGED  TITLE\n\
         QEST-20261110-SKIFFS  autolysed  latent       12 Nov  Skiffs Mended\n\
         QEST-20261112-TERNSS  regressed  primordial   13 Nov  Count the Terns' Nests\n\
         QEST-20261105-OSPREY  paused     -            20 Nov  Ospreys \\u{1b}[2JDive\n\
         QEST-20261114-HARBOR  blocked    sclerotial   25 Nov  Mend the Harbour Wall Before the \
         Winter…\n\
         QEST-20261101-KESTRL  growing    apical        1 Dec  Teach Kestrel to Hover\n"
    );
}

#[test]
fn asked_for_all_a_pipe_and_json_get_what_they_get_without_it() {
    let (code, listed, said) = piped(&RECORDS, &["list", "--all"]);
    assert_eq!(code, Some(0), "{said}");
    assert_eq!(listed, ROWS, "a pipe got every row already");

    let (code, listed, said) = piped(&RECORDS, &["list", "--all", "-o", "json"]);
    assert_eq!(code, Some(0), "{said}");
    assert_eq!(listed, page_of(&RECORDS), "and JSON every record");
}

#[test]
fn where_every_quest_has_ended_a_terminal_says_how_many_and_how_to_list_them() {
    let (code, shown) = at_a_terminal(&ENDED, &["list"], 100);
    assert_eq!((code, shown.as_str()), (Some(0), TWO_MORE));

    let many: Vec<String> = (0..1001)
        .map(|at| {
            format!(r#"{{"documents":[],"heard":1794477600000,"id":"QEST-20261110-S{at:05}","#)
                + r#""kind":"hypha","parent":null,"priority":"someday","status":"concluded","#
                + r#""title":"Skiffs Mended"}"#
        })
        .collect();
    let many: Vec<&str> = many.iter().map(String::as_str).collect();
    let (code, shown) = at_a_terminal(&many, &["list"], 100);
    assert_eq!(
        (code, shown.as_str()),
        (
            Some(0),
            "1,001 more autolysed or regressed: mycelium hyphae list --all\n"
        ),
        "a count past 999 is parted by a comma"
    );
}

#[test]
fn a_quest_changed_today_says_the_hour_and_minute_it_changed() {
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .expect("a clock past 1970");
    let today = format!(
        concat!(
            r#"{{"documents":[],"heard":{},"id":"QEST-20261116-TODAYS","kind":"hypha","#,
            r#""parent":null,"priority":"driving","status":"active","title":"Row Out"}}"#
        ),
        now.as_millis()
    );
    let minutes = now.as_secs() / 60;
    let said = format!("{:02}:{:02}", minutes / 60 % 24, minutes % 60);

    let (code, shown) = at_a_terminal(&[RECORDS[0], &today], &["list"], 100);

    assert_eq!(code, Some(0), "{shown}");
    let last = shown.lines().last().unwrap_or_default();
    // Where the day turned between this reading of the clock and the
    // command's, the day's name stands before the time.
    assert!(
        last.starts_with("QEST-20261116-TODAYS  growing  apical ")
            && last.ends_with(&format!(" {said}  Row Out")),
        "the one changed last closes the list, said by its time, {said}: {shown}"
    );
}

#[test]
fn at_a_terminal_a_worker_machine_s_page_sets_what_it_read_elsewhere_in_a_table_of_its_own() {
    let (home, socket) = worker();
    let command = asking_a_worker(home.path(), &socket, &["list"]);

    let (code, shown) = terminal::ran(command, Some(100), PATIENCE);

    assert_eq!(code, Some(0), "{shown}");
    assert_eq!(
        shown,
        "ID                    STATUS   PRIORITY  CHANGED  TITLE\n\
         QEST-20261101-KESTRL  growing  apical      1 Dec  Teach Kestrel to Hover\n\
         \n\
         3 more: mycelium hyphae list --after QEST-20261101-KESTRL\n\
         \n\
         Read from other machines, each as it was last read:\n\
         MACHINE  ID                    STATUS  PRIORITY  CHANGED  TITLE\n\
         tern     QEST-20261105-OSPREY  paused  -          20 Nov  Ospreys \\u{1b}[2JDive\n\
         \n\
         1 more autolysed or regressed: mycelium hyphae list --all\n"
    );
}

#[test]
fn at_a_terminal_a_status_or_priority_with_no_other_word_is_said_as_the_record_wrote_it() {
    let odd = concat!(
        r#"{"documents":[],"heard":1796115600000,"id":"QEST-20261118-SKIFFS","kind":"hypha","#,
        r#""parent":null,"priority":"moored","status":"adrift","title":"Skiffs Adrift"}"#
    );

    let (code, shown) = at_a_terminal(&[odd], &["list"], 100);

    assert_eq!(code, Some(0), "{shown}");
    assert_eq!(
        shown,
        "ID                    STATUS  PRIORITY  CHANGED  TITLE\n\
         QEST-20261118-SKIFFS  adrift  moored      1 Dec  Skiffs Adrift\n"
    );
}

#[test]
fn the_words_said_at_a_terminal_are_the_pairs_the_hypha_tool_says() {
    assert_eq!(
        pairs(),
        serde_json::json!({
            "kind": {"quest": "hypha", "subquest": "ramus", "sidequest": "anastomosis"},
            "priority": {
                "driving": "apical",
                "active": "vegetative",
                "queued": "primordial",
                "bench": "sclerotial",
                "someday": "latent"
            },
            "status": {"active": "growing", "concluded": "autolysed", "retired": "regressed"},
            "stage": {
                "think": "foraging",
                "draft": "colonising",
                "build": "fruiting",
                "concluded": "sporulated",
                "retired": "aborted"
            }
        }),
        "every pair the hypha tool says by, and no other"
    );
}

#[test]
fn at_a_terminal_each_priority_and_status_is_said_by_its_pair() {
    let pairs = pairs();
    let said = |field: &str| {
        let each = pairs[field].as_object().expect("the field's pairs").clone();
        each.into_iter()
            .map(|(kept, said)| (kept, said.as_str().unwrap_or_default().to_owned()))
            .collect::<Vec<_>>()
    };
    for (kept, word) in said("priority") {
        let record = format!(
            concat!(
                r#"{{"documents":[],"heard":1796115600000,"id":"QEST-20261118-SKIFFS","#,
                r#""kind":"hypha","parent":null,"priority":"{}","status":"paused","#,
                r#""title":"Skiffs"}}"#
            ),
            kept
        );

        let (code, shown) = at_a_terminal(&[&record], &["list"], 100);

        assert_eq!(code, Some(0), "{shown}");
        let row = shown.lines().nth(1).unwrap_or_default();
        let words: Vec<&str> = row.split_whitespace().collect();
        assert_eq!(words.get(2), Some(&word.as_str()), "{kept}: {shown}");
        let (_, listed, _) = piped(&[&record], &["list"]);
        assert!(
            listed.contains(&format!("  {kept}  ")) && !listed.contains(&word),
            "and a pipe gets the record's word, {kept}: {listed}"
        );
    }
    for (kept, word) in said("status") {
        let record = format!(
            concat!(
                r#"{{"documents":[],"heard":1796115600000,"id":"QEST-20261118-SKIFFS","#,
                r#""kind":"hypha","parent":null,"priority":null,"status":"{}","#,
                r#""title":"Skiffs"}}"#
            ),
            kept
        );

        let (code, shown) = at_a_terminal(&[&record], &["list", "--all"], 100);

        assert_eq!(code, Some(0), "{shown}");
        let row = shown.lines().nth(1).unwrap_or_default();
        let words: Vec<&str> = row.split_whitespace().collect();
        assert_eq!(words.get(1), Some(&word.as_str()), "{kept}: {shown}");
        let (_, listed, _) = piped(&[&record], &["list"]);
        assert!(
            listed.contains(&format!("  {kept}  ")) && !listed.contains(&word),
            "and a pipe gets the record's word, {kept}: {listed}"
        );
    }
}

#[test]
fn the_list_s_help_says_what_a_terminal_leaves_out_and_that_a_pipe_gets_every_row() {
    let (home, socket) = node_with(&[]);

    let (code, helped, said) = ran(asking(home.path(), &socket, &["list", "--help"]));

    assert_eq!(code, Some(0), "{said}");
    let words = helped.split_whitespace().collect::<Vec<_>>().join(" ");
    assert!(words.contains("--all"), "it names the flag: {helped}");
    assert!(
        words.contains("a pipe gets every row"),
        "and says what a pipe gets: {helped}"
    );
}

#[test]
fn the_list_s_help_says_the_ended_in_the_pairs_words_and_whose_words_each_reader_gets() {
    let (home, socket) = node_with(&[]);
    let pairs = pairs();
    let kept = ["concluded", "retired"];
    let ended = kept.map(|kept| pairs["status"][kept].as_str());

    let (code, helped, said) = ran(asking(home.path(), &socket, &["list", "--help"]));

    assert_eq!(code, Some(0), "{said}");
    let words = helped.split_whitespace().collect::<Vec<_>>().join(" ");
    for said in ended {
        let said = said.expect("the status has its pair");
        assert!(
            words.matches(said).count() >= 2,
            "both what it lists and what --all adds say {said}: {helped}"
        );
    }
    for kept in kept {
        assert_eq!(
            words.matches(kept).count(),
            1,
            "and {kept} once, where a reader who knows it finds the new word: {helped}"
        );
    }
    assert!(
        words.contains("in the hypha tool's words")
            && words.contains(&format!("in the record's own words ({}).", kept.join(", "))),
        "and it says whose words a terminal and a pipe get: {helped}"
    );
}

#[test]
fn a_word_after_hyphae_that_names_no_command_is_refused_and_lists_nothing() {
    let (code, listed, said) = piped(&RECORDS, &["lst"]);

    assert_eq!(code, Some(64), "a word mistyped is misuse: {said}");
    assert_eq!(listed, "", "and nothing is listed in its place");
    assert!(said.contains("'lst'"), "it names the word: {said}");
}

#[test]
fn hyphae_alone_lists_to_a_pipe_and_as_json_what_list_does() {
    let (code, listed, said) = piped(&RECORDS, &[]);
    assert_eq!(code, Some(0), "{said}");
    assert_eq!(listed, ROWS, "every row, as `list` gives a pipe");

    for words in [&["-o", "json"][..], &["--json"]] {
        let (code, listed, said) = piped(&RECORDS, words);
        assert_eq!(code, Some(0), "{words:?} ends well: {said}");
        assert_eq!(listed, page_of(&RECORDS), "{words:?}, byte for byte");
    }

    let after = ["--after", "QEST-20261110-SKIFFS", "-o", "json"];
    let (code, listed, said) = piped(&RECORDS, &after);
    assert_eq!(code, Some(0), "{said}");
    assert_eq!(listed, page_of(&RECORDS[3..]), "and from after a quest");

    let (code, listed, said) = piped(&[], &[]);
    assert_eq!((code, listed.as_str()), (Some(0), NONE), "{said}");
}

#[test]
fn hyphae_alone_shows_a_terminal_the_table_list_does() {
    for words in [&[][..], &["--all"]] {
        let mut whole = vec!["list"];
        whole.extend(words);
        let (_, as_list) = at_a_terminal(&RECORDS, &whole, 100);

        let (code, shown) = at_a_terminal(&RECORDS, words, 100);

        assert_eq!(code, Some(0), "{shown}");
        assert!(
            shown.starts_with("ID  "),
            "a table under its heads: {shown}"
        );
        assert_eq!(shown, as_list, "hyphae {words:?} as hyphae list {words:?}");
    }
}

#[test]
fn the_help_of_hyphae_says_that_alone_it_lists_and_what_it_then_takes() {
    let (home, socket) = node_with(&[]);

    let (code, helped, said) = ran(asking(home.path(), &socket, &["--help"]));

    assert_eq!(code, Some(0), "{said}");
    let words = helped.split_whitespace().collect::<Vec<_>>().join(" ");
    assert!(
        words.contains("`list`, and `mycelium hyphae` alone, says each quest the node holds"),
        "it says the group alone lists: {helped}"
    );
    for flag in ["--after", "--all", "--output"] {
        assert!(words.contains(flag), "and that it takes {flag}: {helped}");
    }

    let (code, helped, said) = ran(asking(home.path(), &socket, &["list", "--help"]));
    assert_eq!(code, Some(0), "{said}");
    let words = helped.split_whitespace().collect::<Vec<_>>().join(" ");
    assert!(
        words.contains("As `mycelium hyphae` alone does"),
        "and `list` says the group alone is the same: {helped}"
    );
}
