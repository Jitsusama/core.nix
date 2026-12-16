//! The command line's tests, in a file of their own since with the code they
//! passed 800 lines.

use std::fs::{File, TryLockError};

use serde_json::json;

use super::*;
use crate::presence::{Sign, Waiting};
use crate::settings::Here;
use crate::testing::write;

/// A stand-in for the world, saying what each run asked of it.
#[derive(Default)]
struct Fake {
    outcomes: Vec<Outcome>,
    backed_up: Vec<Plugins>,
    /// Where each run was told to publish.
    remotes: Vec<Option<Remote>>,
    opened: Vec<(Vec<PathBuf>, Plugins)>,
    slept: Vec<u64>,
    /// The run's lock file, when the waits, and a chain's opening, should
    /// say whether it's held.
    lock: Option<PathBuf>,
    held_while_waiting: Vec<bool>,
    /// How long each wait really takes, for a test something else moves
    /// on beside.
    naps: Duration,
}

impl Backend for Fake {
    fn back_up(
        &mut self,
        _: &Sources,
        _: &Path,
        remote: Option<&Remote>,
        plugins: &Plugins,
    ) -> Result<Outcome> {
        self.backed_up.push(plugins.clone());
        self.remotes.push(remote.cloned());
        Ok(self.outcomes.remove(0))
    }

    fn open_chain(
        &mut self,
        _: &str,
        _: &str,
        identities: &[PathBuf],
        _: &Path,
        plugins: &Plugins,
    ) -> Result<Repository> {
        self.opened.push((identities.to_vec(), plugins.clone()));
        self.look_at_the_lock();
        Err(Error::Refused("stop".to_owned()))
    }

    fn sleep(&mut self, wait: Duration) {
        self.slept.push(wait.as_secs());
        std::thread::sleep(self.naps);
        self.look_at_the_lock();
    }
}

impl Fake {
    /// Keep whether the run's lock is held now, where a test named it.
    fn look_at_the_lock(&mut self) {
        if let Some(lock) = &self.lock {
            let other = File::open(lock).unwrap();
            self.held_while_waiting
                .push(matches!(other.try_lock(), Err(TryLockError::WouldBlock)));
        }
    }
}

/// The settings of a machine whose stores are in a scratch folder, with
/// these beside them, written there: the file's path.
fn settings_in(root: &Path, more: &[(&str, Value)]) -> String {
    let path = |name: &str| root.join(name).to_string_lossy().into_owned();
    let mut settings = json!({
        "quests": path("q"),
        "rules": path("r.json"),
        "memory": path("m.db"),
        "repository": path("b.git"),
    });
    for (key, value) in more {
        settings[*key] = value.clone();
    }
    write(&root.join("settings.json"), settings.to_string())
        .to_string_lossy()
        .into_owned()
}

/// The settings that publish to a remote, sealed to one recipient.
fn publishing() -> Vec<(&'static str, Value)> {
    vec![
        ("remote", json!("https://example.com/b")),
        ("recipients", json!(["age1x"])),
    ]
}

/// A command's words: its name, the settings and these after them.
fn words(command: &str, settings: String, after: &[&str]) -> Vec<String> {
    [command.to_owned(), "--config".to_owned(), settings]
        .into_iter()
        .chain(after.iter().map(|word| (*word).to_owned()))
        .collect()
}

/// Run a line with a stand-in for the world, in no terminal, returning
/// what it exits with.
fn ran(words: Vec<String>, fake: &mut Fake) -> u8 {
    run_in(&Environment::of([false; 3], &[]), words, fake).code()
}

/// Run a restore with the options, returning its status, the chain asked
/// for, and the identity that exists.
fn restored_with(options: &[&str]) -> (u8, Fake, PathBuf) {
    let scratch = Scratch::new().unwrap();
    restored_in(scratch.path(), options)
}

/// The same in a folder the test keeps, whose lock the stand-in looks at
/// as it opens the chain.
fn restored_in(root: &Path, options: &[&str]) -> (u8, Fake, PathBuf) {
    let identity = write(&root.join("tpm.txt"), "AGE-PLUGIN-TPM-1X\n");
    let settings = settings_in(
        root,
        &[
            ("remote", json!("https://example.com/b")),
            ("identities", json!([identity, root.join("missing.txt")])),
        ],
    );
    let mut line = words("restore", settings, &["--from", "laptop"]);
    line.extend(options.iter().map(|option| (*option).to_owned()));
    let mut fake = Fake {
        lock: Some(root.join("b.git.lock")),
        ..Fake::default()
    };
    let code = ran(line, &mut fake);
    (code, fake, identity)
}

/// Back up through runs ending in these outcomes, returning the status,
/// how many runs there were, and the waits between them.
fn backed_up_to(outcomes: Vec<Outcome>, options: &[&str]) -> (u8, usize, Vec<u64>) {
    let (code, fake) = backed_up_with(&[], options, outcomes);
    (code, fake.backed_up.len(), fake.slept)
}

/// Back up to a remote with these settings beside the stores and these
/// options after the command, through runs ending in these outcomes.
fn backed_up_with(more: &[(&str, Value)], after: &[&str], outcomes: Vec<Outcome>) -> (u8, Fake) {
    let scratch = Scratch::new().unwrap();
    let told: Vec<_> = publishing()
        .into_iter()
        .chain(more.iter().cloned())
        .collect();
    let line = words("back-up", settings_in(scratch.path(), &told), after);
    let mut fake = Fake {
        outcomes,
        ..Fake::default()
    };
    let code = ran(line, &mut fake);
    (code, fake)
}

/// A run that sent nothing since a heavy bundle waits for Joel to be away.
fn waits() -> Outcome {
    Outcome {
        waiting_for_away: Some(Waiting {
            bundles: 1,
            sign: Sign::Mark,
        }),
        ..Outcome::default()
    }
}

fn out_of_reach() -> Outcome {
    Outcome {
        publish_error: Some("pushing: could not resolve host".to_owned()),
        unreachable: true,
        ..Outcome::default()
    }
}

#[test]
fn test_an_option_given_again_takes_the_last_and_a_quest_given_again_adds_one() {
    let backing_up = words(
        "back-up",
        "first.json".to_owned(),
        &["--retries", "1", "--config", "last.json", "--retries", "3"],
    );
    let restoring = words(
        "restore",
        "settings.json".to_owned(),
        &[
            "--from", "laptop", "--from", "desk", "--quest", "A", "-n", "--quest", "B",
        ],
    );

    assert_eq!(
        line(&backing_up, Some(PathBuf::from("named.json"))),
        Ok(Line {
            config: PathBuf::from("last.json"),
            command: Command::BackUp {
                yubikey: false,
                retries: 3,
                now: false,
            },
        })
    );
    assert_eq!(
        line(&restoring, None).map(|line| line.command),
        Ok(Command::Restore {
            source: "desk".to_owned(),
            quests: vec!["A".to_owned(), "B".to_owned()],
            replace: false,
            dry_run: true,
            snapshot: None,
            yubikey: false,
        })
    );
}

#[test]
fn test_a_line_that_cant_be_run_as_given_is_asked_wrongly_and_starts_nothing() {
    let scratch = Scratch::new().unwrap();
    let settings = settings_in(scratch.path(), &publishing());
    for after in [
        // An option only restore reads, one nothing reads, a value left
        // out, and a restore that names no machine.
        vec!["back-up", "--config", &settings, "--from", "laptop"],
        vec!["back-up", "--config", &settings, "--sooner"],
        vec!["back-up", "--config"],
        vec!["back-up"],
        vec!["restore", "--config", &settings],
        vec![
            "restore", "--config", &settings, "--from", "laptop", "--now",
        ],
        vec!["bakc-up", "--config", &settings],
    ] {
        let mut fake = Fake::default();

        let code = ran(
            after.iter().map(|word| (*word).to_owned()).collect(),
            &mut fake,
        );

        assert_eq!(code, Exit::Usage.code(), "{after:?}");
        assert!(
            fake.backed_up.is_empty() && fake.opened.is_empty(),
            "{after:?} started a run"
        );
    }
}

#[test]
fn test_settings_that_cant_be_read_or_used_end_as_configured_wrongly() {
    let scratch = Scratch::new().unwrap();
    let root = scratch.path();
    let missing = root.join("none.json").to_string_lossy().into_owned();
    let unsealed = settings_in(root, &[("remote", json!("https://example.com/b"))]);
    let mut fake = Fake::default();

    let unread = ran(words("back-up", missing, &[]), &mut fake);
    let no_recipient = ran(words("back-up", unsealed, &[]), &mut fake);
    let no_remote = ran(
        words("restore", settings_in(root, &[]), &["--from", "laptop"]),
        &mut fake,
    );

    assert_eq!(
        [unread, no_recipient, no_remote],
        [Exit::Config.code(); 3],
        "settings that can't be read, that publish to nobody, and that restore from nowhere"
    );
    assert!(
        fake.backed_up.is_empty() && fake.opened.is_empty(),
        "a run with unusable settings backed up or opened a chain"
    );
}

#[test]
fn test_the_unit_and_its_notice_read_a_wait_as_77_and_an_hour_left_to_another_as_75() {
    // home.nix counts both a success and notice.sh tells them apart by
    // these numbers, so one moved here alone would ring as a failure or
    // say a backup landed.
    assert_eq!((WAITS_FOR_AWAY.code(), LEFT_TO_ANOTHER.code()), (77, 75));
}

/// Back up with these options after the command while another backup
/// holds the lock for 300 ms, returning the status, how many runs there
/// were, and how long the run took, read before the thread that held
/// the lock is joined. Each look for the lock takes `naps`:
/// with none, a run that only looks for ten minutes has given up long
/// before the other ends.
fn backed_up_beside_another(
    after: &[&str],
    outcome: Outcome,
    naps: Duration,
) -> (u8, usize, Duration) {
    let scratch = Scratch::new().unwrap();
    let held = File::create(scratch.join("b.git.lock")).unwrap();
    held.lock().unwrap();
    let line = words("back-up", settings_in(scratch.path(), &[]), after);
    let mut fake = Fake {
        outcomes: vec![outcome],
        naps,
        ..Fake::default()
    };
    let asked = std::time::Instant::now();
    let running = std::thread::spawn(move || {
        // The other backup's work, which this one must outwait.
        std::thread::sleep(Duration::from_millis(300));
        drop(held);
    });

    let code = ran(line, &mut fake);
    // How long the run itself took, read before the other backup's thread
    // is waited for: joined first, a run that never waited for the lock
    // would still read as 300 ms long.
    let took = asked.elapsed();

    running.join().unwrap();
    (code, fake.backed_up.len(), took)
}

#[test]
fn test_a_back_up_finding_another_running_waits_for_it_and_then_backs_up() {
    let (code, runs, took) = backed_up_beside_another(&[], waits(), Duration::from_millis(10));

    // What the run itself came to, where a run that did nothing for the
    // lock said all was well.
    assert_eq!(code, WAITS_FOR_AWAY.code());
    assert_eq!(runs, 1);
    assert!(
        took >= Duration::from_millis(300),
        "it ran {took:?} in, beside the backup that held the lock"
    );
}

#[test]
fn test_asked_to_send_now_it_waits_for_a_backup_running_to_end() {
    // However long: he is there, asking, and can stop it.
    let (code, runs, took) =
        backed_up_beside_another(&["--now"], Outcome::default(), Duration::ZERO);

    assert_eq!(code, 0);
    assert_eq!(runs, 1);
    assert!(
        took >= Duration::from_millis(300),
        "it ran {took:?} in, beside the backup that held the lock"
    );
}

#[test]
fn test_a_back_up_nobody_asked_for_leaves_the_hour_to_another_still_running_after_ten_minutes() {
    let scratch = Scratch::new().unwrap();
    let held = File::create(scratch.join("b.git.lock")).unwrap();
    held.lock().unwrap();
    let line = words("back-up", settings_in(scratch.path(), &[]), &[]);
    let mut fake = Fake::default();

    let code = ran(line, &mut fake);

    // Neither done, which the notice reads as a backup that landed, nor a
    // failure; and a run that gets the lock at the last has its tries'
    // waits and as long again left of the unit's two hours. The four
    // tries and the two hours are home.nix's, which its check
    // quest-backup-yields-the-processor holds to these numbers.
    assert_eq!(code, LEFT_TO_ANOTHER.code());
    assert_eq!(fake.backed_up.len(), 0);
    assert_eq!(fake.slept.iter().sum::<u64>(), 600);
    let tries: u64 = (1..=4).map(|retry| retry_wait(retry).as_secs()).sum();
    assert!(
        600 + 2 * tries < 2 * 3600,
        "the waits take {} s",
        600 + 2 * tries
    );
    drop(held);
}

/// Back up to a remote, with these settings beside the stores and these
/// options after the command, in a repository whose last run was nine
/// hours ago with the machine asleep for eight of them; returning what
/// each try was told of the machine having woken, and whether the run
/// kept its own look. The wait between its tries really takes over a
/// second, so clocks read afresh at the second try would differ from
/// the first's.
fn backed_up_after_a_night_asleep(more: &[(&str, Value)], after: &[&str]) -> (Vec<bool>, bool) {
    let scratch = Scratch::new().unwrap();
    let repo = scratch.join("b.git");
    std::fs::create_dir(&repo).unwrap();
    away::last_ran(&repo, Duration::from_hours(9), Duration::from_hours(1));
    let asleep_then = std::fs::read_to_string(repo.join("last-run")).unwrap();
    let told: Vec<_> = publishing()
        .into_iter()
        .chain(more.iter().cloned())
        .collect();
    let line = words("back-up", settings_in(scratch.path(), &told), after);
    let mut fake = Fake {
        outcomes: vec![out_of_reach(), Outcome::default()],
        naps: Duration::from_millis(1100),
        ..Fake::default()
    };

    ran(line, &mut fake);

    let began: Vec<_> = fake
        .remotes
        .iter()
        .map(|remote| remote.as_ref().unwrap().presence.began)
        .collect();
    assert_eq!(
        began[0], began[1],
        "what the clocks read as the run began is read once, not at each try"
    );
    let told = fake
        .remotes
        .iter()
        .map(|remote| {
            let presence = &remote.as_ref().unwrap().presence;
            // What the clocks read as the run began goes with it, for a
            // try after a sleep in the middle of the run, where the
            // machine says how long it has slept, as only Linux does.
            assert_eq!(
                presence.began.is_some_and(|began| !began.slept_since()),
                presence.known() && cfg!(target_os = "linux")
            );
            presence.woke
        })
        .collect();
    let looked = std::fs::read_to_string(repo.join("last-run")).unwrap() != asleep_then;
    (told, looked)
}

#[test]
fn test_every_try_of_the_first_run_after_the_machine_slept_is_told_it_woke() {
    let woke = backed_up_after_a_night_asleep(
        &[("here", json!({"seen": "/state/rhythm/seen"}))],
        &["--retries", "1"],
    );

    assert_eq!(woke, (vec![true, true], true));
}

#[test]
fn test_a_machine_given_no_sign_of_joel_isnt_asked_whether_it_slept() {
    let woke = backed_up_after_a_night_asleep(&[], &["--retries", "1"]);

    assert_eq!(woke, (vec![false, false], false));
}

#[test]
fn test_retries_past_what_a_run_can_count_are_refused_untried() {
    let tried = backed_up_to(vec![], &["--retries", "5000000000"]);

    assert_eq!(tried, (Exit::Usage.code(), 0, vec![]));
}

#[test]
fn test_opens_with_the_identities_this_machine_holds() {
    let (code, fake, identity) = restored_with(&[]);

    // The stand-in refuses every chain, which a restore ends as refused.
    assert_eq!(code, Exit::Refused.code());
    assert_eq!(fake.opened, [(vec![identity], Plugins::none())]);
    // It holds the lock a backup takes while it opens the chain, so it
    // lands in no store a backup is reading.
    assert_eq!(fake.held_while_waiting, [true]);
}

#[test]
fn test_a_restore_finding_a_backup_running_waits_for_it_and_then_opens_the_chain() {
    let scratch = Scratch::new().unwrap();
    let held = File::create(scratch.join("b.git.lock")).unwrap();
    held.lock().unwrap();
    let asked = std::time::Instant::now();
    let running = std::thread::spawn(move || {
        std::thread::sleep(Duration::from_millis(300));
        drop(held);
    });

    let (code, fake, _) = restored_in(scratch.path(), &[]);
    let took = asked.elapsed();

    running.join().unwrap();
    assert_eq!(code, Exit::Refused.code());
    assert_eq!(fake.held_while_waiting, [true]);
    assert!(
        took >= Duration::from_millis(300),
        "it opened the chain {took:?} in, beside the backup that held the lock"
    );
}

#[test]
fn test_a_line_that_names_no_settings_takes_those_the_environment_names() {
    let typed =
        |after: &[&str]| -> Vec<String> { after.iter().map(|word| (*word).to_owned()).collect() };
    let named = || Some(PathBuf::from("named.json"));

    // The wrapper's, where the line names none; the line's own, where it
    // names one; and a value left off the line's end is said as that.
    assert_eq!(
        line(&typed(&["back-up"]), named()).map(|line| line.config),
        Ok(PathBuf::from("named.json"))
    );
    assert_eq!(
        line(&typed(&["back-up", "--config", "own.json"]), named()).map(|line| line.config),
        Ok(PathBuf::from("own.json"))
    );
    let short = line(&typed(&["restore", "--from"]), named()).unwrap_err();
    assert!(
        format!("{short:?}").contains("--from needs a value"),
        "{short:?}"
    );
}

#[test]
fn test_a_restore_with_nothing_to_open_the_chain_is_asked_wrongly_and_opens_none() {
    let scratch = Scratch::new().unwrap();
    let settings = settings_in(
        scratch.path(),
        &[
            ("remote", json!("https://example.com/b")),
            ("identities", json!([scratch.join("missing.txt")])),
        ],
    );
    let mut fake = Fake::default();

    let code = ran(words("restore", settings, &["--from", "laptop"]), &mut fake);

    assert_eq!(code, Exit::Usage.code());
    assert_eq!(fake.opened, []);
}

#[test]
fn test_backs_up_carrying_on_through_a_yubikey_when_asked() {
    let (code, fake) = backed_up_with(&[], &["--yubikey"], vec![Outcome::default()]);

    assert_eq!(code, 0);
    assert_eq!(fake.backed_up, [Plugins::yubikey()]);
    assert_eq!(Plugins::yubikey().names(), ["fido2-hmac"]);
    assert!(
        Plugins::yubikey().interactive(),
        "a YubiKey's plugin has to ask at the terminal"
    );
}

#[test]
fn test_tries_a_remote_out_of_reach_again_when_asked() {
    let pushed = Outcome {
        pushed: true,
        ..Outcome::default()
    };

    let tried = backed_up_to(
        vec![out_of_reach(), out_of_reach(), pushed],
        &["--retries", "4"],
    );

    assert_eq!(tried, (0, 3, vec![120, 300]));
}

#[test]
fn test_gives_up_on_a_remote_out_of_reach_after_its_retries() {
    let tried = backed_up_to(vec![out_of_reach(); 5], &["--retries", "4"]);

    assert_eq!(tried, (1, 5, vec![120, 300, 900, 1800]));
}

#[test]
fn test_retries_past_the_schedule_wait_as_long_as_its_last() {
    let tried = backed_up_to(vec![out_of_reach(); 6], &["--retries", "5"]);

    assert_eq!(tried, (1, 6, vec![120, 300, 900, 1800, 1800]));
}

#[test]
fn test_every_wait_a_run_may_take_fits_within_its_hour() {
    let waited: u64 = (1..=4).map(|retry| retry_wait(retry).as_secs()).sum();

    assert!(waited < 3600, "the waits take {waited} s of the hour");
}

#[test]
fn test_holds_its_lock_through_the_waits_between_tries() {
    let scratch = Scratch::new().unwrap();
    let line = words(
        "back-up",
        settings_in(scratch.path(), &publishing()),
        &["--retries", "2"],
    );
    let mut fake = Fake {
        outcomes: vec![out_of_reach(); 3],
        lock: Some(scratch.join("b.git.lock")),
        ..Fake::default()
    };

    let code = ran(line, &mut fake);

    assert_eq!(code, 1);
    assert_eq!(
        fake.held_while_waiting,
        [true, true],
        "the run let go of its lock while it waited to try again"
    );
}

#[test]
fn test_fails_at_once_on_a_remote_out_of_reach_unless_asked_to_retry() {
    let tried = backed_up_to(vec![out_of_reach()], &[]);

    assert_eq!(tried, (1, 1, vec![]));
}

#[test]
fn test_never_retries_a_push_the_remote_refused() {
    let refused = Outcome {
        publish_error: Some("pushing: another machine is writing it".to_owned()),
        ..Outcome::default()
    };

    let tried = backed_up_to(vec![refused], &["--retries", "3"]);

    assert_eq!(tried, (1, 1, vec![]));
}

#[test]
fn test_a_run_whose_heavy_bundle_waits_ends_refused_and_isnt_tried_again() {
    let tried = backed_up_to(vec![waits()], &["--retries", "3"]);

    assert_eq!(tried, (WAITS_FOR_AWAY.code(), 1, vec![]));
}

#[test]
fn test_a_try_that_reaches_the_remote_and_waits_ends_the_tries_refused() {
    let tried = backed_up_to(vec![out_of_reach(), waits()], &["--retries", "4"]);

    assert_eq!(tried, (WAITS_FOR_AWAY.code(), 2, vec![120]));
}

#[test]
fn test_the_signs_of_joel_the_settings_name_reach_the_backup() {
    let here = json!({
        "mark": "/run/user/1000/someone-at-the-machine",
        "seen": "/state/rhythm/seen",
        "within_seconds": 300,
        "call": ["/bin/a-call-is-on"],
    });

    let (code, fake) = backed_up_with(&[("here", here)], &[], vec![Outcome::default()]);

    let remote = fake.remotes[0].as_ref().unwrap();
    assert_eq!(code, 0);
    assert_eq!(
        remote.presence,
        Presence {
            mark: Some(PathBuf::from("/run/user/1000/someone-at-the-machine")),
            seen: Some(PathBuf::from("/state/rhythm/seen")),
            within: Duration::from_mins(5),
            call: vec!["/bin/a-call-is-on".to_owned()],
            woke: false,
            began: remote.presence.began,
        }
    );
    assert_eq!(
        remote.presence.began.is_some(),
        cfg!(target_os = "linux"),
        "only Linux says how long a machine has slept"
    );
    assert_eq!(remote.limits, Limits::default());
}

#[test]
fn test_a_machine_given_no_sign_of_joel_keeps_none() {
    let (_, fake) = backed_up_with(&[], &[], vec![Outcome::default()]);

    let remote = fake.remotes[0].as_ref().unwrap();
    assert!(
        !remote.presence.known(),
        "a machine given no sign of him read as knowing where he is"
    );
    assert_eq!(remote.presence.within, Duration::from_mins(10));
}

#[test]
fn test_asked_to_send_now_a_heavy_bundle_waits_no_run_and_a_long_chain_still_waits() {
    let (_, fake) = backed_up_with(&[], &["--now"], vec![Outcome::default()]);

    let limits = fake.remotes[0].as_ref().unwrap().limits;
    assert_eq!(
        limits,
        Limits {
            heavy_waits_runs: 0,
            ..Limits::default()
        }
    );
}

#[test]
fn test_a_relative_mark_is_in_the_runtime_folder_and_an_absolute_one_where_it_says() {
    let absolute = Path::new("/elsewhere/someone-at-the-machine");
    let relative = Path::new("someone-at-the-machine");
    let runtime = Path::new("/run/user/1000");

    assert_eq!(
        in_runtime_folder(absolute, Some(runtime)).as_deref(),
        Some(absolute)
    );
    assert_eq!(
        in_runtime_folder(relative, Some(runtime)).as_deref(),
        Some(Path::new("/run/user/1000/someone-at-the-machine"))
    );
    assert_eq!(in_runtime_folder(relative, None), None);
    // Set and empty, or no whole path: joined, the mark would be looked
    // for wherever the run started, and never be there.
    for named_badly in ["", "run/user/1000"] {
        assert_eq!(
            in_runtime_folder(relative, Some(Path::new(named_badly))),
            None,
            "{named_badly:?}"
        );
    }
}

#[test]
fn test_a_relative_mark_the_settings_name_is_looked_for_in_the_runtime_folder() {
    let settings = Settings {
        remote: Some("https://example.com/b".to_owned()),
        recipients: vec!["age1x".to_owned()],
        here: Here {
            mark: Some(PathBuf::from("someone-at-the-machine")),
            ..Here::default()
        },
        ..Settings::default()
    };

    let remote = remote_of(&settings, false, Some(Path::new("/run/user/1000")))
        .unwrap()
        .unwrap();
    let nowhere = remote_of(&settings, false, None);

    assert_eq!(
        remote.presence.mark.as_deref(),
        Some(Path::new("/run/user/1000/someone-at-the-machine"))
    );
    // Refused, rather than run as though no mark were kept.
    assert!(
        nowhere.is_err_and(|refused| refused.contains("XDG_RUNTIME_DIR")),
        "a mark with no folder to be in was let by"
    );
}

#[test]
fn test_opens_with_a_yubikey_alone_asking_at_the_terminal() {
    let (code, fake, _) = restored_with(&["--yubikey"]);

    assert_eq!(code, Exit::Refused.code());
    assert_eq!(fake.opened, [(vec![], Plugins::yubikey())]);
}

#[test]
fn test_a_try_says_which_of_how_many_it_is_when_a_run_may_try_again() {
    assert_eq!(
        [try_of(0, 3), try_of(3, 3), try_of(0, 0)],
        ["try 1 of 4: ", "try 4 of 4: ", ""]
    );
}

#[test]
fn test_a_negative_retry_count_is_asked_wrongly() {
    let tried = backed_up_to(vec![], &["--retries", "-1"]);

    assert_eq!(tried, (Exit::Usage.code(), 0, vec![]));
}
