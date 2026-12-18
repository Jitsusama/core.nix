//! How a worker's node wakes the sessions a look found owed a line
//! ([`super`]): the wake file of each one's parked hold, the one
//! owed longest first and no more than the minute's count, and what
//! it says of those left past it.

use std::path::Path;
use std::sync::atomic::Ordering;

use tokio::time::Instant;

use super::super::super::Shared;
use super::super::stands;
use super::{COUNTED_FOR, Kept, OWED_MOST, WAKES_A_MINUTE, WOKEN_FOR, Woke, Woken, claimed};
use crate::store::Store;
use crate::wake::Parked;

impl<S: Store> Shared<S> {
    /// Wakes each session owed a line whose presence this node keeps for a
    /// parked hold, by its own mark, the one owed longest first: the wake
    /// file of that hold, written whole as a link writes one, in the node's
    /// own folder. One whose hold is claimed for a carry is passed over
    /// ([`claimed`]). Answers how many were left past the minute's count.
    pub(super) fn wake_owed(&self, kept: &mut Kept, now: Instant) -> usize {
        // A hold whose own time has come is woken by the same look.
        self.wake_timed(jiff::Timestamp::now());
        (kept.woken).retain(|_, woken| now.duration_since(woken.at) < WOKEN_FOR);
        if kept.owed.is_empty() && kept.woken.is_empty() {
            return 0;
        }
        // A folder of holds that can't be read says nothing of
        // its holds: each would read as parked no more, and every
        // session being started would be forgotten.
        if !crate::hold::can_be_read(&self.held) {
            return 0;
        }
        let (_, parked) = stands::wakes(&self.held);
        // A hold whose record says parked no more has started its session.
        kept.woken.retain(|_, woken| parked.contains(&woken.wake));
        // A hold claimed for a carry is that carry's until it ends.
        let mut waiting: Vec<(Instant, String, String)> = (parked.into_iter())
            .filter(|wake| !claimed::holds(wake))
            .filter_map(|wake| {
                let mark = crate::hold::read_small(&stands::kept_for(&wake))?;
                let session = mark.trim().to_owned();
                let since = kept.owed.get(&session)?.since;
                Some((since, session, wake))
            })
            .collect();
        waiting.sort();
        let mut reading = None;
        let mut left = 0;
        for (_, session, wake) in waiting {
            let reading = reading.get_or_insert_with(|| self.store.reading_away());
            let own = (reading.presences.iter())
                .find(|one| one.elsewhere.is_none() && one.session == session)
                .filter(|one| {
                    stands::says_parked(&one.body, &wake) && stands::this_boots(&one.body)
                });
            if own.is_none() {
                continue;
            }
            match Self::wake_one(kept, now, &session, &wake) {
                Woke::Now => kept.settle(&self.held, &session),
                Woke::Left => left += 1,
                Woke::Unwritten => {}
            }
        }
        left
    }

    /// Wakes `session`, parked in the hold `wake` wakes, for the
    /// line it is owed longest. One whose wake file stands already
    /// is its holder's to take, and one woken within [`WOKEN_FOR`]
    /// whose park is the one it was woken from is being started:
    /// neither is written or counted again, and the askers of the
    /// lines settled against a wake this node wrote join that
    /// wake's. A wake that can't be
    /// written is said once a session, hands its place in the count back
    /// and is tried at the next look.
    fn wake_one(kept: &mut Kept, now: Instant, session: &str, wake: &str) -> Woke {
        let owed = kept.owed.get(session);
        let Some(line) = owed.and_then(|owing| owing.lines.front()) else {
            return Woke::Unwritten;
        };
        let line = line.id.clone();
        let asking = owed.into_iter().flat_map(|owing| &owing.lines);
        let asking: Vec<String> = asking.filter_map(|one| one.asker.clone()).collect();
        let file = Path::new(wake);
        if let Some(woken) = kept.woken.get_mut(session) {
            if woken.written.is_some() {
                let more = OWED_MOST.saturating_sub(woken.askers.len());
                woken.askers.extend(asking.into_iter().take(more));
            }
            kept.told.unwoken.remove(session);
            return Woke::Now;
        }
        let mut written = None;
        if file.symlink_metadata().is_err() {
            if !kept.allows(now) {
                return Woke::Left;
            }
            let parked = Parked {
                session: session.to_owned(),
                addresses: Vec::new(),
                wake: file.to_owned(),
            };
            let at = jiff::Timestamp::now();
            if let Err(error) = crate::wake::wake(&parked, &line, at.as_millisecond()) {
                kept.woke.pop_back();
                if kept.told.unwoken.insert(session.to_owned()) {
                    said!("couldn't wake {session}, parked here, for {line}: {error}");
                }
                return Woke::Unwritten;
            }
            written = Some(at);
            said!("woke {session}, parked here, for {line}, which landed here for it");
        }
        kept.told.unwoken.remove(session);
        let woken = Woken {
            wake: wake.to_owned(),
            askers: written
                .map(|_| asking.into_iter().collect())
                .unwrap_or_default(),
            written,
            at: now,
            noted: Instant::now(),
        };
        kept.woken.insert(session.to_owned(), woken);
        Woke::Now
    }

    /// Says once that `left` sessions wait on the minute's count, and looks
    /// again as it next allows one, so none waits on a line.
    pub(super) fn say_left(&self, kept: &mut Kept, left: usize) {
        if left == 0 {
            kept.told.left = false;
            return;
        }
        if !std::mem::replace(&mut kept.told.left, true) {
            said!(
                "left {left} parked past the {WAKES_A_MINUTE} seats this node wakes a \
                 minute for lines that land; each is woken as the count allows, with no \
                 new line"
            );
        }
        let Some((first, _)) = kept.woke.front() else {
            return;
        };
        let allowed = *first + COUNTED_FOR;
        let Ok(runtime) = tokio::runtime::Handle::try_current() else {
            return;
        };
        if self.rousing.timed.swap(true, Ordering::SeqCst) {
            return;
        }
        let shared = self.clone();
        runtime.spawn(async move {
            tokio::time::sleep_until(allowed).await;
            shared.rousing.timed.store(false, Ordering::SeqCst);
            shared.look_apart();
        });
    }
}
