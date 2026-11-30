//! Whether the hour asks the owners of Joel's misses for their checks. At
//! 19:24 on 29 November the orchestrator suspended the test asked for each
//! old miss, under Joel's word at 19:12: "we need to have everyone
//! contributing value equal to its cost and delivering core value instead
//! of busy work". So the card still counts the misses, and while the
//! switch is there no owner is asked of them; a hurt heard from then on is
//! still answered and fixed through the pains.

use std::path::Path;

use super::super::{Class, Measure};
use super::UNTESTED;

/// The file home.nix writes in the account's config folder when its
/// `askMisses` is false, to stop asking the misses' owners while the card
/// still counts them, so the asks can be switched on and off without a
/// revert. A file rather than the unit's environment, so a run by hand
/// reads the same switch as the timer's.
pub const SWITCHED_OFF: &str = "cadence/misses-asks-off";

/// What the card adds to a misses measure's words while the asks are off,
/// so it doesn't read as a count whose owners are asked.
const UNASKED: &str = " (asks switched off: no owner is asked)";

/// Whether the hour asks the misses' owners, as `config_home` says: unless
/// [`SWITCHED_OFF`] is there, it does. A folder that can't be read asks no
/// one, since a switch unseen would ask owners it was set to spare.
#[must_use]
pub fn asking(config_home: &Path) -> bool {
    config_home
        .join(SWITCHED_OFF)
        .try_exists()
        .is_ok_and(|off| !off)
}

/// Whether `m` counts Joel's misses, whose owners the switch spares: those
/// still open, and those whose check doesn't run yet.
#[must_use]
pub fn of_misses(m: &Measure) -> bool {
    m.class == Class::Miss || m.key == UNTESTED
}

/// Marks each misses measure among `measures` as asked of no one, unless
/// `asking`, so the card says so where it shows the count.
pub fn spared(measures: &mut [Measure], asking: bool) {
    if asking {
        return;
    }
    for m in measures.iter_mut().filter(|m| of_misses(m)) {
        m.says.push_str(UNASKED);
    }
}

#[cfg(test)]
mod tests {
    use std::fs;

    use super::*;

    #[test]
    fn owners_are_asked_unless_the_switch_is_there_or_the_folder_cant_be_read() {
        let dir = tempfile::tempdir().expect("the test's folder couldn't be made");
        assert!(
            asking(dir.path()),
            "no switch, yet the owners weren't asked"
        );
        let off = dir.path().join(SWITCHED_OFF);
        fs::create_dir_all(off.parent().expect("the switch has a folder"))
            .expect("the switch's folder couldn't be made");
        fs::write(&off, "").expect("the switch couldn't be made");
        assert!(
            !asking(dir.path()),
            "the switch was there, yet the owners were asked"
        );
        // A file where the config folder should be can't be read through,
        // for root as for anyone, so it stands for a folder unread.
        let blocked = dir.path().join("not-a-folder");
        fs::write(&blocked, "").expect("the stand-in file couldn't be made");
        assert!(
            !asking(&blocked),
            "a config folder that couldn't be read asked owners a switch may spare"
        );
    }

    #[test]
    fn only_the_misses_counts_say_no_owner_is_asked_and_only_when_asks_are_off() {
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
        ];
        let mut asked = all.clone();
        spared(&mut asked, true);
        assert!(
            asked.iter().all(|m| m.says == "count"),
            "asking, a count still said no owner is asked: {asked:?}"
        );
        let mut off = all;
        spared(&mut off, false);
        let says: Vec<&str> = off.iter().map(|m| m.says.as_str()).collect();
        assert_eq!(
            says,
            [
                &format!("count{UNASKED}"),
                &format!("count{UNASKED}"),
                "count"
            ],
            "asks off, the misses counts didn't say no owner is asked, or another did"
        );
    }
}
