//! A TV's apps: which of the apps in `apps.txt` it has installed, which
//! of them are running and which is on screen. Samsung's TVs since 2022
//! don't list their apps, but each answers
//! `:8001/api/v2/applications/<id>` to anyone on the home network, with
//! `{"id", "name", "running", "visible", "version"}` for an app it has and
//! a 404 for one it hasn't, so net asks after each app it knows. The
//! command lists them all; the daemon looks each minute for the one on
//! screen (`look`), asking first after those it saw last.

use std::net::IpAddr;
use std::thread;
use std::time::Duration;

use serde_json::{Value, json};
use terminal_kit::layout::{self, Align, Room};
use terminal_kit::{Context, Exit, Failure, Pen};

use super::{allowed_before, away, off_home_now, reached, said, television, word_for};
use crate::model::{Device, Network};
use crate::sources::samsung;

/// The apps net asks after, one Samsung app id a line (apps.txt).
const KNOWN: &str = include_str!("apps.txt");

/// How long one app's answer may take: the TV is on the home network and
/// answers each in tens of milliseconds while it's on.
const ASKED: Duration = Duration::from_secs(1);

/// How many asks are out at once: enough that the list takes about a
/// second, few enough that the TV hardly notices.
const AT_ONCE: usize = 4;

/// The longest an app's answer is read to: it's five short fields.
const LONGEST: u64 = 4 * 1024;

/// The longest name an app is said with: a TV's are a few words, so one
/// longer is no app's.
const LONGEST_NAME: usize = 100;

/// An app the TV has installed, and how it stands.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct App {
    pub id: String,
    pub name: String,
    /// Whether it's running, on screen or behind.
    pub running: bool,
    /// Whether it's the one on screen.
    pub on_screen: bool,
}

/// What a TV's screen showed at a look: the app on it, and the ids of the
/// apps running, which are the likeliest to come to it next.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Screen {
    pub on_screen: Option<App>,
    pub running: Vec<String>,
}

/// The ids in `apps.txt`, in its order: each line's first word, past the
/// comments and blank lines.
pub fn known() -> impl Iterator<Item = &'static str> {
    KNOWN
        .lines()
        .filter(|line| !line.starts_with('#'))
        .filter_map(|line| line.split_whitespace().next())
}

/// Whether an app's id is one a URL's path carries as it is: Samsung's
/// are digits, or letters and dots.
pub fn plain_id(id: &str) -> bool {
    !id.is_empty()
        && id
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'.' || b == b'_')
}

/// The app the TV's answer `text` about `id` says, where it says one: its
/// name with its spaces collapsed, and how it stands. A name with a
/// control in it could steer the terminal it's said in, and one past
/// `LONGEST_NAME` is no app's, so either is none.
pub fn app_in(id: &str, text: &str) -> Option<App> {
    let said: Value = serde_json::from_str(text).ok()?;
    if said["id"].as_str() != Some(id) {
        return None;
    }
    let name = said["name"]
        .as_str()?
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ");
    if name.is_empty() || name.chars().count() > LONGEST_NAME || name.chars().any(char::is_control)
    {
        return None;
    }
    Some(App {
        id: id.to_owned(),
        name,
        running: said["running"].as_bool()?,
        on_screen: said["visible"].as_bool()?,
    })
}

/// Where the TV at `address` answers about the app `id`.
pub fn url(address: IpAddr, id: &str) -> String {
    format!(
        "http://{address}:{}/api/v2/applications/{id}",
        samsung::PORT
    )
}

/// What the TV at `address` says of the app `id`: the app, or none where
/// it hasn't it or says it otherwise than a TV does; why, where it didn't
/// answer at all.
fn asked(agent: &ureq::Agent, address: IpAddr, id: &str) -> Result<Option<App>, String> {
    match agent.get(&url(address, id)).call() {
        Ok(mut answer) => Ok(answer
            .body_mut()
            .with_config()
            .limit(LONGEST)
            .read_to_string()
            .ok()
            .and_then(|text| app_in(id, &text))),
        Err(ureq::Error::StatusCode(_)) => Ok(None),
        Err(error) => Err(error.to_string()),
    }
}

/// Asks `ask` after each of `ids`, `AT_ONCE` at a time, answering the apps
/// it found in `ids`' order, or the first reason it didn't answer.
pub fn found<'a>(
    ids: &[&'a str],
    ask: impl Fn(&'a str) -> Result<Option<App>, String> + Sync,
) -> Result<Vec<App>, String> {
    let share = ids.len().div_ceil(AT_ONCE).max(1);
    let answers: Vec<Result<Vec<App>, String>> = thread::scope(|scope| {
        let asking: Vec<_> = ids
            .chunks(share)
            .map(|some| {
                let ask = &ask;
                scope.spawn(move || {
                    let mut apps = Vec::new();
                    for id in some {
                        apps.extend(ask(id)?);
                    }
                    Ok(apps)
                })
            })
            .collect();
        asking
            .into_iter()
            .map(|one| {
                one.join()
                    .unwrap_or_else(|_| Err("an ask broke off".to_owned()))
            })
            .collect()
    });
    let mut apps = Vec::new();
    for answer in answers {
        apps.extend(answer?);
    }
    Ok(apps)
}

/// The screen now, asked through `ask` after `ids`. The apps on screen or
/// running at the `last` look are asked first, and while one of them is
/// still on screen nothing more is, so most minutes' looks are a few asks
/// rather than one for every app net knows; otherwise every one is asked.
pub fn looked<'a>(
    ids: &[&'a str],
    last: &Screen,
    ask: impl Fn(&'a str) -> Result<Option<App>, String> + Sync,
) -> Result<Screen, String> {
    let seen = |id: &&str| {
        last.on_screen.as_ref().is_some_and(|app| app.id == *id)
            || last.running.iter().any(|running| running == id)
    };
    let likeliest: Vec<&'a str> = ids.iter().copied().filter(seen).collect();
    if !likeliest.is_empty() {
        let screen = screen_of(found(&likeliest, &ask)?);
        if screen.on_screen.is_some() {
            return Ok(screen);
        }
    }
    Ok(screen_of(found(ids, &ask)?))
}

/// The screen `apps` say: the one on it, and those running.
fn screen_of(apps: Vec<App>) -> Screen {
    let running = apps
        .iter()
        .filter(|app| app.running)
        .map(|app| app.id.clone())
        .collect();
    Screen {
        on_screen: apps.into_iter().find(|app| app.on_screen),
        running,
    }
}

/// The screen of the TV at `address` now, asked through `agent` after
/// `last`: about a second while it's on and showing an app net hadn't
/// seen, an ask or two while it shows the same one.
pub fn look(agent: &ureq::Agent, address: IpAddr, last: &Screen) -> Result<Screen, String> {
    let ids: Vec<&str> = known().filter(|id| plain_id(id)).collect();
    looked(&ids, last, |id| asked(agent, address, id))
}

/// The agent a TV's apps are asked through. The TV closes a connection
/// once it has answered on it, so one kept for the next ask would be found
/// closed: each ask opens its own.
pub fn agent() -> ureq::Agent {
    ureq::Agent::config_builder()
        .timeout_global(Some(ASKED))
        .max_redirects(0)
        .max_idle_connections(0)
        .max_idle_connections_per_host(0)
        .build()
        .into()
}

/// `apps` in the order Joel looks for them: the one on screen, then the
/// others running, then the rest, each part by name in any case.
pub fn order(apps: &mut [App]) {
    apps.sort_by_cached_key(|app| (!app.on_screen, !app.running, app.name.to_lowercase()));
}

/// `net devices <name> apps`: the apps the TV has installed, which is on
/// screen and which are running. `network` is the record the TV was
/// found in, which says whether this machine is home: away, whatever
/// answers at the TV's address is a stranger's, so nothing is asked.
pub fn apps(context: &Context, network: &Network, device: &Device) -> Result<(), Failure> {
    television(device, allowed_before)?;
    let address = reached(device)?;
    if off_home_now(network) {
        return Err(away(format!("{} can't be asked", device.name)));
    }
    let agent = agent();
    let ids: Vec<&str> = known().filter(|id| plain_id(id)).collect();
    // About a second on the home network, so no wait is shown for it.
    let mut apps =
        found(&ids, |id| asked(&agent, address, id)).map_err(|why| unanswered(device, &why))?;
    order(&mut apps);
    said(
        context,
        &answer(device, &apps),
        &view(device, &apps, &context.out, context.room),
    )
}

/// Why the apps weren't listed when the TV didn't answer: likely in
/// standby, which waking ends.
fn unanswered(device: &Device, why: &str) -> Failure {
    Failure::new(Exit::Unavailable, format!("{} didn't answer", device.name))
        .because(format!("{why}; a TV in standby answers nothing"))
        .try_this(format!("net devices {} wake", word_for(device)))
}

/// `net.apps/1`: the apps a TV has installed, in `order`'s order, each
/// with whether it's running and on screen.
pub fn answer(device: &Device, apps: &[App]) -> Value {
    json!({
        "schema": "net.apps/1",
        "device": device.id,
        "apps": apps.iter().map(|app| json!({
            "id": app.id,
            "name": app.name,
            "running": app.running,
            "on_screen": app.on_screen,
        })).collect::<Vec<_>>(),
    })
}

/// The apps' columns: each app's name, and whether it's on screen or
/// running, left empty for one that's neither. Where the room is short
/// the second goes whole, since the order still says which run.
const COLUMNS: [(&str, Align); 2] = [("app", Align::Left), ("now", Align::Left)];

/// The apps as a table under the TV's name: each app, and beside it on
/// screen or running where it is.
pub fn view(device: &Device, apps: &[App], pen: &Pen, room: Room) -> String {
    let head = vec![pen.title(&device.name)];
    if apps.is_empty() {
        return layout::joined(vec![
            head,
            vec![pen.role("muted", "none of the apps net knows")],
        ]);
    }
    let rows: Vec<Vec<String>> = apps
        .iter()
        .map(|app| {
            let now = if app.on_screen {
                "on screen"
            } else if app.running {
                "running"
            } else {
                ""
            };
            vec![app.name.clone(), now.to_owned()]
        })
        .collect();
    layout::joined(vec![
        head,
        layout::table_in(&COLUMNS, &rows, pen, room, &[1]),
    ])
}

#[cfg(test)]
#[path = "apps_tests.rs"]
mod tests;
