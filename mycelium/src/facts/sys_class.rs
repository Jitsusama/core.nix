//! What Linux says of a machine's power supplies and of its
//! accelerators' drivers, under /sys/class. Neither changes by the
//! second, and each costs a folder's listing and a file or a link of
//! each entry, so each is read once a span and kept between
//! ([`KeptFor`]): what a measure says of them may be that old.

use std::fs;
use std::path::Path;
use std::time::{Duration, Instant};

use super::kept_for::KeptFor;
use super::{Accelerator, AcceleratorKind, linux};

/// How long what the power supplies said is kept: mains or battery,
/// and a battery's charge, move by the minute.
const SUPPLIES_KEPT: Duration = Duration::from_secs(30);

/// How long the accelerators' drivers are kept: a card comes or goes
/// with a dock or a driver's loading, seldom and never by the second.
const DRIVERS_KEPT: Duration = Duration::from_secs(600);

static SUPPLIED: KeptFor<Vec<linux::Supply>> = KeptFor::new(SUPPLIES_KEPT);
static DRIVEN: KeptFor<Vec<Accelerator>> = KeptFor::new(DRIVERS_KEPT);

/// Each power supply the kernel lists, or none where it can't list
/// them, as read no longer than [`SUPPLIES_KEPT`] before `now`.
pub(super) fn supplies(now: Instant) -> Option<Vec<linux::Supply>> {
    supplies_by(&SUPPLIED, Path::new("/sys/class/power_supply"), now)
}

/// The driver of each graphics and neural processor the kernel lists,
/// as read no longer than [`DRIVERS_KEPT`] before `now`.
pub(super) fn accelerators(now: Instant) -> Vec<Accelerator> {
    let (drm, accel) = (Path::new("/sys/class/drm"), Path::new("/sys/class/accel"));
    accelerators_by(&DRIVEN, drm, accel, now)
}

/// [`supplies`], listed under `folder` and kept in `kept`. None is
/// never kept: supplies that couldn't be listed are read again at the
/// next measure.
fn supplies_by(
    kept: &KeptFor<Vec<linux::Supply>>,
    folder: &Path,
    now: Instant,
) -> Option<Vec<linux::Supply>> {
    kept.or_read(now, || listed(folder))
}

/// [`accelerators`], the graphics processors listed under `drm` and
/// the neural ones under `accel`, kept in `kept`. A machine with none
/// is kept as having none.
fn accelerators_by(
    kept: &KeptFor<Vec<Accelerator>>,
    drm: &Path,
    accel: &Path,
    now: Instant,
) -> Vec<Accelerator> {
    let read = || {
        let found = drivers(drm, "card", AcceleratorKind::Gpu)
            .chain(drivers(accel, "accel", AcceleratorKind::Npu))
            .collect();
        Some(found)
    };
    kept.or_read(now, read).unwrap_or_default()
}

/// Each power supply the kernel lists under `folder` now, or none
/// where it can't list them.
fn listed(folder: &Path) -> Option<Vec<linux::Supply>> {
    let said = |entry: &fs::DirEntry, file: &str| {
        // A supply's folder holds the files of its kind alone, mains
        // no `capacity` and a battery no `online`, so a file that
        // isn't there is that supply saying nothing of it.
        fs::read_to_string(entry.path().join(file))
            .map(|text| text.trim().to_owned())
            .unwrap_or_default()
    };
    Some(
        fs::read_dir(folder)
            .ok()?
            .filter_map(Result::ok)
            .map(|entry| linux::Supply {
                kind: said(&entry, "type"),
                scope: said(&entry, "scope"),
                online: said(&entry, "online") == "1",
                capacity: said(&entry, "capacity").parse().ok(),
            })
            .collect(),
    )
}

/// The driver of each device in `class` named `prefix` and a number:
/// `card0`, not its outputs, `card0-eDP-1`.
fn drivers(class: &Path, prefix: &str, kind: AcceleratorKind) -> impl Iterator<Item = Accelerator> {
    let mut found: Vec<_> = fs::read_dir(class)
        .into_iter()
        .flatten()
        .filter_map(Result::ok)
        .filter(|entry| {
            entry.file_name().to_str().is_some_and(|name| {
                name.strip_prefix(prefix)
                    .is_some_and(|n| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()))
            })
        })
        .filter_map(|entry| {
            let driver = fs::read_link(entry.path().join("device/driver")).ok()?;
            Some(Accelerator {
                kind,
                driver: driver.file_name()?.to_str()?.to_owned(),
            })
        })
        .collect();
    found.sort_by(|a, b| a.driver.cmp(&b.driver));
    found.into_iter()
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::path::Path;
    use std::time::{Duration, Instant};

    use super::{DRIVERS_KEPT, SUPPLIES_KEPT, accelerators_by, supplies_by};
    use crate::facts::Accelerator;
    use crate::facts::kept_for::KeptFor;
    use crate::facts::linux::Supply;

    /// The least a clock tells apart, for an ask just inside a span.
    const SHORT: Duration = Duration::from_nanos(1);

    /// A battery's folder under `supplies`, saying `charge` percent.
    fn battery(supplies: &Path, charge: u8) {
        let battery = supplies.join("BAT0");
        fs::create_dir_all(&battery).expect("a battery's folder");
        let files = [
            ("type", "Battery".to_owned()),
            ("scope", "System".to_owned()),
            ("online", "0".to_owned()),
            ("capacity", charge.to_string()),
        ];
        for (file, said) in files {
            fs::write(battery.join(file), said + "\n").expect("a battery's file");
        }
    }

    /// The charge the first of `supplies` says.
    fn charge(supplies: Option<Vec<Supply>>) -> Option<u8> {
        supplies?.first()?.capacity
    }

    /// A device `name` under `class`, driven by `driver`, as the
    /// kernel lays one: a link at `device/driver` whose last part is
    /// the driver's name. One that stands is pointed anew.
    fn card(class: &Path, name: &str, driver: &str) {
        let device = class.join(name).join("device");
        fs::create_dir_all(&device).expect("a device's folder");
        let link = device.join("driver");
        if link.symlink_metadata().is_ok() {
            fs::remove_file(&link).expect("the link that stood is taken away");
        }
        let to = Path::new("../../../bus/pci/drivers").join(driver);
        std::os::unix::fs::symlink(to, &link).expect("a link to the driver");
    }

    /// The name of each driver a measure made at `now` says, of the
    /// cards under `drm` and `accel`, kept in `kept`.
    fn driven(
        kept: &KeptFor<Vec<Accelerator>>,
        drm: &Path,
        accel: &Path,
        now: Instant,
    ) -> Vec<String> {
        let found = accelerators_by(kept, drm, accel, now);
        found.into_iter().map(|found| found.driver).collect()
    }

    // A measure made inside the supplies' span says what was read at
    // its start, though the battery says another charge by then, and
    // the first measure at the span's end reads the folder anew.
    #[test]
    fn the_supplies_a_measure_says_are_read_once_a_span_and_anew_at_its_end() {
        let sys = tempfile::tempdir().expect("a folder");
        battery(sys.path(), 80);
        let kept = KeptFor::new(SUPPLIES_KEPT);
        let began = Instant::now();
        let said = |after| charge(supplies_by(&kept, sys.path(), began + after));
        assert_eq!(
            said(Duration::ZERO),
            Some(80),
            "the first measure reads the battery"
        );
        battery(sys.path(), 50);
        assert_eq!(
            said(SUPPLIES_KEPT.saturating_sub(SHORT)),
            Some(80),
            "a measure inside the span says what was read, not what the battery says by then"
        );
        assert_eq!(
            said(SUPPLIES_KEPT),
            Some(50),
            "the first measure at the span's end reads the battery anew"
        );
    }

    // Supplies that couldn't be listed are kept as nothing: the next
    // measure reads again, at once, and says them once they are there.
    #[test]
    fn supplies_that_could_not_be_listed_are_read_again_at_the_next_measure() {
        let sys = tempfile::tempdir().expect("a folder");
        let supplies = sys.path().join("power_supply");
        let kept = KeptFor::new(SUPPLIES_KEPT);
        let began = Instant::now();
        assert!(
            supplies_by(&kept, &supplies, began).is_none(),
            "a folder that isn't there lists no supplies"
        );
        battery(&supplies, 80);
        assert_eq!(
            charge(supplies_by(&kept, &supplies, began)),
            Some(80),
            "a measure at the same instant reads again, since none was kept"
        );
    }

    // A measure made inside the drivers' span says the drivers read
    // at its start, though a card is driven by another by then, and
    // the first measure at the span's end lists the folders anew.
    #[test]
    fn the_drivers_a_measure_says_are_read_once_a_span_and_anew_at_its_end() {
        let sys = tempfile::tempdir().expect("a folder");
        let (drm, accel) = (sys.path().join("drm"), sys.path().join("accel"));
        card(&drm, "card0", "i915");
        card(&accel, "accel0", "intel_vpu");
        let kept = KeptFor::new(DRIVERS_KEPT);
        let began = Instant::now();
        let said = |after| driven(&kept, &drm, &accel, began + after);
        assert_eq!(
            said(Duration::ZERO),
            ["i915", "intel_vpu"],
            "the first measure lists both folders"
        );
        card(&drm, "card0", "xe");
        assert_eq!(
            said(DRIVERS_KEPT.saturating_sub(SHORT)),
            ["i915", "intel_vpu"],
            "a measure inside the span says what was read, not the driver the card has by then"
        );
        assert_eq!(
            said(DRIVERS_KEPT),
            ["xe", "intel_vpu"],
            "the first measure at the span's end lists the folders anew"
        );
    }

    // A machine with no accelerator is kept as having none, so its
    // empty folders are listed once a span too: a card that comes is
    // said by the first measure at the span's end.
    #[test]
    fn a_machine_with_no_accelerator_is_kept_as_having_none_for_the_span() {
        let sys = tempfile::tempdir().expect("a folder");
        let (drm, accel) = (sys.path().join("drm"), sys.path().join("accel"));
        let kept = KeptFor::new(DRIVERS_KEPT);
        let began = Instant::now();
        let said = |after| driven(&kept, &drm, &accel, began + after);
        assert_eq!(
            said(Duration::ZERO),
            [""; 0],
            "no folder, so no accelerator"
        );
        card(&drm, "card0", "i915");
        assert_eq!(
            said(DRIVERS_KEPT.saturating_sub(SHORT)),
            [""; 0],
            "none is what was read, and it is kept for the span as any reading is"
        );
        assert_eq!(
            said(DRIVERS_KEPT),
            ["i915"],
            "the card that came is said by the first measure at the span's end"
        );
    }
}
