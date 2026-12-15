//! A lend as it crosses to its budget's upstream and comes back: the
//! key had, the upstream reached and asked, and its answer's head and
//! body read and streamed to the borrower as they come.

use std::fmt::Write as _;
use std::path::Path;

use base64::Engine as _;
use base64::engine::general_purpose::STANDARD;
use tokio::io::{AsyncBufRead, AsyncBufReadExt, AsyncReadExt, AsyncWriteExt, BufReader};
use tokio::net::UnixStream;
use tokio::sync::mpsc;

use crate::lend::forge::BORROWER;
use crate::lend::serve::MOST_HEAD;
use crate::lend::{Key, Lent};

use super::allowed::{Asking, spoken};
use super::refusal::{Refusal, refused, refused_elsewhere};
use super::{
    Budget, Ended, HEAD_WITHIN, KEY_WITHIN, Kind, Lender, MISDIRECTED, PIECE, QUIET_WITHIN, Used,
};

/// Streams the relay's answer to `sending` as it comes: its head, its
/// body's pieces, then that it is done. A head of 421 is asked `again`
/// once, before anything of it is sent on, and the second answer is
/// streamed whatever it is; where it can't be asked again, the first is.
pub(super) async fn answered(
    reading: BufReader<UnixStream>,
    again: impl AsyncFnOnce() -> Option<BufReader<UnixStream>>,
    sending: &mpsc::Sender<Lent>,
    used: &mut Used,
) -> Ended {
    let mut answer = match headed(reading).await {
        Ok(answer) => answer,
        Err(ended) => return ended,
    };
    // Only before the head is sent on, so the borrower never hears two
    // answers to one request.
    if answer.status == MISDIRECTED
        && let Some(reading) = again().await
    {
        used.asked += 1;
        answer = match headed(reading).await {
            Ok(answer) => answer,
            Err(ended) => return ended,
        };
    }
    let Headed {
        status,
        headers,
        framing,
        mut reading,
    } = answer;
    used.status = Some(status);
    if let Some(meter) = used.meter.as_mut() {
        meter.headed(&headers);
    }
    if sending.send(Lent::Head { status, headers }).await.is_err() {
        return Ended::Gone;
    }
    streamed(&mut reading, framing, sending, used).await
}

/// An answer whose head was read: its status, headers and framing, and
/// its body still to read.
struct Headed {
    status: u16,
    headers: Vec<(String, String)>,
    framing: Framing,
    reading: BufReader<UnixStream>,
}

/// The relay's answer on `reading`, its head read within
/// [`HEAD_WITHIN`]; else how the lend ends.
async fn headed(mut reading: BufReader<UnixStream>) -> Result<Headed, Ended> {
    match tokio::time::timeout(HEAD_WITHIN, head(&mut reading)).await {
        Ok(Ok((status, headers, framing))) => Ok(Headed {
            status,
            headers,
            framing,
            reading,
        }),
        Ok(Err(why)) => Err(Ended::Refused(refused(
            502,
            format!("the model's answer {why}"),
        ))),
        Err(_) => Err(Ended::Refused(refused(
            504,
            format!(
                "the model's answer didn't begin within {} minutes",
                HEAD_WITHIN.as_secs() / 60
            ),
        ))),
    }
}

/// `budget`'s key, had, and its upstream, reached; else why not.
pub(super) async fn reached(
    lender: &Lender,
    budget: &Budget,
) -> Result<(UnixStream, Option<String>), Refusal> {
    let key = match (&budget.handed, &budget.key) {
        (Some(Key(handed)), _) => Some(handed.clone()),
        (None, Some(command)) => Some(key(command).await?),
        (None, None) => None,
    };
    Ok((connected(lender, budget).await?, key))
}

/// `budget`'s upstream, reached on a connection of its own; else why not.
pub(super) async fn connected(lender: &Lender, budget: &Budget) -> Result<UnixStream, Refusal> {
    let upstream = if budget.upstream.is_absolute() {
        budget.upstream.clone()
    } else {
        lender
            .runtime
            .as_ref()
            .ok_or_else(|| {
                refused_elsewhere(
                    503,
                    "this machine has no runtime folder to find its relay in",
                )
            })?
            .join(&budget.upstream)
    };
    // A key handed here goes to a relay under the machine login's own
    // runtime folder, which an agent a worker runs can't write, so none
    // can stand a socket there to read the key: a hand naming an
    // upstream anywhere else was refused when it was taken.
    UnixStream::connect(&upstream).await.map_err(|error| {
        refused_elsewhere(
            503,
            format!("this machine's model relay isn't answering: {error}"),
        )
    })
}

/// Asks `asking` of `budget`'s upstream over `stream`, with its `key`
/// added, and for a forge the `machine` that asked: the upstream's
/// answer, to be read.
pub(super) async fn asked(
    mut stream: UnixStream,
    key: Option<&str>,
    asking: &Asking,
    budget: &Budget,
    machine: &str,
) -> Result<BufReader<UnixStream>, Refusal> {
    let mut said = format!(
        "{} {} HTTP/1.1\r\nhost: {}\r\n",
        asking.method, asking.path, budget.host
    );
    if let Some(key) = key {
        let _ = write!(said, "{}: {key}\r\n", budget.auth_header);
    }
    // Named by the link, never by what the borrower said, which hands on
    // no header of this name.
    if budget.kind == Kind::Forge && spoken(machine) {
        let _ = write!(said, "{BORROWER}: {machine}\r\n");
    }
    for (name, value) in &asking.headers {
        let _ = write!(said, "{name}: {value}\r\n");
    }
    let _ = write!(
        said,
        "content-length: {}\r\naccept-encoding: identity\r\nconnection: close\r\n\r\n",
        asking.body.len()
    );
    let sent = async {
        stream.write_all(said.as_bytes()).await?;
        stream.write_all(&asking.body).await?;
        stream.flush().await
    };
    sent.await.map_err(|error| {
        refused(
            502,
            format!("the request couldn't be sent to the model relay: {error}"),
        )
    })?;
    Ok(BufReader::new(stream))
}

/// The header's value a budget's key command prints, which is never
/// said, logged or handed to the borrower.
pub(super) async fn key(command: &[String]) -> Result<String, Refusal> {
    printed(command)
        .await
        .map_err(|_| refused(502, "this machine's key for the budget couldn't be had"))
}

/// What `command` prints, run from its program named whole within
/// [`KEY_WITHIN`], where it succeeds and prints one line that can stand
/// in a request's head; why not otherwise, saying nothing of what it
/// printed, which may be a secret.
pub(super) async fn printed(command: &[String]) -> Result<String, String> {
    let Some((program, words)) = command
        .split_first()
        .filter(|(program, _)| Path::new(program).is_absolute())
    else {
        return Err("its command names no program whole".to_owned());
    };
    let run = tokio::process::Command::new(program)
        .args(words)
        .stdin(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .kill_on_drop(true)
        .output();
    let output = tokio::time::timeout(KEY_WITHIN, run)
        .await
        .map_err(|_| format!("its command ran past {} s", KEY_WITHIN.as_secs()))?
        .map_err(|error| format!("its command couldn't be run: {error}"))?;
    if !output.status.success() {
        return Err(format!("its command ended {}", output.status));
    }
    let printed = String::from_utf8(output.stdout).unwrap_or_default();
    let key = printed.trim_end_matches(['\r', '\n']);
    if key.is_empty() || !spoken(key) {
        return Err("its command printed nothing that can stand as one line".to_owned());
    }
    Ok(key.to_owned())
}

/// How an answer's body is told apart from what follows it.
enum Framing {
    /// In chunks, each saying its size.
    Chunked,
    /// Of a length.
    Length(usize),
    /// Until the relay hangs up.
    Closed,
}

/// An answer's status and headers, read whole, and how its body is
/// framed; else why it isn't one. An interim head, 1xx but 101, is
/// passed over for the one that follows it, and a 204 or 304 has no
/// body whatever its headers say.
async fn head<R: AsyncBufRead + Unpin>(
    reading: &mut R,
) -> Result<(u16, Vec<(String, String)>, Framing), &'static str> {
    let mut spent = 0;
    loop {
        let (status, headers, framing) = one_head(reading, &mut spent).await?;
        match status {
            100 | 102..=199 => {}
            204 | 304 => return Ok((status, headers, Framing::Length(0))),
            _ => return Ok((status, headers, framing)),
        }
    }
}

/// One head of an answer, counting what it took in `spent`.
async fn one_head<R: AsyncBufRead + Unpin>(
    reading: &mut R,
    spent: &mut usize,
) -> Result<(u16, Vec<(String, String)>, Framing), &'static str> {
    let status_line = line(reading, spent).await?;
    let mut words = status_line.splitn(3, ' ');
    let status = match (words.next(), words.next()) {
        (Some(version), Some(status)) if version.starts_with("HTTP/1.") => status
            .parse::<u16>()
            .ok()
            .filter(|status| (100..=599).contains(status)),
        _ => None,
    }
    .ok_or("isn't HTTP")?;
    let mut headers = Vec::new();
    let mut framing = Framing::Closed;
    loop {
        let said = line(reading, spent).await?;
        if said.is_empty() {
            return Ok((status, headers, framing));
        }
        let (name, value) = said.split_once(':').ok_or("has a header that isn't one")?;
        let (name, value) = (name.trim().to_ascii_lowercase(), value.trim().to_owned());
        match name.as_str() {
            "transfer-encoding" if value.to_ascii_lowercase().contains("chunked") => {
                framing = Framing::Chunked;
            }
            "content-length" if !matches!(framing, Framing::Chunked) => {
                framing =
                    Framing::Length(value.parse().map_err(|_| "has a length that isn't one")?);
            }
            _ => {}
        }
        headers.push((name, value));
    }
}

/// The next line of an answer's head, without its line end, counting
/// what it took against [`MOST_HEAD`].
async fn line<R: AsyncBufRead + Unpin>(
    reading: &mut R,
    spent: &mut usize,
) -> Result<String, &'static str> {
    let mut said = Vec::new();
    let room = u64::try_from(MOST_HEAD.saturating_sub(*spent)).unwrap_or(u64::MAX);
    let read = (&mut *reading)
        .take(room)
        .read_until(b'\n', &mut said)
        .await
        .map_err(|_| "couldn't be read")?;
    *spent += read;
    let said = said.strip_suffix(b"\n").ok_or(if *spent >= MOST_HEAD {
        "has a head too long"
    } else {
        "ended within its head"
    })?;
    let said = said.strip_suffix(b"\r").unwrap_or(said);
    String::from_utf8(said.to_vec()).map_err(|_| "has a head that isn't text")
}

/// Streams an answer's body to `sending` as it comes, then that it is
/// done.
async fn streamed(
    reading: &mut BufReader<UnixStream>,
    framing: Framing,
    sending: &mpsc::Sender<Lent>,
    used: &mut Used,
) -> Ended {
    let mut left = match framing {
        Framing::Length(length) => Some(length),
        Framing::Chunked | Framing::Closed => None,
    };
    let chunked = matches!(framing, Framing::Chunked);
    let mut piece = vec![0; PIECE];
    loop {
        if chunked && left.is_none_or(|left| left == 0) {
            if left == Some(0) {
                // The line end after the chunk just read.
                match unquiet(line(reading, &mut 0)).await {
                    Ok(Ok(end)) if end.is_empty() => {}
                    Ok(_) => return short(),
                    Err(ended) => return ended,
                }
            }
            let size = match unquiet(line(reading, &mut 0)).await {
                Ok(Ok(size)) => size,
                Ok(Err(_)) => return short(),
                Err(ended) => return ended,
            };
            let size = size.split(';').next().unwrap_or_default().trim();
            let Ok(size) = usize::from_str_radix(size, 16) else {
                return short();
            };
            if size == 0 {
                break;
            }
            left = Some(size);
        }
        let room = left.map_or(PIECE, |left| left.min(PIECE));
        if room == 0 {
            break;
        }
        let read = match unquiet(reading.read(&mut piece[..room])).await {
            Err(ended) => return ended,
            Ok(Ok(0)) if left.is_none() => break,
            Ok(Ok(0) | Err(_)) => return short(),
            Ok(Ok(read)) => read,
        };
        left = left.map(|left| left - read);
        used.response_bytes += read;
        if let Some(meter) = used.meter.as_mut() {
            meter.read(&piece[..read]);
        }
        let body = Lent::Body(STANDARD.encode(&piece[..read]));
        if sending.send(body).await.is_err() {
            return Ended::Gone;
        }
    }
    if let Some(meter) = used.meter.as_mut() {
        meter.ended();
    }
    if sending.send(Lent::Done).await.is_err() {
        return Ended::Gone;
    }
    Ended::Whole
}

/// An answer the relay ended before its last byte.
fn short() -> Ended {
    Ended::Refused(refused(502, "the model's answer ended short"))
}

/// What `reading` gives within [`QUIET_WITHIN`]; else the lend ends, as
/// an answer gone quiet.
async fn unquiet<T>(reading: impl Future<Output = T>) -> Result<T, Ended> {
    tokio::time::timeout(QUIET_WITHIN, reading)
        .await
        .map_err(|_| {
            Ended::Refused(refused(
                504,
                format!(
                    "the model's answer went quiet for {} minutes",
                    QUIET_WITHIN.as_secs() / 60
                ),
            ))
        })
}
