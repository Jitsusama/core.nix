//! The sending end: that it sends each part its own done file names
//! from where the landing end says the part is staged, a chunk at a
//! time, and gives a part up in words where it can't.

use std::fs;
use std::io;
use std::path::Path;

use tokio::io::{AsyncReadExt as _, BufReader, DuplexStream, ReadHalf, WriteHalf};

use super::super::ground::{Disk, Ground};
use super::super::landing::land;
use super::super::lines::{self, Answered, Landed, Part, Sent, sum_of};
use super::super::sending::{Over, Sending};
use super::super::{CHUNK, refusals, unsent};
use super::{QUEST, SESSION, Tern, bytes};

/// The machine that sends, named as its key's line names it, with a
/// disk of its own under a temporary folder.
pub(super) struct Kestrel(Tern);

impl Ground for Kestrel {
    fn here(&self) -> &'static str {
        "kestrel.example"
    }

    fn scratch(&self) -> &Path {
        self.0.scratch()
    }

    fn state(&self) -> &Path {
        self.0.state()
    }

    fn disk(&self) -> io::Result<Disk> {
        self.0.disk()
    }
}

impl Kestrel {
    /// A machine that holds `parts` as the parts of the cases'
    /// session, each in its file, and the done file that names them;
    /// with the parts as it says them and what it is to send tern.
    pub(super) fn holding(parts: &[&[u8]]) -> (Self, Vec<Part>, Sending) {
        let kestrel = Self(Tern::new());
        let said = kestrel.0.done("kestrel", parts);
        let folder = kestrel.0.bulk("kestrel");
        fs::create_dir_all(&folder).expect("its parts' folder is made");
        for (part, bytes) in said.iter().zip(parts) {
            fs::write(folder.join(&part.file), bytes).expect("a part is written");
        }
        let sending =
            Sending::of(&kestrel, "tern", QUEST, SESSION).expect("its done file names its parts");
        (kestrel, said, sending)
    }
}

/// The landing end of a stream, as a case plays it.
struct Far {
    reading: BufReader<ReadHalf<DuplexStream>>,
    writing: WriteHalf<DuplexStream>,
}

impl Far {
    /// The sender's next line, or none where its stream ended.
    async fn said(&mut self) -> Option<Sent> {
        lines::read(&mut self.reading)
            .await
            .expect("the sender says lines")
    }

    /// The part the sender's next line begins.
    async fn part(&mut self) -> Part {
        match self.said().await {
            Some(Sent::Part(part)) => part,
            other => panic!("no part's line came: {other:?}"),
        }
    }

    /// Where the sender's next chunk starts, and its bytes, which
    /// hold the sum its line says.
    async fn chunk(&mut self) -> (u64, Vec<u8>) {
        let chunk = match self.said().await {
            Some(Sent::Chunk(chunk)) => chunk,
            other => panic!("no chunk's line came: {other:?}"),
        };
        let mut bytes = vec![0; usize::try_from(chunk.bytes).expect("a chunk a case holds")];
        self.reading
            .read_exact(&mut bytes)
            .await
            .expect("a chunk's bytes follow its line");
        assert_eq!(sum_of(&bytes), chunk.sha256, "a chunk's sum is its bytes'");
        (chunk.at, bytes)
    }

    /// Answers the sender's last line.
    async fn answers(&mut self, answer: Answered) {
        lines::write(&mut self.writing, &answer)
            .await
            .expect("an answer is written");
    }

    /// Answers that `part` lies landed.
    async fn lands(&mut self, part: &Part) {
        self.answers(Answered::Landed(Landed {
            file: part.file.clone(),
            bytes: part.bytes,
            sha256: part.sha256.clone(),
        }))
        .await;
    }
}

/// Sends `sending` over one stream whose landing end `plays` plays,
/// to the end of both, and gives what the stream came to with what
/// `plays` gave.
async fn played<T>(sending: &mut Sending, plays: impl AsyncFnOnce(Far) -> T) -> (Over, T) {
    let (near, far) = tokio::io::duplex(64 * 1024);
    let (reading, writing) = tokio::io::split(near);
    let (far_reading, far_writing) = tokio::io::split(far);
    let far = Far {
        reading: BufReader::new(far_reading),
        writing: far_writing,
    };
    tokio::join!(sending.over(reading, writing, || ()), plays(far))
}

/// Sends `sending` over one stream that `tern` lands as the stream
/// of kestrel's key, to the end of both.
async fn landed_on(tern: &Tern, sending: &mut Sending) -> Over {
    let (near, far) = tokio::io::duplex(64 * 1024);
    let (reading, writing) = tokio::io::split(near);
    let (far_reading, far_writing) = tokio::io::split(far);
    let (landed, over) = tokio::join!(
        land(tern, "kestrel.example", far_reading, far_writing),
        sending.over(reading, writing, || ())
    );
    landed.expect("the stream itself held");
    over
}

/// How many bytes of each part the landing end said it holds, the
/// sum it landed by and the words it was given up in.
pub(super) fn fared(sending: &Sending) -> Vec<(u64, Option<String>, Option<String>)> {
    sending
        .fared()
        .iter()
        .map(|one| (one.sent, one.landed.clone(), one.refused.clone()))
        .collect()
}

#[tokio::test]
async fn each_part_a_machines_own_done_file_names_is_sent_and_lands_whole() {
    let (first, second) = (bytes(70_000), bytes(77));
    let (_kestrel, _, mut sending) = Kestrel::holding(&[&first, &second]);
    let tern = Tern::new();
    let said = tern.done("kestrel", &[&first, &second]);

    let over = landed_on(&tern, &mut sending).await;

    assert_eq!(over, Over::Landed);
    let laid = |part: &Part| fs::read(tern.bulk("kestrel").join(&part.file)).expect("it lies");
    assert_eq!(laid(&said[0]), first, "the first part lies whole");
    assert_eq!(laid(&said[1]), second, "and the second");
    assert_eq!(
        fared(&sending),
        [
            (70_000, Some(sum_of(&first)), None),
            (77, Some(sum_of(&second)), None),
        ],
        "each fared as the landing end said: its bytes, and the sum hashed there"
    );
}

#[tokio::test]
async fn a_part_is_sent_a_chunk_at_a_time_from_where_the_landing_end_holds_it_staged() {
    let most = usize::try_from(CHUNK).expect("a chunk fits memory");
    let whole = bytes(most + 10);
    let (_kestrel, said, mut sending) = Kestrel::holding(&[&whole]);

    // A stream that ends before the part's line is answered staged
    // no more; one that ends after a chunk's answer did.
    let (nothing, ()) = played(&mut sending, async |mut far| {
        far.part().await;
    })
    .await;
    let (some, first) = played(&mut sending, async |mut far| {
        far.part().await;
        far.answers(Answered::Staged(0)).await;
        let first = far.chunk().await;
        far.answers(Answered::Staged(CHUNK)).await;
        first
    })
    .await;
    let (over, last) = played(&mut sending, async |mut far| {
        let part = far.part().await;
        far.answers(Answered::Staged(CHUNK)).await;
        let last = far.chunk().await;
        far.lands(&part).await;
        (part, last, far.said().await)
    })
    .await;

    assert!(
        matches!(nothing, Over::Ended { more: false, .. }),
        "{nothing:?}"
    );
    assert!(matches!(some, Over::Ended { more: true, .. }), "{some:?}");
    assert_eq!(first.0, 0, "the first chunk starts the part");
    assert_eq!(first.1, whole[..most], "and holds a chunk's bytes, no more");
    let (part, (at, bytes), after) = last;
    assert_eq!(part, said[0], "the next stream names the part again");
    assert_eq!(at, CHUNK, "and sends from where the landing end holds it");
    assert_eq!(bytes, whole[most..], "what is left of it");
    assert_eq!(after, None, "and its stream ends once all has landed");
    assert_eq!(over, Over::Landed);
    assert_eq!(fared(&sending), [(CHUNK + 10, Some(sum_of(&whole)), None)]);
}

#[tokio::test]
async fn a_part_an_earlier_stream_landed_is_not_said_again() {
    let (first, second) = (bytes(40), bytes(50));
    let (_kestrel, said, mut sending) = Kestrel::holding(&[&first, &second]);

    let (ended, ()) = played(&mut sending, async |mut far| {
        let part = far.part().await;
        far.lands(&part).await;
        far.part().await;
    })
    .await;
    let (over, begun) = played(&mut sending, async |mut far| {
        let part = far.part().await;
        far.lands(&part).await;
        part
    })
    .await;

    assert!(
        matches!(ended, Over::Ended { more: true, .. }),
        "a part landed is more held there: {ended:?}"
    );
    assert_eq!(begun, said[1], "the next stream opens with the second part");
    assert_eq!(over, Over::Landed);
}

#[tokio::test]
async fn a_chunk_left_out_by_its_sum_is_sent_three_times_and_its_part_given_up() {
    let whole = bytes(300);
    let (_kestrel, said, mut sending) = Kestrel::holding(&[&whole]);

    let (over, (starts, after)) = played(&mut sending, async |mut far| {
        far.part().await;
        let mut starts = Vec::new();
        for _ in 0..3 {
            // Its sum failed here: nothing more is staged.
            far.answers(Answered::Staged(0)).await;
            starts.push(far.chunk().await.0);
        }
        far.answers(Answered::Staged(0)).await;
        (starts, far.said().await)
    })
    .await;

    assert_eq!(starts, [0, 0, 0], "the same chunk, three times");
    assert_eq!(after, None, "and no fourth: its stream ends");
    assert_eq!(over, Over::Refused);
    assert_eq!(
        fared(&sending),
        [(0, None, Some(unsent::chunk_refused("tern", &said[0].file)))]
    );
    assert_eq!(
        unsent::chunk_refused("tern", "0193-ab.scratch.1.tar"),
        "tern refused a chunk of 0193-ab.scratch.1.tar 3 times by its sum; carry again, which \
         goes on from what is staged"
    );
}

#[tokio::test]
async fn a_part_the_landing_end_refuses_is_given_up_in_its_words_and_none_after_it_is_sent() {
    let (first, second) = (bytes(40), bytes(50));
    let (_kestrel, said, mut sending) = Kestrel::holding(&[&first, &second]);
    // Tern holds no done file from kestrel: its handover hasn't
    // crossed.
    let tern = Tern::new();

    let over = landed_on(&tern, &mut sending).await;

    assert_eq!(over, Over::Refused);
    assert_eq!(
        fared(&sending),
        [
            (
                0,
                None,
                Some(refusals::no_done_file("tern", "kestrel", &said[0].file))
            ),
            (0, None, None),
        ],
        "the first in tern's own words, and the second neither sent nor given up"
    );
    assert!(!tern.bulk("kestrel").exists(), "and nothing lies on tern");
}

#[tokio::test]
async fn a_part_that_holds_other_bytes_than_its_done_file_says_is_never_sent() {
    let whole = bytes(100);
    let (kestrel, said, mut shorter) = Kestrel::holding(&[&whole]);
    let file = kestrel.0.bulk("kestrel").join(&said[0].file);
    fs::write(&file, &whole[..50]).expect("the part is written short");

    let (over, after) = played(&mut shorter, async |mut far| {
        far.part().await;
        far.answers(Answered::Staged(0)).await;
        far.said().await
    })
    .await;

    assert_eq!(after, None, "no chunk of it is sent");
    assert_eq!(over, Over::Refused);
    assert_eq!(
        fared(&shorter),
        [(
            0,
            None,
            Some(
                "kestrel holds 50 bytes of 0193-ab.scratch.1.tar where its done file says 100; \
                 carry again, so its session packs it again"
                    .to_owned()
            )
        )]
    );

    fs::remove_file(&file).expect("the part is taken away");
    let mut gone = Sending::of(&kestrel, "tern", QUEST, SESSION).expect("its done file stands");
    let (over, _) = played(&mut gone, async |mut far| {
        far.part().await;
        far.answers(Answered::Staged(0)).await;
        far.said().await
    })
    .await;

    assert_eq!(over, Over::Refused);
    assert_eq!(
        fared(&gone),
        [(
            0,
            None,
            Some(
                "kestrel couldn't read 0193-ab.scratch.1.tar (it isn't there); carry again, so \
                 its session packs it again"
                    .to_owned()
            )
        )]
    );
}

// A scratch is its sessions' to write, and a session may lay a
// part's name on a file of its machine's that is no part of it.
#[tokio::test]
async fn a_part_whose_file_bears_another_name_as_well_is_never_sent() {
    let whole = bytes(100);
    let (kestrel, said, mut sending) = Kestrel::holding(&[&whole]);
    let file = kestrel.0.bulk("kestrel").join(&said[0].file);
    fs::hard_link(&file, file.with_extension("elsewhere")).expect("it is named again");

    let (over, after) = played(&mut sending, async |mut far| {
        far.part().await;
        far.answers(Answered::Staged(0)).await;
        far.said().await
    })
    .await;

    assert_eq!(after, None, "no chunk of it is sent");
    assert_eq!(over, Over::Refused);
    let words = unsent::unread("kestrel", &said[0].file, "it bears another name as well");
    assert_eq!(fared(&sending), [(0, None, Some(words))]);
}

// A landing end that refuses a stream as it opens says so and ends,
// having read nothing: over SSH the sender's first line may then be
// written to nobody. Its words are what the sender tells, not that
// its pipe broke.
#[tokio::test]
async fn a_landing_end_that_refused_and_ended_unread_is_told_in_its_words() {
    let (_kestrel, _, mut sending) = Kestrel::holding(&[&bytes(40)]);
    let taken = refusals::all_taken("tern");
    let (near, mut far) = tokio::io::duplex(64 * 1024);
    let (reading, writing) = tokio::io::split(near);
    lines::write(&mut far, &Answered::Refused(taken.clone()))
        .await
        .expect("the refusal is written");
    drop(far);

    let over = sending.over(reading, writing, || ()).await;

    assert_eq!(over, Over::Refused);
    assert_eq!(fared(&sending), [(0, None, Some(taken))]);
}

// What dialled a stream holds its turn until the stream is known to
// have reached a landing end, which the first answer says and
// nothing before it does.
#[tokio::test]
async fn whoever_dialled_is_told_of_each_answer_and_of_none_on_a_stream_that_ended_unanswered() {
    let held = bytes(40);
    let (_kestrel, _, mut sending) = Kestrel::holding(&[&held]);
    let tern = Tern::new();
    tern.done("kestrel", &[&held]);
    let mut heard = 0;

    let (near, far) = tokio::io::duplex(64 * 1024);
    drop(far);
    let (reading, writing) = tokio::io::split(near);
    let over = sending.over(reading, writing, || heard += 1).await;
    assert!(
        matches!(over, Over::Ended { more: false, .. }),
        "a stream nothing answered ended with no more staged: {over:?}"
    );
    assert_eq!(heard, 0, "and nothing was heard on it");

    let (near, far) = tokio::io::duplex(64 * 1024);
    let (reading, writing) = tokio::io::split(near);
    let (far_reading, far_writing) = tokio::io::split(far);
    let (landed, over) = tokio::join!(
        land(&tern, "kestrel.example", far_reading, far_writing),
        sending.over(reading, writing, || heard += 1)
    );
    landed.expect("the stream itself held");
    assert_eq!(over, Over::Landed);
    assert_eq!(
        heard, 2,
        "that its part is staged to nothing, and that it landed"
    );
}

#[test]
fn a_machine_with_no_done_file_of_its_own_names_no_part_to_send() {
    let kestrel = Kestrel(Tern::new());
    // A done file tern shared lies here, and none of kestrel's own.
    kestrel.0.done("tern", &[&b"a part of tern's"[..]]);

    let none = Sending::of(&kestrel, "tern", QUEST, SESSION).map(|sending| fared(&sending));

    assert_eq!(
        none,
        Err(
            "kestrel holds no done file of its own that names parts of 0193-ab; carry again, so \
             its session writes one"
                .to_owned()
        )
    );
}
