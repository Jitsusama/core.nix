//! The script another machine runs for a stop or its resume, against a
//! fake mycelium on its path: what it writes there, which starts it
//! refuses or lets go, and how it ends.

use std::fs;
use std::path::Path;

use pineapple::pause;
use serde_json::Value;

use super::realms::{READ, Read};
use super::{FORKS, json, scratch};

/// Runs the script a machine runs for `act` of `said`, with a fake
/// mycelium on its path that writes down what it's asked and says starts
/// are already refused when `refused` is set, and answers what it asked.
fn script_run(home: &Path, said: &Value, act: &str, refused: bool) -> String {
    let (asked, ended) = script_ends(home, said, act, refused, 0);
    assert_eq!(ended, Some(0), "the script runs");
    asked
}

/// As [`script_run`], with the fake mycelium's refusing or letting go of
/// starts ending as `starts_end` says, answering what it asked and how
/// the script ended.
fn script_ends(
    home: &Path,
    said: &Value,
    act: &str,
    refused: bool,
    starts_end: u8,
) -> (String, Option<i32>) {
    let ran = script_in(home, said, act, None, refused, starts_end);
    (ran.asked, ran.ended)
}

/// What a run of the script asked of the fake mycelium, how it ended and
/// what it said on its error output.
struct Ran {
    asked: String,
    ended: Option<i32>,
    said: String,
}

impl Ran {
    /// What Joel is told of a run that failed: the first line it said on
    /// its error output after the one saying it began, since a failure
    /// there is told by its first line and no later one.
    fn told(&self) -> Option<&str> {
        self.said
            .lines()
            .find(|line| *line != "pineapple: begun there")
    }
}

/// mycelium's answer to a stop or a resume of starts that took, as its
/// node answers each act with how the starts now stand.
fn starts_stand(stopped: bool) -> String {
    format!(r#"{{"Ok":{{"Starts":{{"stopped":{stopped},"newest":[]}}}}}}"#)
}

/// As [`script_ends`], for the stop's `realm`, answering what it said on
/// its error output too.
fn script_in(
    home: &Path,
    said: &Value,
    act: &str,
    realm: Option<&str>,
    refused: bool,
    starts_end: u8,
) -> Ran {
    let answer = starts_stand(act == "stop");
    script_answered(home, said, act, realm, refused, &answer, starts_end)
}

/// As [`script_in`], with the fake mycelium printing `answer` to a stop
/// or a resume of starts, then ending with its code.
fn script_answered(
    home: &Path,
    said: &Value,
    act: &str,
    realm: Option<&str>,
    refused: bool,
    answer: &str,
    starts_end: u8,
) -> Ran {
    let list = format!(r#"{{"Ok":{{"Starts":{{"stopped":{refused}}}}}}}"#);
    script_against(
        home,
        said,
        act,
        realm,
        &answering(&list, answer, starts_end),
    )
}

/// What a fake mycelium prints to each act on starts, and the status it
/// ends each with: to a list, each of `lists` in turn and the last to
/// every list after, and `answer` to a stop or a resume.
struct Fake {
    lists: Vec<(String, u8)>,
    answer: (String, u8),
}

/// A fake mycelium that prints `list` to a list of starts and ends well,
/// and `answer` to a stop or a resume of them, ending with `starts_end`.
fn answering(list: &str, answer: &str, starts_end: u8) -> Fake {
    listing(&[(list, 0)], answer, starts_end)
}

/// As [`answering`], with each of `lists` printed in turn to a list of
/// starts, ending as it says.
fn listing(lists: &[(&str, u8)], answer: &str, starts_end: u8) -> Fake {
    Fake {
        lists: lists
            .iter()
            .map(|(list, ends)| ((*list).to_owned(), *ends))
            .collect(),
        answer: (answer.to_owned(), starts_end),
    }
}

/// The fake mycelium's own script: it writes down what it's asked, then
/// prints the file that holds its answer and ends with the status kept
/// beside it, so no answer's own quotes are read as the script's. One
/// that ends badly says so on its error output first, as mycelium's
/// client does.
const FAKE: &str = "#!/bin/sh\necho \"$@\" >> \"$HOME/asked\"\n\
    f=\"$HOME/says/act\"\n\
    if [ \"$1 $2\" = 'starts list' ]; then\n\
    f=\"$HOME/says/list.$(grep -c '^starts list' \"$HOME/asked\")\"\n\
    [ -e \"$f\" ] || f=\"$HOME/says/list\"\n\
    fi\n\
    cat \"$f\"\n\
    e=$(cat \"$f.ends\")\n\
    [ \"$e\" = 0 ] || echo 'mycelium: its node is gone' >&2\n\
    exit \"$e\"\n";

/// Runs the script a machine runs for `act` of `said` in `realm`, with
/// `fake` as the mycelium on its path, answering what it asked of it, how
/// it ended and what it said on its error output.
fn script_against(home: &Path, said: &Value, act: &str, realm: Option<&str>, fake: &Fake) -> Ran {
    let _held = FORKS
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    let bin = home.join("bin");
    fs::create_dir_all(&bin).expect("a bin folder");
    let says = home.join("says");
    let _ = fs::remove_dir_all(&says);
    fs::create_dir_all(&says).expect("a folder of answers");
    let nth = (1..).map(|nth| format!("list.{nth}"));
    let last = fake.lists.last().map(|list| ("list".to_owned(), list));
    let lists = nth.zip(&fake.lists).chain(last);
    for (name, (text, ends)) in lists.chain([("act".to_owned(), &fake.answer)]) {
        fs::write(says.join(&name), format!("{text}\n")).expect("an answer");
        fs::write(says.join(format!("{name}.ends")), ends.to_string()).expect("its end");
    }
    let mycelium = bin.join("mycelium");
    fs::write(&mycelium, FAKE).expect("a fake mycelium");
    std::process::Command::new("chmod")
        .arg("+x")
        .arg(&mycelium)
        .status()
        .expect("chmod runs");
    let ran = std::process::Command::new("sh")
        .arg("-c")
        .arg(pause::script(said, act, realm))
        .env("HOME", home)
        .env_remove("XDG_STATE_HOME")
        .env(
            "PATH",
            format!(
                "{}:{}",
                bin.to_string_lossy(),
                std::env::var("PATH").unwrap_or_default()
            ),
        )
        .output()
        .expect("sh runs");
    let asked = fs::read_to_string(home.join("asked")).unwrap_or_default();
    let _ = fs::remove_file(home.join("asked"));
    Ran {
        asked,
        ended: ran.status.code(),
        said: String::from_utf8_lossy(&ran.stderr).into_owned(),
    }
}

/// Runs the script for `act` of `said` on a machine whose path holds
/// only the few programs it needs, and a login whose profile doesn't
/// exist, so the real mycelium is never found: with none anywhere it
/// looks, or with `mycelium` as one on that path, written with nothing
/// but what sh itself does.
fn script_bare(home: &Path, said: &Value, act: &str, mycelium: Option<&str>) -> Ran {
    let _held = FORKS
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    let bin = home.join("bare");
    fs::create_dir_all(&bin).expect("a bare bin folder");
    let mut made = vec![("id", "#!/bin/sh\necho nobody-here\n")];
    made.extend(mycelium.map(|fake| ("mycelium", fake)));
    for program in ["sh", "mkdir", "mv", "tr", "rm"] {
        let found = std::env::split_paths(&std::env::var_os("PATH").unwrap_or_default())
            .map(|dir| dir.join(program))
            .find(|path| path.exists())
            .expect("the program on the path");
        let _ = std::os::unix::fs::symlink(found, bin.join(program));
    }
    for (name, script) in made {
        fs::write(bin.join(name), script).expect("a fake program");
        std::process::Command::new("chmod")
            .arg("+x")
            .arg(bin.join(name))
            .status()
            .expect("chmod runs");
    }
    let ran = std::process::Command::new(bin.join("sh"))
        .arg("-c")
        .arg(pause::script(said, act, None))
        .env("HOME", home)
        .env_remove("XDG_STATE_HOME")
        .env("PATH", &bin)
        .output()
        .expect("sh runs");
    Ran {
        asked: String::new(),
        ended: ran.status.code(),
        said: String::from_utf8_lossy(&ran.stderr).into_owned(),
    }
}

#[test]
fn a_stop_with_no_mycelium_there_leaves_its_resume_nothing_to_fail_on() {
    let home = scratch("script-bare");
    let said = pause::record("stop-all-1", "here", 1);
    let stop = script_bare(&home, &said, "stop", None);
    assert_eq!(
        stop.ended,
        Some(127),
        "the stop can't refuse starts: {:?}",
        stop.said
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
fn the_script_resumes_nothing_where_the_stop_never_landed() {
    let home = scratch("script-unlanded");
    let said = pause::record("stop-all-1", "here", 1);
    assert_eq!(
        script_run(&home, &said, "resume", false),
        "",
        "starts Joel refused there himself stay refused"
    );
    assert!(
        !home
            .join(".local/state/pineapple/stops/stop-all-1.json")
            .exists(),
        "and no stop is written there by its resume"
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
    let stop = script_against(&home, &said, "stop", None, &landed);
    assert_eq!(
        (stop.asked.as_str(), stop.ended),
        ("starts list\nstarts stop\nstarts list\n", Some(0)),
        "a refused hold on starts the list said stood open has the list asked once more, \
         and where it says they stand refused after all the stop took there: {:?}",
        stop.said
    );
    assert_eq!(
        script_run(&home, &said, "resume", false),
        "starts resume\n",
        "so the resume lets it go"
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
