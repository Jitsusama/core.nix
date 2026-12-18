//! What a node keeps of an arrangement a surface asks at its socket:
//! the arrangement, written with the node's own person and instant,
//! of an ask whose surface it proves, and nothing of any other, each
//! refused saying why. The kernel's folder of processes, the program
//! and what the machine declares are the stand-ins a sprout's surface
//! is proved against (`sprout_said::surface`). What it keeps of an
//! arrangement a link's end hands it is in `arrange_asked/heard.rs`,
//! and what it keeps of the realm's bearing, which is kept beside its
//! arrangements and told over the same links, in
//! `arrange_asked/bearing.rs`.

use super::sprout_said::surface::the_portals::{in_the_window, portal_asks};
use super::sprout_said::surface::{UNIT, grouped, skiff_proving};
use super::*;
use crate::node::arrangements::Arrangements;
use crate::record::arrangement::{Arrangement, Mode, State};
use crate::wire::{Arrange, Reply};

mod bearing;
mod heard;

/// What the person arranges with wren for `harbour/tide`, in `state`,
/// by a press, as an ask that says `surface` asks it.
fn said(state: &str, surface: &str) -> Value {
    json!({"host": "harbour.example", "author": "wren", "repository": "harbour/tide",
        "paths": ["docs", "src/net"], "mode": "show", "state": state, "by": "press",
        "surface": surface})
}

/// The ask `said` is, as the socket reads it.
fn arrange(said: Value) -> Arrange {
    serde_json::from_value(said).expect("an arrangement asked reads")
}

/// [`said`] at a launcher, standing, with `word` under `key`.
fn with(key: &str, word: Value) -> Arrange {
    let mut said = said("stands", "launcher");
    said[key] = word;
    arrange(said)
}

/// What `skiff` answers `asked`, waited on no longer than a case
/// waits for any answer.
async fn asked(skiff: &Shared<Memory>, asked: Arrange) -> Reply {
    tokio::time::timeout(PATIENCE, skiff.arrange_asked(asked))
        .await
        .expect("an arrangement is answered within the case's patience")
}

/// Each arrangement `skiff` lists: its record's fields, the
/// interface's own three taken off.
fn held(skiff: &Shared<Memory>) -> Vec<Arrangement> {
    let listed = daemon::Holds::records(skiff, "arrangement").expect("the node holds the kind");
    let read = listed.into_values().filter_map(|record| {
        let mut fields = record.value();
        let said = fields.as_object_mut()?;
        said.retain(|name, _| !["key", "kind", "heard"].contains(&name.as_str()));
        serde_json::from_value::<Arrangement>(fields).ok()
    });
    read.collect()
}

/// The arrangement `answer` says was kept.
fn kept(answer: Reply) -> Arrangement {
    match answer {
        Ok(Response::Arrangement(kept)) => *kept,
        other => panic!("wanted the arrangement as kept: {other:?}"),
    }
}

/// Why `answer` refused, where `skiff` kept nothing.
fn refused(skiff: &Shared<Memory>, answer: Reply) -> String {
    let why = answer.expect_err("wanted a refusal");
    let held = held(skiff);
    assert!(held.is_empty(), "one refused ({why}) was kept: {held:?}");
    why
}

/// Skiff under a new folder, everything a surface is proved by
/// standing, its asker judged `by`, its arrangements kept in that
/// folder's `arrangements-work.json`; the folder is kept with it.
fn proving(by: By) -> (Shared<Memory>, PathBuf, tempfile::TempDir) {
    let kept = tempfile::tempdir().expect("a temporary folder");
    let dir = fs::canonicalize(kept.path()).expect("its whole path");
    let mut skiff = skiff_proving(&dir, by);
    skiff.arrangements = Arc::new(Arrangements::beside(&dir.join("carries.jsonl"), "work"));
    (skiff, dir, kept)
}

// The press a surface makes: the node writes who arranges and when,
// the ask saying neither, and answers the arrangement as it keeps it,
// which a list of the kind then says.
#[tokio::test]
async fn an_arrangement_at_a_proved_surface_is_kept_and_answered_as_kept() {
    let (skiff, _, _dir) = proving(By::Person);
    let before = jiff::Timestamp::now();
    let answered = kept(asked(&skiff, arrange(said("stands", "launcher"))).await);
    assert_eq!(
        (answered.person.as_str(), answered.host.as_str()),
        ("person", "harbour.example"),
        "it is kept for the node's own person and the host as said"
    );
    assert_eq!(
        (answered.author.as_str(), answered.repository.as_str()),
        ("wren", "harbour/tide"),
        "it is kept for the author and the repository as said"
    );
    assert_eq!(answered.paths, ["docs", "src/net"], "narrowed as said");
    assert_eq!(
        (answered.mode, answered.state),
        (Mode::Show, State::Stands),
        "it says what was arranged"
    );
    assert_eq!(
        (answered.by.as_str(), answered.surface.as_str()),
        ("press", "launcher"),
        "it says how, and the surface proved"
    );
    assert!(
        answered.at >= before && answered.at <= jiff::Timestamp::now(),
        "it is stamped by the node's clock as it was asked: {}",
        answered.at
    );
    assert_eq!(held(&skiff), [answered], "it is held");
    let listed = daemon::Holds::records(&skiff, "arrangement").expect("the node holds the kind");
    let ids: Vec<&String> = listed.keys().collect();
    let key = json!(["person", "harbour.example", "wren", "harbour/tide"]);
    let id = format!("arrangement:{key}");
    assert_eq!(ids, [&id], "a list of the kind says it, by its key");
}

// A surface that lists the kind is told when to list it again by
// the kind's watch, and reads which of a record's fields may have
// changed from the kind's live fields: all an arrangement says but
// its person, which its key holds.
#[tokio::test]
async fn an_arrangement_kept_tells_its_kinds_watch_and_its_live_fields_are_all_but_its_person() {
    let (skiff, _, _dir) = proving(By::Person);
    let told = daemon::Holds::told(&skiff, "arrangement").expect("the node watches the kind");
    assert!(
        !told.has_changed().expect("the watch lives"),
        "the watch was told before anything was arranged"
    );
    let mut answered = kept(asked(&skiff, arrange(said("stands", "launcher"))).await);
    assert!(
        told.has_changed().expect("the watch lives"),
        "an arrangement kept told no watch of its kind"
    );
    answered.from = Some("kestrel".to_owned());
    let whole = serde_json::to_value(&answered).expect("it writes");
    let mut says: Vec<&str> = whole
        .as_object()
        .expect("an object")
        .keys()
        .map(String::as_str)
        .collect();
    says.retain(|field| *field != "person");
    says.sort_unstable();
    let kinds = daemon::Holds::kinds(&skiff);
    let mut live = kinds
        .get("arrangement")
        .cloned()
        .expect("the node says the kind");
    live.sort_unstable();
    assert_eq!(live, says, "the kind's live fields, against all one says");
}

// The person ends what they arranged by the same three names in any
// case: the ending takes the one held's place, stamped after it, and
// stands as a record.
#[tokio::test]
async fn an_ending_asked_takes_the_place_of_the_arrangement_held() {
    let (skiff, _, _dir) = proving(By::Person);
    let stood = kept(asked(&skiff, arrange(said("stands", "launcher"))).await);
    let mut ending = said("ended", "launcher");
    ending["repository"] = json!("Harbour/Tide");
    let ended = kept(asked(&skiff, arrange(ending)).await);
    assert!(
        ended.at > stood.at,
        "the ending is stamped {}, no later than the one it ends, {}",
        ended.at,
        stood.at
    );
    assert_eq!(held(&skiff), [ended], "the ending is what is held, alone");
}

// Any process of the account may say a surface's word. Said from
// another unit it proves nothing, and an arrangement is the person's
// say only where it is proved, so nothing is kept.
#[tokio::test]
async fn an_arrangement_from_a_surface_that_isnt_proved_is_refused_and_nothing_is_kept() {
    let (skiff, dir, _dir) = proving(By::Person);
    let found = "app.slice/app-kitty-2830.scope";
    grouped(
        &dir,
        &format!("/user.slice/user-1000.slice/user@1000.service/{found}"),
    );
    let answer = asked(&skiff, arrange(said("stands", "launcher"))).await;
    assert_eq!(
        refused(&skiff, answer),
        format!(
            "no arrangement is kept: the surface launcher isn't proved: its asker runs in the \
             unit {found}, not in {UNIT}, which this machine declares as proving its surfaces; \
             an arrangement is kept only of a press at a surface this node proves"
        )
    );
}

// An arrangement lets posts go out in the person's name, and the
// portal is proved by less than a surface's own program is. So the
// word `portal` is kept of no arrangement, as of no bid: said by
// the very program the machine declares as saying where the
// person's keys go, it is refused as any surface no unit proves.
#[tokio::test]
async fn an_arrangement_the_proved_portal_asks_is_not_kept_as_a_surfaces() {
    let (skiff, dir, _dir) = proving(By::Person);
    portal_asks(&dir);
    let answer = asked(&skiff, arrange(said("stands", "portal"))).await;
    assert_eq!(
        refused(&skiff, answer),
        format!(
            "no arrangement is kept: the surface portal isn't proved: {}; an arrangement \
             is kept only of a press at a surface this node proves",
            in_the_window()
        )
    );
}

// What is said for a surface in any other shape than its word is
// never said back, as a sprout's isn't.
#[tokio::test]
async fn an_arrangement_that_names_its_surface_in_no_word_is_refused_and_never_said_back() {
    let (skiff, _, _dir) = proving(By::Person);
    for surface in ["", "Launcher", "the launcher", &"a".repeat(33)] {
        let answer = asked(&skiff, arrange(said("stands", surface))).await;
        assert_eq!(
            refused(&skiff, answer),
            "no arrangement is kept: an arrangement names the surface that asks it in one word \
             of lowercase letters, 32 at most",
            "of a surface said as {surface:?}"
        );
    }
}

// An agent's process is never the person: one the kernel tells runs
// in an agents' unit is refused as any ask of the person's alone is,
// and one judged an agent's by another mark proves no surface.
#[tokio::test]
async fn an_agents_arrangement_is_refused_and_nothing_is_kept() {
    let (skiff, dir, _dir) = proving(By::Person);
    grouped(
        &dir,
        "/user.slice/user-1000.slice/user@1000.service/agents.slice/pi-host-7.service",
    );
    let answer = asked(&skiff, arrange(said("stands", "launcher"))).await;
    assert_eq!(
        refused(&skiff, answer),
        "this asks from pi-host-7.service, an agent's, so it can't arrange a post in their \
         name: only the person's own login does"
    );
    let (skiff, _, _dir) = proving(By::Agent(crate::declared::Kind::Fence));
    let answer = asked(&skiff, arrange(said("stands", "launcher"))).await;
    assert_eq!(
        refused(&skiff, answer),
        "no arrangement is kept: the surface launcher isn't proved: its asker is an agent's \
         process; an arrangement is kept only of a press at a surface this node proves"
    );
}

// Each name is part of the key and each path is what a post is held
// against, so one an arrangement doesn't hold is refused and never
// mended, the refusal naming the field, or the path by its place.
#[tokio::test]
async fn an_arrangement_the_record_cant_hold_is_refused_naming_its_field_or_its_paths_place() {
    let (skiff, _, _dir) = proving(By::Person);
    let names = "holds a letter no name on a host does; a name is ASCII letters that show";
    let top = "isn't said from its repository's top: a path is steps a slash parts, none of \
               them empty, `.` or `..` and none begun by `-` or `:`";
    let many: Vec<String> = (0..33).map(|nth| format!("src/{nth}")).collect();
    for (key, word, wrong) in [
        ("host", json!(""), "`host` is 1 to 100 letters".to_owned()),
        (
            "host",
            json!("harbour.example."),
            "`host` ends with a dot".to_owned(),
        ),
        ("host", json!("harbour example"), format!("`host` {names}")),
        ("author", json!("wr\u{e9}n"), format!("`author` {names}")),
        (
            "author",
            json!("w".repeat(101)),
            "`author` is 1 to 100 letters".to_owned(),
        ),
        (
            "repository",
            json!("harbour/tide\n"),
            format!("`repository` {names}"),
        ),
        (
            "repository",
            json!("t".repeat(201)),
            "`repository` is 1 to 200 letters".to_owned(),
        ),
        ("by", json!(""), "`by` is 1 to 64 letters".to_owned()),
        (
            "paths",
            json!(many),
            "`paths` are 32 at the most".to_owned(),
        ),
        (
            "paths",
            json!(["docs", ""]),
            "path 2 of `paths` is 1 to 300 letters".to_owned(),
        ),
        (
            "paths",
            json!(["docs", "src", "../oars"]),
            format!("path 3 of `paths` {top}"),
        ),
        (
            "paths",
            json!(["docs/"]),
            format!("path 1 of `paths` {top}"),
        ),
        ("paths", json!(["-rf"]), format!("path 1 of `paths` {top}")),
        (
            "paths",
            json!(["docs", "src/\u{200b}net"]),
            "path 2 of `paths` holds a letter that draws nothing".to_owned(),
        ),
    ] {
        let answer = asked(&skiff, with(key, word.clone())).await;
        let why = refused(&skiff, answer);
        assert_eq!(
            why,
            format!("no arrangement is kept: {wrong}"),
            "of {key} {word}"
        );
        assert!(why.chars().count() < 240, "a refusal runs long: {why}");
    }
}

// What root's list declares posts with no press, and the next list
// that drops its name ends it. A press that could say the list made
// it would be ended by a list that never named it, and anything that
// reaches a proved surface could lay what only root's file may.
#[tokio::test]
async fn no_ask_at_the_socket_makes_an_arrangement_that_says_roots_list_declared_it() {
    let (skiff, _, _dir) = proving(By::Person);
    let why = refused(&skiff, asked(&skiff, with("by", json!("declared"))).await);
    let here = &skiff.machine;
    assert_eq!(
        why,
        format!(
            "{here} keeps no arrangement: `by` says `declared`, which only root's list on \
             a machine makes; say what the person did, as `press`"
        ),
        "an ask that says the list made it"
    );
    assert!(why.chars().count() < 240, "a refusal runs long: {why}");
    let why = refused(&skiff, asked(&skiff, with("repository", json!("*"))).await);
    assert_eq!(
        why,
        format!(
            "{here} keeps no arrangement: `repository` says `*`, every repository, which \
             only root's list on a machine arranges; name the one repository"
        ),
        "an ask for every repository, which a press never arranges"
    );
    assert!(why.chars().count() < 240, "a refusal runs long: {why}");
}

// A disk that takes no write while he ends one: answered as kept, the
// ending would be lost with the node and the posts go again.
#[tokio::test]
async fn an_arrangement_the_nodes_file_cant_take_is_refused_and_the_one_it_held_stands() {
    let (skiff, dir, _dir) = proving(By::Person);
    let stood = kept(asked(&skiff, arrange(said("stands", "launcher"))).await);
    // A folder where the file is first written beside itself: the write fails.
    fs::create_dir(dir.join("arrangements-work.json.new")).expect("a folder in its way");
    let why = asked(&skiff, arrange(said("ended", "launcher")))
        .await
        .expect_err("an ending the file didn't take was answered as kept");
    assert!(
        why.starts_with(
            "no arrangement is kept: this node's file of arrangements couldn't be written ("
        ) && why.ends_with("), so what it held stands; ask again once it can be"),
        "the refusal doesn't say the file and what stands: {why}"
    );
    assert_eq!(
        held(&skiff),
        [stood],
        "the node lists an ending its next start won't read"
    );
}
