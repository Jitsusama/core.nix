//! A stop's script and its resume's take turns on a machine: each run
//! leaves a mark of its own while it runs and looks for the other's, so
//! a resume waits out a stop still asking, and a stop that finds its
//! resume running does nothing.

use std::fs;
use std::path::Path;

use pineapple::pause;
use serde_json::{Value, json};

use super::super::shell::{Ran, script_bare_with};
use super::super::{json as kept, scratch};
use super::late::{said_and_resumed, stops};

/// What a resume says where its stop still runs.
const WAITS: &str = "the stop still runs here, so its resume waits its turn";

/// What a stop says where its resume runs.
const RUNS: &str = "the stop's resume runs here, so it stops nothing here";

/// A number no program has: one past the most a kernel gives.
const NO_PROGRAM: u32 = 4_194_305;

/// A mycelium made of what sh itself does, which answers each act on
/// starts as done. The first time it is asked to refuse starts or let
/// them go in a home that keeps a script named `meanwhile`, it runs
/// that script first, under the cases' shell: it writes down the names
/// in the stops' folder as that run begins, then what the run said on
/// its error output and how it ended.
const MEANWHILE: &str = r#"#!/bin/sh
echo "$@" >>"$HOME/asked"
case $2 in
list)
	echo '{"Ok":{"Starts":{"stopped":false}}}'
	exit 0
	;;
*) ;;
esac
if [ -e "$HOME/meanwhile" ] && [ ! -e "$HOME/meanwhile.marks" ]; then
	for f in "$HOME"/.local/state/pineapple/stops/*; do
		echo "${f##*/}"
	done >"$HOME/meanwhile.marks"
	e=0
	sh "$HOME/meanwhile" >/dev/null 2>"$HOME/meanwhile.said" || e=$?
	echo "$e" >"$HOME/meanwhile.ended"
fi
case $2 in
stop) echo '{"Ok":{"Starts":{"stopped":true,"newest":[]}}}' ;;
*) echo '{"Ok":{"Starts":{"stopped":false,"newest":[]}}}' ;;
esac
"#;

/// Runs the script for `act` of `said` in `realm`, with `inner` run
/// under it as its mycelium is asked to refuse starts or let them go.
fn beside(home: &Path, said: &Value, act: &str, realm: Option<&str>, inner: &str) -> Ran {
    fs::create_dir_all(home).expect("a home");
    for left in ["meanwhile.marks", "meanwhile.said", "meanwhile.ended"] {
        let _ = fs::remove_file(home.join(left));
    }
    fs::write(home.join("meanwhile"), inner).expect("the script run meanwhile");
    script_bare_with(home, said, act, realm, &[("mycelium", MEANWHILE)])
}

/// Runs the script for `act` of `said`, with nothing run under it.
fn alone(home: &Path, said: &Value, act: &str) -> Ran {
    let _ = fs::remove_file(home.join("meanwhile"));
    script_bare_with(home, said, act, None, &[("mycelium", MEANWHILE)])
}

/// What the run under another came to: the names in the stops' folder
/// as it began, how it ended, and what Joel would be told of it.
fn meanwhile(home: &Path) -> (Vec<String>, Option<i32>, Option<String>) {
    let read = |name: &str| fs::read_to_string(home.join(name)).expect("what the run left");
    let began = read("meanwhile.marks").lines().map(str::to_owned).collect();
    let told = read("meanwhile.said")
        .lines()
        .find(|line| *line != "pineapple: begun there")
        .map(str::to_owned);
    (began, read("meanwhile.ended").trim().parse().ok(), told)
}

/// The names in the stops' folder of `home`, in order.
fn names(home: &Path) -> Vec<String> {
    let mut names: Vec<String> = fs::read_dir(stops(home))
        .expect("the stops' folder")
        .filter_map(|entry| Some(entry.ok()?.file_name().to_string_lossy().into_owned()))
        .collect();
    names.sort();
    names
}

/// Lands the stop `said` in `home`, answering what the script names
/// this boot in a mark.
fn landed(home: &Path, said: &Value) -> String {
    let stop = beside(home, said, "stop", None, ":");
    assert_eq!(stop.ended, Some(0), "the stop lands: {:?}", stop.said);
    let (began, ..) = meanwhile(home);
    let mark = began
        .iter()
        .find_map(|name| name.strip_prefix("stop-all-1.asking."))
        .expect("the stop's mark as it asked");
    let (_, boot) = mark.rsplit_once('.').expect("a number and a boot");
    boot.to_owned()
}

/// Leaves the mark `name` in the stops' folder of `home`.
fn marked(home: &Path, name: &str) {
    fs::create_dir_all(stops(home)).expect("the stops' folder");
    fs::write(stops(home).join(name), "").expect("a mark");
}

#[test]
fn a_resume_that_comes_while_its_stop_still_asks_waits_and_lets_go_once_it_ended() {
    let home = scratch("script-turns-resume-waits");
    let (said, resumed) = said_and_resumed();
    let inner = pause::script(&resumed, "resume", None);
    let stop = beside(&home, &said, "stop", None, &inner);
    let (began, ended, told) = meanwhile(&home);
    assert_eq!(
        (stop.asked.as_str(), stop.ended, ended, told.as_deref()),
        ("starts list\nstarts stop\n", Some(0), Some(70), Some(WAITS)),
        "a resume run as its stop asks lets nothing go, which the stop's answer \
         would refuse again with nothing sent after, and says it waits: {:?}",
        stop.said
    );
    assert!(
        began
            .iter()
            .any(|name| name.starts_with("stop-all-1.asking.")),
        "the stop's mark stood as it asked: {began:?}"
    );
    assert_eq!(
        (kept(&stops(&home).join("stop-all-1.json")), names(&home)),
        (
            said,
            vec![
                "stop-all-1.json".to_owned(),
                "stop-all-1.realms-noted".to_owned(),
                "stop-all-1.stopped".to_owned(),
            ]
        ),
        "the resume that waited wrote nothing, so the record stands as the stop \
         wrote it, and neither run leaves its turn's mark behind"
    );
    let again = alone(&home, &resumed, "resume");
    assert_eq!(
        (
            again.asked.as_str(),
            again.ended,
            kept(&stops(&home).join("stop-all-1.json"))
        ),
        ("starts resume\n", Some(0), resumed),
        "sent again once the stop has ended, the resume lets its starts go: {:?}",
        again.said
    );
    let _ = fs::remove_dir_all(&home);
}

#[test]
fn a_stop_that_comes_while_its_resume_still_asks_does_nothing() {
    let home = scratch("script-turns-stop-late");
    let (said, resumed) = said_and_resumed();
    let first = alone(&home, &said, "stop");
    let inner = pause::script(&said, "stop", None);
    let resume = beside(&home, &resumed, "resume", None, &inner);
    let (began, ended, told) = meanwhile(&home);
    assert_eq!(
        (
            first.ended,
            resume.asked.as_str(),
            resume.ended,
            ended,
            told.as_deref()
        ),
        (Some(0), "starts resume\n", Some(0), Some(70), Some(RUNS)),
        "a stop run again as its resume asks came late: it asks nothing, and \
         says why: {:?}",
        resume.said
    );
    assert!(
        began
            .iter()
            .any(|name| name.starts_with("stop-all-1.resuming.")),
        "the resume's mark stood as it asked: {began:?}"
    );
    assert_eq!(
        (kept(&stops(&home).join("stop-all-1.json")), names(&home)),
        (
            resumed,
            vec![
                "stop-all-1.json".to_owned(),
                "stop-all-1.realms-noted".to_owned(),
                "stop-all-1.resumed".to_owned(),
                "stop-all-1.stopped".to_owned(),
            ]
        ),
        "and writes nothing, so the record stays resumed, and no turn's mark \
         is left"
    );
    let _ = fs::remove_dir_all(&home);
}

#[test]
fn a_realms_resume_goes_ahead_while_another_realms_stop_still_asks() {
    let home = scratch("script-turns-realms");
    let (said, resumed) = said_and_resumed();
    let inner = pause::script(&resumed, "resume", Some("home"));
    let stop = beside(&home, &said, "stop", Some("work"), &inner);
    let (began, ended, told) = meanwhile(&home);
    assert_eq!(
        (stop.ended, ended, told),
        (Some(0), Some(0), None),
        "each realm's stop and resume take turns apart, so one realm's resume \
         waits on no other realm's stop: {began:?}"
    );
    assert!(
        stops(&home).join("stop-all-1.resumed-home").exists(),
        "and it leaves its own realm's mark: {:?}",
        names(&home)
    );
    let _ = fs::remove_dir_all(&home);
}

#[test]
fn a_run_waits_on_a_mark_whose_shell_still_runs_in_this_boot() {
    let home = scratch("script-turns-live");
    let (said, resumed) = said_and_resumed();
    let boot = landed(&home, &said);
    let own = std::process::id();
    marked(&home, &format!("stop-all-1.asking.{own}.{boot}"));
    let resume = alone(&home, &resumed, "resume");
    assert_eq!(
        (resume.asked.as_str(), resume.ended, resume.told()),
        ("", Some(70), Some(WAITS)),
        "a stop's mark whose shell still runs keeps its resume waiting"
    );
    assert_eq!(
        kept(&stops(&home).join("stop-all-1.json")),
        said,
        "which leaves the record standing"
    );
    let other = pause::record("stop-all-2", "here", 3);
    let mark = format!("stop-all-2.resuming.{own}.{boot}");
    marked(&home, &mark);
    let stop = alone(&home, &other, "stop");
    let second: Vec<String> = names(&home)
        .into_iter()
        .filter(|name| name.starts_with("stop-all-2."))
        .collect();
    assert_eq!(
        (stop.asked.as_str(), stop.ended, stop.told(), second),
        ("", Some(70), Some(RUNS), vec![mark]),
        "and a resume's mark whose shell still runs has its stop do nothing and \
         write nothing"
    );
    let _ = fs::remove_dir_all(&home);
}

#[test]
fn a_mark_whose_shell_is_gone_or_whose_boot_ended_holds_no_turn() {
    let home = scratch("script-turns-stale");
    let (said, resumed) = said_and_resumed();
    let boot = landed(&home, &said);
    let own = std::process::id();
    let another = format!("stop-all-1.asking-work.{own}.{boot}");
    for stale in [
        format!("stop-all-1.asking.{NO_PROGRAM}.{boot}"),
        format!("stop-all-1.asking.{own}.0-another-boot"),
        format!("stop-all-1.asking.0.{boot}"),
        format!("stop-all-1.asking.x.{boot}"),
        format!("stop-all-1.resuming.{NO_PROGRAM}.{boot}"),
        another.clone(),
    ] {
        marked(&home, &stale);
    }
    let resume = alone(&home, &resumed, "resume");
    assert_eq!(
        (resume.asked.as_str(), resume.ended, resume.told()),
        ("starts resume\n", Some(0), None),
        "a mark of a shell that is gone, of a boot since ended, of no number a \
         shell has, or of another realm keeps no resume waiting"
    );
    assert_eq!(
        names(&home),
        [
            another.as_str(),
            "stop-all-1.json",
            "stop-all-1.realms-noted",
            "stop-all-1.resumed",
            "stop-all-1.stopped",
        ],
        "and a resume that ends well takes away what marks its stop and its own \
         runs left, another realm's left as they are"
    );
    let _ = fs::remove_dir_all(&home);
}

#[test]
fn a_resume_with_nothing_left_to_let_go_takes_away_the_marks_runs_left_too() {
    let home = scratch("script-turns-swept");
    let (said, resumed) = said_and_resumed();
    let boot = landed(&home, &said);
    let first = alone(&home, &resumed, "resume");
    marked(&home, &format!("stop-all-1.asking.{NO_PROGRAM}.{boot}"));
    let again = alone(&home, &resumed, "resume");
    // A stop that never came here: its resume finds no record.
    let mut other = pause::record("stop-all-2", "here", 3);
    other["resumed"] = json!({"at": 4, "by": "joel"});
    marked(&home, &format!("stop-all-2.resuming.{NO_PROGRAM}.{boot}"));
    let unlanded = alone(&home, &other, "resume");
    assert_eq!(
        (
            (first.asked.as_str(), first.ended),
            (again.asked.as_str(), again.ended),
            (unlanded.asked.as_str(), unlanded.ended),
            names(&home)
        ),
        (
            ("starts resume\n", Some(0)),
            ("", Some(0)),
            ("", Some(0)),
            vec![
                "stop-all-1.json".to_owned(),
                "stop-all-1.realms-noted".to_owned(),
                "stop-all-1.resumed".to_owned(),
                "stop-all-1.stopped".to_owned(),
                "stop-all-2.resumed".to_owned(),
            ]
        ),
        "a resume sent again that lets nothing more go, and one of a stop that never \
         came, each end well and so take away what marks were left as well"
    );
    let _ = fs::remove_dir_all(&home);
}
