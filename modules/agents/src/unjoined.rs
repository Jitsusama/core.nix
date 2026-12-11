//! The sessions the node holds here in no window that the boot being
//! restored kept a place of, offered to reopen beside the restore list's
//! (reopen.rs). After a boot the node begins again each session the boot
//! ended, held with no window (mycelium's holds kept), and the harness
//! drops a session from restore.json as its pi starts, so nothing else
//! offered its window back: on 2026-12-10 he pressed Reopen Them All for
//! twenty-six, and with the node beginning each, the press would have
//! found none (Joel, 2026-12-10 23:22Z: "I thought the reboot was
//! supposed to auto-restart sessions? i had to do the reopen all shit").
//!
//! - One is offered while the node holds it here, says no window of it,
//!   and no window or kitty is found for it (windows.rs), and only where
//!   the boot restore.json names kept a place of its window: one begun
//!   since, or held with no window before the boot, had none to bring
//!   back.
//! - Each is an entry as restore.json names one, by what its record says
//!   now, with the hold it's kept in, the one word the file's own
//!   entries never carry here (`listed` takes it off them).
//! - It's the last boot's, so Not Now puts it off with the rest, and it's
//!   offered no more once a window joins it.

use std::collections::HashSet;

use serde_json::{Value, json};

use crate::session::{Lives, Session};

/// The field an entry made here says its hold in.
pub const HELD: &str = "held";

/// Each of `sessions` the node holds here in no window, of those
/// `arranged`, the boot being restored's kept places by pi's id, as an
/// entry restore.json would name. `shown` holds the addresses a window
/// or a kitty is found for.
pub fn held_unshown<'a, S: std::hash::BuildHasher, T: std::hash::BuildHasher>(
    sessions: impl Iterator<Item = Session<'a>>,
    arranged: &HashSet<String, T>,
    shown: &HashSet<&str, S>,
) -> Vec<Value> {
    sessions
        .filter(|one| one.here() && one.lives() == Lives::Running)
        .filter(|one| one.opened().is_empty() && !shown.contains(one.address()))
        .filter(|one| arranged.contains(one.id()))
        .filter_map(|one| {
            let hold = one.0.get(HELD)?.as_str().filter(|hold| !hold.is_empty())?;
            Some(json!({
                "id": one.id(), "address": one.address(), "title": one.named().0,
                "quest": one.quest(), "questTitle": one.quest_title(),
                "cwd": one.folder(), HELD: hold,
            }))
        })
        .collect()
}

/// `restore` as the harness keeps it with `held` after its own, for
/// reopen.rs to offer as one list, or none where there's no file: no
/// boot is named then, so none is the last. An entry of the file's own
/// says no hold here, and one the file still names isn't listed twice.
pub fn listed(restore: Option<&Value>, held: &[Value]) -> Option<Value> {
    let mut whole = restore?.clone();
    let mut entries = whole["sessions"].as_array().cloned().unwrap_or_default();
    for one in &mut entries {
        if let Some(fields) = one.as_object_mut() {
            fields.remove(HELD);
        }
    }
    let named: HashSet<&str> = entries
        .iter()
        .filter_map(|one| one["id"].as_str())
        .collect();
    let more: Vec<Value> = held
        .iter()
        .filter(|one| one["id"].as_str().is_some_and(|id| !named.contains(id)))
        .cloned()
        .collect();
    entries.extend(more);
    whole["sessions"] = Value::Array(entries);
    Some(whole)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn held(id: &str, address: &str, fields: &Value) -> Value {
        let mut record = json!({
            "key": format!("session:{id}"), "standing": "running", "here": true,
            "held": format!("hold-{id}"),
            "presence": {"session": id, "addresses": [address], "cwd": "/src/reef/",
                "questInfo": {"id": "QEST-1", "title": "Chart the Reef"}},
        });
        for (field, value) in fields.as_object().into_iter().flatten() {
            record[field] = value.clone();
        }
        record
    }

    fn unshown(records: &[Value], arranged: &[&str], shown: &[&str]) -> Vec<Value> {
        let arranged: HashSet<String> = arranged.iter().map(|id| (*id).to_owned()).collect();
        let shown: HashSet<&str> = shown.iter().copied().collect();
        held_unshown(records.iter().map(Session), &arranged, &shown)
    }

    #[test]
    fn one_held_here_in_no_window_that_the_boot_kept_a_place_of_is_an_entry() {
        let records = [held("s-1", "REEF01", &json!({}))];
        assert_eq!(
            unshown(&records, &["s-1"], &[]),
            [json!({
                "id": "s-1", "address": "REEF01", "title": "Chart the Reef",
                "quest": "QEST-1", "questTitle": "Chart the Reef", "cwd": "/src/reef",
                "held": "hold-s-1",
            })],
            "by what its record says now, with its hold"
        );
    }

    #[test]
    fn none_is_made_of_one_shown_unheld_elsewhere_parked_or_unplaced() {
        let cases = [
            (
                "a window the node says",
                json!({"window": {"app_id": "pi-session.4"}}),
                true,
            ),
            ("held by none", json!({"held": null}), true),
            ("a hold with no name", json!({"held": ""}), true),
            ("on another machine", json!({"here": false}), true),
            ("parked", json!({"standing": "parked"}), true),
            ("closed", json!({"standing": "closed"}), true),
            ("no place kept by the boot", json!({}), false),
        ];
        for (what, fields, arranged) in cases {
            let records = [held("s-1", "REEF01", &fields)];
            let places: &[&str] = if arranged { &["s-1"] } else { &["s-2"] };
            assert_eq!(
                unshown(&records, places, &[]),
                Vec::<Value>::new(),
                "{what}"
            );
        }
        let records = [held("s-1", "REEF01", &json!({}))];
        assert_eq!(
            unshown(&records, &["s-1"], &["REEF01"]),
            Vec::<Value>::new(),
            "a window or a kitty found for it"
        );
        let hosted = held("s-1", "REEF01", &json!({}));
        let mut hosted = hosted;
        hosted["presence"]["hosted"] = json!(true);
        assert_eq!(
            unshown(&[hosted], &["s-1"], &[]),
            Vec::<Value>::new(),
            "one pi's host runs, which its viewer brings back"
        );
    }

    #[test]
    fn the_file_is_listed_with_those_held_after_its_own_each_once() {
        let restore = json!({"v": 1, "boot": "the-last", "sessions": [
            {"id": "s-0", "cwd": "/src/reef", "held": "said-by-the-file"},
        ]});
        let more = [
            json!({"id": "s-0", "held": "hold-0"}),
            json!({"id": "s-1", "held": "hold-1"}),
        ];
        assert_eq!(
            listed(Some(&restore), &more),
            Some(json!({"v": 1, "boot": "the-last", "sessions": [
                {"id": "s-0", "cwd": "/src/reef"}, {"id": "s-1", "held": "hold-1"},
            ]})),
            "the file's own says no hold, and is listed once"
        );
        assert_eq!(listed(None, &more), None, "no file names no boot");
        assert_eq!(
            listed(Some(&json!({"boot": "the-last"})), &more[1..]),
            Some(json!({"boot": "the-last", "sessions": [{"id": "s-1", "held": "hold-1"}]})),
            "a file that lists none takes them all the same"
        );
    }
}
