//! How `home devices NAME apps` says a TV's apps (apps.rs): as
//! `net.apps/1` for a machine, or as a table under the TV's name.

use serde_json::{Value, json};
use terminal_kit::Pen;
use terminal_kit::layout::{self, Align, Room};

use super::App;
use crate::model::Device;

/// `net.apps/1`: the apps a TV has installed, in `order`'s order, each
/// with whether it's running and on screen, and how many of the ids in
/// `apps.txt` net didn't learn either way of.
pub fn answer(device: &Device, apps: &[App], unsaid: usize) -> Value {
    json!({
        "schema": "net.apps/1",
        "device": device.id,
        "apps": apps.iter().map(|app| json!({
            "id": app.id,
            "name": app.name,
            "running": app.running,
            "on_screen": app.on_screen,
        })).collect::<Vec<_>>(),
        "unsaid": unsaid,
    })
}

/// The apps' columns: each app's name, and whether it's on screen or
/// running, left empty for one that's neither. Where the room is short
/// the second goes whole, since the order still says which run.
const COLUMNS: [(&str, Align); 2] = [("app", Align::Left), ("now", Align::Left)];

/// The apps as a table under the TV's name: each app, and beside it on
/// screen or running where it is, then how many of the ids in `apps.txt`
/// net didn't learn either way of, where any.
pub fn view(device: &Device, apps: &[App], unsaid: usize, pen: &Pen, room: Room) -> String {
    let mut parts = vec![vec![pen.title(&device.name)]];
    if apps.is_empty() {
        parts.push(vec![pen.role("muted", "none of the apps net knows")]);
    } else {
        parts.push(layout::table_in(&COLUMNS, &rows_of(apps), pen, room, &[1]));
    }
    if unsaid > 0 {
        parts.push(vec![pen.role(
            "muted",
            &format!("net didn't learn either way of {unsaid} of the ids it knows"),
        )]);
    }
    layout::joined(parts)
}

/// Each app's row: its name, and on screen or running where it is.
fn rows_of(apps: &[App]) -> Vec<Vec<String>> {
    apps.iter()
        .map(|app| {
            let now = if app.on_screen {
                "on screen"
            } else if app.running {
                "running"
            } else {
                ""
            };
            vec![app.name.clone(), now.to_owned()]
        })
        .collect()
}
