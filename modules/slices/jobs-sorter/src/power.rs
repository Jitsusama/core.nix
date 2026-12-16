//! Reads whether the machine runs on its battery, for the brake, which
//! holds builds and jobs down while it does (`src/brake.rs`).
//!
//! On 15 December the laptop ran 34 minutes off its dock at 34 W with a
//! terminal and a browser in use: nine tenths of what it drew wasn't
//! Joel's, and 87% of one processor of it sat in jobs.slice.
//!
//! A machine runs on its battery when it has one of its own and nothing
//! else supplies it, as the node's own fact says it
//! (mycelium/src/facts.rs). A peripheral's battery, a mouse's, is none
//! of the machine's, and a machine with no battery never runs on one,
//! so a desk machine and a cloud one are never braked for it. A supply
//! that can't be read supplies nothing and is no battery, so a folder
//! that can't be listed reads as mains: the brake is for a battery seen
//! draining, never for one guessed at.

use std::fs;
use std::path::Path;

/// Where the kernel lists the machine's power supplies.
pub const SUPPLIES: &str = "/sys/class/power_supply";

/// How many looks pass between reads: a dock leaving is acted on within
/// ten looks, and nine looks in ten read nothing.
pub const EVERY: u32 = 10;

/// Whether the machine whose supplies are listed under `supplies` runs
/// on its battery now.
pub fn on_battery(supplies: &Path) -> bool {
    let Ok(listed) = fs::read_dir(supplies) else {
        return false;
    };
    let (mut battery, mut plugged) = (false, false);
    for supply in listed.filter_map(Result::ok) {
        let read = |file: &str| {
            // A file a supply doesn't have, as a charger has no `scope`
            // and a battery no `online`, says nothing of it, and so does
            // one that can't be read: no kind is no battery, and no
            // `online` supplies nothing.
            fs::read_to_string(supply.path().join(file))
                .map(|said| said.trim().to_owned())
                .unwrap_or_default()
        };
        if read("scope") == "Device" {
            continue;
        }
        match read("type").as_str() {
            "Battery" => battery = true,
            "" => {}
            _ => plugged |= read("online") == "1",
        }
    }
    battery && !plugged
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
            for (name, files) in supplies {
                let supply = folder.join(name);
                fs::create_dir_all(&supply).unwrap();
                for (file, said) in *files {
                    fs::write(supply.join(file), format!("{said}\n")).unwrap();
                }
            }
            fs::create_dir_all(&folder).unwrap();
            Supplies(folder)
        }
    }

    impl Drop for Supplies {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    const BATTERY: (&str, &[(&str, &str)]) = ("BAT0", &[("type", "Battery"), ("capacity", "58")]);

    #[test]
    fn a_laptop_off_its_charger_runs_on_its_battery() {
        let off = Supplies::of(
            "off",
            &[BATTERY, ("AC", &[("type", "Mains"), ("online", "0")])],
        );
        assert!(
            on_battery(&off.0),
            "a battery with its charger offline wasn't read as the supply"
        );
        let alone = Supplies::of("alone", &[BATTERY]);
        assert!(
            on_battery(&alone.0),
            "a battery with no other supply listed wasn't read as the supply"
        );
    }

    #[test]
    fn a_laptop_on_any_charger_does_not() {
        let mains = Supplies::of(
            "mains",
            &[BATTERY, ("AC", &[("type", "Mains"), ("online", "1")])],
        );
        assert!(!on_battery(&mains.0), "a charger online read as battery");
        let dock = Supplies::of(
            "dock",
            &[
                BATTERY,
                ("AC", &[("type", "Mains"), ("online", "0")]),
                (
                    "ucsi-source-psy-USBC000:001",
                    &[("type", "USB"), ("online", "1")],
                ),
            ],
        );
        assert!(
            !on_battery(&dock.0),
            "a dock's USB-C supply read as battery"
        );
    }

    #[test]
    fn a_machine_with_no_battery_of_its_own_never_does() {
        let desk = Supplies::of("desk", &[]);
        assert!(
            !on_battery(&desk.0),
            "a machine with no supply read as battery"
        );
        let mouse = Supplies::of(
            "mouse",
            &[(
                "hidpp_battery_0",
                &[("type", "Battery"), ("scope", "Device"), ("capacity", "40")],
            )],
        );
        assert!(
            !on_battery(&mouse.0),
            "a mouse's battery read as the machine's"
        );
        let missing =
            std::env::temp_dir().join(format!("sorter-power-none-{}", std::process::id()));
        assert!(
            !on_battery(&missing),
            "no folder of supplies read as battery"
        );
        let unread = Supplies::of("unread", &[("BAT0", &[("capacity", "58")])]);
        assert!(
            !on_battery(&unread.0),
            "a supply of no kind read as a battery"
        );
    }
}
