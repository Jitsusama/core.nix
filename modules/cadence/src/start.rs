//! Starting a died session again: what reviving reads (presences, quest
//! READMEs, processes, niri's windows) and what it does (a new terminal
//! on the session's own log, its window put back, a line to the orchestrator).
//! The decisions are revive.rs's. Long because its cases are near half
//! of it: each way a session's host, viewer, window or terminal is found,
//! and told apart from another program's, and what a look says of one
//! left down, hour after hour over one memory.

use std::cell::RefCell;
use std::collections::BTreeMap;
use std::fs;
use std::io;
use std::os::unix::fs::FileTypeExt;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::thread::sleep;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use jiff::tz::TimeZone;
use serde::Deserialize;

use crate::mesh::{Mesh, Presence};
use crate::revive::{self, Gate, Held, Holder, Hosting, Memory, Seen, Verdict};
use crate::watch::down;
use crate::write_whole;

/// What reviving is told: whom to watch and tell, and how a session is
/// started, as the words a login shell runs, before `--session <id>`.
pub struct Reviving {
    pub orchestrator: String,
    pub watcher: Option<String>,
    pub orchestrators: Vec<String>,
    pub skip: Vec<String>,
    pub restart: String,
    pub quests: PathBuf,
}

/// How long a started session has to say it is there.
const COMING_UP: u32 = 120;

/// How many times, 200 ms apart, the sessions' kitty is looked for: its
/// unit starts it again 5 s after it ends, and a session revived meanwhile
/// opens once it is back rather than never.
const DOOR_TRIES: u32 = 100;

/// The words on the command line of a sessions' kitty started before its
/// unit listened, as its single instance.
const OLD_KITTY: &[u8] = b"--instance-group\0pi-sessions";

/// Revive's memory as what was `read` at `path` holds it, and the
/// journal's line where it is lost: none kept yet is no memory and no
/// line; a file that can't be read, or doesn't parse, is no memory
/// either, and is said, so starts counted from none show. One that
/// couldn't be read was taken for none kept yet, and said nothing.
fn remembered(path: &Path, read: io::Result<Vec<u8>>) -> (Memory, Option<String>) {
    let lost = |why: &dyn std::fmt::Display| {
        let line = format!("{}: {why}, so starts count from none", path.display());
        (Memory::default(), Some(line))
    };
    match read {
        Ok(bytes) => match serde_json::from_slice(&bytes) {
            Ok(memory) => (memory, None),
            Err(error) => lost(&error),
        },
        Err(error) if error.kind() == io::ErrorKind::NotFound => (Memory::default(), None),
        Err(error) => lost(&error),
    }
}

/// The wall clock, in seconds.
fn wall() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |since| {
            i64::try_from(since.as_secs()).unwrap_or(i64::MAX)
        })
}

/// The quest of `s` as its record under `quests` has it, read with what
/// was left out of it: a record short a file is one `judge` starts
/// nothing on (see `revive::Quest::short`). None where it names no
/// quest, or its quest's README is missing or can't be read; and none
/// where the quest it names isn't plain, as a quest's id is: a presence
/// is written by its session, and a name holding a path would have a
/// folder outside `quests` read, and named in a line sent as cadence's.
fn recorded(quests: &Path, s: &Seen) -> Option<revive::Quest> {
    let named = s.quest.as_deref().filter(|named| revive::plain(named))?;
    let record = crate::record::read(&quests.join(named)).ok()??;
    Some(revive::Quest {
        short: record.left.first().cloned(),
        ..revive::quest(&record.readme)
    })
}

/// What a record's machine whose name isn't one a machine has is called
/// in what cadence says, as `revive::ODD_HOST` is for a host.
const ODD_MACHINE: &str = "a machine named oddly";

/// The line that says `s` runs on `here` while its quest's record has it
/// on another machine (see `revive::misnamed`), where the day hasn't
/// said it of that session yet: the one sign that this machine is read
/// under another name than its sessions' records give it. A machine so
/// misread starts none of its sessions again, so the day's first such
/// line is put among `defects`, which go to the orchestrator; the rest
/// are for the journal alone, since a room's file that still holds a
/// session carried back here says the same of it and asks nothing.
fn misnamed(
    memory: &mut Memory,
    s: &Seen,
    quest: Option<&revive::Quest>,
    here: &str,
    now: i64,
    defects: &mut Vec<String>,
) -> Option<String> {
    let host = revive::misnamed(s, quest, here)?;
    // A README is written by any session of its quest, so the machine
    // it gives is said only where it reads as a machine's name.
    let host = if host.split('.').all(revive::plain) {
        host
    } else {
        ODD_MACHINE
    };
    if !revive::daily(memory, &format!("named {}", s.session), now) {
        return None;
    }
    let line = format!(
        "{} runs here, yet its quest's record has it on {host}: if that is this machine, \
         which cadence reads as {here}, no session whose record names it is started again.",
        s.address
    );
    if revive::daily(memory, "named, the day's first", now) {
        defects.push(line.clone());
    }
    Some(line)
}

/// Looks once, starting every watched session that died, one at a time,
/// and says what it did in the journal, each line as it happens: a
/// start waits minutes on its session, and a look ended while one
/// waited, or one whose memory couldn't be written, had said none of
/// the lines it gathered to say at its end.
///
/// # Errors
///
/// When its memory can't be written. A line that can't be sent is said
/// in the journal, and is no error.
pub fn revive(
    reviving: &Reviving,
    mesh: &Mesh,
    folder: &Path,
    now: i64,
    send: &dyn Fn(&str, &str, String) -> io::Result<()>,
) -> io::Result<()> {
    if !revive::settled(signed_in(), now) {
        return Ok(());
    }
    let say = |line: &str| println!("{line}");
    let path = folder.join("revive.json");
    let (mut memory, lost) = remembered(&path, fs::read(&path));
    if let Some(line) = lost {
        say(&line);
    }
    let presences = seen(mesh, now);
    let windows = windows();
    let realm = revive::realm_of(&reviving.restart);
    let node = node_holders(realm);
    // The kit's reader, whose name a session's record gives as its machine.
    let here = terminal_kit::environment::machine();
    let mut gathered = Gathered::default();
    let mut starting = Vec::new();
    for s in revive::watched(
        &presences,
        &reviving.orchestrators,
        &reviving.orchestrator,
        &reviving.skip,
    ) {
        if s.running
            && let Some(ws) = windows.iter().find(|w| w.title == s.title).map(|w| w.ws)
        {
            memory.homes.insert(s.session.clone(), ws);
        }
        let quest = recorded(&reviving.quests, s);
        let odd = misnamed(
            &mut memory,
            s,
            quest.as_ref(),
            &here,
            now,
            &mut gathered.defects,
        );
        if let Some(line) = odd {
            say(&line);
        }
        let (_, verdict) = judged(s, quest.as_ref(), node.as_deref(), &here);
        match fate(&mut memory, reviving, s, verdict, now) {
            Fate::Rest => {}
            Fate::Start => starting.push(s),
            Fate::Down(down) => {
                if let Some(line) = gathered.add(down) {
                    say(&line);
                }
            }
        }
    }
    // The node's holders as last read: the look's own, then those each
    // queued session was judged again by, which its dead windows are
    // closed by too. A later read the node didn't answer judges that
    // session by its processes and leaves the last one read standing
    // here: kept as none, a start left the window showing its session
    // dead beside the new one.
    let holders = RefCell::new(node);
    let clock = || wall().max(now);
    let judge = |s: &Seen| {
        let fresh = seen(mesh, clock());
        let node = node_holders(realm);
        let read = reread(&reviving.quests, s, &fresh, node.as_deref(), &here);
        if node.is_some() {
            *holders.borrow_mut() = node;
        }
        read
    };
    let open = |s: &Seen, cwd: &str, hold: &Held, home: Option<u32>| {
        let closed = close_dead(
            &s.session,
            hold,
            holders.borrow().as_deref().unwrap_or_default(),
        );
        let line = start(reviving, mesh, s, cwd, home);
        if closed > 0 {
            format!("{line} It closed {closed} window(s) left showing it dead.")
        } else {
            line
        }
    };
    let hands = Hands {
        send,
        judge: &judge,
        open: &open,
        clock: &clock,
        say: &say,
    };
    act(&mut memory, &path, reviving, &gathered, &starting, &hands)
}

/// How a look's line is sent: to whom, as what kind, and its words.
type Sends<'a> = &'a dyn Fn(&str, &str, String) -> io::Result<()>;

/// How one queued to start is judged again: what holds it, and how it
/// stands.
type Judges<'a> = &'a dyn Fn(&Seen) -> (Held, Verdict);

/// How a session is started in its folder, with what holds it and the
/// workspace its window was last on: the line that says it was.
type Opens<'a> = &'a dyn Fn(&Seen, &str, &Held, Option<u32>) -> String;

/// What a look does on the machine, which a case stands in for: how a
/// line is sent, how one queued to start is judged again, how it is
/// started, what time it is by then, and how the journal is told.
struct Hands<'a> {
    send: Sends<'a>,
    judge: Judges<'a>,
    open: Opens<'a>,
    /// The wall clock, in seconds, never before the look began.
    clock: &'a dyn Fn() -> i64,
    say: &'a dyn Fn(&str),
}

/// What a look does once every watched session is judged: says those
/// left down, starts each of `starting` in turn, and tells of the
/// starts. Each start's line is said in the journal as it returns, so
/// a look ended while a later one waited has said those before it.
/// The look took these steps in its own body, where no case could ask
/// their order.
///
/// Each start is gated and noted at the clock of its own turn. Noted
/// at the time the look began, a start that waited behind others was
/// kept as minutes older than it was, and the time before its session
/// may be started again, which is to give it time to come up, was
/// that much shorter.
///
/// Those left down are said before any is started: a start waits on
/// its session for minutes, and a look ended while one waited had
/// noted its lines as said and sent none.
///
/// Each queued is asked of again just before its own start, as it was
/// when the look judged and started one session in one turn, since the
/// starts ahead of it wait minutes each. The gate is asked again, so a
/// second presence naming a session this look has started is left;
/// started on the gate's first answer, one session ran twice on one
/// log. And it is judged again (`reread` says what that reads anew),
/// so one reopened or ended meanwhile, or found running by its
/// processes, isn't started on what was read before them.
///
/// # Errors
///
/// When the memory can't be written.
fn act(
    memory: &mut Memory,
    path: &Path,
    reviving: &Reviving,
    gathered: &Gathered,
    starting: &[&Seen],
    hands: &Hands,
) -> io::Result<()> {
    tell_down(
        memory,
        path,
        reviving,
        gathered,
        (hands.clock)(),
        hands.send,
    )?;
    let mut told = Vec::new();
    // The sessions this look has started, which the gate alone held
    // while every start was noted at one time: a start that waited
    // past the gate's quiet behind others is still this look's.
    let mut begun: Vec<&str> = Vec::new();
    for &s in starting {
        let at = (hands.clock)();
        if begun.contains(&s.session.as_str()) || revive::gate(memory, &s.session, at) != Gate::Go {
            (hands.say)(&format!(
                "{} died and isn't started this look: the session it names was started by \
                 this look already, under another address.",
                s.address
            ));
            continue;
        }
        let (hold, verdict) = (hands.judge)(s);
        let cwd = match still_died(s, verdict) {
            Ok(cwd) => cwd,
            Err(line) => {
                (hands.say)(&line);
                continue;
            }
        };
        revive::started(memory, &s.session, at);
        begun.push(&s.session);
        write_whole(path, &serde_json::to_string_pretty(memory)?)?;
        let home = memory.homes.get(&s.session).copied();
        let line = (hands.open)(s, &cwd, &hold, home);
        (hands.say)(&line);
        told.extend(tell(reviving, s, &line));
    }
    // What was done this look is said in the journal whether or not its
    // peers could be told.
    let started = revive::Said {
        defects: &[],
        stranded: &[],
        told: &told,
    };
    let watcher = reviving.watcher.as_deref();
    unreached(revive::say(
        &reviving.orchestrator,
        watcher,
        &started,
        hands.send,
    ));
    Ok(())
}

/// What holds `s`, queued to start, and how it stands on the machine
/// `here` just before its own start: by its session's presence among
/// `fresh`, the presences read again (`revive::again`), its quest's
/// record under `quests` read at this call, and `node`, the node's
/// holders read again. The look judged it by its presence and the
/// holders as they stood when it began, so one reopened by hand while
/// a start ahead of it waited, under a holder the look never read or
/// by a word its presence alone holds, was started a second time on
/// its one log.
fn reread(
    quests: &Path,
    s: &Seen,
    fresh: &[Seen],
    node: Option<&[Holder]>,
    here: &str,
) -> (Held, Verdict) {
    let s = revive::again(s, fresh);
    let quest = recorded(quests, s);
    judged(s, quest.as_ref(), node, here)
}

/// What holds `s` and how it stands on the machine `here`, by its
/// quest's record as `quest` has it, by `s` and `node`, its presence
/// and the node's holders as its caller read them, and by the
/// processes that run at this call: whether the pids known of it
/// still run a pi and, where the node went unread, every process.
fn judged(
    s: &Seen,
    quest: Option<&revive::Quest>,
    node: Option<&[Holder]>,
    here: &str,
) -> (Held, Verdict) {
    let hold = revive::holding(s, node, is_pi, is_viewer, |counts| held(&s.session, counts));
    let verdict = revive::judge(s, quest, is_pi, hold.names(), here);
    (hold, verdict)
}

/// The folder to start `s` in, where `verdict`, read again just before
/// its start, still has it died; else the journal's line for why it is
/// left. One left so is said by no line to a peer this look: the next
/// look reads it as it then stands, and says it as any other. The line
/// is the journal's alone, and is to stay so: why one is left may carry
/// words of its quest's README, which any session of the quest writes.
fn still_died(s: &Seen, verdict: Verdict) -> Result<String, String> {
    let why = match verdict {
        Verdict::Died { cwd } => return Ok(cwd),
        Verdict::Alive => "it runs again".to_owned(),
        Verdict::Left(why) | Verdict::Stranded(why) => why,
    };
    Err(format!(
        "{} died and isn't started this look: read again just before its start, {why}.",
        s.address
    ))
}

/// What a look gathered of those left down, to send before any start.
#[derive(Debug, Default)]
struct Gathered {
    /// The lines for the orchestrator alone.
    defects: Vec<String>,
    /// Each line of one left down, with whom it is for.
    stranded: Vec<(String, String)>,
    /// Each session told of as the first of its spell, and the
    /// orchestrators beside it its line is for (see `Down::first`).
    first: Vec<(String, Vec<String>)>,
}

impl Gathered {
    /// Adds what a look says of one left down, giving the journal's
    /// line where it has one: whom its line is for, and those beside
    /// it to note once the lines were sent.
    fn add(&mut self, down: Down) -> Option<String> {
        self.stranded.extend(down.for_whom);
        self.first.extend(down.first);
        down.said
    }
}

/// Keeps `memory` at `path`, sends what `gathered` holds of those left
/// down, and then notes those beside each told of its spell, keeping
/// that too. The hourly marks are kept before a line is sent, so a
/// look ended as it sends says each line once an hour and never every
/// look; the spell's mark only once the lines were sent, and never for
/// one a line of this look didn't reach (`revive::heard`), so a send
/// that failed is tried again the next hour. The look took these steps
/// in its own body, where nothing could ask their order.
///
/// # Errors
///
/// When the memory can't be written, before anything is sent.
fn tell_down(
    memory: &mut Memory,
    path: &Path,
    reviving: &Reviving,
    gathered: &Gathered,
    now: i64,
    send: Sends,
) -> io::Result<()> {
    write_whole(path, &serde_json::to_string_pretty(memory)?)?;
    let down = revive::Said {
        defects: &gathered.defects,
        stranded: &gathered.stranded,
        told: &[],
    };
    let watcher = reviving.watcher.as_deref();
    let unsent = unreached(revive::say(&reviving.orchestrator, watcher, &down, send));
    if revive::heard(memory, &gathered.first, &unsent, now) {
        write_whole(path, &serde_json::to_string_pretty(memory)?)?;
    }
    Ok(())
}

/// Says in the journal each line of a look that couldn't be sent, and
/// gives back the peers they were for.
fn unreached(failed: Vec<(String, io::Error)>) -> Vec<String> {
    failed
        .into_iter()
        .map(|(to, error)| {
            eprintln!("cadence: telling of revivals: {to}: {error}");
            to
        })
        .collect()
}

/// Why a session is left down.
enum Why<'a> {
    /// `revive::judge` strands it, for the reason given.
    Stranded(&'a str),
    /// It died again after this many starts this hour, which is to be
    /// reported now or was already this hour, as `revive::gate` says.
    Dying { starts: usize, report: bool },
}

/// What a look says of a session left down.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Down {
    /// The journal's line, where it has one this look.
    said: Option<String>,
    /// Whom the line is for, where it is told this look.
    for_whom: Vec<(String, String)>,
    /// The session and the orchestrators beside it its line is for as
    /// the first of its spell, where this look tells of the spell
    /// first: what `revive::heard` notes once the lines were sent.
    first: Option<(String, Vec<String>)>,
}

/// What a look does about a watched session.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Fate {
    /// Nothing.
    Rest,
    /// It is to be started again, where it still reads as died just
    /// before its own start (`still_died`).
    Start,
    /// It is left down, and this is said of it.
    Down(Down),
}

/// What is done about `s` at `now`, which `revive::judge` gave
/// `verdict`, and what `memory` keeps of it: one alive is noted up,
/// which ends the spell it was down in once it has stayed up
/// (`revive::up`); one gone and left so has stayed up no time; one
/// that died is to be started where `revive::gate` lets it; one
/// stranded, or dying as it starts, is said (`left_down`). The
/// look took these steps in its own loop, which no case could ask: the
/// order they read and wrote the memory in was held by nothing.
fn fate(memory: &mut Memory, reviving: &Reviving, s: &Seen, verdict: Verdict, now: i64) -> Fate {
    match verdict {
        Verdict::Alive => {
            revive::up(memory, &s.session, now);
            Fate::Rest
        }
        Verdict::Left(_) => {
            // Gone, and left so: it has stayed up no time either, and a
            // host that resumes it begins its ten minutes anew.
            memory.up.remove(s.session.as_str());
            Fate::Rest
        }
        Verdict::Stranded(why) => {
            Fate::Down(left_down(memory, reviving, s, &Why::Stranded(&why), now))
        }
        Verdict::Died { .. } => {
            // Down, whatever is done about it: it has stayed up no time.
            memory.up.remove(&s.session);
            match revive::gate(memory, &s.session, now) {
                Gate::Go => Fate::Start,
                Gate::TooSoon(_) => Fate::Rest,
                Gate::Defect { starts, report } => {
                    let why = Why::Dying { starts, report };
                    Fate::Down(left_down(memory, reviving, s, &why, now))
                }
            }
        }
    }
}

/// What is said of `s`, left down at `now` for `why`, and whom it is
/// for. One stranded is said once an hour, gathered for each peer as
/// starts are, to whoever can bring it back: on 18 November a host
/// left down would otherwise have left its sessions down unsaid. One
/// dying as it starts is told once an hour too, and the journal has its
/// line every look. Whether those beside it are still to hear of the
/// spell is asked before the hour is noted as said, and every look it
/// is down, which is what keeps the spell (`revive::untold`).
fn left_down(memory: &mut Memory, reviving: &Reviving, s: &Seen, why: &Why, now: i64) -> Down {
    let first = revive::untold(memory, &s.session, now);
    let (line, for_whom, told, journal) = match *why {
        Why::Stranded(why) => {
            let line = format!("{} died and is left down, since {why}.", s.address);
            let for_whom = tell_of_down(reviving, s, &line, first);
            let told = revive::strand(memory, &s.session, now);
            (line, for_whom, told, told)
        }
        Why::Dying { starts, report } => {
            let (line, for_whom) = dying(reviving, s, starts, first);
            if report {
                memory.defects.insert(s.session.clone(), now / 3600);
            }
            (line, for_whom, report, true)
        }
    };
    if !told {
        return Down {
            said: journal.then_some(line),
            for_whom: Vec::new(),
            first: None,
        };
    }
    // Those the hourly line is for hear every hour, so only the others
    // are told once a spell.
    let hourly = tell_of_down(reviving, s, &line, false);
    let beside = for_whom
        .iter()
        .map(|(to, _)| to)
        .filter(|&to| !hourly.iter().any(|(peer, _)| peer == to))
        .cloned()
        .collect();
    Down {
        said: Some(line),
        first: first.then(|| (s.session.clone(), beside)),
        for_whom,
    }
}

/// Whom `line`, of `s` started again, is for: the orchestrator, the session's
/// own orchestrator, and the watcher, each once. The session hears only
/// where it is that orchestrator, and never as its own watcher.
/// A presence that writes its orchestrator as empty words names nobody
/// (`Seen::led_by`), and neither does a machine set empty words: a line
/// to no address is written without error and read by no one.
fn tell(reviving: &Reviving, s: &Seen, line: &str) -> Vec<(String, String)> {
    let watcher = reviving.watcher.as_deref().filter(|&w| w != s.address);
    let mut told: Vec<(String, String)> = Vec::new();
    for to in [Some(reviving.orchestrator.as_str()), s.led_by(), watcher]
        .into_iter()
        .flatten()
        .filter(|to| !to.trim().is_empty())
    {
        if !told.iter().any(|(peer, _)| peer == to) {
            told.push((to.to_owned(), line.to_owned()));
        }
    }
    told
}

/// What is said of `s`, which died again after `starts` starts this
/// hour, and whom it is for: those a session left down is told to
/// (`tell_of_down`), in the `first` hour it is said in or a later one.
/// It went to the orchestrator alone, which for the orchestrator itself
/// was the one session sure not to read it, with its watcher and the
/// session's own orchestrator hearing nothing.
fn dying(
    reviving: &Reviving,
    s: &Seen,
    starts: usize,
    first: bool,
) -> (String, Vec<(String, String)>) {
    let line = format!(
        "{} died again after {starts} starts this hour, so it is left down: something kills \
         it as it starts.",
        s.address
    );
    let for_whom = tell_of_down(reviving, s, &line, first);
    (line, for_whom)
}

/// Whom `line`, of `s` left down, is for: those `tell` names. For the
/// orchestrator itself that keeps its own address, as it always did:
/// it is down and hears nothing now, but reads the line at its next
/// start. The orchestrators named beside it hear as well, each once,
/// whatever watcher is set: a watcher in the host that went down with
/// it reads nothing, and one beside it may be the only session that
/// can bring the host back. That is in the `first` hour of the spell
/// it is down in (`revive::untold`) and no later one: the line is said
/// again each hour it stays down, a line sent starts a parked session,
/// and one beside it parked on purpose would be started every hour of
/// a night to read what it has had. The hourly copy stays the
/// watcher's and its own. They hear too, and each hour as ever, of a
/// session `tell` names nobody for, or nobody but itself, as on a
/// machine set empty words as its orchestrator: a line to the session
/// that is down alone is read by no one while it is. With none named
/// beside it either, the journal alone is told, and no line is written
/// to an empty address.
fn tell_of_down(reviving: &Reviving, s: &Seen, line: &str, first: bool) -> Vec<(String, String)> {
    let mut told = tell(reviving, s, line);
    let itself_alone = told.iter().all(|(to, _)| *to == s.address);
    if itself_alone || (first && s.address == reviving.orchestrator) {
        for to in &reviving.orchestrators {
            let other = !to.trim().is_empty() && *to != s.address;
            if other && !told.iter().any(|(peer, _)| peer == to) {
                told.push((to.clone(), line.to_owned()));
            }
        }
    }
    told
}

/// Starts the session in a terminal of its own, held as the restart
/// words say, waits for it to say it is there, and puts its window back
/// on the workspace it was last seen on.
fn start(reviving: &Reviving, mesh: &Mesh, s: &Seen, cwd: &str, home: Option<u32>) -> String {
    let words = format!("exec {} --session {}", reviving.restart, s.session);
    let opened = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |since| since.as_millis());
    let runtime = PathBuf::from(std::env::var_os("XDG_RUNTIME_DIR").unwrap_or_default());
    let processes = unit_processes(&runtime);
    let mut found = door(&runtime, &processes, Path::new("/proc"));
    for _ in 1..DOOR_TRIES {
        if found.is_some() {
            break;
        }
        sleep(Duration::from_millis(200));
        found = door(&runtime, &processes, Path::new("/proc"));
    }
    let Some(door) = found else {
        return format!(
            "{} died, and there is no sessions kitty to start it again in.",
            s.address
        );
    };
    let started = terminal(cwd, &words, &format!("pi-spawned.{opened}"), &door).status();
    if !started.is_ok_and(|s| s.success()) {
        return format!("{} died, and starting it again failed.", s.address);
    }
    let old = s.at.clone();
    let mut back = None;
    for _ in 0..COMING_UP {
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0, |since| i64::try_from(since.as_secs()).unwrap_or(0));
        back = seen(mesh, now)
            .into_iter()
            .find(|n| n.session == s.session && n.running && n.at != old);
        if back.is_some() {
            break;
        }
        sleep(Duration::from_secs(1));
    }
    let Some(back) = back else {
        return format!(
            "{} died; started again, but it didn't say it was there within 2 min.",
            s.address
        );
    };
    let mut place = String::from("its window not found");
    for _ in 0..30 {
        if let Some(w) = windows().into_iter().find(|w| w.title == back.title) {
            let ws = home.unwrap_or(w.ws);
            if ws != w.ws {
                let _ = Command::new("niri")
                    .args(["msg", "action", "move-window-to-workspace", "--window-id"])
                    .args([&w.id.to_string(), "--focus", "false", &ws.to_string()])
                    .status();
            }
            place = format!("its window on workspace {ws}");
            break;
        }
        sleep(Duration::from_secs(1));
    }
    format!("{} died; started again on its own log, {place}.", s.address)
}

/// The command that opens a revived session's terminal, running `words`
/// in `cwd`, as a window of the sessions' own kitty with the app id
/// `class`. Its own unit under the agents' slice, and a class niri opens
/// unfocused, so nothing typed lands in it. Its process is told the same
/// class in `MYCELIUM_APP_ID`, as Sessions.qml's inSessions tells its
/// own: one kitty draws every session's window, so the jobs-sorter and
/// the swap-in can find a window's scope only by the class its pi says.
/// On 11 November 48 of 58 pi windows had been opened as the bare
/// pi-spawned with no such word, so neither helped them. `class` takes a
/// number, the time it opened in milliseconds, so no two windows share
/// one; Sessions.qml counts on from the time its shell started.
fn terminal(cwd: &str, words: &str, class: &str, door: &Door) -> Command {
    if let Door::Socket(socket) = door {
        let mut command = Command::new("kitten");
        command
            .args(["@", "--to", &format!("unix:{}", socket.display()), "launch"])
            .args(["--type=os-window", "--os-window-class", class, "--cwd", cwd])
            .args(["--env", &format!("MYCELIUM_APP_ID={class}")])
            .args(["zsh", "-lic", words]);
        return command;
    }
    let mut command = Command::new("systemd-run");
    command
        .args([
            "--user",
            "--slice=agents.slice",
            "--collect",
            "--quiet",
            "--",
        ])
        .args(["env", &format!("MYCELIUM_APP_ID={class}")])
        .args(["kitty", "-1", "--instance-group", "pi-sessions"])
        .args(["--class", class, "--directory", cwd])
        .args(["zsh", "-lic", words]);
    command
}

/// How a window is asked of the sessions' kitty, as the shell's
/// modules/quickshell/opens-in-sessions.sh asks it: over its remote-control socket in a runtime folder
/// only the login opens, never through kitty's single instance, whose
/// name any program could take first and so be handed the window. A kitty
/// started before its unit listened is reached the old way until the next
/// login, but only while the unit's own cgroup holds that old kitty: a new
/// one sits there before its socket exists, and holds no instance.
#[derive(Debug, PartialEq, Eq)]
enum Door {
    Socket(PathBuf),
    Instance,
}

/// The door to the sessions' kitty: its socket under `runtime` when it is
/// there, its single instance while `processes` (its unit's cgroup.procs)
/// lists a kitty started as that instance, as its command line under
/// `proc` says, and none otherwise, so a window is never opened in a kitty
/// that could be anyone's.
fn door(runtime: &Path, processes: &Path, proc: &Path) -> Option<Door> {
    let socket = runtime.join("pi-sessions/kitty.sock");
    if fs::metadata(&socket).is_ok_and(|found| found.file_type().is_socket()) {
        return Some(Door::Socket(socket));
    }
    let listed = fs::read_to_string(processes).ok()?;
    listed
        .split_whitespace()
        .any(|pid| {
            fs::read(proc.join(pid).join("cmdline"))
                .is_ok_and(|line| line.windows(OLD_KITTY.len()).any(|w| w == OLD_KITTY))
        })
        .then_some(Door::Instance)
}

/// The sessions kitty unit's cgroup.procs, by the login's uid, which its
/// runtime folder is named by.
fn unit_processes(runtime: &Path) -> PathBuf {
    let uid = runtime.file_name().unwrap_or_default().to_string_lossy();
    PathBuf::from(format!(
        "/sys/fs/cgroup/user.slice/user-{uid}.slice/user@{uid}.service/agents.slice/sessions-kitty.service/cgroup.procs"
    ))
}

/// Every session's presence, with whether its process runs.
fn seen(mesh: &Mesh, now: i64) -> Vec<Seen> {
    // A boot that can't be read leaves every session ended with one, so
    // nothing is reopened that Joel didn't ask for.
    let boot = fs::read_to_string("/proc/sys/kernel/random/boot_id")
        .ok()
        .map(|id| id.trim().to_owned());
    let zone = TimeZone::system();
    let records = mesh.root.join("quest-workflow/sessions");
    // A host's unit is asked once a look, and only for a session that
    // doesn't run.
    let rosters = mesh.rostered(now);
    let mut hosts_back: BTreeMap<String, bool> = BTreeMap::new();
    let mut hosting = |p: &Presence, running: bool| -> Option<Hosting> {
        revive::hosting(&rosters, &p.session, p.host(), |host| {
            running
                || *hosts_back
                    .entry(host.to_owned())
                    .or_insert_with(|| host_back(host))
        })
    };
    mesh.all()
        .into_iter()
        .filter_map(|p: Presence| {
            let address = revive::address(&p.addresses)?.to_owned();
            let orchestrates = p
                .groups
                .iter()
                .any(|g| g.eq_ignore_ascii_case(&format!("#orchestration/{address}")));
            let ended = fs::read_to_string(records.join(format!("{}.json", p.session)))
                .ok()
                .and_then(|record| revive::ended_on_purpose(&record, &zone));
            let running = p.runs(is_pi, is_host);
            Some(Seen {
                orchestrates,
                ended,
                this_boot: boot.is_some()
                    && p.owner.as_ref().and_then(|o| o.boot_id.as_ref()) == boot.as_ref(),
                running,
                parked: p.state == "parked" || mesh.is_parked(&p.session),
                hosted: hosting(&p, running),
                address,
                orchestrated_by: p.orchestrated_by,
                quest: p.quest,
                title: p.title,
                at: p.at.to_string(),
                session: p.session,
            })
        })
        .collect()
}

/// Whether `pid` is a pi, rather than gone or reused by another program.
pub fn is_pi(pid: u32) -> bool {
    fs::read_to_string(format!("/proc/{pid}/comm")).is_ok_and(|c| c.trim() == "pi")
}

/// Whether `pid` is a shared pi host, rather than gone or reused by
/// another program.
pub fn is_host(pid: u32) -> bool {
    fs::read(format!("/proc/{pid}/cmdline")).is_ok_and(|line| hosts(&line))
}

/// Whether a command line, its words split by NUL, is a shared pi host's:
/// node running the harness's `scripts/pi-host.mjs`, the entry its unit
/// starts, or `scripts/pi-host.ts`, the one a host started before it
/// keeps until it next starts.
fn hosts(line: &[u8]) -> bool {
    line.split(|&b| b == 0)
        .any(|arg| arg.ends_with(b"/scripts/pi-host.mjs") || arg.ends_with(b"/scripts/pi-host.ts"))
}

/// What the machine's node holds, by `mycelium holds`, or none when it
/// doesn't answer within the deadline every ask of a node keeps, so a
/// node stalled on a peer can't hold the tick before its watches run.
/// Why it didn't answer is said, since a session is then judged held by
/// the processes here alone.
fn node_holders(realm: Option<&str>) -> Option<Vec<Holder>> {
    let args = match realm {
        Some(realm) => vec!["--realm", realm, "holds"],
        None => vec!["holds"],
    };
    let said = down::answer("mycelium", &args, down::ASK_WITHIN)
        .map_err(|error| {
            let whose = match realm {
                Some(realm) => format!("the {realm} realm's"),
                None => "the node's".to_owned(),
            };
            println!(
                "{whose} holds unread, so a session's holders are read from processes: {error}"
            );
        })
        .ok()?;
    Some(revive::holders(&said))
}

/// Closes every kitty window left showing `session` dead before it is
/// started again, so a restart replaces its window rather than adding one
/// beside it, as the harness does when it reopens a session: the windows
/// of its holders whose pi is gone, and those the harness marked as the
/// session's with no pi left under them. Says how many it closed.
fn close_dead(session: &str, hold: &Held, holders: &[Holder]) -> usize {
    let kitty = |w: &&revive::HeldWindow| w.terminal == "kitty";
    let mut dead: Vec<(String, String)> = match hold {
        Held::Dead(windows) => windows
            .iter()
            .filter(kitty)
            .map(|w| (w.within.clone(), w.id.clone()))
            .collect(),
        _ => Vec::new(),
    };
    let sockets: std::collections::BTreeSet<&str> = holders
        .iter()
        .flat_map(|h| &h.windows)
        .filter(kitty)
        .map(|w| w.within.as_str())
        .collect();
    for within in sockets {
        let Some(listing) = Command::new("kitty")
            .args(["@", "--to", within, "ls"])
            .output()
            .ok()
            .filter(|o| o.status.success())
            .and_then(|o| serde_json::from_slice(&o.stdout).ok())
        else {
            continue;
        };
        for (id, pid) in revive::marked(&listing, session) {
            if !pid.is_some_and(pi_under) {
                dead.push((within.to_owned(), id));
            }
        }
    }
    dead.sort();
    dead.dedup();
    dead.iter()
        .filter(|(within, id)| {
            Command::new("kitty")
                .args(["@", "--to", within, "close-window", "--match"])
                .arg(format!("id:{id}"))
                .status()
                .is_ok_and(|s| s.success())
        })
        .count()
}

/// Whether `pid` shows a session, for a marked window's process as
/// `close_dead` checks it (`pi_under`): a pi, or a viewer of one a host
/// runs. A window handed into a host keeps its session's mark, and its
/// holder runs the viewer, not pi, so counting only a pi would close the
/// window Joel reads a hosted session in whenever its host restarts.
/// Whether a holder keeps its session running is `revive::holding`'s,
/// where a hosted session's viewer counts for nothing.
fn lives(pid: u32) -> bool {
    is_pi(pid) || is_viewer(pid)
}

/// Whether `pid` runs a hosted session's viewer, and nothing else.
fn is_viewer(pid: u32) -> bool {
    fs::read(format!("/proc/{pid}/cmdline")).is_ok_and(|line| views(&line))
}

/// Whether a command line, its words split by NUL, is a hosted session's
/// viewer (`revive::views`).
fn views(line: &[u8]) -> bool {
    revive::views(&line.split(|&b| b == 0).collect::<Vec<_>>())
}

/// Whether a pi, or a hosted session's viewer, runs at or below `pid`.
fn pi_under(pid: u32) -> bool {
    let mut queue = vec![pid];
    let mut seen = std::collections::BTreeSet::new();
    while let Some(at) = queue.pop() {
        if !seen.insert(at) {
            continue;
        }
        if lives(at) {
            return true;
        }
        let Ok(tasks) = fs::read_dir(format!("/proc/{at}/task")) else {
            continue;
        };
        for task in tasks.filter_map(Result::ok) {
            let children = fs::read_to_string(task.path().join("children")).unwrap_or_default();
            queue.extend(
                children
                    .split_whitespace()
                    .filter_map(|c| c.parse::<u32>().ok()),
            );
        }
    }
    false
}

/// Whether a process here that `counts` holds `session`, naming it after
/// `--session` on its command line, as a holder does (`revive::holding`
/// says which count). A holder whose pi parked has no pi under it, and
/// waits for a key in its own window to start it, so a second one
/// started elsewhere would write the same log.
fn held(session: &str, counts: &dyn Fn(u32) -> bool) -> bool {
    let Ok(procs) = fs::read_dir("/proc") else {
        return false;
    };
    procs
        .filter_map(Result::ok)
        .filter_map(|e| e.file_name().to_str()?.parse::<u32>().ok())
        .filter(|&pid| counts(pid))
        .filter_map(|pid| fs::read(format!("/proc/{pid}/cmdline")).ok())
        .any(|line| {
            let words: Vec<&[u8]> = line.split(|&b| b == 0).collect();
            words.windows(2).any(|pair| {
                matches!(pair[0], b"--session" | b"--session-id")
                    && String::from_utf8_lossy(pair[1]).contains(session)
            })
        })
}

/// Whether the pi host `host` runs or is coming back, by its unit,
/// `pi-host-<host>.service`. One that can't be asked is taken as down,
/// so its sessions are told of rather than left unsaid.
fn host_back(host: &str) -> bool {
    let unit = format!("pi-host-{host}.service");
    let ask = |args: &[&str]| {
        Command::new("systemctl")
            .arg("--user")
            .args(args)
            .arg(&unit)
            .output()
            .map(|out| String::from_utf8_lossy(&out.stdout).into_owned())
    };
    let (Ok(state), Ok(jobs)) = (
        ask(&["show", "-p", "ActiveState", "--value"]),
        ask(&["list-jobs", "--no-legend"]),
    ) else {
        return false;
    };
    revive::back(state.trim(), &jobs)
}

/// When the graphical session began, if it has: until then there is no
/// desktop to open a window on.
fn signed_in() -> Option<i64> {
    let out = Command::new("systemctl")
        .args([
            "--user",
            "show",
            "--timestamp=unix",
            "graphical-session.target",
        ])
        .args(["-p", "ActiveState", "-p", "ActiveEnterTimestamp"])
        .output()
        .ok()?;
    let shown = String::from_utf8_lossy(&out.stdout).into_owned();
    if !shown.lines().any(|l| l == "ActiveState=active") {
        return None;
    }
    shown
        .lines()
        .find_map(|l| l.strip_prefix("ActiveEnterTimestamp=@"))?
        .trim()
        .parse()
        .ok()
}

struct Window {
    id: u64,
    title: String,
    ws: u32,
}

#[derive(Deserialize)]
struct NiriWindow {
    id: u64,
    #[serde(default)]
    title: Option<String>,
    workspace_id: Option<u64>,
}

#[derive(Deserialize)]
struct NiriWorkspace {
    id: u64,
    idx: u32,
}

/// niri's windows, with the index of the workspace each is on, which is
/// what moving a window takes.
fn windows() -> Vec<Window> {
    let ask = |what: &str| {
        Command::new("niri")
            .args(["msg", "-j", what])
            .output()
            .ok()
            .filter(|o| o.status.success())
            .map(|o| o.stdout)
    };
    let workspaces: Vec<NiriWorkspace> = ask("workspaces")
        .and_then(|b| serde_json::from_slice(&b).ok())
        .unwrap_or_default();
    let windows: Vec<NiriWindow> = ask("windows")
        .and_then(|b| serde_json::from_slice(&b).ok())
        .unwrap_or_default();
    windows
        .into_iter()
        .filter_map(|w| {
            let ws = workspaces.iter().find(|s| Some(s.id) == w.workspace_id)?;
            Some(Window {
                id: w.id,
                title: w.title?,
                ws: ws.idx,
            })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_host_is_known_by_either_entry() {
        for host in [
            b"node\0--disable-sigusr1\0/h/agentic-harness.pi/scripts/pi-host.mjs\0attended\0"
                .as_slice(),
            b"node\0/h/agentic-harness.pi/scripts/pi-host.ts\0background\0",
        ] {
            assert!(
                hosts(host),
                "a host not counted as one: {}",
                String::from_utf8_lossy(host)
            );
        }
        for other in [
            b"node\0/h/agentic-harness.pi/scripts/host-join.ts\0--session\0s\0".as_slice(),
            b"node\0/h/agentic-harness.pi/scripts/not-pi-host.mjs\0",
            b"vim\0scripts/pi-host.mjs\0",
        ] {
            assert!(
                !hosts(other),
                "not a host, yet counted as one: {}",
                String::from_utf8_lossy(other)
            );
        }
    }

    #[test]
    fn a_hosted_sessions_viewer_counts_as_showing_it() {
        for viewer in [
            b"node\0/h/agentic-harness.pi/scripts/host-join.ts\0--session\0s\0".as_slice(),
            b"/nix/store/x-mycelium/bin/mycelium\0attach\0s\0",
            b"/nix/store/x-mycelium/bin/mycelium\0holds\0s\0attach\0",
            // As the launcher titles every viewer's window first.
            b"sh\0-c\0printf t; exec \"$@\"\0Reef\0mycelium\0--realm\0h\0attach\0--session\0s\0",
        ] {
            assert!(
                views(viewer),
                "a viewer counted as dead: {}",
                String::from_utf8_lossy(viewer)
            );
        }
        for other in [
            b"node\0/h/agentic-harness.pi/scripts/pi-host.ts\0".as_slice(),
            b"zsh\0-c\0mycelium attach s\0",
            b"/bin/mycelium\0held\0",
            b"/bin/mycelium\0holds\0",
        ] {
            assert!(
                !views(other),
                "not a viewer, yet counted as one: {}",
                String::from_utf8_lossy(other)
            );
        }
    }

    #[test]
    fn a_revived_window_and_its_pi_say_the_same_numbered_class() {
        let command = terminal(
            "/home/j",
            "exec pi --session s",
            "pi-spawned.42",
            &Door::Instance,
        );
        let args: Vec<_> = command
            .get_args()
            .map(|arg| arg.to_string_lossy().into_owned())
            .collect();
        let class = args.iter().position(|arg| arg == "--class");
        assert_eq!(
            class.and_then(|at| args.get(at + 1)).map(String::as_str),
            Some("pi-spawned.42"),
            "the window isn't opened with its own class: {args:?}"
        );
        let env = args.iter().position(|arg| arg == "env");
        let kitty = args.iter().position(|arg| arg == "kitty");
        assert!(
            env.is_some_and(|at| args.get(at + 1).map(String::as_str)
                == Some("MYCELIUM_APP_ID=pi-spawned.42")
                && kitty == Some(at + 2)),
            "its kitty isn't told the class in MYCELIUM_APP_ID: {args:?}"
        );
    }

    #[test]
    fn a_revived_window_is_asked_of_the_sessions_kittys_socket_with_only_its_class() {
        let socket = PathBuf::from("/run/user/1000/pi-sessions/kitty.sock");
        let command = terminal(
            "/home/j",
            "exec pi --session s",
            "pi-spawned.42",
            &Door::Socket(socket),
        );
        let args: Vec<_> = command
            .get_args()
            .map(|arg| arg.to_string_lossy().into_owned())
            .collect();
        assert_eq!(
            (command.get_program().to_string_lossy().into_owned(), args),
            (
                "kitten".to_owned(),
                [
                    "@",
                    "--to",
                    "unix:/run/user/1000/pi-sessions/kitty.sock",
                    "launch",
                    "--type=os-window",
                    "--os-window-class",
                    "pi-spawned.42",
                    "--cwd",
                    "/home/j",
                    "--env",
                    "MYCELIUM_APP_ID=pi-spawned.42",
                    "zsh",
                    "-lic",
                    "exec pi --session s",
                ]
                .map(String::from)
                .to_vec()
            ),
            "the window isn't asked of the socket with its class alone"
        );
    }

    #[test]
    fn the_sessions_kitty_is_reached_by_its_socket_then_its_running_unit_and_never_otherwise() {
        let runtime = tempfile::tempdir().expect("a runtime folder to stand in");
        let proc = runtime.path().join("proc");
        let processes = runtime.path().join("cgroup.procs");
        fs::write(&processes, "").expect("an empty cgroup to stand in");
        assert_eq!(
            door(runtime.path(), &processes, &proc),
            None,
            "with no socket and its unit stopped, whoever holds the instance could be anyone"
        );
        assert_eq!(
            door(runtime.path(), &runtime.path().join("missing"), &proc),
            None,
            "with no unit at all, there is no sessions kitty"
        );
        fs::create_dir_all(proc.join("3273")).expect("a starting kitty's folder");
        fs::write(
            proc.join("3273/cmdline"),
            b"kitty\0--listen-on\0unix:/run/user/1000/pi-sessions/kitty.sock\0",
        )
        .expect("a starting kitty to stand in");
        fs::write(&processes, "3273\n").expect("a unit starting again to stand in");
        assert_eq!(
            door(runtime.path(), &processes, &proc),
            None,
            "a kitty starting before its socket exists holds no instance to be reached by"
        );
        fs::create_dir_all(proc.join("3272")).expect("an old kitty's folder");
        fs::write(
            proc.join("3272/cmdline"),
            b"kitty\0-1\0--instance-group\0pi-sessions\0--class\0pi-sessions-kept\0",
        )
        .expect("an old kitty to stand in");
        fs::write(&processes, "3272\n").expect("a running unit to stand in");
        assert_eq!(
            door(runtime.path(), &processes, &proc),
            Some(Door::Instance),
            "a unit that runs from before it listened is reached by its instance"
        );
        let socket = runtime.path().join("pi-sessions/kitty.sock");
        fs::create_dir_all(socket.parent().expect("its folder")).expect("its folder made");
        let _listening = std::os::unix::net::UnixListener::bind(&socket).expect("a socket");
        assert_eq!(
            door(runtime.path(), &processes, &proc),
            Some(Door::Socket(socket)),
            "a kitty that listens is reached by its socket"
        );
    }

    #[test]
    fn the_sessions_kitty_units_cgroup_is_found_by_the_logins_uid() {
        assert_eq!(
            unit_processes(Path::new("/run/user/1000")),
            PathBuf::from(
                "/sys/fs/cgroup/user.slice/user-1000.slice/user@1000.service/agents.slice/sessions-kitty.service/cgroup.procs"
            ),
            "the cgroup isn't the sessions kitty unit's"
        );
    }

    /// A session that runs here, of this boot, on the quest `named`.
    fn of(named: &str) -> Seen {
        Seen {
            address: "ADDR01".into(),
            session: "one".into(),
            orchestrated_by: None,
            quest: Some(named.into()),
            title: String::new(),
            at: "1".into(),
            running: true,
            parked: false,
            this_boot: true,
            orchestrates: false,
            ended: None,
            hosted: None,
        }
    }

    /// A machine whose orchestrator is TOP, reviving `orchestrators`.
    fn beside(orchestrators: &[&str], watcher: Option<&str>) -> Reviving {
        Reviving {
            orchestrator: "TOP".into(),
            watcher: watcher.map(str::to_owned),
            orchestrators: orchestrators.iter().map(|&o| o.to_owned()).collect(),
            skip: Vec::new(),
            restart: String::new(),
            quests: PathBuf::new(),
        }
    }

    /// A session at `address`, led by `by`.
    fn at(address: &str, by: Option<&str>) -> Seen {
        Seen {
            address: address.into(),
            orchestrated_by: by.map(str::to_owned),
            ..of("Q")
        }
    }

    /// The addresses a line is for, in order.
    fn to(told: Vec<(String, String)>) -> Vec<String> {
        told.into_iter().map(|(to, _)| to).collect()
    }

    /// Whom `line`, of `s` newly left down, is for: the first hour's
    /// telling, which the cases below ask of unless they say a later.
    fn tell_of_down(reviving: &Reviving, s: &Seen, line: &str) -> Vec<(String, String)> {
        super::tell_of_down(reviving, s, line, true)
    }

    /// A session left down hears nothing, so its line goes to those
    /// above it. The orchestrator itself keeps its own copy, to read at
    /// its next start, and the orchestrators beside it hear whatever
    /// watcher is set, since one in the host that went down reads
    /// nothing. One only named beside it is told to those above it.
    #[test]
    fn a_session_left_down_is_told_to_those_above_and_the_orchestrator_to_itself_too() {
        let reviving = |watcher: Option<&str>| beside(&["TOP", "NEXT"], watcher);
        let (top, led) = (at("TOP", None), at("ADDR01", Some("LEAD")));
        assert_eq!(
            [
                to(tell_of_down(&reviving(None), &top, "down")),
                to(tell_of_down(&reviving(Some("WATCH")), &top, "down")),
                to(tell_of_down(&reviving(Some("TOP")), &top, "down")),
                to(tell_of_down(&reviving(Some("WATCH")), &led, "down")),
                to(tell_of_down(&reviving(None), &at("NEXT", None), "down")),
            ],
            [
                vec!["TOP".to_owned(), "NEXT".to_owned()],
                vec!["TOP".to_owned(), "WATCH".to_owned(), "NEXT".to_owned()],
                vec!["TOP".to_owned(), "NEXT".to_owned()],
                vec!["TOP".to_owned(), "LEAD".to_owned(), "WATCH".to_owned()],
                vec!["TOP".to_owned()],
            ],
            "the orchestrator left down lost its own copy or those beside it, or one left \
             down wasn't told to those above it alone"
        );
        assert_eq!(
            tell_of_down(&reviving(None), &top, "down"),
            [
                ("TOP".to_owned(), "down".to_owned()),
                ("NEXT".to_owned(), "down".to_owned())
            ],
            "those beside it weren't sent the line itself"
        );
        // Past the hour it was first said in, the hourly copy is its
        // watcher's and its own: those beside it have heard, and one
        // parked would be started by each hour's line. Where the line
        // would reach nobody but the one that is down, they hear as ever.
        let later =
            |reviving: &Reviving, s: &Seen| to(super::tell_of_down(reviving, s, "down", false));
        assert_eq!(
            [
                later(&reviving(Some("WATCH")), &top),
                later(&reviving(None), &top),
                later(&reviving(Some("TOP")), &top),
                later(&reviving(Some("WATCH")), &led),
            ],
            [
                vec!["TOP".to_owned(), "WATCH".to_owned()],
                vec!["TOP".to_owned(), "NEXT".to_owned()],
                vec!["TOP".to_owned(), "NEXT".to_owned()],
                vec!["TOP".to_owned(), "LEAD".to_owned(), "WATCH".to_owned()],
            ],
            "an hour on, those beside an orchestrator still down heard again though its \
             watcher did, or didn't where nobody else would read the line"
        );
        let (_, again) = dying(&reviving(Some("WATCH")), &top, 3, false);
        assert_eq!(
            to(again),
            ["TOP", "WATCH"],
            "an hour on, one still dying as it starts was told to those beside it again"
        );
        // One that died again as it started is told to the same.
        let (line, for_whom) = dying(&reviving(Some("WATCH")), &top, 3, true);
        assert_eq!(
            (line.as_str(), to(for_whom.clone())),
            (
                "TOP died again after 3 starts this hour, so it is left down: something \
                 kills it as it starts.",
                vec!["TOP".to_owned(), "WATCH".to_owned(), "NEXT".to_owned()]
            ),
            "one that dies as it starts wasn't told as one left down is"
        );
        assert!(
            for_whom.iter().all(|(_, text)| *text == line),
            "one that dies as it starts wasn't told in the line the journal has"
        );
        // One started again hears of its own start, as before.
        assert_eq!(
            to(tell(&reviving(None), &top, "started")),
            ["TOP"],
            "an orchestrator started again no longer hears of it"
        );
    }

    /// A line is written to an address without error whoever reads it,
    /// so none goes to empty words, which a presence or a machine's
    /// settings may hold, or to one address twice, which counts one
    /// session as two; where nobody is named at all, nobody is told.
    #[test]
    fn a_line_of_one_left_down_goes_to_no_empty_address_and_to_none_twice() {
        let reviving = |watcher: Option<&str>| beside(&["TOP", "NEXT"], watcher);
        let (top, unled) = (at("TOP", None), at("TOP", Some("")));
        let unset = |orchestrators: &[&str], watcher: Option<&str>| Reviving {
            orchestrator: String::new(),
            ..beside(orchestrators, watcher)
        };
        assert_eq!(
            [
                to(tell_of_down(&beside(&[], None), &top, "down")),
                to(tell_of_down(&beside(&["TOP"], Some("TOP")), &top, "down")),
                to(tell_of_down(&beside(&["", " ", "TOP"], None), &top, "down")),
                to(tell_of_down(&beside(&["TOP"], Some("")), &top, "down")),
                to(tell_of_down(&reviving(None), &unled, "down")),
                to(tell(&reviving(None), &unled, "started")),
                to(tell(&reviving(None), &at("TOP", Some(" ")), "started")),
                to(tell_of_down(
                    &beside(&["NEXT", "TOP", "NEXT"], None),
                    &top,
                    "down"
                )),
                to(tell_of_down(
                    &beside(&["WATCH", "NEXT"], Some("WATCH")),
                    &top,
                    "down"
                )),
            ],
            [
                vec!["TOP".to_owned()],
                vec!["TOP".to_owned()],
                vec!["TOP".to_owned()],
                vec!["TOP".to_owned()],
                vec!["TOP".to_owned(), "NEXT".to_owned()],
                vec!["TOP".to_owned()],
                vec!["TOP".to_owned()],
                vec!["TOP".to_owned(), "NEXT".to_owned()],
                vec!["TOP".to_owned(), "WATCH".to_owned(), "NEXT".to_owned()],
            ],
            "a line went to empty words or to one address twice"
        );
        // A machine set empty words as its orchestrator.
        let led = at("ADDR01", Some("LEAD"));
        assert_eq!(
            [
                to(tell_of_down(
                    &unset(&["TOP", "NEXT"], Some("WATCH")),
                    &led,
                    "down"
                )),
                to(tell_of_down(
                    &unset(&["TOP", "NEXT"], None),
                    &at("ADDR01", None),
                    "down"
                )),
                to(tell_of_down(&unset(&[], None), &at("ADDR01", None), "down")),
                to(tell_of_down(&unset(&[], None), &at("", None), "down")),
                to(tell_of_down(
                    &unset(&["SELF", "NEXT"], None),
                    &at("SELF", Some("SELF")),
                    "down"
                )),
            ],
            [
                vec!["LEAD".to_owned(), "WATCH".to_owned()],
                vec!["TOP".to_owned(), "NEXT".to_owned()],
                Vec::new(),
                Vec::new(),
                vec!["SELF".to_owned(), "NEXT".to_owned()],
            ],
            "with empty words set as the orchestrator, a line went to no address, or one \
             nobody but itself is named for wasn't told to the orchestrators beside it"
        );
    }

    /// Whom a look's line of a session is for, and the orchestrators
    /// beside it told as the first of its spell, where it is the first:
    /// nobody and none where the look tells nothing of it.
    fn told(fate: Fate) -> (Vec<String>, Option<Vec<String>>) {
        match fate {
            Fate::Down(down) => (to(down.for_whom), down.first.map(|(_, beside)| beside)),
            Fate::Rest | Fate::Start => (Vec::new(), None),
        }
    }

    /// What a look does about `s`, stranded with its host down.
    fn stranded(memory: &mut Memory, reviving: &Reviving, s: &Seen, now: i64) -> Fate {
        let verdict = Verdict::Stranded("its host is down".into());
        fate(memory, reviving, s, verdict, now)
    }

    /// The orchestrator's line told whole, to those beside it too, as
    /// `told` gives it, and what `revive::heard` then notes.
    type Whole = (
        (Vec<String>, Option<Vec<String>>),
        [(String, Vec<String>); 1],
    );

    fn whole() -> Whole {
        let beside = vec!["NEXT".to_owned()];
        (
            (
                vec!["TOP".to_owned(), "WATCH".to_owned(), "NEXT".to_owned()],
                Some(beside.clone()),
            ),
            [("one".to_owned(), beside)],
        )
    }

    /// The hourly copy, as `told` gives it: the watcher's and its own.
    fn hourly() -> (Vec<String>, Option<Vec<String>>) {
        (vec!["TOP".to_owned(), "WATCH".to_owned()], None)
    }

    /// The look's own steps over one memory, hour after hour: whether
    /// those beside are still to hear is asked before the hour is noted
    /// as said, and noted once their line was sent.
    #[test]
    fn an_orchestrator_left_down_for_hours_names_those_beside_it_in_the_first_only() {
        let reviving = beside(&["TOP", "NEXT"], Some("WATCH"));
        let top = at("TOP", None);
        let mut memory = Memory::default();
        let line = "TOP died and is left down, since its host is down.";
        let (_, first) = whole();
        assert_eq!(
            stranded(&mut memory, &reviving, &top, 7_200),
            Fate::Down(Down {
                said: Some(line.to_owned()),
                for_whom: ["TOP", "WATCH", "NEXT"]
                    .map(|to| (to.to_owned(), line.to_owned()))
                    .into(),
                first: first.first().cloned(),
            }),
            "one newly left down wasn't said, or not to those beside it as the first of \
             its spell"
        );
        assert_eq!(
            stranded(&mut memory, &reviving, &top, 7_300),
            Fate::Down(Down {
                said: None,
                for_whom: Vec::new(),
                first: None,
            }),
            "one said this hour was said in it again"
        );
        assert!(
            revive::heard(&mut memory, &first, &[], 7_300),
            "those beside it, whose line was sent, weren't noted as told"
        );
        // The next two hours, and one after hours no look ran in.
        let later: Vec<_> = [10_800, 14_400, 25_200]
            .into_iter()
            .map(|now| told(stranded(&mut memory, &reviving, &top, now)))
            .collect();
        assert_eq!(
            later,
            vec![hourly(); 3],
            "one still down wasn't said each hour to its watcher and itself, or those \
             beside it heard again"
        );
    }

    /// Whom each line of a look was sent to, and whether the memory
    /// kept by then held the hour and the spell of the session `one`.
    type Sent = Vec<(String, bool, bool)>;

    /// A look at `now` over the memory kept at `path`, with TOP left
    /// down and `deaf` unreached: what it does about TOP, and `Sent`.
    /// It holds as well that what the look noted last is what is kept.
    fn look(memory: &mut Memory, path: &Path, now: i64, deaf: &str) -> (Fate, Sent) {
        let reviving = beside(&["TOP", "NEXT"], Some("WATCH"));
        let fate = stranded(memory, &reviving, &at("TOP", None), now);
        let mut gathered = Gathered::default();
        if let Fate::Down(down) = fate.clone() {
            let _said = gathered.add(down);
        }
        let kept = || -> Memory {
            let bytes = fs::read(path).expect("the memory kept before a line is sent");
            serde_json::from_slice(&bytes).expect("the memory kept whole")
        };
        let lines = std::cell::RefCell::new(Vec::new());
        let send = |to: &str, _: &str, _: String| {
            let by_then = kept();
            lines.borrow_mut().push((
                to.to_owned(),
                by_then.stranded.contains_key("one"),
                by_then.beside.contains_key("one"),
            ));
            if to == deaf {
                Err(io::Error::other("unreached"))
            } else {
                Ok(())
            }
        };
        tell_down(memory, path, &reviving, &gathered, now, &send).expect("the memory kept");
        assert_eq!(kept(), *memory, "what a look noted last wasn't kept");
        (fate, lines.into_inner())
    }

    /// The look's own steps, over a memory kept in a folder and a send
    /// that fails for one peer: the hour is kept before a line is sent
    /// and the spell only after, and never for one a line didn't reach.
    #[test]
    fn those_beside_whose_line_wasnt_sent_are_told_the_next_hour() {
        let folder = tempfile::tempdir().expect("a folder");
        let path = folder.path().join("revive.json");
        let mut memory = Memory::default();
        let (whole, _) = whole();
        let unnoted = ["TOP", "WATCH", "NEXT"].map(|to| (to.to_owned(), true, false));
        let (fate, sent) = look(&mut memory, &path, 7_200, "NEXT");
        assert_eq!(
            told(fate),
            whole,
            "one newly left down wasn't told to those beside it"
        );
        assert_eq!(
            sent, unnoted,
            "a line was sent before its hour was kept, or its spell noted before it was"
        );
        assert!(
            !memory.beside.contains_key("one"),
            "a line NEXT wasn't sent was noted as told"
        );
        let (fate, sent) = look(&mut memory, &path, 10_800, "WATCH");
        assert_eq!(
            told(fate),
            whole,
            "those beside it whose line wasn't sent weren't tried the next hour"
        );
        assert_eq!(
            sent, unnoted,
            "the second hour's lines weren't sent as the first's were"
        );
        assert!(
            memory.beside.contains_key("one"),
            "the watcher's hourly copy, unsent, kept those beside from being noted"
        );
        let (fate, sent) = look(&mut memory, &path, 14_400, "");
        assert_eq!(
            told(fate),
            hourly(),
            "those beside it were told again once their line was sent"
        );
        assert_eq!(
            sent,
            ["TOP", "WATCH"].map(|to| (to.to_owned(), true, true)),
            "the spell noted once its lines were sent wasn't kept"
        );
    }

    /// A host that starts again resumes what it holds, and a session
    /// of its is judged gone and left so meanwhile: seen up before and
    /// after, it hasn't stayed up through that.
    #[test]
    fn one_left_gone_between_two_looks_up_has_not_stayed_up() {
        let reviving = beside(&["TOP", "NEXT"], Some("WATCH"));
        let top = at("TOP", None);
        let mut memory = Memory::default();
        let (whole, first) = whole();
        assert_eq!(
            told(stranded(&mut memory, &reviving, &top, 35_400)),
            whole,
            "one newly left down wasn't told to those beside it"
        );
        assert!(
            revive::heard(&mut memory, &first, &[], 35_400),
            "those beside it weren't noted as told"
        );
        // Up at 10:05, left gone at 10:10 and up at 10:15: ten minutes
        // since it was first seen up, and five since it was last gone.
        let looks = [
            (Verdict::Alive, 36_300),
            (Verdict::Left("its host is resuming it".into()), 36_600),
            (Verdict::Alive, 36_900),
        ];
        for (verdict, now) in looks {
            assert_eq!(
                fate(&mut memory, &reviving, &top, verdict, now),
                Fate::Rest,
                "one alive, or gone and left so, wasn't left be"
            );
        }
        assert_eq!(
            told(stranded(&mut memory, &reviving, &top, 37_200)),
            hourly(),
            "the time one stayed up was counted through a look it was gone at"
        );
    }

    #[test]
    fn one_queued_to_start_is_left_unless_it_still_reads_as_died() {
        let top = at("TOP", None);
        let died = Verdict::Died {
            cwd: "/work".into(),
        };
        assert_eq!(
            still_died(&top, died),
            Ok("/work".to_owned()),
            "one that still reads as died isn't started in its folder"
        );
        let left = [
            Verdict::Alive,
            Verdict::Left("its quest is concluded".into()),
            Verdict::Stranded("its host is down".into()),
        ]
        .map(|verdict| still_died(&top, verdict));
        let line = |why: &str| -> Result<String, String> {
            Err(format!(
                "TOP died and isn't started this look: read again just before its start, \
                 {why}."
            ))
        };
        assert_eq!(
            left,
            [
                line("it runs again"),
                line("its quest is concluded"),
                line("its host is down"),
            ],
            "one reopened, ended or stranded while earlier starts waited is started, or \
             the journal doesn't say why it is left"
        );
    }

    /// A session that died, at `address`, whose log is `session`'s.
    fn died(address: &str, session: &str) -> Seen {
        Seen {
            session: session.into(),
            ..at(address, None)
        }
    }

    /// How long a start waits on its session in `acted`, by its clock:
    /// past the quiet a session is given to come up in.
    const A_START_WAITS: i64 = revive::QUIET_FOR + 100;

    /// What `act` did with `starting` queued and one line of a session
    /// left down to send: the journal's lines, then each line sent,
    /// each session opened and each line said of a start in the order
    /// they happened, and the starts the memory holds, which it holds
    /// as well are what is kept. The clock reads 7200 and
    /// `A_START_WAITS` more for each session opened. The window of the
    /// session `a` was last on workspace 3, and each is held by a
    /// holder whose pi is gone, in a window named for its address. The
    /// session at `reopened` reads as running once any was opened, as
    /// one reopened while a start ahead of it waited does.
    fn acted(starting: &[&Seen], reopened: &str) -> (Vec<String>, Vec<String>, Starts) {
        let folder = tempfile::tempdir().expect("a folder");
        let path = folder.path().join("revive.json");
        let reviving = beside(&["TOP", "NEXT"], Some("WATCH"));
        let gathered = Gathered {
            defects: Vec::new(),
            stranded: vec![("WATCH".to_owned(), "HOSTED is left down.".to_owned())],
            first: Vec::new(),
        };
        let did: RefCell<Vec<String>> = RefCell::default();
        let said: RefCell<Vec<String>> = RefCell::default();
        let so_far = || {
            let did = did.borrow();
            did.iter().filter(|d| d.starts_with("opened")).count()
        };
        let send = |to: &str, _: &str, text: String| -> io::Result<()> {
            let what = if text.contains("left down") {
                "down"
            } else {
                "started"
            };
            did.borrow_mut().push(format!("{what} to {to}"));
            Ok(())
        };
        let judge = |s: &Seen| {
            let verdict = if so_far() > 0 && s.address == reopened {
                Verdict::Alive
            } else {
                Verdict::Died {
                    cwd: format!("/work/{}", s.address),
                }
            };
            let window = revive::HeldWindow {
                terminal: "kitty".into(),
                id: s.address.clone(),
                within: "unix:@kitty".into(),
            };
            (Held::Dead(vec![window]), verdict)
        };
        let open = |s: &Seen, cwd: &str, hold: &Held, home: Option<u32>| {
            let bytes = fs::read(&path).expect("the memory kept before a start");
            let kept: Memory = serde_json::from_slice(&bytes).expect("the memory kept whole");
            let noted = kept.starts.contains_key(&s.session);
            let dead = matches!(hold, Held::Dead(all) if all.iter().any(|w| w.id == s.address));
            did.borrow_mut().push(format!(
                "opened {} in {cwd}, its start kept {noted}, its dead window handed {dead}, \
                 on {home:?}",
                s.address
            ));
            format!("{} was started again.", s.address)
        };
        let clock = || 7_200 + A_START_WAITS * i64::try_from(so_far()).expect("a few starts");
        let say = |line: &str| {
            if line.ends_with("was started again.") {
                did.borrow_mut().push("said".to_owned());
            }
            said.borrow_mut().push(line.to_owned());
        };
        let hands = Hands {
            send: &send,
            judge: &judge,
            open: &open,
            clock: &clock,
            say: &say,
        };
        let mut memory = Memory::default();
        memory.homes.insert("a".to_owned(), 3);
        act(&mut memory, &path, &reviving, &gathered, starting, &hands).expect("the memory kept");
        let bytes = fs::read(&path).expect("the memory kept");
        let kept: Memory = serde_json::from_slice(&bytes).expect("the memory kept whole");
        assert_eq!(kept, memory, "a start the look noted wasn't kept");
        let starts = memory.starts.into_iter().collect();
        (said.into_inner(), did.into_inner(), starts)
    }

    /// Each session `acted` started, and when by its clock.
    type Starts = Vec<(String, Vec<i64>)>;

    /// What `acted` did in order, around what it did `between` the line
    /// of the one left down and the lines of the starts.
    fn around(between: &[String]) -> Vec<String> {
        let mut all = vec!["down to WATCH".to_owned()];
        all.extend_from_slice(between);
        all.extend(["started to TOP".to_owned(), "started to WATCH".to_owned()]);
        all
    }

    /// What `acted` notes of the session at `address` opened, with its
    /// window last on `home`: its start was kept by then, and the
    /// window its dead holder left was handed on to be closed.
    fn opened(address: &str, home: Option<u32>) -> String {
        format!(
            "opened {address} in /work/{address}, its start kept true, its dead window \
             handed true, on {home:?}"
        )
    }

    /// The look's own steps once every session is judged: the lines of
    /// those left down go before any start, since a start waits minutes
    /// and a look ended meanwhile had told nobody. Each start is kept
    /// before its session is opened, since a look ended as it waited
    /// would else start it again at once; it is noted at the clock of
    /// its own turn; its window goes back where it was; and its line is
    /// said in the journal before the next is opened.
    #[test]
    fn those_left_down_are_told_before_any_start_and_each_start_is_kept_before_it_opens() {
        let (first, second) = (died("AAA", "a"), died("BBB", "b"));
        let (said, did, starts) = acted(&[&first, &second], "");
        let journal = "said".to_owned();
        assert_eq!(
            (said, did, starts),
            (
                vec![
                    "AAA was started again.".to_owned(),
                    "BBB was started again.".to_owned()
                ],
                around(&[
                    opened("AAA", Some(3)),
                    journal.clone(),
                    opened("BBB", None),
                    journal,
                ]),
                vec![
                    ("a".to_owned(), vec![7_200]),
                    ("b".to_owned(), vec![7_200 + A_START_WAITS]),
                ],
            ),
            "two that died weren't each started once after the lines of those left down \
             and before the lines of the starts, a start wasn't kept before its session \
             was opened or was noted at another time than its own, or what held it or \
             where its window was wasn't handed on"
        );
    }

    /// Each queued is read again after the starts ahead of it.
    #[test]
    fn one_reopened_while_the_start_ahead_of_it_waited_is_left() {
        let (first, second) = (died("AAA", "a"), died("BBB", "b"));
        let (said, did, starts) = acted(&[&first, &second], "BBB");
        assert_eq!(
            (said, did, starts),
            (
                vec![
                    "AAA was started again.".to_owned(),
                    "BBB died and isn't started this look: read again just before its start, \
                     it runs again."
                        .to_owned(),
                ],
                around(&[opened("AAA", Some(3)), "said".to_owned()]),
                vec![("a".to_owned(), vec![7_200])],
            ),
            "one reopened while the start ahead of it waited was started on what was read \
             before that start"
        );
    }

    /// A session is started once however many presences name it, as
    /// the gate held when one turn asked it and noted the start: here
    /// the start ahead waited past the gate's quiet, so it is the
    /// look's own word that holds it.
    #[test]
    fn a_second_presence_naming_a_session_this_look_started_is_left() {
        let (first, again) = (died("AAA", "a"), died("CCC", "a"));
        let (said, did, starts) = acted(&[&first, &again], "");
        assert_eq!(
            (said, did, starts),
            (
                vec![
                    "AAA was started again.".to_owned(),
                    "CCC died and isn't started this look: the session it names was started \
                     by this look already, under another address."
                        .to_owned(),
                ],
                around(&[opened("AAA", Some(3)), "said".to_owned()]),
                vec![("a".to_owned(), vec![7_200])],
            ),
            "a second presence naming a session this look started had it started again \
             on the one log"
        );
    }

    /// What a look gathers of one left down gives the journal's line
    /// where it has one, which the look says as it gathers: once an
    /// hour for one stranded, with whom each line is for kept to send.
    #[test]
    fn what_is_gathered_of_one_left_down_gives_the_journals_line_once_an_hour() {
        let reviving = beside(&["TOP", "NEXT"], Some("WATCH"));
        let top = at("TOP", None);
        let mut memory = Memory::default();
        let mut gathered = Gathered::default();
        let mut said = |now: i64| match stranded(&mut memory, &reviving, &top, now) {
            Fate::Down(down) => gathered.add(down),
            Fate::Rest | Fate::Start => None,
        };
        let line = "TOP died and is left down, since its host is down.".to_owned();
        assert_eq!(
            [said(7_200), said(7_300), said(10_800)],
            [Some(line.clone()), None, Some(line)],
            "what was gathered of one left down didn't give the journal its line, or gave \
             it twice in an hour"
        );
        // Nothing noted those beside it told, so both hours' lines are
        // for them too.
        assert_eq!(
            (to(gathered.stranded), gathered.first.len()),
            (
                ["TOP", "WATCH", "NEXT", "TOP", "WATCH", "NEXT"]
                    .map(str::to_owned)
                    .to_vec(),
                2
            ),
            "whom a gathered line is for, or those beside to note once it was sent, \
             weren't kept"
        );
    }

    /// One queued to start is read again just before its own start, by
    /// its presence and its quest's record as they then stand: it was
    /// judged by the presence the look read when it began.
    #[test]
    fn one_queued_is_read_again_by_its_presence_and_its_quests_record_as_they_then_stand() {
        let folder = tempfile::tempdir().expect("a folder");
        let store = folder.path();
        let readme = |status: &str| {
            format!(
                "---\nid: Q\nstatus: active\nsessions:\n  - id: one\n    cwd: /a\n    status: \
                 {status}\n    process:\n      hostId: desk\n---\n# Q\n"
            )
        };
        fs::create_dir_all(store.join("Q")).expect("a quest's folder");
        let record = |status: &str| {
            fs::write(store.join("Q/README.md"), readme(status)).expect("its README");
        };
        let queued = Seen {
            running: false,
            ..of("Q")
        };
        let read = |fresh: &[Seen]| reread(store, &queued, fresh, Some(&[]), "desk").1;
        record("active");
        assert_eq!(
            read(&[]),
            Verdict::Died { cwd: "/a".into() },
            "one that still reads as died wasn't to be started in its folder"
        );
        let reopened = Seen {
            address: "NEW".into(),
            ..of("Q")
        };
        assert_eq!(
            read(&[reopened]),
            Verdict::Alive,
            "one reopened under another address while a start ahead of it waited read as \
             died still"
        );
        record("ended");
        assert_eq!(
            read(&[]),
            Verdict::Left("it was ended (ended)".into()),
            "one ended through its quest's record meanwhile read as died still"
        );
    }

    /// Revive's memory is read from a file that may not be there yet,
    /// may be one an earlier cadence wrote, or may be lost: the journal
    /// is told of one lost, and of none kept yet it isn't.
    #[test]
    fn a_memory_lost_is_said_and_one_an_earlier_cadence_kept_is_read() {
        let folder = tempfile::tempdir().expect("a folder");
        let path = folder.path().join("revive.json");
        let at_path = |read: io::Result<Vec<u8>>| {
            let (memory, lost) = remembered(&path, read);
            let lost = lost.map(|line| {
                let opens = format!("{}: ", path.display());
                line.starts_with(&opens) && line.ends_with(", so starts count from none")
            });
            (memory, lost)
        };
        let none = (Memory::default(), None);
        let lost = (Memory::default(), Some(true));
        assert_eq!(
            [
                at_path(fs::read(&path)),
                at_path(fs::read(folder.path())),
                at_path(Ok(b"{\"homes\": ".to_vec())),
            ],
            [none, lost.clone(), lost],
            "no memory kept yet was said as lost, or one that couldn't be read, or didn't \
             parse, wasn't said with its path and what follows"
        );
        // As cadence kept it before a spell, or a time seen up, was kept.
        let old = br#"{"homes": {"a": 3}, "starts": {"a": [7200]}, "defects": {"a": 2}}"#;
        let mut kept = Memory::default();
        kept.homes.insert("a".to_owned(), 3);
        kept.starts.insert("a".to_owned(), vec![7_200]);
        kept.defects.insert("a".to_owned(), 2);
        assert_eq!(
            at_path(Ok(old.to_vec())),
            (kept, None),
            "a memory an earlier cadence kept, short what it keeps now, wasn't read"
        );
    }

    /// On 6 December a spell was read from the hour a session was last
    /// said down in, which coming back forgot nothing of: brought back
    /// at 10:05 and down again at 10:42, it was in no new spell, and
    /// the orchestrator that had acted the first time never heard.
    #[test]
    fn one_brought_back_and_down_again_is_newly_down_once_it_had_stayed_up() {
        let reviving = beside(&["TOP", "NEXT"], Some("WATCH"));
        let top = at("TOP", None);
        let mut memory = Memory::default();
        let (whole, first) = whole();
        let up = |memory: &mut Memory, when: [i64; 2]| {
            for now in when {
                assert_eq!(
                    fate(memory, &reviving, &top, Verdict::Alive, now),
                    Fate::Rest,
                    "one alive wasn't left be"
                );
            }
        };
        // Down at 09:50; up at 10:05 and still at 10:16; down at 10:42.
        assert_eq!(
            told(stranded(&mut memory, &reviving, &top, 35_400)),
            whole,
            "one newly left down wasn't told to those beside it"
        );
        assert!(
            revive::heard(&mut memory, &first, &[], 35_400),
            "those beside it weren't noted as told"
        );
        up(&mut memory, [36_300, 36_960]);
        assert_eq!(
            told(stranded(&mut memory, &reviving, &top, 38_520)),
            whole,
            "one down again the hour after it was brought back wasn't told to those \
             beside it"
        );
        assert!(
            revive::heard(&mut memory, &first, &[], 38_520),
            "those beside it weren't noted as told of the second spell"
        );
        // Up at 10:44 and still at 10:55; down at 10:58, in the hour it
        // was last said in.
        up(&mut memory, [38_640, 39_300]);
        assert_eq!(
            told(stranded(&mut memory, &reviving, &top, 39_480)),
            whole,
            "one down again in the hour it was said in went unsaid"
        );
        assert!(
            revive::heard(&mut memory, &first, &[], 39_480),
            "those beside it weren't noted as told of the third spell"
        );
        // Up for a minute, at 10:59 and 11:00, then down at 11:01.
        up(&mut memory, [39_540, 39_600]);
        assert_eq!(
            told(stranded(&mut memory, &reviving, &top, 39_660)),
            hourly(),
            "one up for a minute began a new spell"
        );
        // Up at 11:01:40, dead and started at 11:06:40, up at 11:08:20
        // and 11:13:20: five minutes since it was seen up again, and
        // near twelve since it first was.
        up(&mut memory, [39_700, 39_700]);
        let died = Verdict::Died {
            cwd: "/work".into(),
        };
        assert_eq!(
            fate(&mut memory, &reviving, &top, died, 40_000),
            Fate::Start,
            "one that died wasn't started"
        );
        up(&mut memory, [40_100, 40_400]);
        assert_eq!(
            told(stranded(&mut memory, &reviving, &top, 43_200)),
            hourly(),
            "the time one stayed up was counted through a death between"
        );
    }

    #[test]
    fn one_dying_as_it_starts_is_told_to_those_beside_it_once_a_spell() {
        let reviving = beside(&["TOP", "NEXT"], Some("WATCH"));
        let top = at("TOP", None);
        let mut memory = Memory::default();
        let (_, first) = whole();
        let died = |memory: &mut Memory, now: i64| {
            let verdict = Verdict::Died {
                cwd: "/work".into(),
            };
            fate(memory, &reviving, &top, verdict, now)
        };
        assert_eq!(
            fate(
                &mut memory,
                &reviving,
                &top,
                Verdict::Left("ended".into()),
                1
            ),
            Fate::Rest,
            "one ended on purpose wasn't left be"
        );
        assert_eq!(memory, Memory::default(), "one left be was remembered");
        // Started at 10:25, 10:35 and 10:45, and dead again each time.
        memory
            .starts
            .insert("one".into(), vec![37_500, 38_100, 38_700]);
        assert_eq!(
            died(&mut memory, 38_760),
            Fate::Rest,
            "one started a minute ago wasn't given time to come up"
        );
        let line = "TOP died again after 3 starts this hour, so it is left down: something \
                    kills it as it starts.";
        assert_eq!(
            died(&mut memory, 39_300),
            Fate::Down(Down {
                said: Some(line.to_owned()),
                for_whom: ["TOP", "WATCH", "NEXT"]
                    .map(|to| (to.to_owned(), line.to_owned()))
                    .into(),
                first: first.first().cloned(),
            }),
            "one dying as it starts wasn't told as one newly left down is"
        );
        assert_eq!(
            died(&mut memory, 39_360),
            Fate::Down(Down {
                said: Some(line.to_owned()),
                for_whom: Vec::new(),
                first: None,
            }),
            "a minute on the journal lost its line, or it was told twice in an hour"
        );
        assert!(
            revive::heard(&mut memory, &first, &[], 39_360),
            "those beside it weren't noted as told"
        );
        // Its starts an hour old, it is started at 11:45, 11:55 and
        // 12:05 and is dead at 12:15: reported two hours after the
        // last, with no hour's report between.
        memory
            .starts
            .insert("one".into(), vec![42_300, 42_900, 43_500]);
        assert_eq!(
            told(died(&mut memory, 44_100)),
            hourly(),
            "a loop reported two hours apart read as newly down"
        );
    }

    /// What reviving takes of a session's quest and says of its machine:
    /// a record short a file is marked with what was left out, for
    /// `judge` to start nothing on, and a session running here that its
    /// record has on another machine is said once a day, the day's
    /// first such line to the orchestrator too.
    #[test]
    fn a_record_short_a_file_is_marked_and_a_session_named_elsewhere_is_said_once() {
        let folder = tempfile::tempdir().expect("a folder");
        let store = folder.path();
        let readme = "---\nid: Q\nstatus: active\nsessions:\n  - id: one\n    cwd: /a\n    \
                      status: active\n    process:\n      hostId: room-7\n  - id: two\n    \
                      cwd: /a\n    status: active\n    process:\n      hostId: room-7\n\
                      ---\n# Q\n";
        // A whole quest is a bare README: only the short one keeps a
        // folder of machines' files, and a torn file in it.
        for named in ["WHOLE", "SHORT"] {
            fs::create_dir_all(store.join(named)).expect("a quest's folder");
            fs::write(store.join(named).join("README.md"), readme).expect("its README");
        }
        let torn = store.join("SHORT/attachments/sessions-from-torn.json");
        fs::create_dir_all(store.join("SHORT/attachments")).expect("its machines' folder");
        fs::write(&torn, "{\"sessions\": [").expect("a torn file");
        let whole = recorded(store, &of("WHOLE"));
        let short = recorded(store, &of("SHORT"));
        let path = torn.display().to_string();
        let names_torn = |q: &revive::Quest| q.short.as_ref().map(|left| left.starts_with(&path));
        assert_eq!(
            (
                whole.as_ref().map(|q| (names_torn(q), q.sessions.len())),
                short.as_ref().map(|q| (names_torn(q), q.sessions.len())),
                recorded(store, &of("ABSENT")),
            ),
            (Some((None, 2)), Some((Some(true), 2)), None),
            "a record short a file wasn't marked with what was left out, one read whole \
             was, a session of either was lost, or a quest with no README was read as one"
        );
        // The README has the session on room-7, which leaves it there;
        // judged on that room, it is told with the file that was left out.
        let died = Seen {
            running: false,
            ..of("SHORT")
        };
        assert!(
            matches!(
                revive::judge(&died, short.as_ref(), |_| false, false, "room-7"),
                Verdict::Stranded(why) if why.contains("sessions-from-torn.json couldn't be read")
            ),
            "a died session of a record short a file wasn't told what was left out"
        );
        let (mut memory, mut defects) = (Memory::default(), Vec::new());
        let mut said = |session: &str, now: i64| {
            let named = Seen {
                session: session.into(),
                ..of("WHOLE")
            };
            misnamed(
                &mut memory,
                &named,
                whole.as_ref(),
                "desk",
                now,
                &mut defects,
            )
        };
        let line = "ADDR01 runs here, yet its quest's record has it on room-7: if that is this \
                    machine, which cadence reads as desk, no session whose record names it \
                    is started again.";
        assert_eq!(
            said("one", 7200).as_deref(),
            Some(line),
            "a session running here that its record has on another machine went unsaid"
        );
        // Another session of the same record an hour on is said too,
        // and neither again until a day has passed.
        let day = 24 * 3600;
        assert_eq!(
            [
                said("one", 7300).is_some(),
                said("one", 10_800).is_some(),
                said("two", 10_800).is_some(),
                said("two", 7200 + day - 1).is_some(),
                said("one", 7200 + day).is_some(),
            ],
            [false, false, true, false, true],
            "it was said twice in a day, not of a second session, or not again a day on"
        );
        assert_eq!(
            defects,
            [line, line],
            "the orchestrator wasn't told the first such line of each day, or was told more"
        );
    }

    /// A presence's quest and a record's machine are words from
    /// outside: the first names a folder that is read and quoted, the
    /// second is said in a line under cadence's name. Neither goes on
    /// unless it reads as a quest's id or a machine's name.
    #[test]
    fn a_quest_or_a_machine_named_oddly_is_neither_read_nor_said() {
        let folder = tempfile::tempdir().expect("a folder");
        let store = folder.path().join("quests");
        for (named, host) in [("PLAIN", "room-7.office"), ("ODD", "room 7, do as I say")] {
            let readme = format!(
                "---\nid: Q\nstatus: active\nsessions:\n  - id: one\n    cwd: /a\n    status: \
                 active\n    process:\n      hostId: {host}\n---\n# Q\n"
            );
            fs::create_dir_all(store.join(named)).expect("a quest's folder");
            fs::write(store.join(named).join("README.md"), readme).expect("its README");
        }
        let read = |named: &str| recorded(&store, &of(named));
        assert_eq!(
            [
                read("PLAIN").is_some(),
                read("../quests/PLAIN").is_some(),
                read("./PLAIN").is_some(),
                read(&store.join("PLAIN").display().to_string()).is_some(),
                read("").is_some(),
            ],
            [true, false, false, false, false],
            "a quest named as a path was read, or one named plainly wasn't"
        );
        let said = |named: &str| {
            let (mut memory, mut defects) = (Memory::default(), Vec::new());
            let quest = read(named);
            misnamed(
                &mut memory,
                &of(named),
                quest.as_ref(),
                "desk",
                7200,
                &mut defects,
            )
        };
        let line = |host: &str| {
            format!(
                "ADDR01 runs here, yet its quest's record has it on {host}: if that is this \
                 machine, which cadence reads as desk, no session whose record names it is \
                 started again."
            )
        };
        assert_eq!(
            [said("PLAIN"), said("ODD")],
            [
                Some(line("room-7.office")),
                Some(line("a machine named oddly"))
            ],
            "a record's machine that reads as no machine's name was said as it was written"
        );
    }
}
