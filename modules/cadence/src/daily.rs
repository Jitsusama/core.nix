//! `cadence day`: reads the day just ended from the machine's records,
//! keeps it as `day/<date>.json` beside the days before, holds it against
//! them, and writes the note to `day/<date>.txt`, sending it whole into no
//! session: the orchestrator is sent only the lines its own to act on.
//! Each finding goes into the ledger (findings.rs), and each owner is
//! told of its new ones; what an owner answered a line of the days
//! before is taken as its word of the fix (findings/replied.rs).
//! A program does it, not a session, so the loop costs no model turns.
//! Long because the day's run and the rerun's hours since, which decide
//! together what the ledger takes, are read and tested as one.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::fs;
use std::io;
use std::os::unix::fs::MetadataExt;
use std::path::{Path, PathBuf};

use jiff::Timestamp;
use jiff::tz::TimeZone;

use crate::builders;
use crate::day::{self, Day, passed, phases};
use crate::findings;
use crate::findings::order::{self, Rank};
use crate::findings::{gone, hubs, replied, seats, withdrawn};
use crate::gate;
use crate::health;
use crate::holders::{self, HeldBy};
use crate::hour::measures;
use crate::hour::measures::cited::agent_folder;
use crate::judge;
use crate::machine;
use crate::mesh::{self, Mesh};
use crate::speed;
use crate::{DAY, command, message, write_whole};

/// Whom the day is told to: the orchestrator its note, each owner its
/// findings by the prefix of their keys, and the watcher what no owner has.
/// None of them given, as when Joel types it, the note is only printed.
/// What no hub takes is said highest in Joel's `order` first.
#[derive(Default)]
pub struct Told {
    pub orchestrator: Option<String>,
    pub watcher: Option<String>,
    pub owners: BTreeMap<String, String>,
    pub order: Vec<Rank>,
}

/// Reads, keeps and judges the day that ends at `now`, brings the ledger
/// up to it, and tells each of `told` its part.
pub fn run(folder: &Path, state_home: &Path, told: &Told, now: i64) -> io::Result<()> {
    let days = folder.join("day");
    fs::create_dir_all(&days)?;
    let mesh = Mesh {
        root: state_home.join("pi/agentic-harness.pi"),
    };
    let known = mesh.known();
    let held = |unit: &str| holders::held(unit, &told.owners, &known);
    let today = read(state_home, now - DAY, now, &held);
    let before = kept(&days, now);
    let mut judged = judge::judge(&today, &before);
    let host = terminal_kit::environment::machine();
    on_machine(&mut judged.worse, &host, today.to);
    let kept_at = folder.join(findings::KEPT);
    // The hours since each last read are read before the ledger is held,
    // so a slow journal holds back only the day, never the hour or an
    // owner's `cadence owe` (#6959's round, F178). A last read the ledger
    // no longer holds once it's held has no hours read, so its finding is
    // found.
    let peeked = findings::peek(&kept_at).unwrap_or_else(|err| {
        eprintln!(
            "cadence: the ledger couldn't be read ahead of its lock, so the hours since a \
             last read go unread; if it reads once locked, a unit's failure or a crash \
             read again within half a day of the read that last found it is found anew \
             even if it didn't happen again, forgetting any fix said for it: {err}"
        );
        Vec::new()
    });
    let mut ahead: BTreeMap<i64, Day> = last_reads(&judged.worse, &peeked, now)
        .into_iter()
        .map(|from| (from, found_again(from, now, &held)))
        .collect();
    // The days that last found an open failure are read again ahead of
    // the lock too, to close the lines filed for runs the day now leaves
    // out.
    let left = left_out(&peeked, &known, now, &held);
    // The day's lines and the replies to them are read ahead of the lock
    // as well, by who may answer the findings the ledger held open then;
    // one opened since was told in no line yet.
    let (lines, replies) = answered(&mesh, &peeked, now);
    // What the session logs hold is read ahead of the lock too: a log
    // with no work near its end is read far back, which shouldn't hold
    // back the hour. A typed run tells nobody, so it marks nobody told
    // or late, and reads no log.
    let sending = told.orchestrator.is_some();
    let logs = if sending {
        logs_read(afresh())
    } else {
        Logs::default()
    };
    // Which pi hosts resume is asked of systemd last before the lock
    // and never under it, as the hour asks, since an owner's `cadence
    // owe` waits on the lock and a busy user manager answers slowly
    // (#7315's round, F84). A host that begins to restart while the day
    // waits on the lock is missed, for as long as that wait.
    let resuming = resuming_here(afresh());
    let _held = findings::lock(&kept_at)?;
    let mut ledger = findings::read(&kept_at)?;
    close_left_out(&mut ledger, &left);
    // Heard before the ledger takes the day, so a finding the day finds
    // again forgets a fix said before it, as it does one said by command.
    let unheard = hear(&mut ledger, &lines, &replies, now);
    // The note and the day's record keep every finding found; only the
    // ledger's lines are held to the hours since (#6959's sixth round,
    // F137).
    let refreshed = to_file(&judged.worse, &mut ledger, now, |from| {
        ahead.remove(&from).unwrap_or_default()
    });
    // An owner with no session to answer leaves its findings with the
    // watcher, and the orchestrator hears which flags to change.
    let boot = fs::read_to_string("/proc/sys/kernel/random/boot_id")
        .map(|b| b.trim().to_owned())
        .unwrap_or_default();
    // Read at the time it is, not when the day began: a roster a host
    // rewrote during the day's slow reads would read as written ahead
    // of the clock, and one torn then as no roster at all.
    let rosters = mesh.rostered(afresh());
    let by_pid = |p: &mesh::Presence| {
        mesh::running(p, &boot, &rosters, |pid| {
            Path::new(&format!("/proc/{pid}")).exists()
        })
    };
    // While a pi host here resumes, the sessions its roster holds are
    // taken as running, for the owners gone as for who is on what, so a
    // day caught up at boot names none of them gone.
    let running = |p: &mesh::Presence| seats::runs(p, &host, &resuming, &rosters, &by_pid);
    // Judged at the time the presences are read, after the day's slow
    // reads, so one a session rewrote meanwhile isn't read as ahead of
    // the clock and its owner gone.
    let gone = gone::owners(&told.owners, &ledger, &mesh.all(), running, afresh());
    let flagged = gone::to_flag(&told.owners, &ledger, &gone);
    gone::update_without(&mut ledger, &today, &refreshed, &told.owners, &known, &gone);
    let (late, put, unread) = if sending {
        put_late(&mesh, &mut ledger, state_home, told, running, &logs, now)
    } else {
        (Vec::new(), Vec::new(), None)
    };
    let asks = if sending {
        findings::tell(&mut ledger, &today.date, told.watcher.as_deref())
    } else {
        Vec::new()
    };
    let taken_back = withdrawn::noted(&mut ledger, &today.date, sending);
    findings::keep(&kept_at, &ledger)?;
    // Kept after the ledger, so a need is never kept for a put the ledger
    // lost; one that can't be kept is said, and the day goes on, since
    // its holder is told it with the day's findings all the same. Its
    // cells are the sessions there now: every address ever known would
    // count a cell of two addresses twice, and one long gone.
    let live = mesh.living(running);
    let needs = hubs::needs(&put, crate::FROM, now * 1000, live);
    if let Err(error) = hubs::keep(&mesh.root, &needs) {
        eprintln!("cadence day: the needs for late findings put to hubs weren't kept: {error}");
    }
    let mut note = judge::note(&today, &judged, before.len(), &late);
    let flags = gone::flags(&told.owners, &flagged, told.watcher.as_deref());
    let beside = beside_the_findings(flags, unread, &told.order);
    said_beside(&mut note, beside.iter(), put.len());
    // Said in the note alone, where cadence's keeper reads the day: a
    // reply that closed nothing and a withdrawal are neither of them
    // the orchestrator's to act on.
    said_beside(&mut note, unheard.iter().chain(&taken_back), 0);
    keep_day(&days, &today, &judged, &note)?;
    print!("{note}");
    let Some(orchestrator) = &told.orchestrator else {
        return Ok(());
    };
    // Findings, so an owner reads them with its next turn rather than
    // being woken for them, which costs a cold start each.
    for (to, text) in asks {
        mesh.send(&message(&to, "finding", text))?;
    }
    let beside = beside.iter().map(String::as_str);
    match orchestrators(&today.date, &late, beside) {
        Some(text) => mesh.send(&message(orchestrator, "finding", text)),
        None => Ok(()),
    }
}

/// Keeps `today` in `days` as its record, with what was `judged` of it,
/// and as its `note`.
fn keep_day(days: &Path, today: &Day, judged: &judge::Judged, note: &str) -> io::Result<()> {
    let mut record = serde_json::to_value(today)?;
    record["worse"] = serde_json::to_value(&judged.worse)?;
    record["better"] = serde_json::to_value(&judged.better)?;
    if !judged.thin.is_empty() {
        record["thin"] = serde_json::to_value(&judged.thin)?;
    }
    if !judged.unheld.is_empty() {
        record["unheld"] = serde_json::to_value(&judged.unheld)?;
    }
    write_whole(
        &days.join(format!("{}.json", today.date)),
        &serde_json::to_string_pretty(&record)?,
    )?;
    write_whole(&days.join(format!("{}.txt", today.date)), note)
}

/// The day's lines of the two weeks before `now`, as the mesh keeps
/// them, and the replies to them from who may answer the findings
/// `ledger` holds open (findings/replied.rs); none are read where it
/// holds no finding a reply may answer.
fn answered(
    mesh: &Mesh,
    ledger: &[findings::Entry],
    now: i64,
) -> (Vec<mesh::Message>, Vec<mesh::Message>) {
    if !replied::any_await(ledger) {
        return (Vec::new(), Vec::new());
    }
    mesh.asked_and_answered(
        replied::heard_from(now),
        crate::FROM,
        replied::is_line,
        |lines| replied::senders(ledger, lines),
    )
}

/// Takes into `ledger` what each of `replies` to the day's `lines` says
/// fixed a finding, at the read run at `now`, says in cadence's journal
/// which findings took a word, and gives back what the day's note says
/// of each reply that closed nothing.
fn hear(
    ledger: &mut [findings::Entry],
    lines: &[mesh::Message],
    replies: &[mesh::Message],
    now: i64,
) -> Vec<String> {
    let heard = replied::hear(ledger, lines, replies, now);
    if !heard.taken.is_empty() {
        eprintln!(
            "cadence day: took {} of the ledger's lines as answered on the mesh, each by a \
             reply to the day's line that told it: {}",
            heard.taken.len(),
            heard.taken.join(" ")
        );
    }
    heard.left
}

/// The day's lines the orchestrator is the one to act on, the late
/// findings no hub took and those `beside` them, the flags to change for
/// owners gone and what the logs didn't bear out, or none.
/// The note itself goes to no session: sent whole, it filled a turn with
/// lines no one there could act on (WCJQSG, 29 November, under Joel's
/// word at 19:27: "have them all drinking from a fire hose prevents them
/// from having focus").
fn orchestrators<'a>(
    date: &str,
    late: &'a [String],
    beside: impl IntoIterator<Item = &'a str>,
) -> Option<String> {
    let lines: Vec<&str> = late.iter().map(String::as_str).chain(beside).collect();
    if lines.is_empty() {
        return None;
    }
    Some(format!(
        "cadence day {date}, yours to act on (the whole note is in cadence's day/{date}.txt):\n- {}\n",
        lines.join("\n- ")
    ))
}

/// What the day says beside its findings: the owners gone, as `flags`
/// has them, that the session logs went `unread`, and each rank of
/// `order` that was given but couldn't be read, each day it is, so an
/// order that ranks less than Joel gave never reads as whole.
fn beside_the_findings(
    flags: Option<String>,
    unread: Option<String>,
    order: &[Rank],
) -> Vec<String> {
    flags
        .into_iter()
        .chain(unread)
        .chain(order::unread(order))
        .collect()
}

/// Adds to `note` each of `lines` as its own line past the note's room,
/// so it crowds out no finding, and after them how many late findings
/// were `put` to hubs, if any.
fn said_beside<'a>(note: &mut String, lines: impl Iterator<Item = &'a String>, put: usize) {
    for line in lines {
        note.push_str("- ");
        note.push_str(line);
        note.push_str(".\n");
    }
    match put {
        0 => {}
        1 => note.push_str("- 1 late finding went back to its subject's hub as a need.\n"),
        n => {
            let _ = writeln!(
                note,
                "- {n} late findings went back to their subjects' hubs as needs."
            );
        }
    }
}

/// The pi hosts on this machine that resume their sessions at `now`, by
/// name, as the hour reads one. Hosts that can't be listed are read as
/// none resuming, as the hour reads them, and the journal says so, as
/// it says which resume, since their sessions then read as running
/// whatever their pids say.
fn resuming_here(now: i64) -> std::collections::BTreeSet<String> {
    let hosts = measures::hosts_resumed(now);
    if hosts.is_none() {
        eprintln!(
            "cadence day: the pi hosts here couldn't be listed, so a session whose host \
             is resuming it reads as not running"
        );
    }
    let resuming = seats::resuming(&hosts.unwrap_or_default(), now);
    if !resuming.is_empty() {
        let names: Vec<&str> = resuming.iter().map(String::as_str).collect();
        eprintln!(
            "cadence day: the pi hosts resuming their sessions now are {}, so each \
             session its host's roster holds reads as running",
            names.join(", ")
        );
    }
    resuming
}

/// What the session logs on this machine say of a stretch, read once
/// ahead of the ledger's lock.
#[derive(Default)]
struct Logs {
    /// Where they are kept, when a home is known.
    folder: Option<PathBuf>,
    /// Whether they could be listed.
    listed: bool,
    /// When they were read: a turn ended later can't be in them.
    read: i64,
    /// When each session last worked, of those written in the stretch,
    /// as `mesh::logs_held` reads them.
    worked: BTreeMap<String, i64>,
    /// When each last said anything, a reply cut short among them.
    said: BTreeMap<String, i64>,
}

/// The session logs here written in the half day to `now`, and what
/// they hold; and those of the hour before it, since a turn ended as
/// the half day began is borne out by a log written just ahead of it.
fn logs_read(now: i64) -> Logs {
    let folder = agent_folder().map(|agent| agent.join("sessions"));
    Logs {
        read: now,
        ..logs_under(folder, now - gone::QUIET_AT_MOST - seats::CALL_AT_MOST)
    }
}

/// The session logs under `folder` written at `since` or later, and
/// what they hold; with no folder known, or one that can't be listed,
/// they read as unlisted.
fn logs_under(folder: Option<PathBuf>, since: i64) -> Logs {
    let Some(logs) = folder.as_deref() else {
        return Logs::default();
    };
    let held = mesh::logs_held(logs, since);
    Logs {
        listed: fs::read_dir(logs).is_ok(),
        read: 0,
        worked: held.worked,
        said: held.said,
        folder,
    }
}

/// The orchestrator's line beside a must past its outside time on a day
/// no session was at work, so the silence on who is on what isn't read
/// as nothing else late; the machine follows.
const UNJUDGED: &str = "Not judged: who is on what, as no session was at work";

/// The day's lines for the orchestrator from `late`, highest rank in
/// `told`'s order first, a key an owner's where its owner lines lay it
/// to him, as [`order::ranked`] reads them. On a day nobody is judged,
/// `unjudged` naming the machine, `late` is the musts past their
/// outside time, which the clock alone says and no rank covers, as each
/// is a session's own, and after them comes that nothing else was
/// judged there; with no must, nothing, as nobody is there to act on it.
/// The orchestrator's message holds every line, and the day's note the
/// first of them its eight lines have room for, so what no rank covers
/// is what a long day's note cuts.
fn told_late(late: Vec<hubs::Late>, told: &Told, unjudged: Option<&str>) -> Vec<String> {
    let mut lines = order::ranked(late, &told.order, &told.owners);
    if let Some(here) = unjudged
        && !lines.is_empty()
    {
        lines.push(format!("{UNJUDGED} on {here}"));
    }
    lines
}

/// How many of this machine's sessions among `presences` ended a turn
/// from `since` on that their own log among `logs` doesn't bear out by
/// anything it said, a reply cut short among them. Only the turns ended
/// by the time the logs were read, ahead of the lock: one ended while
/// the day waited on it is in no log read, and counted, it would say
/// the logs went unread.
fn unborne(logs: &Logs, presences: &[mesh::Presence], here: &str, since: i64) -> usize {
    seats::unborne(presences, here, since, logs.read, &logs.said)
}

/// The orchestrator's line when the session `logs` here don't bear out
/// the presences: they couldn't be listed, or `unborne` sessions here
/// say they ended a turn in the last half day that their own log
/// doesn't show, as `seats::unborne` counts them. Each such session is
/// then read by its presence alone, which a restart or midnight
/// empties, so a reader pi's format outran, or logs kept somewhere
/// else, would read sessions at work as off it; it's said so the
/// judgement isn't trusted blind. Logs a host wrote resuming idle
/// sessions, or a session's log that holds no reply yet, say nothing
/// either way, so only a turn a presence names is held against them.
fn unread(logs: &Logs, unborne: usize) -> Option<String> {
    if !logs.listed {
        return Some(
            "The session logs couldn't be listed, so each session is read by its presence \
             alone"
                .to_owned(),
        );
    }
    (unborne > 0).then(|| {
        format!(
            "By their presences {unborne} of this machine's sessions ended a turn in the \
             last half day that no log of its own shows, so each of them is read by its \
             presence alone"
        )
    })
}

/// The time now, read afresh rather than when the day began.
fn afresh() -> i64 {
    Timestamp::now().as_second()
}

/// Puts each late finding in `ledger`, its owner not on it, to its
/// subject's hub, as the node names hubs, and gives back the lines for the
/// orchestrator of those no hub took, highest in `told`'s order first, and
/// those put; an owner with no session to answer, as `gone` reads it, is on
/// nothing. With no node to ask, every late finding is a line, and the
/// journal says why. With no session at work, only a must past its
/// outside time is said. Last is the line for `logs` that didn't bear
/// out the presences, if any, which is said either way. `running` says
/// which of this machine's sessions run, a resuming host's among them.
fn put_late(
    mesh: &Mesh,
    ledger: &mut [findings::Entry],
    state_home: &Path,
    told: &Told,
    running: impl Fn(&mesh::Presence) -> bool,
    logs: &Logs,
    now: i64,
) -> (Vec<String>, Vec<hubs::Put>, Option<String>) {
    let runtime = std::env::var_os("XDG_RUNTIME_DIR").map(PathBuf::from);
    let realm = std::env::var("MYCELIUM_REALM").ok();
    let hubs = match runtime.and_then(|r| hubs::socket(&r, state_home, realm)) {
        Some(socket) => hubs::listed(&socket).unwrap_or_else(|error| {
            eprintln!(
                "cadence day: no hubs read from {}: {error}",
                socket.display()
            );
            Vec::new()
        }),
        None => Vec::new(),
    };
    // An owner is on what it holds while its session takes turns, as gone
    // reads it, a must's quest as much as a finding's owner. With no log
    // read, a turn reads by its presence alone, so the journal says so.
    // The time is read afresh, as the presences are read only after the
    // day's slow reads.
    let read = afresh();
    let here = terminal_kit::environment::machine();
    let runs = |p: &mesh::Presence| gone::seated(p, &here, read, &running);
    let presences = mesh.all();
    let since = read - gone::QUIET_AT_MOST;
    let unborne = unborne(logs, &presences, &here, since);
    let unread = unread(logs, unborne).map(|line| format!("{line} on {here}"));
    if let Some(line) = &unread {
        eprintln!(
            "cadence day: {line}, under {}",
            logs.folder
                .as_deref()
                .map_or_else(|| "no home".to_owned(), |l| l.display().to_string())
        );
    }
    let logged = &logs.worked;
    let at_work = |a: &str| gone::at_work(a, &presences, logged, &runs, read);
    // With no session at work, here or mirrored, as on a day nobody
    // worked or after every machine slept, being quiet says nothing of
    // anyone leaving their work, so nothing is said of who is on what. A
    // must past its outside time is said whatever, as the clock alone
    // says it, and beside it why nothing else is. A machine that slept
    // past half a day while another worked is judged: its sessions have
    // been off what they hold that long.
    if !gone::anyone(&presences, logged, &runs, read) {
        eprintln!(
            "cadence day: none of the {} sessions on the mesh is at work now, so who is \
             on what waits for a day one is",
            presences.len()
        );
        let musts = hubs::past_outside_alone(ledger, now);
        let lines = told_late(musts, told, Some(&here));
        return (lines, Vec::new(), unread);
    }
    let takes = |a: &str| gone::takes(a, &presences, logged, &runs, read);
    // Each hub's cell, read once, as running or not: a hub stands while
    // its cell runs, since it passes nothing on, and a holder takes a
    // finding only while at work and not parked, as a parked one reads
    // none it's sent.
    let standing: std::collections::BTreeSet<&str> = hubs
        .iter()
        .map(|h| h.cell.as_str())
        .filter(|a| gone::newest(a, &presences, read).is_some_and(runs))
        .collect();
    let stands = |a: &str| standing.contains(a);
    let (put, late) = hubs::put_late(ledger, &hubs, stands, takes, at_work, now);
    (told_late(late, told, None), put, unread)
}

/// The days kept before the one ending at `now`: the newest `BEFORE` that
/// ended at least half a day and at most eight days before it, so a run
/// again the same evening isn't held against itself.
fn kept(days: &Path, now: i64) -> Vec<Day> {
    let mut kept: Vec<Day> = fs::read_dir(days)
        .into_iter()
        .flatten()
        .flatten()
        .filter(|entry| entry.path().extension().is_some_and(|e| e == "json"))
        .filter_map(|entry| serde_json::from_slice::<Day>(&fs::read(entry.path()).ok()?).ok())
        .filter(|d| d.to <= now - DAY / 2 && d.to > now - 8 * DAY)
        .collect();
    kept.sort_by_key(|d| std::cmp::Reverse(d.to));
    kept.truncate(judge::BEFORE);
    kept
}

/// The day from `from` to `to`, read from each source; a source that
/// can't be read leaves its figures out rather than failing the day.
/// The launcher's figures, and how many each stands on, from the lines
/// the shell's unit writes.
fn launcher(since: &str, until: &str) -> speed::Read {
    let shell = command(
        "journalctl",
        &[
            "--user",
            "-u",
            "quickshell.service",
            "-o",
            "cat",
            "--no-pager",
            since,
            until,
            "--grep=launcher: ",
        ],
    );
    let shell = shell.unwrap_or_default();
    if let Some(said) = speed::none_read(&shell) {
        eprintln!("cadence: {said}");
    }
    speed::launcher(&shell)
}

/// Puts the figures of what a change waits on before it merges into
/// `day`: the builders, merge-net's answers, how long gates took and
/// where that time went.
fn gates(day: &mut Day, state_home: &Path) {
    builders::read(day, state_home);
    gate::read(day, state_home);
    passed::read(day, state_home);
    phases::read(day, state_home);
}

/// The runs systemd-run started from a day before `from`, so a run begun
/// the day before that failed in this one is known too; one begun before
/// that is asked of by its own start when it fails ([`runs_among`]), and
/// every failure is told when none can be read.
fn systemd_runs(from: i64, until: &str) -> holders::Runs {
    let started = command(
        "journalctl",
        &[
            "-o",
            "json",
            "--output-fields=MESSAGE,UNIT,USER_UNIT,INVOCATION_ID,USER_INVOCATION_ID,\
             _PID,_SYSTEMD_CGROUP",
            "--no-pager",
            &format!("--since=@{}", from - DAY),
            until,
            &format!("MESSAGE_ID={}", holders::STARTED),
            "--grep=\\[systemd-run\\] ",
        ],
    );
    holders::systemd_runs(&started.unwrap_or_default(), uid())
}

/// The account cadence runs as, whose manager's starts are believed.
fn uid() -> u32 {
    fs::metadata("/proc/self").map_or(u32::MAX, |m| m.uid())
}

/// The runs systemd-run started among the starts `invocations` names,
/// asked of the journal by start rather than by time, which finds one
/// however long before it began, and reads a few lines for a day read
/// again where a day's starts are tens of thousands.
/// None where the journal can't be read, said why: no failure is then a
/// run's, so each is told.
fn runs_among(invocations: &BTreeSet<String>) -> holders::Runs {
    if invocations.is_empty() {
        return holders::Runs::new();
    }
    let mut args: Vec<String> = ["-o", "json", "--no-pager"].map(str::to_owned).into();
    for field in ["USER_INVOCATION_ID", "INVOCATION_ID"] {
        if field == "INVOCATION_ID" {
            args.push("+".to_owned());
        }
        args.push(format!("MESSAGE_ID={}", holders::STARTED));
        args.extend(invocations.iter().map(|id| format!("{field}={id}")));
    }
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    let started = command("journalctl", &args).unwrap_or_else(|err| {
        eprintln!("cadence: the starts of the units that failed are unread: {err}");
        String::new()
    });
    holders::systemd_runs(&started, uid())
}

/// What the journal keeps up to `until` of whether each of `asked` is
/// meant to stay up. Unread, said why, it is asked of none, so no run
/// is taken for a one-off and each failure is told as before.
fn standing(asked: BTreeSet<String>, until: &str) -> holders::Standing {
    if asked.is_empty() {
        return holders::Standing::default();
    }
    let matches = holders::Standing::matches(&asked);
    let mut args = vec![
        "-o",
        "json",
        "--output-fields=MESSAGE_ID,UNIT,USER_UNIT",
        "--no-pager",
        until,
    ];
    args.extend(matches.iter().map(String::as_str));
    match command("journalctl", &args) {
        Ok(kept) => holders::Standing::read(asked, &kept),
        Err(err) => {
            eprintln!(
                "cadence: whether the runs that failed are meant to stay up is unread, so \
                 each one a session's name holds is told as a failed unit: {err}"
            );
            holders::Standing::default()
        }
    }
}

/// systemd's message for each unit that failed between `since` and
/// `until`, the account's units too, as `journalctl -o json` says them.
fn failures(since: &str, until: &str) -> io::Result<String> {
    command(
        "journalctl",
        &[
            "-o",
            "json",
            "--no-pager",
            since,
            until,
            "MESSAGE_ID=d9b373ed55a64feb8242e02dbe79a49c",
        ],
    )
}

/// Each unit that failed between `since` and `until`, but for runs, and
/// the runs left out.
fn failed(
    since: &str,
    until: &str,
    runs: &holders::Runs,
    held: &dyn Fn(&str) -> HeldBy,
) -> io::Result<day::Failures> {
    Ok(judged(&failures(since, until)?, runs, until, held))
}

/// What the failures the journal said, `failed`, read as: `runs` and
/// each run begun before the days those were read over, asked of by
/// its own start, then whether each one a name alone holds is meant
/// to stay up, as the journal keeps it up to `until`.
fn judged(
    failed: &str,
    runs: &holders::Runs,
    until: &str,
    held: &dyn Fn(&str) -> HeldBy,
) -> day::Failures {
    let mut runs = runs.clone();
    runs.extend(runs_among(&day::starts_unread(failed, &runs)));
    let standing = standing(day::runs_to_ask(failed, &runs, held), until);
    day::failed_units(failed, &runs, &standing, held, boots_ended())
}

/// What each day that last found an open failure of `ledger` reads as
/// now, by when it ended ([`read_again`]). A mesh that names no session,
/// `known` empty, read as none known would have every run its name's
/// session holds read as nobody's, so then no day is read again and
/// nothing closes.
fn left_out(
    ledger: &[findings::Entry],
    known: &BTreeSet<String>,
    now: i64,
    held: &dyn Fn(&str) -> HeldBy,
) -> BTreeMap<i64, day::Failures> {
    if known.is_empty() {
        return BTreeMap::new();
    }
    read_again(&findings::one_off::days(ledger, now), held)
}

/// Closes each line of `ledger` filed for a run the days read again as
/// `left` now leave out, and says in cadence's journal which closed.
fn close_left_out(ledger: &mut [findings::Entry], left: &BTreeMap<i64, day::Failures>) {
    let closed = findings::one_off::close(ledger, left);
    if !closed.is_empty() {
        eprintln!(
            "cadence day: closed {} of the ledger's lines, each filed for a run the day \
             now leaves out, read at its own end by whoever started it: {}",
            closed.len(),
            closed.join(" ")
        );
    }
}

/// What each day that ended at one of `days` reads as by the rule as
/// it is now, by when it ended: its failed units, and the runs left
/// out. A day whose journal can't be read is left unread, said why,
/// and closes nothing.
fn read_again(days: &BTreeSet<i64>, held: &dyn Fn(&str) -> HeldBy) -> BTreeMap<i64, day::Failures> {
    let mut again = BTreeMap::new();
    for to in days {
        let until = format!("--until=@{to}");
        match failures(&format!("--since=@{}", to - DAY), &until) {
            Ok(failed) => {
                let read = judged(&failed, &holders::Runs::new(), &until, held);
                again.insert(*to, read);
            }
            Err(err) => {
                eprintln!("cadence: the failed units of a day read again are unread: {err}");
            }
        }
    }
    again
}

/// How long journalctl may take to list the boots, a read of its files'
/// heads: past it the list is unread, and no finding read again waits.
const BOOTS_WITHIN: std::time::Duration = std::time::Duration::from_secs(30);

/// The boots that have ended, which tell the account manager's stop
/// limit at a reboot from its other timeouts. Read once a run, since no
/// boot ends while cadence runs in the one after it and the failed units
/// are read once for each finding read again. Unread, by a list that
/// failed, ran past [`BOOTS_WITHIN`] or doesn't parse, or by a running
/// boot /proc doesn't name, it is said why in cadence's journal and no
/// boot is known to have ended, so every such timeout is counted: a
/// `user@*.service` finding back after a reboot then has its cause in
/// that journal, and nowhere its row is read (`day::boots_known`).
fn boots_ended() -> &'static day::Boots {
    static ENDED: std::sync::OnceLock<day::Boots> = std::sync::OnceLock::new();
    ENDED.get_or_init(|| {
        let args = ["--list-boots", "-o", "json", "--no-pager"];
        let list = crate::watch::down::answer("journalctl", &args, BOOTS_WITHIN);
        let running = fs::read_to_string("/proc/sys/kernel/random/boot_id");
        let ended = match (list, running) {
            (Ok(list), Ok(running)) => day::boots_ended(&list, &running),
            (Err(error), _) => Err(format!("journalctl --list-boots: {error}")),
            (_, Err(error)) => Err(format!("the running boot's id: {error}")),
        };
        let (ended, unread) = day::boots_known(ended);
        if let Some(said) = unread {
            eprintln!("{said}");
        }
        ended
    })
}

/// The crashes coredumpctl's answer names by program, none where it says
/// it found none, which it says with a failure, the way a fix said with
/// nothing crashing since is kept. Any other failure is said why and read
/// as unread, so a crash's finding stays found (#6959's round, F168).
fn crashes_read(dumps: io::Result<String>) -> Option<BTreeMap<String, u32>> {
    match dumps {
        Ok(json) => Some(day::crashes(&json)),
        Err(err) if err.to_string().contains("No coredumps found") => Some(BTreeMap::new()),
        Err(err) => {
            eprintln!("cadence: the crashes since the last read are unread: {err}");
            None
        }
    }
}

/// The crashes and failed units from `from` to `to`, the two kinds a
/// finding read again is judged by, and nothing else, as they're read
/// before the ledger is held. A kind that couldn't be read is left out and
/// said why, so its findings stay found rather than read as none.
fn found_again(from: i64, to: i64, held: &dyn Fn(&str) -> HeldBy) -> Day {
    let since = format!("--since=@{from}");
    let until = format!("--until=@{to}");
    let mut day = Day {
        date: local_date(to),
        from,
        to,
        ..Day::default()
    };
    let dumps = command(
        "coredumpctl",
        &["--json=short", "list", &since, &until, "--no-pager"],
    );
    if let Some(crashes) = crashes_read(dumps) {
        day.named.insert("crashes".to_owned(), crashes);
    }
    let runs = systemd_runs(from, &until);
    match failed(&since, &until, &runs, held) {
        Ok(units) => {
            day.named.insert("failed".to_owned(), units.named);
        }
        Err(err) => eprintln!("cadence: the failed units since the last read are unread: {err}"),
    }
    day
}

fn read(state_home: &Path, from: i64, to: i64, held: &dyn Fn(&str) -> HeldBy) -> Day {
    let since = format!("--since=@{from}");
    let until = format!("--until=@{to}");
    let mut day = Day {
        date: local_date(to),
        from,
        to,
        ..Day::default()
    };

    // coredumpctl says it found none with a failure, which is no crash.
    let dumps = command(
        "coredumpctl",
        &["--json=short", "list", &since, &until, "--no-pager"],
    );
    day.named.insert(
        "crashes".to_owned(),
        day::crashes(&dumps.unwrap_or_default()),
    );
    let runs = systemd_runs(from, &until);
    day.named.insert(
        "failed".to_owned(),
        failed(&since, &until, &runs, held)
            .unwrap_or_default()
            .named,
    );

    let kernel = command(
        "journalctl",
        &[
            "-k",
            "-o",
            "short-unix",
            "--no-pager",
            &since,
            &until,
            "--grep=oom-kill:",
        ],
    );
    let (machine, cgroup) = day::oom_kills(&kernel.unwrap_or_default());
    day.figures
        .insert("oom.machine".to_owned(), f64::from(machine));
    day.figures
        .insert("oom.cgroup".to_owned(), f64::from(cgroup));

    // lag-watch names each file by the UTC date its records end on.
    let mut lines = String::new();
    let mut dates = vec![utc_date(from), utc_date(to)];
    dates.dedup();
    for date in dates {
        let path = state_home.join(format!("lag-watch/{date}.jsonl"));
        lines.push_str(&fs::read_to_string(path).unwrap_or_default());
    }
    for (key, value) in day::pressure(&lines, from, to) {
        if day::measures().any(|m| m.key == key) {
            day.figures.insert(key, value);
        }
    }

    let launcher = launcher(&since, &until);
    day.figures.extend(launcher.figures);
    day.counted = launcher.counted;

    let updates = command(
        "journalctl",
        &[
            "-u",
            "update-to-main.service",
            "-o",
            "short-unix",
            "--no-pager",
            &since,
            &until,
        ],
    );
    #[expect(clippy::cast_precision_loss, reason = "a time in seconds")]
    let read = day::switches(&updates.unwrap_or_default(), to as f64);
    if let Some(median) = day::median(&read.lengths) {
        day.figures
            .insert("switch.minutes.median".to_owned(), median);
    }
    // One still building counts as long as it has run so far.
    let longest = read.lengths.iter().copied().chain(read.under_way);
    if let Some(longest) = longest.reduce(f64::max) {
        day.figures
            .insert("switch.minutes.longest".to_owned(), longest);
    }
    gates(&mut day, state_home);

    day.figures
        .insert("switch.pieces.here".to_owned(), f64::from(read.here));
    day.figures
        .insert("switch.pieces.heavy".to_owned(), f64::from(read.heavy));

    // code-health writes each repository's figures before the day is read.
    let health = state_home.join(format!("code-health/{}.json", day.date));
    day.figures.extend(health::figures(
        &fs::read_to_string(health).unwrap_or_default(),
    ));
    // health writes its day as it goes, so it's read as far as it's got.
    let machine = state_home.join(format!("health/{}.json", day.date));
    if let Ok(json) = fs::read_to_string(machine) {
        day.figures.extend(machine::figures(&json));
        day.named.insert(
            "unstamped".to_owned(),
            machine::unstamped(&json, &runs, &|unit| held(unit) != HeldBy::Nobody),
        );
    }
    day
}

fn local_date(at: i64) -> String {
    Timestamp::from_second(at)
        .map(|t| {
            t.to_zoned(TimeZone::system())
                .strftime("%Y-%m-%d")
                .to_string()
        })
        .unwrap_or_default()
}

fn utc_date(at: i64) -> String {
    Timestamp::from_second(at)
        .map(|t| t.strftime("%Y-%m-%d").to_string())
        .unwrap_or_default()
}

/// Says in each of `worse` that names a unit or a program which machine
/// read it and when its day ended, so its owner reads the same journal over
/// the same hours: a unit's failure is in no other machine's records, and
/// a day run by hand ends at any hour, in the zone it ended in. A machine
/// that can't name itself is "this machine", as terminal-kit says it. Only
/// a unit's failure, a program's crash or an unstamped run is named so: a
/// flaky test or a queue isn't the machine's.
fn on_machine(worse: &mut [judge::Finding], machine: &str, to: i64) {
    let ended = ended(to);
    let read = format!("read on {machine} over the day to {ended}");
    let of_machine = |f: &judge::Finding| {
        ["failed:", "crashes:", "unstamped:"]
            .iter()
            .any(|kind| f.key.starts_with(kind))
    };
    for finding in worse.iter_mut().filter(|f| of_machine(f)) {
        finding.words = format!("{}, {read}", finding.words);
    }
}

/// The day's findings the ledger takes, closing first each it filed for a
/// repository's figure, which code-health's hour asks of now: `worse`
/// without those figures, held to the hours since ([`found_since`]).
fn to_file(
    worse: &[judge::Finding],
    ledger: &mut [findings::Entry],
    now: i64,
    since: impl FnMut(i64) -> Day,
) -> Vec<judge::Finding> {
    // A repository's figures are code-health's hour's to ask of, so the
    // ledger files none and closes those it filed before (health.rs).
    health::leave_to_its_hour(ledger);
    found_since(&health::to_file(worse), ledger, now, since)
}

/// Leaves out of `worse` each unit's failure or program's crash that a run
/// again within half a day of the read that last found it finds none of
/// since that read. Such a run, typed or a timer that fired twice, reads
/// mostly the same hours, so its day's count can't tell a failure slid out
/// of the day from one new; only the hours since the last read say whether
/// it failed again. Left out, its line keeps the first read's words and
/// hours, any fix said since and the day its close is counted from. Any
/// other finding, and one failed again since, is found as ever, and
/// forgets a fix said before, as is one whose kind the hours since
/// couldn't read. `since` reads the day from a moment to now, each kind
/// it couldn't read left out, and is read only when a finding may be
/// left out, once from each last
/// read, so a finding is judged by the hours since its own: one run files
/// most findings, so there are seldom more than one or two.
fn found_since(
    worse: &[judge::Finding],
    ledger: &[findings::Entry],
    now: i64,
    mut since: impl FnMut(i64) -> Day,
) -> Vec<judge::Finding> {
    let gaps: BTreeMap<i64, Day> = last_reads(worse, ledger, now)
        .into_iter()
        .map(|from| (from, since(from)))
        .collect();
    let found = |f: &judge::Finding| {
        let Some((kind, name)) = rereadable(&f.key) else {
            return true;
        };
        let Some(gap) = last_read(ledger, &f.key, now).and_then(|read| gaps.get(&read)) else {
            return true;
        };
        // A kind the hours since couldn't read leaves its finding found.
        let Some(names) = gap.named.get(kind) else {
            return true;
        };
        names.get(name).is_some_and(|&times| times > 0)
    };
    worse.iter().filter(|f| found(f)).cloned().collect()
}

/// The kind and name of a finding a run read again may leave out: a
/// unit's failure or a program's crash.
fn rereadable(key: &str) -> Option<(&str, &str)> {
    key.split_once(':')
        .filter(|(kind, _)| matches!(*kind, "failed" | "crashes"))
}

/// When the read that last found `key` in `ledger` ended, where the hours
/// since may be read from it: an open line of cadence's own, read within
/// half a day before `now`.
fn last_read(ledger: &[findings::Entry], key: &str, now: i64) -> Option<i64> {
    ledger
        .iter()
        .rev()
        // Only a line of cadence's own was dated by a read; a must's time
        // is its filing, and a read ahead of now never happened.
        .find(|e| e.key == key && e.kind.is_none())
        .filter(|e| e.open && e.last_to <= now && now - e.last_to < DAY / 2)
        .map(|e| e.last_to)
}

/// Each moment the hours since are read from to judge `worse` against
/// `ledger`, once each.
fn last_reads(
    worse: &[judge::Finding],
    ledger: &[findings::Entry],
    now: i64,
) -> std::collections::BTreeSet<i64> {
    worse
        .iter()
        .filter(|f| rereadable(&f.key).is_some())
        .filter_map(|f| last_read(ledger, &f.key, now))
        .collect()
}

/// When a day that ended at `to` ended, to the minute, with its zone.
fn ended(to: i64) -> String {
    Timestamp::from_second(to)
        .map(|t| {
            t.to_zoned(TimeZone::system())
                .strftime("%Y-%m-%d %H:%M %:z")
                .to_string()
        })
        .unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use super::*;

    #[test]
    fn the_orchestrator_is_sent_only_its_own_lines_and_none_when_it_has_none() {
        assert_eq!(
            orchestrators("2026-11-29", &[], None),
            None,
            "a day with nothing for the orchestrator to act on still sent it a note"
        );
        let late = ["unit:pi-relay, its owner not on it · 0FX11G".to_owned()];
        let text = orchestrators(
            "2026-11-29",
            &late,
            ["set unit:pi-relay to a live cell", "the logs went unread"],
        )
        .unwrap_or_default();
        assert_eq!(
            text,
            "cadence day 2026-11-29, yours to act on (the whole note is in cadence's \
             day/2026-11-29.txt):\n- unit:pi-relay, its owner not on it · 0FX11G\n- set \
             unit:pi-relay to a live cell\n- the logs went unread\n",
            "the orchestrator wasn't sent each late finding and each line beside them, or \
             was sent more"
        );
    }

    /// A rank that was given but couldn't be read is said beside the
    /// day's findings, after an owner gone and the logs unread, though
    /// nothing was late.
    #[test]
    fn a_rank_that_went_unread_is_said_beside_the_days_findings() {
        let order = [
            Rank::passed_over("typing"),
            Rank::parse("receptors=RECEPT").unwrap_or_default(),
        ];
        let said = beside_the_findings(
            Some("an owner gone".to_owned()),
            Some("the logs unread".to_owned()),
            &order,
        );
        assert_eq!(
            said,
            [
                "an owner gone",
                "the logs unread",
                "Rank 1 of the order of importance, given as \"typing\", names nothing or \
                 covers nothing, so it ranks nothing",
            ],
            "a rank that couldn't be read went unsaid, or one that could was said unread"
        );
    }

    /// A judged day's lines are ranked by Joel's order, by key or by the
    /// owner his owner lines name for it. A day nobody is judged has only
    /// musts past their outside time to say, each a session's own and so
    /// of no rank, and says last, only beside one, that nobody was
    /// judged, naming the machine.
    #[test]
    fn a_judged_days_lines_are_ranked_and_an_unjudged_day_says_so_last() {
        let told = Told {
            owners: BTreeMap::from([("units".to_owned(), "CELL".to_owned())]),
            order: vec![Rank::parse("typing=switch.,cell").unwrap_or_default()],
            ..Told::default()
        };
        let must = || hubs::Late {
            keys: Vec::new(),
            counts: 1,
            text: "Past its outside time: a must".to_owned(),
        };
        let units = hubs::Late {
            keys: vec!["units".to_owned()],
            counts: 1,
            text: "Not on it: units".to_owned(),
        };
        assert_eq!(
            [
                told_late(vec![must(), units], &told, None),
                told_late(vec![must()], &told, Some("here")),
                told_late(Vec::new(), &told, Some("here")),
            ],
            [
                vec![
                    "Rank 1 of the order of importance (\"typing\"): Not on it: units",
                    "Past its outside time: a must",
                ],
                vec![
                    "Past its outside time: a must",
                    "Not judged: who is on what, as no session was at work on here",
                ],
                vec![],
            ],
            "a judged day wasn't ranked by the order, a session's must took a rank, or \
             that nobody was judged wasn't said last and only beside a line"
        );
    }

    /// What the logs say is read from their folder: which of those
    /// written since a time hold work, which say anything, a reply cut
    /// short among them, and whether the folder could be listed at all.
    #[test]
    fn the_logs_written_since_a_time_are_read_and_a_folder_not_there_is_unlisted() {
        let dir = tempfile::tempdir().expect("a scratch folder");
        let folder = dir.path().join("--home--");
        fs::create_dir_all(&folder).expect("a folder for a working directory");
        let reply = serde_json::json!({
            "type": "message", "timestamp": "2026-12-04T10:00:00Z",
            "message": {"role": "assistant"},
        });
        fs::write(folder.join("a_s-idle.jsonl"), "{}\n").expect("a log");
        fs::write(folder.join("b_s-busy.jsonl"), format!("{reply}\n")).expect("a log");
        let failed = serde_json::json!({
            "type": "message", "timestamp": "2026-12-04T10:00:00Z",
            "message": {"role": "assistant", "stopReason": "error"},
        });
        fs::write(folder.join("c_s-failed.jsonl"), format!("{failed}\n")).expect("a log");
        let said = |under: Option<PathBuf>, since: i64| {
            let logs = logs_under(under, since);
            (logs.listed, logs.worked.len(), logs.said.len())
        };
        let kept = || Some(dir.path().to_owned());
        assert_eq!(
            [
                said(kept(), 0),
                said(kept(), i64::MAX),
                said(Some(dir.path().join("none")), 0),
                said(None, 0),
            ],
            [(true, 1, 2), (true, 0, 0), (false, 0, 0), (false, 0, 0)],
            "the work a log written since holds wasn't read or one written before was \
             read, a cut reply wasn't read as said or was as work, or a folder not there \
             or not known read as listed"
        );
    }

    /// A turn is held against what its session's log said, a reply cut
    /// short as much as work, and only when it ended by the time the
    /// logs were read.
    #[test]
    fn a_turn_is_held_against_what_its_log_said_by_the_time_the_logs_were_read() {
        let read = 20 * DAY;
        let turn = |session: &str, at: i64| -> mesh::Presence {
            let at = Timestamp::from_second(at).expect("a time in range");
            serde_json::from_value(serde_json::json!({
                "session": session, "addresses": ["SEAT01"], "state": "listening",
                "at": at.to_string(),
                "usage": {"turns": {"last": {"at": at.to_string(), "duration_ms": 0}}},
            }))
            .expect("a presence is read from its record")
        };
        let presences = [
            turn("s-failed", read - 60),
            turn("s-silent", read - 60),
            turn("s-later", read + 1),
        ];
        let logs = Logs {
            listed: true,
            read,
            said: BTreeMap::from([("s-failed".to_owned(), read - 60)]),
            ..Logs::default()
        };
        assert_eq!(
            unborne(&logs, &presences, "here", read - 3600),
            1,
            "a turn its log bore out by a reply cut short was counted, one no log showed \
             wasn't, or one ended after the logs were read was"
        );
    }

    /// The logs don't bear out the presences when they can't be listed,
    /// whatever the turns, or when sessions here ended a turn their own
    /// log doesn't show, however many; with every turn borne out, as
    /// after a host resumed idle sessions, nothing is said.
    #[test]
    fn logs_that_dont_bear_out_a_turn_or_couldnt_be_listed_are_said() {
        let unlisted = "The session logs couldn't be listed, so each session is read by its \
                        presence alone";
        let borne = |n: usize| {
            Some(format!(
                "By their presences {n} of this machine's sessions ended a turn in the last \
                 half day that no log of its own shows, so each of them is read by its \
                 presence alone"
            ))
        };
        let logs = |listed: bool| Logs {
            listed,
            ..Logs::default()
        };
        assert_eq!(
            [
                unread(&logs(false), 0),
                unread(&logs(false), 2),
                unread(&logs(true), 2),
                unread(&logs(true), 1),
                unread(&logs(true), 0),
            ],
            [
                Some(unlisted.to_owned()),
                Some(unlisted.to_owned()),
                borne(2),
                borne(1),
                None,
            ],
            "logs unlisted or not bearing out a turn went unsaid, or ones bearing out \
             every turn were said"
        );
    }

    #[test]
    fn coredumpctl_finding_none_is_no_crash_and_any_other_failure_is_unread() {
        // coredumpctl prints "No coredumps found." and exits 1, which
        // `command` gives as this error.
        let none = io::Error::other("coredumpctl --json=short failed: No coredumps found.");
        assert_eq!(
            crashes_read(Err(none)),
            Some(BTreeMap::new()),
            "coredumpctl finding none was read as unread, so no fix would ever be kept"
        );
        let refused = io::Error::other("coredumpctl --json=short failed: Access denied");
        assert_eq!(
            crashes_read(Err(refused)),
            None,
            "a coredumpctl that couldn't read was taken for no crash"
        );
        assert_eq!(
            crashes_read(Ok(r#"[{"time":1,"exe":"/a/b/tex"}]"#.to_owned())),
            Some(BTreeMap::from([("tex".to_owned(), 1)])),
            "coredumpctl's answer wasn't counted by program"
        );
    }

    #[test]
    fn the_ledger_takes_no_repository_figure_and_closes_one_it_took_before() {
        let rose = |key: &str| judge::Finding {
            key: key.to_owned(),
            bar: None,
            before: Some(1.0),
            now: 2.0,
            words: format!("{key} rose"),
        };
        let day = Day {
            date: "d1".to_owned(),
            from: 0,
            to: DAY,
            ..Day::default()
        };
        let (owners, known) = (BTreeMap::new(), BTreeSet::new());
        let mut ledger = Vec::new();
        let before = [
            rose("code.core.nix.suppressions"),
            rose("code.core.nix.long-files"),
            rose("code.core.nix.duplicated-lines"),
        ];
        findings::update(&mut ledger, &day, &before, &owners, &known);
        let by_key = |ledger: &[findings::Entry], key: &str| {
            ledger
                .iter()
                .position(|e| e.key == key)
                .expect("the finding filed")
        };
        let said = by_key(&ledger, "code.core.nix.long-files");
        ledger[said].fixed = Some("split the file".to_owned());
        let closed = by_key(&ledger, "code.core.nix.duplicated-lines");
        ledger[closed].open = false;
        ledger[closed].fixed = None;
        let worse = [rose("code.mycelium.long-files"), rose("oom.machine")];
        let filed = to_file(&worse, &mut ledger, 2 * DAY, |_| Day::default());
        assert_eq!(
            filed.iter().map(|f| f.key.as_str()).collect::<Vec<_>>(),
            ["oom.machine"],
            "the ledger took a repository's figure, or lost another finding"
        );
        let left = by_key(&ledger, "code.core.nix.suppressions");
        assert_eq!(
            (ledger[left].open, ledger[left].fixed.as_deref()),
            (false, Some(health::LEFT)),
            "a repository's figure filed before stayed open"
        );
        assert_eq!(
            (ledger[said].open, ledger[said].fixed.as_deref()),
            (false, Some("split the file")),
            "the fix its owner said was written over"
        );
        assert_eq!(
            (ledger[closed].open, ledger[closed].fixed.as_deref()),
            (false, None),
            "a finding closed before was closed again"
        );
    }

    /// A crash of tex found over the day to `DAY` and its fix said, then
    /// the day read again `after` seconds on, finding `again` over its
    /// day and `since` over the hours since the first read; the line as
    /// it stands after, and whether those hours were read.
    fn read_again(after: i64, again: &str, since: u32) -> (findings::Entry, bool) {
        let crash = |key: &str, words: &str| judge::Finding {
            key: key.to_owned(),
            bar: None,
            before: Some(0.0),
            now: 1.0,
            words: words.to_owned(),
        };
        let day = |to: i64| Day {
            date: "d1".to_owned(),
            from: to - DAY,
            to,
            ..Day::default()
        };
        let (owners, known) = (BTreeMap::new(), BTreeSet::new());
        let mut ledger = Vec::new();
        let first = [crash(again, "a crash of tex, read over the day to 10:00")];
        findings::update(&mut ledger, &day(DAY), &first, &owners, &known);
        ledger[0].fixed = Some("core #6000".to_owned());
        let worse = vec![crash(again, "a crash of tex, read over the day to 13:00")];
        let mut read = false;
        let worse = found_since(&worse, &ledger, DAY + after, |from| {
            read = true;
            assert_eq!(from, DAY, "the hours since weren't read from the last read");
            let mut gap = day(DAY + after);
            gap.from = from;
            gap.named.insert(
                "crashes".to_owned(),
                [("tex".to_owned(), since)].into_iter().collect(),
            );
            gap
        });
        findings::update(&mut ledger, &day(DAY + after), &worse, &owners, &known);
        (ledger.swap_remove(0), read)
    }

    #[test]
    fn a_run_again_the_same_evening_keeps_a_fix_unless_it_failed_since() {
        let (kept, read) = read_again(3 * 3600, "crashes:tex", 0);
        assert_eq!(
            (
                kept.fixed.as_deref(),
                kept.last_to,
                kept.words.as_str(),
                read
            ),
            (
                Some("core #6000"),
                DAY,
                "a crash of tex, read over the day to 10:00",
                true
            ),
            "a run again that evening, with no crash since, forgot the fix, put off its close \
             or took its own hours' words"
        );
        // The day's count is the same, one, but the crash it holds is a new
        // one: the first slid out of the day as the day moved on.
        let (slid, _) = read_again(3 * 3600, "crashes:tex", 1);
        assert_eq!(
            (slid.fixed, slid.last_to),
            (None, DAY + 3 * 3600),
            "a crash since the last read, the day's count no higher, kept the fix"
        );
        let (late, read) = read_again(13 * 3600, "crashes:tex", 0);
        assert_eq!(
            (late.fixed, read),
            (None, false),
            "a run again past half a day kept the fix, or read the hours since"
        );
        let (flaky, read) = read_again(3 * 3600, "flaky:vm-a", 0);
        assert_eq!(
            (flaky.fixed, read),
            (None, false),
            "a finding of no unit or program kept its fix through a run again"
        );
    }

    #[test]
    fn hours_since_that_couldnt_be_read_leave_a_finding_found() {
        // Read as none, a crash or a failure again would keep its fix and
        // go unsaid (#6959's second round, F41, F48).
        let finding = |key: &str| judge::Finding {
            key: key.to_owned(),
            bar: None,
            before: Some(0.0),
            now: 1.0,
            words: format!("{key} again"),
        };
        let day = Day {
            date: "d1".to_owned(),
            from: 0,
            to: DAY,
            ..Day::default()
        };
        let (owners, known) = (BTreeMap::new(), BTreeSet::new());
        let mut ledger = Vec::new();
        let both = [finding("crashes:tex"), finding("failed:a.service")];
        findings::update(&mut ledger, &day, &both, &owners, &known);
        // The hours since were read, once, from the day's end, so it's the
        // kinds they couldn't read that keep each finding (F170).
        let mut read = Vec::new();
        let worse = found_since(&both, &ledger, DAY + 3600, |from| {
            read.push(from);
            Day {
                date: "d1".to_owned(),
                from,
                to: DAY + 3600,
                ..Day::default()
            }
        });
        assert_eq!(
            read,
            [DAY],
            "the hours since the last read weren't read once from it"
        );
        let left: Vec<&str> = worse.iter().map(|f| f.key.as_str()).collect();
        assert_eq!(
            left,
            ["crashes:tex", "failed:a.service"],
            "a finding whose hours since couldn't be read was taken as not found again"
        );
    }

    #[test]
    fn each_finding_is_judged_by_the_hours_since_its_own_last_read() {
        // Read from the earliest last read, a crash a later read already
        // found would count as new and forget its fix (#6959's round, F19).
        let crash = |key: &str| judge::Finding {
            key: key.to_owned(),
            bar: None,
            before: Some(0.0),
            now: 1.0,
            words: format!("a crash of {key}"),
        };
        let day = |to: i64| Day {
            date: "d1".to_owned(),
            from: to - DAY,
            to,
            ..Day::default()
        };
        let (owners, known) = (BTreeMap::new(), BTreeSet::new());
        let mut ledger = Vec::new();
        findings::update(
            &mut ledger,
            &day(DAY),
            &[crash("crashes:tex")],
            &owners,
            &known,
        );
        let later = DAY + 2 * 3600;
        findings::update(
            &mut ledger,
            &day(later),
            &[crash("crashes:vim")],
            &owners,
            &known,
        );
        let worse = vec![crash("crashes:tex"), crash("crashes:vim")];
        let mut reads = Vec::new();
        let worse = found_since(&worse, &ledger, DAY + 3 * 3600, |from| {
            reads.push(from);
            let mut gap = day(DAY + 3 * 3600);
            gap.from = from;
            // vim crashed an hour after the day's end, before its own read.
            let vim = u32::from(from < DAY + 3600);
            gap.named.insert(
                "crashes".to_owned(),
                [("vim".to_owned(), vim)].into_iter().collect(),
            );
            gap
        });
        let left: Vec<&str> = worse.iter().map(|f| f.key.as_str()).collect();
        assert_eq!(
            (left, reads),
            (vec![], vec![DAY, later]),
            "a crash found by a finding's own later read counted as new, or the hours since \
             each last read weren't read once each"
        );
    }

    #[test]
    fn only_a_read_of_cadences_own_and_not_ahead_of_now_is_a_findings_last_read() {
        // A must filed over a crash's key, or a read dated ahead of now,
        // would have the hours since read from then, and a crash in the
        // day go unsaid with its fix held (#6959's sixth round, F141).
        let crash = judge::Finding {
            key: "crashes:tex".to_owned(),
            bar: None,
            before: Some(0.0),
            now: 1.0,
            words: "a crash of tex".to_owned(),
        };
        let day = Day {
            date: "d1".to_owned(),
            from: 0,
            to: DAY,
            ..Day::default()
        };
        let (owners, known) = (BTreeMap::new(), BTreeSet::new());
        let now = DAY + 20 * 3600;
        let none_since = |from: i64| {
            let mut gap = Day {
                date: "d1".to_owned(),
                from,
                to: now,
                ..Day::default()
            };
            gap.named.insert("crashes".to_owned(), BTreeMap::new());
            gap
        };
        let mut owed = Vec::new();
        let crashed = std::slice::from_ref(&crash);
        findings::update(&mut owed, &day, crashed, &owners, &known);
        let mut must = owed[0].clone();
        must.kind = Some("hole".to_owned());
        must.last_to = DAY + 10 * 3600;
        owed.push(must);
        let mut ahead = Vec::new();
        findings::update(&mut ahead, &day, crashed, &owners, &known);
        ahead[0].last_to = now + 3600;
        let kept = |ledger: &[findings::Entry]| {
            found_since(crashed, ledger, now, none_since)
                .iter()
                .map(|f| f.key.clone())
                .collect::<Vec<_>>()
        };
        assert_eq!(
            (kept(&owed), kept(&ahead)),
            (
                vec!["crashes:tex".to_owned()],
                vec!["crashes:tex".to_owned()]
            ),
            "a must's filing, or a read ahead of now, was taken as the crash's last read"
        );
    }

    #[test]
    fn a_units_finding_names_the_machine_and_the_hours_it_was_read_over() {
        let first = judge::Finding {
            key: "failed:serve-a-*.service".to_owned(),
            bar: None,
            before: Some(0.0),
            now: 1.0,
            words: "a failure of serve-a-*.service, new, once".to_owned(),
        };
        let other = |key: &str, words: &str| judge::Finding {
            key: key.to_owned(),
            words: words.to_owned(),
            ..first.clone()
        };
        let mut worse = vec![
            first.clone(),
            other("oom.machine", "kills went from 0 to 2"),
            other("flaky:vm-a", "a flaky test"),
            other("code.queued-on:a", "a queue"),
            other("crashes:tex", "a crash of tex"),
            other("unstamped:a.service", "a run of a.service unstamped"),
        ];
        on_machine(&mut worse, "host-a", 10 * DAY);
        let ended = ended(10 * DAY);
        let zone = ended.rsplit(' ').next().unwrap_or_default().as_bytes();
        assert!(
            zone.len() == 6 && (zone[0] == b'+' || zone[0] == b'-') && zone[3] == b':',
            "the day's end didn't say its zone: {ended}"
        );
        let said: Vec<&str> = worse.iter().map(|f| f.words.as_str()).collect();
        assert_eq!(
            said,
            [
                format!(
                    "a failure of serve-a-*.service, new, once, read on host-a over the day \
                     to {ended}"
                )
                .as_str(),
                "kills went from 0 to 2",
                "a flaky test",
                "a queue",
                format!("a crash of tex, read on host-a over the day to {ended}").as_str(),
                format!("a run of a.service unstamped, read on host-a over the day to {ended}")
                    .as_str(),
            ],
            "a unit's or a program's finding didn't name where and when it was read, \
             or another's did"
        );
        let mut unnamed = vec![other("failed:a.service", "a failure of a.service")];
        on_machine(
            &mut unnamed,
            &terminal_kit::environment::machine(),
            10 * DAY,
        );
        assert!(
            unnamed[0]
                .words
                .starts_with("a failure of a.service, read on ")
                && !unnamed[0].words.contains("read on  "),
            "the machine's own name didn't name where it was read: {}",
            unnamed[0].words
        );
    }

    #[test]
    fn a_day_kept_today_isnt_held_against_itself() {
        let folder = tempfile::tempdir().expect("a scratch folder");
        let now = 10 * DAY;
        for (name, to) in [
            ("a", now - DAY),
            ("b", now - 2 * DAY),
            ("c", now - 60),
            ("d", now - 9 * DAY),
        ] {
            let day = Day {
                date: name.to_owned(),
                to,
                ..Day::default()
            };
            let text = serde_json::to_string(&day).expect("a day says itself");
            fs::write(folder.path().join(format!("{name}.json")), text).expect("written");
        }
        fs::write(folder.path().join("a.txt"), "a note").expect("written");
        let dates: Vec<String> = kept(folder.path(), now)
            .into_iter()
            .map(|d| d.date)
            .collect();
        assert_eq!(
            dates,
            vec!["a", "b"],
            "a day kept this evening, or one past eight days, was held against today"
        );
    }
}
