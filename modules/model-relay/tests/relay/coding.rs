//! The relay's coding of plain bodies: a lend's plain JSON body goes
//! coded and reads back whole, a coded body reset and sent again is
//! counted each time it went, a body refused coded goes again plain and
//! coding rests, one pi coded goes as it came, a relay told not to code
//! sends each body as it came and is told back while it serves, a
//! hand-over keeps what the relay was told and passes on what it hears
//! while it drains, and a lent body that goes alone goes plain.
//!
//! Its own file because coding changed apart from the rest of the relay,
//! and every change to it touched the one file every relay test lived in.

use std::path::Path;
use std::process::Command;
use std::time::Duration;

use bytes::Bytes;
use http_body_util::Full;
use hyper::{Request, StatusCode};

use super::{
    DRIPS_EVERY, LISTENS_WITHIN, Origin, Relay, SAYS_WITHIN, as_cadence_counts, ask, hand_over,
    origin, pi_asks, request, said_of,
};

/// A plain JSON body of `size` bytes, as a lend's, which codes well.
fn a_plain_body(size: usize) -> &'static [u8] {
    let turn = b"{\"role\":\"user\",\"content\":\"read the file and say what it does\"},";
    let mut body = b"{\"messages\":[".to_vec();
    while body.len() + turn.len() < size {
        body.extend_from_slice(turn);
    }
    body.extend_from_slice(b"{}]}");
    Box::leak(body.into_boxed_slice())
}

/// `body` asked of `path` as JSON, as a lender asks.
fn json(host: &str, path: &str, body: &'static [u8]) -> Request<Full<Bytes>> {
    let mut asked = request(host, path, body);
    asked
        .headers_mut()
        .insert("content-type", "application/json".parse().expect("a value"));
    asked
}

#[tokio::test(flavor = "current_thread")]
async fn the_lends_plain_body_goes_coded_and_reads_back_whole() {
    let origin = origin().await;
    let host = origin.address.to_string();
    let (mut relay, lend) = Relay::start_lending(&format!("https://{host}"), &origin.roots, 1, &[]);
    let plain = a_plain_body(64 * 1024);

    let got = ask(&lend, json(&host, "/echo", plain)).await;
    // Stopped with nothing in hand, it says its last counts as it leaves.
    relay.stop();
    let left = relay.left_within(LISTENS_WITHIN);

    assert_eq!(
        got.status,
        StatusCode::CREATED,
        "the lend's coded request wasn't answered"
    );
    let handed = origin.handed.lock().expect("the record").clone();
    assert_eq!(handed.len(), 1, "the lend's request didn't go once");
    let one = &handed[0];
    let value = |name: &str| {
        one.headers
            .iter()
            .find(|(named, _)| named == name)
            .map(|(_, value)| value.clone())
    };
    assert_eq!(
        value("content-encoding").as_deref(),
        Some(&b"zstd"[..]),
        "the lend's plain body didn't go coded"
    );
    assert!(
        one.body.len() * 3 < plain.len(),
        "a body that codes well went at {} of its {} bytes",
        one.body.len(),
        plain.len()
    );
    assert_eq!(
        zstd::bulk::decompress(&one.body, plain.len()).expect("a zstd body"),
        plain,
        "the coded body doesn't read back as the lend's"
    );
    assert!(
        left.is_some_and(|status| status.success()),
        "the relay didn't leave once stopped with nothing in hand: {left:?}"
    );
    let said = relay.said();
    assert!(
        said.contains(&format!(
            "1 plain bodies sent coded, {} bytes that went as {}; 0 of them refused coded and \
             sent plain too",
            plain.len(),
            one.body.len()
        )),
        "the coding line didn't count the body that went coded: {said}"
    );
}

#[tokio::test(flavor = "current_thread")]
async fn a_coded_body_reset_and_sent_again_counts_each_time_it_went() {
    let origin = origin().await;
    let host = origin.address.to_string();
    let (mut relay, lend) = Relay::start_lending(&format!("https://{host}"), &origin.roots, 1, &[]);
    let plain = a_plain_body(4 * 1024);

    let got = ask(&lend, json(&host, "/reset-but-on-the-second", plain)).await;
    relay.stop();
    let left = relay.left_within(LISTENS_WITHIN);

    assert_eq!(
        got.status,
        StatusCode::CREATED,
        "the coded body reset once wasn't answered on its second connection"
    );
    let handed = origin.handed.lock().expect("the record").clone();
    assert_eq!(handed.len(), 2, "the coded body didn't go twice");
    assert!(
        left.is_some_and(|status| status.success()),
        "the relay didn't leave once stopped with nothing in hand: {left:?}"
    );
    let said = relay.said();
    assert!(
        said.contains(&format!(
            "1 plain bodies sent coded, {} bytes that went as {};",
            plain.len(),
            handed[0].body.len() + handed[1].body.len()
        )),
        "the coding line didn't count both times the body went: {said}"
    );
}

#[tokio::test(flavor = "current_thread")]
async fn a_body_refused_plain_too_leaves_coding_on() {
    let origin = origin().await;
    let host = origin.address.to_string();
    let (mut relay, lend) = Relay::start_lending(&format!("https://{host}"), &origin.roots, 1, &[]);
    let plain = a_plain_body(4 * 1024);

    let refused = ask(&lend, json(&host, "/no-media", plain)).await;
    let next = ask(&lend, json(&host, "/echo", plain)).await;
    relay.stop();
    let left = relay.left_within(LISTENS_WITHIN);

    assert_eq!(
        (refused.status, next.status),
        (StatusCode::UNSUPPORTED_MEDIA_TYPE, StatusCode::CREATED),
        "a refusal of the media itself didn't come back, or the next body wasn't answered"
    );
    let handed = origin.handed.lock().expect("the record").clone();
    let codings: Vec<bool> = handed
        .iter()
        .map(|one| {
            one.headers
                .iter()
                .any(|(name, _)| name == "content-encoding")
        })
        .collect();
    assert_eq!(
        codings,
        [true, false, true],
        "a refusal of the media, coded and plain, rested coding for the next body"
    );
    assert!(
        left.is_some_and(|status| status.success()),
        "the relay didn't leave once stopped with nothing in hand: {left:?}"
    );
    let said = relay.said();
    assert!(
        said.contains(
            "the origin refused /no-media plain too, so its refusal coded rests no coding"
        ),
        "a refusal plain too wasn't said as leaving coding on: {said}"
    );
    assert!(
        said.contains(&format!(
            "2 plain bodies sent coded, {} bytes that went as {}; 1 of them refused coded and \
             sent plain too",
            2 * plain.len(),
            handed[0].body.len() + handed[1].body.len() + handed[2].body.len()
        )),
        "the coding line didn't count the refused body's plain resend: {said}"
    );
}

#[tokio::test(flavor = "current_thread")]
async fn a_refused_body_whose_plain_resend_fails_is_counted_and_coding_rests() {
    let origin = origin().await;
    let host = origin.address.to_string();
    let (mut relay, lend) = Relay::start_lending(&format!("https://{host}"), &origin.roots, 1, &[]);
    let plain = a_plain_body(4 * 1024);

    let failed = ask(&lend, json(&host, "/refused-then-calm-down", plain)).await;
    let next = ask(&lend, json(&host, "/echo", plain)).await;
    relay.stop();
    let left = relay.left_within(LISTENS_WITHIN);

    assert_eq!(
        (failed.status, next.status),
        (StatusCode::BAD_GATEWAY, StatusCode::CREATED),
        "the plain resend told to calm down wasn't answered 502, or the next body wasn't carried"
    );
    let handed = origin.handed.lock().expect("the record").clone();
    let codings: Vec<bool> = handed
        .iter()
        .map(|one| {
            one.headers
                .iter()
                .any(|(name, _)| name == "content-encoding")
        })
        .collect();
    assert_eq!(
        codings,
        [true, false, false],
        "coding didn't rest after a refusal whose plain resend failed"
    );
    assert!(
        left.is_some_and(|status| status.success()),
        "the relay didn't leave once stopped with nothing in hand: {left:?}"
    );
    let said = relay.said();
    assert!(
        said.contains(&format!(
            "1 plain bodies sent coded, {} bytes that went as {}; 1 of them refused coded and \
             sent plain too",
            plain.len(),
            handed[0].body.len() + handed[1].body.len()
        )),
        "the refused body's bytes weren't all counted when its plain resend failed: {said}"
    );
}

#[tokio::test(flavor = "current_thread")]
async fn a_body_the_origin_wont_take_coded_goes_again_plain_and_coding_rests() {
    let origin = origin().await;
    let host = origin.address.to_string();
    let (mut relay, lend) = Relay::start_lending(&format!("https://{host}"), &origin.roots, 1, &[]);
    let plain = a_plain_body(4 * 1024);

    let got = ask(&lend, json(&host, "/plain-only", plain)).await;
    let again = ask(&lend, json(&host, "/plain-only", plain)).await;
    // Stopped with nothing in hand, it says its last counts as it leaves.
    relay.stop();
    let left = relay.left_within(LISTENS_WITHIN);

    for (which, answer) in [("first", &got), ("next", &again)] {
        assert_eq!(
            (answer.status, answer.body.as_slice()),
            (StatusCode::CREATED, plain),
            "the {which} lent body refused coded wasn't answered plain"
        );
    }
    let handed = origin.handed.lock().expect("the record").clone();
    let codings: Vec<bool> = handed
        .iter()
        .map(|one| {
            one.headers
                .iter()
                .any(|(name, _)| name == "content-encoding")
        })
        .collect();
    assert_eq!(
        codings,
        [true, false, false],
        "it didn't go coded once, then plain, with coding resting for the next"
    );
    assert!(
        left.is_some_and(|status| status.success()),
        "the relay didn't leave once stopped with nothing in hand: {left:?}"
    );
    let said = relay.said();
    assert!(
        said.contains("2 asked, 0 refused, 0 failed, 0 of them reset or left out;")
            && said.contains("; pi cancelled 0;"),
        "a refusal read to its end was counted failed or cancelled: {said}"
    );
    assert!(
        said.contains(&format!(
            "1 plain bodies sent coded, {} bytes that went as {}; 1 of them refused coded and \
             sent plain too",
            plain.len(),
            handed[0].body.len() + plain.len()
        )),
        "the coding line didn't count the refused body's bytes both ways: {said}"
    );
    assert!(
        said.contains(&format!(
            "the origin refused /plain-only coded, {} bytes from {}, so it goes again plain \
             and none is coded for 600 s",
            handed[0].body.len(),
            plain.len()
        )),
        "the refused coding wasn't said with its path and sizes: {said}"
    );
    assert_eq!(
        as_cadence_counts(&said),
        (0, 0),
        "a coding refused and sent plain was counted as a reset or a 502: {said}"
    );
}

/// `body` asked of `path` as JSON pi has already coded, as every pi on
/// the machine asks.
fn coded_json(host: &str, path: &str, body: &'static [u8]) -> Request<Full<Bytes>> {
    let mut asked = json(host, path, body);
    asked
        .headers_mut()
        .insert("content-encoding", "zstd".parse().expect("a value"));
    asked
}

#[tokio::test(flavor = "current_thread")]
async fn a_body_pi_coded_goes_as_it_came_and_a_refusal_comes_back() {
    let origin = origin().await;
    let host = origin.address.to_string();
    let relay = Relay::start(&format!("https://{host}"), &origin.roots, 1);
    // Big enough and JSON enough to be coded were it plain, so only its
    // content-encoding keeps the relay from coding it again; the relay
    // reads none of it, so what it holds needn't be zstd.
    let coded = a_plain_body(4 * 1024);

    let echoed = ask(&relay.socket, coded_json(&host, "/echo", coded)).await;
    let refused = ask(&relay.socket, coded_json(&host, "/plain-only", coded)).await;
    // A refusal of pi's own coding is pi's to answer, so the relay's
    // coding doesn't rest for it.
    let plain_after = ask(&relay.socket, json(&host, "/echo", coded)).await;

    assert_eq!(
        (echoed.status, echoed.body.as_slice()),
        (StatusCode::CREATED, coded),
        "a body pi coded didn't go as it came"
    );
    assert_eq!(
        refused.status,
        StatusCode::UNSUPPORTED_MEDIA_TYPE,
        "the origin's refusal of pi's coding didn't come back to pi"
    );
    assert_eq!(
        plain_after.status,
        StatusCode::CREATED,
        "a plain body after pi's refusal wasn't answered"
    );
    let mut handed = origin.handed.lock().expect("the record").clone();
    assert_eq!(handed.len(), 3, "each body didn't go once");
    let after = handed.pop().expect("the plain body after");
    assert!(
        after
            .headers
            .iter()
            .any(|(name, value)| name == "content-encoding" && value == b"zstd")
            && after.body != coded,
        "pi's own refused coding rested the relay's coding"
    );
    for one in &handed {
        let codings: Vec<&[u8]> = one
            .headers
            .iter()
            .filter(|(name, _)| name == "content-encoding")
            .map(|(_, value)| value.as_slice())
            .collect();
        assert_eq!(
            (codings, one.body.as_slice()),
            (vec![&b"zstd"[..]], coded),
            "a body pi coded went coded again or changed"
        );
    }
}

/// Whether each request the origin was handed went coded.
fn codings(origin: &Origin) -> Vec<bool> {
    origin
        .handed
        .lock()
        .expect("the record")
        .iter()
        .map(|one| {
            one.headers
                .iter()
                .any(|(name, _)| name == "content-encoding")
        })
        .collect()
}

#[tokio::test(flavor = "current_thread")]
async fn a_relay_told_not_to_code_sends_each_body_as_it_came() {
    let origin = origin().await;
    let host = origin.address.to_string();
    let (relay, lend) = Relay::start_lending(
        &format!("https://{host}"),
        &origin.roots,
        1,
        &["--coding", "off"],
    );
    let plain = a_plain_body(4 * 1024);

    let got = ask(&lend, json(&host, "/echo", plain)).await;

    assert_eq!(
        (got.status, got.body.as_slice()),
        (StatusCode::CREATED, plain),
        "the lend's body wasn't carried whole"
    );
    assert_eq!(
        codings(&origin),
        [false],
        "a relay told not to code coded a body"
    );
    let said = relay.said();
    assert!(
        said.contains("starts sending each body as it came, so none is coded"),
        "a relay told not to code didn't say so at its start: {said}"
    );
}

/// Asks `socket` until a body goes to `origin` coded as `coded` says,
/// since a signal is heard a moment after it's sent.
async fn asked_until(socket: &Path, host: &str, origin: &Origin, coded: bool) {
    let plain = a_plain_body(4 * 1024);
    let started = test_pace::Timed::start();
    loop {
        let got = ask(socket, json(host, "/echo", plain)).await;
        assert_eq!(got.status, StatusCode::CREATED, "the body wasn't carried");
        if codings(origin).last() == Some(&coded) {
            return;
        }
        assert!(
            started.within(LISTENS_WITHIN),
            "the relay never went coded {coded}: it {}",
            started.said(LISTENS_WITHIN)
        );
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
}

#[tokio::test(flavor = "current_thread")]
async fn a_relay_is_told_to_code_and_not_while_it_serves() {
    let origin = origin().await;
    let host = origin.address.to_string();
    let (relay, lend) = Relay::start_lending(&format!("https://{host}"), &origin.roots, 1, &[]);

    asked_until(&lend, &host, &origin, true).await;
    relay.signal("-USR1");
    asked_until(&lend, &host, &origin, false).await;
    relay.signal("-USR2");
    asked_until(&lend, &host, &origin, true).await;

    let said = relay.said();
    assert!(
        said.contains("starts coding plain JSON bodies")
            && said.contains("told to send each body as it came, so none is coded")
            && said.contains("told to code plain bodies again"),
        "the relay didn't say what it coded at its start and each change: {said}"
    );
}

/// Starts a relay handing over with `set` flags, sends it `signal` when
/// there's one, hands it over to a build given `new` flags, and says
/// whether the new build's first body went coded, and all both said.
async fn coded_after_a_hand_over(
    set: &[&str],
    signal: Option<&str>,
    new: &[&str],
) -> (bool, String) {
    coded_after_handing(set, signal, new, None).await
}

/// As `coded_after_a_hand_over`, and when `draining` names a signal, holds
/// a stream open across the hand-over, so the old build drains, and sends
/// it that signal once it has handed over, as systemd still may.
async fn coded_after_handing(
    set: &[&str],
    signal: Option<&str>,
    new: &[&str],
    draining: Option<&str>,
) -> (bool, String) {
    let origin = origin().await;
    let host = origin.address.to_string();
    let (mut relay, control) =
        Relay::start_handing_with(&format!("https://{host}"), &origin.roots, set);
    let set_plain = set.windows(2).any(|pair| pair == ["--coding", "off"]);
    asked_until(&relay.socket, &host, &origin, !set_plain).await;
    if let Some(signal) = signal {
        relay.signal(signal);
        asked_until(&relay.socket, &host, &origin, signal == "-USR2").await;
    }

    let held = match draining {
        Some(_) => {
            let (mut sender, connection) = pi_asks(&relay.socket).await;
            let dripping = sender
                .send_request(request(&host, "/drip", b""))
                .await
                .expect("an answer begun");
            Some((sender, connection, dripping))
        }
        None => None,
    };

    let (handed, successor) = hand_over(
        &control,
        &format!("https://{host}"),
        &origin.roots,
        new,
        true,
    )
    .await;
    let Some(successor) = successor else {
        panic!("the hand-over wasn't taken: {}", said_of(&handed));
    };
    if let (Some(signal), Some(_)) = (draining, &held) {
        assert!(
            relay.left().is_none(),
            "the handing build left before it was told, though a stream held it"
        );
        relay.signal(signal);
        asked_until(&relay.socket, &host, &origin, signal == "-USR2").await;
    }
    let before = codings(&origin).len();
    let next = ask(&relay.socket, json(&host, "/echo", a_plain_body(4 * 1024))).await;
    assert_eq!(
        next.status,
        StatusCode::CREATED,
        "the new build didn't carry the next ask"
    );
    let coded = codings(&origin).get(before).copied();
    if let Some((sender, connection, dripping)) = held {
        drop(dripping);
        drop(sender);
        connection.abort();
        // Its socket closes only once the aborted task has been dropped,
        // which the blocking wait below would never let it be.
        let _ = connection.await;
        // The origin drips from this process, so the relay hears pi has
        // gone on a drip let through here, not in the blocking wait.
        tokio::time::sleep(DRIPS_EVERY * 3).await;
    }
    let left = relay.left_within(SAYS_WITHIN);
    assert!(
        left.is_some_and(|status| status.success()),
        "the relay handed over didn't leave cleanly: {left:?}"
    );
    drop(successor);
    let Some(coded) = coded else {
        panic!("the new build's body never reached the origin");
    };
    (coded, relay.said())
}

#[tokio::test(flavor = "current_thread")]
async fn a_hand_over_to_a_changed_setting_starts_as_the_setting_says() {
    let (coded, said) =
        coded_after_a_hand_over(&["--coding", "off"], None, &["--coding", "on"]).await;

    assert!(
        coded,
        "a build whose setting changed to coding kept the old build's plain: {said}"
    );
    assert!(
        said.contains("starts coding plain JSON bodies\n"),
        "the new build didn't say it starts coding, as its own setting: {said}"
    );
}

#[tokio::test(flavor = "current_thread")]
async fn a_hand_over_keeps_coding_turned_on_over_a_plain_setting() {
    let (coded, said) =
        coded_after_a_hand_over(&["--coding", "off"], Some("-USR2"), &["--coding", "off"]).await;

    assert!(
        coded,
        "a relay told to code handed a plain build over: {said}"
    );
    assert!(
        said.contains("starts coding plain JSON bodies, as the build it took over from was told"),
        "the new build didn't say it codes as it was handed: {said}"
    );
}

/// Every machine starts its relay with `--coding on`, so a relay reading
/// that word wrongly at its start would take its setting for plain and
/// tell its new build nothing, which would then code.
#[tokio::test(flavor = "current_thread")]
async fn a_hand_over_from_a_relay_set_to_code_keeps_it_told_plain() {
    let (coded, said) =
        coded_after_a_hand_over(&["--coding", "on"], Some("-USR1"), &["--coding", "on"]).await;

    assert!(
        !coded,
        "a relay set to code and told plain handed a coding build over: {said}"
    );
    assert!(
        said.contains("starts coding plain JSON bodies\n")
            && said.contains(
                "starts sending each body as it came, so none is coded, as the build it \
                 took over from was told"
            ),
        "the relay didn't say it started coding and its new build plain, as told: {said}"
    );
}

#[tokio::test(flavor = "current_thread")]
async fn a_hand_over_to_a_build_with_no_word_for_coding_tells_it_nothing() {
    let (coded, said) = coded_after_a_hand_over(&[], Some("-USR1"), &[]).await;

    assert!(
        coded && !said.contains("--told-coding") && !said.contains("was told"),
        "a build whose words hold no --coding was told what to code: {said}"
    );
}

/// A relay told to send bodies as they came hands its new build the same
/// while its setting stays as it was, so a plain hour holds across a
/// switch; and the new build, its sockets taken over, hears its next
/// telling.
#[tokio::test(flavor = "current_thread")]
async fn a_hand_over_keeps_what_the_relay_was_told_to_code() {
    let origin = origin().await;
    let host = origin.address.to_string();
    let (mut relay, control) = Relay::start_handing(&format!("https://{host}"), &origin.roots);
    asked_until(&relay.socket, &host, &origin, true).await;
    relay.signal("-USR1");
    asked_until(&relay.socket, &host, &origin, false).await;

    let (handed, successor) = hand_over(
        &control,
        &format!("https://{host}"),
        &origin.roots,
        &["--coding", "on"],
        true,
    )
    .await;
    let Some(successor) = successor else {
        panic!("the hand-over wasn't taken: {}", said_of(&handed));
    };
    let before = codings(&origin).len();
    let next = ask(&relay.socket, json(&host, "/echo", a_plain_body(4 * 1024))).await;

    assert_eq!(
        next.status,
        StatusCode::CREATED,
        "the new build didn't carry the next ask"
    );
    assert_eq!(
        codings(&origin).get(before),
        Some(&false),
        "the new build coded what the relay it took over from was told to send as it came"
    );
    let told = Command::new("kill")
        .arg("-USR2")
        .arg(successor.0.to_string())
        .status()
        .expect("kill runs");
    assert!(told.success(), "the new build couldn't be sent SIGUSR2");
    asked_until(&relay.socket, &host, &origin, true).await;
    let left = relay.left_within(SAYS_WITHIN);
    assert!(
        left.is_some_and(|status| status.success()),
        "the relay handed over didn't leave cleanly: {left:?}"
    );
    drop(successor);
    let said = relay.said();
    assert!(
        said.contains(
            "starts sending each body as it came, so none is coded, as the build it took over \
             from was told"
        ) && said.contains("told to code plain bodies again"),
        "the new build didn't say what it started coding and its change: {said}"
    );
}

/// systemd signals the build that handed over until it reads the new
/// build's pid, so a telling that reaches the old build while it drains
/// has to reach the new one too. A stream held open keeps the old build
/// draining while it's told.
#[tokio::test(flavor = "current_thread")]
async fn a_telling_the_handing_build_hears_while_it_drains_reaches_the_new_one() {
    for (setting, signal, told) in [
        ("on", "-USR1", "send each body as it came"),
        ("off", "-USR2", "code plain bodies"),
    ] {
        let words = ["--coding", setting];
        let (coded, said) = coded_after_handing(&words, None, &words, Some(signal)).await;

        assert_eq!(
            coded,
            signal == "-USR2",
            "the new build of a relay set {setting} didn't hear {signal} sent to the old one \
             as it drained: {said}"
        );
        assert!(
            said.contains(&format!(
                "told to {told} as it handed over, so it tells the new build too"
            )),
            "the handing build didn't say it passed {signal} on: {said}"
        );
    }
}

#[tokio::test(flavor = "current_thread")]
async fn a_lent_body_that_goes_alone_goes_plain() {
    let origin = origin().await;
    let host = origin.address.to_string();
    let (mut relay, lend) = Relay::start_lending(&format!("https://{host}"), &origin.roots, 1, &[]);
    let plain = a_plain_body(4 * 1024);

    let got = ask(&lend, json(&host, "/reset-but-on-the-third", plain)).await;
    relay.stop();
    let left = relay.left_within(LISTENS_WITHIN);

    assert_eq!(
        (got.status, got.body.as_slice()),
        (StatusCode::CREATED, plain),
        "the lend's body reset twice wasn't carried alone, plain"
    );
    let handed = origin.handed.lock().expect("the record").clone();
    let codings: Vec<bool> = handed
        .iter()
        .map(|one| {
            one.headers
                .iter()
                .any(|(name, _)| name == "content-encoding")
        })
        .collect();
    assert_eq!(
        codings,
        [true, true, false],
        "it didn't go coded on the slots' connections, then plain alone"
    );
    assert!(
        left.is_some_and(|status| status.success()),
        "the relay didn't leave once stopped with nothing in hand: {left:?}"
    );
    let said = relay.said();
    assert!(
        said.contains("1 asked, 0 refused, 0 failed,") && !said.contains("plain bodies sent coded"),
        "a body that went alone plain was counted as sent coded: {said}"
    );
}
