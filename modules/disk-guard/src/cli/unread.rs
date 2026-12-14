//! What `disk-guard status` says of who writes going unread, which
//! switches the guard's last resort off: a step that can't read who
//! writes freezes no writer.

use super::reads::INSET;
use crate::words::span;
use serde_json::Value;
use terminal_kit::{Pen, Room, layout};

/// What is said of who writes going unread, where `status` says it
/// does: for how long at `now` and why, and what a step that can't
/// read them does without, as a warning: a guard that freezes writers
/// freezes none, and one that doesn't names those it last saw. The
/// guard's journal says so as it begins and once a day, which is hours
/// back by the time somebody asks.
pub(super) fn writers(status: &Value, now: f64, pen: &Pen, prose: Room) -> Option<Vec<String>> {
    let unread = status.get("writers_unread")?.as_object()?;
    let since = unread.get("since").and_then(Value::as_f64);
    let lasted = since.map_or_else(|| "a time unsaid".to_owned(), |since| span(now - since));
    let why = unread.get("why").and_then(Value::as_str).unwrap_or("?");
    let costs = match unread.get("freezes").and_then(Value::as_bool) {
        Some(false) => "names the writers it last saw",
        _ => "freezes no writer",
    };
    let says = format!(
        "Who writes hasn't read reliably for {lasted} ({why}): a step that can't read them \
         {costs}."
    );
    let lines = layout::paragraph(&says, INSET, prose);
    Some(
        lines
            .into_iter()
            .map(|line| pen.role("warning", &line))
            .collect(),
    )
}
