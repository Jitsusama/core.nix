//! The relay handed over to a new build, as a reload does: it ends the
//! answer in hand whole while the new build takes the next ask, keeps
//! its build and carries on when the new one can't serve, when the ask
//! comes from anything but the reload, names what the reload doesn't run
//! or can't be vouched for by its systemctl, and a hand-over with no
//! relay to ask, or one nothing takes, passes in good time saying to
//! restart it.
//!
//! Its own file because handing over changed apart from the rest of the
//! relay, and every change to it touched the one file every relay test
//! lived in. What a hand-over passes on about coding is in `coding`.

use std::io::{Read, Write};
use std::process::{Command, Stdio};
use std::sync::atomic::Ordering;
use std::time::{Duration, Instant};

use http_body_util::BodyExt;
use hyper::StatusCode;

use super::{
    Relay, SAYS_WITHIN, ask, hand_over, longer_begun, origin, reload_of, request, said_of,
};

#[tokio::test(flavor = "current_thread")]
async fn a_hand_over_ends_the_answer_in_hand_whole_and_the_next_ask_goes_to_the_new_build() {
    let origin = origin().await;
    let host = origin.address.to_string();
    let (mut relay, control) = Relay::start_handing(&format!("https://{host}"), &origin.roots);
    let (_pi, _first, body) = longer_begun(&relay, &host).await;

    let (handed, successor) = hand_over(
        &control,
        &format!("https://{host}"),
        &origin.roots,
        &[],
        true,
    )
    .await;
    let next = ask(&relay.socket, request(&host, "/echo", b"next")).await;
    let rest = body.collect().await.expect("the rest").to_bytes();

    assert!(
        handed.status.success() && successor.is_some(),
        "the hand-over wasn't taken: {}",
        said_of(&handed)
    );
    assert_eq!(
        (next.status, next.body.as_slice()),
        (StatusCode::CREATED, b"next".as_slice()),
        "the request after the hand-over wasn't carried"
    );
    // The relay handed over takes no more connections, so the new build
    // took the next ask, on a connection of its own to the origin.
    assert_eq!(
        origin.connections.load(Ordering::SeqCst),
        2,
        "the request after the hand-over wasn't the new build's"
    );
    assert_eq!(
        &rest[..],
        b"second\n",
        "the answer in hand didn't end whole"
    );
    let left = relay.left_within(SAYS_WITHIN);
    assert!(
        left.is_some_and(|status| status.success()),
        "the relay handed over didn't leave cleanly once its answer ended: {left:?}"
    );
    drop(successor);
    let said = relay.said();
    assert!(
        said.contains("handed over, so it takes no more connections"),
        "the hand-over wasn't said: {said}"
    );
    assert!(
        !said.contains("pi goes directly"),
        "a request was sent direct through the hand-over: {said}"
    );
}

/// A build that can't start under the relay leaves it serving on the build
/// it runs, so the reload passes and says so rather than failing the switch.
#[tokio::test(flavor = "current_thread")]
async fn a_hand_over_to_a_build_that_cant_serve_is_kept_and_the_relay_carries_on() {
    let origin = origin().await;
    let host = origin.address.to_string();
    let (mut relay, control) = Relay::start_handing(&format!("https://{host}"), &origin.roots);

    // Past the most connections it takes, the new build fails at its start.
    let (handed, successor) = hand_over(
        &control,
        &format!("https://{host}"),
        &origin.roots,
        &["--connections", "17"],
        true,
    )
    .await;
    let after = ask(&relay.socket, request(&host, "/echo", b"after")).await;

    assert!(
        handed.status.success() && successor.is_none(),
        "a build that can't serve was handed over to, or failed the reload: {}",
        said_of(&handed)
    );
    assert!(
        said_of(&handed).contains("the new build left before it listened")
            && said_of(&handed).contains("keeps the build it runs"),
        "the refusal didn't say why: {}",
        said_of(&handed)
    );
    assert_eq!(
        (after.status, after.body.as_slice()),
        (StatusCode::CREATED, b"after".as_slice()),
        "the relay didn't carry on once the hand-over was refused"
    );
    assert!(
        relay.left().is_none(),
        "the relay left as the hand-over was refused"
    );
}

/// The account may put any of its processes in the relay's cgroup, so an
/// ask from one systemd doesn't run as the unit's reload is refused, and
/// nothing it names is started.
#[tokio::test(flavor = "current_thread")]
async fn a_hand_over_asked_by_anything_but_the_reload_is_refused_and_the_relay_carries_on() {
    let origin = origin().await;
    let host = origin.address.to_string();
    let (mut relay, control) = Relay::start_handing(&format!("https://{host}"), &origin.roots);

    let (handed, successor) = hand_over(
        &control,
        &format!("https://{host}"),
        &origin.roots,
        &[],
        false,
    )
    .await;
    let after = ask(&relay.socket, request(&host, "/echo", b"after")).await;

    assert!(
        handed.status.success() && successor.is_none(),
        "an ask from outside the reload was handed over to, or failed: {}",
        said_of(&handed)
    );
    assert!(
        said_of(&handed).contains("isn't the process systemd runs"),
        "the refusal didn't say why: {}",
        said_of(&handed)
    );
    assert_eq!(
        (after.status, after.body.as_slice()),
        (StatusCode::CREATED, b"after".as_slice()),
        "the relay didn't carry on once the hand-over was refused"
    );
    // Only the relay's own connection: the asker's build never started.
    assert_eq!(
        origin.connections.load(Ordering::SeqCst),
        1,
        "the refused asker's build reached the origin"
    );
    assert!(
        relay.left().is_none(),
        "the relay left as the hand-over was refused"
    );
}

/// A process systemd names as the reload may ask only for the build and
/// flags it runs itself, so an ask naming its own build with other flags,
/// or another build with its own flags, is kept rather than taken: its
/// reload passes, and nothing it names starts.
#[tokio::test(flavor = "current_thread")]
async fn a_hand_over_naming_what_the_reload_doesnt_run_is_kept_and_the_relay_carries_on() {
    let origin = origin().await;
    let host = origin.address.to_string();
    let (mut relay, control) = Relay::start_handing(&format!("https://{host}"), &origin.roots);
    std::fs::write(reload_of(&control), format!("{}\n", std::process::id()))
        .expect("this test's pid is written as the reload's");

    // Asked from this test's own process, off its thread, which serves the
    // origin meanwhile.
    let asked = control.clone();
    let mut its_words = std::env::args_os().map(std::ffi::OsString::into_encoded_bytes);
    let its_build = its_words.next().expect("this test was started by a name");
    let mut other_flags = its_build;
    other_flags.extend_from_slice(b"\0--origin\0https://elsewhere.invalid");
    let mut other_build = b"/bin/false".to_vec();
    for word in its_words {
        other_build.push(0);
        other_build.extend_from_slice(&word);
    }
    let answers = tokio::task::spawn_blocking(move || {
        [other_flags, other_build].map(|other| {
            let mut stream = std::os::unix::net::UnixStream::connect(&asked)
                .expect("the control socket answers");
            // A relay that stops answering fails the test rather than
            // hanging it; 30 s allows for a loaded machine.
            stream
                .set_read_timeout(Some(Duration::from_secs(30)))
                .expect("the answer's wait is set");
            stream
                .write_all(&other)
                .and_then(|()| stream.shutdown(std::net::Shutdown::Write))
                .expect("the ask is sent");
            let mut answer = String::new();
            stream
                .read_to_string(&mut answer)
                .expect("the answer is read");
            answer
        })
    })
    .await
    .expect("the asks' thread");
    let after = ask(&relay.socket, request(&host, "/echo", b"after")).await;

    assert!(
        answers.iter().all(|answer| {
            answer.starts_with("kept: ")
                && answer.contains("isn't the build and flags systemd runs")
                && !answer.contains("taken")
        }),
        "an ask naming its build with other flags, or another build with its flags, wasn't \
         kept as such: {answers:?}"
    );
    assert_eq!(
        (after.status, after.body.as_slice()),
        (StatusCode::CREATED, b"after".as_slice()),
        "the relay didn't carry on once the hand-over was refused"
    );
    assert!(
        relay.left().is_none(),
        "the relay left as the hand-over was refused"
    );
}

/// Where systemctl can't say which process runs the reload, nothing is
/// started and the reload passes, saying to restart the relay, as a failed
/// reload would fail the whole switch.
#[tokio::test(flavor = "current_thread")]
async fn a_hand_over_systemctl_cant_vouch_for_keeps_the_build_and_the_relay_carries_on() {
    let origin = origin().await;
    let host = origin.address.to_string();
    let (mut relay, control) = Relay::start_handing(&format!("https://{host}"), &origin.roots);
    std::fs::remove_file(reload_of(&control)).expect("the reload's pid is removed");

    let (handed, successor) = hand_over(
        &control,
        &format!("https://{host}"),
        &origin.roots,
        &[],
        false,
    )
    .await;
    let after = ask(&relay.socket, request(&host, "/echo", b"after")).await;

    assert!(
        handed.status.success() && successor.is_none(),
        "a hand-over systemctl couldn't vouch for failed the reload or was taken: {}",
        said_of(&handed)
    );
    assert!(
        said_of(&handed).contains("couldn't say which process runs")
            && said_of(&handed).contains("restart it"),
        "the kept build didn't say why or to restart: {}",
        said_of(&handed)
    );
    assert_eq!(
        (after.status, after.body.as_slice()),
        (StatusCode::CREATED, b"after".as_slice()),
        "the relay didn't carry on once its build was kept"
    );
    assert!(
        relay.left().is_none(),
        "the relay left as its build was kept"
    );
}

/// With nothing to ask, as on the first switch before the control socket is
/// listened on, the reload passes, leaving the relay on the build it runs
/// and saying to restart it: a failed reload would fail the whole switch.
#[test]
fn a_hand_over_with_no_relay_to_ask_passes_saying_to_restart() {
    let folder = tempfile::tempdir().expect("a folder");
    let control = folder.path().join("control.sock");

    let ran = Command::new(env!("CARGO_BIN_EXE_model-relay"))
        .arg("--hand-over")
        .arg(&control)
        .args(["--origin", "https://models.example"])
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .output()
        .expect("a hand-over runs");

    let said = said_of(&ran);
    assert!(
        ran.status.success() && said.contains("nothing answers"),
        "a hand-over with nobody to ask failed, which fails the switch, or didn't say why: {said}"
    );
    // The relay may be running all the same, where a start would do nothing.
    assert!(
        said.contains("systemctl --user restart model-relay-agents"),
        "a hand-over with nobody to ask didn't say to restart the relay: {said}"
    );
}

/// A relay started before it could hand over, beside a control socket
/// systemd holds for it, takes no ask: the reload passes within the ask's
/// time, leaving it on the build it runs and saying to restart it.
#[test]
fn a_hand_over_nothing_takes_passes_in_good_time_saying_to_restart() {
    let folder = tempfile::tempdir().expect("a folder");
    let control = folder.path().join("control.sock");
    let _held = std::os::unix::net::UnixListener::bind(&control).expect("a socket held");

    let began = Instant::now();
    let ran = Command::new(env!("CARGO_BIN_EXE_model-relay"))
        .arg("--hand-over")
        .arg(&control)
        .args(["--origin", "https://models.example"])
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .output()
        .expect("a hand-over runs");
    let took = began.elapsed();

    let said = said_of(&ran);
    assert!(
        ran.status.success() && said.contains("nothing took the ask"),
        "a hand-over nothing took failed, which fails the switch, or didn't say why: {said}"
    );
    assert!(
        said.contains("systemctl --user restart model-relay-agents"),
        "a hand-over nothing took didn't say to restart the relay: {said}"
    );
    assert!(
        took < Duration::from_secs(15),
        "a hand-over nothing took waited {took:?}, past the ask's time"
    );
}
