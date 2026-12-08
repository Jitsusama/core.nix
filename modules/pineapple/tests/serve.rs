//! pineapple serve, as the launcher asks it: a live stop and a live
//! alert are served as rows titled in the vocabulary's words, a shadow
//! stop isn't and is only written down as what it would have told, and
//! a press from anything but Joel's shell, as this test is, is refused
//! and changes nothing; a live stop's row names a machine that couldn't
//! take it as soon as that's known; and a live stop's notice is closed
//! once it's resumed, and one that couldn't be sent is sent again; and
//! what a stop paused is tended at each look, a tend that fails whole
//! journalled as it is rationed, and a stop on everything that stands
//! held by the machine's own programs, at the time it is.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use daemon_client::{Daemon, until};
use pineapple::pause;
use serde_json::{Value, json};

mod pause_plan;
mod shell_written;

fn state(case: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("pineapple-serve-{case}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    let kept = dir.join("pineapple");
    fs::create_dir_all(kept.join("stops")).expect("a scratch state folder");
    let stop = |id: &str, file: &str, shadow: bool| {
        let record = json!({"id": id, "shadow": shadow, "reaches": ["pr:example/shop#12"],
            "fell_back": false, "heard_at": 10, "by_joel": false, "said_by": "U0OTHER001",
            "where": "https://example.slack.com/archives/C1/p1", "words": "pineapple override",
            "resumed": null});
        fs::write(kept.join("stops").join(file), record.to_string()).expect("a stop is written");
    };
    stop("slack:C1:1.0", "live.json", false);
    stop("slack:C2:1.0", "shadow.json", true);
    let joke = json!({"key": "slack:C3:2.0", "thread": "slack:C3:1.0", "verdict": "waved:joke",
        "heard_at": 4_102_444_800_000_u64, "by_joel": false, "shadow": false,
        "text": "pineapple override jk", "link": "https://example.slack.com/archives/C3/p2",
        "author": "U0OTHER001", "reaches": [], "would_reach": ["everything"],
        "would_fall_back": true});
    // A line cut short inside a character follows it, as a torn write
    // leaves a log: the joke's row is served only if the log is read
    // past what isn't text.
    let mut decisions = format!("{joke}\n").into_bytes();
    decisions.extend_from_slice(b"{\"text\":\"caf\xc3");
    fs::write(kept.join("decisions.jsonl"), decisions).expect("a decision is written");
    let vocabulary = json!({"things": [{"id": "for-you:source:pineapple", "said": {
        "someone": "someone", "stopped": "{who} stopped agents on {reach}",
        "joke": "{who} joked", "reach:pr": "pull request {repo}#{number}"}}]});
    fs::write(dir.join("words.json"), vocabulary.to_string()).expect("words are written");
    dir
}

/// `pineapple serve` on `socket` over the state under `dir`, looking
/// every 50 ms, with what a stop pauses read from `plan`: never the
/// machine's own plan, which pauses its real agents.
fn serving(dir: &Path, socket: &Path, plan: &Path) -> Command {
    let mut command = Command::new(env!("CARGO_BIN_EXE_pineapple"));
    command
        .args(["serve", "--socket"])
        .arg(socket)
        .arg("--vocabulary")
        .arg(dir.join("words.json"))
        .args(["--every", "50"])
        .env("XDG_STATE_HOME", dir)
        .env("PINEAPPLE_PAUSE", plan);
    command
}

fn keys(answer: &Value) -> Vec<&str> {
    answer["records"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|record| record["key"].as_str())
        .collect()
}

#[test]
fn live_rows_are_served_shadow_ones_written_down_and_a_stranger_refused() {
    let dir = state("rows");
    let socket = dir.join("pineapple.sock");
    let mut command = serving(&dir, &socket, &dir.join("no-plan.json"));
    let daemon = Daemon::start(&mut command, socket, dir.clone());
    let mut client = daemon.client();
    let would_tell = dir.join("pineapple/would-tell.jsonl");
    until("the shadow stop was never written down", || {
        fs::read_to_string(&would_tell).is_ok_and(|text| text.contains("slack:C2:1.0"))
    });
    let listed = client.ask(&json!({"id": 1, "ask": "list", "kind": "pineapple"}));
    assert_eq!(
        keys(&listed),
        ["pineapple:slack:C1:1.0", "pineapple:joke:slack:C3:1.0"],
        "the live stop and the live joke, oldest first, and no shadow stop: {listed}"
    );
    assert_eq!(
        listed["records"][0]["title"], "Someone stopped agents on pull request example/shop#12",
        "titled in the vocabulary's words"
    );
    let refused = client.ask(&json!({"id": 2, "ask": "resume", "key": "pineapple:slack:C1:1.0"}));
    let code = refused["error"]["code"].as_str().unwrap_or_default();
    assert!(
        code == "not-joel" || code == "no-peer",
        "a press from a test isn't Joel's: {refused}"
    );
    let record: Value = serde_json::from_str(
        &fs::read_to_string(dir.join("pineapple/stops/live.json")).expect("kept"),
    )
    .expect("json");
    assert!(record["resumed"].is_null(), "and the stop still stands");
    let paused = client.ask(&json!({"id": 3, "ask": "pause", "scope": "all"}));
    let code = paused["error"]["code"].as_str().unwrap_or_default();
    assert!(
        code == "not-joel" || code == "no-peer",
        "nor is its Pause All Agents: {paused}"
    );
    assert!(
        !dir.join("pineapple/paused").exists(),
        "and nothing was paused"
    );
    drop(daemon);
}

#[test]
fn a_stop_names_a_machine_that_couldnt_take_it_as_soon_as_its_known() {
    let dir = state("unreached");
    let vocabulary = json!({"things": [{"id": "for-you:source:pineapple", "said": {
        "someone": "someone", "stopped": "{who} stopped agents on {reach}",
        "unreached": ", not yet on {machines}", "reach:pr": "pull request {repo}#{number}"}}]});
    fs::write(dir.join("words.json"), vocabulary.to_string()).expect("words are written");
    let socket = dir.join("pineapple.sock");
    let mut command = serving(&dir, &socket, &dir.join("no-plan.json"));
    let daemon = Daemon::start(&mut command, socket, dir.clone());
    // Each look asks afresh, since `until` looks without changing anything.
    let title = |client: &mut daemon_client::Client| {
        let listed = client.ask(&json!({"id": 1, "ask": "list", "kind": "pineapple"}));
        listed["records"][0]["title"]
            .as_str()
            .unwrap_or_default()
            .to_owned()
    };
    let plain = "Someone stopped agents on pull request example/shop#12";
    until("the live stop was never served", || {
        title(&mut daemon.client()) == plain
    });
    let carried = dir.join("pineapple/carried");
    fs::create_dir_all(&carried).expect("a carried folder");
    let given = json!({"machines": [{"machine": "far", "realm": null, "asked": false,
        "holds": null}]});
    fs::write(carried.join("live.json"), given.to_string()).expect("what was given");
    until(
        "the row never named the machine that couldn't take it",
        || title(&mut daemon.client()) == format!("{plain}, not yet on far"),
    );
    drop(daemon);
}

/// A stand-in program that writes the arguments it was given to `heard`,
/// a line each time, and answers `says`.
fn stand_in(dir: &Path, name: &str, heard: &Path, says: &str) -> PathBuf {
    let program = dir.join(name);
    let script = format!(
        "#!/bin/sh\necho \"$*\" >> {}\necho {says}\n",
        heard.display()
    );
    shell_written::program(&program, &script);
    program
}

/// A stand-in busctl: it names the notices server as `server` holds it,
/// and writes any other call it's asked to `closed`, a line each.
fn busctl(dir: &Path, server: &Path, closed: &Path) -> PathBuf {
    let program = dir.join("busctl");
    let script = format!(
        "#!/bin/sh\ncase \"$*\" in\n*GetNameOwner*) echo \"s \\\"$(cat {})\\\"\" ;;\n\
         *) echo \"$*\" >> {} ;;\nesac\n",
        server.display(),
        closed.display()
    );
    shell_written::program(&program, &script);
    program
}

/// The live stop's daemon, started knocking through stand-ins, once it has
/// knocked for the live stop: the daemon, and where its server's name and
/// what it closed are kept.
fn knocked(case: &str) -> (Daemon, PathBuf, PathBuf, PathBuf) {
    knocked_for(case, |_| {})
}

/// The same, once `said` has changed the live stop's record.
fn knocked_for(case: &str, said: impl FnOnce(&mut Value)) -> (Daemon, PathBuf, PathBuf, PathBuf) {
    let dir = state(case);
    let live = dir.join("pineapple/stops/live.json");
    let mut record: Value =
        serde_json::from_str(&fs::read_to_string(&live).expect("kept")).expect("json");
    said(&mut record);
    fs::write(&live, record.to_string()).expect("the stop is said");
    let socket = dir.join("pineapple.sock");
    let notified = dir.join("notified");
    let server = dir.join("server");
    let closed = dir.join("closed");
    fs::write(&server, ":1.42").expect("a server is named");
    let mut command = Command::new(env!("CARGO_BIN_EXE_pineapple"));
    command
        .args(["serve", "--socket"])
        .arg(&socket)
        .arg("--vocabulary")
        .arg(dir.join("words.json"))
        .arg("--notify-send")
        .arg(stand_in(&dir, "notify-send", &notified, "7"))
        .arg("--busctl")
        .arg(busctl(&dir, &server, &closed))
        .args(["--every", "50"])
        .env("XDG_STATE_HOME", &dir)
        .env("PINEAPPLE_PAUSE", dir.join("no-plan.json"));
    let daemon = Daemon::start(&mut command, socket, dir.clone());
    until("the live stop never knocked", || {
        fs::read_to_string(&notified).is_ok_and(|text| text.contains("Someone stopped agents"))
    });
    let knock = fs::read_to_string(&notified).expect("the knock was heard");
    assert!(
        knock.contains("--print-id -- Someone stopped agents"),
        "its options end before its title, so no words said are taken as one: {knock}"
    );
    until("the live stop's notice was never kept", || {
        fs::read_to_string(dir.join("pineapple/told.json")).is_ok_and(|told| told.contains(":1.42"))
    });
    assert!(
        !closed.exists(),
        "nothing is closed while its stop stands: {:?}",
        fs::read_to_string(&closed)
    );
    (daemon, dir, server, closed)
}

/// Resumes the live stop, as Joel's press writes it.
fn resume(dir: &Path) {
    let live = dir.join("pineapple/stops/live.json");
    let mut record: Value =
        serde_json::from_str(&fs::read_to_string(&live).expect("kept")).expect("json");
    record["resumed"] = json!({"at": 20, "by": "joel"});
    fs::write(&live, record.to_string()).expect("the stop is resumed");
}

#[test]
fn a_live_stops_notice_is_closed_once_it_is_resumed() {
    let (daemon, dir, _, closed) = knocked("notices");
    resume(&dir);
    until("the resumed stop's notice was never closed", || {
        fs::read_to_string(&closed).is_ok_and(|text| !text.is_empty())
    });
    let asked = fs::read_to_string(&closed).expect("what closed");
    assert_eq!(
        asked.lines().collect::<Vec<_>>(),
        [
            "--user call org.freedesktop.Notifications /org/freedesktop/Notifications \
          org.freedesktop.Notifications CloseNotification u 7"
        ],
        "the resumed stop's notice alone is closed, by the number it was given"
    );
    drop(daemon);
}

#[test]
fn a_stops_notice_goes_out_plain_whatever_its_words_hold() {
    let (daemon, dir, _, _) = knocked_for("plain", |record| {
        record["reaches"] = json!(["pr:exa\u{0}mple/shop#12"]);
        // As Slack's API sends it: `<a href="https://x">override</a> &amp;`
        // said, its `&`, `<` and `>` as entities.
        record["words"] =
            json!("pineapple &lt;a href=\"https://x\"&gt;override&lt;/a&gt; &amp;amp;\u{0} now");
    });
    let knock = fs::read_to_string(dir.join("notified")).expect("the knock was heard");
    assert!(
        knock.contains("Someone stopped agents on pull request exa mple/shop#12"),
        "a NUL in what it reaches parts the title's words rather than losing the notice: {knock}"
    );
    assert!(
        knock.contains("pineapple &lt;a href=\"https://x\"&gt;override&lt;/a&gt; &amp;amp; now"),
        "its words are shown as said, read back from Slack's entities once and never \
         drawn as markup: {knock}"
    );
    drop(daemon);
}

#[test]
fn a_stops_notice_that_couldnt_be_sent_is_sent_again_and_told_once() {
    let dir = state("again");
    let socket = dir.join("pineapple.sock");
    let notified = dir.join("notified");
    // Refuses the stop's first two knocks, as while the notices server
    // starts again, and takes every one after.
    let program = dir.join("notify-send");
    let script = format!(
        "#!/bin/sh\necho \"$*\" >> {heard}\ncase \"$*\" in *\"stopped agents\"*)\n\
         [ \"$(grep -c 'stopped agents' {heard})\" -gt 2 ] || exit 1 ;;\nesac\necho 7\n",
        heard = notified.display()
    );
    shell_written::program(&program, &script);
    let mut command = Command::new(env!("CARGO_BIN_EXE_pineapple"));
    command
        .args(["serve", "--socket"])
        .arg(&socket)
        .arg("--vocabulary")
        .arg(dir.join("words.json"))
        .arg("--notify-send")
        .arg(&program)
        .args(["--every", "50"])
        .env("XDG_STATE_HOME", &dir)
        .env("PINEAPPLE_PAUSE", dir.join("no-plan.json"));
    let daemon = Daemon::start(&mut command, socket, dir.clone());
    until("the live stop was never told", || {
        fs::read_to_string(dir.join("pineapple/told.json"))
            .is_ok_and(|told| told.contains("slack:C1:1.0@"))
    });
    let knocks = || {
        fs::read_to_string(&notified)
            .unwrap_or_default()
            .lines()
            .filter(|line| line.contains("stopped agents"))
            .count()
    };
    assert_eq!(knocks(), 3, "knocked again until it went");
    // Long enough for a dozen looks, each of which could knock again.
    std::thread::sleep(std::time::Duration::from_millis(600));
    assert_eq!(knocks(), 3, "and not once it went");
    let told = fs::read_to_string(dir.join("pineapple/would-tell.jsonl")).expect("written down");
    let live: Vec<&str> = told
        .lines()
        .filter(|line| line.contains("slack:C1:1.0"))
        .collect();
    assert_eq!(
        live.len(),
        1,
        "written down once, at its first look: {told}"
    );
    assert!(
        live[0].contains("\"shadow\":false"),
        "as live, though that first knock didn't go: {told}"
    );
    drop(daemon);
}

#[test]
fn a_notice_numbered_by_a_server_since_started_again_is_left_alone() {
    let (daemon, dir, server, closed) = knocked("restarted");
    // The shell started again, as a switch starts it, so number 7 may now
    // be another program's notice.
    fs::write(&server, ":1.99").expect("the server is named again");
    resume(&dir);
    until("the resumed stop was never let go", || {
        fs::read_to_string(dir.join("pineapple/told.json"))
            .is_ok_and(|told| !told.contains("pineapple:slack:C1:1.0@"))
    });
    assert!(
        !closed.exists(),
        "a number from the server before is never closed: {:?}",
        fs::read_to_string(&closed)
    );
    drop(daemon);
}

#[test]
fn a_tend_that_fails_at_each_look_is_journalled_once() {
    let dir = state("tend-fails");
    fs::write(dir.join("pineapple/paused"), "").expect("a file in the pause folder's way");
    let systemctl = dir.join("systemctl");
    shell_written::program(&systemctl, "#!/bin/sh\nexit 0\n");
    let plan = dir.join("pause.json");
    fs::write(&plan, json!({"systemctl": systemctl}).to_string()).expect("a plan");
    let journal = dir.join("journal");
    let socket = dir.join("pineapple.sock");
    // A plan of its own, naming a stand-in.
    let mut command = serving(&dir, &socket, &plan);
    command.stderr(fs::File::create(&journal).expect("a file for what it journals"));
    let daemon = Daemon::start(&mut command, socket, dir.clone());
    let told = || {
        fs::read_to_string(&journal)
            .unwrap_or_default()
            .lines()
            .filter(|line| line.starts_with("<4>couldn't tend what a stop paused: "))
            .map(str::to_owned)
            .collect::<Vec<_>>()
    };
    until("a tend that failed whole was never journalled", || {
        !told().is_empty()
    });
    // The second stop is written only once the first is written down,
    // so it is written down by a look after the first line's, which
    // tended first and failed the same way.
    for id in ["slack:C8:1.0", "slack:C9:1.0"] {
        let record = json!({"id": id, "shadow": true, "reaches": ["pr:example/shop#12"],
            "fell_back": false, "heard_at": 10, "by_joel": false, "said_by": "U0OTHER001",
            "where": "https://example.slack.com/archives/C8/p1", "words": "pineapple override",
            "resumed": null});
        let file = format!("pineapple/stops/{}.json", &id[6..8]);
        fs::write(dir.join(file), record.to_string()).expect("a stop is written");
        until(
            "a stop written after the first look was never written down",
            || {
                fs::read_to_string(dir.join("pineapple/would-tell.jsonl"))
                    .is_ok_and(|text| text.contains(id))
            },
        );
    }
    // Only a tend after those, by the tending that told the failure,
    // says it is over.
    fs::remove_file(dir.join("pineapple/paused")).expect("the file in the way goes");
    until("a tend that looked again was never journalled", || {
        fs::read_to_string(&journal)
            .is_ok_and(|text| text.contains("what a stop paused is tended again"))
    });
    let told = told();
    assert!(
        told.len() == 1 && told[0].ends_with("line 1 of at most 4 in the last hour"),
        "the daemon journals what its tending says and keeps it from look to look, so a \
         tend that fails at each costs the journal one line: {told:?}"
    );
    drop(daemon);
}

/// The time it is, in milliseconds, as the daemon reads it.
fn now_ms() -> u64 {
    let since = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("a clock past 1970");
    u64::try_from(since.as_millis()).expect("a time that fits")
}

/// When the stop said at `at` last had agents' starts asked, by the
/// record of it kept under `kept`.
fn starts_asked(kept: &Path, at: u64) -> Option<u64> {
    let record = kept.join(format!("paused/{}.json", pause::id(at)));
    let paused: Value = serde_json::from_str(&fs::read_to_string(record).ok()?).ok()?;
    paused["starts_asked"].as_u64()
}

// The daemon's own loop, and not a look a case drives: only this holds
// that the loop hands its look the time it is, at each look, and
// programs that are run on the machine and whose answers it reads.
// That it looks at all and journals what a look says, the case above
// holds too. How long the loop gives a program to answer isn't held,
// past the stand-ins' own few milliseconds, and the time is held to
// about a look: a loop handing each look the time it read a look
// before passes.
#[test]
fn a_stop_on_everything_that_stands_is_held_by_the_machines_programs_at_the_time_it_is() {
    let dir = state("tend-holds");
    let kept = dir.join("pineapple");
    let written = pause_plan::written(&dir);
    let plan = pause::Plan::from_json(&fs::read_to_string(&written).expect("a plan"))
        .expect("a plan that reads");
    // Said two minutes ago, so the daemon's next look asks mycelium to
    // refuse agents' starts again, and notes when: a stop whose starts
    // were asked under a minute ago waits, which leaves a minute to
    // spare, so a clock stepped back by less during the case fails the
    // times below and not the wait for them.
    let stop = || {
        let began = now_ms();
        let at = began - 120_000;
        let mut runs = pause::System {
            limit: Duration::from_secs(6),
        };
        let took =
            pause::stop(&plan, &kept, &pause::id(at), "here", at, &mut runs).expect("a stop");
        assert!(
            took.len() == 1 && took[0].failed.is_empty(),
            "a stop on everything stands: {took:?}"
        );
        (began, at)
    };
    let asked = || fs::read_to_string(dir.join("asked")).unwrap_or_default();
    let (began, at) = stop();
    let before = asked().lines().count();
    let socket = dir.join("pineapple.sock");
    let mut command = serving(&dir, &socket, &written);
    let daemon = Daemon::start(&mut command, socket, dir.clone());
    let since = |words: &str| {
        asked()
            .lines()
            .skip(before)
            .any(|one| one.starts_with(words))
    };
    until(
        "the daemon's look never asked the machine's systemd what runs",
        || since("systemctl --user list-units "),
    );
    until(
        "the daemon's look never asked mycelium how agents' starts stand",
        || since("mycelium starts list"),
    );
    // The stand-in lists them open, and only a look that read that
    // asks them refused.
    until(
        "the daemon's look never read mycelium's answer that agents' starts stand open",
        || since("mycelium starts stop"),
    );
    // When a look noted that it asks of the starts of the stop said at
    // `at`, which must lie from `low` to the time this reads it.
    let within = |said: &str, low: u64, at: u64| {
        let unnoted = format!(
            "the daemon's look never noted when it asks of agents' starts again, for the \
             stop said {said}"
        );
        until(&unnoted, || {
            starts_asked(&kept, at).is_some_and(|noted| noted != at)
        });
        let (noted, ended) = (starts_asked(&kept, at), now_ms());
        assert!(
            noted.is_some_and(|noted| low <= noted && noted <= ended),
            "the look notes the time it is, between {low} and {ended}, for the stop said \
             {said}, and not the stop's {at} or a time of its own: {noted:?}"
        );
        noted.unwrap_or_default()
    };
    let first = within("before the daemon began", began, at);
    // A stop said once the daemon looks is noted at a look after the
    // first, so at a time past the first's: a loop that read the time
    // once, as it began, would note both at that time. The bound is
    // the first look's time and not when this stop was said, as the
    // loop reads the time before it takes the pause folder: a look
    // held up between the two for as long as this stop takes to say
    // would rightly note a time before it was said.
    let (_, at) = stop();
    within("while the daemon looked", first + 1, at);
    drop(daemon);
}
