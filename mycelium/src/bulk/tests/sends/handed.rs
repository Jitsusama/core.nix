//! The one file an act handed its asker, among the sends a node has
//! in hand: taken with no carry's mark read, sent from the folder
//! its run left it in to where a session awaits it, counted among
//! what the machine holds, refused while a file of its name is in
//! hand and begun anew once that one is over; and what is left to
//! the send is kept until it is over and no longer.

use std::fs;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use super::super::super::lines::sum_of;
use super::super::super::sending::{Fared, Sending};
use super::super::super::sends::IN_HAND_MOST;
use super::super::super::unsent;
use super::super::{QUEST, bytes};
use super::{Kestrel, Way, said, until};
use crate::hold::in_hand;

/// The name the cases' file is handed by, and its file on a stream.
const NAME: &str = "0a1b2c3d.bundle";
const FILE: &str = "0a1b2c3d.bundle.handed";

/// What a case leaves to a send until it is over: the folder the
/// file lies in, which goes with this, and whether this went.
struct Left {
    _folder: tempfile::TempDir,
    went: Arc<AtomicBool>,
}

impl Drop for Left {
    fn drop(&mut self) {
        self.went.store(true, Ordering::Relaxed);
    }
}

impl Kestrel {
    /// Has an act on kestrel hand `held` by the name `name`, for the
    /// cases' quest on `to`, and gives how kestrel's node took it
    /// with whether what was left to the send went.
    async fn hands(
        &self,
        name: &str,
        held: &[u8],
        to: &str,
    ) -> (Result<Vec<Fared>, String>, Arc<AtomicBool>) {
        fs::create_dir_all(&self.disk.state).expect("kestrel's state is made");
        let folder = tempfile::tempdir_in(&self.disk.state).expect("a run's folder");
        fs::write(folder.path().join(name), held).expect("the run leaves its file");
        let file = (name, held.len() as u64, sum_of(held));
        let sending = Sending::handed(
            ("kestrel.example", to),
            QUEST,
            (file.0, file.1, &file.2),
            folder.path().to_owned(),
        )
        .expect("a file of a plain name is shaped");
        let way = Way {
            of: (format!("{name}.handed"), to.to_owned()),
            far: Arc::clone(&self.tern),
            leave: Arc::clone(&self.leave),
            dialled: Arc::clone(&self.dialled),
            kept: true,
        };
        let went = Arc::new(AtomicBool::new(false));
        let left = Left {
            _folder: folder,
            went: Arc::clone(&went),
        };
        let sends = Arc::clone(&self.sends);
        let taken = sends.hand(sending, self.held.clone(), left, way).await;
        (taken, went)
    }
}

// No carry said this file and no mark names where it goes: the node
// that ran the act says both, so the send is taken on its word, and
// the landing end takes it on a session's.
#[tokio::test]
async fn a_file_an_act_handed_is_sent_with_no_carrys_mark_to_where_a_session_awaits_it() {
    let kestrel = Kestrel::new();
    let held = bytes(70_000);
    kestrel.tern.disk.awaits("kestrel", NAME, "70000\n");

    let (taken, went) = kestrel.hands(NAME, &held, "tern").await;

    assert_eq!(
        taken.as_deref().map(said),
        Ok(vec![(FILE, 0, false, None)]),
        "a file handed isn't taken as a send of one part, nothing sent yet"
    );
    until("no stream was dialled for the file handed", || {
        !kestrel.dialled().is_empty()
    })
    .await;
    assert_eq!(
        (in_hand::counted(&kestrel.held), kestrel.sends.in_hand()),
        (1, 1),
        "a file whose stream is still dialled isn't counted once among what kestrel holds"
    );
    assert!(
        !went.load(Ordering::Relaxed),
        "what was left to the send went while it was in hand"
    );

    kestrel.leave.add_permits(1);
    until("the file handed never landed", || {
        kestrel.landed(FILE, "tern")
    })
    .await;

    assert_eq!(
        fs::read(kestrel.tern.disk.bulk("kestrel").join(FILE)).ok(),
        Some(held),
        "the file lies otherwise on tern than the act left it"
    );
    until("what was left to a send that landed stayed", || {
        went.load(Ordering::Relaxed)
            && in_hand::counted(&kestrel.held) == 0
            && kestrel.sends.in_hand() == 0
    })
    .await;
}

// Each run of an act leaves a file of its own, so one handed by a
// name that is still crossing is not the file its asker's run wrote:
// it is refused, and what was left to it goes at once. Once the
// first is over, landed or not, the next of that name is sent.
#[tokio::test]
async fn a_file_handed_again_is_refused_while_the_first_is_in_hand_and_sent_anew_once_it_is_over() {
    let kestrel = Kestrel::new();
    let (first, second) = (bytes(900), bytes(1200));
    kestrel.tern.disk.awaits("kestrel", NAME, "2000\n");

    let (taken, _) = kestrel.hands(NAME, &first, "tern").await;
    assert!(taken.is_ok(), "the first file isn't taken: {taken:?}");
    until("no stream was dialled for the first file", || {
        !kestrel.dialled().is_empty()
    })
    .await;
    let (again, went) = kestrel.hands(NAME, &second, "tern").await;

    assert_eq!(
        again,
        Err(unsent::handed_in_hand("kestrel", FILE, "tern")),
        "a file handed by a name still in hand is taken"
    );
    assert!(
        went.load(Ordering::Relaxed),
        "what was left to a send that was refused stayed"
    );
    assert_eq!(
        (kestrel.sends.in_hand(), in_hand::counted(&kestrel.held)),
        (1, 1),
        "a file refused is counted as in hand"
    );

    kestrel.leave.add_permits(8);
    until("the first file never landed", || {
        kestrel.landed(FILE, "tern") && kestrel.sends.in_hand() == 0
    })
    .await;
    let (anew, _) = kestrel.hands(NAME, &second, "tern").await;

    assert_eq!(
        anew.as_deref().map(said),
        Ok(vec![(FILE, 0, false, None)]),
        "a file handed once the first of its name landed isn't sent anew"
    );
    let laid = kestrel.tern.disk.bulk("kestrel").join(FILE);
    until("the second file never took the first one's place", || {
        kestrel.landed(FILE, "tern") && fs::read(&laid).ok().as_ref() == Some(&second)
    })
    .await;
}

#[tokio::test]
async fn no_file_is_handed_past_the_most_sends_a_node_has_in_hand() {
    let kestrel = Kestrel::new();
    for number in 0..IN_HAND_MOST {
        let (taken, _) = kestrel
            .hands(&format!("{number:04}.bundle"), &bytes(10), "tern")
            .await;
        assert!(
            taken.is_ok(),
            "file {number} of {IN_HAND_MOST} isn't taken: {taken:?}"
        );
    }

    let (past, went) = kestrel.hands(NAME, &bytes(10), "tern").await;

    assert_eq!(
        past,
        Err(unsent::in_hand_most("kestrel")),
        "a file past the most a node has in hand is taken"
    );
    assert!(
        went.load(Ordering::Relaxed),
        "what was left to a send past the most stayed"
    );
}
