//! Whether the hour asks the owners of Joel's misses for their checks. At
//! 19:24 on 29 November the orchestrator suspended the test asked for each
//! old miss, under Joel's word at 19:12: "we need to have everyone
//! contributing value equal to its cost and delivering core value instead
//! of busy work". So the card still counts the misses, and while the
//! switch is there no owner is asked of them; a hurt heard from then on is
//! still answered and fixed through the pains.
//!
//! Nor, since 19:43 that day, is anyone asked of a slipped date or one at
//! risk while its own switch is there: no one keeps the dates now and no
//! keeper is named, so asking an owner of their date is the keeper's ask
//! no one makes. Those count on the card too, asked of no one; an undated
//! hold is still asked of its holder, since that asks for a date, not
//! after one.
//!
//! The same switch spares the orchestrator the cite asked for each time it
//! tells Joel: it suspended that ledger with the dates at 19:24 that day.
//! The card still counts the lines citing no one's word.

use std::path::Path;

use super::super::{Class, Measure, at_risk, cited, slips, told_late};
use super::UNTESTED;

/// The file home.nix writes in the account's config folder when its
/// `askMisses` is false, to stop asking the misses' owners while the card
/// still counts them, so the asks can be switched on and off without a
/// revert. A file rather than the unit's environment, so a run by hand
/// reads the same switch as the timer's.
pub const SWITCHED_OFF: &str = "cadence/misses-asks-off";

/// The file home.nix writes there when its `askDates` is false, to stop
/// asking owners of their slipped dates and dates at risk, read as the
/// misses' switch is.
pub const DATES_OFF: &str = "cadence/dates-asks-off";

/// What the card adds to a misses measure's words while the asks are off,
/// so it doesn't read as a count whose owners are asked.
const UNASKED: &str = " (asks switched off: no owner is asked)";

/// What the card adds to a slipped or at-risk dates measure's words while
/// their asks are off, as no one keeps the dates.
const UNKEPT: &str = " (no one keeps dates since 29 November: no owner is asked)";

/// What the card adds to the lines citing no owner while the dates' asks
/// are off, as the cite ledger was suspended with them.
const UNCITED: &str = " (the cite ledger is suspended since 29 November: no one is asked)";

/// Whom the hour asks of the lines its switches cover.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Asking {
    /// Whether the owners of Joel's misses are asked of them.
    pub misses: bool,
    /// Whether owners are asked of their slipped dates and dates at risk,
    /// and the orchestrator of the cites for the times it tells Joel.
    pub dates: bool,
}

impl Asking {
    /// Every owner asked, as before either switch, as the tests file.
    #[cfg(test)]
    pub const ALL: Self = Self {
        misses: true,
        dates: true,
    };

    /// Whom the hour asks, as `config_home` says: the misses' owners unless
    /// [`SWITCHED_OFF`] is there, the dates' unless [`DATES_OFF`] is. A
    /// folder that can't be read asks no one, since a switch unseen would
    /// ask owners it was set to spare.
    #[must_use]
    pub fn read(config_home: &Path) -> Self {
        let on = |file: &str| config_home.join(file).try_exists().is_ok_and(|off| !off);
        Self {
            misses: on(SWITCHED_OFF),
            dates: on(DATES_OFF),
        }
    }

    /// Whether the hour asks of `m`'s lines, as far as the switches say.
    #[must_use]
    pub fn of(self, m: &Measure) -> bool {
        (self.misses || !of_misses(m)) && (self.dates || !of_dates(m) && !of_cites(m))
    }
}

/// Whether `m` counts Joel's misses, whose owners the switch spares: those
/// still open, and those whose check doesn't run yet.
#[must_use]
pub fn of_misses(m: &Measure) -> bool {
    m.class == Class::Miss || m.key == UNTESTED
}

/// Whether `m` counts slipped dates or dates at risk, the dates keeper's
/// to ask of their owners while one kept them.
#[must_use]
pub fn of_dates(m: &Measure) -> bool {
    m.class == Class::Slip && of_dates_key(&m.key)
}

/// Whether `m` counts the lines to Joel citing no owner's word, whose
/// cites the dates' switch spares.
#[must_use]
pub fn of_cites(m: &Measure) -> bool {
    m.class == Class::Cells && of_cites_key(&m.key)
}

/// Whether the measure keyed `key`, or an ask filed under it, counts the
/// lines citing no owner's word.
#[must_use]
pub fn of_cites_key(key: &str) -> bool {
    key == cited::KEY || key.starts_with(&format!("{}:", cited::KEY))
}

/// Whether the measure keyed `key` counts the asks list's own dates: its
/// slips, parked ones included, its dates at risk and those told late.
/// Not the undated holds, which ask for a date rather than after one, nor
/// the merge net's quarantined tests with no date, whose owner the net
/// names and which no dates keeper ever asked.
#[must_use]
pub fn of_dates_key(key: &str) -> bool {
    [slips::SLIPS, at_risk::KEY, told_late::KEY]
        .iter()
        .any(|of| key.starts_with(of))
}

/// Whether the card marks `m` as asked of no one, so it neither leads the
/// hour's drag nor is named first work for an owner no one asks.
#[must_use]
pub fn unasked(m: &Measure) -> bool {
    m.says.contains(UNASKED) || m.says.contains(UNKEPT) || m.says.contains(UNCITED)
}

/// Marks each measure among `measures` that `asking` asks no one of, so
/// the card says so where it shows the count.
pub fn spared(measures: &mut [Measure], asking: Asking) {
    for m in measures.iter_mut().filter(|m| !asking.of(m)) {
        m.says.push_str(if of_dates(m) {
            UNKEPT
        } else if of_cites(m) {
            UNCITED
        } else {
            UNASKED
        });
    }
}

#[cfg(test)]
mod tests {
    use std::fs;

    use super::super::super::holds;
    use super::*;

    #[test]
    fn owners_are_asked_unless_the_switch_is_there_or_the_folder_cant_be_read() {
        let dir = tempfile::tempdir().expect("the test's folder couldn't be made");
        assert!(
            Asking::read(dir.path()) == Asking::ALL,
            "no switch, yet the owners weren't asked"
        );
        let off = dir.path().join(SWITCHED_OFF);
        fs::create_dir_all(off.parent().expect("the switch has a folder"))
            .expect("the switch's folder couldn't be made");
        fs::write(&off, "").expect("the switch couldn't be made");
        assert_eq!(
            Asking::read(dir.path()),
            Asking {
                misses: false,
                dates: true
            },
            "the misses' switch was there, yet their owners were asked, or the dates' weren't"
        );
        fs::write(dir.path().join(DATES_OFF), "").expect("the switch couldn't be made");
        assert_eq!(
            Asking::read(dir.path()),
            Asking {
                misses: false,
                dates: false
            },
            "the dates' switch was there, yet their owners were asked"
        );
        // A file where the config folder should be can't be read through,
        // for root as for anyone, so it stands for a folder unread.
        let blocked = dir.path().join("not-a-folder");
        fs::write(&blocked, "").expect("the stand-in file couldn't be made");
        assert_eq!(
            Asking::read(&blocked),
            Asking {
                misses: false,
                dates: false
            },
            "a config folder that couldn't be read asked owners a switch may spare"
        );
    }

    #[test]
    fn the_lines_citing_no_one_say_the_cite_ledger_is_suspended_only_with_the_dates_asks_off() {
        let uncited = || Measure {
            key: cited::KEY.to_owned(),
            class: Class::Cells,
            says: "count".to_owned(),
            now: 1.0,
            target: Some(0.0),
            owner: "WCJQSG".to_owned(),
            behind: Vec::new(),
        };
        let mut asked = [uncited()];
        spared(&mut asked, Asking::ALL);
        assert_eq!(
            asked[0].says, "count",
            "asking every owner, the uncited lines said no one is asked"
        );
        let mut misses_off = [uncited()];
        spared(
            &mut misses_off,
            Asking {
                misses: false,
                dates: true,
            },
        );
        assert_eq!(
            misses_off[0].says, "count",
            "the misses' asks off, the uncited lines said no one is asked"
        );
        let mut off = [uncited()];
        spared(
            &mut off,
            Asking {
                misses: true,
                dates: false,
            },
        );
        assert_eq!(
            off[0].says,
            format!("count{UNCITED}"),
            "the dates' asks off, the uncited lines didn't say the cite ledger is suspended"
        );
        assert!(
            unasked(&off[0]),
            "the uncited lines marked suspended weren't read as asked of no one"
        );
    }

    #[test]
    fn only_the_counts_switched_off_say_no_owner_is_asked() {
        let measure = |key: &str, class: Class| Measure {
            key: key.to_owned(),
            class,
            says: "count".to_owned(),
            now: 1.0,
            target: Some(0.0),
            owner: "T6E7X6".to_owned(),
            behind: Vec::new(),
        };
        let all = [
            measure("misses", Class::Miss),
            measure(UNTESTED, Class::Cells),
            measure("cells-idle", Class::Cells),
            measure("dates-at-risk", Class::Slip),
            measure(holds::KEY, Class::Slip),
            measure("quarantine-undated", Class::Slip),
            measure("dates-told-late-derived", Class::Slip),
        ];
        let mut asked = all.clone();
        spared(&mut asked, Asking::ALL);
        assert!(
            asked.iter().all(|m| m.says == "count"),
            "asking every owner, a count still said no owner is asked: {asked:?}"
        );
        let mut dates_off = all.clone();
        let dates_only = Asking {
            misses: true,
            dates: false,
        };
        spared(&mut dates_off, dates_only);
        let says: Vec<&str> = dates_off.iter().map(|m| m.says.as_str()).collect();
        let dates = format!("count{UNKEPT}");
        assert_eq!(
            says,
            ["count", "count", "count", &dates, "count", "count", &dates],
            "the dates' asks off, the dates at risk or told late didn't say no one keeps them, \
             or another count did, the undated holds or the net's undated quarantine among them"
        );
        let mut off = all;
        spared(
            &mut off,
            Asking {
                misses: false,
                dates: false,
            },
        );
        let says: Vec<&str> = off.iter().map(|m| m.says.as_str()).collect();
        let misses = format!("count{UNASKED}");
        assert_eq!(
            says,
            [&misses, &misses, "count", &dates, "count", "count", &dates],
            "asks off, the misses counts didn't say no owner is asked, or another did"
        );
        assert_eq!(
            off.iter().map(unasked).collect::<Vec<_>>(),
            [true, true, false, true, false, false, true],
            "the measures marked asked of no one weren't the ones read as unasked"
        );
    }
}
