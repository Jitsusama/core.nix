//! The test call's own tests, kept beside it so `call.rs` reads as the
//! call's steps alone.

use super::*;
use std::cell::{Cell, RefCell};

/// What the call's starts did and said, in the order they did it, where
/// each stand-in says its step and the step named in `fails` fails. The
/// run's clock is handed in: 40 ms have gone as it's first asked, and
/// 1,200 more at each ask after. It's given back with how often it was
/// asked.
fn starts_said(fails: Option<&str>) -> (Vec<String>, u64, Result<(End, End), Step>) {
    let said = RefCell::new(Vec::new());
    let asked = Cell::new(0);
    let gone = || {
        asked.set(asked.get() + 1);
        Duration::from_millis(40 + 1_200 * (asked.get() - 1))
    };
    let says = Says {
        gone: &gone,
        line: &|line| said.borrow_mut().push(line),
    };
    let step = |what: String| {
        let failed = fails == Some(what.as_str());
        said.borrow_mut().push(what.clone());
        if failed {
            Err(Step::Failed(what))
        } else {
            Ok(())
        }
    };
    let ends = parted(
        &says,
        || step("the display is up".to_owned()),
        |end| step(format!("{end:?} starts")).map(|()| end),
        |end: &mut End| step(format!("{end:?} is up")),
    );
    (said.into_inner(), asked.get(), ends)
}

#[test]
fn each_of_the_call_s_starts_waits_for_the_one_before_it_to_be_up() {
    let (said, _, ends) = starts_said(None);
    let did: Vec<&String> = said.iter().filter(|line| !line.contains(" ms ")).collect();
    assert_eq!(
        did,
        [
            "the display is up",
            "Near starts",
            "Near is up",
            "Far starts",
            "Far is up"
        ],
        "the call's starts took their memory together"
    );
    assert!(
        matches!(ends, Ok((End::Near, End::Far))),
        "the two ends aren't given back as near and far"
    );
}

#[test]
fn each_start_says_as_it_begins_how_far_into_the_run_it_began() {
    let (said, asked, _) = starts_said(None);
    assert_eq!(
        said,
        [
            "the call's display starts 40 ms into the run",
            "the display is up",
            "the call's near Chromium starts 1240 ms into the run",
            "Near starts",
            "Near is up",
            "the call's far Chromium starts 2440 ms into the run",
            "Far starts",
            "Far is up",
            "the call's three starts are up 3640 ms into the run",
        ],
        "a start didn't say when it began before it began"
    );
    assert_eq!(
        asked, 4,
        "the run's clock wasn't asked once as each start began and once with all up"
    );
}

#[test]
fn a_start_that_never_comes_up_starts_nothing_after_it() {
    // What was done and said by the failing step: each start says when
    // it begins, and a call whose starts aren't all up never says they are.
    for (fails, before, clock) in [
        ("the display is up", 2, 1),
        ("Near starts", 4, 2),
        ("Near is up", 5, 2),
        ("Far starts", 7, 3),
        ("Far is up", 8, 3),
    ] {
        let (said, asked, ends) = starts_said(Some(fails));
        assert_eq!(
            said.len(),
            before,
            "with {fails:?} failing, the starts went on: {said:?}"
        );
        assert_eq!(
            asked, clock,
            "with {fails:?} failing, a start not begun said when it began: {said:?}"
        );
        assert!(
            matches!(ends, Err(Step::Failed(ref why)) if why == fails),
            "with {fails:?} failing, the call didn't end on it"
        );
    }
}

#[test]
fn a_test_chrome_takes_the_fake_devices_and_keeps_off_joel_s_secrets_and_speakers() {
    let memory = Path::new("/run/x/call-under-load-1");
    let command = chrome_command(
        Path::new("chrome"),
        Path::new("/p"),
        memory,
        &memory.join("config"),
    );
    let args: Vec<_> = command.get_args().filter_map(|a| a.to_str()).collect();
    for flag in [
        "--use-fake-device-for-media-stream=fps=30",
        "--use-fake-ui-for-media-stream",
        "--password-store=basic",
        "--disable-background-networking",
        // Without it, the far end's beep each second would play on Joel's speakers.
        "--disable-audio-output",
    ] {
        assert!(args.contains(&flag), "{flag} is missing from {args:?}");
    }
    let env: Vec<_> = command
        .get_envs()
        .filter_map(|(k, v)| Some((k.to_str()?, v?.to_str()?)))
        .collect();
    for (key, value) in [
        ("HOME", "/run/x/call-under-load-1/home"),
        // Its own runtime folder, so it finds neither PipeWire nor Pulse.
        ("XDG_RUNTIME_DIR", "/run/x/call-under-load-1"),
        ("XDG_CONFIG_HOME", "/run/x/call-under-load-1/config"),
        ("TSS2_FAPICONF", "/nonexistent/fapi-config.json"),
        ("TPM2_PKCS11_TCTI", "mssim:host=127.0.0.1,port=9"),
        ("PULSE_SERVER", "unix:/nonexistent/pulse"),
    ] {
        assert!(
            env.contains(&(key, value)),
            "{key}={value} is missing from {env:?}"
        );
    }
    let removed: Vec<_> = command
        .get_envs()
        .filter(|(_, v)| v.is_none())
        .filter_map(|(k, _)| k.to_str())
        .collect();
    for key in [
        "DBUS_SESSION_BUS_ADDRESS",
        "PULSE_RUNTIME_PATH",
        "PIPEWIRE_REMOTE",
        "PIPEWIRE_RUNTIME_DIR",
    ] {
        assert!(
            removed.contains(&key),
            "{key} is passed to the browser: {removed:?}"
        );
    }
}

fn on() -> Call {
    Call::On
}

fn off() -> Call {
    Call::Off
}

fn unsure() -> Call {
    Call::Unknown("a-call-is-on didn't answer in 5000 ms".into())
}

static ASKED: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

/// Unanswered at first, then answered with no call, as under a load spike.
fn unsure_once() -> Call {
    if ASKED.fetch_add(1, Ordering::SeqCst) == 0 {
        unsure()
    } else {
        Call::Off
    }
}

#[test]
fn one_unanswered_ask_lets_the_call_go_on_and_a_run_of_them_ends_it() {
    let watch = Watch::asking(unsure_once, Duration::from_millis(10));
    let started = Instant::now();
    assert!(
        watch
            .wait_until(started + Duration::from_millis(200))
            .is_ok(),
        "one slow ask ended the hour"
    );
    drop(watch);
    let watch = Watch::asking(unsure_twice_then_off, Duration::from_millis(10));
    let started = Instant::now();
    assert!(
        watch
            .wait_until(started + Duration::from_millis(300))
            .is_ok(),
        "unanswered asks with answers between them were counted as a run"
    );
    drop(watch);
    let watch = Watch::asking(unsure, Duration::from_millis(10));
    assert!(
        heard(&watch),
        "asks that never answered let the call run on"
    );
}

static FLAKY: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

/// Two unanswered asks, then an answer, over and over, which never makes
/// three in a row.
fn unsure_twice_then_off() -> Call {
    if FLAKY.fetch_add(1, Ordering::SeqCst) % 3 == 2 {
        Call::Off
    } else {
        unsure()
    }
}

#[test]
fn a_call_of_joel_s_stops_a_step_and_the_call_s_beat() {
    let watch = Watch::asking(on, Duration::from_millis(10));
    let started = Instant::now();
    let beat = watch.wait_until(started + Duration::from_secs(3));
    assert!(
        matches!(beat, Err(Ended::Stopped(ref why)) if why == "Joel's call began"),
        "the call's beat ran on through Joel's call"
    );
    assert!(
        started.elapsed() < Duration::from_secs(1),
        "the beat waited {:?} after Joel's call began",
        started.elapsed()
    );
    // Dropped well within its grace, so the watch never ends the tests.
    drop(watch);
    let watch = Watch::asking(on, Duration::from_millis(10));
    assert!(heard(&watch), "a step went on through Joel's call");
}

/// Whether the watch hears of a call within ten seconds: its first ask
/// comes at once, but these tests run in the package's build, which can
/// share a loaded builder, so a fixed sleep could end before it.
fn heard(watch: &Watch) -> bool {
    let until = Instant::now() + Duration::from_secs(10);
    while watch.stop().is_ok() {
        if Instant::now() > until {
            return false;
        }
        thread::sleep(Duration::from_millis(10));
    }
    true
}

#[test]
fn with_no_call_on_the_beat_keeps_its_time() {
    let watch = Watch::asking(off, Duration::from_millis(10));
    let started = Instant::now();
    assert!(
        watch
            .wait_until(started + Duration::from_millis(200))
            .is_ok(),
        "the beat stopped with no call on"
    );
    assert!(
        started.elapsed() >= Duration::from_millis(200),
        "the beat came early, after {:?}",
        started.elapsed()
    );
    assert!(watch.stop().is_ok(), "a step stopped with no call on");
}

#[test]
fn a_step_outlasting_its_grace_has_what_the_call_started_ended() {
    let mut stuck = Command::new("sleep")
        .arg("60")
        .spawn()
        .expect("sleep starts");
    let watch = Watch::asking(on, Duration::from_millis(10));
    watch.ends(stuck.id());
    let started = Instant::now();
    let status = stuck.wait().expect("sleep is waited on");
    assert!(
        !status.success() && started.elapsed() < GRACE + Duration::from_secs(2),
        "the stuck process ended {status} after {:?}",
        started.elapsed()
    );
    assert!(watch.stop().is_err(), "the call didn't hear why it stopped");
}

#[test]
fn a_step_broken_off_for_joel_s_call_counts_as_stopped_and_any_other_as_failed() {
    let broken = || Err(Step::Failed("Chrome's DevTools pipe closed".into()));
    let watch = Watch::asking(on, Duration::from_millis(10));
    assert!(heard(&watch), "the watch never heard of Joel's call");
    let ended = settled(broken(), &watch);
    assert!(
        matches!(ended, Ok(Ended::Stopped(ref why)) if why == "Joel's call began"),
        "a step the watch broke off read as a failed hour"
    );
    drop(watch);
    let watch = Watch::asking(off, Duration::from_millis(10));
    assert!(
        matches!(settled(broken(), &watch), Err(ref why) if why.contains("pipe closed")),
        "a step that failed by itself read as stopped"
    );
}

#[test]
fn only_a_child_of_the_call_s_is_ever_ended() {
    // This program isn't its own child, so it's left be.
    cdp::end(std::process::id());
    let mut child = Command::new("sleep")
        .arg("60")
        .spawn()
        .expect("sleep starts");
    cdp::end(child.id());
    let status = child.wait().expect("sleep is waited on");
    assert!(!status.success(), "a child of ours wasn't ended: {status}");
}

#[test]
fn a_call_that_never_connected_fails() {
    let new = [json!({"state": "new"}), json!({"state": "connecting"})];
    assert!(
        matches!(connected(&new), Err(Step::Failed(_))),
        "a call that never connected passed"
    );
    assert!(
        connected(&[json!({"state": "connected"})]).is_ok(),
        "a connected call failed"
    );
}

#[test]
fn only_the_fake_camera_and_microphone_are_taken_at_either_end() {
    // The labels Chromium 157 gave its fake devices in a trial on 22 Nov.
    let fakes = json!({"label": "fake_device_0", "voice": "Fake Default Audio Input"});
    assert!(
        fake(&fakes, "near").is_ok(),
        "Chromium's fake camera or microphone was refused"
    );
    let refused = |said: Value, device: &str| match fake(&said, "far") {
        Err(Step::Refused(why)) => why.contains(device),
        _ => false,
    };
    assert!(
        refused(
            json!({"label": "MX Brio 705 for Business", "voice": "Fake Default Audio Input"}),
            "camera"
        ),
        "a real camera was taken, or the refusal named the wrong device"
    );
    assert!(
        refused(
            json!({"label": "Fake Webcam", "voice": "Fake Default Audio Input"}),
            "camera"
        ),
        "a virtual camera named fake was taken for Chromium's"
    );
    assert!(
        refused(
            json!({"label": "fake_device_0", "voice": "Built-in Audio Analog Stereo"}),
            "microphone"
        ),
        "a real microphone was taken, or the refusal named the wrong device"
    );
    assert!(
        refused(json!({"label": "fake_device_0"}), "microphone"),
        "a microphone with no name is refused"
    );
    assert!(
        refused(json!({}), "camera"),
        "a camera with no name is refused"
    );
}

#[test]
fn a_browser_that_enrolled_ends_the_call_and_keeps_the_test_off() {
    let temp = std::env::temp_dir();
    let profile = temp.join(format!("cul-enrol-{}", std::process::id()));
    let state = temp.join(format!("cul-enrol-state-{}", std::process::id()));
    let _ = (fs::remove_dir_all(&profile), fs::remove_dir_all(&state));
    fs::create_dir_all(profile.join("Policy/Enrollment")).expect("the folder is made");
    assert!(
        unenrolled(&[profile.as_path()], &state).is_ok(),
        "an empty enrolment folder stopped the call"
    );
    fs::write(profile.join("Policy/Enrollment/token"), "t").expect("the token is written");
    let far = profile.join("far");
    fs::create_dir_all(far.join("Policy/Enrollment")).expect("the far folder is made");
    fs::write(far.join("Policy/Enrollment/token"), "f").expect("the far token is written");
    let stopped = unenrolled(
        &[Path::new("/nonexistent"), profile.as_path(), far.as_path()],
        &state,
    );
    let off = managed::stays_off(&state);
    let far_kept = managed::kept_from(&state, &far)
        .join("Policy/Enrollment/token")
        .exists();
    let _ = (fs::remove_dir_all(&profile), fs::remove_dir_all(&state));
    assert!(
        matches!(stopped, Err(Enrolled { ref why, kept: true }) if why.contains("enrolled")),
        "an enrolled browser's call went on, or its enrolment wasn't kept"
    );
    assert!(
        far_kept,
        "a second browser's enrolment wasn't kept beside the first's"
    );
    assert!(
        off.is_some_and(|why| why.contains("enrolled")),
        "the next hour's test would start again"
    );
}

#[test]
fn an_enrolment_is_kept_however_the_call_ends() {
    let temp = std::env::temp_dir();
    let profile = temp.join(format!("cul-ended-{}", std::process::id()));
    let state = temp.join(format!("cul-ended-state-{}", std::process::id()));
    let _ = fs::remove_dir_all(&state);
    fs::create_dir_all(profile.join("Policy/Enrollment")).expect("the folder is made");
    fs::write(profile.join("Policy/Enrollment/token"), "t").expect("the token is written");
    drop(Started {
        folders: vec![profile.clone()],
        children: Vec::new(),
        profiles: vec![profile.clone()],
        state: state.clone(),
    });
    let off = managed::stays_off(&state);
    let _ = fs::remove_dir_all(&state);
    assert!(!profile.exists(), "the call's profile was left behind");
    assert!(
        off.is_some_and(|why| why.contains("enrolled")),
        "an enrolment found only as the call ended was lost with its profile"
    );
}

#[test]
fn an_alarm_is_never_read_as_a_skip_for_joel_s_call() {
    let watch = Watch::asking(on, Duration::from_millis(10));
    assert!(heard(&watch), "the watch never heard of Joel's call");
    let alarm = Err(Step::Refused("a test browser enrolled".into()));
    assert!(
        matches!(settled(alarm, &watch), Err(ref why) if why.contains("enrolled")),
        "an alarm during Joel's call read as a skipped hour"
    );
}

#[test]
fn a_sweep_takes_only_what_a_gone_run_left() {
    let folder = std::env::temp_dir().join(format!("cul-sweep-{}", std::process::id()));
    let mine = folder.join(format!("profile-{}", std::process::id()));
    let gone = folder.join("profile-4294967294");
    let other = folder.join("profile-notes");
    for path in [&mine, &gone, &other] {
        fs::create_dir_all(path).unwrap();
    }
    let state = folder.join("state");
    assert_eq!(
        sweep(&folder, "profile-", &state),
        Ok(()),
        "a clean sweep refused"
    );
    assert!(mine.exists(), "a running call's folder stays");
    assert!(!gone.exists(), "a gone run's folder goes");
    assert!(other.exists(), "a folder not named for a run stays");
    fs::remove_dir_all(&folder).unwrap();
}

#[test]
fn a_sweep_keeps_an_enrolment_a_killed_run_left() {
    let folder = std::env::temp_dir().join(format!("cul-swept-{}", std::process::id()));
    let gone = folder.join("call-under-load-4294967294");
    let state = folder.join("state");
    fs::create_dir_all(gone.join("far/Policy/Enrollment")).unwrap();
    fs::write(gone.join("far/Policy/Enrollment/token"), "t").unwrap();
    let swept = sweep(&folder, "call-under-load-", &state);
    let off = managed::stays_off(&state);
    let left = gone.exists();
    fs::remove_dir_all(&folder).unwrap();
    assert!(
        swept.is_err_and(|why| why.contains("enrolled")),
        "a killed run's enrolment was swept away without refusing the run"
    );
    assert!(off.is_some(), "a killed run's enrolment wasn't kept");
    assert!(!left, "the killed run's folder was left to be found again");
}

#[test]
fn a_sweep_looks_in_both_of_a_killed_run_s_profiles_in_the_cache() {
    for prefix in ["profile-", "far-"] {
        let folder = std::env::temp_dir().join(format!("cul-cache-{prefix}{}", std::process::id()));
        let gone = folder.join(format!("{prefix}4294967294"));
        let state = folder.join("state");
        fs::create_dir_all(gone.join("Policy/Enrollment")).unwrap();
        fs::write(gone.join("Policy/Enrollment/token"), "t").unwrap();
        let swept = swept(&folder.join("runtime"), &folder, &state);
        let off = managed::stays_off(&state);
        fs::remove_dir_all(&folder).unwrap();
        assert!(
            swept.is_err_and(|why| why.contains("enrolled")),
            "a killed run's {prefix} profile was swept unread"
        );
        assert!(
            off.is_some(),
            "a killed run's {prefix} enrolment wasn't kept"
        );
    }
}

#[test]
fn one_end_kept_and_one_not_counts_as_not_kept() {
    let folder = std::env::temp_dir().join(format!("cul-mixed-{}", std::process::id()));
    let (near, far, state) = (
        folder.join("near"),
        folder.join("far"),
        folder.join("state"),
    );
    for end in [&near, &far] {
        fs::create_dir_all(end.join("Policy/Enrollment")).unwrap();
    }
    fs::write(near.join("Policy/Enrollment/token"), "t").unwrap();
    // A dangling link can't be copied, so the far end's isn't kept.
    std::os::unix::fs::symlink("/nonexistent/token", far.join("Policy/Enrollment/token")).unwrap();
    let found = unenrolled(&[near.as_path(), far.as_path()], &state);
    fs::remove_dir_all(&folder).unwrap();
    assert!(
        matches!(found, Err(Enrolled { ref why, kept: false }) if why.contains("stays at")),
        "an end that couldn't be kept was let go with the one that was: {found:?}"
    );
}

#[test]
fn an_enrolment_that_can_t_be_kept_stays_where_it_is() {
    let folder = std::env::temp_dir().join(format!("cul-unkept-{}", std::process::id()));
    let profile = folder.join("profile-4294967294");
    // A file where the state folder should be, so nothing can be kept.
    let state = folder.join("state");
    fs::create_dir_all(profile.join("Policy/Enrollment")).unwrap();
    fs::write(profile.join("Policy/Enrollment/token"), "t").unwrap();
    fs::write(&state, "not a folder").unwrap();
    drop(Started {
        folders: vec![profile.clone()],
        children: Vec::new(),
        profiles: vec![profile.clone()],
        state: state.clone(),
    });
    let ended_left = profile.exists();
    let swept = sweep(&folder, "profile-", &state);
    let sweep_left = profile.exists();
    fs::remove_dir_all(&folder).unwrap();
    assert!(
        ended_left,
        "an enrolment that couldn't be kept went with the call"
    );
    assert!(
        swept.is_err(),
        "the sweep let a run start past an unkept enrolment"
    );
    assert!(
        sweep_left,
        "the sweep removed an enrolment it couldn't keep"
    );
}

#[test]
fn a_call_held_names_its_run_until_it_ends() {
    let folder = std::env::temp_dir().join(format!("cul-held-{}", std::process::id()));
    fs::create_dir_all(&folder).unwrap();
    let file = folder.join(HELD_AS_A_CALL);
    let held = Held::on(&folder);
    let said = fs::read_to_string(&file);
    let sweep_left = {
        let swept = sweep(&folder, "call-under-load-", &folder.join("state"));
        swept.is_ok() && file.exists()
    };
    drop(held);
    let gone = !file.exists();
    let new_left = folder.join(format!("{HELD_AS_A_CALL}.new")).exists();
    fs::remove_dir_all(&folder).unwrap();
    assert_eq!(
        said.ok(),
        Some(format!("{}\n", std::process::id())),
        "the held call didn't name its run"
    );
    assert!(sweep_left, "a sweep of the runtime folder took a held call");
    assert!(gone, "a call that ended stayed held");
    assert!(!new_left, "the held call's half-written file stayed");
}
