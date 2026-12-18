//! A start's mark at the node's own socket: laid as the node begins
//! here a sprout it saw the person's own login ask, named by the sum
//! of the first words that start hands its session, bearing the
//! surface the node proved and whether the sprout said its words
//! were typed there; told to the first session whose proved pi asks
//! of it, and to that session again, and to no other asker. A
//! sprout says its words were typed there only from a session the
//! person signed in to at the machine's own screen and keys, or as
//! the program the node proves asks for the surface it names, in
//! words and for no cell.

use super::super::sprout_said::surface::the_portals::{PROVED, portal_asks};
use super::super::sprout_said::surface::{UNIT, grouped, handed, skiff_proving};
use super::steered::{PI, skiff_listening};
use super::*;

/// The control group of a session the person signed in to: the
/// scope the machine made for that login, outside the tree of the
/// manager that starts their services.
const LOGIN: &str = "/user.slice/user-1000.slice/session-3.scope";

/// The control group of the manager that starts the person's
/// services, which each unit of theirs runs below.
const MANAGED: &str = "/user.slice/user-1000.slice/user@1000.service";

/// What the machine keeps of a session the person signed in to at
/// its own screen and keys, among what else it keeps of one.
const AT_ITS_KEYS: &str = "# kept by the machine\nUID=1000\nREMOTE=0\nTYPE=wayland\n\
                           ORIGINAL_TYPE=wayland\nCLASS=user\nTTY=tty1\nVTNR=1\n";

/// Has the stand-in machine under `dir` keep `says` of the session
/// [`LOGIN`] is the scope of, in place of anything it kept before.
fn kept_of_the_login(dir: &Path, says: &str) {
    let kept = dir.join("run").join("systemd").join("sessions");
    fs::create_dir_all(&kept).expect("the folder of what it keeps of sessions");
    fs::write(kept.join("3"), says).expect("what it keeps of the session");
}

/// The file the stand-in kernel under `dir` tells the control group
/// of `skiff`'s asker in.
fn group_told(skiff: &Shared<Memory>, dir: &Path) -> PathBuf {
    let asker = skiff.client.expect("the kit names its asker");
    dir.join("proc").join(asker.to_string()).join("cgroup")
}

/// The session on skiff that the pi [`PI`] is proved to own.
pub(super) const SESSION: &str = "s-here";

/// The variable a start hands its session's first words in.
const FIRST: &str = "QUEST_WORKFLOW_FIRST_TEXT=";

/// A sprout that says a cell asks it and a word of the person too.
const WITH_THE_PERSONS: &str = "a sprout that says a cell asks it says nothing of the person, \
                                and this one says what they typed or that they are behind it, \
                                so nothing was started: leave those out, or leave the asker \
                                out where the person asks";

/// A sprout of a link alone that says its words were typed.
const TYPED_A_LINK: &str = "`typed_here` says the person typed a sprout's words where it was \
                            asked, and this sprout is of a link alone, which is no words of \
                            theirs, so nothing was started: leave `typed_here` out";

/// A sprout that says its words were typed, asked by a process
/// nothing can be read of.
const TYPED_UNREAD: &str = "`typed_here` says the person typed a sprout's words where it was \
                            asked, which only the person's own login says, and the node \
                            can't see that login ask this one, so nothing was started: leave \
                            `typed_here` out";

/// An agent's sprout that says its words were typed.
const TYPED_AN_AGENTS: &str = "`typed_here` says the person typed a sprout's words where it was \
                               asked, which only the person's own login says, and an agent \
                               asks this one, so nothing was started: leave `typed_here` out";

/// The person's sprout of new work on skiff, begun in `dir`'s
/// harbour, as the line a client writes says it, saying `more` too.
pub(super) fn sprout_saying(dir: &Path, more: &Value) -> Value {
    let mut asked = serde_json::to_value(sprout_on_skiff(dir)).expect("a sprout is JSON");
    for (key, said) in more.as_object().into_iter().flatten() {
        asked[key] = said.clone();
    }
    asked
}

/// What `skiff` answers the sprout `asked`, read as a node of this
/// build reads the line, once it has waited a moment for a session
/// of it.
pub(super) async fn sprouted(skiff: &Shared<Memory>, asked: Value) -> Value {
    let asked = serde_json::from_value::<Sprout>(asked);
    let asked = asked.expect("wanted a sprout this node reads");
    let answer = skiff.sprouted_within(asked, Duration::from_millis(20));
    let answer = tokio::time::timeout(PATIENCE, answer).await;
    serde_json::to_value(answer.expect("a sprout is answered")).expect("an answer is JSON")
}

/// Begins on `skiff`, by a holder under `dir` that runs for real,
/// the person's sprout of new work saying `more` too, and answers
/// the sum of the first words its start handed its session, with
/// what lets its hold go. A session of it is never present.
pub(super) async fn begun(skiff: &Shared<Memory>, dir: &Path, more: Value) -> (String, LetGo) {
    let asked = serde_json::from_value::<Sprout>(sprout_saying(dir, &more));
    let asked = asked.expect("wanted a sprout this node reads");
    let (given, let_go) = handed(skiff, dir, asked).await;
    // The next start's holder writes its own.
    fs::remove_file(dir.join("given")).expect("what its holder was given is cleared");
    let first = given.iter().find_map(|word| word.strip_prefix(FIRST));
    let first = first.unwrap_or_else(|| panic!("wanted its first words handed it: {given:?}"));
    (sum_of(first.as_bytes()), let_go)
}

/// The ask of the start whose first words have the sum `sha`, by the
/// pi of `session`.
pub(super) fn was_started(session: &str, sha: &str) -> Value {
    json!({"WasStarted": {"session": session, "sha": sha}})
}

/// `skiff` as it answers [`PI`], the pi that owns [`SESSION`].
pub(super) fn its_pi(skiff: &Shared<Memory>) -> Shared<Memory> {
    asked_by(skiff, PI, Some(started_at(PI)))
}

/// A second session on skiff, and the pi proved to own it.
pub(super) const WHARFS: (&str, i32) = ("s-wharf", P7101);

/// Has `skiff`, under `dir`, hold the session [`WHARFS`] too,
/// listening there as WHARF1, its pi proved as [`PI`] is of its
/// own, and answers `skiff` as that pi asks it.
pub(super) fn wharfs_pi(skiff: &Shared<Memory>, dir: &Path) -> Shared<Memory> {
    let (session, pid) = WHARFS;
    let socket = dir.join("node.sock");
    let mut presence = listening(session, &["WHARF1"]);
    presence["owner"] = json!({"pid": pid, "startTicks": started_at(pid)});
    skiff.store.start_here(session, presence, true);
    skiff.read_sessions();
    pi_runs(&socket, pid, UNFENCED);
    holds_log(&socket, pid, session);
    asked_by(skiff, pid, Some(started_at(pid)))
}

// A start's first words say who sprouted it, and any process of the
// account starts a pi handed words that say the person did. So the
// node marks the starts it began itself for an asker it saw was the
// person's own login, and the session asks whether its first words
// are such a start's: by their sum, which no other words share. It
// is told to one session, the first whose pi asks, and to that
// session again, since its pi begins again and asks anew; so a
// second session handed the same words is vouched by no mark of the
// first. A miss and a refusal bind nothing, and only a pi the node
// proves owns the session it asks for is told.
#[tokio::test]
async fn a_starts_mark_is_told_to_the_first_session_whose_proved_pi_asks_and_to_no_second() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let dir = fs::canonicalize(dir.path()).expect("its whole path");
    let skiff = skiff_listening(&dir);
    let before = now_ms();
    let (sha, _held) = begun(&skiff, &dir, json!({"surface": "launcher"})).await;
    let after = now_ms();
    // The process that asked the sprout owns no session here.
    let asker = skiff.client.expect("the kit names its asker");
    let not_its_pi = words::naming(words::NOT_ITS_PI_STARTED, asker, SESSION);
    let answer = said(&skiff, &was_started(SESSION, &sha)).await;
    refused_as(&answer, &not_its_pi, "a process that owns no session here");
    let pi = its_pi(&skiff);
    let anothers = words::naming(words::NOT_ITS_PI_STARTED, PI, "s-quay");
    let answer = said(&pi, &was_started("s-quay", &sha)).await;
    refused_as(
        &answer,
        &anothers,
        "a pi asking for a session it doesn't own",
    );
    assert_eq!(
        said(&pi, &was_started(SESSION, &sum_of(b"other words"))).await,
        none_of("WasStarted"),
        "wanted none of other words"
    );
    let answer = said(&pi, &was_started(SESSION, &sha)).await;
    let at = answer.pointer("/Ok/WasStarted/at").and_then(Value::as_i64);
    let at = at.unwrap_or_else(|| panic!("wanted the start's mark, saying when: {answer}"));
    assert!(
        (before..=after).contains(&at),
        "wanted it marked between {before} and {after}, on the node's clock: {at}"
    );
    assert_eq!(
        answer,
        json!({"Ok": {"WasStarted": {"surface": "launcher", "at": at, "typed": false}}}),
        "wanted the mark whole, after two refusals and a miss that bound nothing"
    );
    let wharfs = wharfs_pi(&skiff, &dir);
    assert_eq!(
        said(&wharfs, &was_started(WHARFS.0, &sha)).await,
        none_of("WasStarted"),
        "wanted a second session handed the same words told nothing"
    );
    assert_eq!(
        said(&pi, &was_started(SESSION, &sha)).await,
        answer,
        "wanted the session it was told to told again, as a pi of it begun again asks"
    );
}

// Which surface asked is the node's to prove, and whether the words
// were typed at it is said by the sprout: the mark says so only of
// a sprout that said it, asked from the person's own login. Two
// starts of the same words keep a mark each, the older told first,
// each to the first session that asks of it, so neither session is
// told the other's.
#[tokio::test]
async fn a_sprout_that_says_its_words_were_typed_there_is_marked_typed_beside_one_that_didnt() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let dir = fs::canonicalize(dir.path()).expect("its whole path");
    let skiff = skiff_listening(&dir);
    let (sha, _held) = begun(&skiff, &dir, json!({"surface": "launcher"})).await;
    // The second is asked from a session the person signed in to.
    grouped(&dir, LOGIN);
    kept_of_the_login(&dir, AT_ITS_KEYS);
    let typed = json!({"typed_here": true});
    let (again, _held_too) = begun(&skiff, &dir, typed).await;
    assert_eq!(sha, again, "wanted the same words handed both starts");
    let (pi, wharfs) = (its_pi(&skiff), wharfs_pi(&skiff, &dir));
    let mut told = Vec::new();
    for (asker, session) in [(&pi, SESSION), (&wharfs, WHARFS.0), (&pi, SESSION)] {
        let answer = said(asker, &was_started(session, &sha)).await;
        told.push(answer.pointer("/Ok/WasStarted/typed").cloned());
    }
    assert_eq!(
        told,
        [Some(json!(false)), Some(json!(true)), Some(json!(false))],
        "wanted the older start's mark, then the typed one's, then the first's own again"
    );
}

// A sprout the node starts for any other asker is begun as the
// person's by who vouched its socket, and bears no mark: here one
// the kernel's stand-in tells nothing of, which the node can't see
// as the person's login.
#[tokio::test]
async fn a_start_the_node_did_not_see_the_persons_login_ask_bears_no_mark() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let dir = fs::canonicalize(dir.path()).expect("its whole path");
    let skiff = skiff_listening(&dir);
    let unread = asked_by(&skiff, crate::stand_in::pid(7654), None);
    let (sha, _held) = begun(&unread, &dir, json!({})).await;
    assert_eq!(
        said(&its_pi(&skiff), &was_started(SESSION, &sha)).await,
        none_of("WasStarted"),
        "wanted no mark of a start no login of the person's was seen to ask"
    );
}

// The mark is laid before the start is asked, so a session that is
// quick to ask finds it, and taken back where nothing began here:
// a sprout for tern, which no link reaches, hands no session its
// words, and its mark would vouch the next pi handed them.
#[tokio::test]
async fn a_sprout_that_begins_nothing_here_keeps_no_mark() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let dir = fs::canonicalize(dir.path()).expect("its whole path");
    let skiff = skiff_listening(&dir);
    let for_tern = sprout_saying(&dir, &json!({"on": "tern", "surface": "launcher"}));
    let answer = sprouted(&skiff, for_tern).await;
    assert!(
        answer.get("Ok").is_none(),
        "wanted nothing begun for a machine no link reaches: {answer}"
    );
    let (sha, _held) = begun(&skiff, &dir, json!({})).await;
    let (pi, wharfs) = (its_pi(&skiff), wharfs_pi(&skiff, &dir));
    let mut told = Vec::new();
    for (asker, session) in [(&pi, SESSION), (&wharfs, WHARFS.0)] {
        let answer = said(asker, &was_started(session, &sha)).await;
        told.push(answer.pointer("/Ok/WasStarted/surface").cloned());
    }
    assert_eq!(
        told,
        [Some(Value::Null), None],
        "wanted the one mark of the start that began, of no surface, and none of the other"
    );
}

// A pi asks of its own session's start, so an asker the kernel
// names no process for is told nothing, in words that end on a way;
// and an ask of another shape is refused in the page's words, never
// in a parser's, which would read as a node from before the word.
#[tokio::test]
async fn a_starts_mark_is_told_to_no_asker_unnamed_and_asked_for_in_no_other_shape() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let dir = fs::canonicalize(dir.path()).expect("its whole path");
    let skiff = skiff_listening(&dir);
    let sha = sum_of(b"make tea");
    let mut unnamed = skiff.clone();
    (unnamed.client, unnamed.client_started) = (None, None);
    let answer = said(&unnamed, &was_started(SESSION, &sha)).await;
    refused_as(&answer, words::UNNAMED_STARTED, "an asker unnamed");
    let wrong = [
        (
            json!({"WasStarted": {"session": SESSION}}),
            words::WAS_STARTED_ALL,
        ),
        (json!({"WasStarted": sha}), words::WAS_STARTED_ALL),
        (was_started("", &sha), words::SESSION),
        (was_started(&"s".repeat(257), &sha), words::SESSION),
        (was_started(SESSION, "tea"), words::SHA),
        (was_started(SESSION, &sha.to_ascii_uppercase()), words::SHA),
    ];
    let pi = its_pi(&skiff);
    for (ask, why) in wrong {
        let answer = said(&pi, &ask).await;
        refused_as(&answer, why, &ask.to_string());
    }
}

// That the words were typed is the person's to say of words, at a
// surface of theirs: a cell's sprout says nothing of the person, a
// link alone is no words of theirs, and an asker the node can't see
// as their login is taken at no such word. Each is refused whole,
// and starts nothing.
#[tokio::test]
async fn a_sprout_says_its_words_were_typed_only_as_the_persons_login_and_of_words() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let dir = fs::canonicalize(dir.path()).expect("its whole path");
    let skiff = skiff_listening(&dir);
    let unread = asked_by(&skiff, crate::stand_in::pid(7654), None);
    let a_cells = json!({"typed_here": true, "asker": "HARBOR"});
    let a_link = json!({"typed_here": true, "words": ["https://forge.example/rows/pull/7"]});
    let refused = [
        (&skiff, a_cells, WITH_THE_PERSONS),
        (&skiff, a_link, TYPED_A_LINK),
        (&unread, json!({"typed_here": true}), TYPED_UNREAD),
    ];
    for (asked_of, more, why) in refused {
        let answer = sprouted(asked_of, sprout_saying(&dir, &more)).await;
        let said = answer.pointer("/Refused/why").or_else(|| answer.get("Err"));
        assert_eq!(
            said,
            Some(&json!(why)),
            "wanted a sprout saying {more} refused so: {answer}"
        );
        assert!(
            why.len() < 240 && why.rsplit_once(": ").is_some(),
            "wanted one line under 240 characters that ends on a way: {why}"
        );
    }
    assert!(
        !dir.join("given").exists(),
        "wanted no holder started for a sprout refused"
    );
}

// The person's own login is told by a process's forebears and its
// unit, and a process of the account can arrange both: it writes a
// unit the manager of their services then starts as one declared.
// So that the words were typed is taken only of an asker in the
// scope the machine made for a session the person signed in to,
// which no process of the account puts itself in: of no service of
// theirs, the one that proves their surfaces among them where the
// sprout names no surface, of no scope below their manager, where
// their windows run, and of no group the node can't read. Each is
// refused whole and starts nothing, in the words an unseen login
// is refused in.
#[tokio::test]
async fn a_sprout_says_its_words_were_typed_only_from_the_scope_of_a_session_signed_in_to() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let dir = fs::canonicalize(dir.path()).expect("its whole path");
    let skiff = skiff_listening(&dir);
    kept_of_the_login(&dir, AT_ITS_KEYS);
    // Kept beside it under a name no login's id is, as the machine
    // keeps more there than its records.
    let beside = dir
        .join("run")
        .join("systemd")
        .join("sessions")
        .join("3.ref");
    fs::write(beside, AT_ITS_KEYS).expect("what it keeps beside the session");
    let managed = MANAGED;
    let groups = [
        format!("{managed}/{UNIT}"),
        format!("{managed}/app.slice/app-niri-kitty-3069957.scope"),
        format!("{managed}/app.slice/kitty-3069957-0.scope"),
        format!("{managed}/session.slice/niri.service"),
        format!("{managed}/init.scope"),
        format!("{managed}/agents.slice/mycelium-run-a-kxqzt.scope"),
        format!("{managed}/app.slice/session-3.scope"),
        format!("{LOGIN}/held"),
        "/user.slice/user-1000.slice".to_owned(),
        "/user.slice/session-3.scope".to_owned(),
        "/user.slice/user-1000.slice/session-.scope".to_owned(),
        "/user.slice/user-1000.slice/session-3.ref.scope".to_owned(),
        "/user.slice/user-joel.slice/session-3.scope".to_owned(),
        "/system.slice/sshd.service".to_owned(),
        "/".to_owned(),
    ];
    let typed = sprout_saying(&dir, &json!({"typed_here": true}));
    let refused = |answer: &Value, of: &str| {
        let said = answer.pointer("/Refused/why").or_else(|| answer.get("Err"));
        assert_eq!(
            said,
            Some(&json!(TYPED_UNREAD)),
            "wanted a sprout that says its words were typed refused of an asker {of}: {answer}"
        );
    };
    for group in groups {
        grouped(&dir, &group);
        let answer = sprouted(&skiff, typed.clone()).await;
        refused(&answer, &format!("in {group:?}"));
    }
    let told = group_told(&skiff, &dir);
    let of_two_trees = [
        format!("1:name=systemd:{LOGIN}\n"),
        format!("0::{LOGIN}\n1:name=systemd:{managed}/{UNIT}\n"),
    ];
    for groups in of_two_trees {
        fs::write(&told, &groups).expect("its groups are written");
        let answer = sprouted(&skiff, typed.clone()).await;
        refused(&answer, &format!("told in {groups:?}"));
    }
    fs::remove_file(&told).expect("its group is gone");
    refused(&sprouted(&skiff, typed).await, "whose group can't be read");
    assert!(
        !dir.join("given").exists(),
        "wanted no holder started for a sprout refused"
    );
}

// A scope is made for every login, and the account makes some
// itself: it signs in to its own machine over a link with a key it
// laid there, and has the machine run a command for it by the
// clock. What stands above such a login tells little, since a
// process leaves its forebears behind. So the words are taken as
// typed only of a login the machine itself keeps as made at its own
// screen and keys, by a person and from no other machine, in a
// record no process of the account writes; of any other, and of one
// it keeps nothing of, a sprout that says so is refused whole.
#[tokio::test]
async fn a_login_says_its_words_were_typed_only_where_the_machine_keeps_it_as_made_at_its_keys() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let dir = fs::canonicalize(dir.path()).expect("its whole path");
    let skiff = skiff_listening(&dir);
    grouped(&dir, LOGIN);
    let kept = [
        ("made over a link", "REMOTE=0\nCLASS=user\nTTY=pts/3\n"),
        ("whose console is unsaid", "REMOTE=0\nCLASS=user\nVTNR=\n"),
        (
            "at a console of no number",
            "REMOTE=0\nCLASS=user\nVTNR=0\n",
        ),
        (
            "at a console no number names",
            "REMOTE=0\nCLASS=user\nVTNR=tty1\n",
        ),
        ("from another machine", "REMOTE=1\nCLASS=user\nVTNR=1\n"),
        ("that says not where from", "CLASS=user\nVTNR=1\n"),
        ("run by the clock", "REMOTE=0\nCLASS=background\nVTNR=1\n"),
        (
            "made before any person's",
            "REMOTE=0\nCLASS=user-early\nVTNR=1\n",
        ),
        ("of no kind", "REMOTE=0\nVTNR=1\n"),
        (
            "whose console another word names",
            "REMOTE=0\nCLASS=user\nOLD_VTNR=1\n",
        ),
        ("kept empty", ""),
    ];
    let typed = sprout_saying(&dir, &json!({"typed_here": true}));
    let refused = |answer: &Value, of: &str| {
        let said = answer.pointer("/Refused/why").or_else(|| answer.get("Err"));
        assert_eq!(
            said,
            Some(&json!(TYPED_UNREAD)),
            "wanted a sprout that says its words were typed refused of a login {of}: {answer}"
        );
    };
    refused(&sprouted(&skiff, typed.clone()).await, "nothing is kept of");
    for (of, says) in kept {
        kept_of_the_login(&dir, says);
        refused(&sprouted(&skiff, typed.clone()).await, of);
    }
    assert!(
        !dir.join("given").exists(),
        "wanted no holder started for a sprout refused"
    );
}

// A surface of the person's asks through the one program its
// machine declares as proving its surfaces, and no session signed
// in to stands between its prompt and the node. So the word is
// kept too where the node proves that program asks, in the unit
// declared for it, as the person's login on a machine a person
// works on: by the proof a typed steer is vouched by. The mark
// bears it beside the surface proved.
#[tokio::test]
async fn a_sprout_the_program_proved_to_ask_says_was_typed_is_marked_typed() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let dir = fs::canonicalize(dir.path()).expect("its whole path");
    let skiff = skiff_listening(&dir);
    let typed = json!({"surface": "launcher", "typed_here": true});
    let (sha, _held) = begun(&skiff, &dir, typed).await;
    let answer = said(&its_pi(&skiff), &was_started(SESSION, &sha)).await;
    let mark = answer.pointer("/Ok/WasStarted");
    let kept = mark.map(|mark| (&mark["surface"], &mark["typed"]));
    assert_eq!(
        kept,
        Some((&json!("launcher"), &json!(true))),
        "wanted the start marked typed, at the surface proved: {answer}"
    );
}

// It is taken of the proof and of nothing the ask says. A surface
// named in the command's own word, which any process of the
// person's says, or in no word a surface is named by, is proved of
// no such program; a session's command runs in a unit the machine
// runs its agents in, whatever surface it names; another program
// may run in the proving unit; and a machine no person works on
// sees no login of theirs. Each is refused whole, in the words an
// unseen login is refused in, and a link alone as it ever was.
#[tokio::test]
async fn a_sprout_says_a_surfaces_words_were_typed_only_as_the_program_proved_to_ask() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let dir = fs::canonicalize(dir.path()).expect("its whole path");
    let skiff = skiff_listening(&dir);
    let typed_at =
        |surface: &str| sprout_saying(&dir, &json!({"surface": surface, "typed_here": true}));
    let refused = |answer: &Value, why: &str, of: &str| {
        let said = answer.pointer("/Refused/why").or_else(|| answer.get("Err"));
        assert_eq!(
            said,
            Some(&json!(why)),
            "wanted a sprout that says its words were typed refused {of}: {answer}"
        );
    };
    for surface in ["command", "Launcher!"] {
        let answer = sprouted(&skiff, typed_at(surface)).await;
        refused(&answer, TYPED_UNREAD, &format!("of the surface {surface}"));
    }
    let mut a_link = typed_at("launcher");
    a_link["words"] = json!(["https://forge.example/rows/pull/7"]);
    refused(&sprouted(&skiff, a_link).await, TYPED_A_LINK, "of a link");
    let mut unattended = skiff.clone();
    unattended.processes = Arc::new(Processes::clone(&skiff.processes).unattended());
    let answer = sprouted(&unattended, typed_at("launcher")).await;
    refused(&answer, TYPED_UNREAD, "on a machine no person works on");
    // A command of a session's, which names the surface all the same.
    grouped(&dir, &format!("{MANAGED}/jobs.slice/jobs-run-7.scope"));
    let answer = sprouted(&skiff, typed_at("launcher")).await;
    refused(&answer, TYPED_UNREAD, "of a session's command");
    // Another program, in the unit declared for the one that proves.
    grouped(&dir, &format!("{MANAGED}/{UNIT}"));
    let runs = group_told(&skiff, &dir).with_file_name("exe");
    fs::remove_file(&runs).expect("the program told of before is named no more");
    let another = dir.join("another-in-the-store");
    fs::write(&another, "").expect("another program is laid");
    std::os::unix::fs::symlink(another, runs).expect("its program is named");
    let answer = sprouted(&skiff, typed_at("launcher")).await;
    refused(&answer, TYPED_UNREAD, "of another program in that unit");
    assert!(
        !dir.join("given").exists(),
        "wanted no holder started for a sprout refused"
    );
}

// The portal is proved by less than the program a machine declares
// as proving its surfaces: it runs in no unit of its own. So the
// node takes its word of the surface and not that a start's words
// were typed there: such a sprout is refused whole, as any the
// node can't see typed, though its log says the surface proved.
#[tokio::test]
async fn a_sprout_the_portal_says_was_typed_is_refused_though_its_surface_is_proved() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let dir = fs::canonicalize(dir.path()).expect("its whole path");
    let skiff = skiff_listening(&dir);
    portal_asks(&dir);
    let typed = json!({"surface": "portal", "typed_here": true});
    let answer = sprouted(&skiff, sprout_saying(&dir, &typed)).await;
    assert_eq!(
        answer.pointer("/Refused/why").or_else(|| answer.get("Err")),
        Some(&json!(TYPED_UNREAD)),
        "wanted a sprout the portal says was typed refused: {answer}"
    );
    assert_eq!(
        crate::lines::said_holding("is asked by the surface"),
        [format!("a sprout {PROVED}")],
        "wanted its surface said proved all the same"
    );
    assert!(
        !dir.join("given").exists(),
        "wanted no holder started for a sprout refused"
    );
}

// An agent's asker is refused the word in its own sentence,
// whatever surface it names and whatever its process is proved.
// A node off Linux reads no asker's folders, so it refuses an
// agent's sprout before it weighs the word: there the sentence is
// that refusal's own, and only that it is refused is held.
#[tokio::test]
async fn an_agents_sprout_says_its_words_were_typed_of_no_surface() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let dir = fs::canonicalize(dir.path()).expect("its whole path");
    let skiff = skiff_proving(&dir, By::Agent(crate::declared::Kind::Fence));
    // An agent's folders are told as its process sees the disk.
    let sees = group_told(&skiff, &dir);
    std::os::unix::fs::symlink("/", sees.with_file_name("root")).expect("its root is named");
    std::os::unix::fs::symlink(&dir, sees.with_file_name("cwd")).expect("where it is is named");
    let typed = json!({"surface": "launcher", "typed_here": true});
    let answer = sprouted(&skiff, sprout_saying(&dir, &typed)).await;
    let said = answer.pointer("/Refused/why").or_else(|| answer.get("Err"));
    if cfg!(target_os = "linux") {
        assert_eq!(
            said,
            Some(&json!(TYPED_AN_AGENTS)),
            "wanted an agent's sprout that says its words were typed refused so: {answer}"
        );
    }
    assert!(
        said.is_some_and(Value::is_string),
        "wanted an agent's sprout that says its words were typed refused: {answer}"
    );
    assert!(
        !dir.join("given").exists(),
        "wanted no holder started for a sprout refused"
    );
}
