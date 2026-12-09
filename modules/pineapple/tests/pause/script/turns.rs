//! A stop's script and its resume's take turns on a machine: each run
//! leaves a mark of its own while it runs, named for when it was sent,
//! and looks for the other's, so a resume waits out a stop sent
//! shortly before it, and a stop that finds its resume began does
//! nothing.

use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::Path;

use pineapple::pause;
use serde_json::{Value, json};

use super::super::shell::{Ran, SENT, on_path, script_bare_with};
use super::super::synced::Reopens;
use super::super::{json as kept, scratch};
use super::late::{said_and_resumed, stops};

/// What a resume says where its stop, sent `gap` seconds from it, may
/// still run.
fn waits(gap: u64) -> String {
    format!(
        "the stop was sent {gap}s from this resume and may still run here, so its resume \
         waits its turn"
    )
}

/// What a stop says where its resume began.
const BEGAN: &str = "the stop's resume began here before it, so it stops nothing here";

/// What a stand-in does the first time it runs in a home that keeps
/// a script named `meanwhile`: it runs that script, under the cases'
/// shell, having written down the names in the stops' folder as that
/// run begins, and then what the run said on its error output and how
/// it ended.
macro_rules! hook {
    () => {
        r#"if [ -e "$HOME/meanwhile" ] && [ ! -e "$HOME/meanwhile.marks" ]; then
	for f in "$HOME"/.local/state/pineapple/stops/*; do
		echo "${f##*/}"
	done >"$HOME/meanwhile.marks"
	e=0
	sh "$HOME/meanwhile" >/dev/null 2>"$HOME/meanwhile.said" || e=$?
	echo "$e" >"$HOME/meanwhile.ended"
fi
"#
    };
}

/// A mycelium made of what sh itself does, which answers each act on
/// starts as done, and runs the script kept meanwhile ([`hook`]) the
/// first time it is asked to refuse starts or let them go.
const MEANWHILE: &str = concat!(
    r#"#!/bin/sh
echo "$@" >>"$HOME/asked"
case $2 in
list)
	echo '{"Ok":{"Starts":{"stopped":false}}}'
	exit 0
	;;
*) ;;
esac
"#,
    hook!(),
    r#"case $2 in
stop) echo '{"Ok":{"Starts":{"stopped":true,"newest":[]}}}' ;;
*) echo '{"Ok":{"Starts":{"stopped":false,"newest":[]}}}' ;;
esac
"#
);

/// What a stop says where its resume ran, or only began, between its
/// two looks for it.
const LISTED: [&str; 2] = [
    "the stop's resume ran here while the stop did, so it refuses none here",
    "the stop's resume began here while the stop ran, so it refuses none here",
];

/// A mycelium as [`MEANWHILE`] is, but for when it runs the script
/// kept meanwhile: the first time it is asked anything, which for a
/// stop is to list starts, before it answers whether they stand
/// refused, as given.
macro_rules! listing {
    ($refused:literal) => {
        concat!(
            "#!/bin/sh\necho \"$@\" >>\"$HOME/asked\"\n",
            hook!(),
            "case $2 in\nlist) echo '{\"Ok\":{\"Starts\":{\"stopped\":",
            $refused,
            r#"}}}' ;;
stop) echo '{"Ok":{"Starts":{"stopped":true,"newest":[]}}}' ;;
*) echo '{"Ok":{"Starts":{"stopped":false,"newest":[]}}}' ;;
esac
"#
        )
    };
}

/// A mycelium that runs the script kept meanwhile as it lists starts
/// ([`listing`]), and says they stand open.
const LISTING: &str = listing!("false");

/// As [`LISTING`], but it says the starts stand refused already.
const LISTING_REFUSED: &str = listing!("true");

/// Runs the script for `act` of `said` in `realm`, sent at [`SENT`],
/// with `inner` run under it as its mycelium is asked to refuse starts
/// or let them go.
fn beside(home: &Path, said: &Value, act: &str, realm: Option<&str>, inner: &str) -> Ran {
    under(home, said, (act, realm), inner, MEANWHILE)
}

/// Runs the script for `act` of `said` in `realm`, sent at [`SENT`],
/// with `inner` kept for `mycelium` to run under it.
fn under(
    home: &Path,
    said: &Value,
    (act, realm): (&str, Option<&str>),
    inner: &str,
    mycelium: &str,
) -> Ran {
    fs::create_dir_all(home).expect("a home");
    for left in ["meanwhile.marks", "meanwhile.said", "meanwhile.ended"] {
        let _ = fs::remove_file(home.join(left));
    }
    fs::write(home.join("meanwhile"), inner).expect("the script run meanwhile");
    script_bare_with(home, said, act, realm, &[("mycelium", mycelium)])
}

/// Runs the script for `act` of `said` in `realm`, sent at [`SENT`],
/// with nothing run under it.
fn alone(home: &Path, said: &Value, act: &str, realm: Option<&str>) -> Ran {
    let _ = fs::remove_file(home.join("meanwhile"));
    script_bare_with(home, said, act, realm, &[("mycelium", MEANWHILE)])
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

/// Leaves the mark `name` in the stops' folder of `home`.
fn marked(home: &Path, name: &str) {
    fs::create_dir_all(stops(home)).expect("the stops' folder");
    fs::write(stops(home).join(name), "").expect("a mark");
}

/// Takes the mark `name` out of the stops' folder of `home`.
fn unmarked(home: &Path, name: &str) {
    fs::remove_file(stops(home).join(name)).expect("the mark is there");
}

#[test]
fn a_resume_that_comes_while_its_stop_still_asks_waits_and_lets_go_once_it_ended() {
    let home = scratch("script-turns-resume-waits");
    let (said, resumed) = said_and_resumed();
    let inner = pause::script(&resumed, "resume", None, SENT + 5);
    let stop = beside(&home, &said, "stop", None, &inner);
    let (began, ended, told) = meanwhile(&home);
    assert_eq!(
        (stop.asked.as_str(), stop.ended, ended, told),
        (
            "starts list\nstarts stop\n",
            Some(0),
            Some(70),
            Some(waits(5))
        ),
        "a resume run as its stop asks lets nothing go, which the stop's answer \
         would refuse again with nothing sent after that lets it go, and says \
         it waits: {:?}",
        stop.said
    );
    assert!(
        began
            .iter()
            .any(|name| name.starts_with(&format!("stop-all-1.asking.{SENT}."))),
        "the stop's mark stood as it asked, named for when it was sent: {began:?}"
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
    let again = alone(&home, &resumed, "resume", None);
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
    let first = alone(&home, &said, "stop", None);
    let inner = pause::script(&said, "stop", None, SENT);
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
        (Some(0), "starts resume\n", Some(0), Some(70), Some(BEGAN)),
        "a stop run again as its resume asks came late: it asks nothing, and \
         says why: {:?}",
        resume.said
    );
    assert!(
        began
            .iter()
            .any(|name| name.starts_with(&format!("stop-all-1.resuming.{SENT}."))),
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
        "and writes nothing, so the record stays resumed"
    );
    let _ = fs::remove_dir_all(&home);
}

#[test]
fn a_stop_whose_resume_ran_or_began_while_it_listed_starts_refuses_none() {
    let (said, resumed) = said_and_resumed();
    // Sent a minute after its stop, a resume waits for it no longer.
    let late = SENT + pause::TURN;
    let ran = scratch("script-turns-listed-ran");
    let whole = pause::script(&resumed, "resume", None, late);
    let stop = under(&ran, &said, ("stop", None), &whole, LISTING);
    let (stood, ended, told) = meanwhile(&ran);
    assert!(
        stood.contains(&"stop-all-1.json".to_owned()),
        "the stop's record stood as it listed agents' starts: {stood:?}"
    );
    assert_eq!(
        (stop.asked.as_str(), stop.ended, stop.told(), ended, told),
        ("starts list\n", Some(70), Some(LISTED[0]), Some(0), None),
        "a resume run whole as its stop lists agents' starts finds none refused \
         and lets none go, so the stop refuses none after it that nothing sent \
         later would let go, and says why: {:?}",
        stop.said
    );
    let left = || ["json", "realms-noted", "resumed"].map(|end| format!("stop-all-1.{end}"));
    assert_eq!(
        (kept(&stops(&ran).join("stop-all-1.json")), names(&ran)),
        (resumed, left().to_vec()),
        "and the record stays as that resume left it, with no mark that starts \
         were refused"
    );
    // A list that says the starts stand refused already.
    let refused = scratch("script-turns-listed-refused");
    let stop = under(&refused, &said, ("stop", None), &whole, LISTING_REFUSED);
    assert_eq!(
        (
            stop.asked.as_str(),
            stop.ended,
            stop.told(),
            names(&refused)
        ),
        ("starts list\n", Some(70), Some(LISTED[0]), left().to_vec()),
        "the stop looks for its resume before it reads what the list said, so one \
         whose resume ran keeps no start as refused before it either, and ends \
         as a failure of its own: {:?}",
        stop.said
    );
    // A resume that has only left its turn's mark, as one still
    // running or cut off has.
    let began = scratch("script-turns-listed-began");
    let mark = format!("stop-all-1.resuming.{late}.7");
    let leaves = format!(": >\"$HOME/.local/state/pineapple/stops/{mark}\"\n");
    let stop = under(&began, &said, ("stop", None), &leaves, LISTING);
    assert_eq!(
        (stop.asked.as_str(), stop.ended, stop.told()),
        ("starts list\n", Some(70), Some(LISTED[1])),
        "a resume that began as its stop lists agents' starts was sent, whether \
         or not it has ended, so the stop refuses none: {:?}",
        stop.said
    );
    assert_eq!(
        (kept(&stops(&began).join("stop-all-1.json")), names(&began)),
        (
            said,
            vec![
                "stop-all-1.json".to_owned(),
                "stop-all-1.realms-noted".to_owned(),
                mark
            ]
        ),
        "and the record stands as the stop wrote it, with that resume's mark \
         left for it"
    );
    for home in [ran, refused, began] {
        let _ = fs::remove_dir_all(&home);
    }
}

#[test]
fn a_realms_resume_goes_ahead_while_another_realms_stop_still_asks() {
    let home = scratch("script-turns-realms");
    let (said, resumed) = said_and_resumed();
    let inner = pause::script(&resumed, "resume", Some("home"), SENT);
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
fn a_resume_waits_on_a_stops_mark_sent_within_a_minute_of_it_either_way() {
    let home = scratch("script-turns-near");
    let (said, resumed) = said_and_resumed();
    let near = pause::TURN - 1;
    // Marks of long before and long after, which a name's order puts
    // on either side of the near one.
    let far = [SENT + 100_000, SENT - 100_000].map(|sent| format!("stop-all-1.asking.{sent}.7"));
    for mark in &far {
        marked(&home, mark);
    }
    for sent in [SENT - near, SENT + near] {
        // A stop that has marked its turn and not yet written its record.
        let mark = format!("stop-all-1.asking.{sent}.7");
        marked(&home, &mark);
        let mut stand = vec![mark.clone(), far[0].clone(), far[1].clone()];
        stand.sort();
        let resume = alone(&home, &resumed, "resume", None);
        assert_eq!(
            (
                resume.asked.as_str(),
                resume.ended,
                resume.told(),
                names(&home)
            ),
            ("", Some(70), Some(waits(near).as_str()), stand),
            "the nearest of a stop's marks, sent under a minute from its resume, \
             keeps that resume waiting, whatever became of the shell that left it, \
             and before any record is there: it writes no record and no mark that \
             it ran"
        );
        unmarked(&home, &mark);
    }
    // The stop's record lands, its mark left as a killed shell leaves it.
    let stop = alone(&home, &said, "stop", None);
    marked(&home, &format!("stop-all-1.asking.{}.7", SENT - 1));
    let resume = alone(&home, &resumed, "resume", None);
    assert_eq!(
        (
            stop.ended,
            resume.asked.as_str(),
            resume.ended,
            resume.told(),
            kept(&stops(&home).join("stop-all-1.json"))
        ),
        (Some(0), "", Some(70), Some(waits(1).as_str()), said),
        "and so too once the record is there, which it leaves standing"
    );
    let _ = fs::remove_dir_all(&home);
}

#[test]
fn a_stop_does_nothing_where_its_resume_left_a_mark_however_long_before() {
    let home = scratch("script-turns-began");
    let said = pause::record("stop-all-1", "here", 1);
    let mark = format!("stop-all-1.resuming.{}.7", SENT - 100_000);
    marked(&home, &mark);
    let stop = alone(&home, &said, "stop", None);
    assert_eq!(
        (stop.asked.as_str(), stop.ended, stop.told(), names(&home)),
        ("", Some(70), Some(BEGAN), vec![mark]),
        "a resume's mark says a resume of this stop was sent, whether or not it \
         ended, so the stop came late: it asks nothing and writes nothing"
    );
    let _ = fs::remove_dir_all(&home);
}

#[test]
fn a_mark_sent_a_minute_off_or_none_of_this_realms_holds_no_turn() {
    let home = scratch("script-turns-stale");
    let (said, resumed) = said_and_resumed();
    let turn = pause::TURN;
    let stop = alone(&home, &said, "stop", Some("work"));
    // None of the realm's turns: another realm's, one whose name goes
    // on past this one's, and names no run writes.
    let left = [
        format!("stop-all-1.asking-work.eu.{SENT}.7"),
        format!("stop-all-1.asking-work.0{SENT}.7"),
        format!("stop-all-1.asking-work.{SENT}"),
        format!("stop-all-1.asking-work.{SENT}."),
        format!("stop-all-1.asking-work.{SENT}.7.8"),
        format!("stop-all-1.asking-work.{SENT}x.7"),
        format!("stop-all-1.asking-work.{}.7", "1".repeat(16)),
        format!("stop-all-1.asking.{SENT}.7"),
    ];
    let swept = [
        format!("stop-all-1.asking-work.{}.7", "1".repeat(15)),
        format!("stop-all-1.asking-work.{}.7", SENT - turn),
        format!("stop-all-1.asking-work.{}.7", SENT + turn),
        format!("stop-all-1.resuming-work.{SENT}.7"),
    ];
    for mark in left.iter().chain(&swept) {
        marked(&home, mark);
    }
    let resume = alone(&home, &resumed, "resume", Some("work"));
    assert_eq!(
        (
            stop.ended,
            resume.asked.as_str(),
            resume.ended,
            resume.told()
        ),
        (Some(0), "starts resume --realm work\n", Some(0), None),
        "a stop's mark sent a minute or more from its resume, another realm's, \
         one of a realm whose name goes on past this one's, or a name no run \
         writes keeps no resume waiting"
    );
    let mut stands: Vec<String> = left.to_vec();
    stands.extend(
        ["json", "realms-noted", "resumed-work", "stopped-work"]
            .map(|end| format!("stop-all-1.{end}")),
    );
    stands.sort();
    assert_eq!(
        names(&home),
        stands,
        "and a resume that ends well takes away the marks its realm's stop and \
         resume left, and nothing else that opens as they do"
    );
    let _ = fs::remove_dir_all(&home);
}

#[test]
fn a_resume_with_nothing_left_to_let_go_takes_away_the_marks_runs_left_too() {
    let home = scratch("script-turns-swept");
    let (said, resumed) = said_and_resumed();
    let old = SENT - pause::TURN;
    let stop = alone(&home, &said, "stop", None);
    let first = alone(&home, &resumed, "resume", None);
    for act in ["asking", "resuming"] {
        marked(&home, &format!("stop-all-1.{act}.{old}.7"));
    }
    let again = alone(&home, &resumed, "resume", None);
    // A stop that never came here: its resume finds no record.
    let mut other = pause::record("stop-all-2", "here", 3);
    other["resumed"] = json!({"at": 4, "by": "joel"});
    for act in ["asking", "resuming"] {
        marked(&home, &format!("stop-all-2.{act}.{old}.7"));
    }
    let unlanded = alone(&home, &other, "resume", None);
    assert_eq!(
        (
            stop.ended,
            (first.asked.as_str(), first.ended),
            (again.asked.as_str(), again.ended),
            (unlanded.asked.as_str(), unlanded.ended),
            names(&home)
        ),
        (
            Some(0),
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
         came, each end well and so take away what marks of either act were left"
    );
    let _ = fs::remove_dir_all(&home);
}

#[test]
fn a_resume_that_comes_before_its_stops_record_lands_finds_the_stops_mark_and_waits() {
    let home = scratch("script-turns-before-record");
    let (said, resumed) = said_and_resumed();
    fs::create_dir_all(&home).expect("a home");
    let inner = pause::script(&resumed, "resume", None, SENT + 5);
    fs::write(home.join("meanwhile"), inner).expect("the script run meanwhile");
    // An mv that runs that script first, the one time: the stop's
    // record is put in place by mv, and by nothing before it.
    let real = format!("exec '{}' \"$@\"\n", on_path("mv").display());
    let mv = ["#!/bin/sh\n", hook!(), real.as_str()].concat();
    let made = [("mycelium", MEANWHILE), ("mv", mv.as_str())];
    let stop = script_bare_with(&home, &said, "stop", None, &made);
    let (began, ended, told) = meanwhile(&home);
    let asking = |name: &String| name.starts_with(&format!("stop-all-1.asking.{SENT}."));
    assert!(
        began.iter().any(asking) && !began.contains(&"stop-all-1.json".to_owned()),
        "the stop's mark stands before its record does: {began:?}"
    );
    assert_eq!(
        (stop.asked.as_str(), stop.ended, ended, told),
        (
            "starts list\nstarts stop\n",
            Some(0),
            Some(70),
            Some(waits(5))
        ),
        "so a resume run after the stop looked for it, and before the stop's record \
         is there, waits its turn, where with no mark to find it would end well on \
         no record and never be sent again: {:?}",
        stop.said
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
        "and the stop's record stands as the stop wrote it, with no mark that its \
         resume ran"
    );
    let _ = fs::remove_dir_all(&home);
}

#[test]
fn a_resume_whose_turns_mark_cant_be_written_takes_its_turn_unseen_and_fails_on_nothing() {
    let home = scratch("script-turns-unwritten");
    let (_, resumed) = said_and_resumed();
    let folder = stops(&home);
    let shut = |mode| fs::set_permissions(&folder, fs::Permissions::from_mode(mode));
    // A stop's mark, sent a second before the resume.
    let stop = format!("stop-all-1.asking.{}.7", SENT - 1);
    marked(&home, &stop);
    // In an open folder first, which shows what the shut one is held
    // to, and has the case run the script wherever it runs: one that
    // ran none would pass with no shell at all (script.rs).
    let open = alone(&home, &resumed, "resume", None);
    let waited = (Some(70), Some(waits(1)), vec![stop.clone()]);
    assert_eq!(
        (open.ended, open.told().map(str::to_owned), names(&home)),
        waited,
        "a resume that leaves its own turn's mark finds its stop's, sent a second \
         from it, and waits its turn: {:?}",
        open.said
    );
    // Opened again however the case ends: a run that panics under a
    // shut folder, as one whose shell can no longer be started would,
    // leaves it to be cleared.
    let _reopens = Reopens(folder.clone());
    shut(0o555).expect("the folder shut");
    // Root writes through a shut folder, so there the shut folder's
    // half has nothing to show, and says so (held.rs).
    if fs::write(folder.join("probe"), "").is_ok() {
        shut(0o755).expect("the folder opened");
        eprintln!("a shut folder takes a write here, as for root: its half shows nothing");
        let _ = fs::remove_dir_all(&home);
        return;
    }
    let waiting = alone(&home, &resumed, "resume", None);
    shut(0o755).expect("the folder opened");
    assert_eq!(
        (
            waiting.ended,
            waiting.told().map(str::to_owned),
            names(&home)
        ),
        waited,
        "a resume that can't leave its own turn's mark looks for its stop's all the \
         same, and waits its turn: {:?}",
        waiting.said
    );
    unmarked(&home, &stop);
    shut(0o555).expect("the folder shut again");
    let resume = alone(&home, &resumed, "resume", None);
    shut(0o755).expect("the folder opened");
    assert_eq!(
        (
            resume.asked.as_str(),
            resume.ended,
            resume.told(),
            names(&home)
        ),
        ("", Some(0), None, Vec::new()),
        "and with no stop's mark there, a resume of a stop that never came can \
         leave neither its turn's mark nor the mark that it ran, and fails on \
         neither: it asks nothing and ends well, so it isn't sent each minute for \
         good: {:?}",
        resume.said
    );
    let _ = fs::remove_dir_all(&home);
}
