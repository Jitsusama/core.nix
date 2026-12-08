//! `budgets`: how each budget stands, as the watch's last pass wrote it
//! while that's recent, or by a pass of the command's own over the whole
//! history. A person's lines are laid out from the same facts as the JSON,
//! so asked either way the watch's word answers at once: on 7 December
//! 2026 a pass over a history of 2.9 GB took 135 seconds, and the lines a
//! person asked for, which always made a pass, came after it or not at all.
//! Only one session's spend needs the pass, since the watch writes none.

use super::{WRITTEN_LASTS, answer, no_own_form, picture, wrote};
use crate::config::Config;
use serde_json::Value;
use std::fmt::Write as _;
use terminal_kit::{Context, Exit, Failure};

#[cfg(test)]
mod tests;

/// The budgets as the daemon's last pass wrote them, while that's recent
/// enough to be how they stand, with how many seconds ago that pass was.
/// Every pi session asks for them, all at once after an update reloads
/// them, so the daemon's answer spares each a pass of its own over the
/// whole history.
fn written(config: &Config, now: f64) -> Option<(Value, f64)> {
    // A file the watch hasn't written, or one that doesn't read, is no
    // word of its on the budgets, and the command makes a pass of its own.
    let text = std::fs::read_to_string(config.runtime().ok()?.join("budgets.json")).ok()?;
    let written: Value = serde_json::from_str(&text).ok()?;
    let at = crate::time::parse(written.get("at")?.as_str()?)?;
    let current = written.get("v")?.as_u64()? == u64::from(crate::standing::VERSION);
    // A daemon that stopped leaves its file behind, so the word is taken
    // only while one still listens, which a stopped one's socket refuses.
    let listening = std::os::unix::net::UnixStream::connect(config.socket()).is_ok();
    let age = now - at;
    (current && listening && (0.0..=WRITTEN_LASTS).contains(&age)).then_some((written, age))
}

/// How the budgets stand, a line each for a person, from the facts the
/// JSON gives: the month's whole, each budget by its label, and the one
/// session's spend where one was asked for. A fact that isn't there is
/// left empty, never made up. A label, a budget's name and a session's
/// id are words from outside, a config's or a feed's, so each is drawn
/// as the kit draws such words, on one line.
fn said(standing: &Value) -> String {
    let words = |fact: &Value| terminal_kit::layout::spaced(fact.as_str().unwrap_or_default());
    let total = &standing["total"];
    let mut out = format!(
        "{} this month, {}.\n\n",
        words(&total["this month"]["shown"]),
        words(&total["words"])
    );
    // Writing to a String can't fail, so what `writeln!` returns is let go.
    for budget in standing["budgets"].as_array().into_iter().flatten() {
        let default = if budget["default"] == true {
            ", the default"
        } else {
            ""
        };
        _ = writeln!(
            out,
            "  {}{default}: {}",
            words(&budget["label"]),
            words(&budget["standing"])
        );
    }
    if let Some(session) = standing.get("session") {
        _ = writeln!(
            out,
            "\nSession {} draws on {}: {} in all.",
            words(&session["id"]),
            session["budget"]
                .as_str()
                .map_or_else(|| "nothing yet".to_owned(), terminal_kit::layout::spaced),
            words(&session["spent"]["shown"])
        );
    }
    out
}

/// The line that says a person's lines are the watch's last pass's,
/// `age` seconds ago: they can be eleven minutes old.
fn as_of(age: f64) -> String {
    let minutes = (age / 60.0).floor();
    if minutes < 1.0 {
        "\nAs the watch's pass under a minute ago had it.\n".to_owned()
    } else {
        format!("\nAs the watch's pass {minutes} min ago had it.\n")
    }
}

/// A person's lines of how the budgets stand: the watch's pass's, `age`
/// seconds ago, with a last line saying so, or a pass of the command's
/// own, which is of now and so has no such line.
fn shown(standing: &Value, age: Option<f64>) -> String {
    let mut lines = said(standing);
    if let Some(age) = age {
        lines.push_str(&as_of(age));
    }
    lines
}

/// `budgets`: how each budget stands, as JSON for the harness, or a line
/// each for a person. Without a session, either is the daemon's last
/// pass's while it's recent.
pub(super) fn budgets(
    context: &Context,
    config: &Config,
    session: Option<&str>,
) -> Result<(), Failure> {
    no_own_form(context, "budgets")?;
    let last = if session.is_none() {
        written(config, crate::time::now())
    } else {
        None
    };
    let (standing, age) = if let Some((written, age)) = last {
        (written, Some(age))
    } else {
        let (_, picture) = picture(context, config)?;
        let standing = crate::standing::standing(&picture, config, session);
        let put = serde_json::to_value(&standing).map_err(|error| {
            Failure::new(Exit::Bug, "the budgets couldn't be put as JSON")
                .because(error.to_string())
        })?;
        (put, None)
    };
    if context.format().is_json() {
        return answer(context, "spend-watch.budgets/1", standing);
    }
    wrote(context.say(&shown(&standing, age)))
}
