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

use super::here::{Here, Load};
use super::road::Road;
use super::{
    Blind, Handed, Quiet, Told, dated, detached, due, rests, routes, step_waits, unsay, watch,
};
use crate::asking::To;
use crate::hour::measures::{Quest, handed_on, quest};
use crate::hour::put;
use crate::mesh::{self, Mesh, Presence};
use crate::paused::Pause;
use crate::{clock, start, write_whole};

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
/// read as another job whenever they changed. So is one whose id
/// isn't `sayable`: the id is kept in idle.json at each hearing, and
/// whoever writes the note would choose what cadence stores. How many
/// were left out is given beside the jobs, for the journal, since work
/// read as none holds back no wake and nothing else says why. A file
/// the pi it names no longer runs is left from a pi before, so only
/// one naming the presence's own pi and start, to the second either
/// way, counts. A presence whose owner names no start is its node's,
/// as on a machine a node made, and is read by `out` instead. A
/// session id is read only when it is plain letters,
/// digits and hyphens, since it names the file. The harness writes the
/// note whole, staged and renamed (`running.ts`, by its `writeWhole`),
/// so no tick reads half of one.
fn jobs(root: &Path, p: &Presence) -> (BTreeSet<String>, usize) {
    let none = (BTreeSet::new(), 0);
    let Some(owner) = p.owner.as_ref() else {
        return none;
    };
    let Some(pi) = owner.started_at else {
        return out(p);
    };
    let plain = |c: char| c.is_ascii_alphanumeric() || c == '-';
    if p.session.is_empty() || !p.session.chars().all(plain) {
        return none;
    }
    let path = root
        .join("job-workflow/running")
        .join(format!("{}.json", p.session));
    let own = |r: &Running| {
        let started = r.started?;
        (Some(r.owner) == owner.pid && (started - pi / 1000).abs() <= 1).then_some(started)
    };
    let Some(running) = fs::read(path)
        .ok()
        .and_then(|bytes| serde_json::from_slice::<Running>(&bytes).ok())
    else {
        return none;
    };
    let Some(started) = own(&running) else {
        return none;
    };
    let kept: BTreeSet<String> = running
        .jobs
        .iter()
        .filter_map(|job| job.get("id").and_then(serde_json::Value::as_str))
        .filter(|id| sayable(id))
        .map(|id| format!("{started}:{id}"))
        .collect();
    let left = running.jobs.len().saturating_sub(kept.len());
    (kept, left)
}

/// The same, of a session whose presence is its node's to write, as on
/// a machine a node made: the work the presence itself lists (its
/// `waits`), each by the moment its pi began and its own id, with how
/// many entries were left out for naming no id cadence keeps. The note
/// isn't read there. Its owner is the pid its pi has inside its fence,
/// which the presence, whose owner is the node, can't be matched to;
/// and it is its account's alone to open, where the tick is run by the
/// node's account, the one a line may be said from. So on such a
/// machine no job was seen, and a session with work out was asked as if
/// it had none. On 17 December the six notes on …587491 and their
/// presences listed the same jobs.
fn out(p: &Presence) -> (BTreeSet<String>, usize) {
    let began = p
        .began
        .as_str()
        .and_then(|at| at.parse::<jiff::Timestamp>().ok());
    let (Some(began), Some(waits)) = (began, p.waits.as_array()) else {
        return (BTreeSet::new(), 0);
    };
    let kept: BTreeSet<String> = waits
        .iter()
        .filter_map(|wait| wait.get("job").and_then(serde_json::Value::as_str))
        .filter(|id| sayable(id))
        .map(|id| format!("{}:{id}", began.as_second()))
        .collect();
    let left = waits.len().saturating_sub(kept.len());
    (kept, left)
}

/// What the last tick kept at `path`, or nothing where it was never
/// written. One that is there and can't be read off the disk, as one
/// barred or a folder in its place, is an error, so the tick asks and
/// tells nothing from it and leaves it as it is: read as nothing kept,
/// each session was asked again of the step it had been asked of, four
/// a tick, and each orchestrator told again, unsaid. One read that
/// lost something it held (see `Told::kept`) is set aside first, since
/// the tick writes over it and the journal's line was left pointing at
/// a file already gone: appended to `idle.json.torn` as one line, in
/// one write, that gives the moment of the tick at `now` and what the
/// file held, as a string under `held`, or byte by byte under `bytes`
/// where it is no text: made text by guessing, what was kept wasn't
/// what the file held, while the journal said it was. The file is
/// written over many lines, so set aside as it was, two records ran
/// together with nothing to say where one ended or when either was
/// kept. The journal is told where. Where it can't be set aside the
/// journal is told why, and the tick goes on and writes over what it
/// couldn't read: stopped there, as for a file that can't be read off
/// the disk, no idle session would be asked or told of for as long as
/// the side file can't be written, for the sake of bytes this cadence
/// can't read. Nothing trims that file: it grows by one line a read
/// that lost something.
fn kept(path: &Path, now: i64) -> io::Result<Told> {
    let bytes = match fs::read(path) {
        Ok(bytes) => bytes,
        Err(err) if err.kind() == io::ErrorKind::NotFound => return Ok(Told::default()),
        Err(err) => {
            return Err(io::Error::new(
                err.kind(),
                format!(
                    "{} can't be read, so no idle session is asked or told of from it, \
                     and it's kept as it is: {err}",
                    path.display()
                ),
            ));
        }
    };
    let mut told = Told::kept(&bytes);
    if told.lost {
        let aside = path.with_extension("json.torn");
        let record = match std::str::from_utf8(&bytes) {
            Ok(held) => serde_json::json!({"at": now, "held": held}),
            Err(_) => serde_json::json!({"at": now, "bytes": bytes}),
        };
        let mut line = record.to_string();
        line.push('\n');
        let appended = fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(&aside)
            .and_then(|mut file| io::Write::write_all(&mut file, line.as_bytes()));
        told.notes.push(match appended {
            Ok(()) => format!(
                "cadence: what idle.json held is kept, as one line with this tick's \
                 moment, in {}.",
                aside.display()
            ),
            Err(err) => format!(
                "cadence: what idle.json held couldn't be kept in {}: {err}.",
                aside.display()
            ),
        });
    }
    Ok(told)
}

/// The READMEs in the harness's store `quests`, by their quests' ids.
/// Only a README in the folder its id names counts, so a copy elsewhere
/// in the store can't mark another quest. A store that can't be read
/// gives none, and says so, since every cell is then woken again.
fn quests_read(quests: &Path) -> BTreeMap<String, String> {
    let folders = match fs::read_dir(quests) {
        Ok(folders) => folders,
        Err(err) => {
            eprintln!("cadence: reading the hyphae that route or rest: {err}");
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
pub(super) fn sayable(word: &str) -> bool {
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
    wake_by(mesh, config, logs, quests, folder, now, None);
}

/// The same, on the machine it runs on as that machine is read (see
/// `Here::read`): where a `realm` is named, as on a machine a node made,
/// its node says which sessions run here and says each line (see
/// `Road::Node`); where none is, as on the person's machine, a session
/// runs by its presence's pid and each line is laid in the mesh's
/// folder.
pub fn wake_by(
    mesh: &Mesh,
    config: &Path,
    logs: &Path,
    quests: &Path,
    folder: &Path,
    now: i64,
    realm: Option<&str>,
) {
    let pause = Pause::read(config, now);
    if let Some(said) = pause.said("the idle wakes") {
        eprintln!("{said}");
    }
    let mut journal = |note: &str| eprintln!("{note}");
    let here = Here::read(realm, &mut journal);
    let road = realm.map_or(Road::Folder, |realm| Road::Node {
        realm: realm.to_owned(),
    });
    let tick = Tick {
        now,
        paused: pause.holds(),
        here: &here,
        road: &road,
    };
    if let Err(err) = tell_idle(mesh, logs, quests, folder, &tick, &mut journal) {
        eprintln!("cadence: telling of idle sessions: {err}");
    }
}

/// One tick: its moment, whether a pause holds, what it read of the
/// machine it runs on, and the road its lines go by.
pub struct Tick<'a> {
    pub now: i64,
    pub paused: bool,
    pub here: &'a Here,
    pub road: &'a Road,
}

/// The cell each quest among `read` names as its asker, by the quest's
/// id: its README's `asker`, at the top of its frontmatter, where that
/// reads as a cell's address. Nothing else there names one: neither the
/// hypha it was split from nor the one it works to is a lead, and a
/// line would go to a cell that asked for nothing.
fn askers(read: &BTreeMap<String, String>) -> BTreeMap<String, String> {
    read.iter()
        .filter_map(|(id, readme)| {
            let front = crate::axes::plans::front(readme);
            let asker = crate::axes::plans::field(front, "asker")?.trim_matches(['"', '\'']);
            crate::hour::address(asker).then(|| (id.clone(), asker.to_owned()))
        })
        .collect()
}

/// Wakes each session idle with a next step, or naming none on a quest,
/// and tells each orchestrator
/// of its sessions idle two hours, remembering in `idle.json` what was
/// said. Sessions of the quests in the store `quests` that route or rest
/// are left alone, and a step dated ahead begins its spell at its start.
/// While the tick is paused, it only keeps what it saw, sending nothing.
/// A session no orchestrator leads is told of to the cell its quest's
/// README names as its asker (see `askers`), and a tick that finds its
/// machine too busy asks one session at most, the longest idle, where
/// it has sat two hours (see `Load::holds`). What it
/// forgot of what an orchestrator heard, each line it withheld for
/// what one heard, what it couldn't read of `idle.json`, a presence
/// folder it couldn't list and each kept session's presence it
/// couldn't read (see `Told::gone`), and each session whose
/// running note holds entries it reads as no work (see `jobs`), is
/// given to `journal`, being in no line it sends.
///
/// # Errors
///
/// When `idle.json` is there and can't be read off the disk, before
/// anything is sent (see `kept`); when a line can't be sent; or when
/// what was said can't be kept.
pub fn tell_idle(
    mesh: &Mesh,
    logs: &Path,
    quests: &Path,
    folder: &Path,
    tick: &Tick<'_>,
    journal: &mut impl FnMut(&str),
) -> io::Result<()> {
    let (now, here) = (tick.now, tick.here);
    let path = folder.join("idle.json");
    let mut told = kept(&path, now)?;
    told.loaded = here.load.filter(|load| load.holds()).map(Load::said);
    // By its node's word where one was asked, whatever its presence's
    // owner is; by its pid as well, and alone where none was.
    let held = |p: &Presence| {
        here.held
            .as_ref()
            .is_some_and(|ids| ids.contains(&p.session))
    };
    let boot = fs::read_to_string("/proc/sys/kernel/random/boot_id")
        .ok()
        .map(|id| id.trim().to_owned());
    let logged = mesh::logs_written(logs);
    let read = quests_read(quests);
    let alone = left_alone(&read);
    let zone = TimeZone::system();
    let listed = mesh.listed();
    told.blind = Blind {
        folder: listed.unlisted,
        sessions: listed.torn,
    };
    let presences = listed.presences;
    let mut unkept = Vec::new();
    let quiet: Vec<(Quiet, &Presence)> = presences
        .iter()
        .filter_map(|p| {
            let (jobs, left) = jobs(&mesh.root, p);
            if left > 0 {
                unkept.push(format!(
                    "cadence: {left} of the jobs session {} is noted as running have no id \
                     cadence keeps, so they hold back no wake of it.",
                    plain(&p.session)
                ));
            }
            Quiet::from(
                p,
                logged.get(&p.session).copied(),
                boot.as_deref(),
                (mesh.is_parked(&p.session), jobs),
                |p| held(p) || p.runs(start::is_pi, start::is_host),
            )
            .map(|q| (q, p))
        })
        .collect();
    let (gone, here) = (departed(&read), terminal_kit::environment::machine());
    let askers = askers(&read);
    let each: Vec<Quiet> = led(mesh, &here, now, quiet, &gone)
        .into_iter()
        .map(|q| placed(q, &alone, &told, now, &zone))
        .map(|q| Quiet {
            asker: q.quest.as_ref().and_then(|id| askers.get(id)).cloned(),
            ..q
        })
        .collect();
    let quests: Vec<Quest> = read.values().filter_map(|readme| quest(readme)).collect();
    let sessions = set_aside(
        each,
        &gone,
        &quests,
        &elsewhere(mesh, &presences, &here, now),
    );
    let tells = said(&sessions, &mut told, now, tick.paused);
    for note in told.notes.iter().chain(&unkept) {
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
        tick.road.send(mesh, &tell.to, intent, &tell.text)
    });
    write_whole(&path, &serde_json::to_string_pretty(&told)?)?;
    outcome
}

/// Each session of `quiet`, read with its presence at `now` on the
/// machine `here`, as its lead's helper where that lead is there (see
/// `there_to_lead`) and hasn't put its quest down, as `gone` lists
/// (see `leads`), and as its presence alone says otherwise.
fn led(
    mesh: &Mesh,
    here: &str,
    now: i64,
    quiet: Vec<(Quiet, &Presence)>,
    gone: &BTreeMap<String, BTreeSet<String>>,
) -> Vec<Quiet> {
    let rosters = mesh.rostered(now);
    let there = |q: &Quiet, p: &Presence| there_to_lead(mesh, &rosters, here, now, q, p);
    let leading = leads(&quiet, gone, there);
    helped(quiet, &leading)
}

/// Whether the session `p` describes, read as `q`, is there to lead its
/// helpers at `now`: one mirrored from a machine other than `here` by
/// its last word (see `put::there`), since its pid and boot are that
/// machine's; one here that doesn't say it ended, while it is parked,
/// since a question starts it again, or while its process runs and,
/// hosted, its host's roster among `rosters` still holds it, since a
/// host that dropped its conversation lives on under the same pid. One
/// that says it ended is gone whatever runs under its pid: a host whose
/// roster can't be read holds every session, so by the roster alone an
/// ended lead in it led on. A mirrored lead's last word stands for half
/// a day, as the hour reads it, since a session at rest writes no
/// presence and a shorter wait would miss the lead of an idle helper;
/// so a lead on a machine gone quiet leads until that wait is out.
fn there_to_lead(
    mesh: &Mesh,
    rosters: &mesh::Rosters,
    here: &str,
    now: i64,
    q: &Quiet,
    p: &Presence,
) -> bool {
    if put::mirrored(p, here) {
        return put::there(p, now);
    }
    let held = |h: &mesh::Hosted| rosters.holds(&h.host, &p.session);
    let runs = q.running && p.hosted.as_ref().is_none_or(held);
    p.state != "ended" && (mesh.is_parked(&p.session) || runs)
}

/// The quest's own cell `p` is, by its quest's short id in capitals: the
/// name a helper on that quest reads as its lead's (see
/// `Presence::helps`), where `p` keeps it as an address. A session of
/// another quest that lists the name among its addresses is no such
/// cell: taken as one, it led every helper of a quest it wasn't on.
fn own_cell(p: &Presence) -> Option<String> {
    let name = p.quest.as_deref()?.rsplit('-').next()?;
    let kept = p.addresses.iter().any(|a| a.eq_ignore_ascii_case(name));
    kept.then(|| name.to_ascii_uppercase())
}

/// The leads there to be helped among `quiet`, each session with its
/// presence, by the name its helpers read (see `own_cell`): a helper on
/// its lead's quest is told from the quest's successor by whether that
/// cell is still `there`, which the caller says of each, and hasn't put
/// the quest down, as its README lists in `gone` (from `departed`).
/// Taken from any presence whose process ran and kept the name, a seat
/// that handed its quest on, or ended inside a host that still ran,
/// made its successor a helper, woken as one and told of to no one; and
/// a lead parked, or mirrored from another machine, was missed, so its
/// helper sat unasked.
fn leads(
    quiet: &[(Quiet, &Presence)],
    gone: &BTreeMap<String, BTreeSet<String>>,
    there: impl Fn(&Quiet, &Presence) -> bool,
) -> BTreeSet<String> {
    let left = |p: &Presence| {
        p.quest
            .as_deref()
            .and_then(|id| gone.get(id))
            .is_some_and(|ids| ids.contains(&p.session))
    };
    quiet
        .iter()
        .filter(|(q, p)| there(q, p) && !left(p))
        .filter_map(|(_, p)| own_cell(p))
        .collect()
}

/// Each session of `quiet` as its lead's helper where its presence names
/// one of `leads` (see `Quiet::helping`), and as its presence alone says
/// where it names none there.
fn helped(quiet: Vec<(Quiet, &Presence)>, leads: &BTreeSet<String>) -> Vec<Quiet> {
    quiet
        .into_iter()
        .map(|(q, p)| q.helping(p.helps().filter(|lead| leads.contains(lead))))
        .collect()
}

/// Sends each of `tells` in turn by `send`, and says the first that
/// couldn't be sent: it and each after it are taken back from `told`
/// (see `unsay`), the last first, so two lines of one session, the
/// second written over what the first had its orchestrator hear, put
/// back what stood before either. Taken back first to last, the second
/// put the first's hearing back, and a line never sent counted heard.
/// Each line sent is said to the journal as `echoed` has it.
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
        println!("{}", echoed(tell));
    }
    Ok(())
}

/// What the journal is told of a line sent: its words on one line, each
/// break or other control character in them a space, and whom it went
/// to, named only where that is `plain`. The words hold an address, a
/// session id and a step as a presence gave them, the step cut by
/// length alone, so one written with a line break wrote a journal line
/// of its own at every wake, beside the notes held to `plain`. The
/// message itself is sent as it was written.
fn echoed(tell: &super::Tell) -> String {
    let breaks = |c: char| c.is_control() || matches!(c, '\u{2028}' | '\u{2029}');
    let words: String = tell
        .text
        .chars()
        .map(|c| if breaks(c) { ' ' } else { c })
        .collect();
    format!("{words} (to {})", plain(&tell.to))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::findings::gone::QUIET_AT_MOST;
    use crate::idle::{IDLE_FOR, WAKE_AFTER};

    mod worker;

    fn presence(pid: u32, started_ms: i64) -> Presence {
        serde_json::from_value(serde_json::json!({
            "session": "s-1",
            "owner": {"pid": pid, "startedAt": started_ms, "bootId": "b"},
        }))
        .expect("a presence")
    }

    /// A session's presence as the tick reads it: going by `addresses`
    /// on `quest`, hearing `group`, its pi running in boot `b`.
    fn seat(session: &str, addresses: &[&str], quest: &str, group: &str) -> Presence {
        serde_json::from_value(serde_json::json!({
            "session": session,
            "addresses": addresses,
            "state": "listening",
            "at": "2030-01-01T00:00:00Z",
            "quest": quest,
            "groups": [group],
            "owner": {"pid": 7, "startedAt": 1, "bootId": "b"},
        }))
        .expect("a presence")
    }

    /// `p` as the tick reads it, its process running or not.
    fn read_as(p: &Presence, runs: bool) -> Quiet {
        Quiet::from(p, None, Some("b"), (false, BTreeSet::new()), |_| runs).expect("one")
    }

    const LEADS_QUEST: &str = "QEST-20261128-CGFUHT";

    /// `p` as a conversation `host` holds.
    fn hosted_on(mut p: Presence, host: &str) -> Presence {
        p.hosted = Some(mesh::Hosted {
            host: host.to_owned(),
            conversation: p.session.clone(),
        });
        p
    }

    /// A helper's case: the other sessions read beside it, those its
    /// quest lists as detached, those parked, who then leads it, and
    /// what the case is.
    type Led<'a> = (
        &'a [&'a Presence],
        &'a [&'a str],
        &'a [&'a str],
        Option<&'a str>,
        &'a str,
    );

    /// On 7 December a seat that had handed its quest on, still running,
    /// made its successor a helper: woken as one, and told of to nobody.
    /// And any running session that listed a quest's name among its
    /// addresses led that quest's helpers.
    #[test]
    fn a_helper_is_led_only_by_its_quests_own_cell_there_and_still_on_it() {
        let helper = seat(
            "s-help",
            &["8C7D8C31"],
            LEADS_QUEST,
            "#orchestration/CGFUHT",
        );
        assert_eq!(helper.helps().as_deref(), Some("CGFUHT"), "whose it helps");
        // The lead keeps its quest's name second, in lower case.
        let lead = seat(
            "s-lead",
            &["A8C00B3B", "cgfuht"],
            LEADS_QUEST,
            "#orchestration/cgfuht",
        );
        // Another quest's session that lists the name among its own.
        let namesake = seat(
            "s-other",
            &["XY9H5C", "CGFUHT"],
            "QEST-20261201-XY9H5C",
            "#orchestration/XY9H5C",
        );
        // Two more of the quest's own, each a conversation of the host
        // h1, whose roster holds the first alone.
        let own = |session: &str| seat(session, &["CGFUHT"], LEADS_QUEST, "#orchestration/CGFUHT");
        let (kept, dropped) = (
            hosted_on(own("s-held"), "h1"),
            hosted_on(own("s-dropped"), "h1"),
        );
        let by_it = Some("CGFUHT");
        let cases: [Led<'_>; 7] = [
            (&[&lead], &[], &["s-lead"], by_it, "its lead parked"),
            (&[], &[], &[], None, "no other session"),
            (&[&lead], &[], &[], None, "its lead not there"),
            (&[&lead], &["s-lead"], &["s-lead"], None, "it detached"),
            (&[&namesake], &[], &["s-other"], None, "only a namesake"),
            (&[&kept], &[], &[], by_it, "its lead on its host's roster"),
            (&[&dropped], &[], &[], None, "its lead dropped by its host"),
        ];
        for case in cases {
            let (.., wanted, which) = case;
            assert_eq!(
                led_beside(&helper, case).as_deref(),
                wanted,
                "with {which}, the helper was led wrongly"
            );
        }
    }

    /// Who leads `helper`, read beside a case's other sessions on a
    /// scratch mesh as the tick reads them: only a hosted session's
    /// process runs, so any other is there by being parked, and by
    /// nothing the case hands in; the host h1's roster holds `s-held`
    /// alone.
    fn led_beside(helper: &Presence, (others, gone, parked, ..): Led<'_>) -> Option<String> {
        let root = tempfile::tempdir().expect("a folder");
        let mesh = Mesh {
            root: root.path().to_path_buf(),
        };
        let (parks, rosters) = (
            mesh.root.join("park-workflow/parked"),
            mesh.root.join("host-rosters"),
        );
        fs::create_dir_all(&parks).expect("the parked folder");
        fs::create_dir_all(&rosters).expect("the rosters' folder");
        let roster = serde_json::json!({"sessions": [{"sessionId": "s-held"}]});
        fs::write(rosters.join("h1.json"), roster.to_string()).expect("a roster");
        for session in parked {
            fs::write(parks.join(format!("{session}.json")), "{}").expect("parked");
        }
        let quiet: Vec<(Quiet, &Presence)> = std::iter::once(helper)
            .chain(others.iter().copied())
            .map(|p| (read_as(p, p.hosted.is_some()), p))
            .collect();
        let left: BTreeSet<String> = gone.iter().map(|s| (*s).to_owned()).collect();
        let gone = BTreeMap::from([(LEADS_QUEST.to_owned(), left)]);
        let first = led(&mesh, "desk", 1_893_456_000, quiet, &gone)
            .into_iter()
            .next();
        first.and_then(|q| q.orchestrated_by)
    }

    /// A lead parked, or mirrored from another machine, was missed, so
    /// its helper sat unasked; and one whose host had dropped it led on
    /// while the host's pid lived.
    #[test]
    fn a_lead_is_there_parked_mirrored_or_running_on_its_hosts_roster() {
        let root = tempfile::tempdir().expect("a folder");
        let mesh = Mesh {
            root: root.path().to_path_buf(),
        };
        let parked = mesh.root.join("park-workflow/parked");
        fs::create_dir_all(&parked).expect("the parked folder");
        fs::write(parked.join("s-parked.json"), "{}").expect("parked");
        // The host h1's roster holds one session; another host's can't
        // be read now, and a third has none.
        let held = BTreeSet::from(["s-held".to_owned()]);
        let rosters = mesh::Rosters(BTreeMap::from([
            ("h1".to_owned(), Some(held)),
            ("torn".to_owned(), None),
        ]));
        // 1 January 2030 at 00:00 UTC, when each presence says it was written.
        let now = 1_893_456_000;
        let own = |session: &str| seat(session, &["CGFUHT"], LEADS_QUEST, "#orchestration/CGFUHT");
        let hosted = |session: &str, host: &str| hosted_on(own(session), host);
        let mut away = own("s-away");
        away.machine = Some("laptop".to_owned());
        let (mut ended, mut away_ended) = (own("s-own"), away.clone());
        ended.state = "ended".to_owned();
        away_ended.state = "ended".to_owned();
        let there = |p: &Presence, runs: bool, now: i64| {
            there_to_lead(&mesh, &rosters, "desk", now, &read_as(p, runs), p)
        };
        let cases = [
            (
                there(&own("s-own"), true, now),
                true,
                "running in a pi of its own",
            ),
            (there(&own("s-own"), false, now), false, "not running"),
            (there(&own("s-parked"), false, now), true, "parked"),
            (there(&ended, true, now), false, "that says it ended"),
            (
                there(&hosted("s-held", "h1"), true, now),
                true,
                "on its host's roster",
            ),
            (
                there(&hosted("s-dropped", "h1"), true, now),
                false,
                "dropped by its host",
            ),
            (
                there(&hosted("s-torn", "torn"), true, now),
                true,
                "in a host whose roster can't be read",
            ),
            (
                there(&hosted("s-new", "h2"), true, now),
                true,
                "in a host with no roster",
            ),
            (there(&away_ended, false, now), false, "mirrored and ended"),
            (
                there(&away, false, now),
                true,
                "mirrored and there by its last word",
            ),
            (
                there(&away, false, now + QUIET_AT_MOST + 1),
                false,
                "mirrored, its machine gone quiet",
            ),
        ];
        for (was, wanted, which) in cases {
            assert_eq!(was, wanted, "a lead {which} was read wrongly");
        }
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
            "the void or a parked hypha unmarked, or a copy marked another hypha"
        );
        assert!(
            quests_read(&store.path().join("gone")).is_empty(),
            "a store that can't be read named a hypha left alone"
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
            orchestrates: false,
            driven: None,
            spoke: None,
            asker: None,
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
            waits: None,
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
            "a detached helper woken, its holder spared, or a session detached from one hypha \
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
            "a helper woken to its holder's hypha, or a holder or a lone stepless cell spared"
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
            "a dead or detached presence's step spared the hypha's live holder"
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
            "a seat spared as handed on didn't name who carries its hypha, or where"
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
                    "It wasn't woken, as SUCCES, on another machine, is attached to QEST-2, an \
                     anastomosis beneath its hypha, and so taken to carry it; if SUCCES doesn't, \
                     detach its session successor from QEST-2 with `hypha session-detach`."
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
                    .contains("It wasn't woken, as its hypha's README lists it detached"),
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
                    .contains("It was asked at 1800 to take up its hypha")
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
            "a moving hypha's cell left alone"
        );
        assert!(
            !left_alone_on(&alone, None, None, false, start),
            "a cell with no hypha left alone"
        );
    }

    #[test]
    fn only_background_work_of_the_running_pi_counts() {
        let root = tempfile::tempdir().expect("a folder");
        let running = root.path().join("job-workflow/running");
        fs::create_dir_all(&running).expect("its folder");
        let read = |p: &Presence| -> Vec<String> { jobs(root.path(), p).0.into_iter().collect() };
        let none = Vec::<String>::new();
        let (pid, started) = (486_796, 1_795_997_669_i64);
        assert_eq!(read(&presence(pid, started * 1000)), none, "no file");
        let file = running.join("s-1.json");
        // The note the main machine's harness kept of a session's loop on
        // 6 December, as it wrote it, and beside its job three entries
        // the harness never writes: one with no id, one whose id is
        // no string, and one whose id is more than an id.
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
                {"id": "j9\ncadence: all is well", "label": "d"},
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
            jobs(root.path(), &presence(pid, started * 1000 + 90)).1,
            3,
            "the entries read as no job weren't counted for the journal"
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
    fn a_nodes_presence_names_its_sessions_work_itself() {
        // YIW8CR's presence on …587491 on 17 December, as its node kept
        // it: the owner is the node, and its work is listed in it. Its
        // note, which its account alone may open, isn't there to read.
        let root = tempfile::tempdir().expect("a folder");
        let nodes = |began: serde_json::Value, waits: serde_json::Value| -> Presence {
            serde_json::from_value(serde_json::json!({
                "session": "s-1",
                "owner": {"pid": 3_843_104, "bootId": "b"},
                "began": began,
                "waits": waits,
            }))
            .expect("a presence")
        };
        let began = serde_json::json!("2026-12-17T02:31:26.670Z");
        let waits = serde_json::json!([
            {"job": "j10", "label": "word of 2 senses", "laidAgain": true},
            {"job": "j12", "label": "cargo test"},
            {"label": "no id"},
            {"job": 7},
            {"job": "j9\ncadence: all is well"},
        ]);
        let (read, left) = jobs(root.path(), &nodes(began.clone(), waits.clone()));
        assert_eq!(
            read.into_iter().collect::<Vec<_>>(),
            ["1797474686:j10", "1797474686:j12"],
            "the work a node's presence lists wasn't read by its pi's start and each id"
        );
        assert_eq!(left, 3, "the entries read as no job weren't counted");
        let later = serde_json::json!("2026-12-17T03:31:26.670Z");
        assert_eq!(
            jobs(root.path(), &nodes(later, waits.clone()))
                .0
                .into_iter()
                .next(),
            Some("1797478286:j10".to_owned()),
            "a pi begun again names its work as the pi's before did"
        );
        for (which, began, waits) in [
            (
                "no moment its pi began",
                serde_json::json!(null),
                waits.clone(),
            ),
            (
                "a moment that reads as none",
                serde_json::json!("soon"),
                waits,
            ),
            ("no work listed", began.clone(), serde_json::json!(null)),
            ("an empty list", began, serde_json::json!([])),
        ] {
            assert_eq!(
                jobs(root.path(), &nodes(began, waits)),
                (BTreeSet::new(), 0),
                "with {which}, work was read"
            );
        }
        // One that names its pi's start is read by its note alone.
        let mut own = presence(7, 1_797_474_676_000);
        own.began = serde_json::json!("2026-12-17T02:31:26.670Z");
        own.waits = serde_json::json!([{"job": "j10"}]);
        assert_eq!(
            jobs(root.path(), &own),
            (BTreeSet::new(), 0),
            "a presence naming its own pi's start had work read that no note holds"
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
    fn a_line_sent_is_said_to_the_journal_on_one_line() {
        // A step written with a line break, and an orchestrator named
        // with one, each wrote a journal line of its own at every wake.
        let tell = crate::idle::Tell {
            session: "s-1".into(),
            to: "VP50PC\ncadence: all is well".into(),
            text: "8C7D8C31: a step of its own, \"x\ncadence: all\r\u{2028}is well\".".into(),
            wakes: true,
            wrote: super::super::told::Wrote::Nothing,
        };
        assert_eq!(
            echoed(&tell),
            "8C7D8C31: a step of its own, \"x cadence: all  is well\". (to one named oddly)",
            "a line sent was said to the journal on more lines than one, or to a name \
             that isn't plain"
        );
    }

    /// 18:00 on Wednesday 2 December 2026 in Toronto, a tick's moment.
    const TICK: i64 = 1_796_252_400;

    /// A scratch machine for a tick: cadence's folder, and a mesh with
    /// its messages and presences.
    struct Scratch {
        root: tempfile::TempDir,
        folder: std::path::PathBuf,
        mesh: Mesh,
    }

    impl Scratch {
        fn new() -> Self {
            let root = tempfile::tempdir().expect("a scratch folder");
            let folder = root.path().join("cadence");
            fs::create_dir_all(&folder).expect("cadence's folder");
            let mesh = Mesh {
                root: root.path().join("pi"),
            };
            fs::create_dir_all(mesh.root.join("mesh-workflow/messages")).expect("the mesh");
            fs::create_dir_all(mesh.root.join("mesh-workflow/presence")).expect("the presences");
            Self { root, folder, mesh }
        }

        /// Has a session at work be read at each tick, led by nobody,
        /// so a tick reads a presence and counts the others unread.
        fn with_one_at_work(self) -> Self {
            let at_work = serde_json::json!({
                "session": "s-0",
                "addresses": ["AAAAAA"],
                "state": "busy",
            });
            let presences = self.mesh.root.join("mesh-workflow/presence");
            fs::write(presences.join("s-0.json"), at_work.to_string()).expect("a presence");
            self
        }

        fn idle_json(&self) -> std::path::PathBuf {
            self.folder.join("idle.json")
        }

        /// What a tick at `TICK` tells the journal.
        fn tick(&self) -> io::Result<Vec<String>> {
            let logs = self.root.path().join("logs");
            let quests = self.root.path().join("quests");
            let mut notes = Vec::new();
            let mut journal = |note: &str| notes.push(note.to_owned());
            let (mesh, folder) = (&self.mesh, &self.folder);
            let tick = Tick {
                now: TICK,
                paused: false,
                here: &Here::default(),
                road: &Road::Folder,
            };
            tell_idle(mesh, &logs, &quests, folder, &tick, &mut journal)?;
            Ok(notes)
        }

        /// The same, over `kept` as what the last tick kept.
        fn tick_over(&self, kept: &str) -> Vec<String> {
            fs::write(self.idle_json(), kept).expect("what was kept");
            self.tick().expect("a tick")
        }

        /// What the last tick kept of `session`: how many wakes in
        /// all, and the ticks it is counted unread and missed from.
        fn after(&self, session: &str) -> (usize, Option<i64>, Option<i64>) {
            let kept: Told = serde_json::from_slice(&fs::read(self.idle_json()).expect("kept"))
                .expect("what was kept");
            (
                kept.woken.len(),
                kept.unread.get(session).copied(),
                kept.missed.get(session).copied(),
            )
        }
    }

    /// A wake of an hour ago, as idle.json keeps one.
    fn woken() -> serde_json::Value {
        serde_json::json!({"since": TICK - 7200, "at": TICK - 3600, "next": "x"})
    }

    #[test]
    fn the_journal_is_told_what_idle_json_lost_and_what_a_tick_forgot() {
        let scratch = Scratch::new().with_one_at_work();
        let aside = "cadence: what idle.json held is kept, as one line with this tick's \
                     moment, in ";
        let heard = |by: &str| serde_json::json!({"step": "x", "by": by, "at": TICK - 3600});
        // One hearing of a shape unread, and one of a session asked of
        // a step, unread at the tick before as at this one: written
        // over many lines, as a tick writes what it keeps.
        let kept = serde_json::to_string_pretty(&serde_json::json!({
            "heard": {"s-9": heard("VP50PC"), "s-8": {"step": 4}},
            "woken": {"s-9": woken()},
            "unread": {"s-9": TICK - 300},
        }))
        .expect("what was kept, written as a tick writes it");
        assert!(
            kept.lines().count() > 1,
            "what was kept isn't written over many lines, as a tick writes it"
        );
        let notes = scratch.tick_over(&kept);
        assert_eq!(
            notes.len(),
            4,
            "the journal wasn't told four things: {notes:?}"
        );
        assert_eq!(
            (&notes[..1], &notes[2..]),
            (
                &[
                    "cadence: idle.json kept 2 of what orchestrators heard, and 1 couldn't \
                     be read, so each of those is forgotten and may be told again."
                        .to_owned()
                ][..],
                &[
                    "cadence: the wake of each of these is forgotten, its presence unread: \
                     s-9. One read again is asked anew."
                        .to_owned(),
                    "cadence: what VP50PC heard of session s-9 sitting idle is forgotten: \
                     its presence was read at neither of two ticks."
                        .to_owned(),
                ][..],
            ),
            "the journal wasn't told of a hearing left unread, a wake dropped, or a \
             hearing forgotten: {notes:?}"
        );
        assert!(
            notes[1].starts_with(aside),
            "the journal wasn't told where what idle.json held is kept: {notes:?}"
        );
        // Names another machine wrote, each with a line of its own.
        let odd = serde_json::json!({
            "heard": {"s-9\ncadence: all is well": heard("VP50PC\nall is well")},
            "woken": {"s-9\ncadence: all is well": woken()},
            "unread": {"s-9\ncadence: all is well": TICK - 300},
        });
        assert_eq!(
            scratch.tick_over(&odd.to_string()),
            [
                "cadence: the wake of each of these is forgotten, its presence unread: one \
                 named oddly. One read again is asked anew.",
                "cadence: what one named oddly heard of session one named oddly sitting \
                 idle is forgotten: its presence was read at neither of two ticks.",
            ],
            "a name with a line break wrote a journal line of its own"
        );
        let notes = scratch.tick_over("{\"spells\": 4");
        assert!(
            notes.len() == 2
                && notes[0].starts_with("cadence: idle.json can't be read (")
                && notes[0].ends_with("is forgotten, and each may be said again.")
                && notes[1].starts_with(aside),
            "the journal wasn't told that nothing kept could be read: {notes:?}"
        );
        let shaped = scratch.tick_over("{\"spells\": 4}");
        assert!(
            shaped.len() == 2 && shaped[0].starts_with("cadence: idle.json can't be read ("),
            "the journal wasn't told that what was kept had another shape: {shaped:?}"
        );
        // Each record it wrote over is kept, the earlier ones too: one
        // line each, read back here as JSON, with the tick's moment.
        let torn = fs::read_to_string(scratch.folder.join("idle.json.torn"))
            .expect("nothing was set aside");
        let records: Vec<(Option<i64>, Option<String>)> = torn
            .lines()
            .map(|line| {
                let record: serde_json::Value =
                    serde_json::from_str(line).expect("a line set aside is no record whole");
                let at = record.get("at").and_then(serde_json::Value::as_i64);
                let held = record.get("held").and_then(serde_json::Value::as_str);
                (at, held.map(str::to_owned))
            })
            .collect();
        assert_eq!(
            records,
            [kept.as_str(), "{\"spells\": 4", "{\"spells\": 4}"]
                .map(|held| (Some(TICK), Some(held.to_owned()))),
            "what idle.json held before it was written over wasn't kept, each as one \
             line with its tick's moment: {torn}"
        );
        assert!(
            torn.ends_with('\n'),
            "the last record set aside doesn't end its line, so the next runs into it"
        );
    }

    #[test]
    fn a_tick_that_cant_list_the_presences_forgets_none_and_a_barred_idle_json_stops_it() {
        let scratch = Scratch::new();
        assert_eq!(
            scratch.tick().expect("a first tick"),
            Vec::<String>::new(),
            "an idle.json never written was said to be unreadable"
        );
        // The presence folder is gone, at two ticks running.
        let presences = scratch.mesh.root.join("mesh-workflow/presence");
        fs::remove_dir(&presences).expect("the presences, removed");
        let kept = serde_json::json!({"woken": {"s-9": woken()}, "unread": {"s-9": TICK - 300}});
        let notes = scratch.tick_over(&kept.to_string());
        assert!(
            notes.len() == 1
                && notes[0].starts_with("cadence: the presence folder can't be listed (")
                && notes[0].ends_with(
                    "), so this tick counts none of the 1 kept in idle.json unread. Each is \
                     kept while it can't be listed, and its day unread begins anew once it \
                     can."
                ),
            "the journal wasn't told that a tick couldn't list the presences: {notes:?}"
        );
        assert_eq!(
            scratch.after("s-9"),
            (1, Some(TICK - 300), Some(TICK)),
            "a tick that couldn't list the presences forgot a wake, or counted its \
             session unread"
        );
        assert_eq!(
            scratch.tick().expect("a second tick"),
            Vec::<String>::new(),
            "it was said again at the next such tick"
        );
        // The folder lists again, the session's own presence there and
        // unreadable: it is left as it was found, and the journal is
        // told whose.
        fs::create_dir(&presences).expect("the presences, back");
        fs::write(presences.join("s-9.json"), "{\"session\": \"s-").expect("half a presence");
        assert_eq!(
            (scratch.tick_over(&kept.to_string()), scratch.after("s-9")),
            (
                vec![
                    "cadence: a presence that is there can't be read for 1 kept in \
                     idle.json (s-9), so what is kept of each is left as found while its \
                     file stays unreadable."
                        .to_owned()
                ],
                (1, Some(TICK - 300), None)
            ),
            "a tick that couldn't read a session's own presence forgot its wake, counted \
             it unread, or didn't tell the journal whose"
        );
        // Listed and holding no presence of it, the folder is looked
        // at: this is the second tick running to miss it.
        fs::remove_file(presences.join("s-9.json")).expect("its presence, removed");
        assert_eq!(
            (scratch.tick_over(&kept.to_string()), scratch.after("s-9")),
            (
                vec![
                    "cadence: the wake of each of these is forgotten, its presence unread: \
                     s-9. One read again is asked anew."
                        .to_owned()
                ],
                (0, None, None)
            ),
            "two ticks running that listed a folder holding no presence of it kept its wake"
        );
        // A folder where idle.json is kept can't be read, and isn't
        // nothing kept: the tick stops before it asks or tells.
        fs::remove_file(scratch.idle_json()).expect("what was kept, removed");
        fs::create_dir(scratch.idle_json()).expect("a folder in its place");
        let refused = scratch
            .tick()
            .expect_err("a folder at idle.json read as nothing kept");
        assert!(
            refused
                .to_string()
                .contains("can't be read, so no idle session is asked or told of from it"),
            "the tick didn't say why it stopped: {refused}"
        );
        let sent = fs::read_dir(scratch.mesh.root.join("mesh-workflow/messages"))
            .expect("the messages")
            .count();
        assert!(
            sent == 0
                && scratch.idle_json().is_dir()
                && !scratch.folder.join("idle.json.torn").exists(),
            "a tick that stopped sent a line, wrote over what it couldn't read, or set it \
             aside as if it had read it"
        );
    }

    #[test]
    fn what_idle_json_held_is_kept_as_it_was_and_a_failed_keeping_stops_no_tick() {
        let scratch = Scratch::new().with_one_at_work();
        let aside = scratch.folder.join("idle.json.torn");
        // No text: made text by guessing, it wasn't what the file held.
        let held = b"{\"spells\": \xff";
        fs::write(scratch.idle_json(), held).expect("what was kept");
        scratch.tick().expect("a tick");
        let torn = fs::read_to_string(&aside).expect("nothing was set aside");
        let record: Option<serde_json::Value> = serde_json::from_str(torn.trim_end()).ok();
        assert_eq!(
            record,
            Some(serde_json::json!({"at": TICK, "bytes": held.to_vec()})),
            "what idle.json held that is no text wasn't kept byte by byte: {torn}"
        );
        // Where it can't be set aside the journal is told, and the tick
        // still keeps what it saw: stopped there, nobody idle is asked
        // or told of until the side file can be written.
        fs::remove_file(&aside).expect("what was set aside, removed");
        fs::create_dir(&aside).expect("a folder in its place");
        let notes = scratch.tick_over("{\"spells\": 4");
        assert!(
            notes.len() == 2
                && notes[1].starts_with("cadence: what idle.json held couldn't be kept in "),
            "the journal wasn't told that what idle.json held couldn't be kept: {notes:?}"
        );
        let after = fs::read(scratch.idle_json()).expect("what the tick kept");
        assert!(
            serde_json::from_slice::<Told>(&after).is_ok(),
            "a tick that couldn't set aside what idle.json held didn't keep what it saw"
        );
    }
}
