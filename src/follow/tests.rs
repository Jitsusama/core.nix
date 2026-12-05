//! What a run of the follower asks of its node, keeps and says.

use std::collections::VecDeque;
use std::io;
use std::path::{Path, PathBuf};

use serde_json::json;

use super::{
    Answered, Did, Followed, Given, Line, Node, REFUSED, SETTLES_WITHIN, UNANSWERED, build, follow,
    gap,
};
use crate::take::{Kind, POINTED_BACK, RESTARTING, TOOK, Take, Taken};

const MYCELIUM: &str = "/nix/store/aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa-mycelium-0.1.0";
const HARNESS: &str = "/nix/store/bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb-harness-0.1.0";
const NEXT: &str = "/nix/store/cccccccccccccccccccccccccccccccc-harness-0.1.0";

/// A node that answers what it is given to, in turn, and says what it
/// was asked.
struct Fake {
    taken: Option<Taken>,
    answers: VecDeque<io::Result<Answered>>,
    asked: Vec<(String, Take)>,
    named: u32,
}

impl Fake {
    fn answering(answers: impl IntoIterator<Item = Answered>) -> Self {
        Self {
            taken: None,
            answers: answers.into_iter().map(Ok).collect(),
            asked: Vec::new(),
            named: 0,
        }
    }

    fn saying(taken: Taken) -> Self {
        Self {
            taken: Some(taken),
            ..Self::answering([])
        }
    }

    /// The paths it was asked to take, each with its kind.
    fn asked(&self) -> Vec<(Kind, &str)> {
        let asked = self.asked.iter();
        asked
            .map(|(_, take)| (take.kind, take.path.to_str().expect("a path of text")))
            .collect()
    }
}

impl Node for Fake {
    fn machine(&mut self) -> io::Result<(String, Option<Taken>)> {
        self.named += 1;
        Ok(("kestrel".to_owned(), self.taken.clone()))
    }

    fn take(&mut self, machine: &str, take: &Take) -> io::Result<Answered> {
        self.asked.push((machine.to_owned(), take.clone()));
        self.answers.pop_front().expect("an answer for each ask")
    }
}

/// The time `seconds` after the tests' first.
fn at(seconds: i64) -> jiff::Timestamp {
    let first: jiff::Timestamp = "2026-12-05T10:00:00Z".parse().expect("a time");
    first + jiff::SignedDuration::from_secs(seconds)
}

/// A take of `path` that `ended` at `seconds`.
fn taken(kind: Kind, path: &str, ended: &str, seconds: i64) -> Taken {
    Taken {
        kind,
        path: path.into(),
        ended: ended.to_owned(),
        why: (ended != TOOK && ended != RESTARTING).then(|| "its node says why".to_owned()),
        at: at(seconds).to_string(),
    }
}

fn took(kind: Kind, path: &str, seconds: i64) -> Answered {
    Answered::Taken(taken(kind, path, TOOK, seconds))
}

fn restarting(path: &str, seconds: i64) -> Answered {
    Answered::Taken(taken(Kind::Mycelium, path, RESTARTING, seconds))
}

fn refused() -> Answered {
    Answered::Refused("its cache holds no such path".to_owned())
}

/// Two folders, of records and of what a follower keeps, and a run's
/// givens over them.
struct Rooms(tempfile::TempDir);

impl Rooms {
    fn new() -> Self {
        let dir = tempfile::tempdir().expect("a temporary folder");
        std::fs::create_dir(dir.path().join("records")).expect("a folder of records");
        Self(dir)
    }

    fn records(&self) -> PathBuf {
        self.0.path().join("records")
    }

    fn given(&self, seconds: i64) -> Given {
        Given {
            records: self.records(),
            kept: self.0.path().join("kept"),
            own: None,
            now: at(seconds),
        }
    }

    /// Writes `kind`'s record as naming `path`, with all a record says.
    fn names(&self, kind: Kind, path: &str) {
        let record = json!({
            "v": 1, "kind": kind, "sha": "0123abcd", "path": path, "sig": "key:sig",
            "closure": 412, "green": {"by": "skiff", "id": "9", "at": "2026-12-05T09:50:00Z"},
            "built": {"on": "skiff", "at": "2026-12-05T09:40:00Z"}, "whole": true, "slot": 3,
            "written": {"by": "skiff", "at": "2026-12-05T09:51:00Z"},
        });
        self.says(kind, &record.to_string());
    }

    /// Writes `said` as `kind`'s record.
    fn says(&self, kind: Kind, said: &str) {
        std::fs::write(self.records().join(format!("{kind}.json")), said).expect("a record");
    }

    /// What is kept of `kind`.
    fn kept(&self, kind: Kind) -> Followed {
        let file = self.0.path().join("kept").join(format!("{kind}.json"));
        let held = std::fs::read(&file).expect("a kept file");
        assert_eq!(held.last(), Some(&b'\n'), "kept as a line");
        serde_json::from_slice(&held).expect("what a follower keeps")
    }

    /// Follows at `seconds` with `node`, as a program that is no build.
    fn follows(&self, seconds: i64, node: &mut Fake) -> Vec<Line> {
        follow(&self.given(seconds), node).expect("a run")
    }
}

/// What each line says it did, with how its path's last ask ended.
fn did(lines: &[Line]) -> Vec<(Kind, Did, Option<&str>)> {
    let lines = lines.iter();
    lines
        .map(|line| (line.kind, line.did, line.ended.as_deref()))
        .collect()
}

#[test]
fn a_build_a_record_names_is_asked_of_this_machines_node_and_kept() {
    let rooms = Rooms::new();
    rooms.names(Kind::Harness, HARNESS);
    let mut node = Fake::answering([took(Kind::Harness, HARNESS, 2)]);
    let lines = rooms.follows(0, &mut node);
    assert_eq!(
        did(&lines),
        [
            (Kind::Mycelium, Did::Nothing, None),
            (Kind::Harness, Did::Asked, Some(TOOK)),
        ],
        "a line a kind, mycelium first: {lines:?}"
    );
    assert_eq!(lines[0].why.as_deref(), Some("no record names one"));
    let asked: Vec<_> = node
        .asked
        .iter()
        .map(|(machine, _)| machine.as_str())
        .collect();
    assert_eq!(
        asked,
        ["kestrel"],
        "asked of the machine the node says this is"
    );
    assert_eq!(node.asked(), [(Kind::Harness, HARNESS)]);
    let kept = rooms.kept(Kind::Harness);
    assert_eq!(
        (kept.asks, kept.ended.as_str(), kept.sha.as_str(), kept.at),
        (1, TOOK, "0123abcd", at(2).to_string()),
        "kept with the record's commit and the node's own time"
    );
    assert!(!lines.iter().any(Line::failed), "nothing failed: {lines:?}");
}

#[test]
fn a_path_that_ended_is_never_asked_again() {
    let rooms = Rooms::new();
    rooms.names(Kind::Harness, HARNESS);
    rooms.follows(0, &mut Fake::answering([took(Kind::Harness, HARNESS, 0)]));
    let mut node = Fake::answering([]);
    let lines = rooms.follows(7 * 24 * 3600, &mut node);
    assert_eq!(did(&lines)[1], (Kind::Harness, Did::Nothing, Some(TOOK)));
    assert_eq!(lines[1].why.as_deref(), Some("it took here"));
    assert_eq!(node.asked(), [], "a week on it is still not asked");

    // Nor one that didn't stand here: the next record names another.
    let rooms = Rooms::new();
    rooms.names(Kind::Mycelium, MYCELIUM);
    let back = taken(Kind::Mycelium, MYCELIUM, POINTED_BACK, 0);
    rooms.follows(60, &mut Fake::saying(back.clone()));
    let mut node = Fake::saying(back);
    let lines = rooms.follows(7 * 24 * 3600, &mut node);
    assert_eq!(
        did(&lines)[0],
        (Kind::Mycelium, Did::Nothing, Some(POINTED_BACK))
    );
    assert_eq!(node.asked(), [], "a build pointed back isn't tried again");
}

#[test]
fn mycelium_is_asked_before_the_harness_and_a_restart_ends_the_run() {
    let rooms = Rooms::new();
    rooms.names(Kind::Mycelium, MYCELIUM);
    rooms.names(Kind::Harness, HARNESS);
    let mut node = Fake::answering([restarting(MYCELIUM, 1)]);
    let lines = rooms.follows(0, &mut node);
    assert_eq!(
        did(&lines),
        [(Kind::Mycelium, Did::Asked, Some(RESTARTING))],
        "the node goes down, so the harness waits for a later run"
    );
    assert_eq!(node.asked(), [(Kind::Mycelium, MYCELIUM)]);
    assert_eq!(
        node.named, 1,
        "the node is asked which machine this is once"
    );
    assert_eq!(rooms.kept(Kind::Mycelium).ended, RESTARTING);
    assert!(!lines.iter().any(Line::failed), "a restart is no failure");

    // While the build is on trial nothing more is asked, of either.
    let mut node = Fake::answering([]);
    let lines = rooms.follows(60, &mut node);
    assert_eq!(
        did(&lines),
        [(Kind::Mycelium, Did::Nothing, Some(RESTARTING))]
    );
    assert_eq!(node.asked(), []);
}

#[test]
fn a_restart_is_settled_by_what_the_node_says_since() {
    let rooms = Rooms::new();
    rooms.names(Kind::Mycelium, MYCELIUM);
    rooms.names(Kind::Harness, HARNESS);
    rooms.follows(100, &mut Fake::answering([restarting(MYCELIUM, 100)]));

    // A fact from before the ask is of another take of the path.
    let mut node = Fake::saying(taken(Kind::Mycelium, MYCELIUM, POINTED_BACK, 40));
    let lines = rooms.follows(160, &mut node);
    assert_eq!(
        did(&lines),
        [(Kind::Mycelium, Did::Nothing, Some(RESTARTING))]
    );

    let mut node = Fake::saying(taken(Kind::Mycelium, MYCELIUM, TOOK, 220));
    node.answers
        .push_back(Ok(took(Kind::Harness, HARNESS, 241)));
    let lines = rooms.follows(240, &mut node);
    assert_eq!(
        did(&lines),
        [
            (Kind::Mycelium, Did::Settled, Some(TOOK)),
            (Kind::Harness, Did::Asked, Some(TOOK)),
        ],
        "once mycelium stands the harness is followed in the same run"
    );
    let kept = rooms.kept(Kind::Mycelium);
    assert_eq!(
        (kept.asks, kept.ended.as_str(), kept.at),
        (1, TOOK, at(220).to_string()),
        "kept as the node said it, with the asks so far"
    );
    assert_eq!(node.asked(), [(Kind::Harness, HARNESS)]);
}

#[test]
fn a_restart_the_node_never_settles_is_asked_again_after_its_time() {
    let rooms = Rooms::new();
    rooms.names(Kind::Mycelium, MYCELIUM);
    rooms.follows(0, &mut Fake::answering([restarting(MYCELIUM, 0)]));
    let within = i64::try_from(SETTLES_WITHIN.as_secs()).expect("a short time");

    let mut node = Fake::answering([]);
    rooms.follows(within - 1, &mut node);
    assert_eq!(node.asked(), [], "not while its trial may be on");

    let mut node = Fake::answering([restarting(MYCELIUM, within)]);
    let lines = rooms.follows(within, &mut node);
    assert_eq!(
        did(&lines),
        [(Kind::Mycelium, Did::Asked, Some(RESTARTING))]
    );
    assert_eq!(rooms.kept(Kind::Mycelium).asks, 2);
}

#[test]
fn the_build_of_mycelium_this_program_is_isnt_asked() {
    let rooms = Rooms::new();
    rooms.names(Kind::Mycelium, MYCELIUM);
    rooms.names(Kind::Harness, HARNESS);
    let mut node = Fake::answering([took(Kind::Harness, HARNESS, 0)]);
    let given = Given {
        own: Some(MYCELIUM.into()),
        ..rooms.given(0)
    };
    let lines = follow(&given, &mut node).expect("a run");
    assert_eq!(
        did(&lines),
        [
            (Kind::Mycelium, Did::Nothing, None),
            (Kind::Harness, Did::Asked, Some(TOOK)),
        ]
    );
    assert_eq!(lines[0].why.as_deref(), Some("this machine runs it"));
    assert_eq!(node.asked(), [(Kind::Harness, HARNESS)]);

    // A harness of the same path is no build this program is.
    let rooms = Rooms::new();
    rooms.names(Kind::Harness, MYCELIUM);
    let mut node = Fake::answering([took(Kind::Harness, MYCELIUM, 0)]);
    follow(&given_over(&rooms, &given), &mut node).expect("a run");
    assert_eq!(node.asked(), [(Kind::Harness, MYCELIUM)]);
}

#[test]
fn the_build_a_program_is_is_the_store_path_it_runs_from() {
    let build = |program: &str| build(Path::new(program));
    let own = Some(PathBuf::from(MYCELIUM));
    assert_eq!(build(&format!("{MYCELIUM}/bin/mycelium")), own);
    assert_eq!(build(MYCELIUM), own, "the build itself");
    for none in [
        "/nix/store",
        "/usr/bin/mycelium",
        "bin/mycelium",
        "/nix/var/x",
    ] {
        assert_eq!(build(none), None, "{none} is in no build");
    }
}

/// `given` over `rooms`' folders.
fn given_over(rooms: &Rooms, given: &Given) -> Given {
    Given {
        own: given.own.clone(),
        ..rooms.given(0)
    }
}

#[test]
fn a_refused_path_is_asked_again_at_a_gap_that_doubles() {
    let rooms = Rooms::new();
    rooms.names(Kind::Mycelium, MYCELIUM);
    rooms.names(Kind::Harness, HARNESS);
    let mut node = Fake::answering([refused(), took(Kind::Harness, HARNESS, 0)]);
    let lines = rooms.follows(0, &mut node);
    assert_eq!(
        did(&lines),
        [
            (Kind::Mycelium, Did::Asked, Some(REFUSED)),
            (Kind::Harness, Did::Asked, Some(TOOK)),
        ],
        "a refusal holds no other kind back"
    );
    assert!(lines[0].failed(), "and fails the run: {lines:?}");
    let kept = rooms.kept(Kind::Mycelium);
    assert_eq!(
        (kept.asks, kept.why.as_deref(), kept.at),
        (1, Some("its cache holds no such path"), at(0).to_string())
    );

    // Each pair is when a run comes and whether it asks: a minute after
    // the first ask, two after the second, four after the third.
    for (seconds, asks) in [
        (59, false),
        (60, true),
        (179, false),
        (180, true),
        (419, false),
    ] {
        let mut node = Fake::answering([refused()]);
        let lines = rooms.follows(seconds, &mut node);
        let asked = node.asked() == [(Kind::Mycelium, MYCELIUM)];
        assert_eq!(asked, asks, "at {seconds}s: {lines:?}");
        assert_eq!(lines[0].failed(), asks, "only an ask refused fails a run");
    }
    assert_eq!(rooms.kept(Kind::Mycelium).asks, 3);
    let minutes = |asks| gap(asks).as_secs() / 60;
    assert_eq!(
        [0, 1, 2, 3, 11, 12, 40, u32::MAX].map(minutes),
        [1, 1, 2, 4, 1024, 1440, 1440, 1440],
        "a minute, doubling to a day and no further"
    );
}

#[test]
fn a_take_asked_by_hand_is_followed_without_asking() {
    let rooms = Rooms::new();
    rooms.names(Kind::Harness, HARNESS);
    let mut node = Fake::saying(taken(Kind::Harness, HARNESS, TOOK, -3600));
    let lines = rooms.follows(0, &mut node);
    assert_eq!(did(&lines)[1], (Kind::Harness, Did::Settled, Some(TOOK)));
    assert_eq!(
        node.asked(),
        [],
        "its node says it took, so nothing is asked"
    );
    assert_eq!(rooms.kept(Kind::Harness).asks, 0);

    // What the fact says of another path, or of a take in hand, is
    // nothing of this one.
    for said in [
        taken(Kind::Harness, NEXT, TOOK, 0),
        taken(Kind::Mycelium, HARNESS, TOOK, 0),
        taken(Kind::Harness, HARNESS, RESTARTING, 0),
    ] {
        let rooms = Rooms::new();
        rooms.names(Kind::Harness, HARNESS);
        let mut node = Fake::saying(said.clone());
        node.answers.push_back(Ok(took(Kind::Harness, HARNESS, 0)));
        rooms.follows(0, &mut node);
        assert_eq!(node.asked(), [(Kind::Harness, HARNESS)], "{said:?}");
    }
}

#[test]
fn a_record_naming_another_path_starts_again() {
    let rooms = Rooms::new();
    rooms.names(Kind::Harness, HARNESS);
    rooms.follows(0, &mut Fake::answering([took(Kind::Harness, HARNESS, 0)]));
    rooms.names(Kind::Harness, NEXT);
    let mut node = Fake::answering([refused()]);
    let lines = rooms.follows(60, &mut node);
    assert_eq!(did(&lines)[1], (Kind::Harness, Did::Asked, Some(REFUSED)));
    assert_eq!(node.asked(), [(Kind::Harness, NEXT)]);
    let kept = rooms.kept(Kind::Harness);
    assert_eq!(
        (kept.asks, kept.path.as_path()),
        (1, Path::new(NEXT)),
        "counted from nothing, in place of what was kept of the path before"
    );
}

#[test]
fn a_record_that_isnt_one_is_left_unread_and_fails_the_run() {
    let other = json!({"v": 1, "kind": "harness", "sha": "0123abcd", "path": HARNESS});
    let newer = json!({"v": 2, "kind": "mycelium", "sha": "0123abcd", "path": MYCELIUM});
    for (said, why) in [
        ("{", "EOF"),
        (r#"{"v": 1, "kind": "mycelium", "sha": "0123abcd"}"#, "path"),
        (other.to_string().as_str(), "it names a build of harness"),
        (
            newer.to_string().as_str(),
            "its version is 2, and this reads 1",
        ),
    ] {
        let rooms = Rooms::new();
        rooms.says(Kind::Mycelium, said);
        rooms.names(Kind::Harness, HARNESS);
        let mut node = Fake::answering([took(Kind::Harness, HARNESS, 0)]);
        let lines = rooms.follows(0, &mut node);
        assert_eq!(
            did(&lines),
            [
                (Kind::Mycelium, Did::Unread, None),
                (Kind::Harness, Did::Asked, Some(TOOK)),
            ],
            "the other kind is still followed: {said}"
        );
        let said_why = lines[0].why.as_deref().expect("why it isn't read");
        assert!(
            said_why.contains(why) && said_why.contains("mycelium.json"),
            "{said_why}"
        );
        assert!(lines[0].failed() && !lines[1].failed(), "{lines:?}");
    }
}

#[test]
fn where_no_record_names_a_build_the_node_is_asked_nothing() {
    let rooms = Rooms::new();
    let mut node = Fake::answering([]);
    let lines = rooms.follows(0, &mut node);
    assert_eq!(
        did(&lines),
        [
            (Kind::Mycelium, Did::Nothing, None),
            (Kind::Harness, Did::Nothing, None),
        ]
    );
    assert_eq!(node.named, 0, "not even which machine this is");
    assert!(!lines.iter().any(Line::failed), "no record is no failure");

    // A folder of records that isn't there is one that can't be read.
    std::fs::remove_dir(rooms.records()).expect("the folder goes");
    let lines = rooms.follows(0, &mut node);
    assert_eq!(
        did(&lines),
        [
            (Kind::Mycelium, Did::Unread, None),
            (Kind::Harness, Did::Unread, None),
        ]
    );
    assert!(lines.iter().all(Line::failed), "{lines:?}");
}

#[test]
fn an_ask_never_answered_is_kept_and_ends_the_run() {
    let rooms = Rooms::new();
    rooms.names(Kind::Mycelium, MYCELIUM);
    rooms.names(Kind::Harness, HARNESS);
    let gone = io::Error::new(io::ErrorKind::UnexpectedEof, "the node closed the socket");
    let mut node = Fake::answering([]);
    node.answers.push_back(Err(gone));
    let lines = rooms.follows(0, &mut node);
    assert_eq!(
        did(&lines),
        [(Kind::Mycelium, Did::Asked, Some(UNANSWERED))],
        "a node that left isn't asked for the harness"
    );
    assert!(lines[0].failed(), "{lines:?}");
    let kept = rooms.kept(Kind::Mycelium);
    assert_eq!(
        (kept.asks, kept.why.as_deref()),
        (1, Some("the node closed the socket"))
    );

    // It may have taken it all the same, which its fact says later.
    let mut node = Fake::saying(taken(Kind::Mycelium, MYCELIUM, TOOK, 30));
    node.answers.push_back(Ok(took(Kind::Harness, HARNESS, 60)));
    let lines = rooms.follows(60, &mut node);
    assert_eq!(
        did(&lines),
        [
            (Kind::Mycelium, Did::Settled, Some(TOOK)),
            (Kind::Harness, Did::Asked, Some(TOOK)),
        ]
    );
}

#[test]
fn a_line_and_what_is_kept_are_written_as_their_readers_read_them() {
    let rooms = Rooms::new();
    rooms.names(Kind::Mycelium, MYCELIUM);
    rooms.names(Kind::Harness, HARNESS);
    let mut node = Fake::answering([refused(), took(Kind::Harness, HARNESS, 5)]);
    let lines = rooms.follows(0, &mut node);
    let written: Vec<_> = lines.iter().map(|line| json!(line)).collect();
    assert_eq!(
        written,
        [
            json!({"kind": "mycelium", "did": "asked", "sha": "0123abcd", "path": MYCELIUM,
                "asks": 1, "ended": "refused", "why": "its cache holds no such path"}),
            json!({"kind": "harness", "did": "asked", "sha": "0123abcd", "path": HARNESS,
                "asks": 1, "ended": "took"}),
        ]
    );
    assert_eq!(
        json!(rooms.kept(Kind::Harness)),
        json!({"kind": "harness", "sha": "0123abcd", "path": HARNESS, "asks": 1,
            "ended": "took", "at": at(5).to_string()})
    );
    let nothing = rooms.follows(1, &mut Fake::answering([]));
    assert_eq!(
        json!(nothing[0]),
        json!({"kind": "mycelium", "did": "nothing", "sha": "0123abcd", "path": MYCELIUM,
            "asks": 1, "ended": "refused",
            "why": "it is asked again 1 minutes after its last ask"})
    );
}
