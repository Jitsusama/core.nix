//! A TV's apps: which of the apps in `apps.txt` it has installed, which
//! of them are running and which is on screen. Samsung's TVs since 2022
//! don't list their apps, but each answers
//! `:8001/api/v2/applications/<id>` to anyone on the home network, with
//! `{"id", "name", "running", "visible", "version"}` for an app it has and
//! a 404 for one it hasn't, so net asks after each app it knows. The
//! command lists them all; the daemon looks each minute for the one on
//! screen (`Screens`), asking first after those it saw last, then only
//! those the TV said it has.

use std::collections::BTreeMap;
use std::net::{IpAddr, Ipv4Addr};
use std::thread;
use std::time::{Duration, Instant};

use serde_json::{Value, json};
use terminal_kit::layout::{self, Align, Room};
use terminal_kit::{Context, Exit, Failure, Pen};

use super::{allowed_before, away, off_home_now, reached, said, television, word_for};
use crate::model::{Device, Network, ScreenApp};
use crate::sources::samsung;

/// The apps net asks after, one Samsung app id a line (apps.txt).
const KNOWN: &str = include_str!("apps.txt");

/// How long one app's answer may take: the TV is on the home network and
/// answers each in tens of milliseconds while it's on.
const ASKED: Duration = Duration::from_secs(1);

/// How many asks are out at once: enough that the list takes about a
/// second, few enough that the TV hardly notices.
const AT_ONCE: usize = 4;

/// How long the command's list may take in all: a TV that's on says every
/// app net knows in about a second.
const LISTED: Duration = Duration::from_secs(10);

/// How long a minute's look may take in all, so whatever answers slowly
/// at a TV's address holds the daemon's minute no longer than a source's
/// read does. No ask starts past it, so a look ends within this and one
/// ask's `ASKED`.
const LOOKED: Duration = Duration::from_secs(5);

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

/// What a TV's screen showed at a look: the app on it, the ids of the
/// apps running, which are the likeliest to come to it next, and the ids
/// of the apps it has.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Screen {
    pub on_screen: Option<App>,
    pub running: Vec<String>,
    /// The ids the TV said it has at the look that asked after every app
    /// net knows, which each look after asks in their place; none until
    /// that look. A TV that sleeps is looked at afresh once it wakes, so
    /// an app installed since is found then.
    pub installed: Option<Vec<String>>,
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

/// Whether `c` is drawn as nothing, or turns or hides the text around it:
/// a control, or one of Unicode's format characters, such as the marks
/// that reverse a line's direction and the spaces of no width.
fn hidden(c: char) -> bool {
    c.is_control()
        || matches!(
            c,
            '\u{00AD}'
                | '\u{061C}'
                | '\u{180E}'
                | '\u{200B}'..='\u{200F}'
                | '\u{202A}'..='\u{202E}'
                | '\u{2060}'..='\u{2064}'
                | '\u{2066}'..='\u{206F}'
                | '\u{FEFF}'
                | '\u{FFF9}'..='\u{FFFB}'
        )
}

/// The app the TV's answer `text` about `id` says, where it says one: its
/// name with its spaces collapsed, and how it stands. A name with a
/// control in it could steer the terminal it's said in, one with a format
/// character could turn or hide the words beside it in a row, the drawer
/// or the page, and one past `LONGEST_NAME` is no app's, so each is none.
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
    if name.is_empty() || name.chars().count() > LONGEST_NAME || name.chars().any(hidden) {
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
/// it says it hasn't it (404) or says it otherwise than a TV does; why,
/// where it didn't answer, or refused to say, so a TV that won't say its
/// apps isn't taken for one showing an input.
fn asked(agent: &ureq::Agent, address: IpAddr, id: &str) -> Result<Option<App>, String> {
    let answer = agent.get(&url(address, id)).call().map(|mut answer| {
        answer
            .body_mut()
            .with_config()
            .limit(LONGEST)
            .read_to_string()
            .ok()
    });
    app_answered(id, answer)
}

/// What `answer`, the TV's page about the app `id` or why it gave none,
/// says of it, as `asked` says.
fn app_answered(
    id: &str,
    answer: Result<Option<String>, ureq::Error>,
) -> Result<Option<App>, String> {
    match answer {
        Ok(text) => Ok(text.and_then(|text| app_in(id, &text))),
        Err(ureq::Error::StatusCode(404)) => Ok(None),
        Err(ureq::Error::StatusCode(status)) => Err(format!("it refused to say: {status}")),
        Err(error) => Err(error.to_string()),
    }
}

/// Asks `ask` after each of `ids`, `AT_ONCE` at a time, answering the apps
/// it found in `ids`' order, or the first reason it didn't answer. No ask
/// starts once `within` has passed, which is then the reason.
pub fn found<'a>(
    ids: &[&'a str],
    within: Duration,
    ask: impl Fn(&'a str) -> Result<Option<App>, String> + Sync,
) -> Result<Vec<App>, String> {
    let by = Instant::now() + within;
    let late = format!("it didn't say its apps within {} seconds", within.as_secs());
    let share = ids.len().div_ceil(AT_ONCE).max(1);
    let answers: Vec<Result<Vec<App>, String>> = thread::scope(|scope| {
        let asking: Vec<_> = ids
            .chunks(share)
            .map(|some| {
                let (ask, late) = (&ask, &late);
                scope.spawn(move || {
                    let mut apps = Vec::new();
                    for id in some {
                        if Instant::now() >= by {
                            return Err(late.clone());
                        }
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

/// The screen now, asked through `ask` after `ids` within `within`. The
/// apps on screen or running at the `last` look are asked first, and
/// while one of them is still on screen nothing more is, so most minutes'
/// looks are a few asks. Otherwise the apps the TV said it has are asked,
/// or, at the first look, every one net knows, which says which it has;
/// so a TV showing an input asks after its own apps each minute, not
/// after every app net knows.
pub fn looked<'a>(
    ids: &[&'a str],
    last: &Screen,
    within: Duration,
    ask: impl Fn(&'a str) -> Result<Option<App>, String> + Sync,
) -> Result<Screen, String> {
    let by = Instant::now() + within;
    let left = || by.saturating_duration_since(Instant::now());
    let seen = |id: &&str| {
        last.on_screen.as_ref().is_some_and(|app| app.id == *id)
            || last.running.iter().any(|running| running == id)
    };
    let likeliest: Vec<&'a str> = ids.iter().copied().filter(seen).collect();
    if !likeliest.is_empty() {
        let screen = screen_of(found(&likeliest, left(), &ask)?, last.installed.clone());
        if screen.on_screen.is_some() {
            return Ok(screen);
        }
    }
    if let Some(installed) = &last.installed {
        let has = |id: &&str| installed.iter().any(|one| one == id);
        let asking: Vec<&'a str> = ids.iter().copied().filter(has).collect();
        return Ok(screen_of(
            found(&asking, left(), &ask)?,
            Some(installed.clone()),
        ));
    }
    let apps = found(ids, left(), &ask)?;
    let installed = apps.iter().map(|app| app.id.clone()).collect();
    Ok(screen_of(apps, Some(installed)))
}

/// The screen `apps` say: the one on it, and those running, beside the
/// apps the TV is known to have.
fn screen_of(apps: Vec<App>, installed: Option<Vec<String>>) -> Screen {
    let running = apps
        .iter()
        .filter(|app| app.running)
        .map(|app| app.id.clone())
        .collect();
    Screen {
        on_screen: apps.into_iter().find(|app| app.on_screen),
        running,
        installed,
    }
}

/// The screen of the TV at `address` now, asked through `agent` after
/// `last`: about a second at its first look, an ask or two while it shows
/// the same app, and one for each app it has while it shows another.
pub fn look(agent: &ureq::Agent, address: IpAddr, last: &Screen) -> Result<Screen, String> {
    let ids: Vec<&str> = known().filter(|id| plain_id(id)).collect();
    looked(&ids, last, LOOKED, |id| asked(agent, address, id))
}

/// What each TV's screen showed at its last look, and why each whose
/// last look failed failed, so a failing look is said once, again when
/// its reason changes, and again once it's looked at, rather than each
/// minute.
#[derive(Debug, Default)]
pub struct Screens {
    shown: BTreeMap<String, Screen>,
    failing: BTreeMap<String, String>,
}

impl Screens {
    /// Asks each TV in `televisions` that answered this minute as itself,
    /// saying it's on, which app is on its screen, through `look`, and
    /// sets it as the TV's app; answers the lines to say of it. While the
    /// last record took this machine as `away`, whatever answers at a TV's
    /// address is a stranger's, so none is asked and every screen is
    /// forgotten. A TV in standby, silent, gone, or answering with
    /// another's hardware address is asked nothing and forgotten, so the
    /// look once it's back starts afresh. One whose look fails says no app
    /// this minute, since an old look's app isn't on its screen now, and
    /// keeps its last look, so the next asks after the same apps first.
    pub fn look(
        &mut self,
        televisions: &mut [samsung::Asked],
        away: bool,
        look: impl Fn(IpAddr, &Screen) -> Result<Screen, String>,
    ) -> Vec<String> {
        let mut said = Vec::new();
        if away {
            self.shown.clear();
            self.failing.clear();
            return said;
        }
        let listed = |mac: &String| televisions.iter().any(|tv| &tv.mac == mac);
        self.shown.retain(|mac, _| listed(mac));
        self.failing.retain(|mac, _| listed(mac));
        for tv in televisions {
            let Some(address) = lookable(tv) else {
                self.shown.remove(&tv.mac);
                self.failing.remove(&tv.mac);
                continue;
            };
            let last = self.shown.get(&tv.mac).cloned().unwrap_or_default();
            match look(address, &last) {
                Ok(screen) => {
                    tv.app = screen.on_screen.as_ref().map(|app| ScreenApp {
                        id: app.id.clone(),
                        name: app.name.clone(),
                    });
                    self.shown.insert(tv.mac.clone(), screen);
                    if self.failing.remove(&tv.mac).is_some() {
                        said.push(format!(
                            "net: the TV {}'s screen is looked at again",
                            tv.mac
                        ));
                    }
                }
                Err(why) => {
                    if self.failing.get(&tv.mac) != Some(&why) {
                        said.push(format!(
                            "net: the TV {}'s screen couldn't be looked at: {why}",
                            tv.mac
                        ));
                    }
                    self.failing.insert(tv.mac.clone(), why);
                }
            }
        }
        said
    }
}

/// Where `tv` is looked at: the IPv4 address it was asked at, as the
/// command reaches a TV, where it answered this minute as the TV eero
/// lists by its hardware address, saying it's on; none otherwise.
fn lookable(tv: &samsung::Asked) -> Option<IpAddr> {
    let samsung::Reply::Page(page) = &tv.reply else {
        return None;
    };
    if !samsung::on_now(page) || !samsung::answered_by(page, &tv.mac) {
        return None;
    }
    let address = tv.address.as_deref()?.parse::<Ipv4Addr>().ok()?;
    Some(IpAddr::V4(address))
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
    let mut apps = found(&ids, LISTED, |id| asked(&agent, address, id))
        .map_err(|why| unanswered(device, &why))?;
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
