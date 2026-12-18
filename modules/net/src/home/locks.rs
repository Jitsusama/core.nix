//! A door lock in the house: its place, with the bolt as its one control,
//! how `home devices` lists it and shows it in full, its answer, and its
//! acts: a read, of it or its history (`locks_history.rs`), locking,
//! unlocking, and setting its auto-lock or beeps (src/locks/). A lock isn't
//! on the network, so it's found by its name or Bluetooth address among
//! the record's locks rather than its devices, and its page names no
//! entry on the network.
//!
//! Unlocking opens the door, so it's asked of a person first: on a
//! terminal, by its name, and anywhere else only with `--yes`, which a
//! row's act passes once the launcher has asked.

use std::io::{self, BufRead, Write};
use std::path::Path;

use serde_json::{Value, json};
use terminal_kit::layout::{self, ITEMS, Room};
use terminal_kit::{Context, Exit, Failure, Pen};

use super::views::{known, read};
use super::{Control, Kind, Place};
use crate::locks::wire::{Bolt, Code};
use crate::locks::{self, Failed, Setting, heard};
use crate::model::{Lock, Network};

/// The words the bolt is set to, as a person says them.
pub const BOLT: [&str; 2] = ["locked", "unlocked"];

/// The lock as a place in the house.
#[must_use]
pub fn place(lock: &Lock) -> Place<'_> {
    Place {
        device: &lock.id,
        name: &lock.name,
        kind: Kind::Lock,
        answering: lock.answering,
        read_at: lock.read_at,
        controls: vec![Control::Choice {
            name: "bolt",
            choices: BOLT.to_vec(),
            now: lock.bolt.clone(),
        }],
        away: false,
        last_on: None,
    }
}

/// Every lock in the record, each as a place.
#[must_use]
pub fn places(network: &Network) -> Vec<(Place<'_>, &Lock)> {
    network
        .locks
        .iter()
        .map(|lock| (place(lock), lock))
        .collect()
}

/// The lock `word` names: by its name in any case, its Bluetooth address
/// or its id.
pub(crate) fn named<'a>(network: &'a Network, word: &str) -> Option<&'a Lock> {
    let address = word.strip_prefix("mac:").unwrap_or(word);
    network.locks.iter().find(|lock| {
        lock.name.eq_ignore_ascii_case(word)
            || lock.id.eq_ignore_ascii_case(word)
            || lock
                .id
                .get(4..)
                .is_some_and(|its| its.eq_ignore_ascii_case(address))
    })
}

/// A lock as an answer says it: the place, its figures in the record's
/// own shape, and no line to an entry on the network, which holds none.
#[must_use]
pub fn said(place: &Place, lock: &Lock) -> Value {
    let mut answer = json!(place);
    answer["figures"] = json!(lock);
    answer["network"] = Value::Null;
    answer
}

/// What a lock says now, in a few words: its bolt, then its battery where
/// it's low, the one thing of a lock's to act on.
#[must_use]
pub fn now_said(lock: &Lock) -> String {
    let low = lock
        .battery
        .as_deref()
        .filter(|level| matches!(*level, "low" | "critical"))
        .map(|level| format!("battery {level}"));
    [lock.bolt.clone(), low]
        .into_iter()
        .flatten()
        .collect::<Vec<_>>()
        .join(", ")
}

/// A lock's line in `home devices`.
#[must_use]
pub fn line(place: &Place, lock: &Lock, now: u64) -> Vec<String> {
    vec![
        place.name.to_owned(),
        place.kind.word().to_owned(),
        now_said(lock),
        String::new(),
        read(place, now),
    ]
}

/// `home devices NAME` for a lock: its bolt and what it takes, then its
/// battery, mode, beeps and auto-lock, then where it is.
#[must_use]
pub fn view(place: &Place, lock: &Lock, now: u64, pen: &Pen, room: Room) -> String {
    let title = vec![format!(
        "{}{}",
        pen.title(place.name),
        pen.role("muted", &format!("{ITEMS}{}", place.kind.word()))
    )];
    let bolt = format!(
        "{}{ITEMS}{}",
        lock.bolt.as_deref().unwrap_or("not said"),
        BOLT.join(", ")
    );
    let mut controls = vec![pen.label("controls")];
    controls.extend(layout::facts(
        &[("bolt", Some(bolt.as_str()))],
        "unknown",
        pen,
        room,
    ));
    let beeps = lock.muted.map(|muted| if muted { "off" } else { "on" });
    let auto = lock.auto_lock_s.map(|seconds| format!("after {seconds} s"));
    let read_at = read(place, now);
    let mut figures = vec![pen.label("now")];
    figures.extend(known(
        &[
            ("battery", lock.battery.as_deref()),
            ("mode", lock.mode.as_deref()),
            ("beeps", beeps),
            ("auto-lock", auto.as_deref().or(lock.read_at.map(|_| "off"))),
            ("read", Some(read_at.as_str())),
            ("why", lock.reason.as_deref().filter(|_| !lock.answering)),
        ],
        pen,
        room,
    ));
    let address = lock.id.get(4..).map(str::to_uppercase);
    let mut reached = vec![pen.label("bluetooth")];
    reached.extend(known(&[("address", address.as_deref())], pen, room));
    layout::joined(vec![title, controls, figures, reached])
}

/// What `home devices NAME ...` does where NAME is a lock, or none where
/// no lock goes by it, or there's no record to look in, which the
/// network's devices are left to say. `home devices ADDRESS code` keeps
/// a lock's code, by its Bluetooth address, before the record knows it.
pub fn command(
    context: &Context,
    words: &[&str],
    network: impl FnOnce() -> Option<Network>,
) -> Option<Result<(), Failure>> {
    let ["devices" | "device", name, rest @ ..] = words else {
        return None;
    };
    if let (Some(address), ["code"]) = (locks::address(name), rest) {
        return Some(coded(context, &address));
    }
    let network = network()?;
    let lock = named(&network, name)?;
    let place = place(lock);
    Some(match rest {
        [] => shown(context, &place, lock),
        ["read"] => acted(context, lock, None),
        ["read", "history"] => super::locks_history::read(context, lock),
        ["set", setting, value] => set(context, lock, setting, value),
        ["lock"] => acted(context, lock, Some(Bolt::Locked)),
        ["unlock"] => asked(context, lock)
            .and_then(|()| owned(lock))
            .and_then(|()| acted(context, lock, Some(Bolt::Unlocked))),
        ["unlock", "--yes"] => {
            owned(lock).and_then(|()| acted(context, lock, Some(Bolt::Unlocked)))
        }
        _ => Err(
            Failure::new(Exit::Usage, format!("{} is a lock", lock.name))
                .because("a lock is read, locked, unlocked or set")
                .try_this(format!("home devices {} lock", word(lock))),
        ),
    })
}

/// The word a line names `lock` by, quoted for a shell.
fn word(lock: &Lock) -> String {
    terminal_kit::failure::shell_word(&lock.name).into_owned()
}

fn written(written: io::Result<()>) -> Result<(), Failure> {
    written.map_err(|error| {
        Failure::new(Exit::Failed, "net couldn't write its answer").because(error.to_string())
    })
}

fn shown(context: &Context, place: &Place, lock: &Lock) -> Result<(), Failure> {
    written(if context.format().is_json() {
        context.answer(&crate::views::answered(json!({
            "schema": "net.home-device/1",
            "device": said(place, lock),
        })))
    } else {
        context.say(&view(
            place,
            lock,
            crate::time::now(),
            &context.out,
            context.room,
        ))
    })
}

/// Whether this process is the person's own, by the reading the ostioles
/// hold a show to: neither it nor what started it is a pi session's
/// command. Like that reading, it's a line of manners, not a boundary: it
/// keeps a session from opening the door by habit or mistake, or led by a
/// stranger's text; the daemon, which the launcher's row asks, passes.
fn owned(lock: &Lock) -> Result<(), Failure> {
    // SAFETY: getuid only reads this process's own account.
    let account = unsafe { libc::getuid() };
    who_asked::judged(Path::new(who_asked::PROCESSES), account, std::process::id()).map_err(|_| {
        Failure::new(Exit::Refused, format!("{} wasn't unlocked", lock.name))
            .because(
                "unlocking opens the door, so only the person asks it, not a session's command",
            )
            .try_this("ask the person to unlock it from the launcher or their own terminal")
    })
}

/// Asks before unlocking: on a terminal, by the lock's name; anywhere
/// else it's refused, naming `--yes`.
fn asked(context: &Context, lock: &Lock) -> Result<(), Failure> {
    let refused = |why: &str| {
        Failure::new(Exit::Usage, format!("{} wasn't unlocked", lock.name))
            .because(why.to_owned())
            .try_this(format!("home devices {} unlock --yes", word(lock)))
    };
    if !context.can_ask() {
        return Err(refused(
            "unlocking opens the door, so it asks first, and there's no one to ask",
        ));
    }
    let prompt = context.err.role(
        "accent",
        &format!("Unlock {}? It opens the door. [y/N] ", lock.name),
    );
    let mut answer = String::new();
    let asked = write!(io::stderr().lock(), "{prompt}")
        .and_then(|()| io::stderr().flush())
        .and_then(|()| io::stdin().lock().read_line(&mut answer));
    match asked {
        Ok(_) if matches!(answer.trim(), "y" | "Y" | "yes") => Ok(()),
        _ => Err(refused("it was asked and not told yes")),
    }
}

/// Keeps the owner's code for the lock at `address`, read from stdin, once
/// the lock has taken it, or where it couldn't be reached to ask; a code it
/// refused isn't kept.
fn coded(context: &Context, address: &str) -> Result<(), Failure> {
    let typed = typed_code(context).map_err(|error| {
        Failure::new(Exit::Failed, "the code couldn't be read").because(error.to_string())
    })?;
    let code = Code::new(&typed).ok_or_else(|| {
        Failure::new(Exit::BadInput, "that isn't a lock's code")
            .because("an owner's code is four to eight digits")
    })?;
    let waiting = context.wait(&format!("asking {address}")).ok();
    let (after, failed) = locks::tried(address, &code, None);
    if matches!(failed, Some(Failed::CodeRefused)) {
        if let Some(waiting) = waiting {
            let _ = waiting.failed(&format!("{} said no", after.name));
        }
        return Err(Failure::new(Exit::Refused, "the code wasn't kept")
            .because(format!("{} refused it", after.name)));
    }
    locks::keep(address, &code).map_err(|error| {
        Failure::new(Exit::Failed, "the code couldn't be kept").because(error.to_string())
    })?;
    let said = match &failed {
        None => format!(
            "The code is kept, and {} is {}.",
            after.name,
            after.bolt.as_deref().unwrap_or("where it didn't say")
        ),
        Some(failed) => format!(
            "The code is kept, but {} wasn't reached: {}. It's tried again each quarter hour.",
            after.name,
            heard::why(failed)
        ),
    };
    if let Some(waiting) = waiting {
        let _ = match failed {
            None => waiting.done(&format!("{} answered", after.name)),
            Some(_) => waiting.failed(&format!("{} didn't answer", after.name)),
        };
    }
    written(if context.format().is_json() {
        context.answer(&json!({"schema": "net.lock/1", "lock": after}))
    } else {
        context.say(&format!("{said}\n"))
    })
}

/// The code typed on stdin: on a terminal, asked for with what's typed
/// unshown, since it opens the door.
fn typed_code(context: &Context) -> io::Result<String> {
    let mut line = String::new();
    if context.can_ask() {
        let prompt = context.err.role("accent", "The lock's owner code: ");
        write!(io::stderr().lock(), "{prompt}")?;
        io::stderr().flush()?;
        let unshown = Unshown::new();
        io::stdin().lock().read_line(&mut line)?;
        drop(unshown);
        writeln!(io::stderr().lock())?;
    } else {
        io::stdin().lock().read_line(&mut line)?;
    }
    Ok(line)
}

/// A terminal's echo turned off while it lives, put back as it was on drop.
struct Unshown(Option<libc::termios>);

impl Unshown {
    fn new() -> Self {
        // SAFETY: termios is plain data, filled by tcgetattr before it's read.
        let mut was: libc::termios = unsafe { std::mem::zeroed() };
        // SAFETY: fd 0 and a termios of our own, for the call's length.
        if unsafe { libc::tcgetattr(libc::STDIN_FILENO, &raw mut was) } != 0 {
            return Self(None);
        }
        let mut quiet = was;
        quiet.c_lflag &= !libc::ECHO;
        // SAFETY: as above.
        unsafe { libc::tcsetattr(libc::STDIN_FILENO, libc::TCSANOW, &raw const quiet) };
        Self(Some(was))
    }
}

impl Drop for Unshown {
    fn drop(&mut self) {
        if let Some(was) = self.0 {
            // SAFETY: fd 0 and the termios it had before.
            unsafe { libc::tcsetattr(libc::STDIN_FILENO, libc::TCSANOW, &raw const was) };
        }
    }
}

/// The lock's Bluetooth address and the owner's code kept for it.
pub(super) fn opened(lock: &Lock) -> Result<(String, Code), Failure> {
    let address = lock.id.get(4..).unwrap_or_default().to_uppercase();
    let code = locks::code(&address)
        .map_err(|why| {
            Failure::new(
                Exit::Failed,
                format!("{}'s code couldn't be opened", lock.name),
            )
            .because(format!("{why:?}"))
        })?
        .ok_or_else(|| {
            Failure::new(Exit::NotFound, format!("no code is kept for {}", lock.name))
        })?;
    Ok((address, code))
}

/// The setting `setting` set to `value` names, or why it names none.
fn setting_of(lock: &Lock, setting: &str, value: &str) -> Result<Setting, Failure> {
    let wrong = |why: &str| {
        Failure::new(
            Exit::Usage,
            format!("{} can't set {setting} to {value}", lock.name),
        )
        .because(why.to_owned())
        .try_this(format!("home devices {} set auto-lock 30", word(lock)))
    };
    match (setting, value) {
        ("auto-lock", "off") => Ok(Setting::AutoLock(None)),
        ("auto-lock", seconds) => match seconds.parse::<u16>() {
            Ok(seconds) if seconds > 0 => Ok(Setting::AutoLock(Some(seconds))),
            _ => Err(wrong(
                "auto-lock is off or the seconds it waits, 1 to 65535",
            )),
        },
        ("beeps", "on") => Ok(Setting::Beeps(true)),
        ("beeps", "off") => Ok(Setting::Beeps(false)),
        ("beeps", _) => Err(wrong("beeps are on or off")),
        _ => Err(wrong("a lock sets its auto-lock and its beeps")),
    }
}

/// Sets one of the lock's settings and says where it stands after, by the
/// lock's own word.
fn set(context: &Context, lock: &Lock, which: &str, value: &str) -> Result<(), Failure> {
    let setting = setting_of(lock, which, value)?;
    let (address, code) = opened(lock)?;
    let waiting = context
        .wait(&format!("setting {which} on {}", lock.name))
        .ok();
    let (after, failed) = locks::set(&address, &code, setting);
    if let Some(failed) = failed {
        if let Some(waiting) = waiting {
            let _ = waiting.failed(&format!("{} didn't answer", lock.name));
        }
        return Err(Failure::new(
            Exit::Unavailable,
            format!("{}'s {which} wasn't set", lock.name),
        )
        .because(heard::why(&failed))
        .try_this(format!("home devices {}", word(lock))));
    }
    if let Some(waiting) = waiting {
        let _ = waiting.done(&format!("{} answered", after.name));
    }
    let (stands, held) = match setting {
        Setting::AutoLock(seconds) => (
            after.auto_lock_s.map_or_else(
                || format!("{} doesn't lock by itself", after.name),
                |seconds| format!("{} locks by itself after {seconds} s", after.name),
            ),
            after.auto_lock_s == seconds,
        ),
        Setting::Beeps(on) => (
            format!(
                "{}'s beeps are {}",
                after.name,
                if on { "on" } else { "off" }
            ),
            after.muted == Some(!on),
        ),
    };
    if !held {
        return Err(Failure::new(
            Exit::Failed,
            format!("{}'s {which} didn't change", after.name),
        )
        .because("the lock answered, and read back as it was"));
    }
    written(if context.format().is_json() {
        context.answer(&json!({"schema": "net.lock/1", "lock": after}))
    } else {
        context.say(&format!("{stands}.\n"))
    })
}

/// Reads the lock now, or turns its bolt first, and says where it ended.
fn acted(context: &Context, lock: &Lock, to: Option<Bolt>) -> Result<(), Failure> {
    let (address, code) = opened(lock)?;
    let doing = match to {
        None => format!("reading {}", lock.name),
        Some(Bolt::Locked) => format!("locking {}", lock.name),
        Some(_) => format!("unlocking {}", lock.name),
    };
    let waiting = context.wait(&doing).ok();
    let (after, failed) = locks::tried(&address, &code, to);
    if let Some(failed) = failed {
        let why = heard::why(&failed);
        if let Some(waiting) = waiting {
            let _ = waiting.failed(&format!("{} didn't answer", lock.name));
        }
        let exit = match failed {
            Failed::CodeRefused => Exit::Refused,
            _ => Exit::Unavailable,
        };
        let done = match to {
            None => "read",
            Some(Bolt::Locked) => "locked",
            Some(_) => "unlocked",
        };
        let failure = Failure::new(exit, format!("{} wasn't {done}", lock.name));
        return Err(failure
            .because(why)
            .try_this(format!("home devices {}", word(lock))));
    }
    let bolt = after.bolt.as_deref().unwrap_or("where it didn't say");
    if let Some(waiting) = waiting {
        let _ = waiting.done(&format!("{} answered", after.name));
    }
    let wanted = to.and_then(heard::bolt);
    if wanted.is_some() && wanted != after.bolt.as_deref() {
        return Err(
            Failure::new(Exit::Failed, format!("{} is {bolt}", after.name))
                .because(format!("it was asked to be {}", wanted.unwrap_or_default())),
        );
    }
    written(if context.format().is_json() {
        context.answer(&json!({"schema": "net.lock/1", "lock": after}))
    } else {
        context.say(&format!("{} is {bolt}.\n", after.name))
    })
}

#[cfg(test)]
#[path = "locks_tests.rs"]
mod tests;
