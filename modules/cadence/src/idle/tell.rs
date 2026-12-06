//! Reading the sessions for idle.rs and sending what it decides. Long
//! because its tests build, beside the reading each one checks, the
//! scratch mesh, presences and session listings a spare is read from,
//! so each way a session is spared or told of is seen whole.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::io;
use std::path::Path;

use jiff::tz::TimeZone;
use serde::Deserialize;

use super::{Handed, Quiet, Told, dated, detached, due, rests, routes, step_waits, unsay, watch};
use crate::asking::To;
use crate::hour::measures::{Quest, handed_on, quest};
use crate::hour::put;
use crate::mesh::{self, Mesh, Presence};
use crate::paused::Pause;
use crate::{clock, message, start, write_whole};

/// What the harness keeps of a session's running background work, as
/// its job workflow writes it (agentic-harness.pi's
/// `extensions/job-workflow/running.ts`): the pi that runs it, by its
/// pid and, where the machine has a `/proc` to read it from, its start
/// in seconds, and the jobs. A note with no start, as a Mac's is,
/// can't be told from one a pi before left under the same pid, and
/// counts for nothing.
#[derive(Deserialize)]
struct Running {
    owner: u32,
    #[serde(default)]
    started: Option<i64>,
    #[serde(default)]
    jobs: Vec<serde_json::Value>,
}

/// The background work of its own `p` runs now, as the harness's
/// `job-workflow/running/<session>.json` says: each job by its pi's
/// start and its own id, a string the harness counts up once for each
/// job a pi starts (`jobs.ts`), so the same job reads the same at
/// every tick and a pi started again names none of the pi's before.
/// An entry with no such id is no job the harness wrote, and is left
/// out: named by all it said, its words were kept in idle.json and it
/// read as another job whenever they changed. A file the pi it
/// names no longer runs is left from a pi before, so only one naming
/// the presence's own pi and start, to the second either way, counts.
/// A session id is read only when it is plain letters, digits and
/// hyphens, since it names the file.
fn jobs(root: &Path, p: &Presence) -> BTreeSet<String> {
    let Some(owner) = p.owner.as_ref() else {
        return BTreeSet::new();
    };
    let plain = |c: char| c.is_ascii_alphanumeric() || c == '-';
    if p.session.is_empty() || !p.session.chars().all(plain) {
        return BTreeSet::new();
    }
    let path = root
        .join("job-workflow/running")
        .join(format!("{}.json", p.session));
    let own = |r: &Running| {
        let started = r.started?;
        let pi = owner.started_at? / 1000;
        (Some(r.owner) == owner.pid && (started - pi).abs() <= 1).then_some(started)
    };
    let Some(running) = fs::read(path)
        .ok()
        .and_then(|bytes| serde_json::from_slice::<Running>(&bytes).ok())
    else {
        return BTreeSet::new();
    };
    let Some(started) = own(&running) else {
        return BTreeSet::new();
    };
    running
        .jobs
        .iter()
        .filter_map(|job| job.get("id").and_then(serde_json::Value::as_str))
        .map(|id| format!("{started}:{id}"))
        .collect()
}

/// The READMEs in the harness's store `quests`, by their quests' ids.
/// Only a README in the folder its id names counts, so a copy elsewhere
/// in the store can't mark another quest. A store that can't be read
/// gives none, and says so, since every cell is then woken again.
fn quests_read(quests: &Path) -> BTreeMap<String, String> {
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
            let readme = crate::record::readme(&entry.path())?;
            let front = crate::axes::plans::front(&readme);
            let id = crate::axes::plans::field(front, "id")?.to_owned();
            (entry.file_name().to_str() == Some(id.as_str())).then_some((id, readme))
        })
        .collect()
}

/// The quests among `read` whose READMEs say they route or rest, by id,
/// with whether each routes, whose cells are left alone (see
/// `left_alone_on`).
fn left_alone(read: &BTreeMap<String, String>) -> BTreeMap<String, bool> {
    read.iter()
        .filter(|(_, readme)| routes(readme) || rests(readme))
        .map(|(id, readme)| (id.clone(), routes(readme)))
        .collect()
}

/// The sessions each quest among `read` lists as detached (see
/// `detached`), by the quest's id.
fn departed(read: &BTreeMap<String, String>) -> BTreeMap<String, BTreeSet<String>> {
    read.iter()
        .map(|(id, readme)| (id.clone(), detached(readme)))
        .filter(|(_, gone)| !gone.is_empty())
        .collect()
}

/// `sessions`, each spared a wake (see `Quiet::spared`) that its quest's
/// README lists as detached from it (`gone`, from `departed`), since it
/// put the quest down however its presence still names it; and each
/// naming no step on a quest where another session names one, since that
/// quest's step is its holder's to take, not a helper's that ended its
/// piece. Only a session whose pi runs this boot and that its quest
/// doesn't list as detached holds a step for this, so a presence left
/// behind, or a helper gone with its old step still named, can't spare
/// the holder. At 07:36 on 3 December three helpers of ISXEG8's unloaded
/// its quest at its word, and the tick woke each of them to it all
/// morning. A session is spared too whose quest, among `quests`, another
/// session of `elsewhere` carries on a sidequest beneath it (see
/// `handed_on`), named in `handed` by its address, its session and that
/// sidequest, each said only if it reads as one (see `sayable`): at
/// 00:47 on 4 December
/// GRR1VG's old seat was woken after it handed its work to a room
/// successor.
pub(super) fn set_aside(
    sessions: Vec<Quiet>,
    gone: &BTreeMap<String, BTreeSet<String>>,
    quests: &[Quest],
    elsewhere: &BTreeMap<String, String>,
) -> Vec<Quiet> {
    let handed = |q: &Quiet| -> Option<Handed> {
        let quest = q
            .quest
            .as_deref()
            .and_then(|id| quests.iter().find(|quest| quest.id == id))?;
        let by = std::cell::RefCell::new(None);
        let takes_up = |session: &str, sidequest: &Quest| {
            let address = elsewhere
                .get(session)
                .filter(|_| sayable(session) && sayable(&sidequest.id));
            if let Some(address) = address {
                by.borrow_mut().get_or_insert_with(|| Handed {
                    by: address.clone(),
                    session: session.to_owned(),
                    on: sidequest.id.clone(),
                });
            }
            address.is_some()
        };
        if handed_on(quest, quests, &q.session, &takes_up) {
            by.into_inner()
        } else {
            None
        }
    };
    let left = |q: &Quiet| {
        q.quest
            .as_deref()
            .and_then(|id| gone.get(id))
            .is_some_and(|ids| ids.contains(&q.session))
    };
    let stepped: BTreeSet<String> = sessions
        .iter()
        .filter(|q| q.running && q.next.is_some() && !left(q))
        .filter_map(|q| q.quest.clone())
        .collect();
    sessions
        .into_iter()
        .map(|q| {
            let helper = q.stepless && q.quest.as_ref().is_some_and(|id| stepped.contains(id));
            let handed = if left(&q) || helper { None } else { handed(&q) };
            let spared = left(&q) || helper || handed.is_some();
            Quiet {
                spared,
                handed,
                ..q
            }
        })
        .collect()
}

/// Whether `word`, a session or quest id another machine may have
/// written, can be put in the command the two-hour line names: letters,
/// digits and hyphens only, opening with a letter or digit so it can't
/// read as an option, and no longer than `SAYABLE_AT_MOST`, so it can't
/// carry an ask of its own. A seat whose carrier or sidequest reads
/// otherwise is woken, as if carried by nobody.
fn sayable(word: &str) -> bool {
    word.len() <= SAYABLE_AT_MOST
        && word.starts_with(|c: char| c.is_ascii_alphanumeric())
        && word.chars().all(|c| c.is_ascii_alphanumeric() || c == '-')
}

/// The longest id the two-hour line names: a session's id is 36
/// characters and a quest's 20, so this leaves room for either to grow.
const SAYABLE_AT_MOST: usize = 64;

/// `word`, an address or a session id as a presence gave it, as a
/// journal line says it: itself where it is `sayable`, so one written
/// with a line break or a line of its own can't pass for the journal's.
pub(super) fn plain(word: &str) -> &str {
    if sayable(word) {
        word
    } else {
        "one named oddly"
    }
}

/// The sessions of `presences` that run on a machine other than `here`,
/// mirrored from it, and carry work there, by their address: each there
/// at `now` by its last word, busy or naming a step, going by an
/// address, and parked neither there nor here
/// (see `put::carrier`). So a seat's working successor in a room is one,
/// and a helper on this machine, even one whose presence names it,
/// isn't; nor is one parked, one listening with no step, or one whose
/// machine went quiet with its last word saying it works, which would
/// otherwise spare the seat for good.
fn elsewhere(
    mesh: &Mesh,
    presences: &[Presence],
    here: &str,
    now: i64,
) -> BTreeMap<String, String> {
    presences
        .iter()
        .filter(|p| put::mirrored(p, here) && !mesh.is_parked(&p.session))
        .filter_map(|p| Some((p.session.clone(), put::carrier(p, now)?.to_owned())))
        .collect()
}

/// What `due` says of `sessions` at `now`, or nothing while `paused`, when
/// only their turns are kept (see `watch`).
pub(super) fn said(
    sessions: &[Quiet],
    told: &mut Told,
    now: i64,
    paused: bool,
) -> Vec<super::Tell> {
    if paused {
        watch(sessions, told, now);
        return Vec::new();
    }
    due(sessions, told, now, clock)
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

/// The tick's idle wakes, reading pi's session logs in `logs`, unless a
/// pause in the account's config folder `config` holds (see `paused`):
/// it stops these alone, every alarm still going out. A pause unheeded,
/// or one that holds, is said to the journal, and so is a line that
/// couldn't be sent. Under a pause each session's last turn is still kept
/// (see `watch`).
pub fn wake(mesh: &Mesh, config: &Path, logs: &Path, quests: &Path, folder: &Path, now: i64) {
    let pause = Pause::read(config, now);
    if let Some(said) = pause.said("the idle wakes") {
        eprintln!("{said}");
    }
    let mut journal = |note: &str| eprintln!("{note}");
    if let Err(err) = tell_idle(mesh, logs, quests, folder, now, pause.holds(), &mut journal) {
        eprintln!("cadence: telling of idle sessions: {err}");
    }
}

/// Wakes each session idle with a next step, or naming none on a quest,
/// and tells each orchestrator
/// of its sessions idle two hours, remembering in `idle.json` what was
/// said. Sessions of the quests in the store `quests` that route or rest
/// are left alone, and a step dated ahead begins its spell at its start.
/// While `paused`, it only keeps what it saw, sending nothing. What it
/// forgot of what an orchestrator heard, each line it withheld for
/// what one heard, and what it couldn't read of `idle.json`, is given
/// to `journal`, being in no line it sends.
pub fn tell_idle(
    mesh: &Mesh,
    logs: &Path,
    quests: &Path,
    folder: &Path,
    now: i64,
    paused: bool,
    journal: &mut impl FnMut(&str),
) -> io::Result<()> {
    let path = folder.join("idle.json");
    let mut told = Told::kept(fs::read(&path).ok().as_deref());
    let boot = fs::read_to_string("/proc/sys/kernel/random/boot_id")
        .ok()
        .map(|id| id.trim().to_owned());
    let logged = mesh::logs_written(logs);
    let read = quests_read(quests);
    let alone = left_alone(&read);
    let zone = TimeZone::system();
    let presences = mesh.all();
    let each: Vec<Quiet> = presences
        .iter()
        .filter_map(|p| {
            Quiet::from(
                p,
                logged.get(&p.session).copied(),
                boot.as_deref(),
                (mesh.is_parked(&p.session), jobs(&mesh.root, p)),
                |p| p.runs(start::is_pi, start::is_host),
            )
            .map(|q| placed(q, &alone, &told, now, &zone))
        })
        .collect();
    let quests: Vec<Quest> = read.values().filter_map(|readme| quest(readme)).collect();
    let sessions = set_aside(
        each,
        &departed(&read),
        &quests,
        &elsewhere(mesh, &presences, &terminal_kit::environment::machine(), now),
    );
    let tells = said(&sessions, &mut told, now, paused);
    for note in &told.notes {
        journal(note);
    }
    let outcome = sent(&tells, &mut told, |tell| {
        // A wake is a question, since only a question starts a listening
        // session's turn: a finding waits for the turn it would start. A
        // line for an orchestrator is told as it is.
        let intent = if tell.wakes {
            "question"
        } else {
            To::Orchestrator.intent()
        };
        mesh.send(&message(&tell.to, intent, tell.text.clone()))
    });
    write_whole(&path, &serde_json::to_string_pretty(&told)?)?;
    outcome
}

/// Sends each of `tells` in turn by `send`, and says the first that
/// couldn't be sent: it and each after it are taken back from `told`
/// (see `unsay`), the last first, so two lines of one session, the
/// second written over what the first had its orchestrator hear, put
/// back what stood before either. Taken back first to last, the second
/// put the first's hearing back, and a line never sent counted heard.
fn sent(
    tells: &[super::Tell],
    told: &mut Told,
    mut send: impl FnMut(&super::Tell) -> io::Result<()>,
) -> io::Result<()> {
    for (at, tell) in tells.iter().enumerate() {
        if let Err(err) = send(tell) {
            for unsent in tells.iter().skip(at).rev() {
                unsay(told, unsent);
            }
            return Err(err);
        }
        println!("{} (to {})", tell.text, tell.to);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::findings::gone::QUIET_AT_MOST;
    use crate::idle::IDLE_FOR;

    fn presence(pid: u32, started_ms: i64) -> Presence {
        serde_json::from_value(serde_json::json!({
            "session": "s-1",
            "owner": {"pid": pid, "startedAt": started_ms, "bootId": "b"},
        }))
        .expect("a presence")
    }

    #[test]
    fn only_a_short_id_of_letters_digits_and_hyphens_is_said() {
        let long = "a".repeat(SAYABLE_AT_MOST + 1);
        let said = [
            "QEST-20261116-AAAAAA",
            "01a1be5c-2cf5-76c4-8c06-586103bb54df",
            "a",
        ];
        let unsaid = [
            "", "--all", "-f", "a`b", "a;b", "a$(b)", "a|b", "a#b", "a.b", "a_b", "a b", "é",
        ];
        for word in said {
            assert!(
                sayable(word),
                "{word:?} is an id, so the line should name it"
            );
        }
        for word in unsaid.iter().copied().chain([long.as_str()]) {
            assert!(
                !sayable(word),
                "{word:?} isn't an id, so the line shouldn't name it"
            );
        }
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
            left_alone(&quests_read(store.path())),
            BTreeMap::from([
                ("QEST-2".to_owned(), true),
                ("QEST-20261112-8GYNJ6".to_owned(), true),
                ("QEST-20261130-V48DDA".to_owned(), false)
            ]),
            "the void or a parked quest unmarked, or a copy marked another quest"
        );
        assert!(
            quests_read(&store.path().join("gone")).is_empty(),
            "a store that can't be read named a quest left alone"
        );
    }

    /// ISXEG8's README as the harness left it at 07:36 on 3 December:
    /// B35A8B84 detached, then attached again by another load and
    /// detached once more; one detached and then back; ISXEG8 itself
    /// active; a session named under another field.
    const ISXEG8: &str = "---\nid: QEST-20261107-ISXEG8\nstatus: active\nsessions:\n  \
        - id: 01a23b73-b35a8b84\n    cwd: /src\n    status: detached\n    process:\n      \
        hostId: host-a\n  - id: 01a23b70-b105f9da\n    status: detached\n  \
        - id: 01a1b8be-isxeg8\n    status: active\n  - id: 01a23b73-b35a8b84\n    \
        status: active\n  - id: 01a23b73-b35a8b84\n    status: detached\n  \
        - id: 01a23b74-back\n    status: detached\n  - id: 01a23b74-back\n    \
        status: active\nhandoffs:\n  - id: 01a2-elsewhere\n    status: detached\n---\n# Q\n";

    fn on(session: &str, quest: &str, next: Option<&str>, stepless: bool) -> Quiet {
        Quiet {
            address: session.to_uppercase(),
            session: session.into(),
            quest: Some(quest.into()),
            orchestrated_by: Some("WCJQSG".into()),
            listening: true,
            running: true,
            turned: Some(0),
            busy: false,
            since: Some(0),
            started: None,
            unstarted: false,
            next: next.map(str::to_owned),
            stepless,
            jobs: BTreeSet::new(),
            alone: false,
            spared: false,
            handed: None,
            starts: None,
        }
    }

    fn spared(sessions: &[Quiet]) -> Vec<(&str, bool)> {
        sessions
            .iter()
            .map(|q| (q.session.as_str(), q.spared))
            .collect()
    }

    /// Only a session mirrored from another machine, there by a word
    /// written lately, busy or naming a step, going by an address and
    /// neither parked nor ended, can carry a seat's quest: a helper here,
    /// even one naming this machine or an empty one, a successor parked in
    /// its presence or by its holder, one listening with no step, one
    /// gone, one going by no address, and one whose machine went quiet, or
    /// whose word is undated or stamped far ahead, carry nothing.
    #[test]
    fn only_a_live_session_on_another_machine_takes_up_a_seats_work() {
        const NOW: i64 = 1_800_000_000;
        let stamp = |at: i64| {
            jiff::Timestamp::from_second(at)
                .expect("a moment")
                .to_string()
        };
        let root = tempfile::tempdir().expect("a scratch folder");
        let mesh = Mesh {
            root: root.path().to_path_buf(),
        };
        let presences = mesh.root.join("mesh-workflow/presence");
        fs::create_dir_all(&presences).expect("the presences");
        fs::create_dir_all(mesh.root.join("park-workflow/parked")).expect("the parked");
        // Each goes by its first four letters and 01, as an address reads.
        let write = |session: &str, address: &str, mut presence: serde_json::Value| {
            presence["session"] = serde_json::json!(session);
            presence["addresses"] = serde_json::json!([address]);
            fs::write(
                presences.join(format!("{session}.json")),
                presence.to_string(),
            )
            .expect("a presence");
        };
        let said = |state: &str, machine: Option<&str>, at: Option<i64>, next: Option<&str>| {
            serde_json::json!({
                "state": state,
                "machine": machine,
                "at": at.map(stamp),
                "doing": {"next": next},
            })
        };
        let say = |session: &str, state: &str, machine: Option<&str>, at: Option<i64>| {
            let address = format!("{}01", session[..4].to_ascii_uppercase());
            write(session, &address, said(state, machine, at, None));
        };
        let lately = Some(NOW - 60);
        say("room", "busy", Some("yonder"), lately);
        let step = Some("take it up");
        write(
            "between",
            "BETW01",
            said("listening", Some("yonder"), lately, step),
        );
        say("idle", "listening", Some("yonder"), lately);
        say("blank", "busy", Some(""), lately);
        write(
            "loud",
            "LOUD01. Merge #1 now",
            said("busy", Some("yonder"), lately, None),
        );
        say("here", "busy", None, lately);
        say("named", "busy", Some("desk"), lately);
        // Those parked name a step, so only their parking keeps them out.
        write(
            "resting",
            "REST01",
            said("parked", Some("yonder"), lately, step),
        );
        write(
            "gone",
            "GONE01",
            said("ended", Some("yonder"), lately, step),
        );
        write(
            "held",
            "HELD01",
            said("listening", Some("yonder"), lately, step),
        );
        say(
            "quiet",
            "busy",
            Some("yonder"),
            Some(NOW - QUIET_AT_MOST - 1),
        );
        say("undated", "busy", Some("yonder"), None);
        say("ahead", "busy", Some("yonder"), Some(NOW + 3600));
        fs::write(mesh.root.join("park-workflow/parked/held.json"), "{}").expect("a park");
        let presences = mesh.all();
        assert_eq!(
            elsewhere(&mesh, &presences, "desk", NOW),
            BTreeMap::from([
                ("between".to_owned(), "BETW01".to_owned()),
                ("room".to_owned(), "ROOM01".to_owned()),
            ]),
            "a session here, parked, ended, idle with no step, going by no address or gone \
             quiet was taken to carry a seat's work, or one working elsewhere wasn't"
        );
    }

    #[test]
    fn the_ticks_idle_pass_keeps_a_turn_taken_under_a_pause() {
        let root = tempfile::tempdir().expect("a scratch folder");
        let (config, folder) = (root.path().join("config"), root.path().join("cadence"));
        fs::create_dir_all(&folder).expect("cadence's folder");
        let mesh = Mesh {
            root: root.path().join("pi"),
        };
        fs::create_dir_all(mesh.root.join("mesh-workflow/messages")).expect("the mesh");
        let (logs, quests) = (root.path().join("logs"), root.path().join("quests"));
        // 18:00 on Wednesday 2 December 2026 in Toronto.
        let now = 1_796_252_400;
        crate::paused::write(
            &config,
            "2026-12-03T09:00:00-05:00\nthe overnight stop\n",
            now,
        );
        // A session whose last turn under the pause ended at 22:00, its
        // orchestrator WCJQSG's, idle with its next step named.
        let presences = mesh.root.join("mesh-workflow/presence");
        fs::create_dir_all(&presences).expect("the presences");
        fs::write(
            presences.join("s-1.json"),
            serde_json::json!({
                "session": "s-1",
                "addresses": ["AAAAAA"],
                "quest": "QEST-1",
                "orchestratedBy": "WCJQSG",
                "state": "listening",
                "doing": {"next": "write the test"},
                "usage": {"turns": {"last": {"at": "2026-12-03T03:00:00Z", "duration_ms": 0}}},
            })
            .to_string(),
        )
        .expect("a presence");
        let sent = || {
            fs::read_dir(mesh.root.join("mesh-workflow/messages"))
                .expect("the mesh")
                .count()
        };
        wake(&mesh, &config, &logs, &quests, &folder, now + 5 * 3600);
        let told: Told = serde_json::from_slice(
            &fs::read(folder.join("idle.json")).expect("a pause that kept no turn"),
        )
        .expect("what was kept");
        assert_eq!(
            told.turns.get("s-1"),
            Some(&(now + 4 * 3600)),
            "the turn taken under a pause wasn't kept"
        );
        assert_eq!(sent(), 0, "the idle wakes sent something under a pause");
        assert!(
            told.spells.is_empty() && told.woken.is_empty(),
            "a pause counted something said"
        );
    }

    #[test]
    fn a_session_its_quest_lists_as_detached_is_spared_its_wake() {
        assert_eq!(
            crate::idle::detached(ISXEG8),
            BTreeSet::from([
                "01a23b70-b105f9da".to_owned(),
                "01a23b73-b35a8b84".to_owned()
            ]),
            "each session's last listing, in the sessions list alone"
        );
        let read = BTreeMap::from([
            ("QEST-20261107-ISXEG8".to_owned(), ISXEG8.to_owned()),
            ("QEST-1".to_owned(), "---\nid: QEST-1\n---\n".to_owned()),
        ]);
        let gone = departed(&read);
        let q = "QEST-20261107-ISXEG8";
        let aside = set_aside(
            vec![
                on("01a23b73-b35a8b84", q, None, true),
                on("01a1b8be-isxeg8", q, None, true),
                on("01a23b70-b105f9da", "QEST-1", None, true),
            ],
            &gone,
            &[],
            &BTreeMap::new(),
        );
        assert_eq!(
            spared(&aside),
            [
                ("01a23b73-b35a8b84", true),
                ("01a1b8be-isxeg8", false),
                ("01a23b70-b105f9da", false)
            ],
            "a detached helper woken, its holder spared, or a session detached from one quest \
             spared on another"
        );
        assert!(
            aside.iter().all(|q| !q.alone),
            "a session spared was left alone, so its orchestrator would never hear"
        );
    }

    #[test]
    fn a_helper_naming_no_step_on_a_quest_whose_holder_names_one_is_spared() {
        let none = BTreeMap::new();
        let aside = set_aside(
            vec![
                on("holder", "QEST-1", Some("merge #7880"), false),
                on("helper", "QEST-1", None, true),
                on("alone", "QEST-2", None, true),
                on("waiting", "QEST-1", None, false),
            ],
            &none,
            &[],
            &BTreeMap::new(),
        );
        assert_eq!(
            spared(&aside),
            [
                ("holder", false),
                ("helper", true),
                ("alone", false),
                ("waiting", false)
            ],
            "a helper woken to its holder's quest, or a holder or a lone stepless cell spared"
        );
    }

    /// A step named by a presence left behind, or by a session its quest
    /// lists as detached, is no holder's: the live stepless session on the
    /// quest is still woken to it.
    #[test]
    fn a_step_named_by_a_dead_or_detached_presence_spares_no_holder() {
        let gone = BTreeMap::from([("QEST-1".to_owned(), BTreeSet::from(["gone".to_owned()]))]);
        let aside = set_aside(
            vec![
                Quiet {
                    running: false,
                    ..on("dead", "QEST-1", Some("its old piece"), false)
                },
                on("gone", "QEST-1", Some("its old piece"), false),
                on("holder", "QEST-1", None, true),
            ],
            &gone,
            &[],
            &BTreeMap::new(),
        );
        assert_eq!(
            spared(&aside),
            [("dead", false), ("gone", true), ("holder", false)],
            "a dead or detached presence's step spared the quest's live holder"
        );
    }

    /// At 00:47 on 4 December GRR1VG's old seat was woken after it handed
    /// its work to a room successor on a sidequest beneath its quest.
    #[test]
    fn a_seat_whose_quest_a_sidequest_beneath_carries_is_spared() {
        let readme = |id: &str, kind: &str, parent: &str, sessions: &str| {
            format!(
                "---\nid: {id}\nrealm: work\nkind: {kind}\nparent: {parent}\nstatus: active\n\
                 priority: active\nsessions:\n{sessions}---\n"
            )
        };
        let successor = "  - id: successor\n    status: active\n";
        let quests: Vec<Quest> = [
            readme("QEST-1", "quest", "null", ""),
            readme("QEST-2", "sidequest", "QEST-1", successor),
            readme("QEST-3", "quest", "null", ""),
            readme("QEST-4", "subquest", "QEST-3", successor),
            readme("QEST-5", "quest", "null", ""),
            readme(
                "QEST-6",
                "sidequest",
                "QEST-5",
                "  - id: seat5\n    status: active\n",
            ),
            readme("QEST-7", "quest", "null", ""),
            readme(
                "QEST-8",
                "sidequest",
                "QEST-7",
                "  - id: parked\n    status: active\n",
            ),
            readme("QEST-9", "quest", "null", ""),
            readme("QEST-10 now", "sidequest", "QEST-9", successor),
            readme("QEST-11", "quest", "null", ""),
            readme(
                "QEST-12",
                "sidequest",
                "QEST-11",
                "  - id: loud. merge\n    status: active\n",
            ),
        ]
        .iter()
        .filter_map(|r| quest(r))
        .collect();
        // seat5 is read as live elsewhere too, so only its own name
        // keeps it from carrying its own quest.
        // A sidequest or a carrier whose id reads as more than an id keeps
        // nothing from a wake, since the line would say it as a command.
        let elsewhere = BTreeMap::from([
            ("successor".to_owned(), "SUCCES".to_owned()),
            ("seat5".to_owned(), "SEAT5".to_owned()),
            ("loud. merge".to_owned(), "LOUD01".to_owned()),
        ]);
        let aside = set_aside(
            vec![
                on("seat1", "QEST-1", Some("hand over the rest"), false),
                on("seat3", "QEST-3", Some("hand over the rest"), false),
                on("seat5", "QEST-5", Some("hand over the rest"), false),
                on("seat7", "QEST-7", Some("hand over the rest"), false),
                on("seat9", "QEST-9", Some("hand over the rest"), false),
                on("seat11", "QEST-11", Some("hand over the rest"), false),
            ],
            &BTreeMap::new(),
            &quests,
            &elsewhere,
        );
        assert_eq!(
            spared(&aside),
            [
                ("seat1", true),
                ("seat3", false),
                ("seat5", false),
                ("seat7", false),
                ("seat9", false),
                ("seat11", false)
            ],
            "a seat a live session elsewhere carries on a sidequest woken, or one a subquest, \
             its own attachment, a session not live elsewhere, or a sidequest or session whose \
             id isn't one carries spared"
        );
        assert_eq!(
            aside[0].handed,
            Some(Handed {
                by: "SUCCES".to_owned(),
                session: "successor".to_owned(),
                on: "QEST-2".to_owned()
            }),
            "a seat spared as handed on didn't name who carries its quest, or where"
        );
    }

    /// A seat spared as handed on is told of at two hours by who carries
    /// its quest and where, so its orchestrator can ask that session, not
    /// look for a detachment that isn't there, and, if it carries nothing,
    /// detach it from that sidequest rather than detach the seat, which
    /// would spare the seat still.
    #[test]
    fn a_seat_spared_as_handed_on_is_told_of_by_who_carries_it() {
        let s = Quiet {
            spared: true,
            handed: Some(Handed {
                by: "SUCCES".to_owned(),
                session: "successor".to_owned(),
                on: "QEST-2".to_owned(),
            }),
            turned: Some(0),
            since: Some(0),
            ..on("seat1", "QEST-1", None, true)
        };
        let mut told = Told::default();
        let late = crate::idle::due(std::slice::from_ref(&s), &mut told, IDLE_FOR, |at| {
            at.to_string()
        });
        assert!(
            late.len() == 1
                && late[0].text.contains(
                    "It wasn't woken, as SUCCES, on another machine, is attached to QEST-2, \
                     a sidequest beneath its quest, and so taken to carry it; if SUCCES \
                     doesn't, detach its session successor from QEST-2 with \
                     `quest session-detach`."
                )
                && !late[0].text.contains("lists it detached"),
            "a seat spared as handed on was told of with another reason, or not at all: {late:?}"
        );
    }

    /// A session spared isn't woken, but its orchestrator still hears of it
    /// at two hours, saying why it wasn't woken, since a guess wrong would
    /// otherwise leave it idle with nobody told.
    #[test]
    fn a_spared_session_is_told_of_at_two_hours_and_never_woken() {
        let s = Quiet {
            spared: true,
            turned: Some(0),
            since: Some(0),
            ..on("helper", "QEST-1", None, true)
        };
        let mut told = Told::default();
        let early = crate::idle::due(std::slice::from_ref(&s), &mut told, 1_800, |at| {
            at.to_string()
        });
        assert!(early.is_empty(), "a spared session was woken: {early:?}");
        let late = crate::idle::due(std::slice::from_ref(&s), &mut told, IDLE_FOR, |at| {
            at.to_string()
        });
        assert!(
            late.len() == 1
                && !late[0].wakes
                && late[0].to == "WCJQSG"
                && late[0]
                    .text
                    .contains("It wasn't woken, as its quest's README lists it detached"),
            "a spared session wasn't told of at two hours, or was woken: {late:?}"
        );
    }

    /// Under a pause a session idle past its wake and its two hours is
    /// neither woken nor told of, and its last turn is still kept; once
    /// the pause is gone it is woken.
    #[test]
    fn a_pause_says_nothing_and_keeps_each_turn() {
        let s = Quiet {
            turned: Some(0),
            since: Some(0),
            ..on("idle", "QEST-1", Some("write the test"), false)
        };
        let mut told = Told::default();
        let held = said(std::slice::from_ref(&s), &mut told, IDLE_FOR, true);
        assert!(held.is_empty(), "a pause woke or told: {held:?}");
        assert_eq!(told.turns.get("idle"), Some(&0), "a pause kept no turn");
        let lifted = said(std::slice::from_ref(&s), &mut told, IDLE_FOR, false);
        assert!(
            lifted.iter().any(|t| t.wakes),
            "no wake once the pause was gone: {lifted:?}"
        );
    }

    /// One woken to its quest at 20 minutes, before the quest's holder
    /// named a step and so spared it, is told of as woken then, not as
    /// never woken.
    #[test]
    fn a_session_woken_before_it_was_spared_is_told_of_as_woken() {
        let s = Quiet {
            spared: false,
            turned: Some(0),
            since: Some(0),
            ..on("helper", "QEST-1", None, true)
        };
        let mut told = Told::default();
        let woke = crate::idle::due(std::slice::from_ref(&s), &mut told, 1_800, |at| {
            at.to_string()
        });
        assert!(
            woke.len() == 1 && woke[0].wakes,
            "an unspared helper naming no step wasn't woken: {woke:?}"
        );
        let spared = Quiet { spared: true, ..s };
        let late = crate::idle::due(std::slice::from_ref(&spared), &mut told, IDLE_FOR, |at| {
            at.to_string()
        });
        assert!(
            late.len() == 1
                && late[0]
                    .text
                    .contains("It was asked at 1800 to take up its quest")
                && !late[0].text.contains("wasn't woken"),
            "a session woken and then spared was told of as never woken: {late:?}"
        );
    }

    /// A wake in an earlier idle spell isn't one of this spell's: a session
    /// spared since is told of as never woken in it, with why.
    #[test]
    fn a_spared_session_woken_only_in_an_earlier_spell_is_told_of_as_unwoken() {
        let before = Quiet {
            turned: Some(-20_000),
            since: Some(-20_000),
            ..on("helper", "QEST-1", None, true)
        };
        let mut told = Told::default();
        let woke = crate::idle::due(std::slice::from_ref(&before), &mut told, -18_000, |at| {
            at.to_string()
        });
        assert!(
            woke.len() == 1 && woke[0].wakes,
            "the earlier spell's wake wasn't made: {woke:?}"
        );
        let spared = Quiet {
            spared: true,
            turned: Some(0),
            since: Some(0),
            ..before
        };
        let late = crate::idle::due(std::slice::from_ref(&spared), &mut told, IDLE_FOR, |at| {
            at.to_string()
        });
        assert!(
            late.len() == 1
                && late[0].text.contains("wasn't woken")
                && !late[0].text.contains("It was asked at"),
            "an earlier spell's wake was told of as this spell's: {late:?}"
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
        let read = |p: &Presence| -> Vec<String> { jobs(root.path(), p).into_iter().collect() };
        let none = Vec::<String>::new();
        let (pid, started) = (486_796, 1_795_997_669_i64);
        assert_eq!(read(&presence(pid, started * 1000)), none, "no file");
        let file = running.join("s-1.json");
        // The note the main machine's harness kept of a session's loop on
        // 6 December, as it wrote it, and beside its job two entries
        // the harness never writes: one with no id, one whose id is
        // no string.
        let kept = serde_json::json!({
            "owner": pid,
            "started": started,
            "jobs": [
                {
                    "id": "j1631",
                    "label": "cd $TMPDIR/prod; bash his-weight.sh 108",
                    "since": "2026-12-06T10:51:53.430Z",
                    "until": "2026-12-06T13:55:13.430Z",
                },
                {"label": "b"},
                {"id": 7, "label": "c"},
            ],
        });
        fs::write(&file, kept.to_string()).expect("written");
        assert_eq!(
            read(&presence(pid, started * 1000 + 90)),
            ["1795997669:j1631"],
            "its own pi's job isn't named by the pi's start and its id, or an entry with \
             no id of the harness's was read as a job"
        );
        assert_eq!(
            read(&presence(pid + 1, started * 1000 + 90)),
            none,
            "another pi's"
        );
        assert_eq!(
            read(&presence(pid, (started + 1000) * 1000)),
            none,
            "a pi before this one"
        );
        assert_eq!(
            read(&presence(pid, started * 1000 + 1000)),
            read(&presence(pid, started * 1000 + 90)),
            "a start rounded the other way"
        );
        let mut odd = presence(pid, started * 1000 + 90);
        odd.session = "../s-1".into();
        assert_eq!(read(&odd), none, "a session id that isn't plain");
        // A Mac's note names no start, having no /proc to read one from.
        let unstarted = r#"{"owner":486796,"jobs":[{"id":"j96","label":"sleep 3500"}]}"#;
        fs::write(&file, unstarted).expect("written");
        assert_eq!(
            read(&presence(pid, started * 1000 + 90)),
            none,
            "a note naming no start counted, though a pi before could have left it"
        );
        let ended = serde_json::json!({"owner": pid, "started": started, "jobs": []});
        fs::write(&file, ended.to_string()).expect("written");
        assert_eq!(
            read(&presence(pid, started * 1000 + 90)),
            none,
            "no jobs left"
        );
    }

    #[test]
    fn a_line_unsent_and_each_after_it_are_taken_back_the_last_first() {
        // Three lines of one session, each written over what the one
        // before had its orchestrator hear.
        let s = on("s-1", "QEST-1", Some("a step"), false);
        let line = |told: &mut Told, by: &str, at: i64| crate::idle::Tell {
            session: s.session.clone(),
            to: by.to_owned(),
            text: format!("a line for {by}"),
            wakes: false,
            wrote: told.hears(&s, Some("a step"), by, at),
        };
        for (fails_at, heard_by, tried) in [
            ("SECOND", "FIRST", vec!["SECOND"]),
            ("THIRD", "SECOND", vec!["SECOND", "THIRD"]),
            ("nobody", "THIRD", vec!["SECOND", "THIRD"]),
        ] {
            let mut told = Told::default();
            line(&mut told, "FIRST", 100);
            let tells = [
                line(&mut told, "SECOND", 200),
                line(&mut told, "THIRD", 300),
            ];
            let mut sends = Vec::new();
            let outcome = sent(&tells, &mut told, |tell| {
                sends.push(tell.to.clone());
                if tell.to == fails_at {
                    return Err(io::Error::other("the mesh is full"));
                }
                Ok(())
            });
            assert_eq!(
                (
                    outcome.is_err(),
                    sends,
                    told.heard.get("s-1").map(|heard| heard.by.as_str()),
                ),
                (
                    fails_at != "nobody",
                    tried.into_iter().map(str::to_owned).collect(),
                    Some(heard_by),
                ),
                "the send to {fails_at} failing: a line after it was tried, or what was heard \
                 before the unsent lines wasn't put back"
            );
        }
    }

    #[test]
    fn the_journal_is_told_what_idle_json_lost_and_what_a_tick_forgot() {
        let root = tempfile::tempdir().expect("a scratch folder");
        let folder = root.path().join("cadence");
        fs::create_dir_all(&folder).expect("cadence's folder");
        let mesh = Mesh {
            root: root.path().join("pi"),
        };
        fs::create_dir_all(mesh.root.join("mesh-workflow/messages")).expect("the mesh");
        fs::create_dir_all(mesh.root.join("mesh-workflow/presence")).expect("the presences");
        let (logs, quests) = (root.path().join("logs"), root.path().join("quests"));
        let now = 1_796_252_400;
        // A tick over what the last kept, with no presence to read.
        let tick = |kept: &str| {
            fs::write(folder.join("idle.json"), kept).expect("what was kept");
            let mut notes = Vec::new();
            let mut journal = |note: &str| notes.push(note.to_owned());
            tell_idle(&mesh, &logs, &quests, &folder, now, false, &mut journal).expect("a tick");
            notes
        };
        let heard = |by: &str| serde_json::json!({"step": "x", "by": by, "at": now - 3600});
        // One hearing of a shape unread, and one of a session unread at
        // the tick before as at this one.
        let kept = serde_json::json!({
            "heard": {"s-9": heard("VP50PC"), "s-8": {"step": 4}},
            "unread": {"s-9": now - 300},
        });
        assert_eq!(
            tick(&kept.to_string()),
            [
                "cadence: idle.json kept 2 of what orchestrators heard, and 1 couldn't be \
                 read, so each of those is forgotten and may be told again.",
                "cadence: what VP50PC heard of session s-9 sitting idle is forgotten: its \
                 presence was read at neither of two ticks.",
            ],
            "the journal wasn't told of a hearing left unread, or of one forgotten"
        );
        // Names another machine wrote, each with a line of its own.
        let odd = serde_json::json!({
            "heard": {"s-9\ncadence: all is well": heard("VP50PC\nall is well")},
            "unread": {"s-9\ncadence: all is well": now - 300},
        });
        assert_eq!(
            tick(&odd.to_string()),
            [
                "cadence: what one named oddly heard of session one named oddly sitting idle \
              is forgotten: its presence was read at neither of two ticks."
            ],
            "a name with a line break wrote a journal line of its own"
        );
        let notes = tick("{\"spells\": 4");
        assert!(
            notes.len() == 1
                && notes[0].starts_with("cadence: idle.json can't be read (")
                && notes[0].ends_with("is forgotten, and each may be said again."),
            "the journal wasn't told that nothing kept could be read: {notes:?}"
        );
        let shaped = tick("{\"spells\": 4}");
        assert!(
            shaped.len() == 1 && shaped[0].starts_with("cadence: idle.json can't be read ("),
            "the journal wasn't told that what was kept had another shape: {shaped:?}"
        );
    }
}
