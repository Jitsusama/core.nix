//! Ranks the pi window Joel is at, and those he was at a moment ago, as
//! his own programs rank.
//!
//! Every session's window is a scope in agents.slice, beside some eighty
//! agents' at the same weight. On 10 November at 14:0x Joel's typing in
//! pi felt sluggish while the processor and memory looked light:
//! agents.slice sat at its memory ceiling, 25.5 of 26.8 GB with 388,589
//! times over it, and the pi he was typing into had 726 MB in swap, paged
//! out like any agent's. The harness marks a pi as his only while a turn
//! he typed runs, which misses his reading and his editing, so focus is
//! the signal: niri says which window has it, as it changes.
//!
//! So the pi window with the focus, and those that had it within [`FOR`],
//! the first [`MOST`] whose scopes are found, run at [`WEIGHT`], keep a
//! floor of [`FLOOR`], which holds inside agents.slice's own floor
//! against its ceiling, and are the last systemd-oomd ends. What of them
//! is paged out stays compressed in memory, never written to the disk:
//! on 10 November the zswap pool
//! counted against agents.slice's ceiling, so the slice's reclaim wrote
//! a window's cold pages to disk long before the pool filled, and 97% of
//! the held windows' swap-ins read the disk, a 4 KiB page a fault on pi's
//! own thread, where a window Joel came back to stalled for up to 2 s.
//! They have no disk latency target: on 10 November a target anywhere
//! under the account held Joel's own reads in the kernel's throttle, at
//! up to 141 ms against 9.8 ms with none. Each
//! gives all of it back once it ages out. A window he only passed over,
//! for less than [`STAY`], wasn't one he was at, so it's held once he
//! stays or if he was at it before: on 11 November windows opening took
//! the focus in turn, 364 holds in four hours, most given back within the
//! second. Focus comes before a mark saying nobody is at a window, as
//! `src/low.rs` says.
//!
//! Past those, every session window Joel was at within [`KEEP`] keeps
//! what of it is paged out compressed in memory too, with no floor and
//! no weight of its own. On 11 November, with a held window's swap read
//! back at once as the focus returns (`src/swap_in.rs`), 44.8% of the
//! machine's swap-ins still read the disk, against 27.1% the evening
//! before, and a window's read-back of a median 180 MiB took a second:
//! a window he comes back to after ten minutes had gone to disk. A
//! sorter started again, as each switch does, takes up the windows
//! niri says he was at within [`KEEP`] from when each last had the focus.
//! A file at [`KEEP_OFF`] under the account's config folder turns this
//! off, as an experiment's switch. Since 4 December agents.slice keeps
//! all its sessions' swap in memory itself (modules/slices/nixos.nix), so
//! while zswap is on, this decides nothing beneath it: it counts only for
//! a session in a slice that writes its swap back.
//!
//! A window is found by the app id the shell opened it with, which the
//! process the shell started in it is given as `MYCELIUM_APP_ID`
//! (modules/quickshell's Sessions.qml), or else, for a kitty of its own,
//! by the one scope that kitty has, or else by what the kitty drawing it
//! says runs there (`src/kitty.rs`).
//!
//! A plain kitty window Joel opened himself counts too, while a
//! `mycelium attach` typed in its shell names a session whose pi is found:
//! on 28 November two of his agents' windows were such kitties, and
//! neither's pi was held, as only the shell's own windows were looked at.
//! A kitty running only a shell is neither held nor kept, and holds go to
//! the first [`MOST`] windows whose scopes are found, so the shells he
//! moves between all day never take the place of a pi window he left.
//!
//! Long because its cases, near half of it, stay beside the windows'
//! private pieces as every module in this crate keeps them.

use std::collections::HashMap;
use std::io::{BufRead, BufReader};
use std::os::unix::net::UnixStream;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::{Arc, Mutex, PoisonError};
use std::thread;
use std::time::{Duration, Instant};

use serde_json::Value;

/// A held window's weight for the processor, a session's apps' own.
pub const WEIGHT: u64 = 1000;

/// The memory a held window keeps under pressure: past the 726 MB one
/// had in swap, and three of them within agents.slice's floor of 10%,
/// 6.2 GiB on a 62 GiB machine, so each holds whole. An orchestrator's
/// window held gives up its own smaller floor while it is (`src/keep.rs`).
pub const FLOOR: u64 = 2 << 30;

/// How long a window Joel left stays held.
pub const FOR: Duration = Duration::from_secs(600);

/// How long a window Joel left keeps its paged-out memory compressed in
/// memory rather than on the disk.
pub const KEEP: Duration = Duration::from_hours(2);

/// The file, under the account's config folder, whose being there turns
/// [`KEEP`] off. A window in a slice that keeps writeback off itself, as
/// app.slice, session.slice and agents.slice do, stays in memory whatever it says while
/// zswap is on, since the kernel reads the setting up the tree; while zswap
/// is off, every window's paged-out memory goes to the disk.
pub const KEEP_OFF: &str = "memory/no-arm-c";

/// The most windows held at once, the focused one among them, given in
/// the order Joel was at them to those whose session's scope or pi is
/// found ([`given_holds`]).
pub const MOST: usize = 3;

/// How long a window keeps the focus before leaving it counts as having
/// been at it. On 10 November at 17:26 Joel moved the focus over ten
/// windows in two seconds, and each he passed over took a place from
/// those he had been at.
pub const STAY: Duration = Duration::from_secs(2);

/// A window as niri says, as far as finding its scope goes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Window {
    pub id: u64,
    pub app_id: String,
    pub pid: u32,
    /// What its title bar says, which its kitty says too (`src/kitty.rs`).
    pub title: String,
}

impl Window {
    /// Whether it holds a session: the shell classes each it opens for one
    /// as pi-session or pi-spawned (modules/quickshell's Niri.qml).
    pub fn session(&self) -> bool {
        self.app_id.starts_with("pi-session") || self.app_id.starts_with("pi-spawned")
    }

    /// Whether it may hold a session: one the shell opened for one, or a
    /// plain kitty, whose shell Joel may attach one in. Only a kitty of its
    /// own is plain, as one the shell opens carries the shell's class.
    pub fn candidate(&self) -> bool {
        self.session() || self.app_id == "kitty"
    }
}

/// A window from niri's JSON, and whether it has the focus.
pub fn window(value: &Value) -> Option<(Window, bool)> {
    Some((
        Window {
            id: value.get("id")?.as_u64()?,
            app_id: value
                .get("app_id")
                .and_then(Value::as_str)
                .unwrap_or_default()
                .to_owned(),
            pid: value
                .get("pid")
                .and_then(Value::as_u64)
                .and_then(|pid| u32::try_from(pid).ok())
                .unwrap_or(0),
            title: value
                .get("title")
                .and_then(Value::as_str)
                .unwrap_or_default()
                .to_owned(),
        },
        value.get("is_focused").and_then(Value::as_bool) == Some(true),
    ))
}

/// When a window last had the focus, from niri's `focus_timestamp`, on
/// the clock since boot.
fn stamp(value: &Value) -> Option<Duration> {
    let stamp = value.get("focus_timestamp")?;
    Some(Duration::new(
        stamp.get("secs")?.as_u64()?,
        u32::try_from(stamp.get("nanos")?.as_u64()?).ok()?,
    ))
}

/// niri's windows as its event stream says, and which has the focus.
#[derive(Debug, Default)]
pub struct Windows {
    all: HashMap<u64, Window>,
    focused: Option<u64>,
    /// When each window last had the focus, on the clock since boot,
    /// as niri's list of every window says.
    stamps: HashMap<u64, Duration>,
}

impl Windows {
    /// Takes one line of `niri msg --json event-stream`, and says whether
    /// the focus moved or a window closed.
    pub fn take(&mut self, line: &str) -> bool {
        let Ok(event) = serde_json::from_str::<Value>(line) else {
            return false;
        };
        let before = (self.focused, self.all.len());
        if let Some(changed) = event.get("WindowsChanged") {
            let windows = changed.get("windows").and_then(Value::as_array);
            self.all.clear();
            self.focused = None;
            self.stamps = windows
                .into_iter()
                .flatten()
                .filter_map(|value| Some((value.get("id")?.as_u64()?, stamp(value)?)))
                .collect();
            for (window, focused) in windows.into_iter().flatten().filter_map(window) {
                if focused {
                    self.focused = Some(window.id);
                }
                self.all.insert(window.id, window);
            }
        } else if let Some((window, focused)) = event
            .get("WindowOpenedOrChanged")
            .and_then(|changed| changed.get("window"))
            .and_then(window)
        {
            if focused {
                self.focused = Some(window.id);
            }
            self.all.insert(window.id, window);
        } else if let Some(id) = event
            .get("WindowClosed")
            .and_then(|closed| closed.get("id"))
            .and_then(Value::as_u64)
        {
            self.all.remove(&id);
            if self.focused == Some(id) {
                self.focused = None;
            }
        } else if let Some(changed) = event.get("WindowFocusChanged") {
            self.focused = changed.get("id").and_then(Value::as_u64);
        }
        (self.focused, self.all.len()) != before
    }

    /// The window with the focus, if niri knows one.
    pub fn focused(&self) -> Option<&Window> {
        self.all.get(&self.focused?)
    }

    /// Whether niri still has a window by `id`.
    pub fn has(&self, id: u64) -> bool {
        self.all.contains_key(&id)
    }

    /// Each window without the focus, with when it last had it, as niri's
    /// last list of every window said.
    pub fn stamped(&self) -> Vec<(Window, Duration)> {
        self.all
            .values()
            .filter(|window| Some(window.id) != self.focused)
            .filter_map(|window| Some((window.clone(), *self.stamps.get(&window.id)?)))
            .collect()
    }
}

/// The window Joel is at that may hold a session, since when, and those
/// he has been at, with when he left each ([`Window::candidate`]).
#[derive(Debug, Default)]
pub struct Recent {
    at: Option<(Window, Instant)>,
    left: Vec<(Window, Instant)>,
    /// Whether the windows from before this sorter are taken up.
    seeded: bool,
    /// Whether the next focus heard is the one taken up with them, a
    /// window Joel was already at rather than one passed over.
    taken_up: bool,
}

impl Recent {
    /// Notes the focus on `window`, or on none, `now`. One that can hold
    /// no session is nobody's to hold, but leaving one for it still counts.
    /// Leaving one within [`STAY`] leaves where it was among those left.
    pub fn focus(&mut self, window: Option<&Window>, now: Instant) {
        let window = window.filter(|window| window.candidate());
        if self.at.as_ref().map(|(at, _)| at) == window {
            return;
        }
        if let Some((was, since)) = self.at.take()
            && now.saturating_duration_since(since) >= STAY
        {
            self.left.retain(|(left, _)| left.id != was.id);
            self.left.insert(0, (was, now));
        }
        let since = if std::mem::take(&mut self.taken_up) {
            now.checked_sub(STAY).unwrap_or(now)
        } else {
            now
        };
        self.at = window.map(|window| (window.clone(), since));
    }

    /// Forgets the windows `has` no longer knows, which have closed.
    pub fn keep_only(&mut self, has: impl Fn(u64) -> bool) {
        self.left.retain(|(window, _)| has(window.id));
        if self.at.as_ref().is_some_and(|(window, _)| !has(window.id)) {
            self.at = None;
        }
    }

    /// The window with the focus that may hold a session, if one has it.
    pub fn at(&self) -> Option<&Window> {
        self.at.as_ref().map(|(window, _)| window)
    }

    /// Takes up, once, the windows that may hold a session Joel was at
    /// within [`KEEP`] before this sorter started, from when each last had
    /// the focus on the clock since boot and that clock's time
    /// `since_boot`, as `now`.
    /// A window's focus came before he left it, so each counts as left
    /// a little early, never late.
    pub fn seed(&mut self, stamped: &[(Window, Duration)], since_boot: Duration, now: Instant) {
        if std::mem::replace(&mut self.seeded, true) {
            return;
        }
        self.taken_up = true;
        let mut left: Vec<(Window, Instant)> = stamped
            .iter()
            .filter(|(window, _)| window.candidate())
            .filter_map(|(window, stamp)| {
                let ago = since_boot.checked_sub(*stamp)?;
                (ago < KEEP).then_some(())?;
                Some((window.clone(), now.checked_sub(ago)?))
            })
            .collect();
        left.retain(|(window, _)| self.left.iter().all(|(known, _)| known.id != window.id));
        self.left.extend(left);
        self.left.sort_by_key(|(_, when)| std::cmp::Reverse(*when));
    }

    /// The windows to keep in memory `now`: every window that may hold a
    /// session left within [`KEEP`], latest first, those [`Recent::held`]
    /// among them.
    pub fn kept(&self, now: Instant) -> Vec<Window> {
        self.left
            .iter()
            .filter(|(_, left)| now.saturating_duration_since(*left) < KEEP)
            .map(|(window, _)| window.clone())
            .collect()
    }

    /// The windows that may hold a session Joel is at `now` or left within
    /// `since`.
    pub fn within(&self, now: Instant, since: Duration) -> Vec<Window> {
        self.at
            .iter()
            .map(|(window, _)| window)
            .chain(
                self.left
                    .iter()
                    .filter(|(_, left)| now.saturating_duration_since(*left) < since)
                    .map(|(window, _)| window),
            )
            .cloned()
            .collect()
    }

    /// The windows wanted held `now`, every one that may hold a session:
    /// the one with the focus, once Joel has stayed at it for [`STAY`] or
    /// at once if he was at it before, then those left within [`FOR`],
    /// latest first. Only the first [`MOST`] whose scopes are found hold
    /// ([`given_holds`]), which only looking for them says.
    pub fn held(&self, now: Instant) -> Vec<Window> {
        let at = self
            .at
            .as_ref()
            .filter(|(window, since)| {
                now.saturating_duration_since(*since) >= STAY
                    || self.left.iter().any(|(left, _)| left.id == window.id)
            })
            .map(|(window, _)| window);
        at.into_iter()
            .chain(
                self.left
                    .iter()
                    .filter(|(window, left)| {
                        Some(window.id) != at.map(|at| at.id)
                            && now.saturating_duration_since(*left) < FOR
                    })
                    .map(|(window, _)| window),
            )
            .cloned()
            .collect()
    }
}

/// The scope a window's session runs in, from each scope's unit and the
/// app ids its processes were started with: the one started with the
/// window's own, or else the one scope of a kitty that draws it alone.
/// Two started with the same, as a shell started again could leave, are
/// neither. A scope under one of `pis`, a session's pi, is never the
/// window's own, though its holder is started with its app id
/// ([`attached_to`]).
pub fn scope_of<'a>(
    window: &Window,
    scopes: &'a [(String, Vec<String>)],
    pis: &[String],
) -> Option<&'a str> {
    let one = |found: Vec<&'a str>| (found.len() == 1).then(|| found[0]);
    let started: Vec<&str> = scopes
        .iter()
        .filter(|(unit, apps)| apps.contains(&window.app_id) && !runs_a_pi(unit, pis))
        .map(|(unit, _)| unit.as_str())
        .collect();
    if !started.is_empty() {
        return one(started);
    }
    let own = format!("kitty-{}-", window.pid);
    one(scopes
        .iter()
        .map(|(unit, _)| unit.as_str())
        .filter(|unit| unit.starts_with(&own))
        .collect())
}

/// The held session a `mycelium attach` names, from its command line's
/// bytes, as `attach ID` or `holds ID attach`: its pi runs in the scope
/// under a `--weigh` prefix and that id, which the window's own scope
/// holds only the attach for, so a hold on the window's scope alone lifts
/// nothing Joel waits on. On 16 November no pi's scope weighed over 100
/// while the window he was at weighed 1000, and a turn he waited on queued
/// 78 s for a processor in 475. The id, not the app id the holder carries,
/// ties the two, since an agent may start a scope with any environment,
/// and a session attached again keeps the app id of its first window.
/// A conversation a host holds (`--host`, `--session`) has no pi scope,
/// and a line with any word but those, as a command a session runs after
/// `--` would add, names none. A window started with `holds add` names no
/// id at all; its holder does ([`holding`]).
pub fn attached_to(cmdline: &[u8]) -> Option<String> {
    // Only the last word ends in a NUL; an empty word between is mycelium's
    // too, as `--realm ""` is, and dropping it would shift what follows.
    let words: Vec<&[u8]> = cmdline
        .strip_suffix(&[0])
        .unwrap_or(cmdline)
        .split(|byte| *byte == 0)
        .collect();
    let (program, rest) = words.split_first()?;
    if program.rsplit(|byte| *byte == b'/').next() != Some(b"mycelium") {
        return None;
    }
    let (id, rest) = match options(rest)? {
        [b"attach", rest @ ..] => match options(rest)? {
            [id, rest @ ..] => (*id, rest),
            [] => return None,
        },
        [b"holds", id, b"attach", rest @ ..] => (*id, rest),
        _ => return None,
    };
    if !options(rest)?.is_empty() || id.starts_with(b"-") {
        return None;
    }
    let named = |byte: &u8| byte.is_ascii_alphanumeric() || *byte == b'-' || *byte == b'_';
    (!id.is_empty() && id.iter().all(named)).then(|| String::from_utf8_lossy(id).into_owned())
}

/// The held session a window's `mycelium holds add` or `hold` started,
/// from the command line of one of its children: mycelium's holder, which
/// names the id the window's own line doesn't, as on 16 November 18 of the
/// 45 windows running mycelium did.
pub fn holding(cmdline: &[u8]) -> Option<String> {
    let program = cmdline.split(|byte| *byte == 0).next()?;
    if program.rsplit(|byte| *byte == b'/').next() != Some(b"mycelium") {
        return None;
    }
    crate::sessions::holder_id(cmdline)
}

/// The processes in a window's scope that its kitty, `kitty`, started,
/// from each one's pid, parent and name: its own children, as the
/// launcher's `exec mycelium` is, and a shell's it started, as an attach
/// Joel types is. A pi's commands run below the pi, so whatever they
/// spell their command lines as, none names the window's session.
pub fn kittys_own(procs: &[(u32, u32, &str)], kitty: u32) -> Vec<u32> {
    let a_shell = |pid: u32| {
        procs
            .iter()
            .any(|(own, parent, name)| *own == pid && *parent == kitty && SHELLS.contains(name))
    };
    procs
        .iter()
        .filter(|(_, parent, _)| *parent == kitty || a_shell(*parent))
        .map(|(pid, ..)| *pid)
        .collect()
}

/// The sessions a window's scope names, from its processes' pid, parent
/// and name, each one's command line as `cmdline` reads it and the pids
/// each started as `children` reads them: those [`kittys_own`] attach to,
/// or whose holder they started ([`holding`]).
pub fn window_ids(
    procs: &[(u32, u32, &str)],
    kitty: u32,
    cmdline: impl Fn(u32) -> Option<Vec<u8>>,
    children: impl Fn(u32) -> Vec<u32>,
) -> Vec<String> {
    kittys_own(procs, kitty)
        .into_iter()
        .filter_map(|pid| {
            attached_to(&cmdline(pid)?).or_else(|| {
                // Only mycelium's own child is its holder: a pi run straight
                // in the window starts its agents' commands, which may say
                // anything.
                let mycelium = procs
                    .iter()
                    .any(|&(each, _, name)| each == pid && name == "mycelium");
                mycelium.then_some(())?;
                children(pid)
                    .into_iter()
                    .filter_map(&cmdline)
                    .find_map(|line| holding(&line))
            })
        })
        .collect()
}

/// The shells a window's kitty starts, whose children it ran as Joel's.
const SHELLS: [&str; 3] = ["zsh", "bash", "sh"];

/// The words past those of mycelium's options that name no conversation,
/// `--realm` and `--socket`, or none if another option comes first.
fn options<'a, 'b>(mut words: &'a [&'b [u8]]) -> Option<&'a [&'b [u8]]> {
    loop {
        match words {
            [b"--realm" | b"--socket", _, rest @ ..] => words = rest,
            [option, rest @ ..]
                if option.starts_with(b"--realm=") || option.starts_with(b"--socket=") =>
            {
                words = rest;
            }
            [option, ..] if option.starts_with(b"-") => return None,
            _ => return Some(words),
        }
    }
}

/// The scope of the pi of the first of `ids`, the held sessions a window's
/// scope attaches to, that `exists` in one of the `under` slices by a
/// `pis` prefix: in agents.slice or app.slice, as on 16 November 4 of 26
/// ran in app.slice.
pub fn pi_scope(
    ids: &[String],
    under: &[PathBuf],
    pis: &[String],
    exists: impl Fn(&Path) -> bool,
) -> Option<PathBuf> {
    ids.iter().find_map(|id| {
        under
            .iter()
            .flat_map(|slice| {
                pis.iter()
                    .map(move |prefix| slice.join(format!("{prefix}{id}.scope")))
            })
            .find(|scope| exists(scope))
    })
}

/// Whether the pi scope last found for a window, or that it had none,
/// found `when`, still stands: a scope that still `exists`, for
/// [`PI_AGAIN`], as the window's shell may attach to another session.
pub fn stands(
    pi: Option<&Path>,
    when: Instant,
    now: Instant,
    exists: impl Fn(&Path) -> bool,
) -> bool {
    pi.is_none_or(exists) && now.saturating_duration_since(when) < PI_AGAIN
}

/// How long a window's pi scope, or that it has none, stands before it's
/// looked for again.
pub const PI_AGAIN: Duration = Duration::from_secs(5);

/// How many looks in a row have found a session window no pi, from the
/// `before` the last look left and whether this one `found` one.
pub fn misses(found: bool, before: u8) -> u8 {
    if found { 0 } else { before.saturating_add(1) }
}

/// Whether a session window is said to be held alone once its looks have
/// found it no pi `misses` times in a row: at the second, since a new
/// window's pi may not have its scope at the first, and only once.
pub fn says_alone(misses: u8) -> bool {
    misses == 2
}

/// Whether `unit` is a session's pi's scope, as one of `pis` begins it.
pub fn runs_a_pi(unit: &str, pis: &[String]) -> bool {
    pis.iter().any(|prefix| unit.starts_with(prefix.as_str()))
}

/// The scopes held and those kept in memory, from each window looked at:
/// whether it's held, its own scope and its pi's, either unfound. A held
/// window's pi is held with it, and every window's scopes are kept, a
/// held one's too, so keeping never undoes holding.
pub fn held_and_kept<S: Clone>(
    looked: impl IntoIterator<Item = (bool, Option<S>, Option<S>)>,
) -> (Vec<S>, Vec<S>) {
    let mut held = Vec::new();
    let mut kept = Vec::new();
    for (holds, own, pi) in looked {
        if holds {
            held.extend(own.clone());
            held.extend(pi.clone());
        }
        kept.extend(own);
        kept.extend(pi);
    }
    (held, kept)
}

/// The scopes kept in memory, `kept` while `keeping`, and with keeping off
/// the `held` alone, as when only they were wanted: every window within
/// [`FOR`] is now looked at, and those past the held would otherwise be
/// kept against the switch ([`KEEP_OFF`]).
pub fn kept_while<S: Clone>(keeping: bool, held: &[S], kept: Vec<S>) -> Vec<S> {
    if keeping { kept } else { held.to_vec() }
}

/// Whether a window looked at is Joel's to hold or keep, given whether its
/// pi is found: a session's window is, and a plain kitty only while the
/// session its shell attaches is, as a shell alone isn't what he waits on.
pub fn counts(window: &Window, pi_found: bool) -> bool {
    window.session() || pi_found
}

/// Whether the window Joel is at still waits on a look: it [`counts`] and
/// isn't held yet (`holds`) or one of its scopes isn't found, its `own`
/// or, for a session's window, its `pi`'s. A look by the clock alone finds
/// those, so the sorter keeps looking each second while one waits
/// (`src/stirred.rs`). A plain kitty with no pi found waits on none: a
/// shell alone isn't held, and a pi starting in it is a change in what
/// runs there.
pub fn waits(window: &Window, holds: bool, own: bool, pi: bool) -> bool {
    counts(window, pi) && !(holds && own && (pi || !window.session()))
}

/// The holds given to each window looked at, as [`held_and_kept`] takes
/// them, from each in the order Joel was at them: the window, whether
/// it's wanted ([`Recent::held`]), and its own scope and its pi's, either
/// unfound. The first [`MOST`] wanted whose scopes are found hold, and
/// the rest are only kept: Joel moves between his pi windows and plain
/// shells all day, and a shell taking a place would leave the window he
/// comes back to type in unheld. One that [`counts`] not gives nothing.
pub fn given_holds<'a, S>(
    looked: impl IntoIterator<Item = (&'a Window, bool, Option<S>, Option<S>)>,
) -> Vec<(bool, Option<S>, Option<S>)> {
    let mut given = 0;
    looked
        .into_iter()
        .map(|(window, wanted, own, pi)| {
            if !counts(window, pi.is_some()) {
                return (false, None, None);
            }
            let holds = wanted && given < MOST && (own.is_some() || pi.is_some());
            given += usize::from(holds);
            (holds, own, pi)
        })
        .collect()
}

/// The scopes spared, as each window's own scope and its pi's are found:
/// both are Joel's, so each window gives up to two.
pub fn spared<'a, S: ?Sized>(
    windows: &[Window],
    own: impl Fn(u64) -> Option<&'a S>,
    pi: impl Fn(u64) -> Option<&'a S>,
) -> Vec<&'a S> {
    windows
        .iter()
        .flat_map(|window| own(window.id).into_iter().chain(pi(window.id)))
        .collect()
}

/// Which of the `held` units are windows' own scopes, the only ones whose
/// command lines say which host Joel views: a pi's holds its agents'
/// commands, which may spell themselves as anything.
pub fn viewing<'a>(held: impl IntoIterator<Item = &'a str>, pis: &[String]) -> Vec<&'a str> {
    held.into_iter()
        .filter(|unit| !runs_a_pi(unit, pis))
        .collect()
}

/// The app id a process was started with, from its environment's bytes.
pub fn app_id(environ: &[u8]) -> Option<String> {
    environ
        .split(|byte| *byte == 0)
        .find_map(|entry| entry.strip_prefix(b"MYCELIUM_APP_ID="))
        .map(|id| String::from_utf8_lossy(id).into_owned())
}

/// What niri says, as its stream comes in on a thread of its own, so the
/// sorter's loop never waits on niri.
pub struct Following {
    heard: Arc<Mutex<(Windows, Recent)>>,
}

/// How long a stream that ended waits before it's started again.
const AGAIN: Duration = Duration::from_secs(10);

impl Following {
    /// Starts following niri's event stream with `niri`, writing a byte to
    /// `wake` each time the focus moves, so the sorter holds at once.
    pub fn start(niri: &Path, wake: Option<UnixStream>) -> Following {
        let heard = Arc::new(Mutex::new((Windows::default(), Recent::default())));
        let shared = Arc::clone(&heard);
        let niri = niri.to_path_buf();
        let followed = thread::Builder::new()
            .name("focus".into())
            .spawn(move || follow(&niri, &shared, wake.as_ref()));
        if let Err(error) = followed {
            eprintln!("jobs-sorter: niri's focus can't be followed: {error}");
        }
        Following { heard }
    }

    /// The windows wanted held `now` ([`Recent::held`]).
    pub fn held(&self, now: Instant) -> Vec<Window> {
        let heard = self.heard.lock().unwrap_or_else(PoisonError::into_inner);
        heard.1.held(now)
    }

    /// The window with the focus that may hold a session, if one has it.
    pub fn at(&self) -> Option<Window> {
        let heard = self.heard.lock().unwrap_or_else(PoisonError::into_inner);
        heard.1.at().cloned()
    }

    /// The windows to keep in memory `now` beside those held.
    pub fn kept(&self, now: Instant) -> Vec<Window> {
        let heard = self.heard.lock().unwrap_or_else(PoisonError::into_inner);
        heard.1.kept(now)
    }

    /// The windows that may hold a session Joel is at `now` or left within
    /// `since`.
    pub fn within(&self, now: Instant, since: Duration) -> Vec<Window> {
        let heard = self.heard.lock().unwrap_or_else(PoisonError::into_inner);
        heard.1.within(now, since)
    }
}

/// The time on the clock niri stamps a window's focus with, which counts
/// from boot. `/proc/uptime` counts a suspend too, where niri's clock
/// doesn't, so after one a window reads as left earlier than it was and
/// is kept for less, never more.
fn since_boot() -> Option<Duration> {
    let uptime = std::fs::read_to_string("/proc/uptime").ok()?;
    Duration::try_from_secs_f64(uptime.split_whitespace().next()?.parse().ok()?).ok()
}

/// niri's socket, from what the user manager hands the units it starts
/// now: the sorter may start before niri, and outlive one niri for the
/// next, so its own environment can name none or an old one.
fn socket() -> Option<String> {
    let output = Command::new("systemctl")
        .args(["--user", "show-environment"])
        .stderr(Stdio::null())
        .output()
        .ok()?;
    socket_in(&String::from_utf8_lossy(&output.stdout))
}

fn socket_in(environment: &str) -> Option<String> {
    environment
        .lines()
        .find_map(|line| line.strip_prefix("NIRI_SOCKET="))
        .map(str::to_owned)
}

fn follow(niri: &Path, heard: &Mutex<(Windows, Recent)>, wake: Option<&UnixStream>) {
    loop {
        let mut command = Command::new(niri);
        if let Some(socket) = socket() {
            command.env("NIRI_SOCKET", socket);
        }
        match command
            .args(["msg", "--json", "event-stream"])
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
        {
            Ok(mut stream) => {
                if let Some(out) = stream.stdout.take() {
                    for line in BufReader::new(out).lines().map_while(Result::ok) {
                        let mut guard = heard.lock().unwrap_or_else(PoisonError::into_inner);
                        let (windows, recent) = &mut *guard;
                        if windows.take(&line) {
                            recent.keep_only(|id| windows.has(id));
                            if let Some(since_boot) = since_boot() {
                                recent.seed(&windows.stamped(), since_boot, Instant::now());
                            }
                            recent.focus(windows.focused(), Instant::now());
                            drop(guard);
                            if let Some(mut wake) = wake {
                                let _ = std::io::Write::write(&mut wake, &[1]);
                            }
                        }
                    }
                }
                let _ = stream.wait();
            }
            Err(error) => eprintln!("jobs-sorter: niri wouldn't start: {error}"),
        }
        thread::sleep(AGAIN);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pi(id: u64) -> Window {
        Window {
            id,
            app_id: format!("pi-session.{id}"),
            pid: 2684,
            title: String::new(),
        }
    }

    fn kitty(id: u64) -> Window {
        Window {
            id,
            app_id: "kitty".into(),
            pid: 5269,
            title: "Letters".into(),
        }
    }

    #[test]
    fn the_focus_is_followed_through_niris_events() {
        let mut windows = Windows::default();
        assert!(
            windows.take(
                r#"{"WindowsChanged":{"windows":[
                {"id":23,"app_id":"pi-session.22","pid":2684,"is_focused":false},
                {"id":70,"app_id":"slack","pid":311171,"is_focused":true}]}}"#
            ),
            "every window, at first"
        );
        assert_eq!(windows.focused().map(|window| window.id), Some(70));
        assert!(
            windows.take(r#"{"WindowFocusChanged":{"id":23}}"#),
            "the focus moved"
        );
        assert_eq!(
            windows.focused(),
            Some(&Window {
                id: 23,
                app_id: "pi-session.22".into(),
                pid: 2684,
                title: String::new(),
            })
        );
        assert!(
            !windows.take(r#"{"WorkspacesChanged":{"workspaces":[]}}"#),
            "nothing moved"
        );
        assert!(
            windows.take(
                r#"{"WindowOpenedOrChanged":{"window":
                {"id":9,"app_id":"pi-spawned.4","pid":2684,"is_focused":false}}}"#
            ),
            "a window opened"
        );
        assert_eq!(windows.focused().map(|window| window.id), Some(23));
        assert!(
            windows.take(r#"{"WindowClosed":{"id":23}}"#),
            "the focused window closed"
        );
        assert_eq!(windows.focused(), None);
        assert!(!windows.has(23), "a closed window is gone");
        assert!(
            !windows.take(r#"{"WindowFocusChanged":{"id":null}}"#),
            "the focus was on nothing already"
        );
    }

    #[test]
    fn the_focused_window_and_those_left_within_ten_minutes_are_wanted() {
        let start = Instant::now();
        let at = |seconds| start + Duration::from_secs(seconds);
        let mut recent = Recent::default();
        recent.focus(Some(&pi(1)), at(0));
        assert_eq!(recent.held(at(2)), [pi(1)]);
        recent.focus(Some(&pi(2)), at(10));
        recent.focus(Some(&pi(3)), at(20));
        recent.focus(Some(&pi(4)), at(30));
        // Which three of them hold is for looking for their scopes to say
        // (given_holds), so every one is wanted here.
        assert_eq!(
            recent.held(at(32)),
            [pi(4), pi(3), pi(2), pi(1)],
            "the focused first, then the latest left"
        );
        // Going back to one moves it up at once rather than twice.
        recent.focus(Some(&pi(2)), at(40));
        assert_eq!(recent.held(at(40)), [pi(2), pi(4), pi(3), pi(1)]);
        // Leaving for an app keeps the pi he left held, until it ages out.
        let slack = Window {
            id: 70,
            app_id: "slack".into(),
            pid: 311_171,
            title: String::new(),
        };
        recent.focus(Some(&slack), at(50));
        assert_eq!(recent.held(at(50)), [pi(2), pi(4), pi(3), pi(1)]);
        assert_eq!(
            recent.held(at(50 + 599)),
            [pi(2)],
            "4, 3 and 1 were left earlier"
        );
        assert_eq!(recent.held(at(50 + 600)), [] as [Window; 0]);
    }

    #[test]
    fn a_window_passed_over_on_the_way_to_another_is_not_one_he_was_at() {
        let start = Instant::now();
        let at = |millis| start + Duration::from_millis(millis);
        let mut recent = Recent::default();
        recent.focus(Some(&pi(1)), at(0));
        recent.focus(Some(&pi(2)), at(10_000));
        recent.focus(Some(&pi(3)), at(20_000));
        recent.focus(Some(&pi(4)), at(30_000));
        recent.focus(Some(&pi(5)), at(30_500));
        assert_eq!(
            recent.held(at(32_500)),
            [pi(5), pi(3), pi(2), pi(1)],
            "4 had the focus for half a second, on the way to 5"
        );
        recent.focus(Some(&pi(2)), at(40_000));
        recent.focus(Some(&pi(6)), at(40_500));
        assert_eq!(
            recent.held(at(42_500)),
            [pi(6), pi(5), pi(3), pi(2), pi(1)],
            "passing over 2 again neither brings it up nor forgets it"
        );
        recent.keep_only(|id| id != 5 && id != 3);
        assert_eq!(
            recent.held(at(42_500)),
            [pi(6), pi(2), pi(1)],
            "2 and 1 are still those he was at before"
        );
    }

    #[test]
    fn the_windows_he_was_at_within_a_while_include_the_one_hes_at() {
        let start = Instant::now();
        let at = |secs| start + Duration::from_secs(secs);
        let mut recent = Recent::default();
        recent.focus(Some(&pi(1)), at(0));
        recent.focus(Some(&pi(2)), at(100));
        recent.focus(Some(&pi(3)), at(1_900));
        let half_hour = Duration::from_mins(30);
        assert_eq!(
            recent.within(at(1_950), half_hour),
            [pi(3), pi(2)],
            "1 was left 31 minutes before, 2 under a minute"
        );
        recent.focus(None, at(4_000));
        assert_eq!(
            recent.within(at(4_000), half_hour),
            [pi(3)],
            "none has the focus, and 2 was left 35 minutes before"
        );
    }

    #[test]
    fn a_window_that_takes_the_focus_as_it_opens_is_held_only_once_he_stays() {
        let start = Instant::now();
        let at = |millis| start + Duration::from_millis(millis);
        let mut recent = Recent::default();
        recent.focus(Some(&pi(1)), at(0));
        // Three windows open in turn, each taking the focus for a moment,
        // and the focus comes back to the one he was at.
        for (n, id) in [7, 8, 9].into_iter().enumerate() {
            let when = 10_000 + 200 * u64::try_from(n).unwrap();
            recent.focus(Some(&pi(id)), at(when));
            assert_eq!(
                recent.held(at(when + 100)),
                [pi(1)],
                "{id} only passed by, so only 1 is held"
            );
        }
        recent.focus(Some(&pi(1)), at(10_600));
        assert_eq!(
            recent.held(at(10_600)),
            [pi(1)],
            "he was at 1 before, so it's held the moment he's back"
        );
        recent.focus(Some(&pi(9)), at(20_000));
        assert_eq!(recent.held(at(21_999)), [pi(1)], "not yet a stay");
        assert_eq!(
            recent.held(at(22_000)),
            [pi(9), pi(1)],
            "staying makes it one he's at"
        );
    }

    #[test]
    fn a_closed_window_is_no_longer_held() {
        let now = Instant::now();
        let mut recent = Recent::default();
        recent.focus(Some(&pi(1)), now);
        recent.focus(Some(&pi(2)), now + STAY);
        let now = now + STAY + STAY;
        assert_eq!(recent.held(now), [pi(2), pi(1)], "1 was left after a stay");
        recent.keep_only(|id| id != 1);
        assert_eq!(recent.held(now), [pi(2)]);
        recent.keep_only(|_| false);
        assert_eq!(recent.held(now), [] as [Window; 0]);
    }

    #[test]
    fn a_window_is_found_by_its_app_id_or_its_kittys_one_scope() {
        let scopes = [
            (
                "kitty-2684-22.scope".to_owned(),
                vec!["pi-session.22".to_owned()],
            ),
            (
                "kitty-2684-46.scope".to_owned(),
                vec!["pi-session.46".to_owned()],
            ),
            (
                "kitty-2684-60.scope".to_owned(),
                vec!["pi-spawned.3".to_owned()],
            ),
            (
                "kitty-2684-61.scope".to_owned(),
                vec!["pi-spawned.3".to_owned()],
            ),
            ("kitty-3295902-0.scope".to_owned(), vec![]),
        ];
        let find = |app_id: &str, pid| {
            let window = Window {
                id: 1,
                app_id: app_id.into(),
                pid,
                title: String::new(),
            };
            scope_of(&window, &scopes, &[]).map(str::to_owned)
        };
        assert_eq!(
            find("pi-session.46", 2684).as_deref(),
            Some("kitty-2684-46.scope")
        );
        assert_eq!(
            find("pi-spawned.96260002", 3_295_902).as_deref(),
            Some("kitty-3295902-0.scope"),
            "a kitty of its own"
        );
        assert_eq!(
            find("pi-spawned.3", 2684),
            None,
            "two started with one app id"
        );
        assert_eq!(find("pi-session.99", 2684), None, "one kitty, many scopes");
    }

    #[test]
    fn a_pis_scope_started_with_a_windows_app_id_is_never_the_window() {
        let scopes = [
            (
                "kitty-3864-2.scope".to_owned(),
                vec!["pi-session.7".to_owned()],
            ),
            (
                "mycelium-pi-3c08f64e.scope".to_owned(),
                vec!["pi-session.7".to_owned()],
            ),
            (
                "mycelium-pi-forged.scope".to_owned(),
                vec!["pi-session.7".to_owned(), "pi-session.9".to_owned()],
            ),
            (
                "kitty-3864-5.scope".to_owned(),
                vec!["pi-session.8".to_owned()],
            ),
            (
                "mycelium-pi-9a1d.scope".to_owned(),
                vec!["pi-session.8".to_owned()],
            ),
            (
                "kitty-3864-6.scope".to_owned(),
                vec!["pi-session.9".to_owned()],
            ),
        ];
        let pis = ["mycelium-pi-".to_owned()];
        let window = |app_id: &str| Window {
            id: 1,
            app_id: app_id.into(),
            pid: 3864,
            title: String::new(),
        };
        assert_eq!(
            scope_of(&window("pi-session.7"), &scopes, &pis),
            Some("kitty-3864-2.scope"),
            "its pi's scope, and one an agent made, are no second window"
        );
        assert_eq!(
            scope_of(&window("pi-session.9"), &scopes, &pis),
            Some("kitty-3864-6.scope")
        );
        assert_eq!(
            scope_of(&window("pi-session.8"), &scopes, &pis),
            Some("kitty-3864-5.scope")
        );
        assert_eq!(
            scope_of(&window("pi-session.7"), &scopes, &[]),
            None,
            "without the pis' prefix, two started with one app id are neither"
        );
    }

    #[test]
    fn a_windows_pi_is_found_by_the_held_session_its_attach_names() {
        // /proc ends each word of a command line with a NUL, its last too.
        let line = |words: &[&str]| {
            let mut line = words.join("\0").into_bytes();
            line.push(0);
            line
        };
        for (words, id) in [
            (
                &["mycelium", "--realm", "work", "attach", "67c3ecff"][..],
                "67c3ecff",
            ),
            (
                &["/nix/store/x/bin/mycelium", "attach", "67c3ecff"],
                "67c3ecff",
            ),
            (
                &["mycelium", "attach", "--realm", "work", "67c3ecff"],
                "67c3ecff",
            ),
            (&["mycelium", "holds", "67c3ecff", "attach"], "67c3ecff"),
            (
                &["mycelium", "attach", "--socket", "/run/x.sock", "67c3ecff"],
                "67c3ecff",
            ),
            (
                &["mycelium", "attach", "--realm=work", "67c3ecff"],
                "67c3ecff",
            ),
            (
                &["mycelium", "--realm", "", "attach", "67c3ecff"],
                "67c3ecff",
            ),
        ] {
            assert_eq!(
                attached_to(&line(words)).as_deref(),
                Some(id),
                "{words:?} names its held session"
            );
        }
        for (what, words) in [
            (
                "a host's conversation",
                &[
                    "mycelium",
                    "attach",
                    "--host",
                    "work-background",
                    "--session",
                    "01a1d752",
                ][..],
            ),
            ("a holder", &["mycelium", "holder", "--id", "67c3ecff"]),
            ("another program", &["sh", "attach", "67c3ecff"]),
            ("an id with a slash", &["mycelium", "attach", "../x"]),
            ("two ids", &["mycelium", "holds", "a", "attach", "b"]),
            ("no id", &["mycelium", "attach"]),
            (
                "a command a window's shell holds",
                &[
                    "mycelium", "--realm", "work", "holds", "add", "--", "pi", "attach", "x",
                ],
            ),
            (
                "a host alone",
                &["mycelium", "attach", "--host", "work-background"],
            ),
            ("its help", &["mycelium", "attach", "--help"]),
            ("its help, held", &["mycelium", "holds", "--help", "attach"]),
            ("options' end, held", &["mycelium", "holds", "--", "attach"]),
            (
                "the launcher's start, which names no id",
                &["mycelium", "--realm", "work", "holds", "add", "--", "pi"],
            ),
            (
                "a word past the id",
                &["mycelium", "attach", "67c3", "extra"],
            ),
        ] {
            assert_eq!(
                attached_to(&line(words)),
                None,
                "{what} was read as a held session"
            );
        }
    }

    #[test]
    fn a_window_held_alone_is_said_once_at_its_second_look_without_a_pi() {
        let said: Vec<bool> = [false, false, false, true, false, false]
            .iter()
            .scan(0, |before, &found| {
                *before = misses(found, *before);
                Some(says_alone(*before))
            })
            .collect();
        assert_eq!(
            said,
            [false, true, false, false, false, true],
            "said at the second miss, not the first or third, and again after a pi was found"
        );
        assert_eq!(misses(false, u8::MAX), u8::MAX, "misses stop counting");
    }

    #[test]
    fn a_launcher_windows_pi_is_found_by_the_holder_it_started() {
        let line = |words: &[&str]| {
            let mut line = words.join("\0").into_bytes();
            line.push(0);
            line
        };
        assert_eq!(
            holding(&line(&[
                "/nix/store/x/bin/mycelium",
                "--realm",
                "work",
                "holder",
                "--id",
                "008742c2",
                "--folder",
                "/home/j",
                "--",
                "pi",
            ]))
            .as_deref(),
            Some("008742c2")
        );
        assert_eq!(
            holding(&line(&["sh", "holder", "--id", "008742c2"])),
            None,
            "only mycelium holds a session"
        );
    }

    #[test]
    fn only_what_a_windows_kitty_or_its_shell_started_names_its_session() {
        let procs = [
            (10, 3864, "mycelium"),
            (11, 3864, "zsh"),
            (12, 11, "mycelium"),
            (13, 3864, "pi"),
            (14, 13, "bash"),
            (15, 14, "mycelium"),
            (16, 12, "mycelium"),
            (17, 1, "mycelium"),
        ];
        assert_eq!(
            kittys_own(&procs, 3864),
            [10, 11, 12, 13],
            "a pi's commands, and what they start, are none of the window's own"
        );
        assert_eq!(
            kittys_own(&[(12, 11, "mycelium"), (11, 13, "zsh")], 3864),
            Vec::<u32>::new(),
            "a shell the kitty didn't start"
        );
        assert_eq!(
            kittys_own(
                &[(11, 3864, "zsh"), (14, 11, "bash"), (15, 14, "mycelium")],
                3864
            ),
            [11, 14],
            "an attach typed in a shell inside the window's shell, as nix develop's, isn't read"
        );
    }

    #[test]
    fn a_window_names_the_sessions_its_own_attach_or_its_own_myceliums_holder_names() {
        let line = |words: &[&str]| {
            let mut line = words.join("\0").into_bytes();
            line.push(0);
            line
        };
        let holder = |id: &str| line(&["mycelium", "holder", "--id", id, "--", "pi"]);
        let procs = [
            (10, 3864, "mycelium"),
            (11, 3864, "zsh"),
            (12, 11, "mycelium"),
            (13, 3864, "pi"),
        ];
        let cmdline = |pid| match pid {
            10 => Some(line(&[
                "mycelium", "--realm", "work", "holds", "add", "--", "pi",
            ])),
            12 => Some(line(&["mycelium", "attach", "67c3ecff"])),
            13 => Some(line(&["pi"])),
            20 => Some(holder("008742c2")),
            30 => Some(holder("f0rg3d00")),
            _ => None,
        };
        let children = |pid| match pid {
            10 => vec![20],
            13 => vec![30],
            _ => Vec::new(),
        };
        assert_eq!(
            window_ids(&procs, 3864, cmdline, children),
            ["008742c2", "67c3ecff"],
            "a pi's own child is read as no holder, though it says it is one"
        );
    }

    #[test]
    fn a_windows_pi_is_the_first_attached_session_whose_scope_is_there() {
        let under = [
            PathBuf::from("/cg/agents.slice"),
            PathBuf::from("/cg/app.slice"),
        ];
        let pis = ["mycelium-pi-".to_owned()];
        let there = |scope: &Path| {
            scope == Path::new("/cg/app.slice/mycelium-pi-b.scope")
                || scope == Path::new("/cg/agents.slice/mycelium-pi-c.scope")
        };
        let ids = |names: &[&str]| {
            names
                .iter()
                .map(|name| (*name).to_owned())
                .collect::<Vec<_>>()
        };
        assert_eq!(
            pi_scope(&ids(&["a", "b", "c"]), &under, &pis, there),
            Some(PathBuf::from("/cg/app.slice/mycelium-pi-b.scope")),
            "an ended session is passed over, and app.slice is looked in too"
        );
        assert_eq!(pi_scope(&ids(&["a"]), &under, &pis, there), None);
        assert_eq!(pi_scope(&ids(&["c"]), &under, &[], there), None);
    }

    #[test]
    fn a_windows_pi_stands_while_its_scope_does_for_five_seconds() {
        let then = Instant::now();
        let scope = Path::new("/cg/agents.slice/mycelium-pi-b.scope");
        let pi = Some(scope);
        let at = |seconds| then + Duration::from_secs(seconds);
        let there = |path: &Path| path == scope;
        let gone = |path: &Path| path != scope;
        assert!(stands(pi, then, at(4), there), "there, and found 4 s ago");
        assert!(!stands(pi, then, at(5), there), "looked for again");
        assert!(!stands(pi, then, at(0), gone), "gone, so at once");
        assert!(stands(None, then, at(4), |_| false), "none, kept");
        assert!(
            !stands(None, then, at(5), |_| false),
            "none, looked for again"
        );
    }

    #[test]
    fn niris_socket_is_read_from_the_user_managers_environment() {
        assert_eq!(
            socket_in("HOME=/home/j\nNIRI_SOCKET=/run/user/1000/niri.sock\n").as_deref(),
            Some("/run/user/1000/niri.sock")
        );
        assert_eq!(socket_in("HOME=/home/j\n"), None);
    }

    #[test]
    fn an_app_id_is_read_from_a_processs_environment() {
        assert_eq!(
            app_id(b"HOME=/home/j\0MYCELIUM_APP_ID=pi-session.22\0TERM=kitty\0").as_deref(),
            Some("pi-session.22")
        );
        assert_eq!(app_id(b"HOME=/home/j\0"), None);
    }

    #[test]
    fn a_session_window_is_one_the_shell_classed_for_a_session() {
        assert!(pi(1).session(), "a pi-session window");
        let spawned = Window {
            app_id: "pi-spawned.96260002".into(),
            ..pi(1)
        };
        assert!(spawned.session(), "a pi-spawned window");
        let kitty = Window {
            app_id: "kitty".into(),
            ..pi(1)
        };
        assert!(!kitty.session(), "a plain kitty holds no session");
    }

    #[test]
    fn a_session_window_or_a_plain_kitty_may_hold_a_session() {
        assert!(pi(1).candidate(), "a session's window");
        assert!(
            kitty(1).candidate(),
            "a plain kitty, whose shell may attach one"
        );
        for app_id in ["slack", "kitty-quick", "org.kitty"] {
            let window = Window {
                app_id: app_id.into(),
                ..pi(1)
            };
            assert!(!window.candidate(), "{app_id} holds no session");
        }
    }

    #[test]
    fn every_window_left_within_two_hours_is_kept_in_memory() {
        let start = Instant::now();
        let at = |seconds| start + Duration::from_secs(seconds);
        let mut recent = Recent::default();
        for id in 1..=6 {
            recent.focus(Some(&pi(id)), at(id * 10));
        }
        assert_eq!(
            recent.kept(at(60)),
            [pi(5), pi(4), pi(3), pi(2), pi(1)],
            "past the three held, all he left, latest first"
        );
        assert_eq!(
            recent.kept(at(20 + 7199)),
            [pi(5), pi(4), pi(3), pi(2), pi(1)]
        );
        assert_eq!(
            recent.kept(at(20 + 7200)),
            [pi(5), pi(4), pi(3), pi(2)],
            "the first left goes to disk two hours after"
        );
    }

    #[test]
    fn a_sorter_started_again_keeps_the_windows_niri_says_he_was_at_within_two_hours() {
        let mut windows = Windows::default();
        assert!(
            windows.take(
                r#"{"WindowsChanged":{"windows":[
                {"id":1,"app_id":"pi-session.1","pid":5,"is_focused":false,
                 "focus_timestamp":{"secs":9000,"nanos":0}},
                {"id":2,"app_id":"pi-session.2","pid":5,"is_focused":false,
                 "focus_timestamp":{"secs":2000,"nanos":0}},
                {"id":3,"app_id":"slack","pid":6,"is_focused":false,
                 "focus_timestamp":{"secs":9500,"nanos":0}},
                {"id":4,"app_id":"pi-session.4","pid":5,"is_focused":true,
                 "focus_timestamp":{"secs":9900,"nanos":0}},
                {"id":5,"app_id":"pi-session.5","pid":5,"is_focused":false,
                 "focus_timestamp":{"secs":9800,"nanos":5}},
                {"id":6,"app_id":"pi-session.6","pid":5,"is_focused":false}]}}"#
            ),
            "a list of windows is a change"
        );
        let now = Instant::now();
        let mut recent = Recent::default();
        recent.seed(&windows.stamped(), Duration::from_secs(10_000), now);
        recent.focus(windows.focused(), now);
        let ids = |found: Vec<Window>| found.iter().map(|window| window.id).collect::<Vec<_>>();
        assert_eq!(
            ids(recent.kept(now)),
            [5, 1],
            "sessions left within two hours, not one left long ago, an app or one unstamped"
        );
        assert_eq!(
            ids(recent.held(now)),
            [4, 5],
            "one left 200 s ago is held too"
        );
        recent.seed(&windows.stamped(), Duration::from_secs(10_100), now);
        assert_eq!(ids(recent.kept(now)), [5, 1], "taken up once");
    }

    #[test]
    fn a_held_windows_pi_is_held_and_every_windows_scopes_are_kept() {
        let (held, kept) = held_and_kept([
            (true, Some("at-window"), Some("at-pi")),
            (true, Some("alone"), None),
            (false, Some("left-window"), Some("left-pi")),
            (false, None, None),
        ]);
        assert_eq!(
            held,
            ["at-window", "at-pi", "alone"],
            "the windows he's at, their pis with them, and no other"
        );
        assert_eq!(
            kept,
            ["at-window", "at-pi", "alone", "left-window", "left-pi"],
            "every window's scopes, a held one's too, and nothing for one unfound"
        );
    }

    #[test]
    fn a_spared_windows_pi_is_spared_with_it() {
        let own = |id: u64| match id {
            1 => Some("window-1"),
            2 => Some("window-2"),
            _ => None,
        };
        // A pi is only looked for beside a window's own scope, so none
        // has a pi without its own.
        let its_pi = |id: u64| (id == 1).then_some("pi-1");
        assert_eq!(
            spared(&[pi(1), pi(2), pi(3)], own, its_pi),
            ["window-1", "pi-1", "window-2"],
            "each window's own scope and its pi's, whichever is found"
        );
    }

    #[test]
    fn only_a_held_windows_own_scope_says_which_host_he_views() {
        let pis = ["mycelium-pi-".to_owned()];
        assert_eq!(
            viewing(
                [
                    "app-kitty-2684.scope",
                    "mycelium-pi-41.scope",
                    "app-niri-kitty-9.scope",
                    "app-kitty-mycelium-pi-7.scope"
                ],
                &pis
            ),
            [
                "app-kitty-2684.scope",
                "app-niri-kitty-9.scope",
                "app-kitty-mycelium-pi-7.scope"
            ],
            "a held pi's scope is left out, whatever its agents' commands say"
        );
    }

    #[test]
    fn a_sessions_window_waits_until_it_holds_with_both_its_scopes_found() {
        assert!(waits(&pi(7), false, true, true), "not held yet");
        assert!(waits(&pi(7), true, false, true), "its own scope unfound");
        assert!(waits(&pi(7), true, true, false), "its pi's scope unfound");
        assert!(!waits(&pi(7), true, true, true), "held, with both found");
    }

    #[test]
    fn a_plain_kitty_waits_only_once_a_pi_is_found_in_it() {
        assert!(!waits(&kitty(16), false, true, false), "a shell alone");
        assert!(
            waits(&kitty(16), false, true, true),
            "its pi found, not held"
        );
        assert!(
            waits(&kitty(16), true, false, true),
            "its own scope unfound"
        );
        assert!(
            !waits(&kitty(16), true, true, true),
            "held, with both found"
        );
    }

    #[test]
    fn a_plain_kitty_window_he_is_at_or_was_at_is_among_those_wanted() {
        let start = Instant::now();
        let mut recent = Recent::default();
        recent.focus(Some(&kitty(16)), start);
        assert_eq!(
            recent.held(start + Duration::from_secs(10)),
            [kitty(16)],
            "the window Joel types into is wanted"
        );
        let mut recent = Recent::default();
        recent.seed(
            &[(kitty(16), Duration::from_mins(165))],
            Duration::from_secs(10_000),
            start,
        );
        assert_eq!(
            recent.held(start),
            [kitty(16)],
            "one left 100 s before the sorter started is taken up"
        );
    }

    #[test]
    fn a_kitty_window_whose_shell_attaches_a_session_holds_its_scope_and_that_sessions_pi() {
        let start = Instant::now();
        let mut recent = Recent::default();
        recent.focus(Some(&kitty(16)), start);
        let wanted = recent.held(start + Duration::from_secs(10));
        assert_eq!(wanted, [kitty(16)], "the window Joel types into is wanted");
        let scopes = [
            ("kitty-5269-0.scope".to_owned(), vec![]),
            (
                "mycelium-pi-67c3ecff.scope".to_owned(),
                vec!["pi-session.3".to_owned()],
            ),
        ];
        let pis = ["mycelium-pi-".to_owned()];
        let own = scope_of(&wanted[0], &scopes, &pis);
        assert_eq!(own, Some("kitty-5269-0.scope"), "its kitty's one scope");
        // Joel typed the attach in the zsh his kitty started.
        let procs = [(5270, 5269, "zsh"), (5301, 5270, "mycelium")];
        let cmdline = |pid| {
            (pid == 5301)
                .then(|| [&b"mycelium\0--realm\0work\0attach\0"[..], b"67c3ecff\0"].concat())
        };
        let ids = window_ids(&procs, 5269, cmdline, |_| Vec::new());
        assert_eq!(ids, ["67c3ecff"], "the session its shell's attach names");
        let pi = pi_scope(&ids, &[PathBuf::from("/cg/agents.slice")], &pis, |scope| {
            scope == Path::new("/cg/agents.slice/mycelium-pi-67c3ecff.scope")
        });
        let own = own.map(|unit| PathBuf::from("/cg/app.slice").join(unit));
        let (held, kept) = held_and_kept(given_holds([(&wanted[0], true, own, pi)]));
        let both = [
            PathBuf::from("/cg/app.slice/kitty-5269-0.scope"),
            PathBuf::from("/cg/agents.slice/mycelium-pi-67c3ecff.scope"),
        ];
        assert_eq!(
            held, both,
            "its kitty's scope and the pi it attaches are held"
        );
        assert_eq!(kept, both, "and kept in memory");
    }

    #[test]
    fn a_kitty_window_running_only_a_shell_holds_nothing() {
        let procs = [(5270, 5269, "zsh")];
        let ids = window_ids(&procs, 5269, |_| Some(b"-zsh\0".to_vec()), |_| Vec::new());
        let pis = ["mycelium-pi-".to_owned()];
        let pi = pi_scope(&ids, &[PathBuf::from("/cg/agents.slice")], &pis, |_| true);
        assert_eq!(pi, None, "a shell attaches no session");
        let own = |n| Some(PathBuf::from(format!("/cg/app.slice/kitty-5269-{n}.scope")));
        let (held, kept) = held_and_kept(given_holds([
            (&kitty(16), true, own(0), pi.clone()),
            (&kitty(17), false, own(1), pi),
        ]));
        assert_eq!(
            held,
            [] as [PathBuf; 0],
            "a plain shell never gets the floor"
        );
        assert_eq!(kept, [] as [PathBuf; 0], "nor is it kept in memory");
    }

    #[test]
    fn a_pi_window_stays_held_while_he_moves_through_three_shells() {
        let start = Instant::now();
        let at = |seconds| start + Duration::from_secs(seconds);
        let mut recent = Recent::default();
        recent.focus(Some(&pi(1)), at(0));
        recent.focus(Some(&kitty(2)), at(10));
        recent.focus(Some(&kitty(3)), at(20));
        recent.focus(Some(&kitty(4)), at(30));
        let wanted = recent.held(at(32));
        assert_eq!(
            wanted,
            [kitty(4), kitty(3), kitty(2), pi(1)],
            "every window he was at within ten minutes, latest first"
        );
        let own = |window: &Window| Some(format!("window-{}", window.id));
        let its_pi = |window: &Window| window.session().then(|| format!("pi-{}", window.id));
        let (held, _) = held_and_kept(given_holds(
            wanted
                .iter()
                .map(|window| (window, true, own(window), its_pi(window))),
        ));
        assert_eq!(
            held,
            ["window-1", "pi-1"],
            "the shells found no pi, so the pi window he left keeps its hold"
        );
    }

    #[test]
    fn holds_go_to_the_first_three_wanted_windows_whose_scopes_are_found() {
        let windows = [pi(1), kitty(2), pi(3), pi(4), pi(5), pi(6)];
        let found =
            |id: u64, pi: bool| (Some(format!("window-{id}")), pi.then(|| format!("pi-{id}")));
        let scopes = [
            (true, (None, None)),
            (true, found(2, true)),
            (true, found(3, false)),
            (true, found(4, true)),
            (true, found(5, true)),
            (false, found(6, false)),
        ];
        let (held, kept) = held_and_kept(given_holds(
            windows
                .iter()
                .zip(scopes)
                .map(|(window, (wanted, (own, pi)))| (window, wanted, own, pi)),
        ));
        assert_eq!(
            held,
            ["window-2", "pi-2", "window-3", "window-4", "pi-4"],
            "one unfound takes no place, and a kitty's pi and a window alone take one each"
        );
        assert_eq!(
            kept,
            [
                "window-2", "pi-2", "window-3", "window-4", "pi-4", "window-5", "pi-5", "window-6"
            ],
            "those past the three are only kept"
        );
    }

    #[test]
    fn with_keeping_off_only_the_held_are_kept() {
        let windows = [pi(1), pi(2), pi(3), pi(4)];
        let (held, kept) = held_and_kept(given_holds(windows.iter().map(|window| {
            let own = Some(format!("window-{}", window.id));
            (window, true, own, None)
        })));
        assert_eq!(
            kept_while(true, &held, kept.clone()),
            kept,
            "keeping on keeps all"
        );
        assert_eq!(
            kept_while(false, &held, kept),
            ["window-1", "window-2", "window-3"],
            "the fourth, wanted but not held, isn't kept against the switch"
        );
    }

    #[test]
    fn three_floors_fit_inside_the_agents_slices_own() {
        // agents.slice's floor is 10% of a 62 GiB machine (modules/slices).
        const {
            assert!(
                FLOOR * MOST as u64 <= (62 << 30) * 10 / 100,
                "three floors past agents.slice's own"
            );
        };
    }
}
