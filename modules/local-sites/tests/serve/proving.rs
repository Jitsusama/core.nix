//! A browser proven as the person's (../serve.rs runs these): where the
//! server is told to keep a word, a page the acting name served acts
//! only in a browser that says the word in its cookie. One that doesn't
//! is told no act and the link that proves it; the prover lays a ticket
//! and opens it, the ticket sets the cookie once, and the word is kept
//! only in a folder of the account's alone.

use std::net::TcpStream;
use std::os::unix::fs::{DirBuilderExt, PermissionsExt};
use std::path::Path;
use std::process::Command;

use serde_json::json;
use tungstenite::WebSocket;

use super::acting::{LIVE, live_origin};
use super::acts::{TAKEN, act, hello, live_page};
use super::stand_in::MACHINE;
use super::{Served, asked, header, own_page, sent, serving, told};

/// Where in its folder a server is told to keep its word.
pub const WORD: &str = "word";

/// The program in its folder a prover opens an address with: it keeps
/// the address it was given in `OPENED` beside it, as a browser would
/// go there.
pub const OPENER: &str = "opener";
const OPENED: &str = "opened.txt";

/// What a page in a browser not proven is refused in.
const UNPROVEN: &str = "this browser isn't proven as the person's, so it asks no act here: \
     open the map again, which proves it";

/// A server that keeps a word, in a folder as the harness leaves one.
fn proving(name: &str) -> Served {
    serving(name, |folder| {
        let word = std::fs::DirBuilder::new()
            .mode(0o700)
            .create(folder.join(WORD));
        word.expect("the word's folder");
        let opener = folder.join(OPENER);
        let keeps = format!(
            "#!/bin/sh\nprintf '%s' \"$1\" > '{}'\n",
            folder.join(OPENED).display()
        );
        std::fs::write(&opener, keeps).expect("the opener");
        let runs = std::fs::Permissions::from_mode(0o755);
        std::fs::set_permissions(&opener, runs).expect("an opener that runs");
    })
}

/// Runs the prover for `served` as the desktop does, and gives the path
/// it opened on the acting name.
fn proved(served: &Served) -> String {
    let ended = Command::new(env!("CARGO_BIN_EXE_local-sites"))
        .arg("--config")
        .arg(served.folder.join("config.json"))
        .args(["prove", "sites-prove:"])
        .status()
        .expect("the prover runs");
    assert!(ended.success(), "the prover ended {ended}");
    let opened = std::fs::read_to_string(served.folder.join(OPENED)).expect("what it opened");
    let origin = live_origin(served);
    let path = opened.strip_prefix(&origin).map(str::to_owned);
    path.unwrap_or_else(|| panic!("the prover opened {opened}, which isn't on {origin}"))
}

/// What a GET of `path` on the acting name is answered, a browser's
/// `cookie` sent with it: its status line and its header lines.
fn got(served: &Served, path: &str, cookie: &str) -> (String, String) {
    let host = format!("{LIVE}:{}", served.port);
    let extra = format!("Cookie: {cookie}\r\n");
    let (status, headers, _) = asked(served.port, &host, &format!("GET {path}"), &extra);
    (status, headers)
}

/// The cookies a browser keeps once `path`, a ticket's, has proven it:
/// the word's, kept 400 days, and the ticket's, kept a minute for an
/// unlock to spend, each as its pair.
fn cookie(served: &Served, path: &str) -> (String, String) {
    let (status, headers) = got(served, path, "theme=dark");
    assert_eq!(status, "HTTP/1.1 200 OK", "a fresh ticket proved nothing");
    let set = header(&headers, "set-cookie").expect("a proven browser is given a cookie");
    for part in ["Max-Age=34560000", "Path=/", "HttpOnly", "SameSite=Strict"] {
        assert!(set.contains(part), "the cookie doesn't say {part}: {set}");
    }
    let fresh = headers
        .lines()
        .filter_map(|line| line.split_once(':'))
        .find_map(|(key, value)| {
            let value = value.trim();
            (key.eq_ignore_ascii_case("set-cookie") && value.starts_with("proven-freshly="))
                .then_some(value)
        });
    let fresh = fresh.expect("a browser just proven isn't told so for an unlock");
    for part in ["Max-Age=60", "Path=/", "HttpOnly", "SameSite=Strict"] {
        assert!(
            fresh.contains(part),
            "the fresh cookie doesn't say {part}: {fresh}"
        );
    }
    let pair = |set: &str| set.split(';').next().expect("the cookie's pair").to_owned();
    (pair(set), pair(fresh))
}

/// A server that keeps a word and a page of `feed` the acting name
/// served, in a browser proven as the person's.
pub fn proven(name: &str, feed: &str) -> (Served, WebSocket<TcpStream>) {
    let served = proving(name);
    let (word, fresh) = cookie(&served, &proved(&served));
    let page = page_with(&served, feed, &format!("{word}; {fresh}"));
    (served, page)
}

/// A server that keeps a word and a page of `feed` the acting name
/// served, in a browser that holds the word's cookie alone: one proven
/// more than a minute ago, or one handed the word's cookie copied.
pub fn proven_long_ago(name: &str, feed: &str) -> (Served, WebSocket<TcpStream>) {
    let served = proving(name);
    let (word, _) = cookie(&served, &proved(&served));
    let page = page_with(&served, feed, &word);
    (served, page)
}

/// A page the acting name served, in a browser that sends `cookie`.
fn page_with(served: &Served, feed: &str, cookie: &str) -> WebSocket<TcpStream> {
    let headers = [
        ("origin", live_origin(served)),
        ("cookie", cookie.to_owned()),
    ];
    let headers = headers
        .each_ref()
        .map(|(name, value)| (*name, value.as_str()));
    let (page, _) = sent(served.port, LIVE, feed, &headers).expect("its own page is admitted");
    page
}

#[test]
fn a_page_in_a_browser_not_proven_is_told_no_act_and_the_link_that_proves_it() {
    let served = proving("unproven");
    let said = hello(&mut live_page(&served, "acts"));
    assert_eq!(
        said["acts"],
        json!([]),
        "an act is offered an unproven browser"
    );
    assert_eq!(
        said["prove"], "sites-prove:",
        "it isn't told how it is proven"
    );
    assert_eq!(said.get("acting"), None, "it is sent to the name it is on");
    let guessed = format!("proven={}", "0".repeat(64));
    let said = hello(&mut page_with(&served, "acts", &guessed));
    assert_eq!(said["acts"], json!([]), "a guessed word proved a browser");
    // A feed that takes no act has nothing a browser need be proven for.
    let said = hello(&mut live_page(&served, "node"));
    assert_eq!(
        said.get("prove"),
        None,
        "a feed of no acts asks for a proving"
    );
}

#[test]
fn an_act_from_a_browser_not_proven_is_refused_and_kept() {
    let served = proving("refused");
    let mut page = live_page(&served, "acts");
    act(&mut page, 1, "pause", "skiff7");
    assert_eq!(
        told(&mut page),
        json!({"id": 1, "error": {"code": "refused", "message": UNPROVEN}})
    );
    let kept = served.kept();
    let line = kept.first().expect("a line is kept of the act refused");
    assert!(line.ends_with(&format!("refused: {UNPROVEN}")), "{line}");
}

#[test]
fn the_prover_opens_a_ticket_that_proves_a_browser_once() {
    let served = proving("proved");
    let path = proved(&served);
    let (cookie, _) = cookie(&served, &path);
    let (again, headers) = got(&served, &path, "theme=dark");
    assert_eq!(again, "HTTP/1.1 403 Forbidden", "a ticket proved twice");
    assert_eq!(
        header(&headers, "set-cookie"),
        None,
        "a spent ticket gave a cookie"
    );
    let mut page = page_with(&served, "acts", &format!("theme=dark; {cookie}"));
    let said = hello(&mut page);
    assert_eq!(
        said["acts"],
        json!(TAKEN),
        "a proven browser is offered no act"
    );
    assert_eq!(
        said.get("prove"),
        None,
        "a proven browser is told to prove itself"
    );
    act(&mut page, 2, "pause", "skiff7");
    assert_eq!(
        told(&mut page),
        json!({"id": 2, "acted": {"act": "pause", "address": "SKIFF7", "machine": MACHINE}})
    );
}

#[test]
fn a_ticket_nobody_laid_proves_nothing() {
    let served = proving("unlaid");
    let stale = "0".repeat(64);
    for ticket in ["", "guess", "../word", "word", stale.as_str()] {
        let (status, headers) = got(&served, &format!("/proven?ticket={ticket}"), "theme=dark");
        assert_eq!(status, "HTTP/1.1 403 Forbidden", "the ticket {ticket:?}");
        assert_eq!(
            header(&headers, "set-cookie"),
            None,
            "the ticket {ticket:?}"
        );
    }
    let (bare, _) = got(&served, "/proven", "theme=dark");
    assert_eq!(bare, "HTTP/1.1 403 Forbidden", "no ticket proved a browser");
}

#[test]
fn a_browser_is_proven_on_the_acting_name_alone() {
    let served = proving("named");
    let path = proved(&served);
    let host = format!("localhost:{}", served.port);
    let (status, headers, _) = asked(served.port, &host, &format!("GET {path}"), "");
    assert_eq!(
        status, "HTTP/1.1 404 Not Found",
        "a plain name took a ticket"
    );
    assert_eq!(
        header(&headers, "set-cookie"),
        None,
        "a plain name gave the word"
    );
    // The ticket stands untaken, and its cookie proves no page a plain
    // name served: that page is sent where it may act, as before.
    let (cookie, _) = cookie(&served, &path);
    let origin = format!("http://localhost:{}", served.port);
    let headers = [("origin", origin.as_str()), ("cookie", cookie.as_str())];
    let (mut plain, _) = sent(served.port, "localhost", "acts", &headers).expect("its own page");
    let said = hello(&mut plain);
    assert_eq!(
        said["acts"],
        json!([]),
        "a page on a plain name is offered an act"
    );
    assert_eq!(
        said["acting"],
        live_origin(&served),
        "it isn't told where it may act"
    );
    assert_eq!(
        said.get("prove"),
        None,
        "it is told to prove a browser that is proven"
    );
}

#[test]
fn a_server_told_to_keep_no_word_proves_no_browser_and_asks_for_none() {
    let served = super::served("wordless");
    let (status, _) = got(&served, "/proven", "theme=dark");
    assert_eq!(
        status, "HTTP/1.1 404 Not Found",
        "it answers a proving it can't make"
    );
    let said = hello(&mut own_page(&served, "acts"));
    assert_eq!(
        said.get("prove"),
        None,
        "it asks for a proving it can't make"
    );
}

#[test]
fn the_launchers_daemons_feed_is_read_by_none_but_a_page_that_may_act() {
    let (served, mut proven) = proven("talks-read", "agents");
    assert_eq!(
        hello(&mut proven)["kinds"],
        json!(["session"]),
        "a page that may act wasn't told the kind the launcher's daemon's feed names"
    );
    let unproven = live_page(&served, "agents");
    let plain = super::own_page(&served, "agents");
    let unproving = super::served("talks-unread");
    let unasked = live_page(&unproving, "agents");
    let barred = [
        (
            unproven,
            "a page of the acting name in a browser not proven",
        ),
        (
            plain,
            "a page of a plain name, where a session's document is served",
        ),
        (unasked, "a page of a server that proves no browser"),
    ];
    for (mut page, which) in barred {
        assert_eq!(
            hello(&mut page)["kinds"],
            json!([]),
            "{which} was told a kind of the launcher's daemon's feed"
        );
        super::ask(
            &mut page,
            &json!({"id": 2, "ask": "watch", "kind": "session"}),
        );
        assert_eq!(
            super::told(&mut page)["error"]["message"],
            json!("this feed shows no session"),
            "{which} read what he said to a session"
        );
    }
}

#[test]
fn a_server_that_keeps_no_word_takes_no_act_that_speaks_as_the_person() {
    let served = super::served("unspoken");
    let mut page = live_page(&served, "acts");
    let spoken = [
        ("talk", json!({"text": "hello"})),
        ("answer", json!({"want": "question@t", "value": "yes"})),
    ];
    for (id, (name, says)) in (1..).zip(spoken) {
        let mut asked = json!({"id": id, "ask": "act", "act": name, "address": "SKIFF7"});
        for (field, value) in says.as_object().into_iter().flatten() {
            asked[field.as_str()] = value.clone();
        }
        super::ask(&mut page, &asked);
        let refused = format!("this feed takes no {name}");
        assert_eq!(
            super::told(&mut page),
            json!({"id": id, "error": {"code": "refused", "message": refused}}),
            "{name} from a page whose browser nothing proves"
        );
    }
    assert_eq!(
        served.stand_in.steers(),
        [json!(null); 0],
        "words said as the person reached the node with no browser proven"
    );
}

/// What stands at the word's place in `folder` and is no folder of the
/// account's alone, which `laid` lays there.
fn untrusted(name: &str, laid: fn(&Path), says: &str) {
    let served = serving(name, |folder| laid(&folder.join(WORD)));
    let mut page = live_page(&served, "acts");
    let said = hello(&mut page);
    assert_eq!(
        said["acts"],
        json!([]),
        "an act is offered with no word kept"
    );
    assert_eq!(
        said.get("prove"),
        None,
        "a proving is offered that can't be made"
    );
    act(&mut page, 2, "pause", "skiff7");
    assert_eq!(told(&mut page)["error"]["message"], UNPROVEN);
    let journal = std::fs::read_to_string(served.folder.join(super::SAID)).expect("its journal");
    assert!(
        journal.contains(says),
        "the journal doesn't say why: {journal}"
    );
    let (status, _) = got(&served, "/proven", "theme=dark");
    assert_eq!(
        status, "HTTP/1.1 404 Not Found",
        "it answers a proving it can't make"
    );
}

#[test]
fn a_word_is_kept_in_nothing_but_a_folder_of_the_accounts_alone() {
    untrusted(
        "a-file",
        |word| std::fs::write(word, "").expect("a file"),
        "isn't a folder",
    );
    let linked = |word: &Path| {
        let aside = word.with_file_name("aside");
        std::fs::DirBuilder::new()
            .mode(0o700)
            .create(&aside)
            .expect("a folder aside");
        std::os::unix::fs::symlink(aside, word).expect("a link");
    };
    untrusted("a-link", linked, "isn't a folder");
    let open = |word: &Path| {
        std::fs::DirBuilder::new()
            .mode(0o755)
            .create(word)
            .expect("an open folder");
    };
    untrusted("open", open, "open to other accounts");
}
