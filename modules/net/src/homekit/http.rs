//! The HTTP/1.1 a `HomeKit` accessory speaks, both in the clear while
//! pairing and inside the encrypted session after: a request written
//! whole, and a response read from whatever bytes arrive next until its
//! body is in, by its length or its chunks.

use std::fmt::Write as _;
use std::io;
use std::time::{Duration, Instant};

/// The most an answer may hold: an ecobee's whole accessory list is a few
/// kilobytes, so anything near this is no accessory's answer, and is
/// refused rather than held.
const MOST: usize = 1 << 20;

/// How long a whole answer may take where nothing says otherwise, however
/// its bytes trickle in: each read has its own deadline, and this bounds a
/// peer that sends a byte just inside each.
pub const WHOLE: Duration = Duration::from_secs(60);

/// A request's bytes: `method` on `path`, with `body` of `kind` if any.
pub fn request(method: &str, path: &str, kind: Option<&str>, body: &[u8]) -> Vec<u8> {
    let mut head = format!("{method} {path} HTTP/1.1\r\nHost: net\r\n");
    if let Some(kind) = kind {
        let _ = write!(head, "Content-Type: {kind}\r\n");
    }
    if !body.is_empty() || method != "GET" {
        let _ = write!(head, "Content-Length: {}\r\n", body.len());
    }
    head.push_str("\r\n");
    let mut out = head.into_bytes();
    out.extend_from_slice(body);
    out
}

/// A response: its status and its body, its chunks joined.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Response {
    pub status: u16,
    pub body: Vec<u8>,
}

/// The response the bytes `more` hands make up, asking for more until it
/// is whole; an end of the bytes before then is an error, and so is
/// `whole` passing.
pub fn response(
    mut more: impl FnMut() -> io::Result<Vec<u8>>,
    whole: Duration,
) -> io::Result<Response> {
    let began = Instant::now();
    let mut held = Vec::new();
    loop {
        if let Some(whole) = parsed(&held)? {
            return Ok(whole);
        }
        if held.len() > MOST {
            return Err(unlike("its answer runs past a megabyte"));
        }
        if began.elapsed() >= whole {
            return Err(io::Error::new(
                io::ErrorKind::TimedOut,
                format!("its answer wasn't whole within {} seconds", whole.as_secs()),
            ));
        }
        let next = more()?;
        if next.is_empty() {
            return Err(io::Error::new(
                io::ErrorKind::UnexpectedEof,
                "the accessory stopped before its answer was whole",
            ));
        }
        held.extend(next);
    }
}

/// Why bytes that reached HTTP aren't an HTTP answer. Inside the session
/// they reach it only once they opened under its key, so this, unlike a
/// frame the session refused, is the proven accessory's own answer.
#[derive(Debug)]
struct Unlike(&'static str);

impl std::fmt::Display for Unlike {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(self.0)
    }
}

impl std::error::Error for Unlike {}

/// The error for bytes that aren't an HTTP answer, for `why`.
pub(super) fn unlike(why: &'static str) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, Unlike(why))
}

/// Whether `error` is HTTP's own word that what came isn't an answer,
/// rather than the bytes failing to come or to open.
pub fn is_unlike(error: &io::Error) -> bool {
    error
        .get_ref()
        .is_some_and(<dyn std::error::Error + Send + Sync>::is::<Unlike>)
}

/// The response `held` makes up, none while it's still short.
fn parsed(held: &[u8]) -> io::Result<Option<Response>> {
    let Some(end) = held.windows(4).position(|four| four == b"\r\n\r\n") else {
        return Ok(None);
    };
    let header = std::str::from_utf8(&held[..end]).map_err(|_| unlike("its head isn't text"))?;
    let mut lines = header.split("\r\n");
    // An HTTP answer opens with HTTP's version, then a status of three
    // ASCII digits, the first of them not 0: a longer or shorter number,
    // a sign or a leading 0 is no status, and another protocol's line is
    // no HTTP, nor is a version without a number or a line opening
    // blank. The words may be spaced by more than one space or tab, but
    // no other blank, since a lone CR or LF would end the line.
    let status = lines
        .next()
        .and_then(|line| line.strip_prefix("HTTP/"))
        .filter(|version| version.as_bytes().first().is_some_and(u8::is_ascii_digit))
        .and_then(|version| {
            version
                .split([' ', '\t'])
                .filter(|word| !word.is_empty())
                .nth(1)
        })
        .filter(|code| {
            code.len() == 3
                && code.bytes().all(|digit| digit.is_ascii_digit())
                && !code.starts_with('0')
        })
        .and_then(|code| code.parse().ok())
        .ok_or_else(|| unlike("it doesn't start with an HTTP status"))?;
    let mut length = None;
    let mut chunked = false;
    for line in lines {
        let Some((name, value)) = line.split_once(':') else {
            continue;
        };
        let value = value.trim();
        if name.eq_ignore_ascii_case("content-length") {
            length = Some(
                value
                    .parse()
                    .map_err(|_| unlike("its length isn't a number"))?,
            );
        } else if name.eq_ignore_ascii_case("transfer-encoding") {
            chunked = value.eq_ignore_ascii_case("chunked");
        }
    }
    let rest = &held[end + 4..];
    if chunked {
        return Ok(chunks(rest)?.map(|body| Response { status, body }));
    }
    let length: usize = length.unwrap_or(0);
    if length > MOST {
        return Err(unlike("its answer says it runs past a megabyte"));
    }
    Ok((rest.len() >= length).then(|| Response {
        status,
        body: rest[..length].to_vec(),
    }))
}

/// A chunked body's chunks joined, none until its last chunk and the
/// line ending the body are in, so nothing of it is left to be read as
/// the start of the next answer. HAP sends no trailers.
fn chunks(mut rest: &[u8]) -> io::Result<Option<Vec<u8>>> {
    let mut body = Vec::new();
    loop {
        let Some(end) = rest.windows(2).position(|two| two == b"\r\n") else {
            return Ok(None);
        };
        let size = std::str::from_utf8(&rest[..end])
            .ok()
            .and_then(|line| usize::from_str_radix(line.split(';').next()?.trim(), 16).ok())
            .ok_or_else(|| unlike("a chunk's size isn't hex"))?;
        let start = end + 2;
        if size == 0 {
            return Ok((rest.len() >= start + 2).then_some(body));
        }
        if size > MOST {
            return Err(unlike("a chunk says it runs past a megabyte"));
        }
        // Both sums are under a few megabytes, by the cap above and by
        // what's held, so neither can wrap.
        let stop = start + size;
        if rest.len() < stop + 2 {
            return Ok(None);
        }
        body.extend_from_slice(&rest[start..stop]);
        rest = &rest[stop + 2..];
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The response `pieces` make up, handed one at a time.
    fn heard(pieces: &[&[u8]]) -> io::Result<Response> {
        let mut pieces = pieces.iter().map(|piece| piece.to_vec());
        response(|| Ok(pieces.next().unwrap_or_default()), WHOLE)
    }

    #[test]
    fn a_request_says_its_length_and_kind() {
        let bytes = request(
            "POST",
            "/pair-verify",
            Some("application/pairing+tlv8"),
            &[6, 1, 1],
        );
        assert_eq!(
            bytes,
            b"POST /pair-verify HTTP/1.1\r\nHost: net\r\nContent-Type: application/pairing+tlv8\r\n\
              Content-Length: 3\r\n\r\n\x06\x01\x01",
            "the head, then the body"
        );
        assert_eq!(
            request("GET", "/accessories", None, &[]),
            b"GET /accessories HTTP/1.1\r\nHost: net\r\n\r\n",
            "a GET with no body says no length"
        );
    }

    #[test]
    fn a_response_is_read_across_pieces_by_its_length() {
        let response = heard(&[
            b"HTTP/1.1 200 OK\r\nContent-Le",
            b"ngth: 4\r\n\r\nab",
            b"cd",
        ]);
        assert_eq!(
            response.expect("whole"),
            Response {
                status: 200,
                body: b"abcd".to_vec()
            },
            "the body is the four bytes its length said"
        );
    }

    #[test]
    fn a_chunked_response_is_joined() {
        let response = heard(&[
            b"HTTP/1.1 207 Multi-Status\r\nTransfer-Encoding: chunked\r\n\r\n3\r\nabc\r\n",
            b"2\r\nde\r\n0\r\n\r\n",
        ]);
        assert_eq!(
            response.expect("whole"),
            Response {
                status: 207,
                body: b"abcde".to_vec()
            },
            "the chunks join"
        );
    }

    #[test]
    fn a_response_with_no_body_is_whole_at_its_head() {
        let response = heard(&[b"HTTP/1.1 204 No Content\r\n\r\n"]);
        assert_eq!(
            response.expect("whole"),
            Response {
                status: 204,
                body: Vec::new()
            },
            "no length is no body"
        );
    }

    #[test]
    fn an_answer_cut_short_is_an_error() {
        let error =
            heard(&[b"HTTP/1.1 200 OK\r\nContent-Length: 9\r\n\r\nabc"]).expect_err("short");
        assert_eq!(
            error.kind(),
            io::ErrorKind::UnexpectedEof,
            "it ended early: {error}"
        );
    }

    #[test]
    fn a_chunked_body_isnt_whole_before_its_last_line_ends() {
        let mut pieces = [
            b"HTTP/1.1 200 OK\r\nTransfer-Encoding: chunked\r\n\r\n1\r\na\r\n0\r\n".to_vec(),
            b"\r\n".to_vec(),
        ]
        .into_iter();
        let mut asked = 0;
        let response = response(
            || {
                asked += 1;
                Ok(pieces.next().unwrap_or_default())
            },
            WHOLE,
        );
        assert_eq!(response.expect("whole").body, b"a");
        assert!(asked == 2, "it was called whole before its closing line");
    }

    #[test]
    fn a_status_line_is_read_by_its_words_whatever_its_version_or_spacing() {
        let lines: [(&[u8], u16); 4] = [
            (b"HTTP/1.0 200 OK\r\n\r\n", 200),
            (b"HTTP/1.1 204\r\n\r\n", 204),
            (b"HTTP/1.1  470  Odd\r\n\r\n", 470),
            (b"HTTP/1.1\t100 Continue\r\n\r\n", 100),
        ];
        for (line, status) in lines {
            let shown = String::from_utf8_lossy(line).into_owned();
            assert_eq!(
                heard(&[line]).map(|answer| answer.status).ok(),
                Some(status),
                "{shown:?} misread"
            );
        }
    }

    #[test]
    fn only_http_s_own_word_that_an_answer_isnt_one_is_said_so() {
        let error = heard(&[b"SSH-2.0-OpenSSH\r\n\r\n"]).expect_err("not HTTP");
        assert!(is_unlike(&error), "HTTP's refusal isn't its own: {error}");
        // A frame the session refused carries the same kind, but isn't
        // HTTP's word.
        let refused = io::Error::new(io::ErrorKind::InvalidData, "a frame didn't open");
        assert!(
            !is_unlike(&refused),
            "a refused frame is said as HTTP's word"
        );
    }

    #[test]
    fn a_chunk_too_big_to_be_an_answer_is_refused() {
        let error = heard(&[
            b"HTTP/1.1 200 OK\r\nTransfer-Encoding: chunked\r\n\r\nffffffffffffffff\r\nab",
        ])
        .expect_err("too big");
        assert_eq!(error.kind(), io::ErrorKind::InvalidData, "{error}");
    }

    #[test]
    fn a_length_too_big_to_be_an_answer_is_refused() {
        let error = heard(&[b"HTTP/1.1 200 OK\r\nContent-Length: 99999999999\r\n\r\nab"])
            .expect_err("too big");
        assert_eq!(error.kind(), io::ErrorKind::InvalidData, "{error}");
    }

    #[test]
    fn an_answer_past_a_megabyte_is_refused() {
        let mut first = true;
        let error = response(
            || {
                let piece = if first {
                    b"HTTP/1.1 200 OK\r\nContent-Length: 10\r\n".to_vec()
                } else {
                    vec![b'x'; 64 * 1024]
                };
                first = false;
                Ok(piece)
            },
            WHOLE,
        )
        .expect_err("too much");
        assert_eq!(error.kind(), io::ErrorKind::InvalidData, "{error}");
    }

    #[test]
    fn an_answer_trickling_past_its_deadline_is_refused() {
        let error = response(|| Ok(b"x".to_vec()), Duration::ZERO).expect_err("slow");
        assert_eq!(error.kind(), io::ErrorKind::TimedOut, "{error}");
    }

    #[test]
    fn what_isnt_http_is_refused() {
        let error = heard(&[b"SSH-2.0-OpenSSH\r\n\r\n"]).expect_err("not http");
        assert_eq!(
            error.kind(),
            io::ErrorKind::InvalidData,
            "not HTTP: {error}"
        );
    }
}
