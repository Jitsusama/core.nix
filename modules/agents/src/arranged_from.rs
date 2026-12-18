//! What the arrangement is kept from (inputs.rs's `keep_places`), so its
//! places are worked out again only once that moved. The windows are
//! waited on to be still after each answer of the sessions that moved
//! one, and an answer that says only how a session does (weighed.rs's
//! `lightly`) moves nothing a place reads. Keeping the places was 4.7%
//! of the daemon's samples on the laptop's fast cores at rest (perf,
//! 2026-12-18).

use crate::portals::Open;
use crate::windows::{self, Kitties};

/// All a keep of the arrangement reads but the arrangement itself, the
/// clock and each kitty's process: how many times each source it reads
/// moved, and what it reads of no source as it's kept.
#[derive(Debug, PartialEq, Eq)]
pub struct ArrangedFrom {
    /// This boot, as Linux names it.
    pub boot: String,
    /// The boot restore.json names.
    pub restoring: String,
    /// How many answers moved a window.
    pub windows: u64,
    /// How many answers moved a workspace.
    pub workspaces: u64,
    /// How many answers moved a screen.
    pub screens: u64,
    /// How many answers moved a quest.
    pub quests: u64,
    /// How many answers of the sessions moved one by more than how it
    /// does, brought one or took one away.
    pub sessions: u64,
    /// The portals that run, as their files and the kernel say.
    pub portals: Vec<Open>,
}

/// A keep of the arrangement that changed nothing: what it was kept
/// from, and each kitty's process as it read them.
#[derive(Debug)]
pub struct Unmoved {
    from: ArrangedFrom,
    kitties: Kitties,
}

impl Unmoved {
    /// A keep `from` that, which read `kitties`, changed nothing.
    #[must_use]
    pub fn of(from: ArrangedFrom, kitties: Kitties) -> Self {
        Self { from, kitties }
    }

    /// Whether a keep `from` what's read now would read all this one
    /// did, but the arrangement and the clock.
    #[must_use]
    pub fn stands(&self, from: &ArrangedFrom) -> bool {
        self.from == *from && windows::kitties_stand(&self.kitties)
    }
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::path::{Path, PathBuf};

    use serde_json::{Value, json};

    use crate::arrangement::Arrangement;
    use crate::inputs::{Inputs, Unwritten};
    use crate::weighed::{PACED, STANDS};

    /// A folder of this case's own, made afresh.
    fn folder(named: &str) -> PathBuf {
        let folder = std::env::temp_dir().join(format!(
            "agents-arranged-from-{named}-{}",
            std::process::id()
        ));
        let _ = fs::remove_dir_all(&folder);
        fs::create_dir_all(&folder).expect("a folder");
        folder
    }

    /// A session running here in pane `id` of the kitty at `socket`.
    fn session(name: &str, id: u64, socket: &str) -> Value {
        json!({"key": format!("session:{name}"), "standing": "running", "here": true,
            "window": {"terminal": "kitty", "within": socket, "id": id,
                "app_id": format!("pi-session.{id}")},
            "presence": {"addresses": [name.to_uppercase()],
                "session": format!("s-{name}")}})
    }

    fn window(id: u64) -> Value {
        json!({"key": format!("window:{id}"), "id": id, "pid": 4,
            "opened": format!("pi-session.{id}"), "workspace": 1, "column": id,
            "down": 1, "floating": false})
    }

    fn workspaces() -> Value {
        json!({"records": [{"key": "workspace:1", "id": 1, "idx": 2, "output": "eDP-1"}]})
    }

    /// Whether keeping the places now works them out. The arrangement is
    /// emptied behind the keep's back first, which only a keep that works
    /// the places out fills again: one that does is kept once more, so a
    /// keep that changed nothing stands after it.
    fn worked_out(inputs: &mut Inputs, path: &Path) -> bool {
        let was = std::mem::take(&mut inputs.arrangement);
        inputs.keep_places_moved(path);
        let worked = inputs.arrangement != Arrangement::default();
        if worked {
            inputs.keep_places_moved(path);
        } else {
            inputs.arrangement = was;
        }
        worked
    }

    // The places were worked out two seconds after every answer of the
    // sessions that moved one, whatever it moved.
    #[test]
    fn the_places_are_worked_out_only_once_what_they_are_kept_from_moved() {
        let folder = folder("moved");
        let path = folder.join("arrangement.json");
        // A kitty on a socket file says its process in a file beside it.
        let socket = format!("unix:{}", folder.join("kitty.sock").display());
        fs::write(folder.join("kitty.pid"), "4\n").expect("the kitty's process");
        let (open, named) = (folder.join("open"), folder.join("proc"));
        fs::create_dir_all(&open).expect("the portals' folder");
        fs::create_dir_all(named.join("700")).expect("a process's folder");
        fs::write(named.join("700").join("comm"), "portal\n").expect("its name");
        let mut inputs = Inputs {
            boot: "this-one".into(),
            portals_open: open.clone(),
            processes: named,
            ..Inputs::default()
        };
        inputs.sessions.took(&json!({"records": [
            session("o", 2, &socket), session("p", 3, &socket)
        ]}));
        inputs.windows.took(&json!({"records": [window(2)]}));
        let mut kept = Vec::new();
        let mut after = |inputs: &mut Inputs, what: &'static str| {
            kept.push((what, worked_out(inputs, &path), worked_out(inputs, &path)));
        };
        after(&mut inputs, "none kept yet");
        inputs
            .windows
            .took(&json!({"records": [window(2), window(3)]}));
        after(&mut inputs, "a window opened");
        inputs.workspaces.took(&workspaces());
        after(&mut inputs, "a workspace said");
        let screen = json!({"key": "row:displays:display:eDP-1", "kind": "row", "row": {"held": {
            "output": "eDP-1", "screen": "LG Display 0x07C6", "standing": "lit"}}});
        inputs.screens.took(&json!({"records": [screen]}));
        after(&mut inputs, "a screen lit");
        inputs.quests.took(&json!({"records": [
            {"key": "quest:QEST-1-QUAYSD", "id": "QEST-1-QUAYSD", "title": "Quay"}
        ]}));
        after(&mut inputs, "a quest said");
        inputs.sessions_moved += 1;
        after(&mut inputs, "a session moved by more than how it does");
        fs::write(open.join("700"), "4 OUTRCH\n").expect("a portal's file");
        after(&mut inputs, "a portal opened");
        fs::write(open.join("700"), "4 INLAND\n").expect("a portal's file");
        after(&mut inputs, "a portal turned to another cell");
        inputs.restore = Some(json!({"boot": "the-last", "sessions": []}));
        after(&mut inputs, "another boot to restore");
        fs::write(folder.join("kitty.pid"), "5\n").expect("the kitty's process");
        after(&mut inputs, "the kitty begun again");
        inputs.unwritten = Some(Unwritten {
            why: "no room".into(),
            since: 1,
            said: 1,
        });
        after(&mut inputs, "a write owed");
        let wrong: Vec<_> = kept
            .iter()
            .filter(|(_, first, again)| !first || *again)
            .collect();
        assert!(
            wrong.is_empty(),
            "each is worked out once, and not again with nothing moved: {wrong:?}"
        );
        let _ = fs::remove_dir_all(&folder);
    }

    // Skipped while nothing moved, a place closed by hand would never be
    // let go: only the clock brings that.
    #[test]
    fn a_closed_mark_is_let_go_when_due_though_nothing_moved() {
        let folder = folder("due");
        let path = folder.join("arrangement.json");
        let mut inputs = Inputs {
            boot: "this-one".into(),
            ..Inputs::default()
        };
        inputs
            .sessions
            .took(&json!({"records": [session("o", 2, "unix:@kitty-4")]}));
        inputs.windows.took(&json!({"records": [window(2)]}));
        assert!(worked_out(&mut inputs, &path), "kept at first");
        // One that ended, its window closed by hand just now and long ago.
        let marked = |inputs: &mut Inputs, closed: u64| {
            let mut said = inputs.arrangement.said();
            said["boots"]["this-one"]["s-gone"] = json!({"workspace": 1, "closed": closed});
            inputs.arrangement = Arrangement::of(&said);
        };
        let now = u64::try_from(crate::clock::now_ms()).expect("a time");
        marked(&mut inputs, now);
        let held = inputs.keep_places_moved(&path);
        let place = inputs.arrangement.said()["boots"]["this-one"]["s-gone"].clone();
        marked(&mut inputs, 1);
        let due = inputs.keep_places_moved(&path);
        let gone = inputs.arrangement.said()["boots"]["this-one"]["s-gone"].clone();
        assert_eq!(
            (
                held.1,
                held.0.is_some(),
                place["closed"] == now,
                due.1,
                gone
            ),
            (false, true, true, true, Value::Null),
            "held, it's kept as it was and asked again when due; due, it's let go"
        );
        let _ = fs::remove_dir_all(&folder);
    }

    // An answer of the sessions that moves one only by how it does is
    // counted as moving no place (sources.rs's `heard_all`), which holds
    // only while no place reads a field such an answer may move.
    #[test]
    fn no_place_reads_how_a_session_does() {
        let folder = folder("how");
        let path = folder.join("arrangement.json");
        let mut inputs = Inputs {
            boot: "this-one".into(),
            ..Inputs::default()
        };
        let socket = "unix:@kitty-4";
        inputs.sessions.took(&json!({"records": [
            session("o", 2, socket), session("p", 3, socket)
        ]}));
        inputs
            .windows
            .took(&json!({"records": [window(2), window(3)]}));
        inputs.workspaces.took(&workspaces());
        inputs.keep_places(&path);
        let kept = inputs.arrangement.clone();
        let mut read = Vec::new();
        for field in PACED.iter().chain(&STANDS) {
            let mut record = session("o", 2, socket);
            match field.strip_prefix("presence.") {
                Some(name) => record["presence"][name] = json!("otherwise"),
                None => record[*field] = json!("otherwise"),
            }
            inputs.sessions.took(&json!({"changed": [record]}));
            inputs.keep_places(&path);
            if inputs.arrangement != kept {
                read.push(*field);
            }
        }
        assert_eq!(
            (read, kept == Arrangement::default()),
            (Vec::<&str>::new(), false),
            "the fields of how a session does that moved a place, of places kept"
        );
        let _ = fs::remove_dir_all(&folder);
    }
}
