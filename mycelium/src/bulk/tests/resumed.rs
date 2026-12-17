//! A send carried on over one stream after another: when it dials
//! again, how long it waits, and what ends it in words. Its waits
//! run on a clock the cases hold still, so none waits on anything.

use std::collections::VecDeque;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

use tokio::io::BufReader;
use tokio::time::Instant;

use super::super::landing::land;
use super::super::lines::{self, Answered, Sent, sum_of};
use super::super::resumed::{Dialled, Dials, Undialled, sent};
use super::super::{refusals, unsent};
use super::sent::{Kestrel, fared};
use super::{Tern, bytes};
use crate::link::dial::bulk::Unborne;

/// What the next dial of a case comes to.
enum Next {
    /// No stream, for this.
    None(Undialled),
    /// A stream that ends with nothing answered.
    Ends,
    /// One that ends so, its far machine's node having refused the
    /// ask as one it doesn't know.
    Unasked,
    /// One whose landing end says it holds this much of the part
    /// staged, and ends.
    Staged(u64),
    /// One whose landing end refuses in these words, and ends.
    Refuses(String),
    /// One tern lands.
    Lands,
}

/// The ways of a case: what each dial comes to, in turn, with when
/// each was dialled and how many answers were told.
struct Ways {
    nexts: Mutex<VecDeque<Next>>,
    began: Instant,
    dialled: Mutex<Vec<u64>>,
    answered: Arc<AtomicUsize>,
    tern: Arc<Tern>,
}

impl Ways {
    fn of(nexts: impl IntoIterator<Item = Next>) -> Self {
        Self {
            nexts: Mutex::new(nexts.into_iter().collect()),
            began: Instant::now(),
            dialled: Mutex::default(),
            answered: Arc::default(),
            tern: Arc::new(Tern::new()),
        }
    }

    /// How many seconds into the case each dial came.
    fn dialled(&self) -> Vec<u64> {
        self.dialled.lock().expect("the dials").clone()
    }

    /// What the next dial comes to, its far end started where it
    /// has one.
    fn next(&self) -> Result<Dialled, Undialled> {
        let at = self.began.elapsed().as_secs();
        self.dialled.lock().expect("the dials").push(at);
        let next = (self.nexts.lock().expect("what is next"))
            .pop_front()
            .expect("a dial the case foresaw");
        let (near, far) = tokio::io::duplex(64 * 1024);
        let (reading, writing) = tokio::io::split(near);
        let (far_reading, mut far_writing) = tokio::io::split(far);
        let mut unasked = false;
        match next {
            Next::None(why) => return Err(why),
            Next::Ends => {}
            Next::Unasked => unasked = true,
            Next::Staged(staged) => {
                tokio::spawn(async move {
                    let mut said = BufReader::new(far_reading);
                    let _: Option<Sent> = lines::read(&mut said).await.ok().flatten();
                    let _ = lines::write(&mut far_writing, &Answered::Staged(staged)).await;
                });
            }
            Next::Refuses(why) => {
                tokio::spawn(async move {
                    let _ = lines::write(&mut far_writing, &Answered::Refused(why)).await;
                });
            }
            Next::Lands => {
                let tern = Arc::clone(&self.tern);
                tokio::spawn(async move {
                    land(&*tern, "kestrel.example", far_reading, far_writing)
                        .await
                        .expect("the stream itself held");
                });
            }
        }
        let answered = Arc::clone(&self.answered);
        Ok(Dialled {
            reading: Box::new(reading),
            writing: Box::new(writing),
            answered: Box::new(move || {
                answered.fetch_add(1, Ordering::Relaxed);
            }),
            unasked: Box::pin(async move { unasked }),
        })
    }
}

impl Dials for Ways {
    fn dial(&self) -> impl Future<Output = Result<Dialled, Undialled>> + Send {
        std::future::ready(self.next())
    }
}

#[tokio::test(start_paused = true)]
async fn a_send_no_stream_can_be_dialled_for_is_given_up_at_once_in_words() {
    let none = [
        (Undialled::NoWay, unsent::no_way("tern")),
        (
            Undialled::Unborne(Unborne::KeepsCopies),
            unsent::no_way("tern"),
        ),
        (
            Undialled::Unborne(Unborne::Unproved),
            unsent::unproved("tern"),
        ),
        (
            Undialled::Unborne(Unborne::ByProgram),
            unsent::by_program("tern"),
        ),
    ];

    for (why, words) in none {
        let (_kestrel, _, mut sending) = Kestrel::holding(&[&bytes(40), &bytes(50)]);
        let ways = Ways::of([Next::None(why)]);

        sent(&mut sending, &ways).await;

        assert_eq!(ways.dialled(), [0], "dialled once, and no more");
        assert_eq!(
            fared(&sending),
            [(0, None, Some(words)), (0, None, None)],
            "its first part given up in words, the second neither sent nor given up"
        );
    }
}

#[tokio::test(start_paused = true)]
async fn an_ended_stream_is_dialled_again_after_a_doubling_wait_and_the_fifth_ends_the_send() {
    let (_kestrel, said, mut sending) = Kestrel::holding(&[&bytes(40)]);
    let cant_start = Undialled::Failed("ssh isn't there".to_owned());
    let ways = Ways::of([
        Next::Ends,
        Next::None(cant_start),
        Next::Ends,
        Next::Ends,
        Next::Ends,
    ]);

    sent(&mut sending, &ways).await;

    assert_eq!(
        ways.dialled(),
        [0, 5, 15, 35, 75],
        "5, 10, 20 and 40 seconds after one that ended, a program that didn't start among them"
    );
    assert_eq!(
        fared(&sending),
        [(0, None, Some(unsent::ended_often("tern", &said[0].file)))]
    );
    assert_eq!(ways.answered.load(Ordering::Relaxed), 0, "nothing answered");
}

#[tokio::test(start_paused = true)]
async fn a_stream_that_staged_more_begins_the_count_again() {
    let held = bytes(100);
    let (_kestrel, _, mut sending) = Kestrel::holding(&[&held]);
    let ways = Ways::of([
        Next::Ends,
        Next::Ends,
        Next::Ends,
        Next::Ends,
        Next::Staged(10),
        Next::Ends,
        Next::Lands,
    ]);
    ways.tern.done("kestrel", &[&held]);

    sent(&mut sending, &ways).await;

    assert_eq!(
        ways.dialled(),
        [0, 5, 15, 35, 75, 80, 90],
        "the fifth staged more, so the sixth comes 5 seconds on and the send goes on"
    );
    assert_eq!(fared(&sending), [(100, Some(sum_of(&held)), None)]);
    assert_eq!(
        ways.answered.load(Ordering::Relaxed),
        3,
        "what dialled is told of each answer: one staged, then staged and landed on tern"
    );
}

#[tokio::test(start_paused = true)]
async fn a_node_from_before_the_bulk_ask_ends_the_send_at_its_first_stream() {
    let (_kestrel, _, mut sending) = Kestrel::holding(&[&bytes(40)]);
    let ways = Ways::of([Next::Unasked]);

    sent(&mut sending, &ways).await;

    assert_eq!(ways.dialled(), [0], "no stream after it");
    assert_eq!(fared(&sending), [(0, None, Some(unsent::old_node("tern")))]);
}

#[tokio::test(start_paused = true)]
async fn a_refusal_ends_the_send_and_no_stream_is_dialled_after_it() {
    let (_kestrel, _, mut sending) = Kestrel::holding(&[&bytes(40)]);
    let taken = refusals::all_taken("tern");
    let ways = Ways::of([Next::Refuses(taken.clone())]);

    sent(&mut sending, &ways).await;

    assert_eq!(ways.dialled(), [0], "no stream after it");
    assert_eq!(fared(&sending), [(0, None, Some(taken))]);
}
