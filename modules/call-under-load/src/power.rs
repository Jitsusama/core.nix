//! Whether this machine runs on its battery, when the hour's test call
//! rests. The call's two Chromiums take about 1.4 cores for two and a
//! half minutes (src/gate.rs), and a call each hour is no work of
//! Joel's own: on a battery it spends what he carries with him. So a run
//! on battery makes no call, and writes when it rested for cadence,
//! which else counts the hours with no figures as a fault once there
//! are six (cadence's src/hour/measures/apps.rs).

use serde_json::json;
use std::fs;
use std::io;
use std::path::Path;

/// Where the kernel lists what powers the machine, under the root.
const SUPPLIES: &str = "sys/class/power_supply";

/// The file, beside the hour, that says when a run last rested on
/// battery: `{"at": seconds}`, written whole. cadence reads it by this
/// name.
pub const RESTED: &str = "on-battery.json";

/// What a supply's file under `at` says, trimmed, or nothing where it
/// can't be read: a supply need not have every file, as a charger has
/// no `status`.
fn said(at: &Path, file: &str) -> String {
    // A file that can't be read says nothing, and nothing said never
    // rests the call.
    fs::read_to_string(at.join(file))
        .unwrap_or_default()
        .trim()
        .to_owned()
}

/// The battery this machine runs on, by the kernel's name for it, with
/// `root` standing for `/`: one of the machine's own that says it's
/// discharging, while nothing else that powers the machine says it's
/// online. A battery of something plugged in, as a mouse's, whose scope
/// is `Device`, is no battery of the machine's. A charger online beside
/// a battery still draining, as a weak one leaves it, is no rest: the
/// machine is at a desk. Nothing listed, or nothing readable, is no
/// battery, so a machine that can't tell makes its call as before.
pub fn on_battery(root: &Path) -> Option<String> {
    // A folder that can't be listed names no battery, so the call runs.
    let supplies = fs::read_dir(root.join(SUPPLIES)).ok()?;
    let mut draining = None;
    for supply in supplies.flatten() {
        let at = supply.path();
        if said(&at, "type") == "Battery" {
            if said(&at, "scope") != "Device" && said(&at, "status") == "Discharging" {
                let name = supply.file_name().to_string_lossy().into_owned();
                // The first by name, so the line reads the same each hour.
                if draining.as_ref().is_none_or(|first| name < *first) {
                    draining = Some(name);
                }
            }
        } else if said(&at, "online").parse::<u8>().is_ok_and(|on| on > 0) {
            return None;
        }
    }
    draining
}

/// Why the hour's call rests, as its line says it of the battery named.
pub fn why(battery: &str) -> String {
    format!(
        "this machine runs on its battery, {battery}, and a test call each hour isn't worth \
         the charge; it runs again on mains power"
    )
}

/// Keeps in `folder` that a run rested at `at`, seconds since 1970,
/// whole or not at all.
pub fn rested(folder: &Path, at: u64) -> io::Result<()> {
    fs::create_dir_all(folder)?;
    let part = folder.join(format!("{RESTED}.{}.part", std::process::id()));
    fs::write(&part, serde_json::to_vec(&json!({"at": at}))?)?;
    fs::rename(&part, folder.join(RESTED))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    /// A stand-in root under the temp folder, empty, named for its case.
    fn stand_in(name: &str) -> PathBuf {
        let root = std::env::temp_dir().join(format!("cul-power-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(&root).unwrap();
        root
    }

    /// A supply named `name` under `root` whose files say `files`.
    fn supply(root: &Path, name: &str, files: &[(&str, &str)]) {
        let at = root.join(SUPPLIES).join(name);
        fs::create_dir_all(&at).unwrap();
        for (file, says) in files {
            fs::write(at.join(file), format!("{says}\n")).unwrap();
        }
    }

    const BATTERY: [(&str, &str); 2] = [("type", "Battery"), ("status", "Discharging")];

    #[test]
    fn a_machine_rests_only_on_a_battery_of_its_own_with_nothing_else_online() {
        let root = stand_in("rests");
        assert_eq!(on_battery(&root), None, "no supplies listed rested it");
        supply(&root, "BAT1", &BATTERY);
        supply(&root, "BAT0", &BATTERY);
        supply(&root, "AC", &[("type", "Mains"), ("online", "0")]);
        assert_eq!(
            on_battery(&root).as_deref(),
            Some("BAT0"),
            "a draining battery with the charger off isn't the one named, the first by name"
        );
        supply(
            &root,
            "ucsi-source-psy",
            &[("type", "USB"), ("online", "1")],
        );
        assert_eq!(
            on_battery(&root),
            None,
            "a supply online beside a draining battery still rested it"
        );
        fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn a_battery_charging_full_or_of_a_device_plugged_in_rests_nothing() {
        for (case, files) in [
            (
                "charging",
                vec![("type", "Battery"), ("status", "Charging")],
            ),
            ("full", vec![("type", "Battery"), ("status", "Full")]),
            ("unsaid", vec![("type", "Battery")]),
            (
                "mouse",
                vec![
                    ("type", "Battery"),
                    ("status", "Discharging"),
                    ("scope", "Device"),
                ],
            ),
            ("typeless", vec![("status", "Discharging")]),
        ] {
            let root = stand_in(case);
            supply(&root, "BAT0", &files);
            let rests = on_battery(&root);
            fs::remove_dir_all(&root).unwrap();
            assert_eq!(rests, None, "a battery {case} rested the call");
        }
    }

    #[test]
    fn a_rest_is_kept_whole_with_its_second_and_says_which_battery() {
        let root = stand_in("kept");
        let folder = root.join("apps-under-load");
        rested(&folder, 1_794_700_000).unwrap();
        rested(&folder, 1_794_703_600).unwrap();
        let kept = fs::read_to_string(folder.join("on-battery.json")).unwrap();
        let left: Vec<String> = fs::read_dir(&folder)
            .unwrap()
            .flatten()
            .map(|entry| entry.file_name().to_string_lossy().into_owned())
            .collect();
        fs::remove_dir_all(&root).unwrap();
        assert_eq!(
            kept, r#"{"at":1794703600}"#,
            "the later rest isn't what's kept"
        );
        assert_eq!(left, ["on-battery.json"], "a part was left beside it");
        assert_eq!(
            why("BAT0"),
            "this machine runs on its battery, BAT0, and a test call each hour isn't worth the \
             charge; it runs again on mains power",
            "the line of a rest doesn't name its battery"
        );
    }
}
