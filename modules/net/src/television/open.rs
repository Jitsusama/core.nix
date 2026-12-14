//! Opening and closing one of a TV's apps: `net devices <name> apps open
//! <app>`, and `close`. Samsung's TVs open an app on a POST to
//! `:8001/api/v2/applications/<id>` and close it on a DELETE there, from
//! anyone on the home network, as they say its page to a GET (apps.rs).
//! The app is named by its name, in any case, or its id, and found among
//! those the TV says it has before anything is sent, so no other id
//! reaches the TV. Its page is then read until it stands as asked: on
//! screen once opened, no longer running once closed.

use std::net::IpAddr;
use std::thread;
use std::time::{Duration, Instant};

use serde_json::{Value, json};
use terminal_kit::layout::spaced;
use terminal_kit::{Context, Exit, Failure};

use super::super::{
    allowed_before, away, off_home_now, reached, said, television, unanswered, word_for,
};
use super::{App, LISTED, agent, asked, found, known, plain_id, url};
use crate::model::{Device, Network};

/// How long an app opened has to come on screen, or one closed to stop:
/// an app takes a few seconds to start.
const SETTLES: Duration = Duration::from_secs(10);

/// How long apart the app's page is read while it settles.
const APART: Duration = Duration::from_millis(500);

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
    /// no longer running once closed.
    fn done(self, app: &App) -> bool {
        match self {
            Act::Open => app.on_screen,
            Act::Close => !app.running,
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

/// How an act ended, once the TV took it or had no need to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Ended {
    /// The app already stood as asked, so nothing was sent.
    Already,
    /// The TV took it, and the app came to stand as asked within `SETTLES`.
    Settled,
    /// The TV took it, but the app didn't stand as asked within `SETTLES`.
    Unsettled,
}

/// Why the TV didn't take an act.
#[derive(Debug, PartialEq, Eq)]
enum Missed {
    /// It said it hasn't the app (404), as one removed since it was listed.
    Gone,
    /// It refused, with the status it gave.
    Refused(u16),
    /// It didn't answer, with why.
    Unreachable(String),
}

/// The app of `apps` that `word` names: by its id, or by its name in any
/// case, with one space wherever the word has any, as the TV's names have.
fn named<'a>(apps: &'a [App], word: &str) -> Option<&'a App> {
    let word = word.split_whitespace().collect::<Vec<_>>().join(" ");
    let lower = word.to_lowercase();
    apps.iter()
        .find(|app| app.id == word)
        .or_else(|| apps.iter().find(|app| app.name.to_lowercase() == lower))
}

/// What the TV's `answer` to an act says: it took it, or why not.
fn missed_by<T>(answer: Result<T, ureq::Error>) -> Result<(), Missed> {
    match answer {
        Ok(_) => Ok(()),
        Err(ureq::Error::StatusCode(404)) => Err(Missed::Gone),
        Err(ureq::Error::StatusCode(status)) => Err(Missed::Refused(status)),
        Err(error) => Err(Missed::Unreachable(error.to_string())),
    }
}

/// Sends `act` on the app `id` to the TV at `address`: a POST opens it, a
/// DELETE closes it. The word the TV answers with says nothing more than
/// its status does, so it isn't read.
fn sent(agent: &ureq::Agent, address: IpAddr, id: &str, act: Act) -> Result<(), Missed> {
    let url = url(address, id);
    match act {
        Act::Open => missed_by(agent.post(&url).send_empty()),
        Act::Close => missed_by(agent.delete(&url).call()),
    }
}

/// Asks `ask` after the app about `apart` apart until it stands as `act`
/// leaves it or `until` passes, answering whether it did. An ask that
/// fails, or doesn't find the app, is asked again, so a TV slow to start
/// an app is said slow rather than failed.
fn settled(
    act: Act,
    until: Instant,
    apart: Duration,
    mut ask: impl FnMut() -> Result<Option<App>, String>,
) -> bool {
    loop {
        if matches!(ask(), Ok(Some(app)) if act.done(&app)) {
            return true;
        }
        let left = until.saturating_duration_since(Instant::now());
        if left.is_zero() {
            return false;
        }
        thread::sleep(left.min(apart));
    }
}

/// `net devices <name> apps <act> <app>`: opens or closes the app the TV
/// says it has by that name or id, waiting until it stands as asked or
/// `SETTLES` passes. `network` is the record the TV was found in, which
/// says whether this machine is home: away, whatever answers at the TV's
/// address is a stranger's, so nothing is asked or sent.
pub fn act(
    context: &Context,
    network: &Network,
    device: &Device,
    act_word: &str,
    word: &str,
) -> Result<(), Failure> {
    let act = Act::named(act_word).ok_or_else(|| unknown(device, act_word))?;
    television(device, allowed_before)?;
    let address = reached(device)?;
    if off_home_now(network) {
        return Err(away(format!("{} can't be asked", device.name)));
    }
    let agent = agent();
    let ids: Vec<&str> = known().filter(|id| plain_id(id)).collect();
    // About a second on the home network, so no wait is shown for it.
    let sweep = found(&ids, Instant::now() + LISTED, |id| {
        asked(&agent, address, id)
    });
    if let Some(why) = sweep.silence(LISTED) {
        return Err(unanswered(device, &why));
    }
    let Some(app) = named(&sweep.apps, word) else {
        return Err(unnamed(device, word, sweep.unsaid().count()));
    };
    if act.done(app) {
        let words = line(act, Ended::Already, &device.name, &app.name);
        return said(context, &answer(device, act, app, Ended::Already), &words);
    }
    let doing = match act {
        Act::Open => "opening",
        Act::Close => "closing",
    };
    let waiting = context
        .wait(&format!("{doing} {} on {}", app.name, device.name))
        .ok();
    if let Err(missed) = sent(&agent, address, &app.id, act) {
        if let Some(waiting) = waiting {
            let _ = waiting.failed(&format!(
                "{} didn't {} {}",
                device.name,
                act.word(),
                app.name
            ));
        }
        if matches!(missed, Missed::Unreachable(_)) && off_home_now(network) {
            return Err(away(format!("{} didn't answer", device.name)));
        }
        return Err(missed_as(device, act, app, missed));
    }
    let stood = settled(act, Instant::now() + SETTLES, APART, || {
        asked(&agent, address, &app.id)
    });
    let ended = if stood {
        Ended::Settled
    } else {
        Ended::Unsettled
    };
    if let Some(waiting) = waiting {
        let _ = waiting.done(&format!("{} took it", device.name));
    }
    let words = line(act, ended, &device.name, &app.name);
    said(context, &answer(device, act, app, ended), &words)
}

/// What's said of an act on the app `app` on the TV `tv`, by how it ended.
fn line(act: Act, ended: Ended, tv: &str, app: &str) -> String {
    let (tv, app) = (spaced(tv), spaced(app));
    let after = SETTLES.as_secs();
    match (act, ended) {
        (Act::Open, Ended::Already) => format!("{app} is already on screen on {tv}.\n"),
        (Act::Close, Ended::Already) => format!("{app} isn't running on {tv}.\n"),
        (Act::Open, Ended::Settled) => format!("Opened {app} on {tv}.\n"),
        (Act::Close, Ended::Settled) => format!("Closed {app} on {tv}.\n"),
        (Act::Open, Ended::Unsettled) => {
            format!("{tv} took it, but {app} isn't on screen after {after} s.\n")
        }
        (Act::Close, Ended::Unsettled) => {
            format!("{tv} took it, but {app} is still running after {after} s.\n")
        }
    }
}

/// `net.opened/1` or `net.closed/1`: which app of which TV, whether it
/// already stood as asked, so nothing was sent, and whether it stands so
/// now.
fn answer(device: &Device, act: Act, app: &App, ended: Ended) -> Value {
    let schema = match act {
        Act::Open => "net.opened/1",
        Act::Close => "net.closed/1",
    };
    json!({
        "schema": schema,
        "device": device.id,
        "app": app.id,
        "name": app.name,
        "already": ended == Ended::Already,
        "settled": ended != Ended::Unsettled,
    })
}

/// Why nothing was done for an act net doesn't know.
fn unknown(device: &Device, act: &str) -> Failure {
    Failure::new(Exit::Usage, format!("net can't {act} a TV's app"))
        .because("it opens or closes one, or lists them")
        .try_this(format!("net devices {} apps", word_for(device)))
}

/// Why nothing was sent when no app the TV says it has goes by `word`,
/// with how many of the apps net knows it didn't say either way of.
fn unnamed(device: &Device, word: &str, unsaid: usize) -> Failure {
    let looked = "net looks among the apps the TV says it has, by name or id";
    let why = if unsaid > 0 {
        format!("{looked}, and {unsaid} of those net knows went unanswered")
    } else {
        looked.to_owned()
    };
    Failure::new(
        Exit::NotFound,
        format!("{} has no app net calls {word}", device.name),
    )
    .because(why)
    .try_this(format!("net devices {} apps", word_for(device)))
}

/// Why the TV didn't take an act on `app`, in the three parts every
/// failure has.
fn missed_as(device: &Device, act: Act, app: &App, missed: Missed) -> Failure {
    let name = &device.name;
    let apps = format!("net devices {} apps", word_for(device));
    match missed {
        Missed::Gone => Failure::new(Exit::NotFound, format!("{name} no longer has {}", app.name))
            .because(format!("it said so when asked to {} it", act.word()))
            .try_this(apps),
        Missed::Refused(status) => Failure::new(
            Exit::Refused,
            format!("{name} refused to {} {}", act.word(), app.name),
        )
        .because(format!("it answered {status}")),
        Missed::Unreachable(error) => {
            Failure::new(Exit::Unavailable, format!("{name} didn't answer"))
                .because(format!("it's asleep or off ({error})"))
                .try_this(format!("net devices {} wake", word_for(device)))
        }
    }
}

#[cfg(test)]
#[path = "open_tests.rs"]
mod tests;
