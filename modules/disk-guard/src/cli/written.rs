//! What `disk-guard account` says of what the machine's disks were
//! written each day and of their wear, from what the machine's guard
//! kept (`crate::written`).

use crate::units::shown as size;
use crate::written::{Day, Disk, Written};
use serde_json::{Value, json};
use terminal_kit::{Context, layout};

/// Each day kept, oldest first, as the answer's `written` holds them.
pub(super) fn json(written: &Written) -> Vec<Value> {
    let disk = |(name, disk): (&String, &Disk)| {
        json!({
            "name": name, "written_bytes": disk.written,
            "discarded_bytes": disk.discarded, "used_percent": disk.used_percent,
            "written_in_life_bytes": disk.written_in_life, "hours_on": disk.hours_on,
        })
    };
    let day = |(day, kept): (&String, &Day)| {
        json!({
            "day": day, "swapped_out_bytes": kept.swapped_out,
            "disks": kept.disks.iter().map(disk).collect::<Vec<_>>(),
        })
    };
    written.days.iter().map(day).collect()
}

/// What the disk `name` was written on the newest day kept, `on`, and
/// over the days before it, and what it last said of its wear.
fn disk_said(written: &Written, on: &str, name: &str, newest: &Disk) -> String {
    let before: Vec<(&String, u64)> = written
        .days
        .iter()
        .filter(|(day, _)| day.as_str() != on)
        .filter_map(|(day, kept)| Some((day, kept.disks.get(name)?.written)))
        .collect();
    let discarded = newest.discarded.map_or_else(String::new, |bytes| {
        format!(" and told to discard {}", size(bytes))
    });
    let kept = if written.days.len() == 1 {
        "the one day kept"
    } else {
        "the newest day kept"
    };
    let mut said = format!(
        "{name} was written {}{discarded} on {on}, {kept}.",
        size(newest.written)
    );
    if let Some((most_on, most)) = before.iter().max_by_key(|(_, bytes)| *bytes) {
        let days = u64::try_from(before.len()).unwrap_or(u64::MAX);
        let sum = before
            .iter()
            .fold(0u64, |sum, (_, bytes)| sum.saturating_add(*bytes));
        let over = match days {
            1 => format!(
                "On the day before it kept, {most_on}, it was written {}.",
                size(*most)
            ),
            days => format!(
                "Over the {days} days kept before it, it was written {} a day, and {} at \
                 the most ({most_on}).",
                size(sum / days),
                size(*most)
            ),
        };
        said = format!("{said} {over}");
    }
    // What it last said of itself, on the newest day that holds it.
    let worn = written.days.values().rev().find_map(|kept| {
        let disk = kept.disks.get(name)?;
        Some((disk.used_percent?, disk.written_in_life?, disk.hours_on?))
    });
    if let Some((used, life, hours)) = worn {
        said = format!(
            "{said} It says {used}% of its rated life is used, after {} written in {hours} \
             hours powered on.",
            size(life)
        );
    }
    said
}

/// What `written` holds, as the account's paragraphs.
pub(super) fn blocks(written: &Written, context: &Context) -> Vec<Vec<String>> {
    let paragraph = |said: String| layout::paragraph(&said, 0, context.room.for_prose());
    words(written).into_iter().map(paragraph).collect()
}

/// A paragraph for each disk the newest day kept holds, and one for
/// what of that day's writes was memory swapped out; none where the
/// machine's guard kept no day, as where none runs.
fn words(written: &Written) -> Vec<String> {
    let Some((on, newest)) = written.days.iter().next_back() else {
        return Vec::new();
    };
    let mut said: Vec<String> = newest
        .disks
        .iter()
        .map(|(name, disk)| disk_said(written, on, name, disk))
        .collect();
    if newest.swapped_out > 0 && !said.is_empty() {
        said.push(format!(
            "Of what the machine's disks were written on {on}, {} was memory swapped out.",
            size(newest.swapped_out)
        ));
    }
    said
}
