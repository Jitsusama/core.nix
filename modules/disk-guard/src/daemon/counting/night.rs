//! A night's count of the disks as far as it has got, which a pass
//! that didn't end it hands to the next: the disks done, the roots
//! asked through, and the disks another count holds. A pass ends
//! short of the night where the guard stopped it, where a disk was
//! moved under it and where another count held a disk, and the pass
//! after goes on with what is left, so no disk counted is read again
//! and what the night said is said once.

use super::by_night::{Hears, said};
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

/// How a pass of a night's count ended.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Ended {
    /// Every disk was tried and one at least counted, the rest
    /// failed as another try tonight wouldn't mend: the next count
    /// waits most of a day, whichever guard makes it.
    Whole,
    /// No disk was counted, and one at least could have been: a
    /// count failed or wasn't kept, or no root was there to count
    /// a disk through. This guard leaves it until tomorrow, and
    /// one started after tries at once, so starting the guard
    /// again is how a mended cause is counted.
    Nothing,
    /// Roots are declared, every disk one is on is one a count
    /// reads nothing of, as one of another kind is where no walk
    /// is asked for, and none that isn't lies where one reads, so
    /// there is none to count and nothing to mend: left until
    /// tomorrow without a word, night after night.
    OtherKinds,
    /// The guard told it to stop, for a writers' hold, the end of
    /// its hours, no power to spare or a nearly full disk: the night goes
    /// on at the next step it may.
    Short,
    /// An operation moved a disk as it was read: the night goes on
    /// once the disk has been still.
    Moved,
    /// Another count held a disk, and every other was tried: the
    /// night goes on five minutes later with what is left of it.
    Held,
}

impl Ended {
    /// Whether the night's count is over, as `night` stands: nothing
    /// of it is tried again before tomorrow.
    pub fn over(self, night: &Night) -> bool {
        match self {
            Ended::Whole | Ended::Nothing | Ended::OtherKinds => true,
            Ended::Held => night.spent(),
            Ended::Short | Ended::Moved => false,
        }
    }
}

/// How many passes of a night may find a disk held by another count
/// before the night leaves it: the first and twelve more, each five
/// minutes after the one before ended, so about an hour where the
/// guard may count throughout. Passes and not a clock's hour, so a
/// night the guard couldn't go on with, as under a writers' hold,
/// never says of a disk it tried once that it waited the hour for it.
pub(super) const PASSES: usize = 13;

/// What a night's count tried: whether a disk was counted, how many
/// counts were asked for that answered of a disk, how many of those
/// answered that it is of another kind, and how many roots were none
/// to count a disk through. A disk of another kind is answered once
/// for each root on it, since what a root answers is all that says
/// which disk it was on then.
#[derive(Clone, Default)]
pub(super) struct Tried {
    pub any: bool,
    pub disks: usize,
    pub other: usize,
    pub unrooted: usize,
}

impl Tried {
    /// How a night that ran through every disk ended, `lost` roots
    /// lying where a count reads and roots `declared` or not.
    fn ended(&self, lost: usize, declared: bool) -> Ended {
        // Nothing a count reads was there to count, or to lose.
        let none_read = self.other == self.disks && lost == 0 && self.unrooted == 0;
        match (self.any, declared && none_read) {
            (true, _) => Ended::Whole,
            (false, true) => Ended::OtherKinds,
            (false, false) => Ended::Nothing,
        }
    }
}

/// A night's count as far as it got.
#[derive(Clone, Default)]
pub(super) struct Night {
    /// When its first pass began, in wall seconds.
    pub began: f64,
    /// The disks done, and the roots asked through.
    pub done: BTreeSet<u64>,
    pub asked: BTreeSet<PathBuf>,
    pub tried: Tried,
    /// The roots whose disks another count held at its last pass,
    /// those it has said wait, and how many passes ended with a disk
    /// held.
    held: Vec<PathBuf>,
    waits: BTreeSet<PathBuf>,
    passes: usize,
    /// The disks whose count a stop cut short, in the order they were
    /// cut, each until a count of it is kept: asked through after
    /// every other disk, on this night and on those that come after.
    pub short: Vec<u64>,
}

impl Night {
    /// A night whose first pass begins at `now`, after one that left
    /// the counts of the disks `short` cut short.
    pub fn beginning(now: f64, short: Vec<u64>) -> Night {
        Night {
            began: now,
            short,
            ..Night::default()
        }
    }

    /// Notes that a stop cut the count of `disk` short: it is the
    /// last cut, whenever it was cut before.
    pub fn cut_short(&mut self, disk: u64) {
        self.kept(disk, disk);
        self.short.push(disk);
    }

    /// Notes a count kept of the disk a look `named`, which the count
    /// itself numbered `kept`: cut short no longer, by either number.
    pub fn kept(&mut self, named: u64, kept: u64) {
        self.short.retain(|cut| *cut != named && *cut != kept);
    }

    /// Whether it is none to go on from at `now`: begun most of a day
    /// ago, as one stopped at its hours' end is by the next night, or
    /// after now, by a clock since set back. The night then begins
    /// anew, and reads again only what changed.
    pub fn stale(&self, now: f64) -> bool {
        crate::counting::due(Some(self.began), now)
    }

    /// Begins a pass: each root whose disk was held at the last one,
    /// ended or not, is asked through again at this.
    pub fn resumes(&mut self) {
        for root in self.held.drain(..) {
            self.asked.remove(&root);
        }
    }

    /// Notes that another count holds the disk `root` is on, which is
    /// said once a night of each root found so: a count by hand runs
    /// for minutes.
    pub fn holds(&mut self, root: &Path, hears: Option<&Hears>) {
        if self.waits.insert(root.to_owned()) {
            let again = PASSES - 1;
            let waits = format!(
                "disk-guard: the count of the disk that {} is on waits for another \
                 count of it to end: it is tried again five minutes after each pass \
                 that finds it held, {again} times at most",
                root.display()
            );
            said(hears, &waits);
        }
        self.held.push(root.to_owned());
    }

    /// How a pass that tried every disk left to it ended, `lost`
    /// roots lying where a count reads and roots `declared` or not.
    pub fn ended(&mut self, lost: usize, declared: bool) -> Ended {
        if self.held.is_empty() {
            return self.tried.ended(lost, declared);
        }
        self.passes += 1;
        Ended::Held
    }

    /// Whether it has found a disk held at as many passes as it may.
    pub fn spent(&self) -> bool {
        self.passes >= PASSES
    }

    /// What is said of each disk another count held at its last pass,
    /// as the night leaves it: how often it was passed, and the
    /// command that counts it now.
    pub fn left(&self) -> impl Iterator<Item = String> + '_ {
        self.held.iter().map(|root| {
            // The path as a shell reads it back, since the line names
            // a command to run as root.
            let typed = crate::cli::shell_path(root);
            format!(
                "disk-guard: another count still holds the disk that {} is on after the \
                 {} passes this night made of what it holds, so it is left until \
                 tomorrow, or counted now by `sudo disk-guard account --count {typed}`",
                root.display(),
                self.passes
            )
        })
    }
}

#[cfg(test)]
mod tests {
    use super::Night;

    // A disk cut short again is the last cut, whenever it was cut
    // before, and one a count of was kept is cut short no longer, by
    // the number a look gave it or by the count's own: left where it
    // was first cut, the disk no night can finish stayed ahead of one
    // stopped once.
    #[test]
    fn a_disk_cut_short_again_is_the_last_cut_until_a_count_of_it_is_kept() {
        let mut night = Night::beginning(0.0, vec![1, 2]);
        night.cut_short(1);
        let cut = night.short.clone();
        night.kept(2, 9);
        night.cut_short(3);
        night.kept(8, 1);
        assert_eq!(
            (cut, night.short),
            (vec![2, 1], vec![3]),
            "a disk cut short again kept its place, or one a count of was kept by \
             either number is cut short still"
        );
    }
}
