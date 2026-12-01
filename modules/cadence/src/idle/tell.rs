//! Reading the sessions for idle.rs and sending what it decides.

use std::collections::BTreeMap;
use std::fs;
use std::io;
use std::path::Path;

use jiff::tz::TimeZone;
use serde::Deserialize;

use super::{Quiet, Told, dated, due, rests, routes, step_waits, unsay};
use crate::asking::To;
use crate::mesh::{self, Mesh, Presence};
use crate::{clock, message, start, write_whole};

/// What the harness keeps of a session's running background work: the
/// pi that runs it, by its pid and start in seconds, and the jobs.
#[derive(Deserialize)]
struct Running {
    owner: u32,
    started: i64,
    #[serde(default)]
    jobs: Vec<serde_json::Value>,
}

/// Whether `p` runs background work of its own now, as the harness's
/// `job-workflow/running/<session>.json` says. A file the pi it names no
/// longer runs is left from a pi before, so only one naming the
/// presence's own pi and start, to the second either way, counts. A
/// session id is read only when it is plain letters, digits and hyphens,
/// since it names the file.
fn working(root: &Path, p: &Presence) -> bool {
    let Some(owner) = p.owner.as_ref() else {
        return false;
    };
    let plain = |c: char| c.is_ascii_alphanumeric() || c == '-';
    if p.session.is_empty() || !p.session.chars().all(plain) {
        return false;
    }
    let path = root
        .join("job-workflow/running")
        .join(format!("{}.json", p.session));
    fs::read(path)
        .ok()
        .and_then(|bytes| serde_json::from_slice::<Running>(&bytes).ok())
        .is_some_and(|r| {
            !r.jobs.is_empty()
                && Some(r.owner) == owner.pid
                && owner
                    .started_at
                    .is_some_and(|ms| (r.started - ms / 1000).abs() <= 1)
        })
}

/// The quests in the harness's store `quests` whose READMEs say they
/// route or rest, by id, with whether each routes, whose cells are left
/// alone (see `left_alone_on`). Only a README in the
/// folder its id names counts, so a copy elsewhere in the store can't mark
/// another quest. A store that can't be read gives none, and says so,
/// since every one is then woken again.
fn left_alone(quests: &Path) -> BTreeMap<String, bool> {
    let folders = match fs::read_dir(quests) {
        Ok(folders) => folders,
        Err(err) => {
            eprintln!("cadence: reading the quests that route or rest: {err}");
            return BTreeMap::new();
        }
    };
    folders
        .flatten()
        .filter_map(|entry| {
            let readme = fs::read_to_string(entry.path().join("README.md")).ok()?;
            let front = crate::axes::plans::front(&readme);
            let id = crate::axes::plans::field(front, "id")?;
            let routes = routes(&readme);
            let alone = routes || rests(&readme);
            (alone && entry.file_name().to_str() == Some(id)).then(|| (id.to_owned(), routes))
        })
        .collect()
}

/// Whether a cell on `quest` is left alone at `now`, given `alone` from
/// `left_alone`, the start its next step names, if any, and whether it
/// was `asked` of that step since: always for a quest that routes, and
/// for one that rests save while its step waits on a wake (see
/// `step_waits`), so a dated step wakes it once.
pub(super) fn left_alone_on(
    alone: &BTreeMap<String, bool>,
    quest: Option<&str>,
    starts: Option<i64>,
    asked: bool,
    now: i64,
) -> bool {
    quest
        .and_then(|id| alone.get(id))
        .is_some_and(|routes| *routes || !step_waits(starts, asked, now))
}

/// `q` as its quest, its next step and what `told` holds place it at `now`
/// in `zone`: when that step says it starts, and whether it is left alone
/// (see `left_alone_on`), given `alone` from `left_alone`.
pub(super) fn placed(
    q: Quiet,
    alone: &BTreeMap<String, bool>,
    told: &Told,
    now: i64,
    zone: &TimeZone,
) -> Quiet {
    let starts = q.next.as_deref().and_then(|n| dated::starts(n, now, zone));
    let asked = q
        .next
        .as_deref()
        .zip(told.woken.get(&q.session))
        .is_some_and(|(next, w)| w.asked_of(next, starts));
    Quiet {
        alone: left_alone_on(alone, q.quest.as_deref(), starts, asked, now),
        starts,
        ..q
    }
}

/// Wakes each session idle with a next step, or naming none on a quest,
/// and tells each orchestrator
/// of its sessions idle two hours, remembering in `idle.json` what was
/// said. Sessions of the quests in the store `quests` that route or rest
/// are left alone, and a step dated ahead begins its spell at its start.
pub fn tell_idle(
    mesh: &Mesh,
    logs: &Path,
    quests: &Path,
    folder: &Path,
    now: i64,
) -> io::Result<()> {
    let path = folder.join("idle.json");
    let mut told: Told = fs::read(&path)
        .ok()
        .and_then(|b| serde_json::from_slice(&b).ok())
        .unwrap_or_default();
    let boot = fs::read_to_string("/proc/sys/kernel/random/boot_id")
        .ok()
        .map(|id| id.trim().to_owned());
    let logged = mesh::logs_written(logs);
    let alone = left_alone(quests);
    let zone = TimeZone::system();
    let sessions: Vec<Quiet> = mesh
        .all()
        .iter()
        .filter_map(|p| {
            Quiet::from(
                p,
                logged.get(&p.session).copied(),
                boot.as_deref(),
                (mesh.is_parked(&p.session), working(&mesh.root, p)),
                |p| p.runs(start::is_pi, start::is_host),
            )
            .map(|q| placed(q, &alone, &told, now, &zone))
        })
        .collect();
    let tells = due(&sessions, &mut told, now, clock);
    let mut failed = None;
    for tell in &tells {
        if failed.is_some() {
            unsay(&mut told, tell);
            continue;
        }
        // A wake is a question, since only a question starts a listening
        // session's turn: a finding waits for the turn it would start. A
        // line for an orchestrator is told as it is.
        let intent = if tell.wakes {
            "question"
        } else {
            To::Orchestrator.intent()
        };
        match mesh.send(&message(&tell.to, intent, tell.text.clone())) {
            Ok(()) => println!("{} (to {})", tell.text, tell.to),
            Err(err) => {
                unsay(&mut told, tell);
                failed = Some(err);
            }
        }
    }
    write_whole(&path, &serde_json::to_string_pretty(&told)?)?;
    failed.map_or(Ok(()), Err)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::idle::IDLE_FOR;

    fn presence(pid: u32, started_ms: i64) -> Presence {
        serde_json::from_value(serde_json::json!({
            "session": "s-1",
            "owner": {"pid": pid, "startedAt": started_ms, "bootId": "b"},
        }))
        .expect("a presence")
    }

    #[test]
    fn only_a_readme_in_its_own_folder_leaves_its_quest_alone() {
        let store = tempfile::tempdir().expect("a folder");
        let readme = |folder: &str, front: &str| {
            let path = store.path().join(folder);
            fs::create_dir_all(&path).expect("its folder");
            fs::write(path.join("README.md"), format!("---\n{front}---\n# Q\n")).expect("written");
        };
        // 8GYNJ6's frontmatter as the harness wrote it on 19 November.
        readme(
            "QEST-20261112-8GYNJ6",
            "id: QEST-20261112-8GYNJ6\nhears: addressed\nrealm: work\nkind: subquest\n",
        );
        readme("QEST-1", "id: QEST-1\nstatus: active\npriority: active\n");
        readme("copy", "id: QEST-1\nhears: addressed\n");
        // V48DDA's quest as `quest park` left it on 30 November.
        readme(
            "QEST-20261130-V48DDA",
            "id: QEST-20261130-V48DDA\nstatus: active\npriority: bench\n",
        );
        readme("copy-2", "id: QEST-1\npriority: bench\n");
        readme("QEST-2", "id: QEST-2\nhears: addressed\npriority: bench\n");
        assert_eq!(
            left_alone(store.path()),
            BTreeMap::from([
                ("QEST-2".to_owned(), true),
                ("QEST-20261112-8GYNJ6".to_owned(), true),
                ("QEST-20261130-V48DDA".to_owned(), false)
            ]),
            "the void or a parked quest unmarked, or a copy marked another quest"
        );
        assert!(
            left_alone(&store.path().join("gone")).is_empty(),
            "a store that can't be read named a quest left alone"
        );
    }

    #[test]
    fn a_resting_cell_is_left_alone_save_from_its_steps_start_until_woken_to_it() {
        let alone = BTreeMap::from([("R".to_owned(), true), ("B".to_owned(), false)]);
        let (start, days_on) = (1_000, 1_000 + 3 * 86_400);
        assert!(
            left_alone_on(&alone, Some("R"), Some(start), false, start),
            "a router woken at its step's start"
        );
        assert!(
            left_alone_on(&alone, Some("B"), None, false, start),
            "a resting cell with no start woken"
        );
        assert!(
            !left_alone_on(&alone, Some("B"), Some(start), false, start)
                && !left_alone_on(&alone, Some("B"), Some(start), false, days_on),
            "a resting cell left alone once its step started, before it was woken to it"
        );
        assert!(
            left_alone_on(&alone, Some("B"), Some(start), false, start - 1)
                && left_alone_on(&alone, Some("B"), Some(start), true, start + IDLE_FOR / 2),
            "a resting cell not left alone before its step's start or once woken to it"
        );
        assert!(
            !left_alone_on(&alone, Some("M"), None, false, start),
            "a moving quest's cell left alone"
        );
        assert!(
            !left_alone_on(&alone, None, None, false, start),
            "a cell with no quest left alone"
        );
    }

    #[test]
    fn only_background_work_of_the_running_pi_counts() {
        let root = tempfile::tempdir().expect("a folder");
        let running = root.path().join("job-workflow/running");
        fs::create_dir_all(&running).expect("its folder");
        assert!(!working(root.path(), &presence(7, 1_000_000)), "no file");
        let file = running.join("s-1.json");
        fs::write(&file, r#"{"owner":7,"started":1000,"jobs":[{"id":"j1"}]}"#).expect("written");
        assert!(
            working(root.path(), &presence(7, 1_000_090)),
            "its own pi's job"
        );
        assert!(
            !working(root.path(), &presence(8, 1_000_090)),
            "another pi's"
        );
        assert!(
            !working(root.path(), &presence(7, 2_000_000)),
            "a pi before this one"
        );
        assert!(
            working(root.path(), &presence(7, 1_001_000)),
            "a start rounded the other way"
        );
        let mut odd = presence(7, 1_000_090);
        odd.session = "../s-1".into();
        assert!(!working(root.path(), &odd), "a session id that isn't plain");
        fs::write(&file, r#"{"owner":7,"started":1000,"jobs":[]}"#).expect("written");
        assert!(
            !working(root.path(), &presence(7, 1_000_090)),
            "no jobs left"
        );
    }
}
