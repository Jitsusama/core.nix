//! A period cut one way, such as today by budget: told by the running
//! watch, which sums every such report each pass, or read from the history
//! within a deadline, and once that's past, what the watch last wrote. On
//! a busy disk a whole read of a large history ran past 170 seconds on 28
//! November, and nothing was said.

use super::{WRITTEN_LASTS, give_report, readable, unread, wrote};
use crate::config::Config;
use crate::history::History;
use crate::picture::Picture;
use crate::report::{self, Cut, Period, Report};
use serde_json::{Value, json};
use std::time::Duration;
use terminal_kit::{Context, Exit, Failure, Format};

#[cfg(test)]
mod tests;

/// How long a period cut one way may take to read from the history
/// itself, when the watch can't tell it, before the command gives what
/// the watch last wrote instead.
pub(super) const READ_WITHIN: Duration = Duration::from_secs(4);

/// How long the watch is given to tell a tally over its socket, all told:
/// from connecting to the answer's last byte.
pub(super) const TOLD_WITHIN: Duration = Duration::from_millis(500);

/// The report the read under the deadline makes, or none where the
/// history is of an older shape or to be built. Neither is done here: one
/// cut off at the deadline would be stopped partway, so each is left to
/// the read that has no deadline.
fn timed_read(
    config: &Config,
    period: Period,
    cut: Cut,
    now: f64,
) -> Option<Result<Report, String>> {
    if History::older(&config.history()).is_some() {
        return None;
    }
    match History::open_taking(&config.history(), || Ok(None::<()>)) {
        Err(why) if why.contains(crate::history::ONLY_THE_HOLDER) => None,
        opened => Some(
            opened
                .and_then(|history| Picture::read_spend(&history, config, now))
                .map(|picture| report::cut(&picture, period, cut, report::REPORTED)),
        ),
    }
}

/// The most a tally's answer may run to. A month cut by session, the
/// longest, is a few thousand names, well under this.
pub(super) const TOLD_AT_MOST: usize = 16 << 20;

/// A period cut one way: as the watch's last pass summed it, while one
/// answers and its pass is recent; else read from the history, within
/// `READ_WITHIN` unless asked to wait, and once that's past, what the
/// watch last wrote, said as cut off.
pub(super) fn cut_command(
    context: &Context,
    config: &Config,
    period: Period,
    cut: Cut,
    wait: bool,
) -> Result<(), Failure> {
    let schema = "spend-watch.report/1";
    let id = format!("{}/{}", period.id(), cut.id());
    let now = crate::time::now();
    if let Some(report) = told_report(config, period, cut, now, TOLD_WITHIN) {
        return give_report(context, schema, &report, false);
    }
    let whole = |context: &Context| {
        let history = readable(context, config)?;
        let picture = Picture::read_spend(&history, config, now).map_err(unread)?;
        let report = report::cut(&picture, period, cut, report::REPORTED);
        give_report(context, schema, &report, false)
    };
    if wait {
        return whole(context);
    }
    // Said on stderr but for the JSON forms, whose stderr carries the
    // error as JSON, as `moved` says its wait.
    let reading = (!context.shared.format.is_json())
        .then(|| context.wait("reading the history"))
        .and_then(Result::ok);
    let (said, heard) = std::sync::mpsc::channel();
    let owned = config.clone();
    // Even learning the history's shape opens it, which a writer holding
    // it keeps waiting ten seconds, so that is timed with the read.
    let started = std::thread::Builder::new()
        .name("history read".to_owned())
        .spawn(move || {
            let _ = said.send(timed_read(&owned, period, cut, now));
        });
    // A host that can't make the thread can't time the read, so the
    // report is cut off as a slow one is; the try-again's --wait reads on
    // this thread and needs none.
    if started.is_err() {
        if let Some(reading) = reading {
            let _ = reading.failed("no thread to read with");
        }
        return cut_off(
            context,
            config,
            &id,
            period,
            cut,
            "no thread could be made to read the history in time",
        );
    }
    match heard.recv_timeout(READ_WITHIN) {
        Ok(read) => {
            if let Some(reading) = reading {
                let _ = reading.done(if read.is_some() {
                    "read"
                } else {
                    "to bring up to date"
                });
            }
            match read {
                Some(read) => give_report(context, schema, &read.map_err(unread)?, false),
                // A history of an older shape, or one to build, is brought
                // up to date as it's read, which takes minutes and says so
                // as it goes, and is left to finish.
                None => whole(context),
            }
        }
        Err(std::sync::mpsc::RecvTimeoutError::Timeout) => {
            if let Some(reading) = reading {
                let _ = reading.failed("cut off");
            }
            cut_off(context, config, &id, period, cut, &slow())
        }
        // The read ended without a word, as only a panic ends it, which
        // is a fault of ours and not the history being slow.
        Err(std::sync::mpsc::RecvTimeoutError::Disconnected) => {
            if let Some(reading) = reading {
                let _ = reading.failed("stopped");
            }
            Err(Failure::new(
                Exit::Bug,
                "the read of the history stopped without an answer",
            ))
        }
    }
}

/// The report of `period` cut by `cut` as the watch's last pass summed
/// it, saying which pass, while the watch tells it (`told_tally`) within
/// `within`.
pub(super) fn told_report(
    config: &Config,
    period: Period,
    cut: Cut,
    now: f64,
    within: Duration,
) -> Option<Report> {
    let zone = config.zone().ok()?;
    let tally = told_tally(
        config,
        &format!("{}/{}", period.id(), cut.id()),
        now,
        within,
    )?;
    // A pass just before midnight, or a week's or a month's turn, summed
    // other days than the period's now, however recent it is.
    if (tally.from, tally.to) != period.days(&zone, now) {
        return None;
    }
    let mut report = tally.report(period, cut, report::REPORTED);
    report.notes.push(format!(
        "As the watch's pass at {} summed it.",
        zone.clock(tally.at, now)
    ));
    Some(report)
}

/// The tally the watch's last pass summed for the report `id`, while the
/// watch answers on its socket within `within` and that pass is within
/// `WRITTEN_LASTS`.
fn told_tally(config: &Config, id: &str, now: f64, within: Duration) -> Option<report::Tally> {
    // With no runtime known, the socket would be a relative path: asked of
    // whatever stands in the folder the command was run from.
    let socket = config.runtime().ok()?.join("socket");
    let ask = json!({"id": 1, "ask": "tally", "report": id});
    // A socket's timeouts bound each read alone, and none bounds the
    // connect, which waits on a watch that has stopped accepting once its
    // queue is full; a watch answering a byte at a time would hold the
    // command as long as it liked too. So the whole exchange is waited on
    // from here. An exchange past it is left behind, and it ends when a
    // read or the write outlasts its timeout, at the cap, or when the
    // command exits, whichever comes first. A host that can't make the
    // thread goes on to the history, as it would for a watch that's down.
    let (said, heard) = std::sync::mpsc::channel();
    std::thread::Builder::new()
        .name("tally ask".to_owned())
        .spawn(move || {
            let _ = said.send(asked_of(&socket, &ask, within));
        })
        .ok()?;
    let line = heard.recv_timeout(within).ok()??;
    let told: Value = serde_json::from_slice(&line).ok()?;
    let tally: report::Tally = serde_json::from_value(told.get("tally")?.clone()).ok()?;
    (0.0..=WRITTEN_LASTS)
        .contains(&(now - tally.at))
        .then_some(tally)
}

/// The first line the watch on `socket` answers `ask` with, up to
/// `TOLD_AT_MOST`, each read and the write given `within`.
fn asked_of(socket: &std::path::Path, ask: &Value, within: Duration) -> Option<Vec<u8>> {
    use std::io::Write;
    let mut stream = std::os::unix::net::UnixStream::connect(socket).ok()?;
    stream.set_read_timeout(Some(within)).ok()?;
    stream.set_write_timeout(Some(within)).ok()?;
    writeln!(stream, "{ask}").ok()?;
    // Said in full, so the watch ends the connection once it's answered.
    // macOS refuses this once the watch has answered and closed, which
    // leaves that answer still waiting to be read, so a refusal is no
    // reason to drop it.
    let _ = stream.shutdown(std::net::Shutdown::Write);
    first_line(&mut stream)
}

/// The first line `stream` says, up to `TOLD_AT_MOST`; none where it
/// says more than that before a line's end, or can't be read. A read
/// broken off said nothing, whatever broke it off, and is made again:
/// taken for no answer, the history was read in the watch's place,
/// slower and unsaid. This has no bound of its own on reads broken off
/// again and again: the asker waits on it no longer than the ask's
/// whole time, and the thread left behind ends with the command.
fn first_line(stream: &mut impl std::io::Read) -> Option<Vec<u8>> {
    let mut answer = Vec::new();
    let mut chunk = [0_u8; 8 << 10];
    loop {
        let read = match stream.read(&mut chunk) {
            Ok(read) => read,
            Err(error) if error.kind() == std::io::ErrorKind::Interrupted => continue,
            Err(_) => return None,
        };
        if read == 0 {
            return Some(answer);
        }
        // Only the bytes just read can hold the first break.
        if let Some(at) = chunk[..read].iter().position(|byte| *byte == b'\n') {
            answer.extend_from_slice(&chunk[..at]);
            return (answer.len() <= TOLD_AT_MOST).then_some(answer);
        }
        answer.extend_from_slice(&chunk[..read]);
        if answer.len() > TOLD_AT_MOST {
            return None;
        }
    }
}

/// Why a read of the history past `READ_WITHIN` was cut off.
pub(super) fn slow() -> String {
    format!(
        "the history took longer than {} s to read",
        READ_WITHIN.as_secs()
    )
}

/// What a report cut off before the history was read, for the reason
/// `why`, gives: the words the watch last wrote for it, for a person, and
/// a try-again saying so.
pub(super) fn cut_off(
    context: &Context,
    config: &Config,
    id: &str,
    period: Period,
    cut: Cut,
    why: &str,
) -> Result<(), Failure> {
    let asked = format!(
        "spend-watch report {} by {} --wait",
        period.words()[0],
        cut.said()
    );
    let failure = Failure::new(Exit::TryAgain, why).try_this(asked);
    match given_when_cut_off(context.format(), config, id) {
        Some((words, at)) => {
            wrote(context.say(&words))?;
            let zone = config.zone().unwrap_or_else(|_| crate::time::Zone::utc());
            Err(failure.because(format!(
                "so this is what the watch last wrote, at {}",
                zone.clock(at, crate::time::now())
            )))
        }
        None if words_given(context.format()) => {
            Err(failure.because("and the watch has written nothing to give instead"))
        }
        None => {
            Err(failure.because("and what the watch last wrote is given as text or markdown alone"))
        }
    }
}

/// Whether a report cut off gives the watch's words in `format`: the
/// watch writes them as markdown, which a JSON or CSV reader would take
/// for its own shape.
fn words_given(format: &Format) -> bool {
    match format {
        Format::Text => true,
        Format::Own(form) => form != "csv",
        Format::Json | Format::Jsonl => false,
    }
}

/// The words a report cut off gives in `format`, and when the watch
/// wrote them.
pub(super) fn given_when_cut_off(
    format: &Format,
    config: &Config,
    id: &str,
) -> Option<(String, f64)> {
    words_given(format)
        .then(|| last_written(config, id))
        .flatten()
}

/// The words the watch last wrote for the report `id`, in
/// `collection.json`, and when it wrote them.
pub(super) fn last_written(config: &Config, id: &str) -> Option<(String, f64)> {
    let path = config.runtime().ok()?.join("collection.json");
    let at = std::fs::metadata(&path)
        .ok()?
        .modified()
        .ok()?
        .duration_since(std::time::UNIX_EPOCH)
        .ok()?
        .as_secs_f64();
    // A collection missing or torn is a watch that's written nothing yet,
    // and the cut-off report says so rather than giving words.
    let written: Value = serde_json::from_str(&std::fs::read_to_string(&path).ok()?).ok()?;
    // The watch writes names as the logs gave them, and one holding the
    // terminal's escapes would retitle the window or clear the screen as
    // it's drawn; a report laid out here goes through the kit's pen, and
    // words read as the watch wrote them are drawn as the pen draws them.
    let words = terminal_kit::layout::drawn(written["reports"][id]["markdown"].as_str()?);
    Some((words.into_owned(), at))
}
