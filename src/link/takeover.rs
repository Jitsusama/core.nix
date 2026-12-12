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
//!
//! Long because its tests, over three fifths of it, each take a claim
//! and ask for it over a mark of their own making: garbled, removed,
//! unread, held, or asked for by an end whose name is proved no better.

use std::time::Duration;
use std::{fmt, io};

use super::{Ending, LOOK_EVERY, refusal};
use crate::store::{Claim, Store};

/// How long a newer link waits for the link holding its machine's claim
/// to let it go: that one looks each [`LOOK_EVERY`], and lets go what it
/// carried in under a second.
pub(super) const TAKEN_OVER_WITHIN: Duration = Duration::from_secs(10);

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

/// How far the name a link's far end goes by is proved, which says
/// whose claim it may ask for and whose ask it heeds.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Name {
    /// A key a hand pinned to it proved it.
    Proved,
    /// No such key did: it is the far end's word, the word of
    /// whichever machine passed on the way its key was pinned from,
    /// or what this node's own dial holds its far end to.
    Unproved,
}

/// The newest asks for a claim as they stood when a link took it, each
/// kind by its own mark.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct Asks {
    /// The newest by a link whose far end's name is proved.
    proved: Asked,
    /// The newest by any other, where this link heeds those: one
    /// whose own far end's name is proved heeds none of them.
    unproved: Option<Asked>,
}

/// This link's hold on `machine`, its far end's name proved as `name`
/// says, with the newest asks for it that such a link heeds as they
/// stood just before the link took it, for [`superseded_as`]. Where
/// another link holds it, that one is asked to let it go: a node
/// restarted on 25 November had its new links to a cloud machine
/// refused there while the old one's end went on for minutes. Refused
/// when it isn't let go in time.
///
/// Any link lets go for one whose far end's name is proved. One whose
/// name is not asks by a mark of its own
/// ([`Store::supersede_unproved`]), which only a link no better
/// proved reads: an end that says a name by no
/// key a hand pinned once ended the link that name's own key let in,
/// as often as it dialled, and for the machine that made this one that
/// link carries the word by which others arrive here. Such an end is
/// refused as any is whose claim isn't let go in time, in the same
/// words: that it is refused says a link a hand's pin let in stands
/// here under the name, and no more. This holds at the end a hand's
/// pin let in alone: the link's other end is a dial, unproved where
/// it began, which lets go there for any newer link that says this
/// machine's name and so ends the link at both.
///
/// A proved link keeps the claim for such as it asks
/// ([`Store::keep_for_proved`]), from before it asks until it has
/// the claim or is refused, and an unproved one takes no claim it
/// finds kept so: a claim let go was free to whichever looked first,
/// so an unproved end that waited, or dialled just then, took the
/// claim a proved link let go for its newer one, which was refused
/// when its ten seconds passed. Where the store can't keep it, or
/// can't say whether it is kept, the link asks or takes as if none
/// did, and a proved link that asks with nothing kept says so once,
/// its ask written. A link heeds an ask from before it writes what opens it
/// ([`superseded_as`]), having waited no longer than five seconds
/// for its node first, so one whose far end reads slowly lets its
/// claim go as one that carries does. One thing stays as it was: a
/// link that couldn't read the asks as it took the claim takes the
/// first it reads after for the one that stood, which costs the
/// proved link that made it one refusal. A claim no proved link asks
/// for is free to the link that
/// looks first: at a proved link's end an unproved one that waited
/// may carry the name until a proved link asks after that.
pub(super) async fn claimed_as(
    store: &impl Store,
    machine: &str,
    name: Name,
) -> io::Result<(Claim, Asks)> {
    if let Some(taken) = taken(store, machine, name)? {
        return Ok(taken);
    }
    // Kept from before the ask, so no unproved link that reads this
    // ask as the one that stood finds the claim free to it.
    let kept = match name {
        Name::Proved => Some(keeps_for_proved(store, machine).await),
        Name::Unproved => None,
    };
    match name {
        Name::Proved => store.supersede(machine)?,
        Name::Unproved => store.supersede_unproved(machine)?,
    }
    // Said once the ask is written with nothing kept, so never of an
    // ask the store refused. A proved link is one the other machine
    // dialled, so the line is this end's, which that machine's dial
    // says on in its own log where the way in carries this end's
    // lines back (PROTOCOL.md, A Link): the machine whose handover
    // had no hold reads why.
    if let Some(Err(why)) = &kept {
        said!(
            "{machine}'s claim couldn't be kept for proved links as this link asks for it, \
             so it asks with no hold on the claim: {why}"
        );
    }
    let waited = tokio::time::timeout(TAKEN_OVER_WITHIN, async {
        loop {
            tokio::time::sleep(LOOK_EVERY / 4).await;
            if let Some(taken) = taken(store, machine, name)? {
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

/// `machine`'s claim kept for the proved links, for one of them that
/// is about to ask: tried again while an unproved link's look is in
/// its way, for no longer than one [`LOOK_EVERY`], and why it isn't
/// kept where the store can't keep it or its file was held whole at
/// each try of that long, so the link asks as it did before there
/// was such a hold.
async fn keeps_for_proved(store: &impl Store, machine: &str) -> Result<Claim, String> {
    let kept = tokio::time::timeout(LOOK_EVERY, async {
        loop {
            match store.keep_for_proved(machine) {
                Ok(Some(kept)) => return Ok(kept),
                Ok(None) => tokio::time::sleep(LOOK_EVERY / 40).await,
                Err(error) => return Err(error.to_string()),
            }
        }
    });
    kept.await.unwrap_or_else(|_| {
        Err(format!(
            "its file was held whole at each try for {LOOK_EVERY:?}"
        ))
    })
}

/// `machine`'s claim, where no link holds it, with the newest asks for
/// it that a link whose far end's name is proved as `name` says heeds,
/// read just before, so only an ask made since counts against it; this
/// link's own ask, made before, never does. None for an unproved link
/// while a proved one keeps the claim as it asks, looked for after
/// the asks are read: a proved link that keeps it later asked later,
/// so a link that read the proved ask that stood lets go for that
/// one, once it heeds asks ([`superseded_as`]).
fn taken(store: &impl Store, machine: &str, name: Name) -> io::Result<Option<(Claim, Asks)>> {
    let asks = Asks {
        proved: asked(store.superseded(machine)),
        unproved: (name == Name::Unproved).then(|| asked(store.superseded_unproved(machine))),
    };
    if name == Name::Unproved && store.kept_for_proved(machine).unwrap_or(false) {
        return Ok(None);
    }
    Ok(store.claim(machine)?.map(|claim| (claim, asks)))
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
///
/// Each kind of ask this link heeds is looked at ([`claimed_as`]): one
/// by a link whose far end's name is proved always, and one by any
/// other only where this link's own far end's name is no better
/// proved.
pub(super) async fn superseded_as(store: &impl Store, machine: &str, asks: &mut Asks) {
    let mut looking = tokio::time::interval(LOOK_EVERY);
    loop {
        looking.tick().await;
        if asked_since(store, machine, asks) {
            return;
        }
    }
}

/// Whether a newer link with `machine` asks for the claim a link took
/// when `asks` were the newest, by one look made now: what
/// [`superseded_as`] looks for each [`LOOK_EVERY`].
fn asked_since(store: &impl Store, machine: &str, asks: &mut Asks) -> bool {
    if newer(&mut asks.proved, store.superseded(machine)) {
        return true;
    }
    let unproved = asks.unproved.as_mut();
    unproved.is_some_and(|asked| newer(asked, store.superseded_unproved(machine)))
}

/// How a link ends whose carrying ended as `result`: as one taken
/// over ([`took_over`]) where it ended as one whose far end left
/// ([`Ending::Left`]) and a newer link with `machine` asks for the
/// claim it took when `asks` were the newest, by one look made as it
/// ends; as `result` says for any other.
///
/// The far end of a link taken over is taken over too, at its own
/// machine, and closes, and each end looks for its ask on a beat of
/// its own, so which of the two a link hears first is by chance.
/// One that heard the close first ended as one whose far end left,
/// and said of no newer link: what keeps a way's link up then
/// learned on some rounds alone whose newer link it was
/// ([`taken_over_by`]), and a way that keeps no name dialled once
/// more on each of the rest (our councils on that rest, 000127 and
/// 000128, 11 December 2026). `asks` are as the link's own looks
/// left them, so the look sees what its next would have; an ask
/// that can't be read as the link ends is missed, and the link ends
/// as left, as every such link did.
pub(super) fn left_for_a_newer(
    result: io::Result<Ending>,
    store: &impl Store,
    machine: &str,
    mut asks: Asks,
) -> io::Result<Ending> {
    if matches!(result, Ok(Ending::Left)) && asked_since(store, machine, &mut asks) {
        return Err(took_over(machine));
    }
    result
}

/// How a link ends that let its claim on `machine` go to a newer one.
pub(super) fn took_over(machine: &str) -> io::Error {
    io::Error::new(
        io::ErrorKind::ConnectionAborted,
        TookOver(machine.to_owned()),
    )
}

/// The end of a link that let its claim on the machine named go to a
/// newer link with it. It reads as it did while it was words alone;
/// kept apart from them so what keeps the link up can tell which
/// machine's newer link it was ([`taken_over_by`]).
#[derive(Debug)]
struct TookOver(String);

impl fmt::Display for TookOver {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "a newer link with {} took over", self.0)
    }
}

impl std::error::Error for TookOver {}

/// The machine whose newer link took over the link that ended in
/// `error` ([`took_over`]); none for a link that ended any other way.
pub(super) fn taken_over_by(error: &io::Error) -> Option<&str> {
    let took = error.get_ref()?.downcast_ref::<TookOver>()?;
    Some(&took.0)
}

/// Whether `read`, a look at a mark, shows an ask newer than `asked`,
/// the one that stood, which is moved on as [`superseded_as`] says
/// where it shows none.
fn newer(asked: &mut Asked, read: io::Result<Option<i64>>) -> bool {
    match (*asked, read) {
        (Asked::Stood(before), Ok(Some(now))) if before != Some(now) => return true,
        (Asked::Stood(Some(_)), Ok(None)) => *asked = Asked::Stood(None),
        (Asked::Stood(Some(_)), Err(error)) if error.kind() == io::ErrorKind::InvalidData => {
            *asked = Asked::Stood(None);
        }
        (Asked::Unknown, read) => *asked = self::asked(read),
        _ => {}
    }
    false
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::store::folders::Folders;
    use crate::store::memory::Memory;

    /// How long a test waits on what it needs before failing.
    const PATIENCE: Duration = Duration::from_secs(30);

    /// The claim as a link whose far end's name is proved takes it,
    /// with the newest ask by such a link that stood.
    async fn claimed(store: &impl Store, machine: &str) -> io::Result<(Claim, Asked)> {
        let (claim, asks) = claimed_as(store, machine, Name::Proved).await?;
        Ok((claim, asks.proved))
    }

    /// Waits as such a link does for an ask newer than `asked`.
    async fn superseded(store: &impl Store, machine: &str, asked: Asked) {
        let mut asks = Asks {
            proved: asked,
            unproved: None,
        };
        superseded_as(store, machine, &mut asks).await;
    }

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

    // Council 000037 (F4, F20), 8 December 2026: which asks a link
    // heeds was held only through whole links. A link whose far
    // end's name is proved lets go for one so proved alone; any
    // other lets go for either.
    #[tokio::test(start_paused = true)]
    async fn a_link_lets_go_for_one_whose_name_is_proved_no_worse() {
        for (holds, asks, lets_go) in [
            (Name::Proved, Name::Proved, true),
            (Name::Proved, Name::Unproved, false),
            (Name::Unproved, Name::Proved, true),
            (Name::Unproved, Name::Unproved, true),
        ] {
            let skiff = Memory::default();
            let (_claim, mut stood) = claimed_as(&skiff, "kestrel", holds)
                .await
                .expect("none holds it");
            let newer = tokio::spawn({
                let skiff = skiff.clone();
                async move { claimed_as(&skiff, "kestrel", asks).await.map(drop) }
            });
            let seen = superseded_as(&skiff, "kestrel", &mut stood);
            let seen = tokio::time::timeout(3 * LOOK_EVERY, seen).await;
            assert_eq!(seen.is_ok(), lets_go, "{holds:?} asked by {asks:?}");
            newer.abort();
        }
    }

    /// Holds `skiff` to giving kestrel's claim, as a proved link lets
    /// it go for its newer one, to that one and not to an end whose
    /// name isn't proved that looks for it first: one waiting since
    /// before the newer link asked where `waited`, and else one that
    /// dials as the claim is let go.
    async fn a_proved_ask_is_first_at_the_claim<S>(skiff: S, waited: bool)
    where
        S: Store + Clone + Send + Sync + 'static,
    {
        let (older, mut asks) = claimed_as(&skiff, "kestrel", Name::Proved)
            .await
            .expect("none holds it");
        let unproved = || {
            let skiff = skiff.clone();
            tokio::spawn(async move { claimed_as(&skiff, "kestrel", Name::Unproved).await })
        };
        // One that waits looks each quarter of a second from now, and
        // the newer proved link each quarter from a tenth on.
        let waiting = waited.then(unproved);
        tokio::time::sleep(LOOK_EVERY / 10).await;
        let newer = tokio::spawn({
            let skiff = skiff.clone();
            async move { claimed_as(&skiff, "kestrel", Name::Proved).await }
        });
        let asked = superseded_as(&skiff, "kestrel", &mut asks);
        let asked = tokio::time::timeout(PATIENCE, asked).await;
        assert!(asked.is_ok(), "the newer link didn't ask in time");
        // The older link saw the ask on a second from when the newer
        // began, which is one of the newer's own looks. An eighth on,
        // the one that waits looks next, 25 milliseconds later and a
        // tenth of a second before the newer does.
        tokio::time::sleep(LOOK_EVERY / 8).await;
        drop(older);
        // One that dials just then looks at once, before the newer.
        let unproved = waiting.unwrap_or_else(unproved);
        tokio::task::yield_now().await;
        let newer = tokio::time::timeout(PATIENCE, newer)
            .await
            .expect("the newer link is answered in time")
            .expect("its task runs to its end");
        assert!(
            newer.is_ok(),
            "waited {waited}: the newer proved link takes the claim: {:?}",
            newer.as_ref().err()
        );
        let unproved = tokio::time::timeout(PATIENCE, unproved)
            .await
            .expect("the unproved end is answered in time")
            .expect("its task runs to its end");
        let why = unproved.err().map(|why| why.to_string());
        assert!(
            matches!(&why, Some(why) if why.contains("already carries it here")),
            "waited {waited}: and the unproved end is refused as any is: {why:?}"
        );
    }

    // Council 000037 (F2, F12, F15, F23) and HBZALA 1563e184, 8
    // December 2026: a claim let go was free to whichever link
    // looked first. So an end no hand's pin let in, waiting out its
    // ten seconds under a name or dialling just then, took the
    // claim a proved link let go for its newer one, with that one's
    // ask read as the one that stood: the newer proved link was
    // refused when its ten seconds passed, as often as such an end
    // dialled. While a proved link asks for a claim, none whose name
    // isn't proved takes it, on the tests' store and on the folders
    // a machine runs.
    #[tokio::test(start_paused = true)]
    async fn no_unproved_end_that_waited_takes_the_claim_a_proved_link_asks_for() {
        a_proved_ask_is_first_at_the_claim(Memory::default(), true).await;
        let dir = tempfile::tempdir().expect("a temporary folder");
        let (mesh, claims) = (dir.path().join("mesh"), dir.path().join("claims"));
        let folders = Folders::open(&mesh, &claims).expect("the folders open");
        a_proved_ask_is_first_at_the_claim(folders, true).await;
    }

    // The same, for an end that dials as the claim is let go.
    #[tokio::test(start_paused = true)]
    async fn no_unproved_end_that_dials_takes_the_claim_a_proved_link_asks_for() {
        a_proved_ask_is_first_at_the_claim(Memory::default(), false).await;
        let dir = tempfile::tempdir().expect("a temporary folder");
        let (mesh, claims) = (dir.path().join("mesh"), dir.path().join("claims"));
        let folders = Folders::open(&mesh, &claims).expect("the folders open");
        a_proved_ask_is_first_at_the_claim(folders, false).await;
    }

    /// The folders a machine runs, under `dir`, and the file there a
    /// proved link keeps as it asks for kestrel's claim.
    fn folders_under(dir: &tempfile::TempDir) -> (Folders, std::path::PathBuf) {
        let (mesh, claims) = (dir.path().join("mesh"), dir.path().join("claims"));
        let folders = Folders::open(&mesh, &claims).expect("the folders open");
        (folders, claims.join("kestrel.asking"))
    }

    /// How many lines said on this thread hold `words`.
    fn said_times(words: &str) -> usize {
        let said = crate::lines::said();
        said.iter().filter(|line| line.contains(words)).count()
    }

    /// What a proved link says where it asks with nothing kept.
    const UNKEPT: &str = "kestrel's claim couldn't be kept for proved links as this link asks \
                          for it, so it asks with no hold on the claim: ";

    /// A proved link's ask for kestrel's claim at `skiff` while
    /// another holds it: the claim it is given once the older link
    /// lets go, and how many more lines hold `said`.
    async fn asked_while_held(skiff: &Folders, said: &str) -> (io::Result<Claim>, usize) {
        let (older, mut asks) = claimed_as(skiff, "kestrel", Name::Proved)
            .await
            .expect("none holds it");
        let (before, any) = (said_times(said), said_times(UNKEPT));
        let newer = tokio::spawn({
            let skiff = skiff.clone();
            async move { claimed_as(&skiff, "kestrel", Name::Proved).await }
        });
        let asked = superseded_as(skiff, "kestrel", &mut asks);
        let asked = tokio::time::timeout(PATIENCE, asked).await;
        assert!(asked.is_ok(), "the newer link didn't ask in time");
        drop(older);
        let newer = tokio::time::timeout(PATIENCE, newer)
            .await
            .expect("the newer link is answered in time")
            .expect("its task runs to its end");
        let any = said_times(UNKEPT) - any;
        assert!(
            any <= 1,
            "{any} lines of no hold for one ask, whatever their why"
        );
        (newer.map(|(claim, _)| claim), said_times(said) - before)
    }

    // Council 000042 (F2, F14, F19) and HBZALA 0f4bf581 (i), 8
    // December 2026: a proved link that couldn't keep the claim as
    // it asked for it went on and asked, which left the claim to
    // whichever link looked first, as it was before there was such a
    // hold, and no log said so. It asks and takes the claim all the
    // same, and says once why nothing was kept: here, what the store
    // says of a folder that stands where the file kept would.
    #[tokio::test(start_paused = true)]
    async fn a_proved_link_whose_store_keeps_nothing_for_it_says_so_once() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let (skiff, kept) = folders_under(&dir);
        std::fs::create_dir(&kept).expect("a folder in the file's place");
        let why = (skiff.keep_for_proved("kestrel").err())
            .expect("the store keeps nothing in a folder")
            .to_string();
        let unkept = format!("{UNKEPT}{why}");
        let (newer, said) = asked_while_held(&skiff, &unkept).await;
        assert!(newer.is_ok(), "it takes the claim: {:?}", newer.err());
        assert_eq!(
            said, 1,
            "said once that nothing was kept, and why: {unkept}"
        );
    }

    // The same, where the file was held whole at each of its tries,
    // as a look holds it for the moment it takes: the test holds it
    // so throughout.
    #[tokio::test(start_paused = true)]
    async fn a_proved_link_whose_file_is_held_whole_as_it_tries_says_so_once() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let (skiff, kept) = folders_under(&dir);
        let looked = std::fs::File::create(&kept).expect("the file kept");
        rustix::fs::flock(
            &looked,
            rustix::fs::FlockOperation::NonBlockingLockExclusive,
        )
        .expect("held whole");
        let held = format!("{UNKEPT}its file was held whole at each try for {LOOK_EVERY:?}");
        let (newer, said) = asked_while_held(&skiff, &held).await;
        assert!(newer.is_ok(), "it takes the claim: {:?}", newer.err());
        assert_eq!(said, 1, "said once that its file was held whole");
    }

    // Councils 000049 (F2, F6, F13) and 000051 (F4), 8 December 2026:
    // the line is for an ask that went with nothing kept. The same
    // ask with nothing in the way of its hold says no such line.
    #[tokio::test(start_paused = true)]
    async fn a_proved_link_that_keeps_the_claim_as_it_asks_says_no_such_line() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let (skiff, _) = folders_under(&dir);
        let (newer, said) = asked_while_held(&skiff, UNKEPT).await;
        assert!(newer.is_ok(), "it takes the claim: {:?}", newer.err());
        assert_eq!(said, 0, "it kept the claim as it asked, so it had a hold");
    }

    // Councils 000049 (F5) and 000051 (F4): nor does one whose file
    // was held whole at its first tries and let go before a
    // `LOOK_EVERY` had passed, as a look does: it tries until then,
    // keeps the claim, and so asks with a hold.
    #[tokio::test(start_paused = true)]
    async fn a_proved_link_whose_file_is_let_go_as_it_tries_says_no_such_line() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let (skiff, kept) = folders_under(&dir);
        let looked = std::fs::File::create(&kept).expect("the file kept");
        rustix::fs::flock(
            &looked,
            rustix::fs::FlockOperation::NonBlockingLockExclusive,
        )
        .expect("held whole");
        // A copy stays open to the test's end, as a forked child's
        // does for a moment: a hold let go by the close alone would
        // stand through it, and the test would fail each time.
        let copy = looked.try_clone().expect("a copy of the open file");
        assert!(
            matches!(skiff.keep_for_proved("kestrel"), Ok(None)),
            "the store keeps nothing while the file is held whole"
        );
        let let_go = tokio::spawn(async move {
            tokio::time::sleep(LOOK_EVERY / 2).await;
            // Let go by its unlock, never by its close alone: the hold
            // is the open file's, which a child another test forks
            // holds a copy of until it runs its program, and under a
            // paused clock the tries left can all pass in that moment.
            rustix::fs::flock(&looked, rustix::fs::FlockOperation::Unlock)
        });
        let (newer, said) = asked_while_held(&skiff, UNKEPT).await;
        (let_go.await.expect("its task runs to its end")).expect("the file is let go");
        assert!(newer.is_ok(), "it takes the claim: {:?}", newer.err());
        // Each line of no hold said on this thread, with its why, so
        // a failure says which it was: a file held, or the store's
        // own refusal.
        let lines = crate::lines::said();
        let unkept: Vec<_> = (lines.iter().filter(|line| line.contains(UNKEPT))).collect();
        assert_eq!(
            said, 0,
            "it kept the claim at a later try, so it had a hold: {unkept:?}"
        );
        drop(copy);
    }

    // Council 000052 (F2): the line is said once the ask is written,
    // so never of an ask the store refused. Here the store keeps
    // nothing and refuses the ask too, a link to itself standing
    // where the file kept would and a folder where the ask would,
    // so the store's two refusals read apart: the link is turned
    // away with the store's word of its ask, not of the keep it
    // refused and not for a claim held too long, and the line isn't
    // said.
    #[tokio::test(start_paused = true)]
    async fn a_proved_link_whose_ask_the_store_refuses_says_no_such_line() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let (skiff, kept) = folders_under(&dir);
        std::os::unix::fs::symlink(&kept, &kept)
            .expect("a link to itself in the kept file's place");
        std::fs::create_dir(kept.with_extension("newer")).expect("a folder in the ask's place");
        let (_older, _) = claimed_as(&skiff, "kestrel", Name::Proved)
            .await
            .expect("none holds it");
        let unkept = (skiff.keep_for_proved("kestrel").err())
            .expect("the store keeps nothing through a link to itself")
            .to_string();
        let refused = skiff
            .supersede("kestrel")
            .expect_err("the store refuses an ask in a folder")
            .to_string();
        assert_ne!(
            unkept, refused,
            "the store's word of the keep it refused and of the ask read apart"
        );
        let before = said_times(UNKEPT);
        let newer = claimed_as(&skiff, "kestrel", Name::Proved).await;
        assert_eq!(
            newer.err().map(|error| error.to_string()),
            Some(refused),
            "it is turned away with what the store said of its ask"
        );
        assert_eq!(
            said_times(UNKEPT),
            before,
            "no ask was written, so none went with no hold"
        );
    }
}
