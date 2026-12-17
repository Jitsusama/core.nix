//! That a stream which ends midway costs one chunk and no more: what
//! is staged stays, and the next stream goes on from there.

use std::fs;

use super::super::CHUNK;
use super::super::lines::{Answered, sum_of};
use super::{Tern, bytes, refused, stream};

#[tokio::test]
async fn a_stream_that_ends_within_a_chunk_is_gone_on_from_what_is_staged() {
    let tern = Tern::new();
    let held = bytes(100_000);
    let part = tern.done("kestrel", &[&held]).remove(0);

    let staged = stream(&tern, "kestrel", async |mut end| {
        assert_eq!(end.part(&part).await, Answered::Staged(0));
        assert_eq!(
            end.chunk(0, &held[..30_000]).await,
            Answered::Staged(30_000)
        );
        let staged = end.chunk(30_000, &held[30_000..60_000]).await;
        // The third chunk's line, half its bytes, and the stream
        // drops.
        end.says_chunk(60_000, 30_000, &sum_of(&held[60_000..90_000]))
            .await;
        end.bytes(&held[60_000..75_000]).await;
        staged
    })
    .await;
    assert_eq!(staged, Answered::Staged(60_000));
    let partial = tern.bulk("kestrel").join(format!("{}.partial", part.file));
    assert_eq!(
        fs::read(&partial).expect("what was staged stays"),
        &held[..60_000],
        "the two chunks whose sums held, and none of the third"
    );

    let landed = stream(&tern, "kestrel", async |mut end| {
        let staged = end.part(&part).await;
        assert_eq!(
            staged,
            Answered::Staged(60_000),
            "the next stream is told where it stands"
        );
        end.whole(&part, &held, 30_000).await
    })
    .await;

    assert!(matches!(landed, Answered::Landed(_)), "{landed:?}");
    assert_eq!(
        fs::read(tern.bulk("kestrel").join(&part.file)).expect("the part lies there"),
        held,
        "whole, each byte once"
    );
    assert!(!partial.exists(), "and nothing staged is left");
}

#[tokio::test]
async fn a_chunk_whose_sum_fails_is_left_out_and_asked_again() {
    let tern = Tern::new();
    let held = bytes(40_000);
    let part = tern.done("kestrel", &[&held]).remove(0);
    let partial = tern.bulk("kestrel").join(format!("{}.partial", part.file));

    stream(&tern, "kestrel", async |mut end| {
        assert_eq!(end.part(&part).await, Answered::Staged(0));
        assert_eq!(
            end.chunk(0, &held[..10_000]).await,
            Answered::Staged(10_000)
        );
        // A chunk that crossed wrongly: a byte of it is another.
        let mut wrong = held[10_000..20_000].to_vec();
        wrong[5] ^= 1;
        end.says_chunk(10_000, 10_000, &sum_of(&held[10_000..20_000]))
            .await;
        end.bytes(&wrong).await;
        assert_eq!(
            end.heard().await,
            Answered::Staged(10_000),
            "it is answered with what is staged still, so it is sent again"
        );
        assert_eq!(
            fs::read(&partial).expect("what is staged").len(),
            10_000,
            "and none of it is staged"
        );
        assert_eq!(
            end.chunk(10_000, &held[10_000..20_000]).await,
            Answered::Staged(20_000),
            "sent again right, it is taken"
        );
        let landed = end.whole(&part, &held, 20_000).await;
        assert!(matches!(landed, Answered::Landed(_)), "{landed:?}");
    })
    .await;
}

// Each chunk's sum can hold and the part still be another: its
// sender read a file that changed after its done file was written.
// The part is hashed whole from the disk before it is moved in.
#[tokio::test]
async fn a_part_that_hashes_whole_to_another_sum_is_dropped_and_never_laid() {
    let tern = Tern::new();
    let named = bytes(40_000);
    let part = tern.done("kestrel", &[&named]).remove(0);
    let mut sent = named.clone();
    sent[39_999] ^= 1;

    let why = stream(&tern, "kestrel", async |mut end| {
        let answered = end.whole(&part, &sent, 15_000).await;
        assert!(end.ended().await, "and its stream is ended");
        refused(answered)
    })
    .await;

    assert_eq!(
        why,
        format!(
            "tern dropped what it staged of {}: whole on its disk it hashes to another sum \
             than its done file names; send it again from its start",
            part.file
        )
    );
    let left: Vec<_> = fs::read_dir(tern.bulk("kestrel"))
        .expect("the folder is listed")
        .collect();
    assert!(left.is_empty(), "nothing of it lies there: {left:?}");
}

#[tokio::test]
async fn a_chunk_that_starts_elsewhere_or_holds_too_much_is_refused_before_its_bytes() {
    let tern = Tern::new();
    let held = bytes(20_000);
    let part = tern.done("kestrel", &[&held]).remove(0);
    let said = |staged: u64| {
        format!(
            "tern holds {} staged to byte {staged} and takes a chunk of 4194304 bytes at most \
             that starts there; send from there",
            part.file
        )
    };
    // Each as its line alone: the landing end refuses it having read
    // none of its bytes, so none is sent.
    let chunks = [
        // Past what is staged, and before it.
        (5000, 10_000, 5000),
        (10_000, 5000, 5000),
        // More than a chunk may hold, and more than is left of the
        // part.
        (5000, 5000, CHUNK + 1),
        (5000, 5000, 15_001),
        // And none at all.
        (5000, 5000, 0),
    ];

    for (staged, at, many) in chunks {
        let why = stream(&tern, "kestrel", async |mut end| {
            let begun = end.whole(&part, &held[..staged], staged).await;
            assert_eq!(begun, Answered::Staged(staged as u64));
            end.says_chunk(at, many, &sum_of(b"")).await;
            let answered = end.heard().await;
            assert!(end.ended().await, "and its stream is ended");
            refused(answered)
        })
        .await;
        assert_eq!(why, said(staged as u64), "a chunk of {many} bytes at {at}");
        let partial = tern.bulk("kestrel").join(format!("{}.partial", part.file));
        fs::remove_file(partial).expect("what was staged is there, and taken for the next");
    }
}
