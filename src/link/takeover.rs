//! How a newer link with a machine takes over from the link holding its
//! claim here: a newer link from the same machine means the older one's
//! other end is gone though it hasn't heard so.
//!
//! The newer link asks for the claim ([`Store::supersede`]), and the older
//! one lets it go once it sees an ask newer than the one that stood when
//! it took it. Asks are told apart by the store's own marks, never by
//! when the claim was taken: an ask made in the very millisecond the
//! claim was taken was once never seen, so both links went on, the older
//! keeping the claim and the newer refused. An ask that can't be read as
//! the claim is taken is kept as unknown, never as none, so the next
//! read that goes through doesn't end a link no newer one asked for; but
//! a mark read whole that holds none is none, since the next ask writes
//! over it, so that ask isn't taken for the one before.

use std::io;
use std::time::Duration;

use super::{LOOK_EVERY, refusal};
use crate::store::{Claim, Store};

/// How long a newer link waits for the link holding its machine's claim
/// to let it go: that one looks each [`LOOK_EVERY`], and lets go what it
/// carried in under a second.
const TAKEN_OVER_WITHIN: Duration = Duration::from_secs(10);

/// The newest ask for a claim as it stood when a link took it: none
/// where none was ever made, or where its mark holds none, since the next
/// ask writes over that; or unknown where it couldn't be read.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Asked {
    /// The read failed, so the first that goes through stands for it.
    Unknown,
    /// The ask's mark, none where no link ever asked.
    Stood(Option<i64>),
}

/// This link's hold on `machine`, with the newest ask for it as it stood
/// just before the link took it, for [`superseded`]. Where another link
/// holds it, that one is asked to let it go: a node restarted on 25
/// November had its new links to a cloud machine refused there while the
/// old one's end went on for minutes. Refused when it isn't let go in
/// time.
pub(super) async fn claimed(store: &impl Store, machine: &str) -> io::Result<(Claim, Asked)> {
    if let Some(taken) = taken(store, machine)? {
        return Ok(taken);
    }
    store.supersede(machine)?;
    let waited = tokio::time::timeout(TAKEN_OVER_WITHIN, async {
        loop {
            tokio::time::sleep(LOOK_EVERY / 4).await;
            if let Some(taken) = taken(store, machine)? {
                return Ok::<_, io::Error>(taken);
            }
        }
    });
    waited.await.unwrap_or_else(|_| {
        Err(refusal(format!(
            "a link to {machine} already carries it here, and didn't let it go \
             within {TAKEN_OVER_WITHIN:?}"
        )))
    })
}

/// Whether a newer link with `machine` has asked for the claim a link
/// took when `asked` was the newest ask, as far as one read says: the
/// look [`superseded`] makes each [`LOOK_EVERY`], made the once. A
/// read that fails, or an ask that stood unknown, says none.
pub(super) fn asked_since(store: &impl Store, machine: &str, asked: Asked) -> bool {
    matches!(
        (asked, store.superseded(machine)),
        (Asked::Stood(before), Ok(Some(now))) if before != Some(now)
    )
}

/// `machine`'s claim, where no link holds it, with the newest ask for it
/// read just before, so only an ask made since counts against it; this
/// link's own ask, made before, never does.
fn taken(store: &impl Store, machine: &str) -> io::Result<Option<(Claim, Asked)>> {
    let asked = asked(store.superseded(machine));
    Ok(store.claim(machine)?.map(|claim| (claim, asked)))
}

/// The ask that stands for `read`: a mark that holds none is no ask, as
/// the next ask writes its own over it, and any other failed read is
/// unknown.
fn asked(read: io::Result<Option<i64>>) -> Asked {
    match read {
        Ok(mark) => Asked::Stood(mark),
        Err(error) if error.kind() == io::ErrorKind::InvalidData => Asked::Stood(None),
        Err(_) => Asked::Unknown,
    }
}

/// Waits until a newer link with `machine` asks for the claim this link
/// took when `asked` was the newest ask, looking each [`LOOK_EVERY`]: an
/// ask there and other than the one that stood. A read that fails is
/// looked past, and where the ask that stood is unknown, the first read
/// that goes through stands for it, so a newer link that asked before
/// then is refused in time and asks again as it links again. A mark that
/// holds none, or was taken away, is gone, so the next ask written is
/// newer whatever its mark: it may come from a link in a process of its own whose clock went
/// back to the very mark that stood.
pub(super) async fn superseded(store: &impl Store, machine: &str, mut asked: Asked) {
    let mut looking = tokio::time::interval(LOOK_EVERY);
    loop {
        looking.tick().await;
        match (asked, store.superseded(machine)) {
            (Asked::Stood(before), Ok(Some(now))) if before != Some(now) => return,
            (Asked::Stood(Some(_)), Ok(None)) => asked = Asked::Stood(None),
            (Asked::Stood(Some(_)), Err(error)) if error.kind() == io::ErrorKind::InvalidData => {
                asked = Asked::Stood(None);
            }
            (Asked::Unknown, read) => asked = self::asked(read),
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::store::memory::Memory;

    /// How long a test waits on what it needs before failing.
    const PATIENCE: Duration = Duration::from_secs(30);

    #[tokio::test(start_paused = true)]
    async fn an_ask_in_the_millisecond_the_claim_was_taken_still_takes_it_over() {
        let skiff = Memory::default();
        // An older ask, as a takeover before this claim left it.
        skiff.supersede("kestrel").expect("a memory store asks");
        let (_claim, asked) = claimed(&skiff, "kestrel").await.expect("none holds it");
        skiff.supersede("kestrel").expect("a memory store asks");
        let seen = tokio::time::timeout(PATIENCE, superseded(&skiff, "kestrel", asked)).await;
        assert!(seen.is_ok(), "the newer ask went unseen for {PATIENCE:?}");
    }

    #[tokio::test(start_paused = true)]
    async fn an_ask_made_before_the_claim_was_taken_never_takes_it_over() {
        let skiff = Memory::default();
        skiff.supersede("kestrel").expect("a memory store asks");
        let (_claim, asked) = claimed(&skiff, "kestrel").await.expect("none holds it");
        let seen = tokio::time::timeout(3 * LOOK_EVERY, superseded(&skiff, "kestrel", asked)).await;
        assert!(seen.is_err(), "an ask older than the claim let it go");
    }

    // Our round on #612 (F35, F61): an ask mark holding no mark was kept
    // as unknown, so the first ask written over it stood for the one
    // before, and the newer link that wrote it was refused.
    #[tokio::test(start_paused = true)]
    async fn the_first_ask_over_a_mark_holding_none_takes_the_claim_over() {
        let skiff = Memory::default();
        skiff.garble_ask("kestrel");
        let (_claim, asked) = claimed(&skiff, "kestrel").await.expect("none holds it");
        assert_eq!(
            asked,
            Asked::Stood(None),
            "a mark that holds none is no ask, and the next ask writes over it"
        );
        skiff
            .supersede("kestrel")
            .expect("an ask writes over a mark holding none");
        let seen = tokio::time::timeout(PATIENCE, superseded(&skiff, "kestrel", asked)).await;
        assert!(seen.is_ok(), "the newer ask went unseen for {PATIENCE:?}");
    }

    #[tokio::test(start_paused = true)]
    async fn a_mark_garbled_after_the_claim_was_taken_is_looked_past() {
        let skiff = Memory::default();
        let (_claim, asked) = claimed(&skiff, "kestrel").await.expect("none holds it");
        skiff.garble_ask("kestrel");
        let seen = tokio::time::timeout(3 * LOOK_EVERY, superseded(&skiff, "kestrel", asked)).await;
        assert!(
            seen.is_err(),
            "a mark holding none let go a claim no link asked for"
        );
        skiff
            .supersede("kestrel")
            .expect("an ask writes over a mark holding none");
        let seen = tokio::time::timeout(PATIENCE, superseded(&skiff, "kestrel", asked)).await;
        assert!(
            seen.is_ok(),
            "the ask written over it went unseen for {PATIENCE:?}"
        );
    }

    // #653's round (A): a dialled link holds its claim in a process of
    // its own, so no store can floor an ask past the mark it kept, and an
    // ask over a garbled mark may land on that very mark.
    #[tokio::test(start_paused = true)]
    async fn an_ask_over_a_garbled_mark_is_seen_even_at_the_mark_kept() {
        let skiff = Memory::default();
        skiff.supersede("kestrel").expect("a memory store asks");
        let (_claim, asked) = claimed(&skiff, "kestrel").await.expect("none holds it");
        let Asked::Stood(Some(kept)) = asked else {
            panic!("the ask that stood reads as {asked:?}");
        };
        skiff.garble_ask("kestrel");
        let mut waiting = std::pin::pin!(superseded(&skiff, "kestrel", asked));
        let seen = tokio::time::timeout(3 * LOOK_EVERY, &mut waiting).await;
        assert!(
            seen.is_err(),
            "a mark holding none let go a claim no link asked for"
        );
        skiff.ask_at("kestrel", kept);
        let seen = tokio::time::timeout(PATIENCE, waiting).await;
        assert!(
            seen.is_ok(),
            "an ask at the kept mark, over a garbled one, went unseen for {PATIENCE:?}"
        );
    }

    // #653's look (B): a mark taken away after the claim was taken is
    // gone as a garbled one is, so the next ask at the kept mark is seen.
    #[tokio::test(start_paused = true)]
    async fn an_ask_over_a_removed_mark_is_seen_even_at_the_mark_kept() {
        let skiff = Memory::default();
        skiff.supersede("kestrel").expect("a memory store asks");
        let (_claim, asked) = claimed(&skiff, "kestrel").await.expect("none holds it");
        let Asked::Stood(Some(kept)) = asked else {
            panic!("the ask that stood reads as {asked:?}");
        };
        skiff.remove_ask("kestrel");
        let mut waiting = std::pin::pin!(superseded(&skiff, "kestrel", asked));
        let seen = tokio::time::timeout(3 * LOOK_EVERY, &mut waiting).await;
        assert!(
            seen.is_err(),
            "a mark taken away let go a claim no link asked for"
        );
        skiff.ask_at("kestrel", kept);
        let seen = tokio::time::timeout(PATIENCE, waiting).await;
        assert!(
            seen.is_ok(),
            "an ask at the kept mark, over one taken away, went unseen for {PATIENCE:?}"
        );
    }

    // #653's look (D): only a mark that holds none ends the one kept; a
    // read that fails otherwise, then reads the same mark, lets nothing go.
    #[tokio::test(start_paused = true)]
    async fn a_failed_read_of_the_mark_kept_never_lets_the_claim_go() {
        let skiff = Memory::default();
        skiff.supersede("kestrel").expect("a memory store asks");
        let (_claim, asked) = claimed(&skiff, "kestrel").await.expect("none holds it");
        assert!(matches!(asked, Asked::Stood(Some(_))), "{asked:?}");
        skiff.fail_ask_reads(true);
        let mut waiting = std::pin::pin!(superseded(&skiff, "kestrel", asked));
        let seen = tokio::time::timeout(3 * LOOK_EVERY, &mut waiting).await;
        assert!(seen.is_err(), "a failed read let go a claim");
        skiff.fail_ask_reads(false);
        let seen = tokio::time::timeout(3 * LOOK_EVERY, waiting).await;
        assert!(
            seen.is_err(),
            "the kept mark read again after a failed read let go a claim no link asked for"
        );
    }

    #[tokio::test(start_paused = true)]
    async fn an_ask_unread_as_the_claim_was_taken_never_takes_it_over() {
        let skiff = Memory::default();
        skiff.supersede("kestrel").expect("a memory store asks");
        skiff.fail_ask_reads(true);
        let (_claim, asked) = claimed(&skiff, "kestrel").await.expect("none holds it");
        assert_eq!(asked, Asked::Unknown, "a failed read is no ask");
        skiff.fail_ask_reads(false);
        let seen = tokio::time::timeout(3 * LOOK_EVERY, superseded(&skiff, "kestrel", asked)).await;
        assert!(
            seen.is_err(),
            "the ask read again let go a claim no newer link asked for"
        );
    }

    // #649's round (F7): the holder's wait, once an unknown ask meets a
    // mark holding none, takes it as none too.
    #[tokio::test(start_paused = true)]
    async fn an_ask_over_a_mark_garbled_while_the_ask_was_unknown_takes_the_claim_over() {
        let skiff = Memory::default();
        skiff.supersede("kestrel").expect("a memory store asks");
        skiff.fail_ask_reads(true);
        let (_claim, asked) = claimed(&skiff, "kestrel").await.expect("none holds it");
        assert_eq!(asked, Asked::Unknown, "a failed read is no ask");
        skiff.garble_ask("kestrel");
        skiff.fail_ask_reads(false);
        let mut waiting = std::pin::pin!(superseded(&skiff, "kestrel", asked));
        let seen = tokio::time::timeout(3 * LOOK_EVERY, &mut waiting).await;
        assert!(
            seen.is_err(),
            "a mark holding none let go a claim no link asked for"
        );
        skiff
            .supersede("kestrel")
            .expect("an ask writes over a mark holding none");
        let seen = tokio::time::timeout(PATIENCE, waiting).await;
        assert!(
            seen.is_ok(),
            "the ask written over it went unseen for {PATIENCE:?}"
        );
    }

    #[tokio::test(start_paused = true)]
    async fn a_link_that_takes_over_isnt_let_go_by_its_own_ask() {
        let skiff = Memory::default();
        let older = skiff
            .claim("kestrel")
            .expect("a memory store claims")
            .expect("none holds it");
        let newer = tokio::spawn({
            let skiff = skiff.clone();
            async move { claimed(&skiff, "kestrel").await }
        });
        let asked =
            tokio::time::timeout(PATIENCE, superseded(&skiff, "kestrel", Asked::Stood(None))).await;
        assert!(
            asked.is_ok(),
            "the newer link didn't ask within {PATIENCE:?}"
        );
        drop(older);
        let (_claim, asked) = tokio::time::timeout(PATIENCE, newer)
            .await
            .expect("the newer link takes the claim in time")
            .expect("its task runs to its end")
            .expect("the older let it go");
        let seen = tokio::time::timeout(3 * LOOK_EVERY, superseded(&skiff, "kestrel", asked)).await;
        assert!(seen.is_err(), "its own ask let the newer link's claim go");
    }
}
