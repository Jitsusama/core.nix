//! The sends a node has in hand: a send taken and carried on apart
//! from its asker, one stream a machine at a time, counted among
//! what its machine holds, and taken only where its carry is marked
//! as going to the machine. Each stream lands on a machine under a
//! temporary folder, once the case lets its dial through.

use std::fs;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::{Duration, SystemTime};

use tokio::sync::Semaphore;

use super::super::dialled::How;
use super::super::ground::Machine;
use super::super::landing::land;
use super::super::resumed::{Dialled, Dials, Undialled};
use super::super::sending::Fared;
use super::super::sends::{IN_HAND_MOST, OVER_KEPT, Of, Sends};
use super::super::unsent;
use super::{QUEST, SESSION, Tern, bytes};
use crate::hold::in_hand;
use crate::share::tree::content;

mod carried_again;
mod handed;
mod kept_answers;

/// Kestrel, which sends: its scratch and its folder of holds under
/// a temporary folder, the machines it sends to, and what its dials
/// came to.
struct Kestrel {
    disk: Tern,
    held: PathBuf,
    sends: Arc<Sends>,
    /// The two machines it sends to.
    tern: Arc<Far>,
    osprey: Arc<Far>,
    /// A dial goes through once the case gives it leave.
    leave: Arc<Semaphore>,
    /// Each dial begun, by its session and its machine.
    dialled: Arc<Mutex<Vec<(String, String)>>>,
}

/// A machine sent to: where it lands, and what its landing end holds
/// for as long as it runs, as the process a stream starts there
/// holds its machine's one stream from kestrel until it has ended.
struct Far {
    disk: Tern,
    lands: Arc<tokio::sync::Mutex<()>>,
}

impl Far {
    fn new() -> Arc<Self> {
        Arc::new(Self {
            disk: Tern::new(),
            lands: Arc::default(),
        })
    }
}

/// What dials one send's streams in a case: a stream that lands, once
/// the case gives a dial leave, or none where the case keeps no way.
struct Way {
    of: (String, String),
    far: Arc<Far>,
    leave: Arc<Semaphore>,
    dialled: Arc<Mutex<Vec<(String, String)>>>,
    kept: bool,
}

impl Dials for Way {
    async fn dial(&self) -> Result<Dialled, Undialled> {
        (self.dialled.lock().expect("the dials")).push(self.of.clone());
        if !self.kept {
            return Err(Undialled::NoWay);
        }
        let leave = self.leave.acquire().await.expect("leave is never closed");
        leave.forget();
        let (near, far) = tokio::io::duplex(64 * 1024);
        let (reading, writing) = tokio::io::split(near);
        let (far_reading, far_writing) = tokio::io::split(far);
        // A login takes longer than the stream before it took to end.
        let landing = Arc::clone(&self.far.lands).lock_owned().await;
        let far = Arc::clone(&self.far);
        tokio::spawn(async move {
            let _landing = landing;
            land(&far.disk, "kestrel.example", far_reading, far_writing)
                .await
                .expect("the stream itself held");
        });
        Ok(Dialled {
            reading: Box::new(reading),
            writing: Box::new(writing),
            answered: Box::new(|| ()),
            ended: Box::pin(async { How::Otherwise }),
        })
    }
}

impl Kestrel {
    fn new() -> Self {
        let disk = Tern::new();
        Self {
            held: disk.state.join("held"),
            disk,
            sends: Arc::default(),
            tern: Far::new(),
            osprey: Far::new(),
            leave: Arc::new(Semaphore::new(0)),
            dialled: Arc::default(),
        }
    }

    /// The folder kestrel's own handover of the cases' quest is.
    fn handover(&self) -> PathBuf {
        self.disk.scratch.join(QUEST).join("handover/kestrel")
    }

    /// Has kestrel hold `parts` as the parts of `session`, each in
    /// its file, and the done file that names them, which each
    /// machine sent to holds too.
    fn holds(&self, session: &str, parts: &[&[u8]]) {
        let said = self.disk.done_of("kestrel", session, parts);
        self.tern.disk.done_of("kestrel", session, parts);
        self.osprey.disk.done_of("kestrel", session, parts);
        let folder = self.disk.bulk("kestrel");
        fs::create_dir_all(&folder).expect("its parts' folder is made");
        for (part, bytes) in said.iter().zip(parts) {
            fs::write(folder.join(&part.file), bytes).expect("a part is written");
        }
    }

    /// Marks the carry of `session` as going to `to`, for its done
    /// file as it stands, as a carry's share step does.
    fn going(&self, session: &str, to: &str) {
        let done = fs::read(self.handover().join(format!("{session}.done.json")));
        let hash = content(&done.expect("its done file")).hash;
        self.marked(session, &format!("{session}\n{to}\n{hash}\n"));
    }

    /// Lays `said` as the mark of where the carry of `session` goes.
    fn marked(&self, session: &str, said: &str) {
        fs::write(self.handover().join(format!("{session}.going")), said).expect("a mark");
    }

    /// Asks kestrel's node to send `session` to `to`, over a way it
    /// keeps where `kept`.
    async fn asked(&self, session: &str, to: &str, kept: bool) -> Result<Vec<Fared>, String> {
        self.takes(of(session, to), kept).await
    }

    /// Asks kestrel's node for the send `of`, over a way it keeps
    /// where `kept`.
    async fn takes(&self, of: Of, kept: bool) -> Result<Vec<Fared>, String> {
        let ground = Machine {
            here: "kestrel.example".to_owned(),
            scratch: self.disk.scratch.clone(),
            state: self.disk.state.clone(),
        };
        let way = Way {
            of: (of.session.clone(), of.to.clone()),
            far: Arc::clone(if of.to == "osprey" {
                &self.osprey
            } else {
                &self.tern
            }),
            leave: Arc::clone(&self.leave),
            dialled: Arc::clone(&self.dialled),
            kept,
        };
        let sends = Arc::clone(&self.sends);
        sends.take(ground, self.held.clone(), of, way).await
    }

    /// As [`Self::asked`], over a way kestrel keeps.
    async fn sends(&self, session: &str, to: &str) -> Result<Vec<Fared>, String> {
        self.asked(session, to, true).await
    }

    /// The dials begun so far, each by its session.
    fn dialled(&self) -> Vec<String> {
        let dialled = self.dialled.lock().expect("the dials");
        dialled.iter().map(|(session, _)| session.clone()).collect()
    }

    /// How the parts of `session` sent to `to` fare, as kestrel's
    /// node says them.
    fn fared(&self, session: &str, to: &str) -> Option<Vec<Fared>> {
        self.sends.fared(&of(session, to))
    }

    /// Whether each part of `session` sent to `to` landed.
    fn landed(&self, session: &str, to: &str) -> bool {
        let fared = self.fared(session, to);
        fared.is_some_and(|parts| parts.iter().all(|part| part.landed.is_some()))
    }
}

/// The send of `session` of the cases' quest to `to`.
fn of(session: &str, to: &str) -> Of {
    Of {
        quest: QUEST.to_owned(),
        session: session.to_owned(),
        to: to.to_owned(),
        pass: None,
    }
}

/// How long a case waits for what a send it started brings about: far
/// more than a send among folders takes on a busy machine, so only one
/// that never comes runs it out.
const PATIENCE: Duration = Duration::from_secs(120);

/// Waits until `holds`, which what a case started brings about apart
/// from it; a case that waited [`PATIENCE`] for it fails, saying
/// `what` never came.
async fn until(what: &str, holds: impl Fn() -> bool) {
    let came = async {
        while !holds() {
            tokio::task::yield_now().await;
        }
    };
    assert!(
        tokio::time::timeout(PATIENCE, came).await.is_ok(),
        "two minutes on, {what}"
    );
}

/// `fared`, each part by its file, the bytes sent and whether it
/// landed or was given up.
fn said(fared: &[Fared]) -> Vec<(&str, u64, bool, Option<&str>)> {
    let mut said = Vec::new();
    for part in fared {
        let refused = part.refused.as_deref();
        said.push((
            part.file.as_str(),
            part.sent,
            part.landed.is_some(),
            refused,
        ));
    }
    said
}

#[tokio::test]
async fn a_send_taken_is_answered_unsent_and_lands_apart_from_its_asker_counted_as_held() {
    let kestrel = Kestrel::new();
    let (first, second) = (bytes(70_000), bytes(77));
    kestrel.holds(SESSION, &[&first, &second]);
    kestrel.going(SESSION, "tern");
    assert_eq!(
        in_hand::counted(&kestrel.held),
        0,
        "the case began with work in hand"
    );

    let taken = kestrel.sends(SESSION, "tern").await;

    let taken = taken.expect("a send whose carry goes to tern is taken");
    assert_eq!(
        said(&taken),
        [
            ("0193-ab.scratch.1.tar", 0, false, None),
            ("0193-ab.scratch.2.tar", 0, false, None),
        ],
        "a send taken says other than each part its done file names, nothing sent yet"
    );
    assert_eq!(
        (taken[0].bytes, taken[1].bytes),
        (70_000, 77),
        "a send taken says each part's bytes otherwise than its done file does"
    );
    until("no stream was dialled for the send taken", || {
        !kestrel.dialled().is_empty()
    })
    .await;
    assert_eq!(
        (in_hand::counted(&kestrel.held), kestrel.sends.in_hand()),
        (1, 1),
        "a send whose stream is still dialled isn't counted once among what kestrel holds"
    );

    kestrel.leave.add_permits(1);
    until("the send's parts never landed", || {
        kestrel.landed(SESSION, "tern")
    })
    .await;

    let laid = kestrel.tern.disk.bulk("kestrel");
    assert_eq!(
        fs::read(laid.join("0193-ab.scratch.1.tar")).ok(),
        Some(first),
        "the first part lies otherwise on tern than kestrel held it"
    );
    assert_eq!(
        fs::read(laid.join("0193-ab.scratch.2.tar")).ok(),
        Some(second),
        "the second part lies otherwise on tern than kestrel held it"
    );
    until("the send that landed stayed counted as held", || {
        in_hand::counted(&kestrel.held) == 0 && kestrel.sends.in_hand() == 0
    })
    .await;
}

// One stream at a time goes to a machine, since its landing end takes
// one from a machine: a second session's parts wait behind the
// first's, taken all the same, and a send to another machine waits
// behind neither.
#[tokio::test]
async fn a_second_sessions_send_to_one_machine_is_taken_and_waits_behind_the_first() {
    let kestrel = Kestrel::new();
    for session in [SESSION, "0194-cd", "0195-ef"] {
        kestrel.holds(session, &[&bytes(5_000)]);
    }
    kestrel.going(SESSION, "tern");
    kestrel.going("0194-cd", "tern");
    kestrel.going("0195-ef", "osprey");

    let first = kestrel.sends(SESSION, "tern").await;
    let second = kestrel.sends("0194-cd", "tern").await;
    let elsewhere = kestrel.sends("0195-ef", "osprey").await;

    assert!(first.is_ok(), "the first send isn't taken: {first:?}");
    assert_eq!(
        second.as_deref().map(said),
        Ok(vec![("0194-cd.scratch.1.tar", 0, false, None)]),
        "a second session's send to tern isn't taken with its part unsent"
    );
    assert!(
        elsewhere.is_ok(),
        "a send to osprey isn't taken: {elsewhere:?}"
    );
    until("the send to osprey waited behind those to tern", || {
        kestrel.dialled().len() == 2
    })
    .await;
    assert_eq!(
        (kestrel.dialled(), in_hand::counted(&kestrel.held)),
        (vec![SESSION.to_owned(), "0195-ef".to_owned()], 3),
        "the second session's stream was dialled while the first's was, or a send that \
         waits isn't counted among what kestrel holds"
    );

    // Leave for two dials: the first to tern and the one to osprey.
    kestrel.leave.add_permits(2);
    until("the second session's stream was never dialled", || {
        kestrel.dialled().len() == 3
    })
    .await;
    assert!(
        kestrel.landed(SESSION, "tern"),
        "the second session's stream was dialled before the first's parts landed"
    );
    assert_eq!(
        kestrel.fared("0194-cd", "tern").as_deref().map(said),
        Some(vec![("0194-cd.scratch.1.tar", 0, false, None)]),
        "a send that waited says more than its part unsent before its stream is let through"
    );
    kestrel.leave.add_permits(1);
    until("the second session's part never landed", || {
        kestrel.landed("0194-cd", "tern")
    })
    .await;
    until("the part sent to osprey never landed", || {
        kestrel.landed("0195-ef", "osprey")
    })
    .await;
}

#[tokio::test]
async fn a_send_asked_again_starts_nothing_while_it_is_in_hand_or_once_it_landed() {
    let kestrel = Kestrel::new();
    kestrel.holds(SESSION, &[&bytes(900)]);
    kestrel.going(SESSION, "tern");

    let first = kestrel.sends(SESSION, "tern").await;
    until("no stream was dialled for the send taken", || {
        !kestrel.dialled().is_empty()
    })
    .await;
    let again = kestrel.sends(SESSION, "tern").await;

    assert_eq!(
        again, first,
        "a send asked again while in hand is answered otherwise"
    );
    assert_eq!(
        (kestrel.sends.in_hand(), in_hand::counted(&kestrel.held)),
        (1, 1),
        "a send asked again while in hand is counted twice"
    );

    kestrel.leave.add_permits(8);
    until("the send's part never landed", || {
        kestrel.landed(SESSION, "tern")
    })
    .await;
    until("the send that landed stayed in hand", || {
        kestrel.sends.in_hand() == 0
    })
    .await;
    // Its carry's mark is gone, as where its session started on tern
    // and the harness there took its parts away: asked again, the
    // send is answered as it landed, and nothing is read or dialled.
    fs::remove_file(kestrel.handover().join(format!("{SESSION}.going"))).expect("the mark goes");
    let after = kestrel.sends(SESSION, "tern").await;

    assert_eq!(
        after.as_deref().map(said),
        Ok(vec![("0193-ab.scratch.1.tar", 900, true, None)]),
        "a send asked again once it landed is answered otherwise than as landed"
    );
    assert_eq!(
        kestrel.dialled(),
        [SESSION],
        "a send asked again dialled a stream of its own"
    );
}

#[tokio::test]
async fn a_send_given_up_is_begun_again_as_it_is_asked_again() {
    let kestrel = Kestrel::new();
    kestrel.holds(SESSION, &[&bytes(900)]);
    kestrel.going(SESSION, "tern");

    let unlinked = kestrel.asked(SESSION, "tern", false).await;
    assert!(
        unlinked.is_ok(),
        "a send with no way to tern isn't taken: {unlinked:?}"
    );
    until("the send with no way to tern was never given up", || {
        kestrel.sends.in_hand() == 0
    })
    .await;
    assert_eq!(
        kestrel.fared(SESSION, "tern").as_deref().map(said),
        Some(vec![(
            "0193-ab.scratch.1.tar",
            0,
            false,
            Some(unsent::no_way("tern").as_str())
        )]),
        "a send no stream could be dialled for isn't given up in the sender's words"
    );

    kestrel.leave.add_permits(1);
    let again = kestrel.sends(SESSION, "tern").await;

    assert_eq!(
        again.as_deref().map(said),
        Ok(vec![("0193-ab.scratch.1.tar", 0, false, None)]),
        "a send given up and asked again isn't taken afresh"
    );
    until("the send begun again never landed", || {
        kestrel.landed(SESSION, "tern")
    })
    .await;
    assert_eq!(
        kestrel.dialled(),
        [SESSION, SESSION],
        "it was dialled otherwise"
    );
}

// The share sends a worker a carry's files only where the carry's
// mark names the worker for the done file as it stands. A session's
// parts go on that word and no wider one, so whatever asks a node to
// send them sends a scratch nowhere its done file wasn't bound.
#[tokio::test]
async fn a_send_is_taken_only_where_its_carry_is_marked_as_going_to_the_machine() {
    let kestrel = Kestrel::new();
    kestrel.holds(SESSION, &[&bytes(900)]);
    let not_going = Err(unsent::not_going("kestrel", SESSION, "tern"));

    let unmarked = kestrel.sends(SESSION, "tern").await;
    assert_eq!(
        unmarked, not_going,
        "a send of a session no carry marked is taken"
    );

    kestrel.going(SESSION, "osprey");
    let elsewhere = kestrel.sends(SESSION, "tern").await;
    assert_eq!(
        elsewhere, not_going,
        "a send to a machine its carry doesn't go to is taken"
    );

    kestrel.going(SESSION, "tern");
    let done = kestrel.handover().join(format!("{SESSION}.done.json"));
    let mut written = fs::read_to_string(&done).expect("its done file");
    written.push('\n');
    fs::write(&done, written).expect("the done file is written again");
    let stale = kestrel.sends(SESSION, "tern").await;
    assert_eq!(
        stale, not_going,
        "a mark of a done file written since takes a send"
    );

    // Written the same byte for byte after its mark, the done file
    // is still another carry's: the mark is older than it.
    kestrel.going(SESSION, "tern");
    let mark = fs::File::options()
        .write(true)
        .open(kestrel.handover().join(format!("{SESSION}.going")));
    let long_ago = SystemTime::now() - Duration::from_secs(3600);
    (mark.and_then(|mark| mark.set_modified(long_ago))).expect("the mark is made an hour old");
    let older = kestrel.sends(SESSION, "tern").await;
    assert_eq!(
        older, not_going,
        "a mark older than its done file takes a send"
    );

    assert_eq!(
        (
            kestrel.dialled(),
            in_hand::counted(&kestrel.held),
            kestrel.fared(SESSION, "tern")
        ),
        (Vec::new(), 0, None),
        "a send refused dialled a stream, was counted as held, or is answered for after"
    );

    kestrel.going(SESSION, "tern");
    let marked = kestrel.sends(SESSION, "tern").await;
    assert!(
        marked.is_ok(),
        "a send its carry's mark names tern for isn't taken: {marked:?}"
    );
}

#[tokio::test]
async fn a_send_out_of_shape_or_of_a_done_file_that_names_no_parts_is_refused_in_words() {
    let kestrel = Kestrel::new();
    kestrel.holds(SESSION, &[&bytes(900)]);
    kestrel.going(SESSION, "tern");
    let no_send = Err(unsent::no_send_said("kestrel"));

    for (session, to) in [
        ("../0193-ab", "tern"),
        (SESSION, "tern/skiff"),
        ("", "tern"),
        (SESSION, ""),
    ] {
        let asked = kestrel.sends(session, to).await;
        assert_eq!(
            asked, no_send,
            "a send of {session:?} to {to:?} is read as one"
        );
    }
    let climbing = Of {
        quest: "..".to_owned(),
        ..of(SESSION, "tern")
    };
    let way = Way {
        of: (SESSION.to_owned(), "tern".to_owned()),
        far: Arc::clone(&kestrel.tern),
        leave: Arc::clone(&kestrel.leave),
        dialled: Arc::clone(&kestrel.dialled),
        kept: true,
    };
    let ground = Machine {
        here: "kestrel.example".to_owned(),
        scratch: kestrel.disk.scratch.clone(),
        state: kestrel.disk.state.clone(),
    };
    let sends = Arc::clone(&kestrel.sends);
    let asked = sends
        .take(ground, kestrel.held.clone(), climbing, way)
        .await;
    assert_eq!(
        asked, no_send,
        "a send of a quest named `..` is read as one"
    );

    // A done file as a session writes one whose scratch fits the one
    // archive: it names no parts, so there is none to send.
    let whole = serde_json::json!({"session": "0194-cd", "scratch": {"file": "0194-cd.tar"}});
    let done = kestrel.handover().join("0194-cd.done.json");
    fs::write(done, whole.to_string()).expect("a done file");
    kestrel.going("0194-cd", "tern");
    let partless = kestrel.sends("0194-cd", "tern").await;
    assert_eq!(
        partless,
        Err(unsent::no_parts_said("kestrel", "0194-cd")),
        "a send of a session whose done file names no parts is taken"
    );
    assert_eq!(
        kestrel.dialled(),
        Vec::<String>::new(),
        "a send refused dialled a stream"
    );
}

#[tokio::test]
async fn no_more_sends_are_taken_than_a_node_has_in_hand_at_once() {
    let kestrel = Kestrel::new();
    let session = |number: usize| format!("0200-{number}");
    for number in 0..=IN_HAND_MOST {
        kestrel.holds(&session(number), &[&bytes(10)]);
        kestrel.going(&session(number), "tern");
    }
    for number in 0..IN_HAND_MOST {
        let taken = kestrel.sends(&session(number), "tern").await;
        assert!(
            taken.is_ok(),
            "send {number} of {IN_HAND_MOST} isn't taken: {taken:?}"
        );
    }

    let past = kestrel.sends(&session(IN_HAND_MOST), "tern").await;

    assert_eq!(
        past,
        Err(unsent::in_hand_most("kestrel")),
        "a send past the most a node has in hand is taken"
    );
    kestrel.leave.add_permits(1);
    until("the first send never ended", || {
        kestrel.sends.in_hand() < IN_HAND_MOST
    })
    .await;
    let after = kestrel.sends(&session(IN_HAND_MOST), "tern").await;
    assert!(
        after.is_ok(),
        "a send asked once one ended isn't taken: {after:?}"
    );
}

// How a send fared is kept in the node's memory, so it is bounded:
// the one that ended first is forgotten once more than the bound
// are over. Each here is given up at its first dial, for want of a
// way.
#[tokio::test]
async fn a_send_is_answered_for_until_as_many_as_are_kept_ended_after_it() {
    let kestrel = Kestrel::new();
    assert_eq!(
        kestrel.fared(SESSION, "tern"),
        None,
        "a send never asked is answered for"
    );
    let session = |number: usize| format!("0300-{number}");
    for number in 0..=OVER_KEPT {
        kestrel.holds(&session(number), &[&bytes(10)]);
        kestrel.going(&session(number), "tern");
        let taken = kestrel.asked(&session(number), "tern", false).await;
        assert!(taken.is_ok(), "send {number} isn't taken: {taken:?}");
        until("a send with no way to tern was never given up", || {
            kestrel.sends.in_hand() == 0
        })
        .await;
    }

    assert_eq!(
        (
            kestrel.fared(&session(0), "tern").is_some(),
            kestrel.fared(&session(1), "tern").is_some(),
        ),
        (false, true),
        "the send that ended first isn't the one forgotten past {OVER_KEPT} over"
    );
    until("a send that was given up stayed counted as held", || {
        in_hand::counted(&kestrel.held) == 0
    })
    .await;
}
