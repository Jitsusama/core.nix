//! The asks Home's rows send back to net's daemon (src/home/rows.rs), as a
//! command typed in a fence asks them too (src/home/through.rs): a
//! change, `{ "ask": "home", "do": "set", "device", "control", "to" }`,
//! a key pressed, `{ "ask": "home", "do": "press", "device", "key" }`,
//! or a TV's app opened or closed, `{ "ask": "home", "do": "open", "device",
//! "app" }`, by its id, or a name of one word, which the command resolves.
//! The device is found in the house the daemon serves now, and the act
//! made as `home devices NAME ...` makes it: a thermostat's change through
//! its `HomeKit` pairing, and a TV's by running that very line, or for
//! its power or an app that line's own step, whose answer the row reads,
//! so a row does what the command does, word for word. The daemon answers each on
//! a thread of its own, since a `HomeKit` write can wait seconds a step and
//! a TV's wake fifteen, and takes one act of a device at a time, each
//! starting from the house as the act before it left it, though a TV's
//! power is decided by the TV, asked now. What a done act
//! changed is served before it's answered (`Served::mended`), so the row
//! the launcher holds as it will stand is served so at once, not at the
//! next round. Each is told to the daemon's journal with the process that
//! asked it and how it ended (told.rs).

use std::collections::BTreeMap;
use std::os::unix::net::UnixStream;
use std::path::Path;
use std::sync::{Arc, Mutex, PoisonError, Weak};

use daemon_serve::serve::Peered;
use serde_json::{Value, json};
use terminal_kit::{Context, Environment, Exit, Failure};
use who_asked::Asker;

use super::{POWER, told};
use crate::homekit::heard::Reading;
use crate::model::{Device, Network, ScreenApp, Television};
use crate::serve::{Mend, Served, Vouched};
use crate::television::apps::open::{self as app_acts, Patience};
use crate::television::apps::plain_id;
use crate::television::power::{self, Set};
use crate::{companion, homekit, locks};

/// What a row's act asks by, the daemon's own ask.
pub const ASK: &str = "home";

/// The controls a row may set: a thermostat's, as it declares them, a
/// TV's power and a lock's bolt.
const CONTROLS: [&str; 5] = ["mode", "heat", "cool", "power", "bolt"];

/// The keys a TV's rows press; the rest of its remote waits for a surface
/// of the launcher's own, since a row moves the launcher's cursor, not the
/// TV's.
pub const PRESSED: [&str; 4] = ["volume-up", "volume-down", "play", "pause"];

/// The keys an ask may press: the remote's, as a command typed in a fence
/// asks them of the daemon (through.rs), but its power key, since power is
/// set, as on or standby, rather than turned over.
const REMOTE: [&str; 13] = [
    "volume-up",
    "volume-down",
    "mute",
    "home",
    "source",
    "back",
    "ok",
    "up",
    "down",
    "left",
    "right",
    "play",
    "pause",
];

/// An act a row asks: a control set to a value, or a key pressed.
#[derive(Debug, PartialEq, Eq)]
enum Asked<'a> {
    Set {
        device: &'a str,
        control: &'a str,
        to: &'a str,
    },
    Press {
        device: &'a str,
        key: &'a str,
    },
    /// An app opened, or closed where `open` is false, by its id or a
    /// name of one word.
    App {
        device: &'a str,
        app: &'a str,
        open: bool,
    },
}

/// Why an act wasn't made: a code a client can tell apart, and the words
/// the row shows in its place.
type Refusal = (&'static str, String);

/// Home's asks, each made on the house `served` serves, answered, and told
/// to the daemon's journal with the process that asked it on its
/// connection. Held weakly, as `served` holds what holds this.
pub fn peered(served: Weak<Served>) -> Peered {
    let acting = Acting::default();
    Box::new(move |asked: &Value, stream: &UnixStream| {
        (asked["ask"] == ASK).then(|| {
            // Read before the act, which can take seconds, so the asker
            // is read while it still waits on its answer.
            let asker = who_asked::asker(stream);
            let processes = Path::new(who_asked::PROCESSES);
            let answer = match (unasked_unlock(asked, &asker, processes), served.upgrade()) {
                (Some(refusal), _) => refused(refusal),
                (None, Some(served)) => answered(&served, &acting, asked),
                (None, None) => refused(("stopping", "net is stopping".to_owned())),
            };
            eprintln!("{}", told::asked(asked, &asker, &answer));
            answer
        })
    })
}

/// Why an unlock asked on the socket isn't made: the door opens only for
/// the person's own programs, the launcher whose row asked them to be
/// sure, by the reading the ostioles hold a show to. That reading is a
/// line of manners, so the asker must also stand beside the daemon, read
/// in `processes`, which a fenced command can't (fence.rs).
fn unasked_unlock(asked: &Value, by: &Asker, processes: &Path) -> Option<Refusal> {
    let unlocks = asked["do"] == "set" && asked["control"] == "bolt" && asked["to"] == "unlocked";
    let fenced = || {
        by.caller
            .as_ref()
            .is_none_or(|caller| !super::fence::beside(processes, caller.process))
    };
    (unlocks && (by.refused.is_some() || fenced())).then(|| {
        let said = "unlocking opens the door, so only the person asks it, not a session's command";
        (who_asked::NOT_THE_PERSONS, said.to_owned())
    })
}

/// What sets a TV's power: the power line's step, or, in a case, a
/// stand-in that reaches no TV.
type Powering = Box<dyn Fn(&Network, &Device, &str) -> Result<Set, Refusal> + Send + Sync>;

/// What opens a TV's app, or closes it where the flag is false, answering
/// the app it acted on: the apps line's step, or, in a case, a stand-in
/// that reaches no TV.
type Opening =
    Box<dyn Fn(&Network, &Device, bool, &str) -> Result<ScreenApp, Refusal> + Send + Sync>;

/// One lock a device, so its acts are made one at a time, and what sets
/// a TV's power and opens its apps.
struct Acting {
    locks: Mutex<BTreeMap<String, Arc<Mutex<()>>>>,
    power: Powering,
    apps: Opening,
}

impl Default for Acting {
    fn default() -> Self {
        Self::powering(Box::new(ran_power))
    }
}

impl Acting {
    /// Acts whose TV's power `power` sets.
    fn powering(power: Powering) -> Self {
        Self {
            locks: Mutex::default(),
            power,
            apps: Box::new(ran_app),
        }
    }

    /// Acts whose TV's apps `apps` opens and closes.
    #[cfg(test)]
    fn opening(apps: Opening) -> Self {
        Self {
            apps,
            ..Self::default()
        }
    }

    /// The lock acts of `device` are made under.
    fn of(&self, device: &str) -> Arc<Mutex<()>> {
        let mut locks = self.locks.lock().unwrap_or_else(PoisonError::into_inner);
        Arc::clone(locks.entry(device.to_owned()).or_default())
    }
}

/// What an act comes to: done, or refused with the words the row shows in
/// its place.
fn answered(served: &Served, acting: &Acting, asked: &Value) -> Value {
    match acted(served, acting, asked) {
        Ok(()) => json!({"done": true}),
        Err(refusal) => refused(refusal),
    }
}

/// A refusal as the daemon answers it.
fn refused((code, said): Refusal) -> Value {
    json!({"error": {"code": code, "message": said, "said": said}})
}

/// The act an ask names, or none where it isn't one a row offers.
fn parsed(asked: &Value) -> Option<Asked<'_>> {
    let field = |name: &str| asked[name].as_str().filter(|value| !value.is_empty());
    match (field("do")?, field("device")?) {
        ("set", device) => {
            let (control, to) = (field("control")?, field("to")?);
            CONTROLS.contains(&control).then_some(Asked::Set {
                device,
                control,
                to,
            })
        }
        ("press", device) => {
            let key = field("key")?;
            REMOTE
                .contains(&key)
                .then_some(Asked::Press { device, key })
        }
        (act @ ("open" | "close"), device) => {
            let app = field("app").filter(|app| plain_id(app))?;
            Some(Asked::App {
                device,
                app,
                open: act == "open",
            })
        }
        _ => None,
    }
}

/// Makes the act asked, or says why not, by a code and in words.
fn acted(served: &Served, acting: &Acting, asked: &Value) -> Result<(), Refusal> {
    let act =
        parsed(asked).ok_or_else(|| ("bad-ask", "net doesn't know that change".to_owned()))?;
    let (Asked::Set { device, .. } | Asked::Press { device, .. } | Asked::App { device, .. }) = act;
    // Only a device of the house takes a turn, so the locks are the
    // house's, not every id an asker sends.
    let house = held_house(served)?;
    let known = house.devices.iter().any(|listed| listed.id == device)
        || house.locks.iter().any(|listed| listed.id == device);
    let lock = known.then(|| acting.of(device));
    // A lock a panicking act left is still the device's turn to give.
    let _turn = lock
        .as_deref()
        .map(|turn| turn.lock().unwrap_or_else(PoisonError::into_inner));
    // Read under the turn, so an act starts from what the one before it
    // left. A TV's power is decided by the TV, asked now; this only
    // finds it.
    let network = held_house(served)?;
    match act {
        Asked::Set {
            device,
            control: "power",
            to,
        } => {
            // An Apple TV's power is its line's, asked as it's set, and the
            // record holds none of it to mend.
            if let Ok(apple_tv) = found(&network, device, "TV", companion::is_apple_tv) {
                return powered_apple_tv(apple_tv, to);
            }
            let television = found(&network, device, "TV", |listed| listed.television.is_some())?;
            let heard = powered(to, || (acting.power)(&network, television, to))?;
            // A wake nobody heard asks for no mend: the TV stays as the
            // round read it, since a claim nobody heard isn't served.
            if let Some(answer) = heard.answer() {
                mended(served, &television.id, |said| set_to(said, to, answer));
            }
            Ok(())
        }
        // A lock's bolt is its line's, as typed; an unlock comes only
        // from the person's own program, held to it before the act.
        Asked::Set {
            device,
            control: "bolt",
            to,
        } => {
            match to {
                "locked" => ran(device, &["devices", device, "lock"]),
                "unlocked" => ran(device, &["devices", device, "unlock", "--yes"]),
                _ => Err(("bad-ask", format!("a bolt is locked or unlocked, not {to}"))),
            }?;
            // The line kept the lock's reading in its file as it ended, which
            // the next round reads; served now, the row stands as it drew.
            if let Some(lock) = device.get(4..).and_then(locks::heard::last) {
                served.mended(device, Mend::Lock(Box::new(lock)));
            }
            Ok(())
        }
        Asked::Set {
            device,
            control,
            to,
        } => {
            let thermostat = found(&network, device, "thermostat", |listed| {
                listed.thermostat.is_some()
            })?;
            let said = homekit::set(thermostat, &[control, to]).map_err(|failure| why(&failure))?;
            let reading = Reading {
                thermostat: said,
                read_at: crate::time::now(),
            };
            served.mended(&thermostat.id, Mend::Thermostat(Box::new(reading)));
            Ok(())
        }
        Asked::Press { device, key } => {
            let television = found(&network, device, "TV", |listed| {
                listed.television.is_some() || companion::is_apple_tv(listed)
            })?;
            // By its id, which the command's lookup takes first: a TV's is
            // its hardware address, one to a device, so no name another
            // device shares can turn the press aside.
            ran(&television.id, &["devices", &television.id, "press", key])
        }
        Asked::App { device, app, open } => {
            let television = found(&network, device, "TV", |listed| listed.television.is_some())?;
            let took = (acting.apps)(&network, television, open, app)?;
            mended(served, &television.id, |said| shown(said, &took, open));
            Ok(())
        }
    }
}

/// The house the daemon serves now, or why not.
fn held_house(served: &Served) -> Result<Network, Refusal> {
    served
        .house()
        .ok_or_else(|| ("no-record", "net hasn't read the house yet".to_owned()))
}

/// What a TV's power set leaves the TV served as, from what the step
/// came to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Heard {
    /// The TV said it stands as asked: by its page after a wake, by the
    /// connection its key went over, or by its page saying it's in
    /// standby already.
    As,
    /// Something was sent it and nothing heard, as a wake with no address
    /// to hear it at.
    Unheard,
    /// Nothing was sent, as its page went unanswered when asked whether
    /// it's on: a TV in standby and one out of reach alike give that.
    Silent,
}

impl Heard {
    /// What `came` heard of the TV.
    fn of(came: &Set) -> Self {
        match (came.sent, came.heard) {
            (_, true) => Self::As,
            (true, false) => Self::Unheard,
            (false, false) => Self::Silent,
        }
    }

    /// What the TV answered, or none where it was sent something nothing
    /// could hear, which says nothing of it.
    fn answer(self) -> Option<Answer> {
        match self {
            Self::As => Some(Answer::As),
            Self::Silent => Some(Answer::Silent),
            Self::Unheard => None,
        }
    }
}

/// What a TV heard of answered a power set: that it stands as asked, or
/// nothing. Apart from `Heard`, so a write can't be asked of a wake
/// nobody heard.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Answer {
    As,
    Silent,
}

/// A TV's figures once its power was set to `to`, by its `answer`. One
/// heard as asked is said to answer, as the launcher drew its row: one
/// woken from a standby it doesn't answer in, left not answering, would
/// serve no power. One silent when asked is said not to answer, its
/// power and app unknown, so
/// its row doesn't go back to the on the round read once the launcher
/// stops holding what it drew. One put in standby shows no app and owns
/// to none, as no round of a TV in standby says either, so it offers no
/// app to open that the command would refuse as in standby. It vouches
/// for each figure it sets: power and answering always, the app but
/// after a wake, which doesn't say what the TV shows, and the apps it
/// owns to only for a standby, the one set that clears them.
fn set_to(said: &mut Television, to: &str, answer: Answer) -> Vouched {
    let (on, answered) = (to == "on", answer == Answer::As);
    let vouched = Vouched {
        power: true,
        answering: true,
        app: !(answered && on),
        apps: answered && !on,
    };
    if !answered {
        said.power = None;
        said.answering = false;
        said.app = None;
        return vouched;
    }
    said.power = Some(if on { "on" } else { "standby" }.to_owned());
    said.answering = true;
    if !on {
        said.app = None;
        said.apps.clear();
    }
    vouched
}

/// Serves the TV `id` as `change` leaves its figures as served when the
/// act ends: a round served while it ran keeps what it read. It takes the
/// id alone, so no figures the act found can be put back over that round.
fn mended(served: &Served, id: &str, change: impl FnOnce(&mut Television) -> Vouched) {
    served.mended(id, Mend::Television(Box::new(change)));
}

/// A TV's figures once `took`, the app the command answered it acted on,
/// was opened, on its screen now, or closed, off it where it was on it,
/// by its id alone: the command resolved the word, so nothing here
/// matches it again on another list or by another rule. Either says the
/// TV on and answering, since the command heard it say so on its own
/// page before it acted, a close as an open. It vouches for those, and
/// for the app where it's the one opened or the one closed off the
/// screen. Which app was on the screen is the house's word as served,
/// not the TV's: a close of an app the house didn't show vouches for no
/// app, though the TV said that one isn't running, and one of the app the
/// house showed vouches for none on screen, though the TV's own remote
/// may have moved on and the close found nothing to end. Carrying how
/// the command's close ended this far would settle both, for a figure
/// held one round at most. It owns to the same apps it did, so it
/// vouches for none of them.
fn shown(said: &mut Television, took: &ScreenApp, open: bool) -> Vouched {
    said.power = Some("on".to_owned());
    said.answering = true;
    let app = open || said.app.as_ref().is_some_and(|one| one.id == took.id);
    if app {
        said.app = open.then(|| took.clone());
    }
    Vouched {
        power: true,
        answering: true,
        app,
        apps: false,
    }
}

/// The device `id` in `network`, where it's the kind `is` holds to.
fn found<'a>(
    network: &'a Network,
    id: &str,
    kind: &str,
    is: impl Fn(&Device) -> bool,
) -> Result<&'a Device, Refusal> {
    network
        .devices
        .iter()
        .find(|device| device.id == id && is(device))
        .ok_or_else(|| ("no-device", format!("net knows no {kind} {id}")))
}

/// Sets an Apple TV's power to `to` by running `home devices ID power`,
/// which presses its sleep or wake key and asks until it stands so. A
/// word no row offers is refused before anything runs.
fn powered_apple_tv(apple_tv: &Device, to: &str) -> Result<(), Refusal> {
    power_word(to)?;
    ran(&apple_tv.id, &["devices", &apple_tv.id, "power", to])
}

/// Sets the TV's power to `to` by `power`, the step `home devices NAME
/// power` takes, which asks the TV now, under a turn of its own, before
/// its power key, which turns it either way, is pressed: what the record
/// last said decides nothing. It answers what was heard of the TV. A word
/// no row offers is refused before anything runs.
fn powered(to: &str, power: impl FnOnce() -> Result<Set, Refusal>) -> Result<Heard, Refusal> {
    power_word(to)?;
    Ok(Heard::of(&power()?))
}

/// Refuses a power word no row offers.
fn power_word(to: &str) -> Result<(), Refusal> {
    if POWER.contains(&to) {
        return Ok(());
    }
    Err((
        "bad-ask",
        format!("a TV's power is {}, not {to}", POWER.join(" or ")),
    ))
}

/// Sets `television`'s power to `to` by the step `home devices NAME power`
/// takes, run as that line runs, so a failure is said as the command says
/// it, and keeps what it came to, which the kit's ending doesn't hold.
/// What it came to goes to the journal as the command says it, so one
/// that pressed nothing is told as such.
fn ran_power(network: &Network, television: &Device, to: &str) -> Result<Set, Refusal> {
    let mut came = None;
    let words = ["devices", &television.id, "power", to];
    ran_with(&television.id, &words, |context| {
        came = Some(power::set(context, network, television, to)?);
        Ok(())
    })?;
    let came = came.ok_or_else(|| {
        (
            "failed",
            "net's power line ended without setting anything".to_owned(),
        )
    })?;
    eprintln!("{}", told::came(&television.id, &came.line));
    Ok(came)
}

/// Opens `app` on `television`, or closes it where `open` is false, by
/// the step `home devices NAME apps` takes, run as that line runs, so a
/// failure is said as the command says it, and keeps the app it acted on,
/// which the kit's ending doesn't hold.
fn ran_app(
    network: &Network,
    television: &Device,
    open: bool,
    app: &str,
) -> Result<ScreenApp, Refusal> {
    let mut took = None;
    let act = if open { "open" } else { "close" };
    let words = ["devices", &television.id, "apps", act, app];
    ran_with(&television.id, &words, |context| {
        // Under the TV's turn, so a TV just woken is listed once, not
        // waited on for a caller that stopped waiting at five seconds.
        let acted = app_acts::act(context, network, television, (act, app), Patience::Turn);
        took = Some(acted?);
        Ok(())
    })?;
    took.ok_or_else(|| {
        (
            "failed",
            "net's apps line ended without acting on an app".to_owned(),
        )
    })
}

/// Runs `home` with `words`, as typed at a terminal but with no terminal,
/// answering what it said of its failure where it failed; `device` is the
/// id the journal tells a failure under.
fn ran(device: &str, words: &[&str]) -> Result<(), Refusal> {
    ran_with(device, words, |context| {
        crate::run_home_untold(context, words)
    })
}

/// Runs `body` as the kit runs `home` with `words`, answering what it
/// said of its failure where it failed.
fn ran_with(
    device: &str,
    words: &[&str],
    body: impl FnOnce(&Context) -> Result<(), Failure>,
) -> Result<(), Refusal> {
    let mut refused = None;
    let ending = terminal_kit::run(
        &super::help(),
        env!("CARGO_PKG_VERSION"),
        &Environment::of([false; 3], &[]),
        words.iter().copied().map(str::to_owned).collect(),
        |context| body(context).inspect_err(|failure| refused = Some(why(failure))),
    );
    if ending.exit == Exit::Done {
        return Ok(());
    }
    // The row and the act's journal line keep only what failed and why;
    // the kit's whole text has the line to try too, as a wake or the
    // removal of what a TV allowed that can't be opened, so it goes to
    // the daemon's stderr, which is its journal, each line marked as
    // Home's and the device's so a reader of its lines finds it, in one
    // write, so another act's lines can't land among them.
    eprint!("{}", told::failed(device, &ending.stderr));
    // A refusal the kit made itself, before the body ran, is said by its
    // own first line.
    Err(refused.unwrap_or_else(|| {
        let said = ending
            .stderr
            .lines()
            .find(|line| !line.trim().is_empty())
            .unwrap_or("net couldn't do it")
            .trim()
            .to_owned();
        ("failed", said)
    }))
}

/// A failure as a row says it: a code by how it failed, so a client tells
/// a device that refused from one that couldn't be reached or broke off,
/// and its words with why, as the command line says both.
fn why(failure: &Failure) -> Refusal {
    let code = match failure.exit {
        Exit::Refused => "refused",
        Exit::Usage | Exit::BadInput => "bad-ask",
        Exit::NotFound => "no-device",
        Exit::Unavailable => "unavailable",
        Exit::TryAgain => "try-again",
        _ => "failed",
    };
    let said = match &failure.why {
        Some(why) => format!("{}: {why}", failure.what),
        None => failure.what.clone(),
    };
    (code, said)
}

#[cfg(test)]
#[path = "act_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "act_bolt_tests.rs"]
mod bolt_tests;
