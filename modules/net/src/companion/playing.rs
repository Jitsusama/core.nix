//! `home devices NAME read` for an Apple TV: whether it's awake, and what
//! it's playing, as Apple's Remote hears it over Companion Link.
//!
//! A remote that asks for `NowPlayingInfo` among the events it wants, and
//! then for `FetchCurrentNowPlayingInfoEvent`, is told the app's now
//! playing a moment after, as a binary property list in Apple's keyed
//! archive: a table of objects, each field of one naming another by its
//! place, the root first. Its `metadata` holds the title, the episode,
//! the genre, the duration, and where it stood (`timeOffset`) at a time
//! by Apple's clock (`timestamp`, seconds since 2001), which its rate
//! carries on to now. An app that says nothing of what it plays, or an
//! Apple TV older than `tvOS` 18, tells nothing, which is said as nothing
//! playing it says. Nothing on its screen changes.

use std::io::{Cursor, Read, Write};
use std::time::Duration;

use plist::{Dictionary, Value as Plist};
use serde_json::{Value, json};
use terminal_kit::layout::{self, spaced};
use terminal_kit::{Context, Failure};

use super::opack::Opack;
use super::remote;
use super::session::{self, Session};
use crate::homekit;
use crate::model::{Device, Network};

/// How long it's given to tell what plays, once asked: a second or two
/// on a quiet network (pyatv's notes).
const TOLD: Duration = Duration::from_secs(4);

/// Seconds from the Unix epoch to Apple's, the first of 2001.
const APPLES_EPOCH: f64 = 978_307_200.0;

/// What an Apple TV says it's playing.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Playing {
    pub title: Option<String>,
    pub episode: Option<String>,
    pub season: Option<i64>,
    pub number: Option<i64>,
    pub genre: Option<String>,
    /// The app's bundle id, where it says it.
    pub app: Option<String>,
    /// Whether it plays rather than stands paused.
    pub moving: bool,
    pub position_s: Option<f64>,
    pub duration_s: Option<f64>,
}

/// What the keyed archive `archive` says plays, `now` seconds past the
/// Unix epoch; none where it isn't one.
#[must_use]
pub fn playing_in(archive: &[u8], now: f64) -> Option<Playing> {
    let whole = Plist::from_reader(Cursor::new(archive)).ok()?;
    let whole = whole.as_dictionary()?;
    let objects = whole.get("$objects")?.as_array()?;
    let named = |value: &Plist| -> Option<Plist> {
        match value {
            // The first object is null, so a field naming it says nothing.
            Plist::Uid(uid) => match usize::try_from(uid.get()).ok()? {
                0 => None,
                at => objects.get(at).cloned(),
            },
            other => Some(other.clone()),
        }
    };
    let root = named(whole.get("$top")?.as_dictionary()?.get("root")?)?;
    let info = root.as_dictionary()?;
    let field = |of: &Dictionary, key: &str| of.get(key).and_then(&named);
    let rate = field(info, "playbackRate").and_then(|rate| number(&rate));
    let metadata = field(info, "metadata")
        .and_then(Plist::into_dictionary)
        .unwrap_or_default();
    let text = |key: &str| field(&metadata, key).and_then(Plist::into_string);
    let whole_number = |key: &str| {
        field(&metadata, key)
            .and_then(|value| value.as_signed_integer())
            .filter(|number| *number > 0)
    };
    let real = |key: &str| field(&metadata, key).and_then(|value| number(&value));
    let moving = rate.is_some_and(|rate| rate > 0.0);
    let duration_s = real("duration").filter(|duration| *duration > 0.0);
    let position_s = real("timeOffset").map(|offset| {
        let since = real("timestamp").map_or(0.0, |at| (now - APPLES_EPOCH - at).max(0.0));
        let at = offset + rate.unwrap_or(0.0) * since;
        duration_s.map_or(at, |duration| at.min(duration)).max(0.0)
    });
    Some(Playing {
        title: text("title"),
        episode: text("episodeTitle"),
        season: whole_number("seasonNumber"),
        number: whole_number("episodeNumber"),
        genre: text("genre"),
        app: text("bundleID"),
        moving,
        position_s,
        duration_s,
    })
}

/// A real or an integer as a real.
fn number(value: &Plist) -> Option<f64> {
    value.as_real().or_else(|| {
        value
            .as_signed_integer()
            .and_then(|whole| i32::try_from(whole).ok())
            .map(f64::from)
    })
}

/// Seconds as a clock says them: `4:05`, or `1:02:03` past an hour.
fn clock(seconds: f64) -> String {
    let seconds = format!("{:.0}", seconds.max(0.0))
        .parse::<u64>()
        .unwrap_or_default();
    let (hours, minutes, seconds) = (seconds / 3600, seconds / 60 % 60, seconds % 60);
    if hours > 0 {
        format!("{hours}:{minutes:02}:{seconds:02}")
    } else {
        format!("{minutes}:{seconds:02}")
    }
}

/// What plays, as a line: the title, its episode and its place.
fn titled(playing: &Playing) -> Option<String> {
    let mut line = playing.title.clone()?;
    if let Some(episode) = &playing.episode {
        line = format!("{line}: {episode}");
    }
    match (playing.season, playing.number) {
        (Some(season), Some(number)) => line = format!("{line}, S{season} E{number}"),
        (None, Some(number)) => line = format!("{line}, E{number}"),
        _ => {}
    }
    Some(line)
}

/// Where it stands: playing or paused, and how far through.
fn standing(playing: &Playing) -> String {
    let how = if playing.moving { "playing" } else { "paused" };
    match (playing.position_s, playing.duration_s) {
        (Some(at), Some(of)) => format!("{how}, {} of {}", clock(at), clock(of)),
        (Some(at), None) => format!("{how}, at {}", clock(at)),
        _ => how.to_owned(),
    }
}

/// `net.now-playing/1`: whether it's awake, and what plays, or null.
#[must_use]
pub fn answer(device: &Device, awake: Option<bool>, playing: Option<&Playing>) -> Value {
    json!({
        "schema": "net.now-playing/1",
        "device": device.id,
        "name": device.name,
        "awake": awake,
        "playing": playing.map(|playing| json!({
            "title": playing.title,
            "episode": playing.episode,
            "season": playing.season,
            "episode_number": playing.number,
            "genre": playing.genre,
            "app": playing.app,
            "state": if playing.moving { "playing" } else { "paused" },
            "position_s": playing.position_s,
            "duration_s": playing.duration_s,
        })),
    })
}

/// The page: its name, whether it's awake, and what plays.
fn view(
    context: &Context,
    device: &Device,
    awake: Option<bool>,
    playing: Option<&Playing>,
) -> String {
    let awake = awake.map(|awake| if awake { "awake" } else { "asleep" });
    let title = playing.and_then(titled);
    let standing = playing.map(standing);
    let facts = [
        ("is", awake),
        ("playing", title.as_deref()),
        ("now", standing.as_deref()),
        (
            "genre",
            playing.and_then(|playing| playing.genre.as_deref()),
        ),
        ("app", playing.and_then(|playing| playing.app.as_deref())),
    ];
    let known: Vec<(&str, Option<&str>)> = facts
        .into_iter()
        .filter(|(_, value)| value.is_some())
        .collect();
    let mut lines = vec![context.out.title(&spaced(&device.name))];
    if playing.is_none() {
        lines.push(context.out.voice("Nothing playing it says."));
    }
    lines.extend(layout::facts(&known, "unknown", &context.out, context.room));
    layout::joined(vec![lines])
}

/// Asks the Apple TV whether it's awake and what plays over `session`.
fn asked<S: Read + Write>(
    session: &mut Session<S>,
    now: f64,
) -> std::io::Result<(Option<bool>, Option<Playing>)> {
    let awake = match session.ask("FetchAttentionState", Opack::map([])) {
        Err(error) if session::refusal(&error).is_some() => None,
        state => remote::asleep_in(&state?).map(|asleep| !asleep),
    };
    let wanted = Opack::List(vec![Opack::Text("NowPlayingInfo".to_owned())]);
    session.tell("_interest", Opack::map([("_regEvents", wanted)]))?;
    match session.ask("FetchCurrentNowPlayingInfoEvent", Opack::map([])) {
        Err(error) if session::refusal(&error).is_some() => return Ok((awake, None)),
        fetched => fetched.map(drop)?,
    }
    let told = session.heard("NowPlayingInfo", TOLD)?;
    let playing = told
        .as_ref()
        .and_then(|told| told.get("NowPlayingInfoKey"))
        .and_then(Opack::data)
        .and_then(|archive| playing_in(archive, now));
    Ok((awake, playing))
}

/// `home devices NAME read` for an Apple TV.
pub fn read(context: &Context, network: &Network, device: &Device) -> Result<(), Failure> {
    let mut session = remote::session(network, device)?;
    let now = crate::time::now();
    let now = f64::from(u32::try_from(now).unwrap_or(u32::MAX));
    let (awake, playing) =
        asked(&mut session, now).map_err(|error| remote::broke(device, &error))?;
    homekit::said(
        context,
        &answer(device, awake, playing.as_ref()),
        &view(context, device, awake, playing.as_ref()),
    )
}

#[cfg(test)]
#[path = "playing_tests.rs"]
mod tests;
