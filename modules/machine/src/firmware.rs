//! What fwupd knows of the machine's firmware (`firmware:<id>`): each
//! device it names, its versions and what it can do, the update it
//! offers, or in fwupd's own words why it offers none; and the machine's
//! own (`firmware:host`), its security level as fwupd rates it and each
//! attribute that level is made of. main.rs
//! asks fwupd over the system bus and hands its answers here as plain
//! JSON, so a record is a function of what fwupd said. One round of
//! asking it, what an ask of what's offered came to, and what is kept
//! of its answers from one round to the next, are in `answers`.

pub mod answers;

use std::collections::BTreeMap;
use std::sync::atomic::{AtomicU64, Ordering};

use serde_json::{Value, json};

/// fwupd's device flags by their bits, as its own names say them
/// (libfwupd/fwupd-device.rs, fwupd 2.1.6).
const FLAGS: [(u32, &str); 38] = [
    (0, "internal"),
    (1, "updatable"),
    (3, "require-ac"),
    (4, "locked"),
    (5, "supported"),
    (6, "needs-bootloader"),
    (8, "needs-reboot"),
    (9, "reported"),
    (10, "notified"),
    (13, "is-bootloader"),
    (14, "wait-for-replug"),
    (17, "needs-shutdown"),
    (18, "another-write-required"),
    (20, "needs-activation"),
    (22, "historical"),
    (24, "will-disappear"),
    (25, "can-verify"),
    (26, "can-verify-image"),
    (27, "dual-image"),
    (28, "self-recovery"),
    (29, "usable-during-update"),
    (30, "version-check-required"),
    (31, "install-all-releases"),
    (37, "updatable-hidden"),
    (39, "has-multiple-branches"),
    (40, "backup-before-install"),
    (42, "wildcard-install"),
    (43, "only-version-upgrade"),
    (44, "unreachable"),
    (45, "affects-fde"),
    (46, "end-of-life"),
    (47, "signed-payload"),
    (48, "unsigned-payload"),
    (49, "emulated"),
    (50, "emulation-tag"),
    (51, "only-explicit-updates"),
    (52, "can-emulation-tag"),
    (53, "install-skip-version-check"),
];

/// The feature fwupd is told its asker has (`SetFeatureFlags`): it shows
/// a device's problems (`ShowProblems`, libfwupd/fwupd-enums.rs, since
/// fwupd 1.8.1). fwupd hides a device for as long as anything holds its
/// update back, the charger out or the lid shut, and offers a hidden one
/// nothing unless its asker said so (`fu_engine_get_releases_for_device`,
/// fwupd 2.1.9), so an update held back would read as none offered.
pub const SHOWS_PROBLEMS: u64 = 1 << 7;

/// The flag of a device fwupd hides (`updatable-hidden`).
const HIDDEN: u64 = 1 << 37;

/// A device's flags that say it takes updates: updatable, or hidden
/// while something holds its update back (`fu_device_is_updatable`).
const UPDATABLE: u64 = 1 << 1 | HIDDEN;

/// Whether fwupd would offer a device with these flags anything, so it's
/// worth asking: one that takes updates, hidden or not.
pub fn takes_updates(flags: Option<u64>) -> bool {
    flags.is_some_and(|flags| flags & UPDATABLE != 0)
}

/// Whether fwupd hides a device with these flags.
pub fn is_hidden(flags: Option<u64>) -> bool {
    flags.is_some_and(|flags| flags & HIDDEN != 0)
}

/// Whether fwupd shows its asker a device with these flags, so what
/// it answers of it is an answer (`declined`): one it doesn't hide,
/// or any once it was `told` its asker shows a held device. Here and
/// not beside the bus call that reads it, where no case reached it: a
/// hidden device untold taken as shown reads its held update as none,
/// and a plain one taken as unshown marks every device unanswered (a
/// council, 2026-12-11).
pub fn shown_to_its_asker(told: bool, flags: Option<u64>) -> bool {
    told || !is_hidden(flags)
}

/// The error fwupd answers with, by its name on the bus, where it has
/// nothing to say: no history kept, and no update for a device.
const NOTHING_TO_DO: &str = "org.freedesktop.fwupd.NothingToDo";

/// Whether an error fwupd answers its history with, by its name, says
/// only that there is none: it answers no history with an error and not
/// with none listed (`fu_engine_get_history`). Any other is a history
/// unread, and an update waiting for the restart is known by it alone.
pub fn is_no_history(error: &str) -> bool {
    error == NOTHING_TO_DO
}

/// What keeps fwupd from updating a device, by its bits. The rows hold
/// their own lists of these names to this table (`firmware_rows.rs`).
pub(crate) const PROBLEMS: [(u32, &str); 15] = [
    (0, "system-power-too-low"),
    (1, "unreachable"),
    (2, "power-too-low"),
    (3, "update-pending"),
    (4, "require-ac-power"),
    (5, "lid-is-closed"),
    (6, "is-emulated"),
    (7, "missing-license"),
    (8, "system-inhibit"),
    (9, "update-in-progress"),
    (10, "in-use"),
    (11, "display-required"),
    (12, "lower-priority"),
    (13, "insecure-platform"),
    (14, "firmware-locked"),
];

/// fwupd's security attribute flags by their bits, as its own names say
/// them (libfwupd/fwupd-security-attr-struct.h, fwupd 2.1.9).
const ATTRIBUTE_FLAGS: [(u32, &str); 11] = [
    (0, "success"),
    (1, "obsoleted"),
    (2, "missing-data"),
    (8, "runtime-updates"),
    (9, "runtime-attestation"),
    (10, "runtime-issue"),
    (11, "action-contact-oem"),
    (12, "action-config-fw"),
    (13, "action-config-os"),
    (14, "can-fix"),
    (15, "can-undo"),
];

/// What fwupd found of an attribute, by its number.
const RESULTS: [&str; 15] = [
    "unknown",
    "enabled",
    "not-enabled",
    "valid",
    "not-valid",
    "locked",
    "not-locked",
    "encrypted",
    "not-encrypted",
    "tainted",
    "not-tainted",
    "found",
    "not-found",
    "supported",
    "not-supported",
];

/// How urgent fwupd says a release is, by its number.
const URGENCIES: [&str; 5] = ["unknown", "low", "medium", "high", "critical"];

/// The names of the bits set in a mask, by a table of them; a bit the
/// table doesn't know left out.
fn named(mask: Option<u64>, table: &[(u32, &'static str)]) -> Vec<&'static str> {
    let Some(mask) = mask else {
        return vec![];
    };
    table
        .iter()
        .filter(|(bit, _)| mask & (1u64 << bit) != 0)
        .map(|(_, name)| *name)
        .collect()
}

/// What keeps fwupd from updating a device, by its mask: each bit by
/// its name, and one the table doesn't know as `problem-<bit>`, which
/// the launcher says as it stands where it has no words for it. Left
/// out, a device held back for a problem newer than this table read as
/// held back by nothing, and one with an update offered left the list
/// as up to date (a council, 2026-12-11).
fn problems(mask: Option<u64>) -> Vec<String> {
    let mask = mask.unwrap_or(0);
    (0..u64::BITS)
        .filter(|bit| mask & (1u64 << bit) != 0)
        .map(|bit| {
            let known = PROBLEMS.iter().find(|(known, _)| *known == bit);
            known.map_or_else(|| format!("problem-{bit}"), |(_, name)| (*name).to_owned())
        })
        .collect()
}

/// What fwupd said of a release, as a record's update says it.
fn release(said: &Value) -> Value {
    let text = |field: &str| said[field].as_str().map(str::to_owned);
    let urgency = said["Urgency"]
        .as_u64()
        .and_then(|u| URGENCIES.get(usize::try_from(u).ok()?))
        .copied();
    json!({
        "version": text("Version"),
        "summary": text("Summary"),
        "description": text("Description"),
        "urgency": urgency,
        "size_b": said["Size"].as_u64(),
        "released_at_s": said["Created"].as_u64(),
        "vendor": text("Vendor"),
        "protocol": text("Protocol"),
        "uri": said["Locations"][0].as_str().map(str::to_owned).or_else(|| text("Uri")),
        "install_minutes": said["InstallDuration"].as_u64().map(|s| s.div_ceil(60)),
    })
}

/// The bits of a problem mask the table doesn't know that `said`
/// doesn't hold yet, which it holds from here: the journal says each
/// once, where a record made each minute would say it each minute. A
/// bit unknown is the table fallen behind the fwupd it reads, and the
/// one other sign of it is a `problem-<bit>` in a drawer (a council,
/// 2026-12-11).
pub fn unknown_first(mask: Option<u64>, said: &AtomicU64) -> Vec<u32> {
    let known = PROBLEMS
        .iter()
        .fold(0, |known, (bit, _)| known | 1u64 << bit);
    let unknown = mask.unwrap_or(0) & !known;
    let before = said.fetch_or(unknown, Ordering::Relaxed);
    (0..u64::BITS)
        .filter(|bit| unknown & !before & (1u64 << bit) != 0)
        .collect()
}

/// Why no update is known for a device, with what was said.
#[derive(Clone, Debug, PartialEq)]
pub enum Declined {
    /// fwupd's own answer that it has nothing for the device: none
    /// newer, or none it knows of.
    Nothing(String),
    /// No answer to go by: the ask failed, or fwupd answered an asker
    /// it takes to show no held device.
    Unanswered(String),
}

/// What fwupd offers a device: its newest update, or why none is known.
pub type Offered = Result<Option<Value>, Declined>;

/// How an error answering what fwupd offers a device is taken, by its
/// name on the bus, none for one fwupd never sent, and its words. Only
/// fwupd's own nothing-to-do says the device is offered nothing
/// (`fu_engine_get_upgrades` answers every such case with it, fwupd's
/// source read 2026-12-11); a timeout, a refusal or an fwupd gone says
/// nothing of the device. Nor does its nothing-to-do for a device where
/// `shown` is false, a hidden one asked of an fwupd that wasn't told
/// its asker shows problems: that asker is answered "is not updatable"
/// whatever fwupd has (`fu_engine_get_releases_for_device`). Read as
/// nothing offered, a failed ask took a device held for a problem that
/// stands off the list as up to date (a council, 2026-12-11).
pub fn declined(error: Option<&str>, why: String, shown: bool) -> Declined {
    if shown && error == Some(NOTHING_TO_DO) {
        Declined::Nothing(why)
    } else {
        Declined::Unanswered(why)
    }
}

/// The state of an update that went in, as `UPDATE_STATES` numbers it.
const SUCCESS: u64 = 2;

/// How an update fwupd kept in its history ended, by `FwupdUpdateState`'s
/// number, as its own `ToString` names it (libfwupd/fwupd-enums.rs).
const UPDATE_STATES: [&str; 6] = [
    "unknown",
    "pending",
    "success",
    "failed",
    "needs-reboot",
    "failed-transient",
];

/// The newest update fwupd's history keeps for each device, by its id:
/// how it ended, when, to which version, and fwupd's words for why it
/// failed, with when an update last went in, which a later one failing
/// doesn't change. Firmware says from it when a device was last updated,
/// and which version waits for the restart.
pub fn history(entries: &[Value]) -> BTreeMap<String, Value> {
    let when = |each: &Value| each["Modified"].as_u64().or(each["Created"].as_u64());
    let mut newest: BTreeMap<String, &Value> = BTreeMap::new();
    let mut updated: BTreeMap<String, u64> = BTreeMap::new();
    for entry in entries {
        let Some(id) = entry["DeviceId"].as_str() else {
            continue;
        };
        if newest.get(id).is_none_or(|kept| when(entry) >= when(kept)) {
            newest.insert(id.to_owned(), entry);
        }
        if entry["UpdateState"].as_u64() == Some(SUCCESS)
            && let Some(at) = when(entry)
        {
            let kept = updated.entry(id.to_owned()).or_insert(at);
            *kept = (*kept).max(at);
        }
    }
    newest
        .into_iter()
        .map(|(id, entry)| {
            let said = json!({
                "state": entry["UpdateState"]
                    .as_u64()
                    .and_then(|s| UPDATE_STATES.get(usize::try_from(s).ok()?))
                    .copied(),
                "at_s": entry["Modified"].as_u64().or(entry["Created"].as_u64()),
                // On the bus an entry's releases are `Release`, where
                // fwupdmgr's JSON says `Releases`.
                "version": entry["Release"][0]["Version"].as_str(),
                "error": entry["UpdateError"].as_str(),
                "updated_at_s": updated.get(&id),
            });
            (id, said)
        })
        .collect()
}

/// Each device fwupd names, a device with no name (a GPIO pin it keeps
/// for its own checks) left out, with what's offered for it. Where the
/// ask of what's offered went unanswered the record says so
/// (`unanswered`), with what was said in an answer's place in a field
/// of its own (`unanswered_why`). Those words went where fwupd's for
/// offering none go, so a drawer read a failed ask as fwupd's answer,
/// and the answer carried into the record took their place, the
/// failure's words then nowhere in it (two councils, 2026-12-11).
/// `answered_at_s` is none here: only an answer carried from an
/// earlier ask says when it was given (`answers::Answers`).
pub fn records(
    devices: &[Value],
    offered: &BTreeMap<String, Offered>,
    history: &BTreeMap<String, Value>,
) -> Vec<Value> {
    devices
        .iter()
        .filter_map(|device| {
            let id = device["DeviceId"].as_str()?;
            let name = device["Name"].as_str()?;
            let text = |field: &str| device[field].as_str().map(str::to_owned);
            let (update, none, unanswered) = match offered.get(id) {
                Some(Ok(Some(said))) => (release(said), None, None),
                Some(Ok(None)) | None => (Value::Null, None, None),
                Some(Err(Declined::Nothing(why))) => (Value::Null, Some(why.clone()), None),
                Some(Err(Declined::Unanswered(why))) => (Value::Null, None, Some(why.clone())),
            };
            Some(json!({
                "key": format!("firmware:{id}"),
                "kind": "firmware",
                "id": id,
                "name": name,
                "vendor": text("Vendor"),
                "summary": text("Summary"),
                "version": text("Version"),
                "version_lowest": text("VersionLowest"),
                "version_bootloader": text("VersionBootloader"),
                "version_format": device["VersionFormat"].as_u64(),
                "branch": text("Branch"),
                "serial": text("Serial"),
                "plugin": text("Plugin"),
                "protocols": device["Protocols"].clone(),
                "parent": text("ParentDeviceId"),
                "flags": named(device["Flags"].as_u64(), &FLAGS),
                "problems": problems(device["Problems"].as_u64()),
                "update_error": text("UpdateError"),
                "flashes_left": device["FlashesLeft"].as_u64(),
                "battery_pct": device["BatteryLevel"].as_u64().filter(|level| *level <= 100),
                "created_at_s": device["Created"].as_u64(),
                "modified_at_s": device["Modified"].as_u64(),
                "update": update,
                "no_update": none,
                "unanswered": unanswered.is_some(),
                "unanswered_why": unanswered,
                "answered_at_s": Value::Null,
                "last_update": history.get(id).cloned(),
            }))
        })
        .collect()
}

/// The machine's own, as fwupd rates it: its security level (HSI), each
/// attribute the level is made of, the product and fwupd's version.
pub fn host(
    security: Option<&str>,
    attributes: &[Value],
    product: Option<&str>,
    version: Option<&str>,
) -> Value {
    let mut said: Vec<Value> = attributes.iter().filter_map(attribute).collect();
    // Level by level, as fwupd's own report lists them, the runtime's
    // (which have none) last, and in fwupd's order within a level, as
    // the launcher keeps it.
    said.sort_by_key(|one| one["level"].as_u64().unwrap_or(u64::MAX));
    json!({
        "key": "firmware:host",
        "kind": "firmware",
        "security": security,
        "attributes": said,
        "product": product,
        "fwupd": version,
    })
}

/// One attribute of the security level as fwupd says it, or none for one
/// with no id: what it is, what was found and what passing would find,
/// the level it counts at (none for one about what's running), whether
/// it passes, and what would fix it: the firmware setting or the
/// kernel's, each as it's set and as passing needs it.
fn attribute(said: &Value) -> Option<Value> {
    let id = said["AppstreamId"].as_str()?;
    let result = |key: &str| {
        said[key]
            .as_u64()
            .and_then(|n| RESULTS.get(usize::try_from(n).ok()?))
            .copied()
    };
    let flags = named(said["Flags"].as_u64(), &ATTRIBUTE_FLAGS);
    let setting = said["BiosSettingId"].as_str().map(|setting| {
        json!({
            "id": setting,
            "current": said["BiosSettingCurrentValue"].as_str(),
            "target": said["BiosSettingTargetValue"].as_str(),
        })
    });
    let kernel = (said.get("KernelCurrentValue").is_some()
        || said.get("KernelTargetValue").is_some())
    .then(|| {
        json!({
            "current": said["KernelCurrentValue"].as_str(),
            "target": said["KernelTargetValue"].as_str(),
        })
    });
    Some(json!({
        "id": id,
        "name": said["Name"].as_str(),
        "summary": said["Summary"].as_str(),
        "description": said["Description"].as_str(),
        // fwupd leaves the level out of one about what's running, and
        // names no level 0.
        "level": said["HsiLevel"].as_u64().filter(|level| *level > 0),
        "result": result("HsiResult"),
        "passes_as": result("HsiResultSuccess"),
        "fallback": result("HsiResultFallback"),
        "passed": flags.contains(&"success"),
        "flags": flags,
        "bios_setting": setting,
        "kernel": kernel,
        "plugin": said["Plugin"].as_str(),
        "uri": said["Uri"].as_str(),
        "guids": said["Guid"].clone(),
        "created_at_s": said["Created"].as_u64(),
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_device_that_takes_updates_is_asked_hidden_or_not() {
        for (flags, asked, what) in [
            (Some(1 << 1), true, "an updatable device"),
            (
                Some(1 | 1 << 8 | 1 << 37),
                true,
                "one hidden while its update is held back",
            ),
            (Some(1 | 1 << 5), false, "one that takes none"),
            (None, false, "one with no flags"),
        ] {
            assert_eq!(takes_updates(flags), asked, "whether {what} is asked");
        }
        assert_eq!(SHOWS_PROBLEMS, 128, "fwupd's ShowProblems");
        for (error, none, what) in [
            ("org.freedesktop.fwupd.NothingToDo", true, "no history"),
            ("org.freedesktop.fwupd.Internal", false, "one unread"),
            ("org.freedesktop.DBus.Error.NoReply", false, "no answer"),
        ] {
            assert_eq!(is_no_history(error), none, "whether {error} is {what}");
        }
    }

    #[test]
    fn a_hidden_device_is_shown_only_to_an_asker_fwupd_was_told_shows_them() {
        let (hidden, plain) = (Some(1 | 1 << 37), Some(1 << 1));
        assert_eq!(
            [is_hidden(hidden), is_hidden(plain), is_hidden(None)],
            [true, false, false],
            "whether fwupd hides one with its hidden flag, one without, and one with no flags"
        );
        assert_eq!(
            [
                shown_to_its_asker(false, hidden),
                shown_to_its_asker(true, hidden),
                shown_to_its_asker(false, plain),
                shown_to_its_asker(true, plain),
                shown_to_its_asker(false, None),
            ],
            [false, true, true, true, true],
            "whether fwupd shows its asker a hidden device untold then told, a plain one \
             untold then told, and one with no flags untold"
        );
    }

    #[test]
    fn only_fwupds_own_nothing_to_do_says_a_device_is_offered_nothing() {
        let why = || "said".to_owned();
        let nothing = "org.freedesktop.fwupd.NothingToDo";
        assert_eq!(
            declined(Some(nothing), why(), true),
            Declined::Nothing(why()),
            "fwupd's nothing-to-do is its answer"
        );
        for (error, shown, what) in [
            (
                Some("org.freedesktop.fwupd.Internal"),
                true,
                "an error of fwupd's",
            ),
            (
                Some("org.freedesktop.fwupd.NotSupported"),
                true,
                "an fwupd with no metadata",
            ),
            (
                Some("org.freedesktop.DBus.Error.NoReply"),
                true,
                "no reply in time",
            ),
            (None, true, "a bus that failed"),
            (
                Some(nothing),
                false,
                "nothing-to-do to an asker fwupd shows no held device",
            ),
        ] {
            assert_eq!(
                declined(error, why(), shown),
                Declined::Unanswered(why()),
                "{what} is no answer"
            );
        }
    }

    #[test]
    fn a_problem_the_table_doesnt_know_is_said_once() {
        let said = AtomicU64::new(0);
        let mask = Some(1 << 4 | 1 << 15 | 1 << 40);
        assert_eq!(
            unknown_first(mask, &said),
            [15, 40],
            "each bit past the table, one it knows left out"
        );
        assert_eq!(
            unknown_first(Some(1 << 15 | 1 << 16), &said),
            [16],
            "one said before isn't said again"
        );
        assert!(
            unknown_first(None, &said).is_empty() && unknown_first(Some(1 << 14), &said).is_empty(),
            "no mask and a mask of known bits say none"
        );
        // Most devices name no unknown bit, and each is asked in turn:
        // one that names none forgets none said before it.
        assert!(
            unknown_first(mask, &said).is_empty(),
            "a bit said stays said once a mask without it came between"
        );
    }

    #[test]
    fn a_mask_says_its_names() {
        assert_eq!(
            named(Some(0b11 | (1 << 25)), &FLAGS),
            ["internal", "updatable", "can-verify"]
        );
        assert_eq!(
            problems(Some(1 << 4 | 1 << 15 | 1 << 3)),
            ["update-pending", "require-ac-power", "problem-15"],
            "each problem by its bit's order, one the table doesn't know by its bit"
        );
        assert_eq!(
            problems(Some(1 << 6 | 1 << 7 | 1 << 12 | 1 << 13 | 1 << 14)),
            [
                "is-emulated",
                "missing-license",
                "lower-priority",
                "insecure-platform",
                "firmware-locked"
            ],
            "the problems the rows take to stand, by fwupd's own bits"
        );
        assert!(problems(None).is_empty(), "no mask names no problem");
        assert!(named(Some(1 << 2), &FLAGS).is_empty(), "an unnamed bit");
    }

    #[test]
    fn the_host_says_each_attribute_of_its_level_in_order() {
        let attributes = [
            json!({"AppstreamId": "org.fwupd.hsi.Kernel.Lockdown", "Name": "Linux lockdown",
                "Flags": (1u64 << 10) | (1 << 13), "HsiResult": 2, "HsiResultSuccess": 1,
                "KernelCurrentValue": "none", "KernelTargetValue": "integrity"}),
            json!({"AppstreamId": "org.fwupd.hsi.Bios.RollbackProtection",
                "Name": "BIOS rollback protection", "HsiLevel": 2, "Flags": 1u64 << 12,
                "HsiResult": 2, "HsiResultSuccess": 1, "HsiResultFallback": 6,
                "BiosSettingId": "rollback", "BiosSettingCurrentValue": "Enabled",
                "BiosSettingTargetValue": "Disabled"}),
            json!({"AppstreamId": "org.fwupd.hsi.Iommu", "Name": "IOMMU", "HsiLevel": 2,
                "Flags": 1, "HsiResult": 1, "HsiResultSuccess": 1}),
            json!({"AppstreamId": "org.fwupd.hsi.Tpm.Version20", "Name": "TPM v2.0",
                "HsiLevel": 1, "Flags": 1, "HsiResult": 11, "HsiResultSuccess": 11}),
            json!({"Name": "no id"}),
        ];
        let said = host(Some("HSI:1!"), &attributes, None, Some("2.1.9"));
        let names: Vec<_> = said["attributes"]
            .as_array()
            .unwrap()
            .iter()
            .map(|one| one["name"].as_str().unwrap())
            .collect();
        assert_eq!(
            names,
            [
                "TPM v2.0",
                "BIOS rollback protection",
                "IOMMU",
                "Linux lockdown"
            ],
            "level by level in fwupd's order, what's running last, one with no id left out"
        );
        let rollback = &said["attributes"][1];
        assert_eq!(
            [
                &rollback["result"],
                &rollback["passes_as"],
                &rollback["fallback"]
            ],
            ["not-enabled", "enabled", "not-locked"],
            "what was found, what passing finds and fwupd's fallback, in its words"
        );
        assert_eq!(
            rollback["passed"], false,
            "one without fwupd's success flag fails"
        );
        assert_eq!(
            rollback["flags"],
            json!(["action-config-fw"]),
            "its flags by fwupd's names"
        );
        assert_eq!(
            rollback["bios_setting"],
            json!({"id": "rollback", "current": "Enabled", "target": "Disabled"}),
            "the firmware setting as it's set and as passing needs it"
        );
        assert_eq!(
            rollback["kernel"],
            Value::Null,
            "no kernel setting where fwupd names none"
        );
        assert_eq!(
            said["attributes"][0]["passed"], true,
            "one with the success flag passes"
        );
        let lockdown = &said["attributes"][3];
        assert_eq!(
            lockdown["level"],
            Value::Null,
            "one about what's running has no level"
        );
        assert_eq!(
            lockdown["flags"],
            json!(["runtime-issue", "action-config-os"]),
            "its flags by fwupd's names"
        );
        assert_eq!(
            lockdown["kernel"],
            json!({"current": "none", "target": "integrity"}),
            "the kernel's setting as it's set and as passing needs it"
        );
    }

    #[test]
    fn a_device_says_its_update_or_why_none() {
        let devices = [
            json!({"DeviceId": "a1", "Name": "System Firmware", "Version": "1.2.0", "Flags": 3}),
            json!({"DeviceId": "b2", "Name": "Touchpad", "Version": "0.9",
                "Problems": 1u64 << 15, "UpdateError": "Device is busy."}),
            json!({"DeviceId": "c3", "Flags": 1u64 << 52}),
            json!({"DeviceId": "d4", "Name": "Dock", "Version": "2", "Flags": 1u64 << 37,
                "Problems": 1u64 << 14}),
        ];
        let offered = BTreeMap::from([
            (
                "a1".to_owned(),
                Ok(Some(
                    json!({"Version": "1.3.0", "Urgency": 3, "Size": 32_000_000}),
                )),
            ),
            (
                "b2".to_owned(),
                Err(Declined::Nothing("No releases found".to_owned())),
            ),
            (
                "d4".to_owned(),
                Err(Declined::Unanswered("no reply in time".to_owned())),
            ),
        ]);
        let kept = history(&[
            json!({"DeviceId": "a1", "UpdateState": 2, "Modified": 100,
                "Release": [{"Version": "1.1.0"}]}),
            json!({"DeviceId": "a1", "UpdateState": 4, "Modified": 200,
                "Release": [{"Version": "1.2.0"}]}),
        ]);
        let found = records(&devices, &offered, &kept);
        assert_eq!(
            found[0]["last_update"]["state"], "needs-reboot",
            "the newest kept"
        );
        assert_eq!(found[0]["last_update"]["version"], "1.2.0");
        assert_eq!(
            found[0]["last_update"]["updated_at_s"], 100,
            "the last that went in, a newer one still to finish"
        );
        assert_eq!(found[1]["last_update"], Value::Null);
        assert_eq!(found.len(), 3, "a device with no name is left out");
        assert_eq!(found[0]["update"]["version"], "1.3.0");
        assert_eq!(found[0]["update"]["urgency"], "high");
        assert_eq!(found[0]["flags"], json!(["internal", "updatable"]));
        assert_eq!(
            ["no_update", "unanswered", "unanswered_why", "answered_at_s"]
                .map(|field| found[1][field].clone()),
            [
                json!("No releases found"),
                json!(false),
                Value::Null,
                Value::Null
            ],
            "fwupd's words for offering none, which is an answer"
        );
        assert_eq!(
            ["no_update", "unanswered", "unanswered_why", "answered_at_s"]
                .map(|field| found[2][field].clone()),
            [
                Value::Null,
                json!(true),
                json!("no reply in time"),
                Value::Null
            ],
            "an ask that went unanswered says so, with what was said in an answer's place \
             apart from fwupd's words for offering none, and no time of an answer"
        );
        assert_eq!(
            (&found[0]["unanswered"], &found[0]["unanswered_why"]),
            (&json!(false), &Value::Null),
            "one offered an update was answered"
        );
        assert_eq!(
            (&found[2]["flags"], &found[2]["problems"]),
            (&json!(["updatable-hidden"]), &json!(["firmware-locked"])),
            "a locked flash region as the rows read it, by fwupd's own bits"
        );
        assert_eq!(
            (&found[1]["problems"], &found[1]["update_error"]),
            (&json!(["problem-15"]), &json!("Device is busy.")),
            "what holds it back, a problem this table doesn't know included, and fwupd's \
             own words for why"
        );
        assert_eq!(
            (&found[0]["problems"], &found[0]["update_error"]),
            (&json!([]), &Value::Null),
            "neither where fwupd says neither"
        );
    }
}
