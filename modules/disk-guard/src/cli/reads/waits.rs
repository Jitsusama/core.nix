//! What `disk-guard status` says of routine work the power keeps
//! waiting: for the charger, or for power saving to end, and since
//! when three days off the charger let it go on a battery over half.

use super::INSET;
use crate::words::span;
use serde_json::Value;
use terminal_kit::{Pen, Room, layout};

/// What is said of routine work waiting, where `status` says it does:
/// what for, and where the three days' bound has passed, how long ago
/// at `now` and what goes since. A guard that rests says nothing else
/// of why a healthy disk's trash or an old count stands untouched.
pub(super) fn routine(status: &Value, now: f64, pen: &Pen, prose: Room) -> Option<Vec<String>> {
    let routine = status.get("routine")?.as_object()?;
    let waits_for = routine.get("waits_for")?.as_str()?;
    let since = routine.get("bound_since").and_then(Value::as_f64);
    let bound = since.map_or_else(String::new, |since| {
        format!(
            " Three days without a spare moment on the charger passed {} ago: upkeep and \
             the night's count go on a battery over half since, each once it has waited \
             three days itself.",
            span(now - since)
        )
    });
    let says = format!("Routine work waits for {waits_for}.{bound}");
    let lines = layout::paragraph(&says, INSET, prose);
    Some(
        lines
            .into_iter()
            .map(|line| pen.role("muted", &line))
            .collect(),
    )
}
