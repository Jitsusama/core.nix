//! What Joel does to a paired Apple TV: list its apps, open one, and
//! press its remote's keys, each over a session of its own (session.rs),
//! begun as Apple's Remote begins one (pyatv's companion api.py).
//!
//! An Apple TV says which apps it can open but not which runs, and
//! answers an open before the app is on its screen, so its apps are said
//! with running and on screen unknown, and an open as asked
//! (`net.launched/1`) rather than as standing open.

use std::io::{self, Read, Write};
use std::net::TcpStream;
use std::thread;
use std::time::Duration;

use ring::rand::{SecureRandom, SystemRandom};
use serde_json::{Value, json};
use terminal_kit::layout::{self, spaced};
use terminal_kit::{Context, Exit, Failure};

use super::link;
use super::opack::Opack;
use super::session::{self, Session};
use crate::homekit::discover::{self, Service};
use crate::homekit::kept::Shelf;
use crate::homekit::pairing::{self, Controller, Labels};
use crate::homekit::{self, said};
use crate::model::{Device, Network};
use crate::television;

/// How long each step with an Apple TV may take: one asleep wakes its
/// network in a second or two, and every answer comes at once after.
const ASKED: Duration = Duration::from_secs(5);

/// How many times a power set asks whether the Apple TV stands as asked,
/// and how far apart: one put to sleep says so in a second or two.
const LOOKS: usize = 6;
const APART: Duration = Duration::from_millis(500);

/// The service a remote's session is with on the Apple TV.
const SERVICE: &str = "com.apple.tvremoteservices";

/// Each key Joel can press on an Apple TV, by the word he types for it,
/// the TV's own where the two remotes share one, and the code pyatv's
/// `HidCommand` gives it.
pub const KEYS: [(&str, i64); 12] = [
    ("up", 1),
    ("down", 2),
    ("left", 3),
    ("right", 4),
    ("back", 5),
    ("ok", 6),
    ("home", 7),
    ("volume-up", 8),
    ("volume-down", 9),
    ("play", 14),
    ("sleep", 12),
    ("wake", 13),
];

/// The code of the key Joel calls `word`, in any case. Play and pause
/// are one key on an Apple TV's remote, so either word presses it.
fn code(word: &str) -> Option<i64> {
    let word = if word.eq_ignore_ascii_case("pause") {
        "play"
    } else {
        word
    };
    KEYS.iter()
        .find(|(said, _)| said.eq_ignore_ascii_case(word))
        .map(|(_, code)| *code)
}

/// The apps an Apple TV said it can open, from its answer to
/// `FetchLaunchableApplicationsEvent`: a map of bundle id to name, here
/// in name order. An entry whose id or name isn't text is passed.
fn apps_in(answer: &Opack) -> Vec<(String, String)> {
    let Opack::Map(entries) = answer else {
        return Vec::new();
    };
    let mut apps: Vec<(String, String)> = entries
        .iter()
        .filter_map(|(id, name)| Some((id.text()?.to_owned(), name.text()?.to_owned())))
        .collect();
    apps.sort_by_key(|(id, name)| (name.to_lowercase(), id.clone()));
    apps
}

/// The app `word` names among `apps`: by its bundle id, or its name in
/// any case.
fn named<'a>(apps: &'a [(String, String)], word: &str) -> Option<&'a (String, String)> {
    apps.iter()
        .find(|(id, name)| id == word || name.eq_ignore_ascii_case(word))
}

/// What a remote says of itself as a session begins: values Apple's
/// Remote sends, its names this controller's.
fn system_info(controller: &Controller, name: &str) -> Opack {
    let short: String = controller
        .id
        .chars()
        .filter(char::is_ascii_hexdigit)
        .take(12)
        .collect::<String>()
        .to_lowercase();
    Opack::map([
        ("_bf", Opack::Int(0)),
        ("_cf", Opack::Int(512)),
        ("_clFl", Opack::Int(128)),
        ("_i", Opack::Text(short)),
        ("_idsID", Opack::Data(controller.id.as_bytes().to_vec())),
        ("_pubID", Opack::Text(controller.id.clone())),
        ("_sf", Opack::Int(256)),
        ("_sv", Opack::Text("170.18".to_owned())),
        ("model", Opack::Text("iPhone10,6".to_owned())),
        ("name", Opack::Text(name.to_owned())),
    ])
}

/// Begins a remote's session: says what this remote is, starts the
/// remote service, and asks for the TV remote's own session, which an
/// older Apple TV may refuse without harm.
fn begun<S: Read + Write>(
    session: &mut Session<S>,
    controller: &Controller,
    random: &dyn SecureRandom,
) -> io::Result<()> {
    session.ask("_systemInfo", system_info(controller, &television::asker()))?;
    let mut sid = [0; 4];
    random
        .fill(&mut sid)
        .map_err(|_| io::Error::other("net couldn't draw a session number"))?;
    let sid = Opack::Int(i64::from(u32::from_le_bytes(sid)));
    session.ask(
        "_sessionStart",
        Opack::map([("_srvT", Opack::Text(SERVICE.to_owned())), ("_sid", sid)]),
    )?;
    let version = Opack::map([("ProtocolVersionKey", Opack::Text("1.2".to_owned()))]);
    match session.ask("TVRCSessionStart", version) {
        Err(error) if session::refusal(&error).is_some() => Ok(()),
        asked => asked.map(drop),
    }
}

/// Why the Apple TV `device` broke off a session, said for Joel.
pub(super) fn broke(device: &Device, error: &io::Error) -> Failure {
    match session::refusal(error) {
        Some(reason) => Failure::new(Exit::Refused, format!("{} refused it", device.name))
            .because(format!("it said {reason:?}")),
        None => Failure::new(Exit::TryAgain, format!("{} broke off", device.name))
            .because(error.to_string()),
    }
}

/// A begun session with the paired Apple TV `device`. Away from home
/// nothing is asked, as the TV's acts ask nothing.
pub(super) fn session(network: &Network, device: &Device) -> Result<Session<TcpStream>, Failure> {
    if television::off_home_now(network) {
        return Err(television::away(format!("{} can't be asked", device.name)));
    }
    let mac = homekit::mac(device)?;
    let pairing = Shelf::APPLE_TV
        .open(mac)
        .map_err(|why| homekit::unopened(&device.name, &why))?
        .ok_or_else(|| {
            Failure::new(
                Exit::Usage,
                format!("{} isn't paired with this machine", device.name),
            )
            .try_this(format!("home devices {} pair", homekit::word_for(device)))
        })?;
    let address = homekit::address(device)?;
    let port = discover::listening_for(address, Service::COMPANION)
        .map_err(|error| super::unlistening(device, &error))?;
    let mut stream = homekit::connected(&device.name, address, port, ASKED)?;
    let random = SystemRandom::new();
    let keys = pairing::verify_under(
        &mut link::Plain(&mut stream, homekit::whole(ASKED)),
        (&pairing.controller, &pairing.accessory),
        &random,
        &Labels::COMPANION,
    )
    .map_err(|why| homekit::missed(&device.name, why))?;
    let mut session = Session::new(stream, keys, homekit::whole(ASKED));
    begun(&mut session, &pairing.controller, &random).map_err(|error| broke(device, &error))?;
    Ok(session)
}

/// The apps the Apple TV can open, over `session`.
fn listed<S: Read + Write>(
    device: &Device,
    session: &mut Session<S>,
) -> Result<Vec<(String, String)>, Failure> {
    session
        .ask("FetchLaunchableApplicationsEvent", Opack::map([]))
        .map(|answer| apps_in(&answer))
        .map_err(|error| broke(device, &error))
}

/// `net.apps/1` for an Apple TV: its apps, which it never says running or
/// on screen, so both are null.
fn apps_answer(device: &Device, apps: &[(String, String)]) -> Value {
    json!({
        "schema": "net.apps/1",
        "device": device.id,
        "apps": apps.iter().map(|(id, name)| json!({
            "id": id,
            "name": name,
            "running": null,
            "on_screen": null,
        })).collect::<Vec<_>>(),
        "unsaid": 0,
    })
}

/// `home devices NAME apps` for an Apple TV.
pub fn apps(context: &Context, network: &Network, device: &Device) -> Result<(), Failure> {
    let apps = listed(device, &mut session(network, device)?)?;
    let names: Vec<String> = if apps.is_empty() {
        vec![context.out.role("muted", "no apps it says it can open")]
    } else {
        apps.iter().map(|(_, name)| spaced(name)).collect()
    };
    let view = layout::joined(vec![vec![context.out.title(&device.name)], names]);
    said(context, &apps_answer(device, &apps), &view)
}

/// `home devices NAME apps ACT APP` for an Apple TV: opens the app it
/// can open by that name or bundle id. Nothing closes one but its home
/// key, so a close is refused before it's asked.
pub fn act(
    context: &Context,
    network: &Network,
    device: &Device,
    act: &str,
    word: &str,
) -> Result<(), Failure> {
    let try_home = format!("home devices {} press home", homekit::word_for(device));
    if act.eq_ignore_ascii_case("close") {
        return Err(
            Failure::new(Exit::Usage, "an Apple TV closes no app when asked")
                .because("its home key leaves the app, and the Apple TV ends it when it likes")
                .try_this(try_home),
        );
    }
    if !act.eq_ignore_ascii_case("open") {
        return Err(
            Failure::new(Exit::Usage, format!("an app is opened, not {act}")).try_this(format!(
                "home devices {} apps open {word}",
                homekit::word_for(device)
            )),
        );
    }
    let mut session = session(network, device)?;
    let apps = listed(device, &mut session)?;
    let (id, name) = named(&apps, word).ok_or_else(|| {
        Failure::new(
            Exit::NotFound,
            format!("{} has no app called {word}", device.name),
        )
        .try_this(format!("home devices {} apps", homekit::word_for(device)))
    })?;
    session
        .ask(
            "_launchApp",
            Opack::map([("_bundleID", Opack::Text(id.clone()))]),
        )
        .map_err(|error| broke(device, &error))?;
    said(
        context,
        &json!({"schema": "net.launched/1", "device": device.id, "app": id, "name": name}),
        &format!("Asked {} to open {name}.\n", spaced(&device.name)),
    )
}

/// Presses the key `code` and lets it go, as the remote's button is.
fn pressed<S: Read + Write>(session: &mut Session<S>, code: i64) -> io::Result<()> {
    for state in [1, 2] {
        let button = Opack::map([("_hBtS", Opack::Int(state)), ("_hidC", Opack::Int(code))]);
        session.ask("_hidC", button)?;
    }
    Ok(())
}

/// Whether an Apple TV's answer to `FetchAttentionState` says it sleeps:
/// its `state` is 1 asleep, 2 its screensaver, 3 awake and 4 idle
/// (pyatv's `SystemStatus`), and none where it says another or nothing.
pub(super) fn asleep_in(answer: &Opack) -> Option<bool> {
    match answer.get("state").and_then(Opack::int)? {
        1 => Some(true),
        2..=4 => Some(false),
        _ => None,
    }
}

/// Whether the Apple TV says it's asleep where `asleep`, or awake where
/// not, asked `LOOKS` times `apart` until it does. An Apple TV too old
/// to answer says nothing of it, so isn't heard.
fn stands<S: Read + Write>(
    session: &mut Session<S>,
    asleep: bool,
    apart: Duration,
) -> io::Result<bool> {
    for look in 0..LOOKS {
        if look > 0 {
            thread::sleep(apart);
        }
        match session.ask("FetchAttentionState", Opack::map([])) {
            Err(error) if session::refusal(&error).is_some() => return Ok(false),
            answer => {
                if asleep_in(&answer?) == Some(asleep) {
                    return Ok(true);
                }
            }
        }
    }
    Ok(false)
}

/// `home devices NAME power on|standby` for an Apple TV: presses its wake
/// or sleep key, then asks until it says it stands so. Either key leaves
/// one already so as it is, so neither is asked first.
pub fn power(
    context: &Context,
    network: &Network,
    device: &Device,
    to: &str,
) -> Result<(), Failure> {
    let (code, asleep, to) = match to.to_ascii_lowercase().as_str() {
        "on" => (13, false, "on"),
        "standby" => (12, true, "standby"),
        _ => {
            return Err(
                Failure::new(Exit::Usage, format!("power is on or standby, not {to}")).try_this(
                    format!("home devices {} power standby", homekit::word_for(device)),
                ),
            );
        }
    };
    let mut session = session(network, device)?;
    let heard = pressed(&mut session, code)
        .and_then(|()| stands(&mut session, asleep, APART))
        .map_err(|error| broke(device, &error))?;
    let name = spaced(&device.name);
    let line = match (heard, asleep) {
        (true, true) => format!("{name} is asleep.\n"),
        (true, false) => format!("{name} is awake.\n"),
        (false, _) => format!("Pressed its key; {name} didn't say it's {to} within 3 s.\n"),
    };
    said(
        context,
        &json!({
            "schema": "net.powered/1", "device": device.id, "power": to,
            "sent": true, "heard": heard,
        }),
        &line,
    )
}

/// `home devices NAME press KEY` for an Apple TV: the key pressed and
/// let go, as its remote's button is.
pub fn press(
    context: &Context,
    network: &Network,
    device: &Device,
    word: &str,
) -> Result<(), Failure> {
    let code = code(word).ok_or_else(|| {
        let words: Vec<&str> = KEYS.iter().map(|(word, _)| *word).collect();
        Failure::new(
            Exit::Usage,
            format!("an Apple TV has no key net calls {word}"),
        )
        .because(format!("the keys are {}, and pause", words.join(", ")))
        .try_this(format!(
            "home devices {} press home",
            homekit::word_for(device)
        ))
    })?;
    pressed(&mut session(network, device)?, code).map_err(|error| broke(device, &error))?;
    let key = word.to_ascii_lowercase();
    said(
        context,
        &json!({"schema": "net.pressed/1", "device": device.id, "key": key, "allowed_now": false}),
        &format!(
            "Pressed {} on {}.\n",
            key.replace('-', " "),
            spaced(&device.name)
        ),
    )
}

#[cfg(test)]
#[path = "remote_tests.rs"]
mod tests;
