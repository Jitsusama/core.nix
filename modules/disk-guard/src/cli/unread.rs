//! What `disk-guard status` says of who writes going unread, which
//! switches the guard's last resort off: no writer is frozen until a
//! step reads who writes again.

use super::reads::INSET;
use crate::words::span;
use serde_json::Value;
use terminal_kit::{Pen, Room, layout};

/// What is said of who writes going unread, where `status` says it
/// does: for how long at `now` and why, and that nothing is frozen
/// meanwhile, as a warning. The guard's journal says so as it begins
/// and once a day, which is hours back by the time somebody asks.
pub(super) fn writers(status: &Value, now: f64, pen: &Pen, prose: Room) -> Option<Vec<String>> {
    let unread = status.get("writers_unread")?.as_object()?;
    let since = unread.get("since").and_then(Value::as_f64);
    let lasted = since.map_or_else(|| "a time unsaid".to_owned(), |since| span(now - since));
    let why = unread.get("why").and_then(Value::as_str).unwrap_or("?");
    let says = format!(
        "Who writes has gone unread for {lasted} ({why}): no writer is frozen until it reads."
    );
    let lines = layout::paragraph(&says, INSET, prose);
    Some(
        lines
            .into_iter()
            .map(|line| pen.role("warning", &line))
            .collect(),
    )
}
