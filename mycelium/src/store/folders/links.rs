//! How each machine's links fared, as the claims folder keeps it:
//! when each ended, a day's worth in the machine's `.ended` file, and
//! when the refusal its `.refused` file keeps was written.

use std::time::{SystemTime, UNIX_EPOCH};

use super::{Folders, plain_at, read, safe};

impl Folders {
    /// When each link with `machine` kept here ended, oldest first; none
    /// for a machine whose name isn't safe as a file's, or never ended.
    pub(super) fn ended_at(&self, machine: &str) -> Vec<i64> {
        safe(machine)
            .ok()
            .and_then(|name| self.plain.read(&self.claims.join(format!("{name}.ended"))))
            .unwrap_or_default()
    }

    /// When the file that keeps why a link with `machine` was last
    /// refused was written, in whole seconds since the epoch
    /// ([`whole_seconds`]); none where no why is read
    /// ([`crate::store::Store::link_refused`]), for a name that isn't
    /// safe as a file's, and where the file system gives no time.
    ///
    /// Each refusal writes that file anew, so its writing is when
    /// the refusal was kept, by this machine's clock as its file
    /// system reads it, and a refusal kept by a build that asks no
    /// time is dated all the same. A state folder copied without its
    /// files' times is dated by the copy. Only a file a why is read
    /// from is dated, opened as that read opens it: a plain file
    /// that holds one, or a link to such a file. So a folder in its
    /// place, a file cut short or one that can't be opened says no
    /// time, as it says no why, and nothing is learnt here of a file
    /// that holds no refusal. The why is read and the file then
    /// opened anew for its time: one kept between the two is dated
    /// as the later.
    pub(super) fn refused_at(&self, machine: &str) -> Option<i64> {
        let kept = self.claims.join(format!("{}.refused", safe(machine).ok()?));
        read::<String>(&kept)?;
        whole_seconds(plain_at(&kept).ok()?.metadata().ok()?.modified().ok()?)
    }
}

/// `written`, a file's time, in whole seconds since the epoch, the
/// part of a second dropped downward on either side of it: a number
/// below nought for a time before the epoch, so one a part of a
/// second before it is a second before it and never the epoch. None
/// for a time further off than the count holds, and the count's
/// furthest second is held: it is taken from none, never turned
/// about, since the count holds one second more before the epoch
/// than after it.
pub(in crate::store) fn whole_seconds(written: SystemTime) -> Option<i64> {
    match written.duration_since(UNIX_EPOCH) {
        Ok(since) => i64::try_from(since.as_secs()).ok(),
        Err(before) => {
            let before = before.duration();
            let part = i64::from(before.subsec_nanos() > 0);
            let whole = 0_i64.checked_sub_unsigned(before.as_secs())?;
            whole.checked_sub(part)
        }
    }
}
