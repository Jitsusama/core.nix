//! How an armed node asks another landing in the same emptying, in
//! cases: that the sessions the program says stayed because the
//! machine left sent one landing its most on its own word are
//! asked onto the next, those and no others; which landing is the
//! next and how many are asked; what ends the emptying before a
//! further run; that an emptying which left such sessions is not
//! kept as emptied; and what a file that doesn't read, or an
//! earlier one that can't be taken away, makes of it.

use std::fs;
use std::path::Path;
use std::time::Duration;

use serde_json::{Value, json};

use super::acts::{line, may, osprey, skiff_that_made_osprey};
use super::empties::{emptied_with, kept_lines, looks, program};
use crate::balance::Act;
use crate::declared::Declared;
use crate::facts;
use crate::node::Shared;
use crate::node::stops_starts::Line;
use crate::node::stops_starts::empties::{Hands, With};
use crate::share::exchange::HELD_ON_ONE_WORD;
use crate::store::memory::Memory;

/// The file, in the program's state folder, of the sessions a run
/// left for another landing.
const LEFT: &str = "another-landing.tsv";

/// Skiff's node, which made osprey and cordons it to be emptied,
/// osprey saying now that it has no heavy run in hand and that it
/// takes skiff's node as the one that empties it.
fn skiff_cordoning_osprey(dir: &Path) -> Shared<Memory> {
    let said = facts::Machine {
        emptied_by: Some("skiff".to_owned()),
        declared: Some(Declared::default()),
        ..osprey(Some(0), 0, 0)
    };
    let skiff = skiff_that_made_osprey(dir, &said, "exit 0");
    skiff.demand.cordon("osprey", "cordoned at an earlier look");
    skiff
}

/// A look's line by skiff's node, the one to empty, whose watch
/// would empty osprey.
fn empties() -> Line {
    line(true, Act::Empty, Some("osprey"))
}

/// The row the program keeps of the session `address`, which stayed
/// on osprey since osprey's node refused its carry to `to` for the
/// count, in that node's words.
fn row(to: &str, address: &str) -> String {
    format!(
        "2026-12-18T09:00:00Z\tosprey\t{to}\t{address}\tQEST-20261116-42P0R4\tosprey has sent \
         {to} {HELD_ON_ONE_WORD} hyphae on its own word, its most to one machine, and \
         {address}'s is none of them, so it isn't carried: ask for another machine\n"
    )
}

/// Has the stand-in under `dir` leave `rows` as its file of what
/// stayed for another landing, where it is asked to land on `to`.
fn leaves(dir: &Path, to: &str, rows: &str) {
    fs::write(dir.join(format!("left.{to}")), rows).expect("the rows it is to leave");
}

/// A program under `dir` that keeps what it was asked, waits for
/// the file `go` there where it `waits`, leaves what [`leaves`]
/// laid for the landing it was asked, and ends well.
fn leaving(dir: &Path, waits: bool) -> With {
    let (go, left) = (dir.join("go"), dir.join("left."));
    let waits = if waits {
        format!("while [ ! -e '{}' ]; do sleep 0.05; done\n", go.display())
    } else {
        String::new()
    };
    let ends = format!(
        "for state; do :; done\n{waits}if [ -e '{left}'\"$4\" ]; then\n  mkdir -p \"$state\" && \
         cp '{left}'\"$4\" \"$state/{LEFT}\"\nfi\nexit 0",
        left = left.display()
    );
    program(dir, &ends)
}

/// What the program under `dir` was asked at each run, a word a
/// line, the first run first.
fn runs(dir: &Path) -> Vec<Vec<String>> {
    let mut runs: Vec<Vec<String>> = Vec::new();
    for word in emptied_with(dir).unwrap_or_default() {
        if word == "--from" {
            runs.push(Vec::new());
        }
        let run = runs.last_mut().expect("a run opens with the machine left");
        run.push(word);
    }
    runs
}

/// The machine each run of the program under `dir` was to land on.
fn landed_on(dir: &Path) -> Vec<String> {
    (runs(dir).iter())
        .map(|run| run.get(3).cloned().unwrap_or_default())
        .collect()
}

/// Waits, for a minute at the most, until the program under `dir`
/// was run at all.
async fn began(dir: &Path) {
    for _ in 0..6000 {
        if emptied_with(dir).is_some() {
            return;
        }
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
    panic!("wanted the program run inside a minute of the look that begins an emptying");
}

/// Waits, for a minute at the most, until the emptying of osprey
/// that `hands` holds ended and its end is the last line kept in
/// `folder`, answering every line kept there.
async fn ended(hands: &Hands, folder: &Path) -> Vec<Value> {
    for _ in 0..6000 {
        if !hands.emptying.asks("osprey") {
            let lines = kept_lines(folder);
            let last = lines.last();
            if last.is_some_and(|line| line.get("empty").is_some() && line.get("ended").is_some()) {
                return lines;
            }
        }
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
    panic!("wanted the emptying of osprey ended, and its end kept, inside a minute");
}

/// One look of `skiff`'s node, armed for osprey, whose reading names
/// `lands` to land on, its lines kept in `folder`.
async fn looks_with(skiff: &Shared<Memory>, lands: &[&str], hands: &mut Hands, folder: &Path) {
    let lands: Vec<String> = lands.iter().map(|&one| one.to_owned()).collect();
    skiff
        .acts_by(&empties(), &may(&["osprey"]), &lands, hands, folder)
        .await;
}

// The program ends well and says two sessions stayed, since osprey
// sent tern its most on its own word. The node asks the next
// landing in the same emptying, for those two and no other, each
// other word as at the first run; the day's file names each landing
// asked, and osprey waits for its stop only once the second run
// left none.
#[tokio::test]
async fn sessions_one_landing_took_no_more_of_are_asked_onto_the_next_in_the_same_emptying() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = skiff_cordoning_osprey(dir.path());
    let folder = looks(dir.path());
    let mut hands = Hands::default();
    let with = leaving(dir.path(), false);
    hands.how = Some(with.clone());
    let rows = [
        row("tern", "TERN01"),
        row("tern", "TERN02"),
        row("tern", "TERN01"),
    ]
    .concat();
    leaves(dir.path(), "tern", &rows);

    looks_with(&skiff, &["tern", "heron"], &mut hands, &folder).await;
    let lines = ended(&hands, &folder).await;

    let ran = runs(dir.path());
    assert_eq!(
        ran.len(),
        2,
        "wanted a run for tern and one for heron: {ran:?}"
    );
    assert_eq!(
        ran[0][..5],
        ["--from", "osprey", "--to", "tern", "--all"],
        "wanted the first run to ask every session onto tern: {ran:?}"
    );
    assert_eq!(
        ran[1][..8],
        [
            "--from", "osprey", "--to", "heron", "--only", "TERN01", "--only", "TERN02"
        ],
        "wanted the second run to ask onto heron the two that stayed, each once: {ran:?}"
    );
    assert_eq!(
        ran[1][8..],
        ran[0][5..],
        "wanted every other word of the second run as the first said it: {ran:?}"
    );
    let said: Vec<(&Value, &Value, &Value)> = (lines.iter())
        .map(|line| (&line["to"], &line["began"], &line["ended"]))
        .collect();
    assert_eq!(
        said.len(),
        4,
        "wanted a line as each run began and ended: {lines:?}"
    );
    assert_eq!(
        (said[0], said[2]),
        (
            (&json!("tern"), &json!(true), &Value::Null),
            (&json!("heron"), &json!(true), &Value::Null)
        ),
        "wanted each run's beginning kept with its landing: {lines:?}"
    );
    let left = &lines[1]["ended"]["left"];
    assert_eq!(
        (said[1].0, &left["sessions"], &left["next"], left.get("why")),
        (&json!("tern"), &json!(2), &json!("heron"), None),
        "wanted tern's run to end saying two sessions stayed and heron is asked next: {lines:?}"
    );
    assert!(
        (left["said"].as_str()).is_some_and(|said| said.contains("its most to one machine")),
        "wanted the refusal's words kept with tern's run: {lines:?}"
    );
    assert_eq!(
        (said[3].0, said[3].2),
        (&json!("heron"), &json!("emptied")),
        "wanted heron's run to end the emptying as emptied: {lines:?}"
    );
    assert!(
        hands.emptied.holds("osprey"),
        "wanted osprey to wait for its stop once the second run left none"
    );
    let told = crate::lines::said_holding("asks heron to take");
    let wanted = format!(
        "asks heron to take 2 sessions of osprey, which its look would empty: osprey refused \
         their carry to tern for how many hyphae it sent tern on its own word: osprey has sent \
         tern {HELD_ON_ONE_WORD} hyphae on its own word, its most to one machine, "
    );
    assert!(
        told.len() == 1 && told[0].starts_with(&wanted),
        "wanted the log told once who is asked next, for how many and why: {told:?}"
    );
}

// Every landing the look names takes no more. Each is asked once,
// osprey itself never, and an emptying that left sessions behind
// for the count is not kept as emptied: osprey waits for no stop,
// and the last line says how many stayed and why no other landing
// is asked.
#[tokio::test]
async fn an_emptying_that_ran_out_of_landings_is_not_kept_as_emptied() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = skiff_cordoning_osprey(dir.path());
    let folder = looks(dir.path());
    let mut hands = Hands::default();
    hands.how = Some(leaving(dir.path(), false));
    leaves(dir.path(), "tern", &row("tern", "TERN01"));
    leaves(dir.path(), "heron", &row("heron", "TERN01"));

    looks_with(&skiff, &["osprey", "tern", "heron"], &mut hands, &folder).await;
    let lines = ended(&hands, &folder).await;

    assert_eq!(
        landed_on(dir.path()),
        ["tern", "heron"],
        "wanted each landing asked once and osprey itself never"
    );
    let last = lines.last().expect("a line");
    let left = &last["ended"]["left"];
    assert_eq!(
        (&last["to"], &left["sessions"], left.get("next")),
        (&json!("heron"), &json!(1), None),
        "wanted the emptying to end on heron's run, one session left and none asked next: {last}"
    );
    assert_eq!(
        left["why"],
        json!("its latest look names no landing it hasn't asked"),
        "wanted the line to say why no other landing is asked: {last}"
    );
    assert!(
        !hands.emptied.holds("osprey"),
        "wanted an emptying that left a session behind not kept as emptied"
    );
    let told = crate::lines::said_holding("left osprey up");
    let wanted = "left osprey up, which its look would empty: 1 session stayed, osprey refusing \
                  their carry to heron for how many hyphae it sent heron on its own word, and no \
                  other landing is asked, since its latest look names no landing it hasn't \
                  asked: osprey has sent heron ";
    assert!(
        told.len() == 1 && told[0].starts_with(wanted),
        "wanted the log told once that osprey stays up, with how many and why: {told:?}"
    );
}

// The next landing is named from the latest look and not from the
// one that began the emptying: a landing that look names no more,
// as one over, cordoned or at work since, is passed by.
#[tokio::test]
async fn the_next_landing_is_the_first_the_latest_look_names() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = skiff_cordoning_osprey(dir.path());
    let folder = looks(dir.path());
    let mut hands = Hands::default();
    hands.how = Some(leaving(dir.path(), true));
    leaves(dir.path(), "tern", &row("tern", "TERN01"));

    looks_with(&skiff, &["tern", "heron", "kestrel"], &mut hands, &folder).await;
    began(dir.path()).await;
    looks_with(&skiff, &["tern", "kestrel"], &mut hands, &folder).await;
    fs::write(dir.path().join("go"), "").expect("the program goes on");
    ended(&hands, &folder).await;

    assert_eq!(
        landed_on(dir.path()),
        ["tern", "kestrel"],
        "wanted heron, which the latest look names no more, passed by for kestrel"
    );
}

// An emptying asks eight landings at the most, however many the
// look names.
#[tokio::test]
async fn an_emptying_asks_eight_landings_at_the_most() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = skiff_cordoning_osprey(dir.path());
    let folder = looks(dir.path());
    let mut hands = Hands::default();
    hands.how = Some(leaving(dir.path(), false));
    let names: Vec<String> = (0..10).map(|n| format!("tern{n}")).collect();
    for name in &names {
        leaves(dir.path(), name, &row(name, "TERN01"));
    }
    let lands: Vec<&str> = names.iter().map(String::as_str).collect();

    looks_with(&skiff, &lands, &mut hands, &folder).await;
    let lines = ended(&hands, &folder).await;

    assert_eq!(
        landed_on(dir.path()),
        names[..8],
        "wanted the first eight landings asked and no ninth"
    );
    let last = lines.last().expect("a line");
    assert_eq!(
        last["ended"]["left"]["why"],
        json!("it asked 8 landings, its most in one emptying"),
        "wanted the line to say the emptying asked its most: {last}"
    );
}

/// What comes between an emptying's first run and its end.
#[derive(Debug, Clone, Copy)]
enum Between {
    /// A look at which root's file names osprey no more, which
    /// lifts its cordon.
    Unnamed,
    /// A look at which root's file says no program that empties.
    NoProgram,
    /// A look at which root's file names another program.
    Another,
    /// A look at which the node is the one to empty no more.
    StandsDown,
    /// Osprey says it keeps copies of the hyphae skiff shares, so
    /// it is skiff's node's to empty no more.
    KeepsCopies,
    /// The node is armed no more.
    Unarmed,
}

// A further run is a new act, judged as the first was by what the
// latest look left: none begins once the machine's cordon is
// lifted, root's file says no program or another, the node is the
// one to empty no more, the machine is the node's to empty no
// more, or the node is armed no more. The run in flight runs on,
// the emptying ends there saying why, and osprey is not kept as
// emptied.
#[tokio::test]
async fn no_further_run_begins_where_the_latest_look_would_begin_none() {
    let stood_down = "its latest look would empty nothing with this program";
    for (between, why) in [
        (Between::Unnamed, "osprey is cordoned no longer"),
        (Between::NoProgram, stood_down),
        (Between::Another, stood_down),
        (Between::StandsDown, stood_down),
        (
            Between::KeepsCopies,
            "it keeps copies of the hyphae this machine shares",
        ),
        (Between::Unarmed, "this node is armed no more"),
    ] {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let skiff = skiff_cordoning_osprey(dir.path());
        let folder = looks(dir.path());
        let mut hands = Hands::default();
        let with = leaving(dir.path(), true);
        hands.how = Some(with.clone());
        leaves(dir.path(), "tern", &row("tern", "TERN01"));
        let lands = ["tern".to_owned(), "heron".to_owned()];

        looks_with(&skiff, &["tern", "heron"], &mut hands, &folder).await;
        began(dir.path()).await;
        let (mut armed, mut look) = (may(&["osprey"]), empties());
        match between {
            Between::Unnamed => armed = may(&["kestrel"]),
            Between::NoProgram => hands.how = None,
            Between::Another => {
                hands.how = Some(With {
                    program: dir.path().join("another-program"),
                    ..with
                });
            }
            Between::StandsDown => look = line(false, Act::Empty, Some("osprey")),
            Between::KeepsCopies | Between::Unarmed => {}
        }
        match between {
            Between::KeepsCopies => skiff.store.tell_copies(Some("osprey")),
            Between::Unarmed => skiff.acts_no_more(&hands),
            _ => {
                skiff
                    .acts_by(&look, &armed, &lands, &mut hands, &folder)
                    .await;
            }
        }
        fs::write(dir.path().join("go"), "").expect("the program goes on");
        let lines = ended(&hands, &folder).await;

        assert_eq!(
            landed_on(dir.path()),
            ["tern"],
            "wanted no run past tern's, {between:?} between"
        );
        let last = lines.last().expect("a line");
        assert_eq!(
            (&last["to"], &last["ended"]["left"]["why"]),
            (&json!("tern"), &json!(why)),
            "wanted the emptying to end on tern's run saying why, {between:?} between: {last}"
        );
        assert!(
            !hands.emptied.holds("osprey"),
            "wanted osprey not kept as emptied, {between:?} between"
        );
    }
}

// A file that doesn't read is no word of which sessions stayed: a
// row with too few parts, one that names no address, one of another
// landing, one of another machine and a file past what is read of
// it each end the emptying there, with no further run, and osprey
// is not kept as emptied.
#[tokio::test]
async fn a_file_that_does_not_read_ends_the_emptying_and_asks_no_other_landing() {
    let another_machine = row("tern", "TERN01").replace("\tosprey\t", "\tkestrel\t");
    for (rows, wrong) in [
        (
            "2026-12-18T09:00:00Z\tosprey\ttern\tTERN01\n".to_owned(),
            "a row of it doesn't read",
        ),
        (row("tern", "--all"), "a row of it names no address"),
        (row("tern", ""), "a row of it names no address"),
        (
            row("heron", "TERN01"),
            "a row of it names another machine or landing",
        ),
        (
            another_machine,
            "a row of it names another machine or landing",
        ),
        (
            row("tern", "TERN01").repeat(8000),
            "it holds more than is read of it",
        ),
    ] {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let skiff = skiff_cordoning_osprey(dir.path());
        let folder = looks(dir.path());
        let mut hands = Hands::default();
        hands.how = Some(leaving(dir.path(), false));
        leaves(dir.path(), "tern", &rows);

        looks_with(&skiff, &["tern", "heron"], &mut hands, &folder).await;
        let lines = ended(&hands, &folder).await;

        assert_eq!(
            landed_on(dir.path()),
            ["tern"],
            "wanted no further run on a file where {wrong}"
        );
        let last = lines.last().expect("a line");
        let unemptied = &last["ended"]["unemptied"];
        assert_eq!(
            (&unemptied["code"], &unemptied["said"]),
            (
                &json!(0),
                &json!(format!(
                    "what it left for another landing can't be read: {wrong}"
                ))
            ),
            "wanted the emptying to end unemptied, saying its file doesn't read: {last}"
        );
        assert!(
            !hands.emptied.holds("osprey"),
            "wanted osprey not kept as emptied on a file where {wrong}"
        );
    }
}

// What an earlier run left can't be taken away, as where a folder
// lies at the file's name: what a run left after it couldn't be
// told from the earlier run's, so the program isn't run at all, the
// emptying ends unemptied saying so, and osprey is not kept as
// emptied.
#[tokio::test]
async fn a_file_that_cannot_be_taken_away_ends_the_emptying_before_any_run() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = skiff_cordoning_osprey(dir.path());
    let folder = looks(dir.path());
    let mut hands = Hands::default();
    hands.how = Some(leaving(dir.path(), false));
    fs::create_dir_all(folder.join("empties").join(LEFT)).expect("a folder at the file's name");

    looks_with(&skiff, &["tern", "heron"], &mut hands, &folder).await;
    let lines = ended(&hands, &folder).await;

    assert_eq!(
        emptied_with(dir.path()),
        None,
        "wanted the program not run over a file that can't be taken away"
    );
    assert_eq!(
        lines.len(),
        1,
        "wanted the emptying's end kept and no run's beginning: {lines:?}"
    );
    let unemptied = &lines[0]["ended"]["unemptied"];
    let said = unemptied["said"].as_str().unwrap_or_default();
    assert!(
        unemptied["code"].is_null()
            && said
                .starts_with("what an earlier run left for another landing can't be taken away: "),
        "wanted the emptying to end unemptied, by no code of the program's, saying what it \
         couldn't take away: {lines:?}"
    );
    assert!(
        !hands.emptied.holds("osprey"),
        "wanted osprey not kept as emptied where the program never ran"
    );
}

// The refusal's words are a session's and a far node's, so a kept
// line holds no more of them than it holds of a program's last
// words.
#[tokio::test]
async fn a_kept_line_holds_no_more_of_the_refusal_than_of_a_programs_last_words() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = skiff_cordoning_osprey(dir.path());
    let folder = looks(dir.path());
    let mut hands = Hands::default();
    hands.how = Some(leaving(dir.path(), false));
    let long = row("tern", "TERN01").replace("its most to one", &"its most to one ".repeat(200));
    leaves(dir.path(), "tern", &long);

    looks_with(&skiff, &["tern"], &mut hands, &folder).await;
    let lines = ended(&hands, &folder).await;

    let last = lines.last().expect("a line");
    let said = last["ended"]["left"]["said"].as_str();
    assert!(
        said.is_some_and(|said| said.len() <= 1000 && said.starts_with("osprey has sent tern")),
        "wanted the refusal's first thousand bytes and no more: {last}"
    );
}

// A program that says no session stayed for another landing, as one
// from before the file does, empties in one run: every session is
// asked onto the first landing, no other landing is asked, and
// osprey waits for its stop.
#[tokio::test]
async fn a_program_that_leaves_no_file_empties_in_one_run() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = skiff_cordoning_osprey(dir.path());
    let folder = looks(dir.path());
    let mut hands = Hands::default();
    hands.how = Some(leaving(dir.path(), false));

    looks_with(&skiff, &["tern", "heron"], &mut hands, &folder).await;
    let lines = ended(&hands, &folder).await;

    let ran = runs(dir.path());
    assert_eq!(
        ran.len(),
        1,
        "wanted one run and no other landing asked: {ran:?}"
    );
    assert_eq!(
        ran[0][..5],
        ["--from", "osprey", "--to", "tern", "--all"],
        "wanted every session asked onto tern: {ran:?}"
    );
    let last = lines.last().expect("a line");
    assert_eq!(
        (&last["to"], &last["ended"]),
        (&json!("tern"), &json!("emptied")),
        "wanted the emptying to end on tern's run as emptied: {last}"
    );
    assert!(
        hands.emptied.holds("osprey"),
        "wanted osprey to wait for its stop"
    );
}

// A file an earlier run left is no word of this one: a run that
// leaves none empties the machine in one run, whatever lay in the
// program's state folder as it began.
#[tokio::test]
async fn a_file_an_earlier_run_left_is_no_word_of_this_one() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = skiff_cordoning_osprey(dir.path());
    let folder = looks(dir.path());
    let mut hands = Hands::default();
    hands.how = Some(leaving(dir.path(), false));
    let state = folder.join("empties");
    fs::create_dir_all(&state).expect("the program's state folder");
    fs::write(state.join(LEFT), row("tern", "TERN01")).expect("an earlier run's file");

    looks_with(&skiff, &["tern", "heron"], &mut hands, &folder).await;
    let lines = ended(&hands, &folder).await;

    assert_eq!(
        landed_on(dir.path()),
        ["tern"],
        "wanted no landing asked for a session only an earlier run's file names"
    );
    let last = lines.last().expect("a line");
    assert_eq!(
        last["ended"],
        json!("emptied"),
        "wanted the emptying to end as emptied: {last}"
    );
    assert!(
        hands.emptied.holds("osprey"),
        "wanted osprey to wait for its stop"
    );
}
