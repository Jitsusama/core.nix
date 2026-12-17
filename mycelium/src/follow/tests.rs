//! What a run of the follower asks of its node, keeps and says.
//!
//! Long because each rule a run follows by is held here against the one
//! stand-in for a node and the one kept folder, which they share.

use std::collections::VecDeque;
use std::io;
use std::path::{Path, PathBuf};

use serde_json::json;

use super::{
    Answered, Did, Followed, Given, Line, Node, REFUSED, Ran, SETTLES_WITHIN, UNANSWERED, build,
    follow, gap,
};
use crate::take::{Kind, LET_GO, POINTED_BACK, RESTARTING, TOOK, Take, Taken, UNPROVED};

pub(super) const MYCELIUM: &str = "/nix/store/aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa-mycelium-0.1.0";
pub(super) const HARNESS: &str = "/nix/store/bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb-harness-0.1.0";
const NEXT: &str = "/nix/store/cccccccccccccccccccccccccccccccc-harness-0.1.0";

/// A node that answers what it is given to, in turn, and says what it
/// was asked.
pub(super) struct Fake {
    taken: Option<Taken>,
    answers: VecDeque<io::Result<Answered>>,
    asked: Vec<(String, Take)>,
    named: u32,
    /// Whether it answers nothing, as a node that is down.
    down: bool,
    /// A file it reads as each ask comes, and what each read held.
    watches: Option<PathBuf>,
    watched: Vec<Option<Followed>>,
    /// A folder it closes to writing as each ask comes, so what it
    /// answers can't be kept there.
    closes: Option<PathBuf>,
}

impl Fake {
    pub(super) fn answering(answers: impl IntoIterator<Item = Answered>) -> Self {
        Self {
            taken: None,
            answers: answers.into_iter().map(Ok).collect(),
            asked: Vec::new(),
            named: 0,
            down: false,
            watches: None,
            watched: Vec::new(),
            closes: None,
        }
    }

    fn saying(taken: Taken) -> Self {
        Self {
            taken: Some(taken),
            ..Self::answering([])
        }
    }

    /// A node that is down: nothing answers at its socket.
    fn down() -> Self {
        Self {
            down: true,
            ..Self::answering([])
        }
    }

    /// The paths it was asked to take, each with its kind.
    pub(super) fn asked(&self) -> Vec<(Kind, &str)> {
        let asked = self.asked.iter();
        asked
            .map(|(_, take)| (take.kind, take.path.to_str().expect("a path of text")))
            .collect()
    }
}

impl Node for Fake {
    fn machine(&mut self) -> io::Result<(String, Option<Taken>)> {
        self.named += 1;
        if self.down {
            return Err(io::Error::other("no node answers"));
        }
        Ok(("kestrel".to_owned(), self.taken.clone()))
    }

    fn take(&mut self, machine: &str, take: &Take) -> io::Result<Answered> {
        self.asked.push((machine.to_owned(), take.clone()));
        if let Some(file) = &self.watches {
            let held = std::fs::read(file).ok();
            self.watched
                .push(held.and_then(|held| serde_json::from_slice(&held).ok()));
        }
        if let Some(folder) = &self.closes {
            use std::os::unix::fs::PermissionsExt as _;
            let closed = std::fs::Permissions::from_mode(0o500);
            std::fs::set_permissions(folder, closed).expect("closed to writing");
        }
        self.answers.pop_front().expect("an answer for each ask")
    }
}

/// The time `seconds` after the tests' first.
pub(super) fn at(seconds: i64) -> jiff::Timestamp {
    let first: jiff::Timestamp = "2026-12-05T10:00:00Z".parse().expect("a time");
    first + jiff::SignedDuration::from_secs(seconds)
}

/// A take of `path` that `ended` at `seconds`.
pub(super) fn taken(kind: Kind, path: &str, ended: &str, seconds: i64) -> Taken {
    Taken {
        kind,
        path: path.into(),
        ended: ended.to_owned(),
        why: (ended != TOOK && ended != RESTARTING).then(|| "its node says why".to_owned()),
        at: at(seconds).to_string(),
    }
}

pub(super) fn took(kind: Kind, path: &str, seconds: i64) -> Answered {
    Answered::Taken(taken(kind, path, TOOK, seconds))
}

fn restarting(path: &str, seconds: i64) -> Answered {
    Answered::Taken(taken(Kind::Mycelium, path, RESTARTING, seconds))
}

pub(super) fn refused() -> Answered {
    Answered::Refused("its cache holds no such path".to_owned())
}

/// Two folders, of records and of what a follower keeps, and a run's
/// givens over them.
pub(super) struct PlayedMachine(tempfile::TempDir);

impl PlayedMachine {
    pub(super) fn new() -> Self {
        let dir = tempfile::tempdir().expect("a temporary folder");
        std::fs::create_dir(dir.path().join("records")).expect("a folder of records");
        Self(dir)
    }

    fn records(&self) -> PathBuf {
        self.0.path().join("records")
    }

    pub(super) fn given(&self, seconds: i64) -> Given {
        Given {
            records: self.records(),
            kept: self.0.path().join("kept"),
            own: None,
            now: at(seconds),
        }
    }

    /// Writes `kind`'s record as naming `path`, with all a record says.
    pub(super) fn names(&self, kind: Kind, path: &str) {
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

    /// The file `kind`'s is kept in.
    fn kept_file(&self, kind: Kind) -> PathBuf {
        self.0.path().join("kept").join(format!("{kind}.json"))
    }

    /// Keeps, as a run before would have, that `kind`'s `path` was
    /// asked `asks` times, the last of which `ended` at `seconds`.
    pub(super) fn keeps(&self, (kind, path): (Kind, &str), asks: u32, ended: &str, seconds: i64) {
        let followed = Followed {
            kind,
            sha: "0123abcd".to_owned(),
            path: path.into(),
            asks,
            ended: ended.to_owned(),
            why: None,
            at: at(seconds).to_string(),
        };
        let file = self.kept_file(kind);
        std::fs::create_dir_all(file.parent().expect("a folder")).expect("a kept folder");
        std::fs::write(file, json!(followed).to_string() + "\n").expect("a kept file");
    }

    /// What is kept of `kind`.
    pub(super) fn kept(&self, kind: Kind) -> Followed {
        let file = self.kept_file(kind);
        let held = std::fs::read(&file).expect("a kept file");
        assert_eq!(held.last(), Some(&b'\n'), "kept as a line");
        serde_json::from_slice(&held).expect("what a follower keeps")
    }

    /// Follows at `seconds` with `node`, as a program that is no build.
    fn follows(&self, seconds: i64, node: &mut Fake) -> Vec<Line> {
        whole(follow(&self.given(seconds), node))
    }
}

/// The lines of a run that reached every kind it would.
pub(super) fn whole(ran: Ran) -> Vec<Line> {
    assert!(ran.stopped.is_none(), "a run: {:?}", ran.stopped);
    ran.lines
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
    let played = PlayedMachine::new();
    played.names(Kind::Harness, HARNESS);
    let mut node = Fake::answering([took(Kind::Harness, HARNESS, 2)]);
    let lines = played.follows(0, &mut node);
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
    let kept = played.kept(Kind::Harness);
    assert_eq!(
        (kept.asks, kept.ended.as_str(), kept.sha.as_str(), kept.at),
        (1, TOOK, "0123abcd", at(2).to_string()),
        "kept with the record's commit and the node's own time"
    );
    assert!(!lines.iter().any(Line::failed), "nothing failed: {lines:?}");
}

#[test]
fn a_path_that_ended_is_never_asked_again() {
    let played = PlayedMachine::new();
    played.names(Kind::Harness, HARNESS);
    played.follows(0, &mut Fake::answering([took(Kind::Harness, HARNESS, 0)]));
    let mut node = Fake::answering([]);
    let lines = played.follows(7 * 24 * 3600, &mut node);
    assert_eq!(did(&lines)[1], (Kind::Harness, Did::Nothing, Some(TOOK)));
    assert_eq!(lines[1].why.as_deref(), Some("it took here"));
    assert_eq!(node.asked(), [], "a week on it is still not asked");

    // Nor one that didn't stand here: the next record names another.
    let played = PlayedMachine::new();
    played.names(Kind::Mycelium, MYCELIUM);
    let back = taken(Kind::Mycelium, MYCELIUM, POINTED_BACK, 0);
    played.follows(60, &mut Fake::saying(back.clone()));
    let mut node = Fake::saying(back);
    let lines = played.follows(7 * 24 * 3600, &mut node);
    assert_eq!(
        did(&lines)[0],
        (Kind::Mycelium, Did::Nothing, Some(POINTED_BACK))
    );
    assert_eq!(node.asked(), [], "a build pointed back isn't tried again");
}

#[test]
fn mycelium_is_asked_before_the_harness_and_a_restart_ends_the_run() {
    let played = PlayedMachine::new();
    played.names(Kind::Mycelium, MYCELIUM);
    played.names(Kind::Harness, HARNESS);
    let mut node = Fake::answering([restarting(MYCELIUM, 1)]);
    let lines = played.follows(0, &mut node);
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
    assert_eq!(played.kept(Kind::Mycelium).ended, RESTARTING);
    assert!(!lines.iter().any(Line::failed), "a restart is no failure");

    // While the build is on trial nothing more is asked, of either.
    let mut node = Fake::answering([]);
    let lines = played.follows(60, &mut node);
    assert_eq!(
        did(&lines),
        [(Kind::Mycelium, Did::Nothing, Some(RESTARTING))]
    );
    assert_eq!(node.asked(), []);
}

#[test]
fn a_restart_is_settled_by_what_the_node_says_since() {
    let played = PlayedMachine::new();
    played.names(Kind::Mycelium, MYCELIUM);
    played.names(Kind::Harness, HARNESS);
    played.follows(100, &mut Fake::answering([restarting(MYCELIUM, 100)]));

    // A fact from before the ask is of another take of the path.
    let mut node = Fake::saying(taken(Kind::Mycelium, MYCELIUM, POINTED_BACK, 40));
    let lines = played.follows(160, &mut node);
    assert_eq!(
        did(&lines),
        [(Kind::Mycelium, Did::Nothing, Some(RESTARTING))]
    );

    let mut node = Fake::saying(taken(Kind::Mycelium, MYCELIUM, TOOK, 220));
    node.answers
        .push_back(Ok(took(Kind::Harness, HARNESS, 241)));
    let lines = played.follows(240, &mut node);
    assert_eq!(
        did(&lines),
        [
            (Kind::Mycelium, Did::Settled, Some(TOOK)),
            (Kind::Harness, Did::Asked, Some(TOOK)),
        ],
        "once mycelium stands the harness is followed in the same run"
    );
    let kept = played.kept(Kind::Mycelium);
    assert_eq!(
        (kept.asks, kept.ended.as_str(), kept.at),
        (1, TOOK, at(220).to_string()),
        "kept as the node said it, with the asks so far"
    );
    assert_eq!(node.asked(), [(Kind::Harness, HARNESS)]);
}

#[test]
fn a_restart_the_node_never_settles_is_asked_again_after_its_time() {
    let played = PlayedMachine::new();
    played.names(Kind::Mycelium, MYCELIUM);
    played.follows(0, &mut Fake::answering([restarting(MYCELIUM, 0)]));
    let within = i64::try_from(SETTLES_WITHIN.as_secs()).expect("a short time");

    let mut node = Fake::answering([]);
    played.follows(within - 1, &mut node);
    assert_eq!(node.asked(), [], "not while its trial may be on");

    let mut node = Fake::answering([restarting(MYCELIUM, within)]);
    let lines = played.follows(within, &mut node);
    assert_eq!(
        did(&lines),
        [(Kind::Mycelium, Did::Asked, Some(RESTARTING))]
    );
    assert_eq!(played.kept(Kind::Mycelium).asks, 2);
}

#[test]
fn the_build_of_mycelium_this_program_is_isnt_asked() {
    let played = PlayedMachine::new();
    played.names(Kind::Mycelium, MYCELIUM);
    played.names(Kind::Harness, HARNESS);
    let mut node = Fake::answering([took(Kind::Harness, HARNESS, 0)]);
    let given = Given {
        own: Some(MYCELIUM.into()),
        ..played.given(0)
    };
    let lines = whole(follow(&given, &mut node));
    assert_eq!(
        did(&lines),
        [
            (Kind::Mycelium, Did::Nothing, None),
            (Kind::Harness, Did::Asked, Some(TOOK)),
        ]
    );
    assert_eq!(
        lines[0].why.as_deref(),
        Some("this machine's node is started from it")
    );
    assert_eq!(node.asked(), [(Kind::Harness, HARNESS)]);

    // A harness of the same path is no build this program is.
    let played = PlayedMachine::new();
    played.names(Kind::Harness, MYCELIUM);
    let mut node = Fake::answering([took(Kind::Harness, MYCELIUM, 0)]);
    whole(follow(&given_over(&played, &given), &mut node));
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

/// `given` over `played`'s folders.
fn given_over(played: &PlayedMachine, given: &Given) -> Given {
    Given {
        own: given.own.clone(),
        ..played.given(0)
    }
}

#[test]
fn a_refused_path_is_asked_again_at_a_gap_that_doubles() {
    let played = PlayedMachine::new();
    played.names(Kind::Mycelium, MYCELIUM);
    played.names(Kind::Harness, HARNESS);
    let mut node = Fake::answering([refused(), took(Kind::Harness, HARNESS, 0)]);
    let lines = played.follows(0, &mut node);
    assert_eq!(
        did(&lines),
        [
            (Kind::Mycelium, Did::Asked, Some(REFUSED)),
            (Kind::Harness, Did::Asked, Some(TOOK)),
        ],
        "a refusal holds no other kind back"
    );
    assert!(lines[0].failed(), "and fails the run: {lines:?}");
    let kept = played.kept(Kind::Mycelium);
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
        let lines = played.follows(seconds, &mut node);
        let asked = node.asked() == [(Kind::Mycelium, MYCELIUM)];
        assert_eq!(asked, asks, "at {seconds}s: {lines:?}");
        assert_eq!(lines[0].failed(), asks, "only an ask refused fails a run");
    }
    assert_eq!(played.kept(Kind::Mycelium).asks, 3);
    let minutes = |asks| gap(asks).as_secs() / 60;
    assert_eq!(
        [0, 1, 2, 3, 11, 12, 40, u32::MAX].map(minutes),
        [1, 1, 2, 4, 1024, 1440, 1440, 1440],
        "a minute, doubling to a day and no further"
    );
}

#[test]
fn a_take_asked_by_hand_is_followed_without_asking() {
    let played = PlayedMachine::new();
    played.names(Kind::Harness, HARNESS);
    let mut node = Fake::saying(taken(Kind::Harness, HARNESS, TOOK, -3600));
    let lines = played.follows(0, &mut node);
    assert_eq!(did(&lines)[1], (Kind::Harness, Did::Settled, Some(TOOK)));
    assert_eq!(
        node.asked(),
        [],
        "its node says it took, so nothing is asked"
    );
    assert_eq!(played.kept(Kind::Harness).asks, 0);

    // What the fact says of another path, or of a take in hand, is
    // nothing of this one.
    for said in [
        taken(Kind::Harness, NEXT, TOOK, 0),
        taken(Kind::Mycelium, HARNESS, TOOK, 0),
        taken(Kind::Harness, HARNESS, RESTARTING, 0),
    ] {
        let played = PlayedMachine::new();
        played.names(Kind::Harness, HARNESS);
        let mut node = Fake::saying(said.clone());
        node.answers.push_back(Ok(took(Kind::Harness, HARNESS, 0)));
        played.follows(0, &mut node);
        assert_eq!(node.asked(), [(Kind::Harness, HARNESS)], "{said:?}");
    }
}

#[test]
fn a_record_naming_another_path_starts_again() {
    let played = PlayedMachine::new();
    played.names(Kind::Harness, HARNESS);
    played.follows(0, &mut Fake::answering([took(Kind::Harness, HARNESS, 0)]));
    played.names(Kind::Harness, NEXT);
    let mut node = Fake::answering([refused()]);
    let lines = played.follows(60, &mut node);
    assert_eq!(did(&lines)[1], (Kind::Harness, Did::Asked, Some(REFUSED)));
    assert_eq!(node.asked(), [(Kind::Harness, NEXT)]);
    let kept = played.kept(Kind::Harness);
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
        let played = PlayedMachine::new();
        played.says(Kind::Mycelium, said);
        played.names(Kind::Harness, HARNESS);
        let mut node = Fake::answering([took(Kind::Harness, HARNESS, 0)]);
        let lines = played.follows(0, &mut node);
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
    let played = PlayedMachine::new();
    let mut node = Fake::answering([]);
    let lines = played.follows(0, &mut node);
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
    std::fs::remove_dir(played.records()).expect("the folder goes");
    let lines = played.follows(0, &mut node);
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
    let played = PlayedMachine::new();
    played.names(Kind::Harness, HARNESS);
    let gone = io::Error::new(io::ErrorKind::UnexpectedEof, "the node closed the socket");
    let mut node = Fake::answering([]);
    node.answers.push_back(Err(gone));
    let lines = played.follows(0, &mut node);
    assert_eq!(
        did(&lines)[1],
        (Kind::Harness, Did::Asked, Some(UNANSWERED)),
        "{lines:?}"
    );
    assert!(lines[1].failed(), "{lines:?}");
    let kept = played.kept(Kind::Harness);
    assert_eq!(
        (kept.asks, kept.why.as_deref()),
        (1, Some("the node closed the socket"))
    );

    // It may have taken it all the same, which its fact says later.
    let mut node = Fake::saying(taken(Kind::Harness, HARNESS, TOOK, 30));
    let lines = played.follows(60, &mut node);
    assert_eq!(did(&lines)[1], (Kind::Harness, Did::Settled, Some(TOOK)));
    assert_eq!(node.asked(), []);
}

// A node asked to take a build of mycelium stops itself to start on
// it, and may go before its answer crosses. Kept as never answered,
// that take was asked again a minute on, of a node on trial that
// refuses it, and the harness was asked beside a build that might yet
// be pointed back: a good take read as failed runs.
#[test]
fn a_mycelium_ask_its_node_went_before_answering_is_held_as_a_restart() {
    let played = PlayedMachine::new();
    played.names(Kind::Mycelium, MYCELIUM);
    played.names(Kind::Harness, HARNESS);
    let gone = io::Error::new(io::ErrorKind::UnexpectedEof, "the node closed the socket");
    let mut node = Fake::answering([]);
    node.answers.push_back(Err(gone));
    let lines = played.follows(0, &mut node);
    assert_eq!(
        did(&lines),
        [(Kind::Mycelium, Did::Asked, Some(RESTARTING))],
        "a node that went is one that restarts, and the harness waits"
    );
    assert!(!lines[0].failed(), "which is no failure: {lines:?}");
    let kept = played.kept(Kind::Mycelium);
    assert_eq!(
        (kept.asks, kept.why.as_deref()),
        (
            1,
            Some("its node went before it answered: the node closed the socket")
        )
    );

    let mut node = Fake::answering([]);
    let lines = played.follows(60, &mut node);
    assert_eq!(
        did(&lines),
        [(Kind::Mycelium, Did::Nothing, Some(RESTARTING))]
    );
    assert_eq!(
        node.asked(),
        [],
        "nothing is asked while it may be on trial"
    );

    let mut node = Fake::saying(taken(Kind::Mycelium, MYCELIUM, TOOK, 30));
    node.answers
        .push_back(Ok(took(Kind::Harness, HARNESS, 120)));
    let lines = played.follows(120, &mut node);
    assert_eq!(
        did(&lines),
        [
            (Kind::Mycelium, Did::Settled, Some(TOOK)),
            (Kind::Harness, Did::Asked, Some(TOOK)),
        ]
    );

    // A restart never settled is asked again only once its gap has
    // passed too: after seven asks that is 64 minutes, not the half
    // hour a trial may take.
    let played = PlayedMachine::new();
    played.names(Kind::Mycelium, MYCELIUM);
    played.keeps((Kind::Mycelium, MYCELIUM), 7, RESTARTING, 0);
    let within = i64::try_from(SETTLES_WITHIN.as_secs()).expect("a short time");
    let mut node = Fake::answering([]);
    let lines = played.follows(within, &mut node);
    assert_eq!(node.asked(), [], "{lines:?}");
    assert_eq!(
        lines[0].why.as_deref(),
        Some("it is asked again 64 minutes after its last ask")
    );
    let mut node = Fake::answering([restarting(MYCELIUM, 64 * 60)]);
    played.follows(64 * 60, &mut node);
    assert_eq!(node.asked(), [(Kind::Mycelium, MYCELIUM)]);
    assert_eq!(played.kept(Kind::Mycelium).asks, 8);
}

// A node asked to restart is down for its stop and its start, as long
// as minutes on a machine with a large store. Each run in that time
// failed for want of a node, though what was kept said why none
// answers: every good take read as failed runs on every machine.
#[test]
fn a_node_down_as_it_restarts_fails_no_run() {
    let played = PlayedMachine::new();
    played.names(Kind::Mycelium, MYCELIUM);
    played.names(Kind::Harness, HARNESS);
    played.follows(0, &mut Fake::answering([restarting(MYCELIUM, 0)]));
    let mut node = Fake::down();
    let lines = whole(follow(&played.given(60), &mut node));
    assert_eq!(
        did(&lines),
        [(Kind::Mycelium, Did::Nothing, Some(RESTARTING))],
        "what is kept says why no node answers"
    );
    assert!(!lines.iter().any(Line::failed), "{lines:?}");

    // Once its trial's time is up, a node that doesn't answer is one
    // that is down.
    let within = i64::try_from(SETTLES_WITHIN.as_secs()).expect("a short time");
    let late = follow(&played.given(within), &mut Fake::down());
    assert!(late.stopped.is_some(), "{late:?}");
    // As is one where nothing kept says it restarts.
    let played = PlayedMachine::new();
    played.names(Kind::Harness, HARNESS);
    let down = follow(&played.given(0), &mut Fake::down());
    assert!(down.stopped.is_some(), "{down:?}");

    // A build on trial that the node is started from is on trial
    // still: the harness waits as for any other.
    let played = PlayedMachine::new();
    played.names(Kind::Mycelium, MYCELIUM);
    played.names(Kind::Harness, HARNESS);
    played.follows(0, &mut Fake::answering([restarting(MYCELIUM, 0)]));
    let given = Given {
        own: Some(MYCELIUM.into()),
        ..played.given(60)
    };
    let mut node = Fake::answering([]);
    let lines = whole(follow(&given, &mut node));
    assert_eq!(
        did(&lines),
        [(Kind::Mycelium, Did::Nothing, Some(RESTARTING))]
    );
    assert_eq!(node.asked(), []);
}

// A path that was pointed back stayed so in what was kept and said
// though a hand took it after and its node said it took: the kept
// ending was read before the fact, against the order written down.
#[test]
fn a_newer_word_from_its_node_replaces_an_ending_kept() {
    let played = PlayedMachine::new();
    played.names(Kind::Mycelium, MYCELIUM);
    let back = taken(Kind::Mycelium, MYCELIUM, POINTED_BACK, 0);
    played.follows(60, &mut Fake::saying(back.clone()));
    assert_eq!(played.kept(Kind::Mycelium).ended, POINTED_BACK);

    let stood = taken(Kind::Mycelium, MYCELIUM, TOOK, 600);
    let mut node = Fake::saying(stood.clone());
    let lines = played.follows(660, &mut node);
    assert_eq!(did(&lines)[0], (Kind::Mycelium, Did::Settled, Some(TOOK)));
    let kept = played.kept(Kind::Mycelium);
    assert_eq!((kept.ended.as_str(), kept.at), (TOOK, at(600).to_string()));
    assert_eq!(
        node.asked(),
        [],
        "its node's word is kept, and nothing asked"
    );

    // Said once: the same word again settles nothing more.
    let lines = played.follows(720, &mut Fake::saying(stood));
    assert_eq!(did(&lines)[0], (Kind::Mycelium, Did::Nothing, Some(TOOK)));
    // And an older word replaces nothing.
    let lines = played.follows(780, &mut Fake::saying(back));
    assert_eq!(did(&lines)[0], (Kind::Mycelium, Did::Nothing, Some(TOOK)));

    // Each ending a fact says is the last word until a newer one.
    for ending in [UNPROVED, LET_GO] {
        let played = PlayedMachine::new();
        played.names(Kind::Mycelium, MYCELIUM);
        let said = taken(Kind::Mycelium, MYCELIUM, ending, 0);
        let lines = played.follows(60, &mut Fake::saying(said.clone()));
        assert_eq!(did(&lines)[0], (Kind::Mycelium, Did::Settled, Some(ending)));
        let mut node = Fake::saying(said);
        let lines = played.follows(7 * 24 * 3600, &mut node);
        assert_eq!(did(&lines)[0], (Kind::Mycelium, Did::Nothing, Some(ending)));
        assert_eq!(node.asked(), [], "{ending} isn't tried again");
    }
}

// The ask went out before anything was kept. A kept folder that read
// and wouldn't take writing then had its node asked every minute with
// no gap, and a run that ended mid-ask left nothing to say a build of
// mycelium might be on trial.
#[test]
fn an_ask_is_kept_before_its_node_is_asked() {
    let played = PlayedMachine::new();
    played.names(Kind::Harness, HARNESS);
    let mut node = Fake {
        watches: Some(played.kept_file(Kind::Harness)),
        ..Fake::answering([refused()])
    };
    played.follows(0, &mut node);
    let kept = node.watched[0].as_ref().expect("kept as the ask came");
    assert_eq!(
        (kept.asks, kept.ended.as_str(), kept.at.as_str()),
        (1, "asked", at(0).to_string().as_str())
    );
    assert_eq!(played.kept(Kind::Harness).ended, REFUSED, "then its answer");

    // Where nothing can be kept nothing is asked.
    if !rustix::process::geteuid().is_root() {
        use std::os::unix::fs::PermissionsExt as _;
        let played = PlayedMachine::new();
        played.names(Kind::Harness, HARNESS);
        let kept = played.0.path().join("kept");
        std::fs::create_dir(&kept).expect("a kept folder");
        let closed = std::fs::Permissions::from_mode(0o500);
        std::fs::set_permissions(&kept, closed).expect("closed to writing");
        let mut node = Fake::answering([refused()]);
        let ran = follow(&played.given(0), &mut node);
        assert!(ran.stopped.is_some(), "{ran:?}");
        assert_eq!(node.asked(), [], "its node is asked nothing");
    }

    // An ask whose answer was never kept is asked again at its gap.
    let played = PlayedMachine::new();
    played.names(Kind::Harness, HARNESS);
    played.keeps((Kind::Harness, HARNESS), 1, "asked", 0);
    let mut node = Fake::answering([]);
    played.follows(30, &mut node);
    assert_eq!(node.asked(), []);
    let mut node = Fake::answering([took(Kind::Harness, HARNESS, 60)]);
    played.follows(60, &mut node);
    assert_eq!(node.asked(), [(Kind::Harness, HARNESS)]);
    assert_eq!(played.kept(Kind::Harness).asks, 2);

    // Of mycelium, its node may have restarted on it: held as a trial.
    let played = PlayedMachine::new();
    played.names(Kind::Mycelium, MYCELIUM);
    played.names(Kind::Harness, HARNESS);
    played.keeps((Kind::Mycelium, MYCELIUM), 1, "asked", 0);
    let mut node = Fake::answering([]);
    let lines = played.follows(120, &mut node);
    assert_eq!(did(&lines), [(Kind::Mycelium, Did::Nothing, Some("asked"))]);
    assert_eq!(node.asked(), []);

    // What is kept and can't be read is nothing, and is kept over.
    let played = PlayedMachine::new();
    played.names(Kind::Harness, HARNESS);
    std::fs::create_dir(played.0.path().join("kept")).expect("a kept folder");
    std::fs::write(played.kept_file(Kind::Harness), "{").expect("half a line");
    let mut node = Fake::answering([took(Kind::Harness, HARNESS, 0)]);
    played.follows(0, &mut node);
    assert_eq!(node.asked(), [(Kind::Harness, HARNESS)]);
    assert_eq!(played.kept(Kind::Harness).ended, TOOK);
}

#[test]
fn a_line_and_what_is_kept_are_written_as_their_readers_read_them() {
    let played = PlayedMachine::new();
    played.names(Kind::Mycelium, MYCELIUM);
    played.names(Kind::Harness, HARNESS);
    let mut node = Fake::answering([refused(), took(Kind::Harness, HARNESS, 5)]);
    let lines = played.follows(0, &mut node);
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
        json!(played.kept(Kind::Harness)),
        json!({"kind": "harness", "sha": "0123abcd", "path": HARNESS, "asks": 1,
            "ended": "took", "at": at(5).to_string()})
    );
    let nothing = played.follows(1, &mut Fake::answering([]));
    assert_eq!(
        json!(nothing[0]),
        json!({"kind": "mycelium", "did": "nothing", "sha": "0123abcd", "path": MYCELIUM,
            "asks": 1, "ended": "refused",
            "why": "it is asked again 1 minutes after its last ask"})
    );
}

#[test]
fn a_run_that_stops_leaves_what_it_did_with_each_kind_it_reached() {
    // A node that is down stops a run at the first record that names a
    // build, with the kinds before it said.
    let played = PlayedMachine::new();
    played.names(Kind::Harness, HARNESS);
    let ran = follow(&played.given(0), &mut Fake::down());
    assert!(ran.stopped.is_some(), "{ran:?}");
    assert_eq!(
        did(&ran.lines),
        [(Kind::Mycelium, Did::Nothing, None)],
        "the kind before the one it stopped on"
    );

    if rustix::process::geteuid().is_root() {
        return;
    }
    // A take its node answered is said though the answer can't be
    // kept: the build was taken, whatever the run could write of it.
    let played = PlayedMachine::new();
    played.names(Kind::Harness, HARNESS);
    let mut node = Fake::answering([took(Kind::Harness, HARNESS, 0)]);
    let kept = played.0.path().join("kept");
    node.closes = Some(kept.clone());
    let ran = follow(&played.given(0), &mut node);
    // Opened again before anything is held to, so the temporary folder
    // goes with the ask kept in it however the case ends.
    let open = std::os::unix::fs::PermissionsExt::from_mode(0o700);
    std::fs::set_permissions(kept, open).expect("open to writing again");
    assert!(ran.stopped.is_some(), "an answer unkept stops it: {ran:?}");
    assert_eq!(
        did(&ran.lines),
        [
            (Kind::Mycelium, Did::Nothing, None),
            (Kind::Harness, Did::Asked, Some(TOOK))
        ],
        "and the take it asked is said all the same"
    );
    assert_eq!(node.asked(), [(Kind::Harness, HARNESS)]);
}
