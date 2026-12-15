//! The last screens of the machines a carried session may go to, by
//! what each last said of itself: one that hasn't said its room
//! lately, one being emptied, and one whose work disk is nearly full
//! each take none, and why is said of each by name.

use jiff::Timestamp;

use crate::facts::{Machine, WorkDisk};
use crate::placement;

/// The most of its work disk a machine may say used, in hundredths,
/// and still take a carried session. A carried session writes on
/// that disk, so a look stops well short of full.
const WORK_DISK_CEILING: u128 = 70;

/// Those of `peers` that said their room lately, as placement hears a
/// room ([`placement::heard`]), and aren't cordoned
/// ([`placement::CORDONED`], as `prefer_not`, on a machine that
/// refuses by nothing), with why each other is left out added to
/// `left_out`. A machine that hasn't said its room lately can't show a
/// start would land there, and one cordoned is being emptied, so a
/// session carried onto it moves twice: neither takes a session a look
/// chose, cloud ground or a worker, however idle it last said it was.
/// One saturated or over a limit still does, said as it stands
/// ([`super::unclear`]), since easing is there to load the cloud.
pub(super) fn heard_and_staying(
    peers: Vec<Machine>,
    left_out: &mut Vec<String>,
    now: Timestamp,
) -> Vec<Machine> {
    // As placement reads the key, and as the balance row says such a
    // machine: one that would rather not is being emptied, and one
    // that refuses, by the key or by any other, is refused as any
    // taint refuses, in the machine's own words, whatever it would
    // rather not.
    let cordoned = |machine: &Machine| {
        use crate::declared::Effect::{Never, PreferNot};
        let taints = placement::taints(machine);
        taints
            .iter()
            .any(|taint| taint.key == placement::CORDONED && taint.effect == PreferNot)
            && !taints.iter().any(|taint| taint.effect == Never)
    };
    peers
        .into_iter()
        .filter(|machine| {
            let why = if !placement::heard(machine, now) {
                "hasn't said its room lately, so nothing shows a session carried there would \
                 start"
            } else if cordoned(machine) {
                "is cordoned, so being emptied, and a session carried there would move again"
            } else {
                return true;
            };
            left_out.push(format!("{} {why}", machine.name));
            false
        })
        .collect()
}

/// Those of `peers` that take a carried session by what each last
/// said of itself: heard lately and staying ([`heard_and_staying`]),
/// with work disk to spare ([`with_work_disk_to_spare`]). Why each
/// other is left out is added to `left_out`, once.
pub(super) fn screened(
    peers: Vec<Machine>,
    left_out: &mut Vec<String>,
    now: Timestamp,
) -> Vec<Machine> {
    let heard = heard_and_staying(peers, left_out, now);
    with_work_disk_to_spare(heard, left_out)
}

/// Those of `peers` whose work disk has space for what a carried
/// session writes: each that says no more than
/// [`WORK_DISK_CEILING`] hundredths of it used, and each that says
/// none ([`Machine::work_disk`]), as one does whose home and work
/// are one disk, which placement judges by its band, and one built
/// before the key. Why each other is left out is added to
/// `left_out`.
fn with_work_disk_to_spare(peers: Vec<Machine>, left_out: &mut Vec<String>) -> Vec<Machine> {
    peers
        .into_iter()
        .filter(|machine| {
            let full = machine.work_disk.is_some_and(nearly_full);
            if full {
                left_out.push(format!(
                    "{}'s work disk is more than {WORK_DISK_CEILING}% used, so a session \
                     carried there may find no space to write",
                    machine.name
                ));
            }
            !full
        })
        .collect()
}

/// Whether more than [`WORK_DISK_CEILING`] hundredths of `disk` is
/// used: what isn't free of its size, a byte past counting as past.
fn nearly_full(disk: WorkDisk) -> bool {
    let used = disk.size.saturating_sub(disk.free);
    u128::from(used) * 100 > u128::from(disk.size) * WORK_DISK_CEILING
}
