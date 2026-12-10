//! A start asked of this node, here, of a session a hold here resumes
//! already, or one coming back here: refused in the words a start
//! relayed here is refused in, its holder given nothing.
//!
//! A run of 10 December 2026: a session a hold here resumed by its
//! command, its pi yet to say a presence, was started a second time
//! by a start asked here, since only a start relayed from another
//! machine was judged by the holds. The holds are as a home's were
//! that day: a log's path under a pi in the store, the script a shell
//! runs, and `--session-id` under `env`; and thirteen of its holds
//! ran another session by then than the one their command named.

use super::*;
use crate::carry::ordered;
use crate::declared::Kind;

/// A start of `command` asked here, for skiff, in `dir`'s harbour.
fn asked_here(dir: &Path, command: &[&str]) -> Start {
    Start {
        title: None,
        owner: None,
        work: work(vec![Need::Machine("skiff".to_owned())]),
        folder: Some(dir.join("harbour")),
        strict: false,
        command: command.iter().map(|word| (*word).to_owned()).collect(),
        may_cost: false,
        carries: false,
        none_joined: false.into(),
        once: None,
        zone: None,
        made_by: None,
        asked: None,
        starter: None,
    }
}

/// Lays the record of the hold `id` in `dir`, its holder running and
/// its program `command` the process `pid`, as a holder lays it
/// before its pi says a presence.
fn held_here(dir: &Path, (id, pid): (&str, u32), command: &Value) {
    let held = dir.join("held");
    fs::create_dir_all(&held).expect("the held folder");
    let record = json!({"id": id, "command": command, "folder": dir.join("harbour"),
                        "holder": std::process::id(), "pid": pid,
                        "since": jiff::Timestamp::now().to_string()});
    fs::write(held.join(format!("{id}.json")), record.to_string()).expect("its record");
    fs::write(held.join(format!("{id}.sock")), "").expect("its socket");
}

/// Why skiff's node refuses a start of `session` asked here in
/// `fence`, where it refuses it within three seconds.
async fn refused_here(
    skiff: &Shared<Memory>,
    dir: &Path,
    session: &str,
    fence: Option<Kind>,
) -> Option<String> {
    let asked = asked_here(dir, &["pi", "--session", session]);
    let starting =
        Box::pin(skiff.start_on("skiff".to_owned(), asked, (fence, START_ANSWERED_WITHIN)));
    let answered = tokio::time::timeout(Duration::from_secs(3), starting).await;
    answered.ok().and_then(Result::err)
}

// A session a hold here resumes by its command is started by no
// start asked here, the person's or an agent's in a fence, however
// that command names it; one carried from here is coming back and
// is started by none; and one nothing here holds goes to its holder
// as before.
#[tokio::test]
async fn a_start_asked_here_of_a_session_held_or_coming_back_here_is_refused() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let mut skiff = forking_skiff(dir.path(), &[], By::Person);
    skiff.carries = dir.path().join("carries.jsonl");
    let given = dir.path().join("given");
    let (by_path, forked) = (
        "01a22da8-30f3-763c-a199-99f6dbcf9629",
        "01a23398-f56a-725b-86b9-61985f941b85",
    );
    let sessions = "/home/skiff/.pi/agent/sessions/--home-skiff--";
    let log = format!("{sessions}/2026-11-30T18-12-07-028Z_{by_path}.jsonl");
    let store_pi = "/nix/store/x-pi-windowed-1.6.1/bin/pi";
    held_here(
        dir.path(),
        ("d1", 4241),
        &json!([
            store_pi,
            "--session",
            log,
            "--model",
            "anthropic/claude-opus-5"
        ]),
    );
    let script = json!(["sh", "-c", "exec pi --session s-quay"]);
    held_here(dir.path(), ("d2", 4242), &script);
    let fork = format!("{sessions}/.fork-s-reef.jsonl");
    held_here(
        dir.path(),
        ("d3", 4243),
        &json!([
            "env",
            "QUEST=QEST-1",
            "pi",
            "--fork",
            fork,
            "--session-id",
            forked,
            "go on"
        ]),
    );

    for (session, fence) in [
        (by_path, None),
        ("s-quay", Some(Kind::Fence)),
        (forked, None),
    ] {
        assert_eq!(
            refused_here(&skiff, dir.path(), session, fence).await,
            Some(format!(
                "{session} is held on skiff already, so it isn't reopened"
            )),
            "a hold here resumes it"
        );
        assert!(!given.exists(), "and no holder is given it");
    }

    let at = jiff::Timestamp::now() - jiff::SignedDuration::from_secs(1);
    let carry = json!({"at": at.to_string(), "by": "WCJQSG", "session": "s-away",
                       "address": "AWAY01", "quest": "QEST-20261115-HARBOR",
                       "from": "skiff", "to": "tern", "fence": "none"});
    ordered::keep(&skiff.carries, &carry).expect("its carry is kept");
    assert_eq!(
        refused_here(&skiff, dir.path(), "s-away", None).await,
        Some(
            "s-away is coming back on skiff, carried or waiting for its turn, so it isn't \
             reopened"
                .to_owned()
        ),
        "one carried from here is started by none"
    );
    assert!(!given.exists(), "and no holder is given it");

    // The fork's log names no session: the one it was forked from
    // is held by nothing, and is started as any other.
    assert_eq!(
        refused_here(&skiff, dir.path(), "s-reef", None).await,
        None,
        "one nothing here holds is refused by nothing"
    );
    let said = fs::read_to_string(&given).expect("its holder is given it");
    assert!(said.contains("s-reef"), "{said}");
}

// A pi may leave the session its command resumed for another without
// ending, as on a fork, and its holder's record keeps the command it
// began by: on 10 December 2026 thirteen of a home's holds named a
// session nothing ran. Such a hold holds back no start of the
// session it names, asked here or relayed here, while the one that
// stands in it is still held to it.
#[tokio::test]
async fn a_holder_that_moved_on_holds_back_no_start_of_the_session_its_command_names() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let mut skiff = forking_skiff(dir.path(), &[], By::Person);
    skiff.carries = dir.path().join("carries.jsonl");
    let (named, runs) = (
        "01a2f0aa-1111-7222-8333-4444441dd400",
        "01a2f0bb-5555-7666-8777-8888880f2067",
    );
    held_here(dir.path(), ("d4", 4244), &json!(["pi", "--session", named]));
    let moved = json!({"session": runs, "addresses": ["MOVED1"], "groups": [],
                       "busy": false, "state": "listening", "owner": {"pid": 4244},
                       "at": jiff::Timestamp::now().to_string()});
    skiff.store.start_here(runs, moved, true);
    skiff.read_sessions();
    let sessions = skiff.lock().state.sessions();
    let seated = sessions.iter().find(|one| one.id == runs);
    assert_eq!(
        seated.and_then(|one| one.held.as_deref()),
        Some("d4"),
        "the session it runs by now stands in the hold"
    );

    let asked = [named.to_owned()];
    let relayed = skiff.reopenable(&asked, &asked, false);
    let relayed = relayed.expect("a relayed start of the one it named is held back by nothing");
    skiff.let_reopenings_go(&relayed);
    assert_eq!(
        refused_here(&skiff, dir.path(), named, None).await,
        None,
        "nor is one asked here"
    );
    let given = fs::read_to_string(dir.path().join("given")).expect("its holder is given it");
    assert!(given.contains(named), "{given}");
    fs::remove_file(dir.path().join("given")).expect("what it was given is read");

    // What frees a hold is its session's absence, never another's
    // presence: a hold the session it names still stands in holds
    // it, though a second session is seen there beside it, as a
    // child of its pi may say one.
    let (stays, beside) = ("s-stays", "s-beside");
    held_here(dir.path(), ("d5", 4245), &json!(["pi", "--session", stays]));
    for (session, address) in [(stays, "STAYS1"), (beside, "BESID1")] {
        let presence = json!({"session": session, "addresses": [address], "groups": [],
                          "busy": false, "state": "listening", "owner": {"pid": 4245},
                          "at": jiff::Timestamp::now().to_string()});
        skiff.store.start_here(session, presence, true);
    }
    skiff.read_sessions();
    assert_eq!(
        refused_here(&skiff, dir.path(), stays, None).await,
        Some(format!(
            "{stays} is held on skiff already, so it isn't reopened"
        )),
        "a hold its session still stands in holds it, whoever else is seen there"
    );
    assert!(
        !dir.path().join("given").exists(),
        "and no holder is given it"
    );
}

// A window that views a session a host runs is a hold whose program
// is mycelium's own join of it, and its holder keeps that window
// while the host is gone. That program resumes nothing by itself,
// so with nothing joined in it the hold holds back no start of the
// session it names, relayed here or asked here; with the host's
// session joined in it, it holds it.
#[tokio::test]
async fn a_window_that_views_a_hosts_session_holds_it_only_while_it_is_joined_there() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let mut skiff = forking_skiff(dir.path(), &[], By::Person);
    skiff.carries = dir.path().join("carries.jsonl");
    let viewing = |session: &str| {
        json!([
            "/nix/store/x-mycelium-0.1.0/bin/mycelium",
            "--realm",
            "work",
            "attach",
            "--host",
            "work-attended",
            "--session",
            session
        ])
    };
    let (gone, joined) = ("s-host-gone", "s-host-joined");
    held_here(dir.path(), ("v1", 4246), &viewing(gone));
    held_here(dir.path(), ("v2", 4247), &viewing(joined));
    let hosted = json!({"session": joined, "addresses": ["HOSTD1"], "groups": [],
                        "busy": false, "state": "listening", "owner": {"pid": 1},
                        "hosted": {"host": "work-attended"},
                        "at": jiff::Timestamp::now().to_string()});
    skiff.store.start_here(joined, hosted, true);
    skiff.read_sessions();
    let sessions = skiff.lock().state.sessions();
    let seated = sessions.iter().find(|one| one.id == joined);
    assert_eq!(
        seated.and_then(|one| one.held.as_deref()),
        Some("v2"),
        "the host's session is joined in its window"
    );

    assert_eq!(
        refused_here(&skiff, dir.path(), joined, None).await,
        Some(format!(
            "{joined} is held on skiff already, so it isn't reopened"
        )),
        "a window its host's session is joined in holds it"
    );
    assert!(
        !dir.path().join("given").exists(),
        "and no holder is given it"
    );

    let asked = [gone.to_owned()];
    let relayed = skiff.reopenable(&asked, &asked, false);
    let relayed = relayed.expect("a window whose host is gone holds back no relayed start");
    skiff.let_reopenings_go(&relayed);
    assert_eq!(
        refused_here(&skiff, dir.path(), gone, None).await,
        None,
        "nor one asked here"
    );
    let given = fs::read_to_string(dir.path().join("given")).expect("its holder is given it");
    assert!(given.contains(gone), "{given}");
}

// A viewer is told by mycelium's own words, `attach` and `--host`.
// Read anywhere in a command they were found too among the words
// of the program a holder runs after `--`, so a hold whose pi was
// merely given those words read as a view, held nothing, and its
// session could be started a second time.
#[tokio::test]
async fn a_program_whose_words_after_its_dashes_say_attach_is_no_view() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let mut skiff = forking_skiff(dir.path(), &[], By::Person);
    skiff.carries = dir.path().join("carries.jsonl");
    let session = "s-ran-through";
    let runs = json!([
        "/nix/store/x-mycelium-0.1.0/bin/mycelium",
        "--realm",
        "work",
        "hypha",
        "--",
        "pi",
        "--session",
        session,
        "attach",
        "--host"
    ]);
    held_here(dir.path(), ("r1", 4248), &runs);
    skiff.read_sessions();

    assert_eq!(
        refused_here(&skiff, dir.path(), session, None).await,
        Some(format!(
            "{session} is held on skiff already, so it isn't reopened"
        )),
        "what its program was given after `--` makes it no view"
    );
    assert!(
        !dir.path().join("given").exists(),
        "and no holder is given it"
    );
}
