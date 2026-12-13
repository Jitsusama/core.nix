//! The HTTP/1.1 a `HomeKit` accessory speaks, both in the clear while
//! pairing and inside the encrypted session after: a request written
//! whole, and a response read from whatever bytes arrive next until its
//! body is in, by its length or its chunks.

use std::fmt::Write as _;
use std::io;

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
/// is whole; an end of the bytes before then is an error.
pub fn response(mut more: impl FnMut() -> io::Result<Vec<u8>>) -> io::Result<Response> {
    let mut held = Vec::new();
    loop {
        if let Some(whole) = parsed(&held)? {
            return Ok(whole);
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

fn unlike(why: &str) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, why.to_owned())
}

/// The response `held` makes up, none while it's still short.
fn parsed(held: &[u8]) -> io::Result<Option<Response>> {
    let Some(end) = held.windows(4).position(|four| four == b"\r\n\r\n") else {
        return Ok(None);
    };
    let header = std::str::from_utf8(&held[..end]).map_err(|_| unlike("its head isn't text"))?;
    let mut lines = header.split("\r\n");
    let status = lines
        .next()
        .and_then(|line| line.split(' ').nth(1))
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
    Ok((rest.len() >= length).then(|| Response {
        status,
        body: rest[..length].to_vec(),
    }))
}

/// A chunked body's chunks joined, none until its last chunk is in.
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
            return Ok(Some(body));
        }
        if rest.len() < start + size + 2 {
            return Ok(None);
        }
        body.extend_from_slice(&rest[start..start + size]);
        rest = &rest[start + size + 2..];
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The response `pieces` make up, handed one at a time.
    fn heard(pieces: &[&[u8]]) -> io::Result<Response> {
        let mut pieces = pieces.iter().map(|piece| piece.to_vec());
        response(|| Ok(pieces.next().unwrap_or_default()))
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
    fn what_isnt_http_is_refused() {
        let error = heard(&[b"SSH-2.0-OpenSSH\r\n\r\n"]).expect_err("not http");
        assert_eq!(
            error.kind(),
            io::ErrorKind::InvalidData,
            "not HTTP: {error}"
        );
    }
}
