//! The last screens of the machines a carried session may go to, by
//! what each last said of itself: one that hasn't said its room
//! lately and one being emptied each take none, and why is said of
//! each by name.

use jiff::Timestamp;

use crate::facts::Machine;
use crate::placement;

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
