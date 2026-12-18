//! net: the whole home network, read from this machine.
//!
//! A device is one box, and its roles are what it does: modem, router,
//! access point, switch or client (model.rs, docs/glossary.md). One eero
//! is one device with the router and access point roles. Each vendor is a
//! source behind those roles: eero's record, which the eero daemon keeps,
//! the cable modem's status pages, and the switch's web page. No source is
//! a command of its own here, and no vendor's command reads another
//! vendor's equipment.
//!
//! The daemon reads each source in turn and keeps one record,
//! `$XDG_RUNTIME_DIR/net/network.json` (`net.network/1`), and the views
//! read only that record, so a view is instant and says how old what it
//! shows is.
//!
//! ```text
//! net                             each source, the devices, and what's worth a look
//! net devices [NAME]              every device, or one in full (views.rs)
//! net home ...                    the house's devices and their controls (home/)
//! net daemon                      keep the home network's record
//! net switch-reader ADDRESS       read the switch for the daemon (switch_reader.rs)
//! net uplink                      who filled this machine's uplink just now (uplink/)
//! ```
//!
//! It takes the shape every command of ours does (docs/commands.md),
//! through the terminal kit. Installed as `home` too, it answers as
//! `net home` does, since a device in the house is reached by what it is
//! rather than through the network.

mod awake;
mod collect;
mod commands;
mod companion;
mod daemon;
mod figures;
mod history;
mod home;
mod homekit;
mod locks;
pub mod model;
mod record;
mod room;
mod serve;
mod sources;
mod switch_reader;
mod television;
mod thermostat_day;
mod time;
// Its sockets are read through Linux's sock_diag, which a Mac lacks.
#[cfg(target_os = "linux")]
mod uplink;
mod views;
mod xml;

use std::io;
use std::path::PathBuf;
use std::process::ExitCode;
use std::time::{SystemTime, UNIX_EPOCH};

use model::{Device, Network, SCHEMA};
use serde_json::Value;
use terminal_kit::{Context, Exit, Failure};

fn main() -> ExitCode {
    let version = env!("CARGO_PKG_VERSION");
    if invoked_as_home() {
        terminal_kit::main(&home::help(), version, |context| {
            let words: Vec<&str> = context.args.iter().map(String::as_str).collect();
            run_home(context, &words)
        })
    } else {
        terminal_kit::main(&commands::help(), version, run)
    }
}

/// Whether this process was started by the name `home`, the link the
/// package lays beside net.
fn invoked_as_home() -> bool {
    std::env::args_os()
        .next()
        .map(PathBuf::from)
        .is_some_and(|program| program.file_name().is_some_and(|name| name == "home"))
}

/// Runs what the words ask, which the kit has walked down net's tree
/// (commands.rs).
fn run(context: &Context) -> Result<(), Failure> {
    let words: Vec<&str> = context.args.iter().map(String::as_str).collect();
    match words.as_slice() {
        ["daemon", given @ ..] => {
            let words = daemon_words(given)?;
            daemon::run(words).map_err(|why| Failure::new(Exit::Failed, why))
        }
        ["switch-reader", address] => {
            switch_reader::run(address).map_err(|why| Failure::new(Exit::Failed, why))
        }
        ["uplink"] => uplink_shown(context),
        // Typed bare, net answers its help, which the kit does before
        // here (docs/commands.md, Only a Leaf Acts).
        ["status"] => {
            let network = record()?;
            show(context, &views::home_json(&network), || {
                views::home(&network, now(), &context.out, context.room)
            })
        }
        ["devices" | "device"] => {
            let network = record()?;
            show(context, &views::devices_json(&network), || {
                views::devices(&network, now(), &context.out, context.room)
            })
        }
        ["devices" | "device", name] => {
            let network = record()?;
            let device = named(&network, name)?;
            show(context, &views::device_json(&network, device), || {
                views::device(&network, device, now(), &context.out, context.room)
            })
        }
        // A device's act typed here before it moved to Home is Home's to
        // do, as typed, so no line typed before stops working.
        ["devices" | "device", name, act, rest @ ..] if commands::MOVED.contains(act) => {
            run_home(context, &moved(name, act, rest))
        }
        ["devices" | "device", _, extra, ..] => {
            Err(Failure::new(Exit::Usage, "net devices takes no more words")
                .because(format!("{extra} is one too many"))
                .try_this("net devices --help"))
        }
        ["home", rest @ ..] => run_home(context, rest),
        _ => Err(unknown()),
    }
}

/// Runs what Home's words ask (home/), typed to `home` or after `net home`,
/// and tells the journal of each act it makes with who typed it
/// (home/told.rs).
fn run_home(context: &Context, words: &[&str]) -> Result<(), Failure> {
    let ended = match words {
        // An act this process can't make, as in a fenced session, is
        // asked of the daemon (home/through.rs).
        ["devices" | "device", name, act @ ..]
            if home::through::asked(act, "").is_some() && !home::through::reaches_devices() =>
        {
            record().and_then(|network| {
                let id = home::locks::named(&network, name)
                    .map(|lock| lock.id.clone())
                    .map_or_else(|| named(&network, name).map(|device| device.id.clone()), Ok)?;
                let ask = home::through::asked(act, &id).unwrap_or_default();
                home::through::act(context, ask, act, name)
            })
        }
        _ => run_home_untold(context, words),
    };
    home::told::typed(words, &ended);
    ended
}

/// Runs what Home's words ask, telling the journal nothing: the daemon,
/// which runs a row's act through here, tells its own of who asked it. A
/// lock is no device on the network, so the record's locks are looked
/// among first (home/locks.rs).
fn run_home_untold(context: &Context, words: &[&str]) -> Result<(), Failure> {
    home::locks::command(context, words, || record().ok()).unwrap_or_else(|| match words {
        // An option among a read's or a set's words is refused, never
        // read as a setting or as what's read.
        [
            "devices" | "device",
            name,
            act @ ("set" | "read"),
            rest @ ..,
        ] if rest.iter().any(|word| word.starts_with('-')) => Err(act_option(name, act, rest)),
        // A lock's set or read of its history that no lock took finds a
        // device that isn't one, or none.
        ["devices" | "device", name, act @ ("set" | "read"), _, ..] => {
            Err(not_a_lock(&named(&record()?, name)?.name, name, act))
        }
        _ => run_home_devices(context, words),
    })
}

/// What Home's words ask of the network's devices.
fn run_home_devices(context: &Context, words: &[&str]) -> Result<(), Failure> {
    match words {
        // Only a lock's unlock takes --yes, and a lock is answered before
        // here, so it's refused anywhere else rather than read as a word,
        // as a pairing code would be.
        _ if words.contains(&"--yes") => Err(yes_refused(words)),
        // Typed bare, as `net` shows the network, `home` shows the house.
        [] | ["devices" | "device"] => {
            let network = record()?;
            show(context, &home::devices_json(&network), || {
                home::devices(&network, now(), &context.out, context.room)
            })
        }
        ["devices" | "device", name] => {
            let network = record()?;
            let device = named(&network, name)?;
            let place = home::place(device).ok_or_else(|| outside(&network, device))?;
            show(
                context,
                &home::device_json(&network, &place, device),
                || home::device(&network, &place, device, now(), &context.out, context.room),
            )
        }
        ["devices" | "device", name, "read"] => read_now(context, name),
        // A setting with no value is said so before the record is read; one
        // value too many the kit refuses before here.
        [
            "devices" | "device",
            name,
            change @ ("mode" | "heat" | "cool"),
        ] => Err(unvalued(name, change)),
        [
            "devices" | "device",
            name,
            change @ ("mode" | "heat" | "cool"),
            value,
        ] => {
            let network = record()?;
            homekit::thermostat(context, named(&network, name)?, &[*change, *value])
        }
        ["devices" | "device", name, "press", key] => {
            let network = record()?;
            let device = named(&network, name)?;
            if companion::is_apple_tv(device) {
                companion::remote::press(context, &network, device, key)
            } else {
                television::press(context, &network, device, key)
            }
        }
        ["devices" | "device", name, "apps"] => {
            let network = record()?;
            let device = named(&network, name)?;
            if companion::is_apple_tv(device) {
                companion::remote::apps(context, &network, device)
            } else {
                television::apps::apps(context, &network, device)
            }
        }
        // An option the kit didn't take is refused, never read as an act
        // or an app's name: no app's name opens with a hyphen.
        ["devices" | "device", name, "apps", rest @ ..]
            if rest.iter().any(|word| word.starts_with('-')) =>
        {
            Err(act_option(name, "apps", rest))
        }
        // An app's name of two words is taken unquoted as well.
        ["devices" | "device", name, "apps", act, app @ ..] => {
            let network = record()?;
            let app = app.join(" ");
            let device = named(&network, name)?;
            if companion::is_apple_tv(device) {
                companion::remote::act(context, &network, device, act, &app)
            } else {
                let patience = television::apps::open::Patience::Shown;
                television::apps::open::act(context, &network, device, (act, &app), patience)
                    .map(drop)
            }
        }
        ["devices" | "device", name, "wake"] => {
            let network = record()?;
            television::wake(context, &network, named(&network, name)?)
        }
        ["devices" | "device", name, "power", to] => {
            let network = record()?;
            let device = named(&network, name)?;
            if companion::is_apple_tv(device) {
                companion::remote::power(context, &network, device, to)
            } else {
                television::power::power(context, &network, device, to)
            }
        }
        ["devices" | "device", name, "pair", code @ ..] if code.len() <= 1 => {
            let network = record()?;
            let device = named(&network, name)?;
            if companion::is_apple_tv(device) {
                companion::pair(context, device, code.first().copied())
            } else {
                homekit::pair(context, device, code.first().copied())
            }
        }
        ["devices" | "device", name, "forget", rest @ ..] => {
            let here = homekit::here(rest).ok_or_else(unknown_home)?;
            let network = record()?;
            homekit::forget(context, named(&network, name)?, here)
        }
        _ => Err(unknown_home()),
    }
}

/// `home devices NAME read`: an Apple TV asked what it plays, or a
/// thermostat asked this second; a lock is answered before here.
fn read_now(context: &Context, name: &str) -> Result<(), Failure> {
    let network = record()?;
    let device = named(&network, name)?;
    if companion::is_apple_tv(device) {
        companion::playing::read(context, &network, device)
    } else {
        homekit::thermostat(context, device, &[])
    }
}

/// Why a device that isn't a lock, `typed` as its name, takes no `act` of
/// a lock's.
fn not_a_lock(name: &str, typed: &str, act: &str) -> Failure {
    Failure::new(
        Exit::Usage,
        format!("{name} isn't a lock, so it takes no {act} of one"),
    )
    .because("only a lock keeps its history and sets its auto-lock and beeps")
    .try_this(format!(
        "home devices {} --help",
        terminal_kit::failure::shell_word(typed)
    ))
}

/// Why a device only on the network has no place in the house, naming
/// its entry by the word that finds it again.
fn outside(network: &Network, device: &Device) -> Failure {
    Failure::new(
        Exit::NotFound,
        format!(
            "{} is on the network, not a device in the house",
            device.name
        ),
    )
    .because("the house holds the thermostats, TVs and game consoles net hears of")
    .try_this(format!(
        "net devices {}",
        terminal_kit::failure::shell_word(&views::naming(network, device))
    ))
}

/// Home's words for an act once typed after `net devices NAME`, so a line
/// typed before does what it did: each act as it was but the thermostat,
/// whose words after it are Home's own settings, or a read where none
/// follow.
fn moved<'a>(name: &'a str, act: &'a str, rest: &[&'a str]) -> Vec<&'a str> {
    let mut words = vec!["devices", name];
    match (act, rest) {
        ("thermostat", []) => words.push("read"),
        ("thermostat", _) => {}
        _ => words.push(act),
    }
    words.extend_from_slice(rest);
    words
}

/// What Home says to a thermostat's setting typed with no value, naming
/// the line with one.
fn unvalued(name: &str, change: &str) -> Failure {
    let value = if change == "mode" { "auto" } else { "21" };
    Failure::new(Exit::Usage, format!("{change} needs a value"))
        .because("a thermostat is set to a mode, or a set point in degrees")
        .try_this(format!(
            "home devices {} {change} {value}",
            terminal_kit::failure::shell_word(name)
        ))
}

/// What Home says to an option typed among the words of `act`, as a
/// TV's apps or a lock's read and set, which take none beyond the kit's.
fn act_option(name: &str, act: &str, rest: &[&str]) -> Failure {
    let option = rest
        .iter()
        .find(|word| word.starts_with('-'))
        .copied()
        .unwrap_or_default();
    let command = format!(
        "home devices {} {act}",
        terminal_kit::failure::shell_word(name)
    );
    terminal_kit::flags::no_option(&command, option, &[]).try_this(format!("{command} --help"))
}

/// What Home says to `--yes` typed after `words`, none of them a lock's
/// unlock.
fn yes_refused(words: &[&str]) -> Failure {
    let typed: Vec<_> = words
        .iter()
        .take_while(|word| **word != "--yes")
        .map(|word| terminal_kit::failure::shell_word(word))
        .collect();
    let command = format!("home {}", typed.join(" "));
    terminal_kit::flags::no_option(&command, "--yes", &[]).try_this(format!("{command} --help"))
}

/// What Home says to words it doesn't take.
fn unknown_home() -> Failure {
    Failure::new(Exit::Usage, "home doesn't know those words").try_this("home --help")
}

/// The device `name` names in the record, every command's one way to it,
/// a device off the network refused as off since when as of now.
fn named<'a>(network: &'a Network, name: &str) -> Result<&'a Device, Failure> {
    views::find_at(network, name, now())
}

/// The launcher's words `net daemon --words FILE` names, which Home's rows
/// are said in; none where it's given none, as where the shell isn't on the
/// machine, or where the file can't be read, which the journal says.
fn daemon_words(given: &[&str]) -> Result<Option<home::words::Words>, Failure> {
    let wrongly = |what: String| Failure::new(Exit::Usage, what).try_this("net daemon --help");
    match given {
        [] => Ok(None),
        ["--words", file] => Ok(home::words::Words::read(file)),
        ["--words"] => Err(wrongly("--words needs a file".to_owned())),
        [flag, ..] if flag.starts_with('-') => {
            Err(terminal_kit::flags::unknown("option", flag, &["--words"])
                .try_this("net daemon --help"))
        }
        [word, ..] => Err(wrongly(format!("net daemon takes no word like {word}"))),
    }
}

/// What net says to words it doesn't take.
fn unknown() -> Failure {
    Failure::new(Exit::Usage, "net doesn't know those words").try_this("net --help")
}

/// The answer as JSON when asked for, and otherwise the view laid out.
fn show(context: &Context, answer: &Value, view: impl FnOnce() -> String) -> Result<(), Failure> {
    let written = if context.format().is_json() {
        context.answer(answer)
    } else {
        context.say(&view())
    };
    written.or_else(|error| match error.kind() {
        // A reader that stopped early, as `head` does, ends the answer.
        io::ErrorKind::BrokenPipe => Ok(()),
        _ => {
            Err(Failure::new(Exit::Failed, "net couldn't write its answer")
                .because(error.to_string()))
        }
    })
}

/// How long `net uplink` watches before it says who sent what: long
/// enough for a model request or two to land in it, short enough to wait.
#[cfg(target_os = "linux")]
const UPLINK_WINDOW: std::time::Duration = std::time::Duration::from_secs(5);

/// `net uplink`: who filled the uplink just now, as a page or as JSON.
#[cfg(target_os = "linux")]
fn uplink_shown(context: &Context) -> Result<(), Failure> {
    let report = uplink_now()?;
    let answer = serde_json::to_value(&report).unwrap_or(Value::Null);
    show(context, &answer, || {
        views::uplink(&report, &context.out, context.room)
    })
}

/// Away from Linux there are no sockets to read their owners from.
#[cfg(not(target_os = "linux"))]
fn uplink_shown(_context: &Context) -> Result<(), Failure> {
    Err(Failure::new(
        Exit::Unavailable,
        "net uplink reads Linux's own list of sockets, so it answers only on Linux",
    ))
}

/// Who filled the uplink over the last `UPLINK_WINDOW`. Reading the
/// sockets needs no privilege, but another user's have no owner to name.
#[cfg(target_os = "linux")]
fn uplink_now() -> Result<uplink::Report, Failure> {
    let unreadable = |error: io::Error| {
        Failure::new(Exit::Failed, "the kernel's socket list can't be read")
            .because(error.to_string())
    };
    let earlier = uplink::sample().map_err(unreadable)?;
    std::thread::sleep(UPLINK_WINDOW);
    let later = uplink::sample().map_err(unreadable)?;
    Ok(uplink::report(
        &earlier,
        &later,
        &mut uplink::Owners::default(),
    ))
}

/// The time now, in seconds since the epoch, as the record's times are.
fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |since| since.as_secs())
}

/// The record the daemon keeps, which every view reads and nothing else.
/// Its folder comes from the process, since the kit's environment holds
/// only the variables it draws by.
fn record() -> Result<Network, Failure> {
    let runtime = std::env::var("XDG_RUNTIME_DIR")
        .ok()
        .filter(|runtime| !runtime.is_empty())
        .ok_or_else(|| Failure::new(Exit::Config, "XDG_RUNTIME_DIR isn't set"))?;
    let path = PathBuf::from(runtime).join("net/network.json");
    let text = std::fs::read_to_string(&path).map_err(|error| {
        Failure::new(
            Exit::Unavailable,
            "there's no record of the home network yet",
        )
        .because(format!("{}: {error}", path.display()))
        .try_this("systemctl --user status net")
    })?;
    let unreadable = |why: String| {
        Failure::new(Exit::Unavailable, "the home network's record can't be read").because(why)
    };
    let network: Network = serde_json::from_str(&text)
        .map_err(|error| unreadable(format!("{}: {error}", path.display())))?;
    if network.schema != SCHEMA {
        return Err(unreadable(format!(
            "it's {}, and net reads {SCHEMA}",
            network.schema
        )));
    }
    Ok(network)
}
