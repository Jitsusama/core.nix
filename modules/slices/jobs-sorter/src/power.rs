//! Follows whether the machine runs on its battery, for the hold on
//! agents' work while it does (`src/battery.rs`).
//!
//! A machine runs on its battery when it has one of its own, nothing
//! else supplies it and no battery of its own says it is charging or
//! full, which is the node's own fact (mycelium/src/facts.rs) with the
//! battery's word added: a laptop whose charger the kernel doesn't list
//! is then never read as on battery while plugged in. A peripheral's
//! battery, a mouse's, says `Device` for its scope and is none of the
//! machine's. Any supply that isn't a battery and whose `online` reads
//! other than nought supplies it, a programmable USB-C charger's 2 as a
//! fixed one's 1, and one supply saying so is enough, so a port left
//! saying it lifts the hold rather than lays it: the hold is for a
//! battery seen draining, never for one guessed at. A supply whose kind
//! can't be read is taken for neither, and a folder that can't be
//! listed is no reading at all, which is said once.
//!
//! It is read on a thread of its own, twice a minute, since a laptop's
//! charger and battery are asked of its embedded controller and each
//! read blocks until that answers (the node reads them once a minute
//! for the same reason), and the sorter's loop sorts work and brakes for
//! calls and must never wait on it. A machine whose first listing shows
//! no battery of its own, a desk machine or a cloud one, is read once
//! and never again. One that has shown a battery is read for as long as
//! the sorter runs: a battery that leaves the listing a moment, as one
//! does across a sleep or when its kind can't be read, then reads as no
//! battery to drain, which lifts the hold, and is held again once it is
//! back and draining. Ending there would leave the last answer standing
//! for good, and a hold laid on battery would never lift.

use std::fs;
use std::path::Path;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread;
use std::time::Duration;

/// Where the kernel lists the machine's power supplies.
pub const SUPPLIES: &str = "/sys/class/power_supply";

/// How long passes between reads, so a charger leaving is acted on
/// within half a minute.
const EVERY: Duration = Duration::from_secs(30);

/// What a machine's supplies say of it.
#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub enum Supplied {
    /// It has no battery of its own.
    NoBattery,
    /// It has one, and something else supplies it or the battery fills.
    Charger,
    /// It runs on its battery.
    Battery,
}

/// Whether the machine runs on its battery, from what the thread read
/// last.
pub struct Power {
    on_battery: Arc<AtomicBool>,
}

impl Power {
    /// Starts following the supplies listed under `supplies`.
    pub fn follow(supplies: &Path) -> Power {
        let on_battery = Arc::new(AtomicBool::new(false));
        let read = Arc::clone(&on_battery);
        let supplies = supplies.to_path_buf();
        let followed = thread::Builder::new()
            .name("power".into())
            .spawn(move || follow(&supplies, &read));
        if let Err(error) = followed {
            eprintln!(
                "jobs-sorter: the battery can't be followed, so agents' work isn't held on it: \
                 {error}"
            );
        }
        Power { on_battery }
    }

    /// Whether the machine ran on its battery when last read.
    pub fn on_battery(&self) -> bool {
        self.on_battery.load(Ordering::Relaxed)
    }
}

/// Reads the supplies under `supplies` into `on_battery` every
/// [`EVERY`], unless the first listing shows the machine has no battery
/// of its own.
fn follow(supplies: &Path, on_battery: &AtomicBool) {
    let (mut seen, mut unread) = (false, false);
    loop {
        let read = supplied(supplies);
        if !reads_on(read, seen) {
            return;
        }
        seen |= matches!(read, Some(Supplied::Charger | Supplied::Battery));
        on_battery.store(read == Some(Supplied::Battery), Ordering::Relaxed);
        if read.is_none() && !unread {
            eprintln!(
                "Can't list {}, so agents' work isn't held while the machine runs on its \
                 battery.",
                supplies.display()
            );
        }
        unread = read.is_none();
        thread::sleep(EVERY);
    }
}

/// Whether the supplies are read again after `read`: always once a
/// battery of the machine's own was `seen`, and otherwise unless they
/// list none.
fn reads_on(read: Option<Supplied>, seen: bool) -> bool {
    seen || read != Some(Supplied::NoBattery)
}

/// What the supplies listed under `supplies` say of the machine now, or
/// none when they can't be listed.
pub fn supplied(supplies: &Path) -> Option<Supplied> {
    let listed = fs::read_dir(supplies).ok()?;
    let (mut battery, mut fed) = (false, false);
    for supply in listed.filter_map(Result::ok) {
        let read = |file: &str| {
            // A file a supply doesn't have, as a charger has no `status`
            // and many a battery no `scope`, says nothing of it, and so
            // does one that can't be read: no kind is neither a battery
            // nor a charger, and no `online` supplies nothing.
            fs::read_to_string(supply.path().join(file))
                .map(|said| said.trim().to_owned())
                .unwrap_or_default()
        };
        if read("scope") == "Device" {
            continue;
        }
        match read("type").as_str() {
            "" => {}
            "Battery" => {
                battery = true;
                fed |= matches!(
                    read("status").as_str(),
                    "Charging" | "Full" | "Not charging"
                );
            }
            _ => fed |= !matches!(read("online").as_str(), "" | "0"),
        }
    }
    Some(match (battery, fed) {
        (false, _) => Supplied::NoBattery,
        (true, true) => Supplied::Charger,
        (true, false) => Supplied::Battery,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    /// A folder of supplies, each a name and its files, removed when
    /// dropped.
    struct Supplies(PathBuf);

    impl Supplies {
        fn of(case: &str, supplies: &[(&str, &[(&str, &str)])]) -> Supplies {
            let folder =
                std::env::temp_dir().join(format!("sorter-power-{case}-{}", std::process::id()));
            fs::create_dir_all(&folder).unwrap();
            for (name, files) in supplies {
                let supply = folder.join(name);
                fs::create_dir_all(&supply).unwrap();
                for (file, said) in *files {
                    fs::write(supply.join(file), format!("{said}\n")).unwrap();
                }
            }
            Supplies(folder)
        }

        fn says(&self) -> Option<Supplied> {
            supplied(&self.0)
        }
    }

    impl Drop for Supplies {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    const DRAINING: (&str, &[(&str, &str)]) =
        ("BAT0", &[("type", "Battery"), ("status", "Discharging")]);
    const UNPLUGGED: (&str, &[(&str, &str)]) = ("AC", &[("type", "Mains"), ("online", "0")]);

    #[test]
    fn a_laptop_off_its_charger_runs_on_its_battery() {
        let off = Supplies::of("off", &[DRAINING, UNPLUGGED]);
        assert_eq!(
            off.says(),
            Some(Supplied::Battery),
            "a battery draining with its charger offline wasn't the supply"
        );
        let unsaid = Supplies::of("unsaid", &[("BAT0", &[("type", "Battery")]), UNPLUGGED]);
        assert_eq!(
            unsaid.says(),
            Some(Supplied::Battery),
            "a battery of no status with its charger offline wasn't the supply"
        );
    }

    #[test]
    fn a_laptop_any_charger_feeds_does_not() {
        let mains = Supplies::of(
            "mains",
            &[DRAINING, ("AC", &[("type", "Mains"), ("online", "1")])],
        );
        assert_eq!(
            mains.says(),
            Some(Supplied::Charger),
            "a charger online read as battery"
        );
        // A programmable USB-C charger says 2 where a fixed one says 1.
        let dock = Supplies::of(
            "dock",
            &[
                DRAINING,
                UNPLUGGED,
                (
                    "ucsi-source-psy-USBC000:001",
                    &[("type", "USB"), ("online", "2")],
                ),
            ],
        );
        assert_eq!(
            dock.says(),
            Some(Supplied::Charger),
            "a dock's programmable supply read as battery"
        );
        // A laptop whose charger the kernel doesn't list.
        for status in ["Charging", "Full", "Not charging"] {
            let unlisted = Supplies::of(
                "unlisted",
                &[("BAT0", &[("type", "Battery"), ("status", status)])],
            );
            assert_eq!(
                unlisted.says(),
                Some(Supplied::Charger),
                "a battery saying {status} with no charger listed read as draining"
            );
        }
    }

    #[test]
    fn a_machine_with_no_battery_of_its_own_has_none() {
        let desk = Supplies::of("desk", &[]);
        assert_eq!(
            desk.says(),
            Some(Supplied::NoBattery),
            "a machine listing no supply was read as having a battery"
        );
        let mouse = Supplies::of(
            "mouse",
            &[(
                "hidpp_battery_0",
                &[
                    ("type", "Battery"),
                    ("scope", "Device"),
                    ("status", "Discharging"),
                ],
            )],
        );
        assert_eq!(
            mouse.says(),
            Some(Supplied::NoBattery),
            "a mouse's battery read as the machine's"
        );
        let unread = Supplies::of("unread", &[("BAT0", &[("status", "Discharging")])]);
        assert_eq!(
            unread.says(),
            Some(Supplied::NoBattery),
            "a supply of no kind read as a battery"
        );
    }

    // A charger listed offline beside a battery saying it is full: the
    // battery's word stands, since the hold is for one seen draining.
    #[test]
    fn a_battery_not_draining_outranks_a_charger_listed_offline() {
        for status in ["Full", "Not charging"] {
            let topped = Supplies::of(
                "topped",
                &[
                    ("BAT0", &[("type", "Battery"), ("status", status)]),
                    UNPLUGGED,
                ],
            );
            assert_eq!(
                topped.says(),
                Some(Supplied::Charger),
                "a battery saying {status} read as draining for a charger listed offline"
            );
        }
        // Two batteries, one filling: something feeds the machine.
        let two = Supplies::of(
            "two",
            &[
                DRAINING,
                ("BAT1", &[("type", "Battery"), ("status", "Charging")]),
                UNPLUGGED,
            ],
        );
        assert_eq!(
            two.says(),
            Some(Supplied::Charger),
            "two batteries, one charging, read as draining"
        );
    }

    // Council 000003 on core#12398: one reading of no battery, as a
    // battery's kind going unread gives, ended the thread with the last
    // answer standing, so a hold laid on battery never lifted.
    #[test]
    fn a_battery_once_seen_is_read_for_good() {
        assert!(
            !reads_on(Some(Supplied::NoBattery), false),
            "a machine listing no battery at first was read again"
        );
        for read in [
            Some(Supplied::NoBattery),
            Some(Supplied::Charger),
            Some(Supplied::Battery),
            None,
        ] {
            assert!(
                reads_on(read, true),
                "a machine that showed a battery stopped being read at {read:?}"
            );
        }
        for read in [Some(Supplied::Charger), Some(Supplied::Battery), None] {
            assert!(
                reads_on(read, false),
                "a machine not yet shown to lack a battery stopped being read at {read:?}"
            );
        }
    }

    #[test]
    fn supplies_that_cant_be_listed_are_no_reading() {
        let missing =
            std::env::temp_dir().join(format!("sorter-power-none-{}", std::process::id()));
        assert_eq!(
            supplied(&missing),
            None,
            "a folder that isn't there was read as a machine's supplies"
        );
    }
}
