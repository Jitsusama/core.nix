//! The portals open on this desk and where each sits, kept beside the
//! sessions' places so the walk after a boot opens each again where it
//! was (Joel, 2026-12-10, after a restart: "I thought the reboot was
//! supposed to auto-restart sessions? i had to do the reopen all
//! shit."; his portal went with them and was his to open again).
//!
//! A portal is no session: no presence says it, and its window is a
//! terminal's like any other. So each portal says that it runs, in a
//! file of its own under the login's runtime folder (`portal/open/PID`,
//! PID its own, holding one line, `KITTY_PID CELL`, with a `-` for
//! either it has none of), and this ties each to the one window its
//! terminal draws. One the launcher opened on a cell is known by its
//! window's class too, which names that cell (Sessions.qml's
//! portalNamed), so it's kept though no file says it, as a portal from
//! before the file is.
//!
//! What can't be told is kept as nothing, never guessed: a terminal
//! that draws several windows says one pid for them all, so a portal
//! typed in a tab or beside another window of his terminal has no
//! window to keep a place of. A file is read only under a name that is
//! figures alone and only while that process lives, since a portal
//! killed outright leaves its file.

use std::fs::{self, File};
use std::io::Read;
use std::path::Path;

use serde_json::{Map, Value, json};

use crate::address::{capitals, shaped};
use crate::arrangement::Desk;

/// Where the portals' files lie under the login's runtime folder.
pub const FOLDER: &str = "portal/open";

/// The most of a portal's file that's read: a pid, a space and an
/// address fit in far less, and a file longer than this is no portal's.
const LINE_MOST: u64 = 64;

/// How a portal's window is classed where the launcher opened it on a
/// cell, ahead of the cell's letters, five figures each
/// (Sessions.qml's portalNamed).
const NAMED: &str = "pi-session.0";

/// One portal that runs: the process of the terminal that draws it, and
/// the cell it shows, "" while it shows none yet.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Open {
    pub kitty: u64,
    pub cell: String,
}

/// The portals that run now, by the files in `folder`.
pub fn open(folder: &Path) -> Vec<Open> {
    said_in(folder, &|pid| Path::new("/proc").join(pid).exists())
}

/// The portals `folder`'s files say run, in the files' order by name,
/// each read only while `lives` says its process does.
fn said_in(folder: &Path, lives: &dyn Fn(&str) -> bool) -> Vec<Open> {
    let Ok(listed) = fs::read_dir(folder) else {
        return Vec::new();
    };
    let mut named: Vec<String> = listed
        .flatten()
        .filter_map(|entry| entry.file_name().into_string().ok())
        .filter(|name| !name.is_empty() && name.bytes().all(|byte| byte.is_ascii_digit()))
        .filter(|name| lives(name))
        .collect();
    named.sort();
    named
        .iter()
        .filter_map(|name| {
            let mut line = String::new();
            let file = File::open(folder.join(name)).ok()?;
            file.take(LINE_MOST).read_to_string(&mut line).ok()?;
            read(&line)
        })
        .collect()
}

/// What a portal's file says, or none where it isn't the one line a
/// portal writes, names no terminal's process, or names a cell that has
/// no address's shape.
fn read(line: &str) -> Option<Open> {
    let mut words = line.strip_suffix('\n')?.split(' ');
    let (kitty, cell, None) = (words.next()?, words.next()?, words.next()) else {
        return None;
    };
    let kitty = kitty.parse().ok()?;
    match cell {
        "-" => Some(Open {
            kitty,
            cell: String::new(),
        }),
        cell if shaped(cell) => Some(Open {
            kitty,
            cell: capitals(cell),
        }),
        _ => None,
    }
}

/// The cell a window's class says the launcher opened a portal on, in
/// capitals, or none for a class that is no such portal's.
fn opened_on(class: &str) -> Option<String> {
    let coded = class.strip_prefix(NAMED)?.as_bytes();
    if coded.is_empty() || coded.len() % 5 != 0 {
        return None;
    }
    let letters: Option<String> = coded
        .chunks(5)
        .map(|unit| char::from_u32(std::str::from_utf8(unit).ok()?.parse().ok()?))
        .collect();
    letters
        .filter(|cell| shaped(cell))
        .map(|cell| capitals(&cell))
}

/// The cell the portal in `window` shows, or none where the window is no
/// portal's that can be told: "" for a portal that shows none yet.
///
/// A window the launcher opened on a cell is that cell's portal, and
/// shows the cell a file says where its terminal's one such window and
/// one file meet. Any other is a portal only as his own terminal's one
/// window, where one file names that terminal.
fn shown(window: &Value, windows: &[&Value], open: &[Open]) -> Option<String> {
    let class = |one: &Value| one["opened"].as_str().unwrap_or("").to_owned();
    let pid = window["pid"].as_u64();
    let drawn = |one: &&&Value| pid.is_some() && one["pid"].as_u64() == pid;
    let mut says = open.iter().filter(|one| Some(one.kitty) == pid);
    let said = match (says.next(), says.next()) {
        (Some(one), None) => Some(one),
        _ => None,
    };
    if let Some(named) = opened_on(&class(window)) {
        let twins = windows.iter().filter(drawn);
        let alone = twins.filter(|one| opened_on(&class(one)).is_some()).count() == 1;
        let moved = said.filter(|one| alone && !one.cell.is_empty());
        return Some(moved.map_or(named, |one| one.cell.clone()));
    }
    let alone = windows.iter().filter(drawn).count() == 1;
    said.filter(|_| alone && class(window) == "kitty")
        .map(|one| one.cell.clone())
}

/// Every tiled portal's place, oldest window first, each with the `cell`
/// it shows: what the walk after a boot opens again.
pub fn placed(desk: &Desk<'_>, open: &[Open]) -> Vec<Value> {
    let mut windows: Vec<&Value> = desk.windows.records().map(|(_, window)| window).collect();
    windows.sort_by_key(|window| window["id"].as_u64().unwrap_or(0));
    windows
        .iter()
        .filter_map(|window| {
            let mut named = Map::new();
            named.insert("cell".into(), json!(shown(window, &windows, open)?));
            desk.at(window, named).map(Value::Object)
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use std::collections::HashMap;

    use daemon_serve::watch::Held;

    use super::*;

    fn held(records: &Value) -> Held {
        let mut held = Held::default();
        held.took(&json!({ "records": records }));
        held
    }

    /// A tiled window on the one workspace, by its id, its terminal's
    /// process, the class it opened with and its column.
    fn window(id: u64, pid: u64, opened: &str) -> Value {
        json!({"key": format!("window:{id}"), "id": id, "pid": pid, "app_id": "kitty",
            "opened": opened, "workspace": 1, "column": id, "down": 1, "floating": false})
    }

    fn places(windows: &Value, open: &[Open]) -> Vec<(String, u64)> {
        let windows = held(windows);
        let workspaces = held(&json!([
            {"key": "workspace:1", "id": 1, "idx": 2, "output": "eDP-1"}
        ]));
        let screens = HashMap::new();
        let desk = Desk {
            windows: &windows,
            workspaces: &workspaces,
            screens: &screens,
        };
        placed(&desk, open)
            .iter()
            .map(|place| {
                assert_eq!(place["workspace"], 2, "its workspace is kept: {place}");
                let cell = place["cell"].as_str().unwrap_or("none said").to_owned();
                (cell, place["column"].as_u64().unwrap_or(0))
            })
            .collect()
    }

    fn says(kitty: u64, cell: &str) -> Open {
        Open {
            kitty,
            cell: cell.to_owned(),
        }
    }

    /// portalNamed's class for OUTRCH and for XY9H5C.
    const ON_OUTRCH: &str = "pi-session.0001110011700116001140009900104";
    const ON_XY9H5C: &str = "pi-session.0001200012100057001040005300099";

    #[test]
    fn a_portal_in_a_terminal_of_its_own_is_kept_by_the_cell_its_file_says() {
        let windows = json!([window(3, 40, "kitty"), window(5, 50, "kitty")]);
        assert_eq!(
            places(&windows, &[says(50, "OUTRCH")]),
            [("OUTRCH".to_owned(), 5)],
            "the terminal a file names is the portal, the other is his own"
        );
        assert_eq!(
            places(&windows, &[says(50, "")]),
            [(String::new(), 5)],
            "one that shows no cell yet is kept with none"
        );
    }

    #[test]
    fn a_terminal_that_draws_several_windows_has_no_portal_told_apart() {
        let windows = json!([window(3, 40, "kitty"), window(5, 40, "kitty")]);
        assert_eq!(
            places(&windows, &[says(40, "OUTRCH")]),
            [],
            "which of its two windows is the portal isn't known, so neither is kept"
        );
        let apart = json!([window(3, 40, "kitty"), window(5, 50, "kitty")]);
        assert_eq!(
            places(&apart, &[says(50, "OUTRCH"), says(50, "XY9H5C")]),
            [],
            "two portals that name one terminal aren't told apart either"
        );
    }

    #[test]
    fn a_sessions_window_is_no_portal_though_a_file_names_its_terminal() {
        let windows = json!([window(7, 60, "pi-session.7")]);
        assert_eq!(
            places(&windows, &[says(60, "OUTRCH")]),
            [],
            "a window opened as a session's is one, whatever a file says"
        );
    }

    #[test]
    fn one_the_launcher_opened_on_a_cell_is_kept_by_its_class_alone() {
        let windows = json!([window(7, 60, "pi-session.7"), window(8, 60, ON_OUTRCH)]);
        assert_eq!(
            places(&windows, &[]),
            [("OUTRCH".to_owned(), 8)],
            "no file says it, and its class names the cell it was opened on"
        );
    }

    #[test]
    fn one_moved_to_another_cell_inside_is_kept_by_the_cell_it_shows() {
        let windows = json!([window(7, 60, "pi-session.7"), window(8, 60, ON_OUTRCH)]);
        assert_eq!(
            places(&windows, &[says(60, "XY9H5C")]),
            [("XY9H5C".to_owned(), 8)],
            "the sessions' terminal draws one portal and one file names it"
        );
        assert_eq!(
            places(&windows, &[says(60, "")]),
            [("OUTRCH".to_owned(), 8)],
            "a file that says no cell leaves it the cell it was opened on"
        );
        let two = json!([window(8, 60, ON_OUTRCH), window(9, 60, ON_XY9H5C)]);
        assert_eq!(
            places(&two, &[says(60, "LEAD01")]),
            [("OUTRCH".to_owned(), 8), ("XY9H5C".to_owned(), 9)],
            "with two portals there the file is neither's for sure, so each keeps its own"
        );
    }

    #[test]
    fn a_class_is_a_portals_only_as_the_launcher_writes_one() {
        for no_portal in [
            "pi-session.0",
            "pi-session.00011",
            "pi-session.000010",
            "pi-session.1796981263",
            "pi-session.0000100001000010000100001000010000100001000010000100001000010",
            "kitty",
        ] {
            assert_eq!(opened_on(no_portal), None, "{no_portal} names no cell");
        }
        assert_eq!(opened_on(ON_OUTRCH).as_deref(), Some("OUTRCH"));
    }

    #[test]
    fn a_file_is_read_only_as_the_one_line_a_portal_writes() {
        assert_eq!(read("4242 xy9h5c\n"), Some(says(4242, "XY9H5C")));
        assert_eq!(read("4242 -\n"), Some(says(4242, "")));
        for unread in [
            "- XY9H5C\n",
            "4242 XY9H5C",
            "4242  XY9H5C\n",
            "4242 XY9H5C more\n",
            "4242 XY/9H\n",
            "4242\n",
            "",
        ] {
            assert_eq!(read(unread), None, "{unread:?} is no portal's line");
        }
    }

    #[test]
    fn a_file_is_held_only_under_a_pid_that_lives() {
        let folder = std::env::temp_dir().join(format!("portals-open-{}", std::process::id()));
        fs::create_dir_all(&folder).expect("the case's folder is made");
        for (name, line) in [
            ("200", "50 OUTRCH\n"),
            ("100", "40 XY9H5C\n"),
            ("300", "60 LEAD01\n"),
            ("400.new", "70 LEAD02\n"),
            ("-500", "80 LEAD03\n"),
        ] {
            fs::write(folder.join(name), line).expect("a portal's file is written");
        }
        let lives = |pid: &str| pid != "300";
        let open = said_in(&folder, &lives);
        fs::remove_dir_all(&folder).expect("the case's folder is removed");
        assert_eq!(
            open,
            [says(40, "XY9H5C"), says(50, "OUTRCH")],
            "one whose process ended, and names that aren't figures alone, are unread"
        );
        assert_eq!(said_in(&folder, &lives), [], "no folder is no portal");
    }
}
