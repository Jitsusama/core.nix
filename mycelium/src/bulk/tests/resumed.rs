//! A send or a fetch carried on over one stream after another: when
//! it dials again, how long it waits, and what ends it in words. Its
//! waits run on a clock the cases hold still, so none waits on
//! anything.

use std::collections::VecDeque;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

use tokio::io::BufReader;
use tokio::time::Instant;

use super::super::dialled::How;
use super::super::fetching::Fetching;
use super::super::landing::land;
use super::super::lines::{self, Answered, Sent, sum_of};
use super::super::resumed::{Dialled, Dials, Undialled, fetched, sent};
use super::super::{refusals, unsent};
use super::fetched::carried;
use super::sent::{Kestrel, fared};
use super::{QUEST, SESSION, Tern, bytes};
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
    /// One that ends so, the provider's program that carried it
    /// having ended with a code of its own and none of a stream
    /// said.
    Unheard,
    /// One whose landing end says it holds this much of the part
    /// staged, and ends.
    Staged(u64),
    /// One whose landing end refuses in these words, and ends.
    Refuses(String),
    /// One tern lands.
    Lands,
    /// One this kestrel serves, as the stream of tern's key.
    Serves(Arc<Kestrel>),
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
        let mut how = How::Otherwise;
        match next {
            Next::None(why) => return Err(why),
            Next::Ends => {}
            Next::Unasked => how = How::Unasked,
            Next::Unheard => {
                how = How::Unheard {
                    program: "moorage-link".to_owned(),
                    code: 64,
                };
            }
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
            Next::Serves(kestrel) => {
                tokio::spawn(async move {
                    land(&*kestrel, "tern.example", far_reading, far_writing)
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
            ended: Box::pin(async move { how }),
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
            Undialled::Unborne(Unborne::Unnamed),
            unsent::unnamed("tern"),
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

// A provider's program that ended with a code of its own and none of
// a stream said may have no word for one, and then no stream after
// would fare otherwise: its send ends there, in words that say what
// was seen, as a carry through such a program fared before a program
// carried any.
#[tokio::test(start_paused = true)]
async fn a_program_that_ended_with_none_of_a_stream_said_ends_the_send_at_its_first_stream() {
    let (_kestrel, _, mut sending) = Kestrel::holding(&[&bytes(40)]);
    let ways = Ways::of([Next::Unheard]);

    sent(&mut sending, &ways).await;

    assert_eq!(ways.dialled(), [0], "no stream after it");
    let words = unsent::by_program("tern", "moorage-link", 64);
    assert_eq!(fared(&sending), [(0, None, Some(words))]);
}

/// How each part of a fetch fared, as [`fared`] says a send's.
fn fetch_fared(fetching: &Fetching<&Tern>) -> Vec<(u64, Option<String>, Option<String>)> {
    let each = fetching.fared().into_iter();
    each.map(|one| (one.sent, one.landed, one.refused))
        .collect()
}

#[tokio::test(start_paused = true)]
async fn a_fetch_is_carried_on_as_a_send_is_until_its_parts_lie_landed() {
    let held = bytes(100);
    let (kestrel, tern, _) = carried(&[&held]);
    let mut fetching =
        Fetching::of(&tern, "kestrel.example", QUEST, SESSION).expect("a done file names it");
    let cant_start = Undialled::Failed("the program isn't there".to_owned());
    let ways = Ways::of([
        Next::Ends,
        Next::None(cant_start),
        Next::Serves(Arc::new(kestrel)),
    ]);

    fetched(&mut fetching, &ways).await;

    assert_eq!(
        ways.dialled(),
        [0, 5, 15],
        "5 and 10 seconds after a stream that ended"
    );
    assert_eq!(fetch_fared(&fetching), [(100, Some(sum_of(&held)), None)]);
    assert_eq!(
        ways.answered.load(Ordering::Relaxed),
        2,
        "what dialled is told of each line kestrel said: its part, and the chunk that landed it"
    );
}

#[tokio::test(start_paused = true)]
async fn a_fetch_is_given_up_in_the_words_a_send_is_where_no_stream_carries_it() {
    let ends = |nexts: Vec<Next>| async move {
        let tern = Tern::new();
        let file = tern.done("kestrel", &[&bytes(40)]).remove(0).file;
        let mut fetching =
            Fetching::of(&tern, "kestrel", QUEST, SESSION).expect("a done file names it");
        let ways = Ways::of(nexts);
        fetched(&mut fetching, &ways).await;
        let refused = fetch_fared(&fetching).remove(0).2;
        (ways.dialled(), refused, file)
    };

    let (dialled, refused, file) = ends((0..5).map(|_| Next::Ends).collect()).await;
    assert_eq!(dialled, [0, 5, 15, 35, 75], "five that staged nothing");
    assert_eq!(refused, Some(unsent::ended_often("kestrel", &file)));

    let once = [
        (Next::None(Undialled::NoWay), unsent::no_way("kestrel")),
        (Next::Unasked, unsent::old_node("kestrel")),
        (
            Next::Unheard,
            unsent::by_program("kestrel", "moorage-link", 64),
        ),
        (
            Next::None(Undialled::Unborne(Unborne::Unnamed)),
            unsent::unnamed("kestrel"),
        ),
    ];
    for (next, words) in once {
        let (dialled, refused, _) = ends(vec![next]).await;
        assert_eq!(dialled, [0], "no stream after it: {words}");
        assert_eq!(refused, Some(words));
    }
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
