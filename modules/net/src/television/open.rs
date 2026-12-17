//! Opening and closing one of a TV's apps: `home devices <name> apps open
//! <app>`, and `close`. Samsung's TVs open an app on a POST to
//! `:8001/api/v2/applications/<id>` and close it on a DELETE there, from
//! anyone on the home network, as they say its page to a GET (apps.rs).
//! Nothing is sent until the box at the TV's address has said, on its own
//! page, the hardware address eero lists the TV by, and said so again
//! just before the act goes, so a box given that address on another
//! network, or at home since, is sent nothing. The app is named by its
//! name, in any case, or its id, and found among those the TV says it
//! has, so no other id reaches the TV. Its page is then read until it
//! stands as asked: on screen once opened, no longer running or on screen
//! once closed.
//!
//! Long because naming, proving, sending and settling are one act whose
//! steps share its types and failures, read in the order they run.

use std::io::ErrorKind;
use std::net::IpAddr;
use std::thread;
use std::time::{Duration, Instant};

use serde_json::{Value, json};
use terminal_kit::layout::spaced;
use terminal_kit::{Context, Exit, Failure};

use super::super::power::{Stands, mine, standing};
use super::super::{
    allowed_before, away, off_home_now, reached, said, stranger, television, unanswered, word_for,
};
use super::{
    ASKED, App, KNOWN, LISTED, OTHERWISE, REFUSED, Sweep, WARMS, agent, asked, found, known,
    listed, plain_id, refused, unlisted, url,
};
use crate::model::{Device, Network, ScreenApp};
use crate::sources::samsung;

/// How long an app opened has to come on screen, or one closed to stop:
/// an app takes a few seconds to start.
const SETTLES: Duration = Duration::from_secs(10);

/// How long apart the app's page is read while it settles.
const APART: Duration = Duration::from_millis(500);

/// How long the TV has to answer an act once it's reached: a TV may
/// answer the POST only once the app has begun to start, longer than the
/// second a page takes.
const SENDING: Duration = Duration::from_secs(5);

/// How long the TV's own page has to answer, as the daemon gives it: it
/// says more than an app's page, and more slowly.
const PAGED: Duration = Duration::from_secs(2);

/// What Joel asks of an app.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Act {
    Open,
    Close,
}

impl Act {
    /// The act `word` names, in any case.
    fn named(word: &str) -> Option<Act> {
        [Act::Open, Act::Close]
            .into_iter()
            .find(|act| act.word().eq_ignore_ascii_case(word))
    }

    /// Whether `app` stands as this act leaves it: on screen once opened,
    /// neither running nor on screen once closed, since a TV may say an
    /// app on its screen without saying it running.
    fn done(self, app: &App) -> bool {
        match self {
            Act::Open => app.on_screen,
            Act::Close => !app.running && !app.on_screen,
        }
    }

    /// The word Joel types for it.
    fn word(self) -> &'static str {
        match self {
            Act::Open => "open",
            Act::Close => "close",
        }
    }
}

/// What's asked: which act on the app Joel named, of the TV eero lists by
/// `mac`, and whether this machine is likely away from home.
struct Asking<'a> {
    act: Act,
    app: &'a str,
    mac: &'a str,
    away: bool,
}

/// How an act ended, once the TV was asked it or had no need to be.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Ended {
    /// The app already stood as asked, so nothing was sent.
    Already,
    /// The app came to stand as asked within `SETTLES`.
    Settled,
    /// It didn't within `SETTLES`: what failed in place of the TV's
    /// answer to the act, where none came, and whether any read of the
    /// app's page was answered after it.
    Unsettled {
        unanswered: Option<String>,
        heard: bool,
    },
}

/// What the box at the TV's address said when asked its page.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Paged {
    /// Its page, as its text.
    Page(String),
    /// It didn't answer: why.
    Silent(String),
    /// It answered with what isn't a page: a status, or more than a TV's
    /// page says.
    Otherwise(String),
    /// This machine couldn't ask, which says nothing of the TV: why.
    Unsent(String),
}

/// Why the TV didn't take an act.
#[derive(Debug, PartialEq, Eq)]
enum Missed {
    /// It said it hasn't the app (404), as one removed since it was listed.
    Gone,
    /// It refused, with the status it gave, a redirect included.
    Refused(u16),
    /// It wasn't reached, with why.
    Unreachable(String),
    /// It was reached, but no status came back within `SENDING`, so it
    /// may have taken it: what failed in its place.
    Unanswered(String),
}

/// Why nothing was sent, or what the TV said to what was.
#[derive(Debug, PartialEq, Eq)]
enum Unacted {
    /// This machine is likely away from home.
    Away,
    /// No app was named.
    Unsaid,
    /// The TV's page, asked twice, went unanswered: why.
    Silent(String),
    /// The TV's page said it's on, and it said nothing of any app it was
    /// asked of: why, as one just woken does for up to a minute, and
    /// whether it refused each for good (`listed::refused`).
    Quiet(String, bool),
    /// The box at its address isn't the TV: what it answered, where that
    /// wasn't a page, or none, where its page doesn't give the hardware
    /// address eero lists the TV by.
    Stranger(Option<String>),
    /// The TV says it's in standby.
    Standby,
    /// The TV doesn't say it's on: its page gives no power, or another.
    Unpowered,
    /// No app the TV says it has goes by the name, with how many of the
    /// ids the name may be net didn't learn either way of (`unsure_of`).
    Unnamed(usize),
    /// The app of this name the TV said is neither running nor on screen,
    /// and net didn't learn either way of this many more of the ids
    /// `apps.txt` lists under its name, so one of them may be the one that is.
    Unsure(String, usize),
    /// Several apps, not one app's ids, go by the name: their ids.
    Several(Vec<String>),
    /// The act was sent to the app of this name, and the TV didn't take it.
    Missed(String, Missed),
}

/// Whether the app came to stand as asked while its page was read.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Stood {
    Yes,
    /// Its page was answered, never standing as asked.
    No,
    /// No read of its page was answered.
    Unheard,
}

/// `word` with one space wherever it has any, as the TV's names have.
fn spaced_out(word: &str) -> String {
    word.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// The apps of `apps` that `word` names: the one by its id, or those by
/// their name in any case.
fn named<'a>(apps: &'a [App], word: &str) -> Vec<&'a App> {
    let word = spaced_out(word);
    if let Some(app) = apps.iter().find(|app| app.id == word) {
        return vec![app];
    }
    let lower = word.to_lowercase();
    apps.iter()
        .filter(|app| app.name.to_lowercase() == lower)
        .collect()
}

/// How long an act may wait on a TV saying nothing of its apps while its
/// page says it's on, as one just woken does: chosen by who waits, not by
/// what the record holds.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Patience {
    /// Someone at a terminal, shown the wait: up to `WARMS`, as the list.
    Shown,
    /// The daemon, acting under the TV's turn for a caller that stopped
    /// waiting at five seconds: one list at most, so a press or standby
    /// behind it waits seconds rather than a minute.
    Turn,
}

impl Patience {
    /// How long the list is asked again while the TV says nothing.
    fn warms(self) -> Duration {
        match self {
            Patience::Shown => WARMS,
            Patience::Turn => Duration::ZERO,
        }
    }
}

/// The apps an act looks among: the `heard` ids alone where a look heard
/// the app and the TV says anything of them, as a row's act does in about
/// a second; otherwise every app, as `list` asks them. A narrowed ask the
/// TV said nothing to is listed after all, so one lost ask isn't taken
/// for the TV's silence, and a TV just woken is waited on as its caller
/// would.
fn swept(
    heard: &[String],
    ask: impl FnOnce(&[&str]) -> Sweep,
    list: impl FnOnce() -> Sweep,
) -> Sweep {
    if !heard.is_empty() {
        let ids: Vec<&str> = heard.iter().map(String::as_str).collect();
        let sweep = ask(&ids);
        if sweep.silence(LISTED).is_none() {
            return sweep;
        }
    }
    list()
}

/// The ids to ask the TV of first for `word`, where the apps the house
/// says `device` has name it: those, and every id `apps.txt` lists under
/// the same name, as one of them may be the app running, in `apps.txt`'s
/// order as a list asks them, so the first idle one taken is the same.
/// An id the record holds that isn't plain is left out, as no id but a
/// plain one reaches the TV's URL. None where the house names no such
/// app, as before a look heard the apps. The word is matched by the
/// names the house holds, which are `apps.txt`'s: a TV calling two apps
/// by one name that `apps.txt` names apart is refused as several only
/// where both are asked, as a list asks them.
fn heard_ids(device: &Device, word: &str) -> Vec<String> {
    let apps: Vec<App> = device
        .television
        .iter()
        .flat_map(|said| &said.apps)
        .filter(|app| plain_id(&app.id))
        .map(|app| App {
            id: app.id.clone(),
            name: app.name.clone(),
            running: false,
            on_screen: false,
        })
        .collect();
    let chosen: Vec<&str> = named(&apps, word)
        .into_iter()
        .map(|app| app.id.as_str())
        .collect();
    let names: Vec<&str> = chosen.iter().filter_map(|id| listed_as(id)).collect();
    let alike = |id: &&str| listed_as(id).is_some_and(|name| names.contains(&name));
    let mut ids: Vec<String> = known()
        .filter(|id| plain_id(id) && (chosen.contains(id) || alike(id)))
        .map(str::to_owned)
        .collect();
    // Once each, as a record may name one twice, and one asked twice comes
    // back as two apps of one name, refused as several.
    for id in chosen.iter().filter(|id| listed_as(id).is_none()) {
        if !ids.iter().any(|kept| kept == id) {
            ids.push((*id).to_owned());
        }
    }
    ids
}

/// The name `apps.txt` lists the app `id` under, where it lists it.
fn listed_as(id: &str) -> Option<&'static str> {
    KNOWN
        .lines()
        .filter(|line| !line.starts_with('#'))
        .find_map(|line| {
            let (first, name) = line.split_once(char::is_whitespace)?;
            (first == id).then(|| name.trim())
        })
}

/// The one app `several` of one name are, where `apps.txt` lists each
/// under one name, as an app's ids are, changed with the TV's year: the
/// one on screen, else one running, else the first. Apps it lists under
/// two names, or doesn't list, are two apps, and their ids come back.
fn one_app(several: &[&App]) -> Result<App, Vec<String>> {
    let listed = several.first().and_then(|app| listed_as(&app.id));
    let one = listed.is_some() && several.iter().all(|app| listed_as(&app.id) == listed);
    let chosen = several
        .iter()
        .find(|app| app.on_screen)
        .or_else(|| several.iter().find(|app| app.running))
        .or_else(|| several.first());
    match chosen {
        Some(app) if one => Ok((*app).clone()),
        _ => Err(several.iter().map(|app| app.id.clone()).collect()),
    }
}

/// The ids `sweep` didn't hear of, for a word net doesn't list: those
/// left unasked, failed or put off by a 5xx, a 408, a 425 or a 429, as a
/// TV just woken may be busy; not one refused by another 4xx or answered
/// with a page no app's, which the TV may give at each ask.
fn ids_unheard(sweep: &Sweep) -> impl Iterator<Item = &str> {
    sweep
        .unsure
        .iter()
        .filter(|(_, why)| !said_for_good(why))
        .map(|(id, _)| id.as_str())
        .chain(sweep.unasked.iter().map(String::as_str))
}

/// The statuses of 4xx that mean later: the request timed out, came too
/// early, or came too often.
const LATER: [u16; 3] = [408, 425, 429];

/// Whether `why`, a sweep's reason for an id unsaid, may be an answer
/// the TV gives at each ask: a page no app's, or a 4xx not meaning later.
pub(super) fn said_for_good(why: &str) -> bool {
    let status = why
        .strip_prefix(REFUSED)
        .and_then(|rest| rest.strip_prefix(": "))
        .and_then(|status| status.parse::<u16>().ok());
    why == OTHERWISE
        || status.is_some_and(|status| (400..500).contains(&status) && !LATER.contains(&status))
}

/// How many of the ids `sweep` didn't hear of `word` may name. A word
/// that is an id net knows, or a name `apps.txt` lists, names only those
/// ids: one the TV said it hasn't isn't the app, and one net didn't learn
/// either way of, for any reason, may be. Any other word may be the TV's
/// own name for any id unheard, as the TV names its apps; one it may
/// refuse at each ask isn't counted, so a typo's wait ends.
fn unsure_of(sweep: &Sweep, word: &str) -> usize {
    let word = spaced_out(word);
    let lower = word.to_lowercase();
    let theirs: Vec<&str> = known()
        .filter(|id| *id == word || listed_as(id).is_some_and(|name| name.to_lowercase() == lower))
        .collect();
    if theirs.is_empty() {
        return ids_unheard(sweep).count();
    }
    sweep.unsaid().filter(|id| theirs.contains(id)).count()
}

/// How many ids `apps.txt` lists under the name it lists `id` under net
/// didn't learn either way of in `sweep`, for any reason: the app's other
/// ids, the TV's year's among them. A refusal or a page no app's says nothing of
/// whether the app runs by that id, so a close isn't said done beside one.
fn alike_unsaid(sweep: &Sweep, id: &str) -> usize {
    listed_as(id).map_or(0, |name| {
        sweep
            .unsaid()
            .filter(|other| listed_as(other) == Some(name))
            .count()
    })
}

/// What the box at `address` says of the TV by `mac`, its own page asked
/// as an act asks it, for the list of its apps to wait on and to word its
/// failure by.
pub(super) fn stands(mac: &str, address: IpAddr) -> Stands {
    let (paging, at) = (paging(PAGED), samsung::url(&address.to_string()));
    standing(mac, &mut || page(&paging, &at))
}

/// Whether the box at the TV's address is the TV, on, as `standing`
/// reads its page: asked again once where it went unanswered, and giving
/// the hardware address `mac`.
fn proven(mac: &str, ask: &mut impl FnMut() -> Paged) -> Result<(), Unacted> {
    match standing(mac, ask) {
        Stands::On => Ok(()),
        Stands::Standby => Err(Unacted::Standby),
        Stands::Silent(why) | Stands::Unsent(why) => Err(Unacted::Silent(why)),
        Stands::Stranger(what) => Err(Unacted::Stranger(what)),
        Stands::Unpowered => Err(Unacted::Unpowered),
    }
}

/// `asking`'s act, asked of the TV in turn: its own `page`, which must
/// prove it the TV and on; then the `sweep` of its apps, among which the
/// app is named; then, unless the app already stands as asked, its page
/// again, as the sweep may take seconds in which the address can move,
/// and `send` of the act; then `settle`, asking after the app until it
/// stands as asked. Away, or with no app named, nothing is asked. An app
/// named by its name and found idle isn't said closed while net didn't
/// learn either way of another of its ids, as that one may be the app running; it's
/// opened by the id found, and one named by its id is that id alone.
fn acted(
    asking: &Asking,
    mut page: impl FnMut() -> Paged,
    sweep: impl FnOnce() -> Sweep,
    send: impl FnOnce(&App, Act) -> Result<(), Missed>,
    settle: impl FnOnce(&str) -> Stood,
) -> Result<(App, Ended), Unacted> {
    if asking.app.split_whitespace().next().is_none() {
        return Err(Unacted::Unsaid);
    }
    if asking.away {
        return Err(Unacted::Away);
    }
    proven(asking.mac, &mut page)?;
    let sweep = sweep();
    if let Some(why) = sweep.silence(LISTED) {
        return Err(Unacted::Quiet(why, refused(&sweep)));
    }
    let app = match named(&sweep.apps, asking.app)[..] {
        [] => return Err(Unacted::Unnamed(unsure_of(&sweep, asking.app))),
        [app] => app.clone(),
        ref several => one_app(several).map_err(Unacted::Several)?,
    };
    let siblings = alike_unsaid(&sweep, &app.id);
    let idle = !app.running && !app.on_screen;
    if asking.act == Act::Close && idle && app.id != spaced_out(asking.app) && siblings > 0 {
        return Err(Unacted::Unsure(app.name, siblings));
    }
    if asking.act.done(&app) {
        return Ok((app, Ended::Already));
    }
    proven(asking.mac, &mut page)?;
    let unanswered = match send(&app, asking.act) {
        Ok(()) => None,
        Err(Missed::Unanswered(why)) => Some(why),
        Err(missed) => return Err(Unacted::Missed(app.name, missed)),
    };
    let ended = match settle(&app.id) {
        Stood::Yes => Ended::Settled,
        Stood::No => Ended::Unsettled {
            unanswered,
            heard: true,
        },
        Stood::Unheard => Ended::Unsettled {
            unanswered,
            heard: false,
        },
    };
    Ok((app, ended))
}

/// The agent the TV's own page is asked through: within `within`, as
/// the daemon asks it, following no redirect, and keeping no connection,
/// as the TV closes each once it has answered, so each ask, the second
/// proof's too, is a fresh one to whatever holds the address then.
pub(crate) fn paging(within: Duration) -> ureq::Agent {
    crate::sources::unproxied()
        .timeout_global(Some(within))
        .max_redirects(0)
        .max_idle_connections(0)
        .max_idle_connections_per_host(0)
        .build()
        .into()
}

/// What the box at `url` says when asked the TV's own page.
pub(crate) fn page(agent: &ureq::Agent, url: &str) -> Paged {
    paged(agent.get(url).call().and_then(|mut answer| {
        let status = answer.status().as_u16();
        let text = answer
            .body_mut()
            .with_config()
            .limit(samsung::LONGEST)
            .read_to_string()?;
        Ok((status, text))
    }))
}

/// What a `read` of the TV's own page, its status and text, comes to:
/// only a 200 is a page. A redirect, which the agent hands back
/// unfollowed, or another status, is what isn't, as is more than a TV's
/// page says.
fn paged(read: Result<(u16, String), ureq::Error>) -> Paged {
    match read {
        Ok((200, text)) => Paged::Page(text),
        Ok((status, _)) | Err(ureq::Error::StatusCode(status)) => {
            Paged::Otherwise(format!("it answered {status}"))
        }
        Err(ureq::Error::BodyExceedsLimit(_)) => {
            Paged::Otherwise("it said more than a TV's page does".to_owned())
        }
        Err(error) if mine(&error) => Paged::Unsent(error.to_string()),
        Err(error) => Paged::Silent(error.to_string()),
    }
}

/// What the TV's `answer` to an act says: it took it, or why not. Only a
/// 2xx is taken; a redirect, which the agent hands back unfollowed, is
/// refused. Only a failure that can't have carried the act leaves the TV
/// unreached; any other, a wait run out or a connection dropped once the
/// act went, leaves it maybe taken, to be read after.
fn missed_by<T>(answer: Result<ureq::http::Response<T>, ureq::Error>) -> Result<(), Missed> {
    let by_status = |status: u16| match status {
        404 => Missed::Gone,
        status => Missed::Refused(status),
    };
    match answer {
        Ok(answer) if answer.status().is_success() => Ok(()),
        Ok(answer) => Err(by_status(answer.status().as_u16())),
        Err(ureq::Error::StatusCode(status)) => Err(by_status(status)),
        Err(error) if unsent(&error) => Err(Missed::Unreachable(error.to_string())),
        Err(error) => Err(Missed::Unanswered(error.to_string())),
    }
}

/// Whether `error` came before an act could reach the TV: its address
/// not resolved, or no connection made to it, this machine's own
/// refusal to make one included.
fn unsent(error: &ureq::Error) -> bool {
    match error {
        ureq::Error::Timeout(ureq::Timeout::Resolve | ureq::Timeout::Connect)
        | ureq::Error::HostNotFound
        | ureq::Error::ConnectionFailed => true,
        ureq::Error::Io(io) => {
            matches!(
                io.kind(),
                ErrorKind::ConnectionRefused | ErrorKind::HostUnreachable
            ) || mine(error)
        }
        _ => false,
    }
}

/// The agent an act is sent through: reached as a page is, within a
/// second, then given `answering` to answer, following no redirect.
fn sending(answering: Duration) -> ureq::Agent {
    crate::sources::unproxied()
        .timeout_connect(Some(ASKED))
        .timeout_send_request(Some(ASKED))
        .timeout_recv_response(Some(answering))
        .max_redirects(0)
        .max_idle_connections(0)
        .max_idle_connections_per_host(0)
        .build()
        .into()
}

/// Sends `act` to an app's page at `url`: a POST opens it, a DELETE
/// closes it. The word the TV answers with says nothing more than its
/// status does, so it isn't read.
fn sent(agent: &ureq::Agent, url: &str, act: Act) -> Result<(), Missed> {
    match act {
        Act::Open => missed_by(agent.post(url).send_empty()),
        Act::Close => missed_by(agent.delete(url).call()),
    }
}

/// Asks `ask` after the app about `apart` apart until it stands as `act`
/// leaves it or `until` passes, answering whether it did, and whether any
/// ask was answered if not. An ask that fails, or doesn't find the app,
/// is asked again, so a TV slow to start an app is said slow rather than
/// failed.
fn settled(
    act: Act,
    until: Instant,
    apart: Duration,
    mut ask: impl FnMut() -> Result<Option<App>, String>,
) -> Stood {
    let mut heard = false;
    loop {
        match ask() {
            Ok(Some(app)) if act.done(&app) => return Stood::Yes,
            Ok(_) => heard = true,
            // Asked again until `until`, and said as unheard after it.
            Err(_) => {}
        }
        let left = until.saturating_duration_since(Instant::now());
        if left.is_zero() {
            return if heard { Stood::No } else { Stood::Unheard };
        }
        thread::sleep(left.min(apart));
    }
}

/// `home devices <name> apps <act> <app>`: opens or closes the app the TV
/// says it has by that name or id, waiting until it stands as asked or
/// `SETTLES` passes. `network` is the record the TV was found in, which
/// says whether this machine is likely away, when nothing is asked; at
/// home, or away before the record says so, the box at the TV's address
/// is sent nothing unless it gives the TV's own hardware address. The
/// apps a look heard that the word names are asked after first, where the
/// record lists any (`heard_ids`), and every app otherwise, waited on as
/// `patience` says. It answers the app it acted on, so a caller needn't
/// match the word again.
pub fn act(
    context: &Context,
    network: &Network,
    device: &Device,
    (act_word, word): (&str, &str),
    patience: Patience,
) -> Result<ScreenApp, Failure> {
    let act = Act::named(act_word).ok_or_else(|| unknown(device, act_word))?;
    // Said before what the TV's state is, as the caller's own mistake.
    if word.split_whitespace().next().is_none() {
        return Err(which(device, act));
    }
    let mac = television(device, allowed_before)?;
    let address = reached(device)?;
    let asking = Asking {
        act,
        app: word,
        mac,
        away: off_home_now(network),
    };
    let (agent, paging, at) = (agent(), paging(PAGED), samsung::url(&address.to_string()));
    let mut waiting = None;
    let heard = heard_ids(device, word);
    let acted = acted(
        &asking,
        || page(&paging, &at),
        || {
            swept(
                &heard,
                |ids| {
                    found(ids, Instant::now() + LISTED, |id| {
                        asked(&agent, address, id)
                    })
                },
                || listed(context, device, &agent, address, patience.warms()),
            )
        },
        |app, sending_act| {
            let doing = match sending_act {
                Act::Open => "opening",
                Act::Close => "closing",
            };
            let words = format!("{doing} {} on {}", app.name, device.name);
            waiting = context.wait(&words).ok();
            sent(&sending(SENDING), &url(address, &app.id), sending_act)
        },
        |id| {
            settled(act, Instant::now() + SETTLES, APART, || {
                asked(&agent, address, id)
            })
        },
    );
    if let Some(waiting) = waiting {
        let _ = match wait_end(device, act, &acted) {
            Ok(words) => waiting.done(&words),
            Err(words) => waiting.failed(&words),
        };
    }
    let (app, answer, words) = ended_as(device, act, word, acted)?;
    said(context, &answer, &words)?;
    Ok(ScreenApp {
        id: app.id,
        name: app.name,
    })
}

/// How the wait shown once an act is sent ends: done once the app stands
/// as asked, and failed otherwise with what's known, so it says nothing
/// the failure under it gainsays: the app's state where its page was
/// read after, and the TV gone quiet where none was.
fn wait_end(
    device: &Device,
    act: Act,
    acted: &Result<(App, Ended), Unacted>,
) -> Result<String, String> {
    match acted {
        Ok((_, Ended::Settled | Ended::Already)) => Ok(format!("{} took it", device.name)),
        Ok((_, Ended::Unsettled { heard: false, .. })) => {
            Err(format!("{} stopped answering", device.name))
        }
        Ok((app, Ended::Unsettled { .. })) => Err(match act {
            Act::Open => format!("{} isn't on screen yet", app.name),
            Act::Close => format!("{} is still running", app.name),
        }),
        Err(_) => Err(format!("{} didn't {} it", device.name, act.word())),
    }
}

/// What an act's end comes to: the app, the answer and its line where
/// the app stands as asked, or the failure. One sent that didn't come to
/// stand so fails, worth trying again, so no act not done exits 0.
fn ended_as(
    device: &Device,
    act: Act,
    word: &str,
    acted: Result<(App, Ended), Unacted>,
) -> Result<(App, Value, String), Failure> {
    match acted {
        Ok((app, Ended::Unsettled { unanswered, heard })) => {
            Err(unsettled(device, act, &app, unanswered.as_deref(), heard))
        }
        Ok((app, ended)) => {
            let already = ended == Ended::Already;
            let words = line(act, already, &device.name, &app.name);
            let answer = answer(device, act, &app, already);
            Ok((app, answer, words))
        }
        Err(unacted) => Err(unacted_as(device, act, word, unacted)),
    }
}

/// What's said of an act on the app `app` on the TV `tv` that stands as
/// asked, by whether it `already` did.
fn line(act: Act, already: bool, tv: &str, app: &str) -> String {
    let (tv, app) = (spaced(tv), spaced(app));
    match (act, already) {
        (Act::Open, true) => format!("{app} is already on screen on {tv}.\n"),
        (Act::Close, true) => format!("{app} isn't running on {tv}.\n"),
        (Act::Open, false) => format!("Opened {app} on {tv}.\n"),
        (Act::Close, false) => format!("Closed {app} on {tv}.\n"),
    }
}

/// `net.opened/1` or `net.closed/1`: which app of which TV, whether it
/// `already` stood as asked, so nothing was sent, and that it stands so
/// now, which every answer says: an act that didn't come to stand so
/// fails instead.
fn answer(device: &Device, act: Act, app: &App, already: bool) -> Value {
    let schema = match act {
        Act::Open => "net.opened/1",
        Act::Close => "net.closed/1",
    };
    json!({
        "schema": schema,
        "device": device.id,
        "app": app.id,
        "name": app.name,
        "already": already,
        "settled": true,
    })
}

/// Why an act sent didn't come to stand as asked within `SETTLES`: by
/// what failed in place of the TV's answer to it, where it was
/// `unanswered`, and whether its page was `heard` from after. It's worth
/// trying again, as an app can be slow to start.
fn unsettled(
    device: &Device,
    act: Act,
    app: &App,
    unanswered: Option<&str>,
    heard: bool,
) -> Failure {
    let (tv, name) = (&device.name, &app.name);
    let after = SETTLES.as_secs();
    let standing = match act {
        Act::Open => "isn't on screen",
        Act::Close => "is still running",
    };
    let what = match (unanswered, heard) {
        (None, true) => format!("{tv} took it, but {name} {standing} after {after} s"),
        (None, false) => format!("{tv} took it, then stopped answering"),
        (Some(_), true) => format!("{tv} didn't answer, and {name} {standing} after {after} s"),
        (Some(_), false) => {
            format!("{tv} stopped answering once asked to {} {name}", act.word())
        }
    };
    let read = if heard {
        format!("net read {name}'s page for {after} s, and an app may be slow to start")
    } else {
        format!("net read {name}'s page for {after} s, and the TV answered none")
    };
    let why = match unanswered {
        Some(failed) => format!("the act met {failed}; {read}"),
        None => read,
    };
    Failure::new(Exit::TryAgain, what)
        .because(why)
        .try_this(format!("home devices {} apps", word_for(device)))
}

/// Why nothing was done for an act net doesn't know.
fn unknown(device: &Device, act: &str) -> Failure {
    Failure::new(Exit::Usage, format!("net can't {act} a TV's app"))
        .because("it opens or closes one, or lists them")
        .try_this(format!("home devices {} apps", word_for(device)))
}

/// Why nothing was done for an act naming no app.
fn which(device: &Device, act: Act) -> Failure {
    Failure::new(Exit::Usage, format!("{} which app?", act.word()))
        .because("an app is named by its name or its id, as the list says them")
        .try_this(format!("home devices {} apps", word_for(device)))
}

/// Why nothing was sent, or what the TV said to what was, in the three
/// parts every failure has.
fn unacted_as(device: &Device, act: Act, word: &str, unacted: Unacted) -> Failure {
    let name = &device.name;
    let here = word_for(device);
    match unacted {
        Unacted::Away => away(format!("{name} can't be asked")),
        Unacted::Unsaid => which(device, act),
        Unacted::Silent(why) => unanswered(device, &why),
        Unacted::Quiet(why, refused) => unlisted(device, Stands::On, &why, refused),
        Unacted::Stranger(what) => stranger(device, what),
        Unacted::Standby => Failure::new(Exit::Unavailable, format!("{name} is in standby"))
            .because(format!(
                "its page says so, and a TV in standby can't {} an app",
                act.word()
            ))
            .try_this(format!("home devices {here} wake")),
        Unacted::Unpowered => {
            Failure::new(Exit::Unavailable, format!("{name} doesn't say it's on"))
                .because(
                    "its page gives no power of on, and net acts only on a TV that says it's on",
                )
                .try_this(format!("home devices {here}"))
        }
        Unacted::Unnamed(unsure) => unnamed(device, word, unsure),
        Unacted::Unsure(app, others) => Failure::new(
            Exit::TryAgain,
            format!("net can't tell yet whether {app} is running on {name}"),
        )
        .because(format!(
            "{name} says it isn't by one of its ids, and net didn't learn either way of \
             {others} more of them"
        ))
        .try_this(format!("home devices {here} apps")),
        Unacted::Several(ids) => Failure::new(
            Exit::Usage,
            format!("{name} has {} apps net calls {word}", ids.len()),
        )
        .because(format!("their ids are {}", ids.join(", ")))
        .try_this(format!(
            "home devices {here} apps {} {}",
            act.word(),
            ids.first().map_or("", String::as_str)
        )),
        Unacted::Missed(app, missed) => missed_as(device, act, &app, missed),
    }
}

/// Why nothing was sent when no app the TV says it has goes by `word`,
/// with how many ids it may be net didn't learn either way of: the app
/// may be among them, as on a TV just woken, so it's worth trying again.
fn unnamed(device: &Device, word: &str, unsure: usize) -> Failure {
    let looked = "net looks among the apps the TV says it has, by name or id";
    let (exit, why) = if unsure > 0 {
        (
            Exit::TryAgain,
            format!("{looked}, and net didn't learn either way of {unsure} of the ids it may be"),
        )
    } else {
        (Exit::NotFound, looked.to_owned())
    };
    Failure::new(exit, format!("{} has no app net calls {word}", device.name))
        .because(why)
        .try_this(format!("home devices {} apps", word_for(device)))
}

/// Why the TV didn't take an act on the app named `app`.
fn missed_as(device: &Device, act: Act, app: &str, missed: Missed) -> Failure {
    let name = &device.name;
    let apps = format!("home devices {} apps", word_for(device));
    match missed {
        Missed::Gone => Failure::new(Exit::NotFound, format!("{name} no longer has {app}"))
            .because(format!("it said so when asked to {} it", act.word()))
            .try_this(apps),
        Missed::Refused(status) => Failure::new(
            Exit::Refused,
            format!("{name} refused to {} {app}", act.word()),
        )
        .because(format!("it answered {status}")),
        Missed::Unreachable(error) => {
            Failure::new(Exit::Unavailable, format!("{name} didn't answer"))
                .because(format!("it's asleep or off ({error})"))
                .try_this(format!("home devices {} wake", word_for(device)))
        }
        // Taken as maybe taken, and settled on before it's said: `acted`
        // never hands it here.
        Missed::Unanswered(why) => {
            Failure::new(Exit::TryAgain, format!("{name} didn't answer")).because(why)
        }
    }
}

#[cfg(test)]
#[path = "open_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "open_send_tests.rs"]
mod send_tests;

#[cfg(test)]
#[path = "open_words_tests.rs"]
mod words_tests;
