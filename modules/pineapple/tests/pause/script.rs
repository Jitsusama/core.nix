//! The script another machine runs for a stop or its resume, against a
//! fake mycelium on its path: what it writes there, which starts it
//! refuses or lets go, and how it ends.

use std::fs;
use std::path::Path;
use std::process::{Command, Stdio};
use std::sync::PoisonError;

use pineapple::pause;

use super::realms::{MIDDLE_OPEN, READ, Read};
use super::shell::{
    SHELL, answering, listing, script_against, script_answered, script_bare, script_bare_with,
    script_ends, script_in, script_run, starts_stand,
};
use super::{FORKS, json, scratch};

mod copies;
mod heard;
mod kept;
mod late;
mod marks;
mod turns;
mod twice;

/// Names each other shell the script's cases are to pass under, as a
/// path is written. The package names dash and busybox's sh, which read
/// sh as it is written down and little more, where its build's own sh
/// is bash.
const SHELLS: &str = "PINEAPPLE_SCRIPT_SHELLS";

/// Runs the script's cases again with `shell` named as theirs, answering
/// whether they passed and what the run printed. Their scratch folders
/// go in one of this run's own, named `kept`, and go with it, since a
/// case that fails leaves its own behind.
fn cases_under(shell: &Path, kept: &str) -> (bool, String) {
    let theirs = scratch(kept);
    let cases = {
        let _held = FORKS.lock().unwrap_or_else(PoisonError::into_inner);
        Command::new(std::env::current_exe().expect("these cases' own program"))
            .arg("script::")
            .env(SHELL, shell)
            .env("TMPDIR", &theirs)
            .env_remove(SHELLS)
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .expect("the cases start")
    };
    let ran = cases.wait_with_output().expect("the cases end");
    let _ = fs::remove_dir_all(&theirs);
    (
        ran.status.success(),
        String::from_utf8_lossy(&ran.stdout).into_owned(),
    )
}

#[test]
fn the_cases_pass_under_each_other_shell_named() {
    // The cases run again under a shell named run this one too, which
    // names no more.
    if std::env::var_os(SHELL).is_some() {
        return;
    }
    let (_, said) = cases_under(Path::new("/no/such/shell"), "script-under-none");
    for case in [
        "the_script_says_it_began_before_anything_else",
        "a_stop_with_no_mycelium_there_leaves_its_resume_nothing_to_fail_on",
    ] {
        assert!(
            said.contains(&format!("script::{case} ... FAILED")),
            "a case run with a shell named that isn't there fails, on a whole path and on \
             a bare one, so the shell named is the one each runs the script under: {said}"
        );
    }
    let passed: Vec<&str> = said
        .lines()
        .filter(|line| line.ends_with(" ... ok"))
        .collect();
    assert_eq!(
        passed,
        ["test script::the_cases_pass_under_each_other_shell_named ... ok"],
        "and no case but this one, which runs none there, passes without the shell named"
    );
    let shells = std::env::var_os(SHELLS).unwrap_or_default();
    let shells = std::env::split_paths(&shells).filter(|shell| !shell.as_os_str().is_empty());
    for (nth, shell) in shells.enumerate() {
        let (passed, said) = cases_under(&shell, &format!("script-under-{nth}"));
        assert!(
            passed && said.contains("script::the_script_says_it_began_before_anything_else ... ok"),
            "the script's cases don't pass under {}: {said}",
            shell.display()
        );
    }
}

#[test]
fn what_a_run_is_given_reaches_the_script_as_it_was_written() {
    let home = scratch("script-quoted");
    let realm = "it's $(: >\"$HOME/ran\") `: >\"$HOME/ran\"` -x\n\\t two  lines";
    let said = pause::record("stop-all-1", "it's $(: >\"$HOME/ran\") `here\\there`", 1);
    let fake = "#!/bin/sh\nprintf '[%s]' \"$@\" >>\"$HOME/asked\"\ncase \"$2\" in\n\
                stop) echo '{\"Ok\":{\"Starts\":{\"stopped\":true}}}';;\n\
                *) echo '{\"Ok\":{\"Starts\":{\"stopped\":false}}}';;\nesac\n";
    let made = [("mycelium", fake)];
    let stop = script_bare_with(&home, &said, "stop", Some(realm), &made);
    let asked = |act: &str| format!("[starts][{act}][--realm][{realm}]");
    assert_eq!(
        (stop.asked, stop.ended),
        (asked("list") + &asked("stop"), Some(0)),
        "a realm reaches mycelium as the one word it is, whatever sh would make of it, \
         in the list and in the hold asked after it: {:?}",
        stop.said
    );
    let resume = script_bare_with(&home, &said, "resume", Some(realm), &made);
    assert_eq!(
        (resume.asked, resume.ended),
        (asked("resume"), Some(0)),
        "and in the resume: {:?}",
        resume.said
    );
    assert_eq!(
        fs::read_to_string(home.join(".local/state/pineapple/stops/stop-all-1.json")).ok(),
        Some(format!("{said}\n")),
        "and the stop is written there byte for byte as it was said"
    );
    assert!(
        !home.join("ran").exists(),
        "with nothing in either run as a command"
    );
    let _ = fs::remove_dir_all(&home);
}

#[test]
fn a_refusal_after_a_list_that_said_open_oddly_is_forgotten_unasked() {
    let home = scratch("script-middle-open");
    let said = pause::record("stop-all-1", "here", 1);
    let fake = answering(MIDDLE_OPEN, REFUSAL, 0);
    let stop = script_against(&home, &said, "stop", None, &fake);
    let told = format!(
        "agents' starts weren't refused, nor listed before, so a resume leaves them: \
         mycelium answered {REFUSAL}"
    );
    assert_eq!(
        (stop.asked.as_str(), stop.ended, stop.told()),
        ("starts list\nstarts stop\n", Some(70), Some(told.as_str())),
        "a list read here as not saying, which pineapple reads on its own machine as \
         open, isn't asked again after a refusal"
    );
    assert_eq!(
        script_run(&home, &said, "resume", false),
        "",
        "and the hold is forgotten, as it is there"
    );
    let _ = fs::remove_dir_all(&home);
}

#[test]
fn a_stop_with_no_mycelium_there_leaves_its_resume_nothing_to_fail_on() {
    let home = scratch("script-bare");
    let said = pause::record("stop-all-1", "here", 1);
    let stop = script_bare(&home, &said, "stop", None);
    assert_eq!(
        (stop.ended, stop.said.as_str()),
        (Some(127), "pineapple: begun there\nno mycelium here\n"),
        "the stop can't refuse starts, and says no more than that where id named the \
         login whose profile it looked in"
    );
    let resume = script_bare(&home, &said, "resume", None);
    assert_eq!(
        resume.ended,
        Some(0),
        "the stop refused nothing there, so its resume ends well: {:?}",
        resume.said
    );
    let _ = fs::remove_dir_all(&home);
}

#[test]
fn a_login_id_cant_name_is_looked_past_and_told_only_where_none_is_found() {
    const UNNAMED: &str = "pineapple: begun there\nno mycelium here, and id named no login \
                           whose profile to look in\n";
    let home = scratch("script-nameless");
    let said = pause::record("stop-all-1", "here", 1);
    // As id fails where the login has no name: its number said in the
    // name's place, and why on its error output.
    let nameless = "#!/bin/sh\necho 'id: cannot find name for user ID 7' >&2\necho 7\nexit 1\n";
    for (id, how) in [(nameless, "fails"), ("", "isn't there")] {
        let stop = script_bare_with(&home, &said, "stop", None, &[("id", id)]);
        assert_eq!(
            (stop.ended, stop.said.as_str()),
            (Some(127), UNNAMED),
            "where id {how} and no mycelium is found, what id or sh said of that isn't \
             the line Joel is told, and he is told the login's profile went unlooked in"
        );
        assert_eq!(
            home.join("bare/id").exists(),
            !id.is_empty(),
            "and an id that {how} is on that path only where it is made with a script"
        );
    }
    // An id that says the number and ends well, where the login has no
    // name: the number is taken as a name.
    let numbered = "#!/bin/sh\necho 7\n";
    let stop = script_bare_with(&home, &said, "stop", None, &[("id", numbered)]);
    assert_eq!(
        (stop.ended, stop.said.as_str()),
        (Some(127), "pineapple: begun there\nno mycelium here\n"),
        "where id says a number and ends well, the profile that names isn't there and \
         is passed over, and nothing is said of id"
    );
    let profile = home.join(".nix-profile/bin");
    fs::create_dir_all(&profile).expect("a profile's folder");
    let fake = "#!/bin/sh\necho \"$@\" >>\"$HOME/asked\"\ncase \"$2\" in\n\
                list) echo '{\"Ok\":{\"Starts\":{\"stopped\":false,\"newest\":[]}}}';;\n\
                *) echo '{\"Ok\":{\"Starts\":{\"stopped\":true,\"newest\":[]}}}';;\nesac\n";
    {
        let _held = FORKS.lock().unwrap_or_else(PoisonError::into_inner);
        crate::shell_written::program(&profile.join("mycelium"), fake);
    }
    let stop = script_bare_with(&home, &said, "stop", None, &[("id", nameless)]);
    assert_eq!(
        (stop.asked.as_str(), stop.ended, stop.told()),
        ("starts list\nstarts stop\n", Some(0), None),
        "and the script looks on past the profile it couldn't name, so a mycelium in \
         the next place it looks is asked and nothing is said of id: {:?}",
        stop.said
    );
    let _ = fs::remove_dir_all(&home);
}

#[test]
fn the_script_reads_a_refusal_with_only_the_few_programs_it_names() {
    let home = scratch("script-bare-refused");
    let said = pause::record("stop-all-1", "here", 1);
    let fake = "#!/bin/sh\ncase \"$2\" in\n\
                list) echo '{\"Ok\":{\"Starts\":{\"stopped\":false,\"newest\":[]}}}';;\n\
                *) echo '{\"Err\":\"read-only\"}';;\nesac\n";
    let stop = script_bare(&home, &said, "stop", Some(fake));
    assert_eq!(
        (stop.ended, stop.told()),
        (
            Some(70),
            Some(r#"agents' starts weren't refused: mycelium answered {"Err":"read-only"}"#)
        ),
        "a refused hold is read and told where the path holds sh, mkdir, mv, tr and rm alone"
    );
    assert!(
        !home
            .join(".local/state/pineapple/stops/stop-all-1.stopped")
            .exists(),
        "and its mark taken away, which reading the refusal and removing the mark each need"
    );
    let _ = fs::remove_dir_all(&home);
}

#[test]
fn the_stop_notes_its_realms_before_its_record_lands() {
    let home = scratch("script-noted-first");
    let said = pause::record("stop-all-1", "here", 1);
    let stops = home.join(".local/state/pineapple/stops");
    fs::create_dir_all(stops.join("stop-all-1.realms-noted")).expect("a folder in the way");
    let ran = script_in(&home, &said, "stop", Some("work"), false, 0);
    assert_ne!(
        ran.ended,
        Some(0),
        "the stop can't note its realms: {:?}",
        ran.said
    );
    assert!(
        !stops.join("stop-all-1.json").exists(),
        "so no record lands that a resume would read as an older stop's"
    );
    let _ = fs::remove_dir_all(&home);
}

#[test]
fn the_script_says_it_began_before_anything_else() {
    let home = scratch("script-begun");
    let said = pause::record("stop-all-1", "here", 1);
    let ran = script_in(&home, &said, "stop", None, false, 255);
    assert_eq!(
        ran.said.lines().next(),
        Some("pineapple: begun there"),
        "a link dropped after this word reads as a stop that may have run: {:?}",
        ran.said
    );
    let _ = fs::remove_dir_all(&home);
}

#[test]
fn the_script_lets_go_only_the_starts_each_realm_refused() {
    let home = scratch("script-realms");
    let said = pause::record("stop-all-1", "here", 1);
    let run = |act: &str, realm: &str| script_in(&home, &said, act, Some(realm), false, 0);
    assert_eq!(
        run("stop", "work").asked,
        "starts list --realm work\nstarts stop --realm work\n",
        "the stop refuses one realm's starts"
    );
    let personal = run("resume", "personal");
    assert_eq!(
        (personal.asked.as_str(), personal.ended),
        ("", Some(0)),
        "a realm the stop never refused keeps the starts Joel refused there himself"
    );
    assert_eq!(
        run("resume", "work").asked,
        "starts resume --realm work\n",
        "while the realm it did refuse is let go"
    );
    let _ = fs::remove_dir_all(&home);
}

#[test]
fn the_script_never_ends_as_mycelium_does_a_command_it_never_ran() {
    let said = pause::record("stop-all-1", "here", 1);
    let stopping = scratch("script-ends-stop");
    let (_, stop) = script_ends(&stopping, &said, "stop", false, 255);
    let resuming = scratch("script-ends-resume");
    script_run(&resuming, &said, "stop", false);
    let (_, resume) = script_ends(&resuming, &said, "resume", false, 255);
    assert_eq!(
        (stop, resume),
        (Some(70), Some(70)),
        "a mycelium there failing to refuse or let go of starts ends the script with its own \
         code, never mycelium's 255 for a command it never ran"
    );
    let _ = fs::remove_dir_all(&stopping);
    let _ = fs::remove_dir_all(&resuming);
}

#[test]
fn the_script_a_machine_runs_writes_the_stop_and_stops_its_starts() {
    let home = scratch("script");
    let said = pause::record("stop-all-1", "here", 1);
    assert_eq!(
        script_run(&home, &said, "stop", false),
        "starts list\nstarts stop\n",
        "it refuses its agents' starts"
    );
    let kept = json(&home.join(".local/state/pineapple/stops/stop-all-1.json"));
    assert_eq!(kept, said, "the machine keeps the same stop, whole");
    assert_eq!(
        script_run(&home, &said, "resume", false),
        "starts resume\n",
        "and lets them go again on the resume"
    );
    assert_eq!(
        script_run(&home, &said, "resume", true),
        "",
        "a resume tried again, its answer having come late, lets nothing go twice"
    );
    let _ = fs::remove_dir_all(&home);
}

#[test]
fn a_realm_refused_before_the_stop_leaves_every_realm_it_never_refused() {
    let home = scratch("script-realms-kept");
    let said = pause::record("stop-all-1", "here", 1);
    let work = script_in(&home, &said, "stop", Some("work"), true, 0);
    assert_eq!(
        work.asked, "starts list --realm work\n",
        "a realm whose starts Joel already refused isn't refused again"
    );
    let personal = script_in(&home, &said, "resume", Some("personal"), false, 0);
    assert_eq!(
        personal.asked, "",
        "nor is a realm the stop never refused let go, though the stop refused none"
    );
    let _ = fs::remove_dir_all(&home);
}

#[test]
fn the_marks_the_script_leaves_are_the_ones_a_typed_resume_reads_for_starts_refused_here() {
    let home = scratch("script-marks-read");
    let said = pause::record("stop-all-1", "here", 1);
    let stops = home.join(".local/state/pineapple/stops");
    let ids = ["stop-all-1".to_owned()];
    let refused = || pause::typed::refused_here(&stops, &ids);
    script_in(&home, &said, "stop", Some("work"), false, 0);
    let in_work = refused();
    script_run(&home, &said, "stop", false);
    let in_both = refused();
    script_in(&home, &said, "resume", Some("work"), false, 0);
    let in_its_own = refused();
    script_run(&home, &said, "resume", false);
    assert!(
        in_work == ["stop-all-1 (in work)"]
            && in_both == ["stop-all-1", "stop-all-1 (in work)"]
            && in_its_own == ["stop-all-1"]
            && refused().is_empty(),
        "what the script itself writes beside a stop's record is read as the starts it \
         refused here, mycelium's own realm bare and another by its name, each until \
         the script's resume there lets it go: {in_work:?} {in_both:?} {in_its_own:?} \
         {:?}",
        refused()
    );
    let _ = fs::remove_dir_all(&home);
}

#[test]
fn a_typed_resume_reads_each_stop_by_its_own_marks_where_ones_id_goes_on_from_anothers() {
    let home = scratch("script-marks-named");
    let said = pause::record("stop-all-1", "here", 1);
    let other = pause::record("stop-all-1.stopped-lab", "here", 2);
    let stops = home.join(".local/state/pineapple/stops");
    let refused = |id: &str| pause::typed::refused_here(&stops, &[id.to_owned()]);
    // A realm whose name isn't a file's as it stands.
    script_in(&home, &said, "stop", Some("home lab"), false, 0);
    // A stop whose id is what the first's mark for a realm is, which
    // the first then refuses too.
    script_run(&home, &other, "stop", false);
    script_in(&home, &said, "stop", Some("lab"), false, 0);
    let (first, second) = (refused("stop-all-1"), refused("stop-all-1.stopped-lab"));
    script_in(&home, &said, "resume", Some("home lab"), false, 0);
    script_in(&home, &said, "resume", Some("lab"), false, 0);
    assert!(
        first == ["stop-all-1 (in home-lab)", "stop-all-1 (in lab)"]
            && second == ["stop-all-1.stopped-lab"]
            && refused("stop-all-1").is_empty(),
        "a realm the script marks under its name as a file's is read by that name, \
         until its resume there lets it go, and what the script leaves for a stop \
         whose id is such a mark is read as that stop's and no realm of the \
         first's, whose own mark of that name is still its realm's: {first:?} \
         {second:?} {:?}",
        refused("stop-all-1")
    );
    let _ = fs::remove_dir_all(&home);
}

#[test]
fn the_script_lets_go_whole_a_stop_made_before_stops_noted_their_realms() {
    let home = scratch("script-realms-older");
    let said = pause::record("stop-all-1", "here", 1);
    script_in(&home, &said, "stop", Some("work"), false, 0);
    let stops = home.join(".local/state/pineapple/stops");
    for note in ["stop-all-1.realms-noted", "stop-all-1.stopped-work"] {
        fs::remove_file(stops.join(note)).expect("the stop's note of its realms");
    }
    assert_eq!(
        script_in(&home, &said, "resume", Some("personal"), false, 0).asked,
        "starts resume --realm personal\n",
        "an older stop says nothing of the realms it refused, so each is let go"
    );
    let _ = fs::remove_dir_all(&home);
}

#[test]
fn a_stop_that_failed_refusing_starts_still_has_them_let_go() {
    let home = scratch("script-stop-failed");
    let said = pause::record("stop-all-1", "here", 1);
    let stop = script_in(&home, &said, "stop", None, false, 1);
    assert_eq!(
        stop.ended,
        Some(70),
        "the stop ends failed: {:?}",
        stop.said
    );
    assert_eq!(
        script_run(&home, &said, "resume", false),
        "starts resume\n",
        "starts it may have refused before failing are let go on the resume"
    );
    let _ = fs::remove_dir_all(&home);
}

#[test]
fn the_script_leaves_starts_refused_there_before_it_refused() {
    let home = scratch("script-kept");
    let said = pause::record("stop-all-1", "here", 1);
    assert_eq!(
        script_run(&home, &said, "stop", true),
        "starts list\n",
        "starts already refused aren't refused again"
    );
    assert_eq!(
        script_run(&home, &said, "resume", true),
        "",
        "nor let go on the resume"
    );
    assert_eq!(
        script_run(&home, &said, "resume", true),
        "",
        "nor on one tried again"
    );
    let _ = fs::remove_dir_all(&home);
}

#[test]
fn an_older_stop_that_found_starts_refused_leaves_them_so_too() {
    let home = scratch("script-kept-older");
    let said = pause::record("stop-all-1", "here", 1);
    script_run(&home, &said, "stop", true);
    // A stop made before stops noted their realms left no such note.
    fs::remove_file(home.join(".local/state/pineapple/stops/stop-all-1.realms-noted"))
        .expect("the stop's note of its realms");
    assert_eq!(
        script_run(&home, &said, "resume", true),
        "",
        "a stop that says nothing of its realms still says which starts it found refused, \
         and its resume leaves those as Joel had them"
    );
    let _ = fs::remove_dir_all(&home);
}

#[test]
fn a_refusal_mycelium_prints_there_ends_the_script_failed() {
    let home = scratch("script-refused");
    let said = pause::record("stop-all-1", "here", 1);
    let refusal = r#"{"Err":"the stop could not be changed: read-only"}"#;
    let stop = script_answered(&home, &said, "stop", None, false, refusal, 0);
    let told = format!("agents' starts weren't refused: mycelium answered {refusal}");
    assert_eq!(
        (stop.ended, stop.told()),
        (Some(70), Some(told.as_str())),
        "a refused hold on starts, though mycelium ends 0, is a stop that failed there, \
         told as the hold on starts it was"
    );
    let resume = script_answered(&home, &said, "resume", None, false, refusal, 0);
    assert_eq!(
        (resume.asked.as_str(), resume.ended),
        ("", Some(0)),
        "a hold the node refused left nothing to let go, so its resume asks nothing of a \
         node that would go on refusing, and ends: {:?}",
        resume.said
    );
    let _ = fs::remove_dir_all(&home);
}

#[test]
fn a_resume_mycelium_refuses_there_is_asked_again() {
    let home = scratch("script-resume-refused");
    let said = pause::record("stop-all-1", "here", 1);
    script_run(&home, &said, "stop", false);
    let refusal = r#"{"Err":"the stop could not be changed: read-only"}"#;
    let held = starts_stand(true);
    for answer in [refusal, r#"{"Ok":"Done"}"#, held.as_str(), ""] {
        let resume = script_answered(&home, &said, "resume", None, false, answer, 0);
        assert_eq!(
            (resume.asked.as_str(), resume.ended),
            ("starts resume\n", Some(70)),
            "a stop that took isn't resumed by {answer:?}, though mycelium ends 0: {:?}",
            resume.said
        );
        assert!(
            !home
                .join(".local/state/pineapple/stops/stop-all-1.resumed")
                .exists(),
            "which marks nothing resumed"
        );
    }
    for nothing in ["", " \t "] {
        let quiet = script_answered(&home, &said, "resume", None, false, nothing, 0);
        assert_eq!(
            quiet.told(),
            Some("agents' starts weren't let go: mycelium answered nothing"),
            "an answer of {nothing:?} is told as an empty one, as here"
        );
    }
    // The one answer this machine reads and the script can't: the starts
    // were let go, and the resume is asked each minute all the same.
    let middle = r#"{"Ok":{"Starts":{"at":1,"stopped":false,"newest":[]}}}"#;
    let unread = script_answered(&home, &said, "resume", None, false, middle, 0);
    assert_eq!(
        (unread.ended, unread.told()),
        (
            Some(70),
            Some(format!("agents' starts weren't let go: mycelium answered {middle}").as_str())
        ),
        "a resume answered with `stopped` between two other things is untold there"
    );
    assert_eq!(
        script_run(&home, &said, "resume", false),
        "starts resume\n",
        "so the resume tried again asks again"
    );
    let _ = fs::remove_dir_all(&home);
}

const OPEN: &str = r#"{"Ok":{"Starts":{"stopped":false,"newest":[]}}}"#;
const HELD: &str = r#"{"Ok":{"Starts":{"stopped":true,"newest":[]}}}"#;
const REFUSAL: &str = r#"{"Err":"the newest starts couldn't be read"}"#;

#[test]
fn a_refusal_that_follows_a_hold_that_landed_is_a_stop_that_took() {
    let home = scratch("script-refused-landed");
    let said = pause::record("stop-all-1", "here", 1);
    let landed = listing(&[(OPEN, 0), (HELD, 0)], REFUSAL, 0);
    let stop = script_against(&home, &said, "stop", Some("work"), &landed);
    assert_eq!(
        (stop.asked.as_str(), stop.ended),
        (
            "starts list --realm work\nstarts stop --realm work\nstarts list --realm work\n",
            Some(0)
        ),
        "a refused hold on starts the list said stood open has the list asked once more, \
         and where it says they stand refused after all the stop took there: {:?}",
        stop.said
    );
    assert_eq!(
        script_in(&home, &said, "resume", Some("work"), false, 0).asked,
        "starts resume --realm work\n",
        "so the resume lets it go, each asked in the stop's realm"
    );
    let elsewhere = scratch("script-refused-unlanded");
    let stop = script_against(
        &elsewhere,
        &said,
        "stop",
        None,
        &answering(OPEN, REFUSAL, 0),
    );
    let told = format!("agents' starts weren't refused: mycelium answered {REFUSAL}");
    assert_eq!(
        (stop.asked.as_str(), stop.ended, stop.told()),
        (
            "starts list\nstarts stop\nstarts list\n",
            Some(70),
            Some(told.as_str())
        ),
        "while a hold the list says never landed is told as one"
    );
    assert_eq!(
        script_run(&elsewhere, &said, "resume", false),
        "",
        "and has nothing asked of its resume"
    );
    let _ = fs::remove_dir_all(&home);
    let _ = fs::remove_dir_all(&elsewhere);
}

#[test]
fn a_refusal_the_list_no_longer_speaks_to_is_kept_and_told_so() {
    let said = pause::record("stop-all-1", "here", 1);
    // A list that fails says nothing, whatever it printed as it did.
    for (name, after) in [("fails", (OPEN, 1)), ("refuses", (REFUSAL, 0))] {
        let home = scratch(&format!("script-list-{name}"));
        let fake = listing(&[(OPEN, 0), after], REFUSAL, 0);
        let stop = script_against(&home, &said, "stop", None, &fake);
        let told = format!(
            "agents' starts may not be refused, as their list no longer says: mycelium \
             answered {REFUSAL}"
        );
        assert_eq!(
            (stop.asked.as_str(), stop.ended, stop.told()),
            (
                "starts list\nstarts stop\nstarts list\n",
                Some(70),
                Some(told.as_str())
            ),
            "only a list that says the starts stand open shows a refused hold never landed; \
             one that {name} ends the script with its own code, told as it is and not as \
             the list's own complaint"
        );
        assert_eq!(
            script_run(&home, &said, "resume", false),
            "starts resume\n",
            "and keeps the hold to be let go, since one forgotten outlasts its resume untold"
        );
        let _ = fs::remove_dir_all(&home);
    }
}

#[test]
fn a_refusal_where_the_list_never_said_how_starts_stood_is_forgotten_unasked() {
    let said = pause::record("stop-all-1", "here", 1);
    for (name, before) in [("refused", (REFUSAL, 0)), ("failed", ("", 1))] {
        let home = scratch(&format!("script-unlisted-{name}"));
        let fake = listing(&[before, (HELD, 0)], REFUSAL, 0);
        let stop = script_against(&home, &said, "stop", None, &fake);
        let told = format!(
            "agents' starts weren't refused, nor listed before, so a resume leaves them: \
             mycelium answered {REFUSAL}"
        );
        assert_eq!(
            (stop.asked.as_str(), stop.ended, stop.told()),
            ("starts list\nstarts stop\n", Some(70), Some(told.as_str())),
            "a node that refuses a list as it does a hold, as where no person's login asks, \
             isn't asked for the list again, and a list that {name} is told as one that \
             never said, not by its own complaint"
        );
        assert_eq!(
            script_run(&home, &said, "resume", false),
            "",
            "and its resume asks nothing, so it ends, and a hold of Joel's own listed only \
             after stays his"
        );
        let _ = fs::remove_dir_all(&home);
    }
}

#[test]
fn a_list_of_starts_that_fails_there_still_has_them_refused() {
    let home = scratch("script-list-failed");
    let said = pause::record("stop-all-1", "here", 1);
    let fake = listing(&[(HELD, 1)], HELD, 0);
    let stop = script_against(&home, &said, "stop", None, &fake);
    assert_eq!(
        (stop.asked.as_str(), stop.ended),
        ("starts list\nstarts stop\n", Some(0)),
        "starts mycelium can't list are refused, which is harmless twice, whatever a list \
         that failed printed, and the list's own failing doesn't end the script: {:?}",
        stop.said
    );
    assert_eq!(
        script_run(&home, &said, "resume", false),
        "starts resume\n",
        "and are let go on the resume"
    );
    let _ = fs::remove_dir_all(&home);
}

#[test]
fn each_answer_to_a_stop_of_starts_is_read_there_as_the_table_says() {
    let said = pause::record("stop-all-1", "here", 1);
    for (name, answer, _, there) in READ {
        let home = scratch(&format!("script-reads-{name}"));
        let stop = script_answered(&home, &said, "stop", None, false, answer, 0);
        let resume = script_run(&home, &said, "resume", false);
        let read = match (stop.ended, resume.as_str()) {
            (Some(0), "starts resume\n") => Some(Read::Stand),
            (Some(70), "starts resume\n") => Some(Read::Untold),
            (Some(70), "") => Some(Read::Refused),
            _ => None,
        };
        assert_eq!(
            read,
            Some(*there),
            "a stop of starts answered {answer:?} ended {:?} saying {:?}, and its resume \
             asked {resume:?}",
            stop.ended,
            stop.said
        );
        let _ = fs::remove_dir_all(home.join(".local"));
        let fake = answering(answer, HELD, 0);
        let listed = script_against(&home, &said, "stop", None, &fake);
        let wanted = if *there == Read::Stand {
            "starts list\n"
        } else {
            "starts list\nstarts stop\n"
        };
        assert_eq!(
            (listed.asked.as_str(), listed.ended),
            (wanted, Some(0)),
            "a list of starts answered {answer:?} is read as already refused only where it \
             says so, or agents start through a stop that says it took: {:?}",
            listed.said
        );
        let _ = fs::remove_dir_all(&home);
    }
}

#[test]
fn an_answer_told_from_there_is_cut_to_its_start() {
    let home = scratch("script-cut");
    let said = pause::record("stop-all-1", "here", 1);
    let refusal = format!(
        r#"{{"Err":"{}: and a tail past what is told"}}"#,
        "x".repeat(80)
    );
    let stop = script_answered(&home, &said, "stop", None, false, &refusal, 0);
    let told = format!(
        "agents' starts weren't refused: mycelium answered {} ...",
        &refusal[..80]
    );
    assert_eq!(
        stop.told(),
        Some(told.as_str()),
        "an answer's first 80 bytes are told, marked as cut, and nothing after them"
    );
    let whole = format!(r#"{{"Err":"{}"}}"#, "x".repeat(70));
    assert_eq!(whole.len(), 80, "an answer of just what is told");
    let stop = script_answered(&home, &said, "stop", None, false, &whole, 0);
    assert_eq!(
        stop.told(),
        Some(format!("agents' starts weren't refused: mycelium answered {whole}").as_str()),
        "one that fits is told whole and unmarked"
    );
    let pretty = "{\n\t\"Err\": \"read-only\"\r\n}";
    let stop = script_answered(&home, &said, "stop", None, false, pretty, 0);
    assert_eq!(
        stop.told(),
        Some("agents' starts weren't refused: mycelium answered {  \"Err\": \"read-only\"  }"),
        "and one printed over several lines is told on one, so its cause isn't dropped \
         with every line but the first"
    );
    let _ = fs::remove_dir_all(&home);
}
