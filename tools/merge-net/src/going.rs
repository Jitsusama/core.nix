//! The gates going on this machine, as nix-offload says them, which
//! `ready` reads to tell whether the run again it would start in a tree
//! already goes there (`rerun.rs`).
//!
//! nix-offload says each gate going in `nix-offload/running` under XDG's
//! state folder (`running.rs` there). A gate whose process is gone, or is
//! another process now, started at another time than the gate's, isn't
//! going.
//!
//! Until 7 December `ready` read them for more: it held a head while a
//! gate that started before its own, in another tree, still ran and shared
//! one of its files, so changes merged in the order their gates started,
//! and a change to the terminal kit and its readers took turns. That was a
//! queue of heads. A writer now merges the minute its own checks pass, and
//! one whose pass a merge left stale takes main in and runs again.

use std::fs;
use std::path::{Path, PathBuf};

/// A gate going now, as nix-offload said it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Gate {
    pub pid: u32,
    /// When its process started, in clock ticks since boot.
    pub ticks: u64,
    pub folder: PathBuf,
}

/// The gates nix-offload says are going, in `folder`.
pub fn gates(folder: &Path) -> Vec<Gate> {
    fs::read_dir(folder)
        .into_iter()
        .flatten()
        .filter_map(Result::ok)
        .filter(|entry| entry.path().extension().is_some_and(|e| e == "json"))
        // A file gone between the listing and the read is a gate that
        // ended, which isn't going.
        .filter_map(|entry| fs::read_to_string(entry.path()).ok())
        .filter_map(|text| serde_json::from_str::<serde_json::Value>(&text).ok())
        .filter_map(|said| {
            Some(Gate {
                pid: u32::try_from(said["pid"].as_u64()?).ok()?,
                ticks: said["ticks"].as_u64()?,
                folder: PathBuf::from(said["folder"].as_str()?),
            })
        })
        .collect()
}

/// Whether `gate`'s process still runs: one has its id and started when
/// the gate said, so a process given the id since doesn't count.
pub fn alive(gate: &Gate) -> bool {
    ticks(gate.pid) == Some(gate.ticks)
}

/// When process `pid` started, in clock ticks since boot: the 22nd field
/// of its `stat`, counted after the name, which may hold spaces.
pub(crate) fn ticks(pid: u32) -> Option<u64> {
    // A process with no stat is gone, so no gate of its id is going.
    let stat = fs::read_to_string(format!("/proc/{pid}/stat")).ok()?;
    let (_, after) = stat.rsplit_once(')')?;
    after.split_whitespace().nth(19)?.parse().ok()
}

/// The folder nix-offload says its gates going in.
pub fn folder() -> Option<PathBuf> {
    Some(crate::ready::offload_state()?.join("running"))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn gate(pid: u32, folder: &str) -> Gate {
        Gate {
            pid,
            ticks: 1,
            folder: PathBuf::from(folder),
        }
    }

    // Only Linux says a process's start in /proc, and the Mac's
    // development shell builds merge-net too, and this test failed it there.
    #[cfg(target_os = "linux")]
    #[test]
    fn a_gate_is_alive_only_while_a_process_started_when_it_said_has_its_id() {
        let pid = std::process::id();
        let ticks = ticks(pid).expect("this process's start is read");
        let mut running = gate(pid, "/a");
        running.ticks = ticks;
        assert!(
            alive(&running),
            "a gate whose process runs was taken as ended"
        );
        running.ticks = ticks + 1;
        assert!(
            !alive(&running),
            "a gate was taken as running by another process given its id"
        );
        assert!(!alive(&gate(u32::MAX, "/a")), "a gate with no process ran");
    }

    #[test]
    fn the_gates_going_are_read_beside_what_passed() {
        assert!(
            folder().is_some_and(|folder| folder.ends_with("nix-offload/running")),
            "the gates going were looked for outside nix-offload's state"
        );
    }

    #[test]
    fn gates_are_read_as_nix_offload_says_them() {
        let folder = std::env::temp_dir().join(format!("merge-net-going-{}", std::process::id()));
        let _ = fs::remove_dir_all(&folder);
        fs::create_dir_all(&folder).unwrap();
        let said = r#"{"pid":7,"ticks":9,"commit":"abc","folder":"/t","started":5}"#;
        fs::write(folder.join("7.json"), said).unwrap();
        fs::write(folder.join("8.json.new"), said).unwrap();
        fs::write(folder.join("9.json"), "not yet whole").unwrap();
        let read = gates(&folder);
        let _ = fs::remove_dir_all(&folder);
        assert_eq!(
            read,
            [Gate {
                pid: 7,
                ticks: 9,
                folder: PathBuf::from("/t"),
            }],
            "the gates going were misread"
        );
    }
}
