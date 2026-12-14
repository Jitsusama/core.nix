//! The acting name (../serve.rs runs these): it serves only what Nix
//! built, a mount and each feed, and never a document or the home, which
//! it sends to the same path on the first plain name; and every answer on
//! it forbids its framing, which no answer on a plain name says.

use super::{Served, asked, header, opened, served};

/// The acting name the server is given.
pub const LIVE: &str = "live.localhost";

/// What every answer on the acting name says of framing.
const UNFRAMED: &str = "frame-ancestors 'none'";

/// The server as a request names it by the acting name.
fn live(served: &Served) -> String {
    format!("{LIVE}:{}", served.port)
}

/// The origin of a page the acting name served.
pub fn live_origin(served: &Served) -> String {
    format!("http://{}", live(served))
}

/// What an answer's `headers` say of framing.
fn framing(headers: &str) -> Option<&str> {
    header(headers, "content-security-policy")
}

#[test]
fn the_acting_name_serves_what_nix_built_and_forbids_its_framing() {
    let served = served("built");
    let host = live(&served);
    let (status, headers, body) = asked(served.port, &host, "GET /kit/theme.css", "");
    assert_eq!(
        (status.as_str(), body.as_str()),
        ("HTTP/1.1 200 OK", ":root {}"),
        "a mount's file wasn't served on the acting name"
    );
    assert_eq!(framing(&headers), Some(UNFRAMED), "a mount's file");
    let tag = header(&headers, "etag").expect("a file is sent with its tag");
    let held = format!("If-None-Match: {tag}\r\n");
    for (ask, extra, owed) in [
        ("HEAD /kit/theme.css", "", "HTTP/1.1 200 OK"),
        (
            "GET /kit/theme.css",
            held.as_str(),
            "HTTP/1.1 304 Not Modified",
        ),
        ("GET /kit", "", "HTTP/1.1 301 Moved Permanently"),
        ("GET /kit/nothing.css", "", "HTTP/1.1 404 Not Found"),
        ("GET /kit/.hidden", "", "HTTP/1.1 403 Forbidden"),
        ("POST /kit/theme.css", "", "HTTP/1.1 405 Method Not Allowed"),
    ] {
        let (status, headers, _) = asked(served.port, &host, ask, extra);
        assert_eq!(status, owed, "{ask} on the acting name");
        assert_eq!(
            framing(&headers),
            Some(UNFRAMED),
            "{ask} was answered on the acting name with its framing unsaid"
        );
    }
    let (_, headers, _) = asked(served.port, &host, "GET /kit", "");
    assert_eq!(
        header(&headers, "location"),
        Some("/kit/"),
        "a mount named without its slash left the acting name"
    );
    let (_, headers, _) = asked(served.port, &host, "GET //kit", "");
    assert_eq!(
        header(&headers, "location"),
        Some("/kit/"),
        "a mount asked with two slashes was sent to another host"
    );
    // The same asked of a plain name is answered as it always was, with
    // nothing said of framing, a document among them.
    let plain = format!("localhost:{}", served.port);
    for (ask, owed) in [
        ("GET /kit/theme.css", "HTTP/1.1 200 OK"),
        ("GET /mycelium/", "HTTP/1.1 200 OK"),
        ("GET /kit", "HTTP/1.1 301 Moved Permanently"),
        ("GET /kit/nothing.css", "HTTP/1.1 404 Not Found"),
        ("POST /kit/theme.css", "HTTP/1.1 405 Method Not Allowed"),
    ] {
        let (status, headers, _) = asked(served.port, &plain, ask, "");
        assert_eq!(status, owed, "{ask} on a plain name");
        assert_eq!(framing(&headers), None, "{ask} on a plain name");
    }
}

#[test]
fn the_acting_name_never_serves_a_document_or_the_home() {
    let served = served("unserved");
    let home = served.folder.join("sites/index.html");
    std::fs::write(home, "<h1>home</h1>").expect("the home");
    for path in [
        "/",
        "/index.html",
        "/mycelium/",
        "/mycelium/index.html",
        "/mycelium",
        "/mycelium/?cell=SKIFF7",
        "/nothing",
        "/feed/node",
    ] {
        for method in ["GET", "HEAD"] {
            let ask = format!("{method} {path}");
            let (status, headers, body) = asked(served.port, &live(&served), &ask, "");
            let to = format!("http://localhost:{}{path}", served.port);
            assert_eq!(
                (status.as_str(), header(&headers, "location"), body.as_str()),
                ("HTTP/1.1 307 Temporary Redirect", Some(to.as_str()), ""),
                "{ask} on the acting name wasn't sent to the first plain name"
            );
            assert_eq!(framing(&headers), Some(UNFRAMED), "{ask}, sent on");
        }
    }
    let (status, _, _) = asked(served.port, &live(&served), "POST /mycelium/", "");
    assert_eq!(status, "HTTP/1.1 405 Method Not Allowed");
}

#[test]
fn a_feed_opens_on_the_acting_name_to_the_servers_pages_alone() {
    let served = served("live-feed");
    let plain = format!("http://localhost:{}", served.port);
    for origin in [live_origin(&served), plain.clone()] {
        let headers = opened(served.port, LIVE, "node", &origin).map(|(_, headers)| headers);
        assert_eq!(
            headers.as_deref().map(framing),
            Ok(Some(UNFRAMED)),
            "a feed on the acting name wasn't opened to {origin}, its framing forbidden"
        );
    }
    let headers = opened(served.port, "localhost", "node", &plain).map(|(_, headers)| headers);
    assert_eq!(
        headers.as_deref().map(framing),
        Ok(None),
        "a feed on a plain name wasn't opened as it always was"
    );
    let stranger = opened(served.port, LIVE, "node", "http://evil.example").map(|_| ());
    let refused = stranger.err().unwrap_or_default();
    assert!(refused.contains("403"), "a stranger's page: {refused:?}");
    let upgrade = "Upgrade: websocket\r\n";
    let (status, headers, _) = asked(served.port, &live(&served), "GET /feed/nobody", upgrade);
    assert_eq!(status, "HTTP/1.1 404 Not Found", "a feed nothing names");
    assert_eq!(framing(&headers), Some(UNFRAMED), "a feed nothing names");
}
