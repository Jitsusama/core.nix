//! What Linux says of a machine's power supplies and of its
//! accelerators' drivers, under /sys/class. Neither changes by the
//! second, and each costs a folder's listing and a file or a link of
//! each entry, so each is read once a span and kept between
//! ([`KeptFor`]): what a measure says of them may be that old. The
//! span is counted by the kernel's clock that goes on through sleep,
//! so a machine that wakes reads anew.

use std::cell::Cell;
use std::ffi::OsStr;
use std::fs;
use std::io;
use std::path::Path;
use std::time::Duration;

use super::kept_for::KeptFor;
use super::{Accelerator, AcceleratorKind, linux};

/// How long a whole listing is kept: mains or battery and a battery's
/// charge move by the minute, and a card comes or goes with a dock or
/// a driver's loading, so half a minute costs neither a judge.
const KEPT: Duration = Duration::from_secs(30);

static SUPPLIED: KeptFor<Vec<linux::Supply>> = KeptFor::new(KEPT);
static DRIVEN: KeptFor<Vec<Accelerator>> = KeptFor::new(KEPT);

/// How long this machine has been up, its sleep counted, as the
/// kernel's clock of it says.
fn up() -> Duration {
    let up = rustix::time::clock_gettime(rustix::time::ClockId::Boottime);
    let seconds = u64::try_from(up.tv_sec).unwrap_or_default();
    Duration::new(seconds, u32::try_from(up.tv_nsec).unwrap_or_default())
}

/// Each power supply the kernel lists, or none where it can't list
/// them, as read no longer than [`KEPT`] ago.
pub(super) fn supplies() -> Option<Vec<linux::Supply>> {
    supplies_by(&SUPPLIED, Path::new("/sys/class/power_supply"), up)
}

/// The driver of each graphics and neural processor the kernel lists,
/// as read no longer than [`KEPT`] ago.
pub(super) fn accelerators() -> Vec<Accelerator> {
    let (drm, accel) = (Path::new("/sys/class/drm"), Path::new("/sys/class/accel"));
    accelerators_by(&DRIVEN, drm, accel, up)
}

/// [`supplies`], listed under `folder` and kept in `kept` by `clock`.
/// Only a whole listing is kept. Supplies that couldn't be listed say
/// none, and a listing one of whose entries or files couldn't be read
/// is said as it was found, this once: either is read again at the
/// next measure.
fn supplies_by(
    kept: &KeptFor<Vec<linux::Supply>>,
    folder: &Path,
    clock: impl Fn() -> Duration,
) -> Option<Vec<linux::Supply>> {
    let mut torn = None;
    let whole = kept.or_read(clock, || {
        let (supplies, whole) = listed(folder)?;
        if whole {
            return Some(supplies);
        }
        torn = Some(supplies);
        None
    });
    whole.or(torn)
}

/// [`accelerators`], the graphics processors listed under `drm` and
/// the neural ones under `accel`, kept in `kept` by `clock`. Only a
/// whole listing that found one is kept. A machine that lists none,
/// and a listing with an entry that couldn't be read or a card that
/// says no driver, is said as it was found, this once, and read
/// again at the next measure: a card that waits for its driver as
/// the node starts is said as soon as it has one. A card that comes
/// while a whole listing is kept is said once that listing's span
/// is out.
fn accelerators_by(
    kept: &KeptFor<Vec<Accelerator>>,
    drm: &Path,
    accel: &Path,
    clock: impl Fn() -> Duration,
) -> Vec<Accelerator> {
    let mut unkept = Vec::new();
    let whole = kept.or_read(clock, || {
        let (mut found, graphics) = drivers(drm, "card", AcceleratorKind::Gpu);
        let (neural, rest) = drivers(accel, "accel", AcceleratorKind::Npu);
        found.extend(neural);
        if graphics && rest && !found.is_empty() {
            return Some(found);
        }
        unkept = found;
        None
    });
    whole.unwrap_or(unkept)
}

/// Each power supply the kernel lists under `folder` now, and whether
/// the listing is whole: every entry read, and every supply whole
/// ([`supply`]). None where the folder can't be listed.
fn listed(folder: &Path) -> Option<(Vec<linux::Supply>, bool)> {
    let mut whole = true;
    let mut supplies = Vec::new();
    for entry in fs::read_dir(folder).ok()? {
        let Ok(entry) = entry else {
            whole = false;
            continue;
        };
        let (supply, read) = supply(&entry.path());
        whole &= read;
        supplies.push(supply);
    }
    Some((supplies, whole))
}

/// The power supply whose folder is `folder`, and whether it is
/// whole: its kind said, the last of its files asked, and each of
/// its files that is there read. One whose scope says it is a
/// peripheral's own battery is whole whatever its other files
/// answer: no measure says anything of one ([`linux::power`]), and
/// a device that sleeps answers its charge with an error for as
/// long as it does, which would else keep the machine's own
/// supplies from ever being kept.
fn supply(folder: &Path) -> (linux::Supply, bool) {
    let read = Cell::new(true);
    // A supply's folder holds the files of its kind alone, mains no
    // `capacity` and a battery no `online`, so a file that isn't
    // there is that supply saying nothing of it. One that is there
    // and can't be read says nothing this once, and the supply
    // isn't whole.
    let said = |file: &str| match fs::read_to_string(folder.join(file)) {
        Ok(text) => text.trim().to_owned(),
        Err(error) => {
            read.set(read.get() && error.kind() == io::ErrorKind::NotFound);
            String::new()
        }
    };
    let online = said("online") == "1";
    let capacity = said("capacity").parse().ok();
    let scope = said("scope");
    // Every supply the kernel lists says its kind while its folder
    // stands, and it is asked last. So one that says none had gone
    // by then, or was not yet all there: whichever of its other
    // files read as not there, that is no word of what it is, and
    // it isn't whole. Asked first, the kind was said by a supply
    // that went at any moment of the reading after, as long as its
    // charge takes to answer. The kernel lays a supply's files one
    // by one as it comes and takes them one by one as it goes, so a
    // reading made within those moments of its own may find the
    // kind still beside a file not there, and that is kept for the
    // span.
    let kind = said("type");
    let supply = linux::Supply {
        kind,
        scope,
        online,
        capacity,
    };
    let said_whole = read.get() || supply.scope == "Device";
    let whole = !supply.kind.is_empty() && said_whole;
    (supply, whole)
}

/// The driver of each device in `class` named `prefix` and a number
/// (`card0`, not its outputs, `card0-eDP-1`), in the drivers' order,
/// and whether the listing is whole: the folder listed, or not there,
/// and every such device saying its driver.
fn drivers(class: &Path, prefix: &str, kind: AcceleratorKind) -> (Vec<Accelerator>, bool) {
    let entries = match fs::read_dir(class) {
        Ok(entries) => entries,
        Err(error) => return (Vec::new(), error.kind() == io::ErrorKind::NotFound),
    };
    let mut whole = true;
    let mut found = Vec::new();
    for entry in entries {
        let Ok(entry) = entry else {
            whole = false;
            continue;
        };
        let numbered = entry.file_name().to_str().is_some_and(|name| {
            name.strip_prefix(prefix)
                .is_some_and(|n| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()))
        });
        if !numbered {
            continue;
        }
        let bound = fs::read_link(entry.path().join("device/driver")).ok();
        match bound
            .as_deref()
            .and_then(Path::file_name)
            .and_then(OsStr::to_str)
        {
            Some(bound) => found.push(Accelerator {
                kind,
                driver: bound.to_owned(),
            }),
            None => whole = false,
        }
    }
    found.sort_by(|a, b| a.driver.cmp(&b.driver));
    (found, whole)
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::io::Write;
    use std::path::Path;
    use std::sync::{Arc, mpsc};
    use std::time::Duration;

    use super::{KEPT, accelerators_by, supplies_by, up};
    use crate::facts::kept_for::KeptFor;
    use crate::facts::linux::{self, Supply};
    use crate::facts::{Accelerator, AcceleratorKind, Power};

    /// The least a clock tells apart, for an ask just inside a span.
    const SHORT: Duration = Duration::from_nanos(1);

    /// How long a case waits for a reading on another thread to
    /// come to the file that holds it: half a minute, so a busy
    /// machine reds no case.
    const HELD: Duration = Duration::from_secs(30);

    /// A supply's folder `name` under `supplies`, each of `files`
    /// saying its text. A file that stood is written over.
    fn supply(supplies: &Path, name: &str, files: &[(&str, &str)]) {
        let folder = supplies.join(name);
        fs::create_dir_all(&folder).expect("a supply's folder");
        for (file, text) in files {
            fs::write(folder.join(file), format!("{text}\n")).expect("a supply's file");
        }
    }

    /// A battery of the machine's own under `supplies`, saying
    /// `charge` percent.
    fn battery(supplies: &Path, charge: &str) {
        let files = [
            ("type", "Battery"),
            ("scope", "System"),
            ("capacity", charge),
        ];
        supply(supplies, "BAT0", &files);
    }

    /// The charge the first of `supplies` says.
    fn charge(supplies: Option<Vec<Supply>>) -> Option<u8> {
        supplies?.first()?.capacity
    }

    /// A device `name` under `class`, driven by `driver`, as the
    /// kernel lays one: a link at `device/driver` whose last part is
    /// the driver's name. One that stands is pointed anew, and a
    /// device handed no driver has no such link.
    fn card(class: &Path, name: &str, driver: Option<&str>) {
        let device = class.join(name).join("device");
        fs::create_dir_all(&device).expect("a device's folder");
        let link = device.join("driver");
        if link.symlink_metadata().is_ok() {
            fs::remove_file(&link).expect("the link that stood is taken away");
        }
        if let Some(driver) = driver {
            let to = Path::new("../../../bus/pci/drivers").join(driver);
            std::os::unix::fs::symlink(to, &link).expect("a link to the driver");
        }
    }

    /// The name of each driver a measure made at `at` says, of the
    /// cards under `drm` and `accel`, kept in `kept`.
    fn driven(
        kept: &KeptFor<Vec<Accelerator>>,
        drm: &Path,
        accel: &Path,
        at: Duration,
    ) -> Vec<String> {
        let found = accelerators_by(kept, drm, accel, || at);
        found.into_iter().map(|found| found.driver).collect()
    }

    // A measure made inside the supplies' span says what was read at
    // its start, though the battery says another charge by then, and
    // the first measure at the span's end reads the folder anew.
    #[test]
    fn the_supplies_a_measure_says_are_read_once_a_span_and_anew_at_its_end() {
        let sys = tempfile::tempdir().expect("a folder");
        battery(sys.path(), "80");
        let kept = KeptFor::new(KEPT);
        let said = |at: Duration| charge(supplies_by(&kept, sys.path(), || at));
        assert_eq!(
            said(Duration::ZERO),
            Some(80),
            "the first measure reads the battery"
        );
        battery(sys.path(), "50");
        assert_eq!(
            said(KEPT.saturating_sub(SHORT)),
            Some(80),
            "a measure inside the span says what was read, not what the battery says by then"
        );
        assert_eq!(
            said(KEPT),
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
        let kept = KeptFor::new(KEPT);
        assert!(
            supplies_by(&kept, &supplies, || Duration::ZERO).is_none(),
            "a folder that isn't there lists no supplies"
        );
        battery(&supplies, "80");
        assert_eq!(
            charge(supplies_by(&kept, &supplies, || Duration::ZERO)),
            Some(80),
            "a measure at the same instant reads again, since none was kept"
        );
    }

    // A supply's file that is there and can't be read, here a folder
    // in its place, says nothing of that supply this once, as a
    // measure said it before any was kept, and the listing isn't
    // kept: the next measure reads again and says what the file says
    // by then.
    #[test]
    fn a_supply_whose_file_could_not_be_read_is_said_once_and_read_again_at_the_next_measure() {
        let sys = tempfile::tempdir().expect("a folder");
        battery(sys.path(), "80");
        let file = sys.path().join("BAT0/capacity");
        fs::remove_file(&file).expect("the battery's charge is taken away");
        fs::create_dir(&file).expect("a folder stands where its charge was");
        let kept = KeptFor::new(KEPT);
        let torn = supplies_by(&kept, sys.path(), || Duration::ZERO);
        let torn = torn.expect("a listing with a file past reading is still said");
        assert_eq!(torn.len(), 1, "the battery is listed");
        assert_eq!(
            charge(Some(torn)),
            None,
            "and says no charge, its file being past reading"
        );
        fs::remove_dir(&file).expect("the folder is taken away");
        battery(sys.path(), "70");
        assert_eq!(
            charge(supplies_by(&kept, sys.path(), || Duration::ZERO)),
            Some(70),
            "a measure at the same instant reads again, since a torn listing wasn't kept"
        );
    }

    // What a machine runs on is read of each supply's kind, its scope
    // and whether it supplies now: mains that supply mean no battery
    // is run on, a peripheral's battery is none of the machine's own,
    // and mains that supply no more leave it on its battery.
    #[test]
    fn a_machines_power_is_read_of_each_supplys_kind_scope_and_whether_it_supplies() {
        let sys = tempfile::tempdir().expect("a folder");
        battery(sys.path(), "80");
        supply(sys.path(), "AC", &[("type", "Mains"), ("online", "1")]);
        let mouse = [("type", "Battery"), ("scope", "Device"), ("capacity", "5")];
        supply(sys.path(), "hid-mouse", &mouse);
        let kept = KeptFor::new(KEPT);
        let said = |at: Duration| linux::power(&supplies_by(&kept, sys.path(), || at)?);
        let plugged = Power {
            on_battery: false,
            charge: Some(80),
        };
        assert_eq!(
            said(Duration::ZERO),
            Some(plugged),
            "mains supply it, and its charge is its own battery's, not the mouse's with it"
        );
        supply(sys.path(), "AC", &[("online", "0")]);
        let unplugged = Power {
            on_battery: true,
            ..plugged
        };
        assert_eq!(
            said(KEPT),
            Some(unplugged),
            "a span on, mains that supply no more leave it on its battery"
        );
    }

    // A measure made inside the drivers' span says the drivers read
    // at its start, though a card is driven by another by then, and
    // the first measure at the span's end lists the folders anew.
    #[test]
    fn the_drivers_a_measure_says_are_read_once_a_span_and_anew_at_its_end() {
        let sys = tempfile::tempdir().expect("a folder");
        let (drm, accel) = (sys.path().join("drm"), sys.path().join("accel"));
        card(&drm, "card0", Some("i915"));
        card(&accel, "accel0", Some("intel_vpu"));
        let kept = KeptFor::new(KEPT);
        let said = |at: Duration| driven(&kept, &drm, &accel, at);
        assert_eq!(
            said(Duration::ZERO),
            ["i915", "intel_vpu"],
            "the first measure lists both folders"
        );
        card(&drm, "card0", Some("xe"));
        assert_eq!(
            said(KEPT.saturating_sub(SHORT)),
            ["i915", "intel_vpu"],
            "a measure inside the span says what was read, not the driver the card has by then"
        );
        assert_eq!(
            said(KEPT),
            ["xe", "intel_vpu"],
            "the first measure at the span's end lists the folders anew"
        );
    }

    // A machine that lists no accelerator is not kept as having none:
    // the next measure lists again, at once, so a card that comes is
    // said as soon as it is there.
    #[test]
    fn a_machine_that_lists_no_accelerator_is_asked_again_at_the_next_measure() {
        let sys = tempfile::tempdir().expect("a folder");
        let (drm, accel) = (sys.path().join("drm"), sys.path().join("accel"));
        let kept = KeptFor::new(KEPT);
        let said = |at: Duration| driven(&kept, &drm, &accel, at);
        assert_eq!(
            said(Duration::ZERO),
            [""; 0],
            "no folder, so no accelerator"
        );
        card(&drm, "card0", Some("i915"));
        assert_eq!(
            said(Duration::ZERO),
            ["i915"],
            "a measure at the same instant lists again, since none was kept"
        );
    }

    // A card that says no driver yet, as one does until its driver is
    // loaded, is left out of what the measure says, and the listing
    // isn't kept: the next measure lists again and says the card once
    // it has its driver.
    #[test]
    fn a_card_that_says_no_driver_is_left_out_and_read_again_at_the_next_measure() {
        let sys = tempfile::tempdir().expect("a folder");
        let (drm, accel) = (sys.path().join("drm"), sys.path().join("accel"));
        card(&drm, "card0", Some("i915"));
        card(&drm, "card1", None);
        let kept = KeptFor::new(KEPT);
        let said = |at: Duration| driven(&kept, &drm, &accel, at);
        assert_eq!(
            said(Duration::ZERO),
            ["i915"],
            "the card with a driver is said, the one with none left out"
        );
        card(&drm, "card1", Some("xe"));
        assert_eq!(
            said(Duration::ZERO),
            ["i915", "xe"],
            "a measure at the same instant lists again, since a listing short a driver wasn't kept"
        );
    }

    // Most machines have no folder of neural processors at all: a
    // class folder that isn't there lists nothing and leaves the
    // listing whole, so the cards of the other are kept for the span.
    #[test]
    fn a_class_folder_that_is_not_there_leaves_the_listing_of_the_other_whole_and_kept() {
        let sys = tempfile::tempdir().expect("a folder");
        let (drm, accel) = (sys.path().join("drm"), sys.path().join("accel"));
        card(&drm, "card0", Some("i915"));
        let kept = KeptFor::new(KEPT);
        let said = |at: Duration| driven(&kept, &drm, &accel, at);
        assert_eq!(said(Duration::ZERO), ["i915"], "the one card is said");
        card(&drm, "card0", Some("xe"));
        assert_eq!(
            said(KEPT.saturating_sub(SHORT)),
            ["i915"],
            "with no folder of neural processors the listing is whole, and kept for the span"
        );
    }

    // A peripheral's battery whose charge can't be read, as a mouse
    // that sleeps answers, tears no listing: the machine's own
    // supplies are kept for the span all the same.
    #[test]
    fn a_peripherals_battery_past_reading_keeps_no_listing_from_being_kept() {
        let sys = tempfile::tempdir().expect("a folder");
        battery(sys.path(), "80");
        supply(
            sys.path(),
            "hid-mouse",
            &[("type", "Battery"), ("scope", "Device")],
        );
        fs::create_dir(sys.path().join("hid-mouse/capacity")).expect("a charge past reading");
        let kept = KeptFor::new(KEPT);
        let own = |at: Duration| {
            let supplies = supplies_by(&kept, sys.path(), || at)?;
            let own = supplies.iter().find(|supply| supply.scope != "Device")?;
            own.capacity
        };
        assert_eq!(
            own(Duration::ZERO),
            Some(80),
            "the machine's own battery is read"
        );
        battery(sys.path(), "50");
        assert_eq!(
            own(KEPT.saturating_sub(SHORT)),
            Some(80),
            "the listing was kept, though the mouse's charge is past reading"
        );
    }

    // A folder of supplies that lists none, as a machine with no
    // battery and no mains the kernel knows has, is a whole listing
    // and kept for the span as any.
    #[test]
    fn a_folder_that_lists_no_supply_is_kept_for_the_span_as_any() {
        let sys = tempfile::tempdir().expect("a folder");
        let kept = KeptFor::new(KEPT);
        let said =
            |at: Duration| supplies_by(&kept, sys.path(), || at).map(|supplies| supplies.len());
        assert_eq!(
            said(Duration::ZERO),
            Some(0),
            "an empty folder lists no supply"
        );
        battery(sys.path(), "80");
        assert_eq!(
            said(KEPT.saturating_sub(SHORT)),
            Some(0),
            "no supply is what was read, and it is kept for the span"
        );
        assert_eq!(said(KEPT), Some(1), "the battery is said at the span's end");
    }

    // The clock a measure reads by is the kernel's of how long the
    // machine has been up: it reads past nought and never goes back.
    // The case after this one asks both and more. This one stays
    // since it asks nothing of /proc/uptime: where that file is not
    // the kernel's own the next is red and this one green, which
    // lays the red to the place and not to the clock.
    #[test]
    fn the_clock_a_measure_reads_by_goes_on_and_is_past_nought() {
        let first = up();
        let after = up();
        assert!(
            first > Duration::ZERO,
            "a machine that runs has been up a while"
        );
        assert!(
            after >= first,
            "the clock read again reads no earlier: {first:?} then {after:?}"
        );
    }

    // The clock is the kernel's of time since boot. A wait between
    // two readings is counted, as a clock of this process's own work
    // or one that stood still would not count it, and both readings
    // lie between what /proc/uptime said before them and after, as
    // the wall's clock would not.
    //
    // It takes /proc/uptime to be the kernel's own. In a container
    // under LXC or Incus, lxcfs lays one there that counts from
    // the container's start, which the kernel's clock doesn't, and
    // the case is red there with nothing wrong in the clock. Nor
    // does it tell the clock that goes on through sleep (Boottime)
    // from the one that stops for it (Monotonic) but on a machine
    // that has slept since it booted, where /proc/uptime is ahead
    // of the second by that sleep: on any other the two read
    // alike, and the machines that build this don't sleep, so that
    // the span is counted through sleep is asked of none of them.
    #[test]
    fn the_clock_counts_a_wait_and_reads_as_the_kernels_time_since_boot() {
        let uptime = || {
            let said = fs::read_to_string("/proc/uptime").expect("the kernel's time since boot");
            let first = said.split_whitespace().next().expect("its first word");
            let (seconds, hundredths) = first.split_once('.').expect("seconds and hundredths");
            let seconds = seconds.parse().expect("seconds in digits");
            let hundredths: u32 = hundredths.parse().expect("hundredths in digits");
            Duration::new(seconds, hundredths * 10_000_000)
        };
        let wait = Duration::from_millis(10);
        let before = uptime();
        let first = up();
        // The wait passes here whole, which a clock that counts it
        // reads as that much later at the least.
        std::thread::sleep(wait);
        let second = up();
        // /proc/uptime says whole hundredths, so what it says after
        // may be a hundredth short of the clock.
        let after = uptime() + Duration::from_millis(10);
        assert!(
            second.saturating_sub(first) >= wait,
            "a wait of {wait:?} is counted: {first:?} then {second:?}"
        );
        assert!(
            before <= first && second < after,
            "both lie in what /proc/uptime said: {before:?}, {first:?}, {second:?}, {after:?}"
        );
    }

    // A class folder that is there and can't be listed, here a plain
    // file in its place, is no whole listing: the other's cards are
    // said, this once, and the next measure lists again.
    #[test]
    fn a_class_folder_past_listing_keeps_the_others_cards_from_being_kept() {
        let sys = tempfile::tempdir().expect("a folder");
        let (drm, accel) = (sys.path().join("drm"), sys.path().join("accel"));
        card(&drm, "card0", Some("i915"));
        fs::write(&accel, "").expect("a file where the neural processors' folder would be");
        let kept = KeptFor::new(KEPT);
        let said = |at: Duration| driven(&kept, &drm, &accel, at);
        assert_eq!(said(Duration::ZERO), ["i915"], "the one card is said");
        card(&drm, "card0", Some("xe"));
        assert_eq!(
            said(Duration::ZERO),
            ["xe"],
            "a measure at the same instant lists again, since a listing short a folder wasn't kept"
        );
    }

    // A neural processor that says no driver tears the listing as a
    // graphics card does: the cards that say theirs are said, this
    // once, and the next measure lists again.
    #[test]
    fn a_neural_processor_that_says_no_driver_keeps_the_listing_from_being_kept() {
        let sys = tempfile::tempdir().expect("a folder");
        let (drm, accel) = (sys.path().join("drm"), sys.path().join("accel"));
        card(&drm, "card0", Some("i915"));
        card(&accel, "accel0", None);
        let kept = KeptFor::new(KEPT);
        let said = |at: Duration| driven(&kept, &drm, &accel, at);
        assert_eq!(
            said(Duration::ZERO),
            ["i915"],
            "the card with a driver is said"
        );
        card(&drm, "card0", Some("xe"));
        assert_eq!(
            said(Duration::ZERO),
            ["xe"],
            "a measure at the same instant lists again, since a listing short a driver wasn't kept"
        );
    }

    // A supply that says no kind, as one whose folder went away
    // between the listing and the reading of its files, was caught
    // as it came or went: it is said as it was found, this once,
    // and the listing isn't kept. One whose scope says it is a
    // peripheral's own is no other: its scope makes up for a file
    // past reading, never for no kind, so with it alone left the
    // listing still isn't kept.
    #[test]
    fn a_supply_that_says_no_kind_is_said_once_and_the_listing_is_not_kept() {
        let sys = tempfile::tempdir().expect("a folder");
        battery(sys.path(), "80");
        supply(sys.path(), "usb-c", &[]);
        supply(sys.path(), "hid-mouse", &[("scope", "Device")]);
        let kept = KeptFor::new(KEPT);
        let own = |at: Duration| {
            let supplies = supplies_by(&kept, sys.path(), || at)?;
            let own = supplies.iter().find(|supply| supply.kind == "Battery")?;
            Some((supplies.len(), own.capacity))
        };
        assert_eq!(
            own(Duration::ZERO),
            Some((3, Some(80))),
            "all three are listed, the battery with its charge"
        );
        battery(sys.path(), "70");
        assert_eq!(
            own(Duration::ZERO),
            Some((3, Some(70))),
            "a measure at the same instant reads again, since a supply of no kind kept nothing"
        );
        fs::remove_dir(sys.path().join("usb-c")).expect("the supply of no scope is taken away");
        assert_eq!(
            own(Duration::ZERO),
            Some((2, Some(70))),
            "with that one gone the battery and the peripheral's supply of no kind are listed"
        );
        battery(sys.path(), "60");
        assert_eq!(
            own(Duration::ZERO),
            Some((2, Some(60))),
            "a peripheral's supply of no kind, the one left, kept nothing either: its scope \
             makes up for a file past reading, not for no kind"
        );
    }

    // A supply whose files go while its kind is read is not kept as
    // one that says its kind and nothing else. Here the battery's
    // kind is a pipe, which holds whoever reads it until the case
    // writes, and its charge and its scope are taken away while the
    // reading is held there, as a supply that goes takes them. A
    // reading that asks the kind before the rest finds a battery
    // and none of its files, each not there and so no fault, and
    // keeps a battery of no charge for the span.
    #[test]
    fn a_supply_whose_files_go_while_its_kind_is_read_is_not_kept_short_of_them() {
        let sys = tempfile::tempdir().expect("a folder");
        let files = [("scope", "System"), ("capacity", "80")];
        supply(sys.path(), "BAT0", &files);
        let kind = sys.path().join("BAT0/type");
        let made = std::process::Command::new("mkfifo").arg(&kind).status();
        let made = made.expect("mkfifo runs");
        assert!(made.success(), "a pipe is laid at {}", kind.display());
        let kept = Arc::new(KeptFor::new(KEPT));
        let said = {
            let (kept, supplies) = (Arc::clone(&kept), sys.path().to_owned());
            move || charge(supplies_by(&kept, &supplies, || Duration::ZERO))
        };
        let reading = std::thread::spawn(said.clone());
        // The pipe opens to write only once the reading has opened
        // it to read, which is the reading held at the kind.
        let (opens, opened) = mpsc::channel();
        let pipe = kind.clone();
        std::thread::spawn(move || {
            drop(opens.send(fs::OpenOptions::new().write(true).open(pipe)));
        });
        let pipe = opened.recv_timeout(HELD);
        let mut pipe = pipe
            .expect("the reading asks the supply's kind")
            .expect("the pipe opens to write");
        for file in ["capacity", "scope"] {
            fs::remove_file(sys.path().join("BAT0").join(file)).expect("a file goes");
        }
        pipe.write_all(b"Battery\n").expect("the kind is said");
        drop(pipe);
        assert_eq!(
            reading.join().expect("the reading ends"),
            Some(80),
            "a battery whose charge went while its kind was read is said with the charge read \
             before it went, never as a battery of no charge"
        );
        fs::remove_file(&kind).expect("the pipe is taken away");
        battery(sys.path(), "70");
        assert_eq!(
            said(),
            Some(80),
            "and what is kept for the span is that whole reading, not a battery short of its files"
        );
    }

    // A card is a device named by its class's word and a number
    // alone, so a card's outputs are none; each kind is said in its
    // drivers' order, the graphics processors first.
    #[test]
    fn cards_are_named_by_a_number_alone_and_each_kind_is_said_in_its_drivers_order() {
        let sys = tempfile::tempdir().expect("a folder");
        let (drm, accel) = (sys.path().join("drm"), sys.path().join("accel"));
        card(&drm, "card1", Some("i915"));
        card(&drm, "card0", Some("xe"));
        card(&drm, "card0-eDP-1", Some("panel"));
        card(&drm, "card", Some("unnumbered"));
        card(&accel, "accel0", Some("intel_vpu"));
        let kept = KeptFor::new(KEPT);
        let said = accelerators_by(&kept, &drm, &accel, || Duration::ZERO);
        let wanted = [
            (AcceleratorKind::Gpu, "i915"),
            (AcceleratorKind::Gpu, "xe"),
            (AcceleratorKind::Npu, "intel_vpu"),
        ];
        let wanted = wanted.map(|(kind, driver)| Accelerator {
            kind,
            driver: driver.to_owned(),
        });
        assert_eq!(
            said, wanted,
            "the two cards and the neural processor, an output and a name with no number left out"
        );
    }
}
