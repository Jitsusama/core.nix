//! One connection: its request read, the door asked (door.rs), and then a
//! file sent (files.rs) or a feed opened (page.rs). The request's head is
//! peeked rather than read, so a feed's handshake, which tungstenite reads
//! itself, still finds it there. Each answer closes its connection: on
//! loopback a new one costs nothing worth keeping one open for. Each is
//! answered on a thread of its own, and one the machine gave none is
//! told so on the thread that took it. A file goes with a tag of what it
//! is served as, its real path, size, inode and times, so a browser
//! asking again with the tag it holds is told it hasn't changed rather
//! than sent the file once more.
//!
//! A request that names the server by its acting name (door.rs) is served
//! only what Nix built and each feed; any other path is sent to the same
//! path on the first plain name, where the documents and the home are.
//! Every answer on that name forbids its framing, so no page elsewhere
//! can lay one of its pages under a press.

use std::fs::{File, Metadata};
use std::hash::{DefaultHasher, Hash, Hasher};
use std::io::{self, Read, Write};
use std::net::TcpStream;
use std::os::unix::fs::MetadataExt;
use std::path::Path;
use std::sync::Arc;
use std::time::Duration;

use tungstenite::handshake::server::{ErrorResponse, Request, Response};

use crate::act::ANSWERED_BY;
use crate::config::{Config, Feed};
use crate::door::Door;
use crate::files::{self, Found};
use crate::page::{self, Opened};
use crate::proof::{self, Proof};
use crate::turn::Turned;
use crate::upstream::Upstreams;

/// The most a request's head may hold.
const HEAD: usize = 16 * 1024;

/// The status of a file the browser already holds.
const NOT_MODIFIED: u16 = 304;

/// What every answer on the acting name says: no page may frame it.
const UNFRAMED: (&str, &str) = ("Content-Security-Policy", "frame-ancestors 'none'");

/// How long a request may take to arrive whole.
const PATIENCE: Duration = Duration::from_secs(10);

/// How much of what a page says a feed reads at once. A page says a line
/// at a time, a talk's words the longest, and tungstenite zeroes this
/// much before each read, 128 KiB where it isn't told: the least it
/// names as fit for many connections that read little.
const READ_AT_ONCE: usize = 4 * 1024;

/// How long a request the machine gave no thread for may take to begin
/// to arrive, before it is answered unread: it is waited for on the
/// thread that takes every connection, which takes none meanwhile.
const BRIEF: Duration = Duration::from_secs(1);

/// What the server holds for every connection.
pub struct Server {
    pub config: Config,
    pub door: Door,
    pub upstreams: Arc<Upstreams>,
    pub proving: Proving,
}

/// Whether a page's browser must be proven before it acts, and by what.
pub enum Proving {
    /// The config names no folder for a word, so none is asked.
    Unasked,
    /// Only a browser that says this word in its cookie may act.
    Held(Proof),
    /// The word's folder couldn't be trusted, so no browser is proven
    /// and no page acts.
    Broken,
}

/// A request's head, as much of it as the server reads.
struct Head {
    method: String,
    path: String,
    host: Option<String>,
    upgrade: bool,
    length: usize,
    /// The tags of the copies the browser holds, as `If-None-Match` lists them.
    held: Option<String>,
}

/// A connection being answered, and whether its request named the server
/// by the acting name, where every answer says [`UNFRAMED`].
struct Asker {
    stream: TcpStream,
    acting: bool,
}

/// Answers one connection.
pub fn answer(server: &Server, stream: TcpStream) {
    if stream.set_read_timeout(Some(PATIENCE)).is_err() {
        return;
    }
    let head = match head(&stream) {
        Ok(Some(head)) => head,
        Ok(None) => {
            // It named the server by no name, the acting one neither.
            let mut stream = Asker {
                stream,
                acting: false,
            };
            return send(
                &mut stream,
                400,
                "Bad Request",
                "text/plain",
                b"a request is HTTP/1.1\n",
            );
        }
        // It hung up or took too long, and is told nothing.
        Err(_) => return,
    };
    let host = head.host.as_deref();
    let hosted = host.is_some_and(|host| server.door.hosts(host));
    let acting = host.is_some_and(|host| server.door.acts(host));
    let feed = head
        .path
        .strip_prefix("/feed/")
        .filter(|_| hosted && head.upgrade);
    if let Some(name) = feed.and_then(|name| server.config.feeds.get_key_value(name)) {
        // The handshake reads the head it was peeked from.
        return open(server, Asker { stream, acting }, name);
    }
    let mut stream = Asker { stream, acting };
    // The head was peeked; it's read now, so the answer follows it, and a
    // connection closed with it unread isn't reset under the answer.
    let mut read = vec![0; head.length];
    if stream.stream.read_exact(&mut read).is_err() {
        return;
    }
    if !hosted {
        send(
            &mut stream,
            403,
            "Forbidden",
            "text/plain",
            b"this server answers its own names alone\n",
        );
    } else if head.upgrade {
        send(
            &mut stream,
            404,
            "Not Found",
            "text/plain",
            b"a feed is at /feed/<name>, named in its config\n",
        );
    } else if acting && head.path.split(['?', '#']).next() == Some(PROVEN) {
        prove(server, &mut stream, &head);
    } else {
        serve_file(server, &mut stream, &head);
    }
}

/// Where a browser is proven, on the acting name alone.
const PROVEN: &str = "/proven";

/// What a browser shows once it is proven: one line, in the tab the
/// prover opened, which the tab he came from needs nothing of. Its one
/// rule opens on the width, since one opening on a name and a number
/// reads to the commands' check as a column padded by hand.
const PROVEN_PAGE: &str = "<!doctype html>\n<html lang=\"en-CA\">\n<meta charset=\"utf-8\">\n\
    <meta name=\"viewport\" content=\"width=device-width, initial-scale=1\">\n\
    <meta name=\"color-scheme\" content=\"dark light\">\n<title>This Browser Is Yours</title>\n\
    <style>body{max-width:34rem;margin:22vh auto 0;padding:0 1.5rem;\
    font:1.125rem/1.6 ui-serif,Georgia,serif}</style>\n\
    <p>This browser is proven as yours. Close this tab: the map you came from acts now.</p>\n\
    </html>\n";

/// Answers `/proven`: the browser is proven where it brings a `ticket` a
/// prover laid within the last minute, once, and is told so on a page of
/// one line. Whether it is proven already it reads from a feed's hello.
fn prove(server: &Server, stream: &mut Asker, head: &Head) {
    let Proving::Held(proof) = &server.proving else {
        return send(stream, 404, "Not Found", "text/plain", b"nothing is here\n");
    };
    if head.method != "GET" {
        return send(
            stream,
            405,
            "Method Not Allowed",
            "text/plain",
            b"a browser is proven by a GET\n",
        );
    }
    let query = head.path.split_once('?').map_or("", |(_, query)| query);
    let mut said = query.split('&').filter_map(|pair| pair.split_once('='));
    let ticket = said.find_map(|(name, ticket)| (name == "ticket").then_some(ticket));
    let Some(ticket) = ticket.filter(|ticket| proof.takes(ticket)) else {
        return send(
            stream,
            403,
            "Forbidden",
            "text/plain",
            b"no ticket, or one spent, stale or never laid: open the map again\n",
        );
    };
    let told = Told {
        kind: "text/html; charset=utf-8",
        body: PROVEN_PAGE.as_bytes(),
        sent: true,
    };
    write_answer(
        stream,
        (200, "OK"),
        &told,
        &[
            ("Set-Cookie", &proof.cookie()),
            ("Set-Cookie", &Proof::fresh_cookie(ticket)),
        ],
    );
}

/// Answers a connection the machine gave no thread for, in words, on the
/// thread that took it, so that a server short of threads says so and
/// goes on taking connections.
pub fn unthreaded(server: &Server, mut stream: TcpStream) {
    // What has come of its request is read first, once and for no longer
    // than `BRIEF`, since a connection closed with its request unread is
    // reset under the answer.
    let mut come = vec![0; HEAD];
    let mut read = 0;
    if stream.set_read_timeout(Some(BRIEF)).is_ok() {
        read = stream.read(&mut come).unwrap_or(0);
    }
    // Whatever of the head has come says the name, where it has come whole.
    let host = parsed(&come[..read])
        .ok()
        .flatten()
        .and_then(|head| head.host);
    let acting = host.is_some_and(|host| server.door.acts(&host));
    send(
        &mut Asker { stream, acting },
        503,
        "Service Unavailable",
        "text/plain",
        b"the sites' server has no thread to answer on\n",
    );
}

fn open(server: &Server, asker: Asker, (name, feed): (&String, &Feed)) {
    let door = &server.door;
    // A server that keeps no word to prove a browser by takes no act
    // that speaks as the person.
    let unspoken = matches!(server.proving, Proving::Unasked).then(|| feed.unspoken());
    let feed = unspoken.as_ref().unwrap_or(feed);
    // Why the page may not act, kept from the origin its handshake says,
    // which is all the gate is told of who asks.
    let mut barred = None;
    let mut elsewhere = false;
    let mut prove = None;
    let mut freshly = None;
    let mut said = String::new();
    let unframed = |headers: &mut tungstenite::http::HeaderMap| {
        if asker.acting {
            let policy = tungstenite::http::HeaderValue::from_static(UNFRAMED.1);
            headers.insert(tungstenite::http::header::CONTENT_SECURITY_POLICY, policy);
        }
    };
    #[expect(
        clippy::result_large_err,
        reason = "tungstenite's handshake callback answers this type"
    )]
    let admitted = |request: &Request, mut response: Response| -> Result<Response, ErrorResponse> {
        let origin = request
            .headers()
            .get("origin")
            .and_then(|origin| origin.to_str().ok());
        if let Some(origin) = origin.filter(|origin| door.admits(origin)) {
            barred = door.bars(origin);
            elsewhere = barred.is_some();
            let cookies = request.headers().get("cookie");
            let cookies = cookies.and_then(|cookies| cookies.to_str().ok());
            freshly = Proof::freshly(cookies);
            // A page the acting name served acts only in a proven browser,
            // where the server keeps a word to prove one by.
            match &server.proving {
                Proving::Held(proof) if !elsewhere && !proof.proven(cookies) => {
                    barred = Some(proof::UNPROVEN.to_owned());
                    prove = Some(proof::LINK);
                }
                Proving::Broken if !elsewhere => barred = Some(proof::UNPROVEN.to_owned()),
                Proving::Held(_) | Proving::Broken | Proving::Unasked => {}
            }
            origin.clone_into(&mut said);
            unframed(response.headers_mut());
            Ok(response)
        } else {
            let mut refused =
                ErrorResponse::new(Some("a feed is for this server's own pages\n".to_owned()));
            *refused.status_mut() = tungstenite::http::StatusCode::FORBIDDEN;
            unframed(refused.headers_mut());
            Err(refused)
        }
    };
    // The handshake is read as the page's feed will be (turn.rs), with
    // the time a request has to arrive in. A machine with no socket to
    // wake the feed by is one out of descriptors, which can't answer.
    let Ok((stream, to, owed)) = Turned::new(asker.stream, PATIENCE) else {
        return;
    };
    let reads = tungstenite::protocol::WebSocketConfig::default().read_buffer_size(READ_AT_ONCE);
    if let Ok(socket) = tungstenite::accept_hdr_with_config(stream, admitted, Some(reads)) {
        let acting = door.origin().filter(|_| elsewhere);
        // The launcher's daemon's feed says what he said to each session
        // and what it said back: a page that may not act reads none of
        // it, nor does any where no browser is proven.
        let unproving = matches!(server.proving, Proving::Unasked);
        let hidden = name == ANSWERED_BY && (barred.is_some() || unproving);
        let unread = hidden.then(|| feed.unread());
        let feed = unread.as_ref().unwrap_or(feed);
        let proof = match &server.proving {
            Proving::Held(proof) => Some(proof),
            Proving::Unasked | Proving::Broken => None,
        };
        let opened = Opened {
            name,
            feed,
            barred,
            acting,
            prove,
            freshly: proof.zip(freshly),
            origin: said,
        };
        page::serve(socket, (to, owed), &opened, &server.upstreams);
    }
}

fn serve_file(server: &Server, stream: &mut Asker, head: &Head) {
    if head.method != "GET" && head.method != "HEAD" {
        return send(
            stream,
            405,
            "Method Not Allowed",
            "text/plain",
            b"it serves GET and HEAD\n",
        );
    }
    let path = head.path.split(['?', '#']).next().unwrap_or("/");
    let empty = Told {
        kind: "text/plain",
        body: b"",
        sent: true,
    };
    let found = if stream.acting {
        files::find_built(&server.config, path)
    } else {
        Some(files::find(&server.config, path))
    };
    match found {
        // The acting name serves no document and no home: each is where
        // it was, on a plain name, the query it was asked with and all.
        None if head.path.starts_with('/') => {
            let to = server.door.plainly(&head.path);
            let moved = (307, "Temporary Redirect");
            write_answer(stream, moved, &empty, &[("Location", &to)]);
        }
        Some(Found::File(file)) => send_file(stream, head, &file),
        Some(Found::Folder(to)) => {
            let moved = (301, "Moved Permanently");
            write_answer(stream, moved, &empty, &[("Location", &to)]);
        }
        None | Some(Found::Missing) => {
            send(stream, 404, "Not Found", "text/plain", b"nothing is here\n");
        }
        Some(Found::Refused) => send(
            stream,
            403,
            "Forbidden",
            "text/plain",
            b"that path is refused\n",
        ),
    }
}

/// Sends `file`, or says it hasn't changed where the browser holds its tag.
fn send_file(stream: &mut Asker, head: &Head, file: &Path) {
    let kind = files::kind_of(file);
    // One open gives both the tag and the body, so a file replaced between
    // the two can't go out under the other's tag.
    let Ok((mut opened, tag)) = opened(file, kind) else {
        return unreadable(stream);
    };
    let tagged = [("ETag", tag.as_str())];
    if head.held.as_deref().is_some_and(|held| holds(held, &tag)) {
        let told = Told {
            kind,
            body: b"",
            sent: false,
        };
        return write_answer(stream, (NOT_MODIFIED, "Not Modified"), &told, &tagged);
    }
    let mut body = Vec::new();
    if opened.read_to_end(&mut body).is_err() {
        return unreadable(stream);
    }
    let told = Told {
        kind,
        body: &body,
        sent: head.method != "HEAD",
    };
    write_answer(stream, (200, "OK"), &told, &tagged);
}

fn unreadable(stream: &mut Asker) {
    send(
        stream,
        500,
        "Internal Server Error",
        "text/plain",
        b"the file couldn't be read\n",
    );
}

/// Opens the file a path names, wherever its links lead, with its tag.
fn opened(file: &Path, kind: &str) -> io::Result<(File, String)> {
    let real = file.canonicalize()?;
    let opened = File::open(&real)?;
    let about = opened.metadata()?;
    Ok((opened, tag(&real, kind, &about)))
}

/// A file's tag: what it's served as; its real path, which for a store path
/// names its contents; and its size, inode and the times it was written and
/// changed, so a write moves it, as does a file put in its place.
fn tag(real: &Path, kind: &str, about: &Metadata) -> String {
    let mut hasher = DefaultHasher::new();
    (real, kind, about.len(), about.dev(), about.ino()).hash(&mut hasher);
    let times = (
        about.mtime(),
        about.mtime_nsec(),
        about.ctime(),
        about.ctime_nsec(),
    );
    times.hash(&mut hasher);
    format!("\"{:016x}\"", hasher.finish())
}

/// Whether an `If-None-Match` list, `held`, names `tag`, weakly or by `*`.
fn holds(held: &str, tag: &str) -> bool {
    held.split(',')
        .map(|one| one.trim().trim_start_matches("W/"))
        .any(|one| one == tag || one == "*")
}

/// Peeks the request's head, answering none where it isn't HTTP.
fn head(stream: &TcpStream) -> io::Result<Option<Head>> {
    let mut buffer = vec![0; HEAD];
    loop {
        let peeked = stream.peek(&mut buffer)?;
        if peeked == 0 {
            return Err(io::Error::new(io::ErrorKind::UnexpectedEof, "it hung up"));
        }
        match parsed(&buffer[..peeked]) {
            Ok(Some(head)) => return Ok(Some(head)),
            Ok(None) if peeked < HEAD => {
                // More of the head is on its way; peek again once it's here.
                std::thread::sleep(Duration::from_millis(5));
            }
            _ => return Ok(None),
        }
    }
}

/// The head `come` holds, or none while more of it is to come.
///
/// # Errors
///
/// What has come isn't HTTP.
fn parsed(come: &[u8]) -> Result<Option<Head>, httparse::Error> {
    let mut headers = [httparse::EMPTY_HEADER; 64];
    let mut request = httparse::Request::new(&mut headers);
    let httparse::Status::Complete(length) = request.parse(come)? else {
        return Ok(None);
    };
    let header = |name: &str| {
        request
            .headers
            .iter()
            .find(|header| header.name.eq_ignore_ascii_case(name))
            .and_then(|header| std::str::from_utf8(header.value).ok())
    };
    let upgrade =
        header("upgrade").is_some_and(|upgrade| upgrade.eq_ignore_ascii_case("websocket"));
    Ok(Some(Head {
        method: request.method.unwrap_or("").to_owned(),
        path: request.path.unwrap_or("/").to_owned(),
        host: header("host").map(str::to_owned),
        upgrade,
        length,
        held: header("if-none-match").map(str::to_owned),
    }))
}

/// An answer's body, what it is, and whether it's sent or only measured,
/// as a HEAD asks.
struct Told<'a> {
    kind: &'a str,
    body: &'a [u8],
    sent: bool,
}

fn send(stream: &mut Asker, status: u16, reason: &str, kind: &str, body: &[u8]) {
    write_answer(
        stream,
        (status, reason),
        &Told {
            kind,
            body,
            sent: true,
        },
        &[],
    );
}

fn write_answer(
    stream: &mut Asker,
    (status, reason): (u16, &str),
    told: &Told,
    extra: &[(&str, &str)],
) {
    let (kind, length) = (told.kind, told.body.len());
    // A site changes while Joel reads it, so a reload asks again, and a
    // file unchanged since is answered by its tag alone.
    let mut answer = format!(
        "HTTP/1.1 {status} {reason}\r\n\
         Cache-Control: no-cache\r\nX-Content-Type-Options: nosniff\r\nConnection: close\r\n"
    );
    // An unchanged file's answer has no body, so it says neither a length
    // nor a type, which the browser keeps from the copy it holds.
    if status != NOT_MODIFIED {
        answer.extend(["Content-Type: ", kind, "\r\n"]);
        answer.extend(["Content-Length: ", &length.to_string(), "\r\n"]);
    }
    let unframed = stream.acting.then_some(&UNFRAMED);
    for (name, value) in extra.iter().chain(unframed) {
        answer.extend([name, ": ", value, "\r\n"]);
    }
    answer.push_str("\r\n");
    // A reader that hung up while it was answered needs nothing more.
    let stream = &mut stream.stream;
    let _ = stream.write_all(answer.as_bytes()).and_then(|()| {
        if told.sent {
            stream.write_all(told.body)
        } else {
            Ok(())
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    const TAG: &str = "\"00000000000000aa\"";

    #[test]
    fn a_list_naming_the_tag_however_it_names_it_holds_it() {
        assert!(holds(TAG, TAG), "the tag alone");
        assert!(holds(&format!("W/{TAG}"), TAG), "the tag said weakly");
        assert!(holds(&format!("\"b\",  {TAG} "), TAG), "the tag in a list");
        assert!(holds("*", TAG), "any copy at all");
    }

    #[test]
    fn a_list_naming_another_tag_or_nothing_doesnt_hold_it() {
        assert!(!holds("\"00000000000000ab\"", TAG), "another copy");
        assert!(!holds("", TAG), "an empty list");
        assert!(
            !holds("00000000000000aa", TAG),
            "the tag without its quotes"
        );
        assert!(!holds(&format!("{TAG}x"), TAG), "a longer tag");
    }
}
