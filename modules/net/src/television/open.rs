//! Opening and closing one of a TV's apps: `net devices <name> apps open
//! <app>`, and `close`. Samsung's TVs open an app on a POST to
//! `:8001/api/v2/applications/<id>` and close it on a DELETE there, from
//! anyone on the home network, as they say its page to a GET (apps.rs).
//! Nothing is sent until the box at the TV's address has said, on its own
//! page, the hardware address eero lists the TV by, so a box given that
//! address on another network, or at home since, is sent nothing. The app
//! is named by its name, in any case, or its id, and found among those
//! the TV says it has, so no other id reaches the TV. Its page is then
//! read until it stands as asked: on screen once opened, no longer
//! running or on screen once closed.

use std::net::IpAddr;
use std::thread;
use std::time::{Duration, Instant};

use serde_json::{Value, json};
use terminal_kit::layout::spaced;
use terminal_kit::{Context, Exit, Failure};

use super::super::{
    allowed_before, away, off_home_now, reached, said, television, unanswered, word_for,
};
use super::{ASKED, App, LISTED, Sweep, agent, asked, found, known, plain_id, url};
use crate::model::{Device, Network};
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
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Ended {
    /// The app already stood as asked, so nothing was sent.
    Already,
    /// The app came to stand as asked within `SETTLES`.
    Settled,
    /// It didn't within `SETTLES`: whether the TV said it took the act,
    /// and whether any read of the app's page was answered after it.
    Unsettled { taken: bool, heard: bool },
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
    /// It was reached, but didn't answer within `SENDING`, so it may have
    /// taken it.
    Unanswered,
}

/// Why nothing was sent, or what the TV said to what was.
#[derive(Debug, PartialEq, Eq)]
enum Unacted {
    /// This machine is likely away from home.
    Away,
    /// The TV's page, or every app's, went unanswered: why.
    Silent(String),
    /// The box at its address doesn't give the hardware address eero
    /// lists the TV by.
    Stranger,
    /// The TV says it's in standby.
    Standby,
    /// No app the TV says it has goes by the name, with how many of
    /// those net knows it didn't say either way of.
    Unnamed(usize),
    /// Several go by the name: their ids.
    Several(Vec<String>),
    /// The act was sent and the TV didn't take it.
    Missed(Missed),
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

/// The apps of `apps` that `word` names: the one by its id, or those by
/// their name in any case, with one space wherever the word has any, as
/// the TV's names have.
fn named<'a>(apps: &'a [App], word: &str) -> Vec<&'a App> {
    let word = word.split_whitespace().collect::<Vec<_>>().join(" ");
    if let Some(app) = apps.iter().find(|app| app.id == word) {
        return vec![app];
    }
    let lower = word.to_lowercase();
    apps.iter()
        .filter(|app| app.name.to_lowercase() == lower)
        .collect()
}

/// `asking`'s act, asked of the TV in turn: its own `page`, which must
/// give the hardware address eero lists it by and say it's on; then the
/// `sweep` of its apps, among which the app is named; then, unless the
/// app already stands as asked, `send` of the act; then `settle`, asking
/// after the app until it stands as asked. Away, nothing is asked.
fn acted(
    asking: &Asking,
    page: impl FnOnce() -> Result<String, String>,
    sweep: impl FnOnce() -> Sweep,
    send: impl FnOnce(&App, Act) -> Result<(), Missed>,
    settle: impl FnOnce(&str) -> Stood,
) -> Result<(App, Ended), Unacted> {
    if asking.away {
        return Err(Unacted::Away);
    }
    let page = page().map_err(Unacted::Silent)?;
    if !samsung::answered_by(&page, asking.mac) {
        return Err(Unacted::Stranger);
    }
    if !samsung::on_now(&page) {
        return Err(Unacted::Standby);
    }
    let sweep = sweep();
    if let Some(why) = sweep.silence(LISTED) {
        return Err(Unacted::Silent(why));
    }
    let app = match named(&sweep.apps, asking.app)[..] {
        [] => return Err(Unacted::Unnamed(sweep.unsaid().count())),
        [app] => app.clone(),
        ref several => {
            let ids = several.iter().map(|app| app.id.clone()).collect();
            return Err(Unacted::Several(ids));
        }
    };
    if asking.act.done(&app) {
        return Ok((app, Ended::Already));
    }
    let taken = match send(&app, asking.act) {
        Ok(()) => true,
        Err(Missed::Unanswered) => false,
        Err(missed) => return Err(Unacted::Missed(missed)),
    };
    let ended = match settle(&app.id) {
        Stood::Yes => Ended::Settled,
        Stood::No => Ended::Unsettled { taken, heard: true },
        Stood::Unheard => Ended::Unsettled {
            taken,
            heard: false,
        },
    };
    Ok((app, ended))
}

/// The TV's own page at `address`, asked as the daemon asks it, or why
/// it wasn't said.
fn page(agent: &ureq::Agent, address: IpAddr) -> Result<String, String> {
    agent
        .get(&samsung::url(&address.to_string()))
        .call()
        .and_then(|mut answer| {
            answer
                .body_mut()
                .with_config()
                .limit(samsung::LONGEST)
                .read_to_string()
        })
        .map_err(|error| error.to_string())
}

/// What the TV's `answer` to an act says: it took it, or why not. Only a
/// 2xx is taken; a redirect, which the agent doesn't follow, is refused.
/// A wait for its answer that ran out leaves it maybe taken; a failure
/// before it's reached leaves it unreached.
fn missed_by<T>(answer: Result<ureq::http::Response<T>, ureq::Error>) -> Result<(), Missed> {
    let by_status = |status: u16| match status {
        404 => Missed::Gone,
        status => Missed::Refused(status),
    };
    match answer {
        Ok(answer) if answer.status().is_success() => Ok(()),
        Ok(answer) => Err(by_status(answer.status().as_u16())),
        Err(ureq::Error::StatusCode(status)) => Err(by_status(status)),
        Err(ureq::Error::Timeout(ureq::Timeout::Global | ureq::Timeout::RecvResponse)) => {
            Err(Missed::Unanswered)
        }
        Err(error) => Err(Missed::Unreachable(error.to_string())),
    }
}

/// The agent an act is sent through: reached as a page is, within a
/// second, then given `SENDING` to answer, following no redirect.
fn sending() -> ureq::Agent {
    ureq::Agent::config_builder()
        .timeout_connect(Some(ASKED))
        .timeout_send_request(Some(ASKED))
        .timeout_recv_response(Some(SENDING))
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

/// `net devices <name> apps <act> <app>`: opens or closes the app the TV
/// says it has by that name or id, waiting until it stands as asked or
/// `SETTLES` passes. `network` is the record the TV was found in, which
/// says whether this machine is likely away, when nothing is asked; at
/// home, or away before the record says so, the box at the TV's address
/// is sent nothing unless it gives the TV's own hardware address.
pub fn act(
    context: &Context,
    network: &Network,
    device: &Device,
    act_word: &str,
    word: &str,
) -> Result<(), Failure> {
    let act = Act::named(act_word).ok_or_else(|| unknown(device, act_word))?;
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
    let agent = agent();
    let mut waiting = None;
    let acted = acted(
        &asking,
        || page(&agent, address),
        || {
            let ids: Vec<&str> = known().filter(|id| plain_id(id)).collect();
            // About a second on the home network, so no wait is shown for it.
            found(&ids, Instant::now() + LISTED, |id| {
                asked(&agent, address, id)
            })
        },
        |app, sending_act| {
            let doing = match sending_act {
                Act::Open => "opening",
                Act::Close => "closing",
            };
            let words = format!("{doing} {} on {}", app.name, device.name);
            waiting = context.wait(&words).ok();
            sent(&sending(), &url(address, &app.id), sending_act)
        },
        |id| {
            settled(act, Instant::now() + SETTLES, APART, || {
                asked(&agent, address, id)
            })
        },
    );
    if let Some(waiting) = waiting {
        let _ = if matches!(acted, Ok((_, Ended::Settled))) {
            waiting.done(&format!("{} took it", device.name))
        } else {
            waiting.failed(&format!("{} didn't {} it", device.name, act.word()))
        };
    }
    match acted {
        Ok((app, Ended::Unsettled { taken, heard })) => {
            Err(unsettled(device, act, &app, taken, heard))
        }
        Ok((app, ended)) => {
            let already = ended == Ended::Already;
            let words = line(act, already, &device.name, &app.name);
            said(context, &answer(device, act, &app, already), &words)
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

/// `net.opened/1` or `net.closed/1`: which app of which TV, and whether
/// it `already` stood as asked, so nothing was sent. An act that didn't
/// come to stand so fails instead.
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
    })
}

/// Why an act sent didn't come to stand as asked within `SETTLES`: by
/// whether the TV said it `taken`, and whether its page was `heard` from
/// after. It's worth trying again, as an app can be slow to start.
fn unsettled(device: &Device, act: Act, app: &App, taken: bool, heard: bool) -> Failure {
    let (tv, name) = (&device.name, &app.name);
    let after = SETTLES.as_secs();
    let standing = match act {
        Act::Open => "isn't on screen",
        Act::Close => "is still running",
    };
    let what = match (taken, heard) {
        (true, true) => format!("{tv} took it, but {name} {standing} after {after} s"),
        (true, false) => format!("{tv} took it, then stopped answering"),
        (false, true) => format!("{tv} didn't answer, and {name} {standing} after {after} s"),
        (false, false) => format!("{tv} stopped answering once asked to {} {name}", act.word()),
    };
    let why = if heard {
        format!("net read {name}'s page for {after} s, and an app may be slow to start")
    } else {
        format!("net read {name}'s page for {after} s, and the TV answered none")
    };
    Failure::new(Exit::TryAgain, what)
        .because(why)
        .try_this(format!("net devices {} apps", word_for(device)))
}

/// Why nothing was done for an act net doesn't know.
fn unknown(device: &Device, act: &str) -> Failure {
    Failure::new(Exit::Usage, format!("net can't {act} a TV's app"))
        .because("it opens or closes one, or lists them")
        .try_this(format!("net devices {} apps", word_for(device)))
}

/// Why nothing was done for an act naming no app.
fn which(device: &Device, act: Act) -> Failure {
    Failure::new(Exit::Usage, format!("{} which app?", act.word()))
        .because("an app is named by its name or its id, as the list says them")
        .try_this(format!("net devices {} apps", word_for(device)))
}

/// Why nothing was sent, or what the TV said to what was, in the three
/// parts every failure has.
fn unacted_as(device: &Device, act: Act, word: &str, unacted: Unacted) -> Failure {
    let name = &device.name;
    match unacted {
        Unacted::Away => away(format!("{name} can't be asked")),
        Unacted::Silent(why) => unanswered(device, &why),
        Unacted::Stranger => Failure::new(
            Exit::Unavailable,
            format!("what answers at {name}'s address isn't it"),
        )
        .because(
            "it doesn't give the hardware address eero lists the TV by, so it may be another box \
             given that address; a TV on a cable gives only its Wi-Fi one",
        )
        .try_this(format!("net devices {}", word_for(device))),
        Unacted::Standby => Failure::new(Exit::Unavailable, format!("{name} is in standby"))
            .because("its page says so, and a TV in standby opens no app")
            .try_this(format!("net devices {} wake", word_for(device))),
        Unacted::Unnamed(unsaid) => unnamed(device, word, unsaid),
        Unacted::Several(ids) => Failure::new(
            Exit::Usage,
            format!("{name} has {} apps net calls {word}", ids.len()),
        )
        .because(format!("their ids are {}", ids.join(", ")))
        .try_this(format!(
            "net devices {} apps {} {}",
            word_for(device),
            act.word(),
            ids.first().map_or("", String::as_str)
        )),
        Unacted::Missed(missed) => missed_as(device, act, word, missed),
    }
}

/// Why nothing was sent when no app the TV says it has goes by `word`,
/// with how many of the apps net knows it didn't say either way of: with
/// any, the app may be among them, as on a TV just woken, so it's worth
/// trying again.
fn unnamed(device: &Device, word: &str, unsaid: usize) -> Failure {
    let looked = "net looks among the apps the TV says it has, by name or id";
    let (exit, why) = if unsaid > 0 {
        (
            Exit::TryAgain,
            format!("{looked}, and {unsaid} of those net knows went unanswered"),
        )
    } else {
        (Exit::NotFound, looked.to_owned())
    };
    Failure::new(exit, format!("{} has no app net calls {word}", device.name))
        .because(why)
        .try_this(format!("net devices {} apps", word_for(device)))
}

/// Why the TV didn't take an act on the app named `app`.
fn missed_as(device: &Device, act: Act, app: &str, missed: Missed) -> Failure {
    let name = &device.name;
    let apps = format!("net devices {} apps", word_for(device));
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
                .try_this(format!("net devices {} wake", word_for(device)))
        }
        // Taken as maybe taken, and settled on before it's said: `acted`
        // never hands it here.
        Missed::Unanswered => Failure::new(Exit::TryAgain, format!("{name} didn't answer")),
    }
}

#[cfg(test)]
#[path = "open_tests.rs"]
mod tests;
