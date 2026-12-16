//! The listener's runs, over session logs, ledgers and a routes file made
//! in a folder of their own.
//!
//! Long because each run is told from the day of his it hears, which the
//! tests here share.

use super::node::node_took;
use super::*;
use serde_json::{Value, json};
use std::fs;
use std::io::Write;
use std::sync::atomic::{AtomicUsize, Ordering};

mod answered;
mod apart;
mod aside;
mod closer;
mod hubs;
mod said_again;
mod sends;
mod standing;
mod troubles;

/// 20:00 UTC on 16 November 2026.
const AT: i64 = 1_794_859_200_000;

const CELLS: &str = r#"{"Ok":{"Sessions":[
    {"id":"s-live","address":"ABC123","state":"busy"},
    {"id":"s-void","address":"VOID01","state":"idle"}]}}"#;

/// How many places this program has made, which each place's folder is
/// named by: cases run as threads of one program, so its number alone
/// tells no two of them apart.
static PLACES: AtomicUsize = AtomicUsize::new(0);

struct Place {
    root: PathBuf,
}

impl Place {
    /// A place in a folder of its own, whatever another case named its:
    /// the folder bears the program's number and the place's count in it.
    fn new(name: &str) -> Self {
        let made = PLACES.fetch_add(1, Ordering::Relaxed);
        let program = std::process::id();
        let root = std::env::temp_dir().join(format!("pain-hear-{name}-{program}-{made}"));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(root.join("sessions")).expect("a folder");
        fs::create_dir_all(root.join("state")).expect("a folder");
        fs::create_dir_all(root.join("void")).expect("a folder");
        Self { root }
    }

    fn ears(&self) -> Ears {
        Ears {
            sessions: self.root.join("sessions"),
            state: self.root.join("state"),
            misses: self.root.join("misses.jsonl"),
            misses_from: 0,
            void: self.root.join("void"),
            messages: self.root.join("messages"),
            switches: self.root.join("switches.jsonl"),
            core: self.root.join("core.git"),
            git: "git".into(),
            asks_end: Instant::now() + Duration::from_secs(3600),
            at: AT,
            offset_s: -5 * 3600,
            hubs: Vec::new(),
            hubless: None,
            mesh: self.root.join("mesh"),
            unnamed: None,
            here: "home".into(),
        }
    }

    /// The needs this place's listener kept as put to hubs, from every day.
    fn needs(&self) -> Vec<serde_json::Value> {
        let Ok(days) = fs::read_dir(self.root.join("mesh/mesh-workflow/needs")) else {
            return Vec::new();
        };
        days.flatten()
            .flat_map(|day| {
                fs::read_to_string(day.path())
                    .unwrap_or_default()
                    .lines()
                    .filter_map(|line| serde_json::from_str(line).ok())
                    .collect::<Vec<_>>()
            })
            .collect()
    }

    /// Adds a line to this place's misses ledger that carries `words`
    /// for another owner, Y, as one written by hand before the listener
    /// wrote its own.
    fn carrying(&self, words: &str) {
        let line = json!({"at": "x", "words": words, "owner": "Y"});
        let mut ledger = fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(self.root.join("misses.jsonl"))
            .expect("a ledger");
        writeln!(ledger, "{line}").expect("a ledger line");
    }

    /// The lines the listener wrote of pains into this place's misses
    /// ledger, as they stand in it, none of them a line `carrying` added.
    fn pains_ledgered(&self) -> String {
        fs::read_to_string(self.root.join("misses.jsonl"))
            .unwrap_or_default()
            .lines()
            .filter(|line| line.contains(r#""pain":"#))
            .collect::<Vec<_>>()
            .join("\n")
    }

    fn routes(&self) {
        fs::write(
            self.root.join("state/routes.json"),
            r#"{"from":"EAR001","fallback":"ORCH01","ledgers":"ORCH01","never":["NEVER1"]}"#,
        )
        .expect("routes written");
    }

    fn log(&self, folder: &str, session: &str, cwd: &Path, lines: &[String]) -> PathBuf {
        self.log_from("10", folder, session, cwd, lines)
    }

    /// A log begun at `hour` on 16 November, as pi names it by its start.
    fn log_from(
        &self,
        hour: &str,
        folder: &str,
        session: &str,
        cwd: &Path,
        lines: &[String],
    ) -> PathBuf {
        let dir = self.root.join("sessions").join(folder);
        fs::create_dir_all(&dir).expect("a folder");
        let path = dir.join(format!("2026-11-16T{hour}-00-00-000Z_{session}.jsonl"));
        let header = json!({"type": "session", "version": 3, "id": session,
                            "timestamp": "2026-11-16T10:00:00.000Z", "cwd": cwd});
        let mut text = header.to_string() + "\n";
        for line in lines {
            text += line;
            text += "\n";
        }
        fs::write(&path, text).expect("a log written");
        path
    }

    fn heard(&self) -> Vec<Heard> {
        fs::read_to_string(self.root.join("state/heard.jsonl"))
            .unwrap_or_default()
            .lines()
            .map(|l| serde_json::from_str(l).expect("a heard line"))
            .collect()
    }
}

impl Drop for Place {
    // Each run's folders hold made-up words only, but they'd pile up in the
    // temp folder run after run.
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.root);
    }
}

fn user(id: &str, stamp: &str, text: &str) -> String {
    json!({"type": "message", "id": id, "parentId": "p", "timestamp": stamp,
           "message": {"role": "user", "content": [{"type": "text", "text": text}],
                       "timestamp": 0}})
    .to_string()
}

fn tool(name: &str) -> Vec<String> {
    vec![
        json!({"type": "message", "id": "a", "parentId": "p",
               "timestamp": "2026-11-16T19:29:00.000Z",
               "message": {"role": "assistant", "timestamp": 0,
                           "content": [{"type": "toolCall", "id": "c", "name": name,
                                        "arguments": {}}]}})
        .to_string(),
        json!({"type": "message", "id": "r", "parentId": "a",
               "timestamp": "2026-11-16T19:29:01.000Z",
               "message": {"role": "toolResult", "toolCallId": "c", "toolName": name,
                           "isError": true, "timestamp": 0,
                           "content": [{"type": "text", "text": "boom"}]}})
        .to_string(),
    ]
}

/// A day of his: two pains and praise in a live session, one older than a
/// day, one a misses line already carries, one in the void and one in a
/// lab.
fn a_day(place: &Place) -> PathBuf {
    place.carrying("the launcher is way too tight ... on the right");
    let mut live = vec![user(
        "old",
        "2026-11-15T10:00:00.000Z",
        "this fucking thing",
    )];
    live.extend(tool("bash"));
    live.extend([
        user("e1", "2026-11-16T19:30:00.000Z", "no, that's broken again"),
        user("e2", "2026-11-16T19:31:00.000Z", "I love this page!"),
        user("e3", "2026-11-16T19:40:00.000Z", "status update"),
        user(
            "e4",
            "2026-11-16T19:45:00.000Z",
            "the launcher is way too tight on the right hand side, wtf",
        ),
    ]);
    let path = place.log("src", "s-live", Path::new("/home/j/src"), &live);
    place.log(
        "void",
        "s-void",
        &place.root.join("void"),
        &[user(
            "v1",
            "2026-11-16T19:50:00.000Z",
            "[Joel is asking from outside this window: answer first.]\n\nwhy is the launcher \
             so slow\n\nAttached:\n- window: kitty · zsh",
        )],
    );
    place.log(
        "lab",
        "s-lab",
        Path::new("/c/quest-workspace/Q/tmp"),
        &[user("l1", "2026-11-16T19:50:00.000Z", "no, wrong")],
    );
    path
}

/// Two cases that named their place alike shared its folder, and the
/// later emptied the earlier's under it: on 15 December two such ran as
/// threads of one program and one of them failed in each of two runs.
#[test]
fn two_places_of_one_name_each_keep_a_folder_of_their_own() {
    let first = Place::new("one-name");
    let kept = first.root.join("state/kept");
    fs::write(&kept, "the first's").expect("a file");
    let second = Place::new("one-name");
    assert_ne!(
        first.root, second.root,
        "two places of one name were given one folder"
    );
    assert!(
        kept.exists(),
        "a second place of the name emptied the first's folder"
    );
}

#[test]
fn each_pain_sent_is_kept_before_the_next_send() {
    let place = Place::new("kept");
    place.routes();
    a_day(&place);
    let mut kept_by_then = Vec::new();
    let heard_at = place.root.join("state/heard.jsonl");
    hear(&place.ears(), CELLS, &mut |to, _| {
        if to == "ORCH01" {
            kept_by_then.push(fs::read_to_string(&heard_at).unwrap_or_default());
        }
        true
    })
    .expect("a run");
    assert!(
        kept_by_then
            .first()
            .is_some_and(|kept| kept.contains(r#""to":"ABC123""#)),
        "a run stopped before its next send would send the owner's finding again: \
         {kept_by_then:?}"
    );
}

#[test]
fn a_send_counts_only_when_the_node_took_it() {
    assert!(node_took(r#"{"Ok":{"Sent":1}}"#), "taken");
    assert!(
        !node_took(r#"{"Err":"from: \"bad/x\" is not a mesh name"}"#),
        "mycelium exits 0 on a refusal, so its answer says"
    );
    assert!(!node_took(""), "no answer");
}

#[test]
fn a_command_that_leaves_its_output_open_is_not_waited_on() {
    let started = std::time::Instant::now();
    let shell = std::env::var("BASH").unwrap_or_else(|_| "sh".into());
    let mut leaving = Command::new(shell);
    leaving.args(["-c", "sleep 30 & echo hi"]);
    let _ = output_within(&mut leaving, std::time::Duration::from_millis(500));
    assert!(
        started.elapsed() < std::time::Duration::from_secs(5),
        "a child holding the pipe open doesn't hold the run"
    );
}

#[test]
fn a_command_printing_more_than_a_pipe_holds_is_read_whole() {
    let mut zeros = Command::new("head");
    zeros.args(["-c", "300000", "/dev/zero"]);
    let out = output_within(&mut zeros, std::time::Duration::from_secs(5));
    assert_eq!(out.map(|o| o.len()), Some(300_000));
}

/// read's state of several sessions' turns, each `(log, enter, wait_ms)`.
fn timed_logs(place: &Place, turns: &[(&str, i64, i64)]) {
    let mut logs = serde_json::Map::new();
    for (name, enter, wait_ms) in turns {
        let turns = json!([{"offset": 0, "enter": enter, "delivered": enter,
            "calls": [{"start": enter + wait_ms, "ms": 4000, "stop": "done"}],
            "again": false, "correction": false, "status": false}]);
        logs.insert(
            (*name).to_string(),
            json!({"end": 0, "open": false, "turns": turns}),
        );
    }
    let kept = json!({"reader": "r", "logs": logs});
    fs::write(place.root.join("state/pi-logs.json"), kept.to_string()).expect("written");
}

#[test]
fn a_session_carried_into_a_new_log_is_heard_once_and_goes_to_the_live_cell() {
    let place = Place::new("carried-on");
    place.routes();
    // The old log began first, as pi names it, and its session has ended.
    let cells = r#"{"Ok":{"Sessions":[
        {"id":"s-old","address":"DEF456","state":"ended"},
        {"id":"s-new","address":"ABC123","state":"busy"}]}}"#;
    let said = [user(
        "a",
        "2026-11-16T19:50:00.000Z",
        "no, the drawer forgets its place",
    )];
    place.log_from("09", "src", "s-old", Path::new("/home/j/src"), &said);
    place.log_from("10", "src", "s-new", Path::new("/home/j/src"), &said);
    timed_logs(
        &place,
        &[
            (
                "2026-11-16T09-00-00-000Z_s-old.jsonl",
                1_794_858_600_000,
                180_000,
            ),
            (
                "2026-11-16T10-00-00-000Z_s-new.jsonl",
                1_794_858_600_000,
                180_000,
            ),
        ],
    );
    let mut sent: Vec<(String, String)> = Vec::new();
    let hour = hear(&place.ears(), cells, &mut |to, text| {
        sent.push((to.into(), text.into()));
        true
    })
    .expect("a run");
    let to_live = sent.iter().filter(|(to, _)| to == "ABC123").count();
    let drawer = sent.iter().filter(|(_, t)| t.contains("drawer")).count();
    let stalls = sent
        .iter()
        .map(|(_, t)| t.matches("turn of").count())
        .sum::<usize>();
    assert_eq!(
        (to_live, drawer, stalls, hour.heard),
        (1, 1, 1, 1),
        "the live cell carrying it on owns it: {sent:?}"
    );
}

#[test]
fn two_sessions_stalled_in_the_same_second_are_both_heard() {
    let place = Place::new("two-stalls");
    place.routes();
    place.log("src", "s-live", Path::new("/home/j/src"), &[]);
    place.log("elsewhere", "s-other", Path::new("/home/j/other"), &[]);
    timed_logs(
        &place,
        &[
            (
                "2026-11-16T10-00-00-000Z_s-live.jsonl",
                1_794_858_600_000,
                180_000,
            ),
            (
                "2026-11-16T10-00-00-000Z_s-other.jsonl",
                1_794_858_600_000,
                90_000,
            ),
        ],
    );
    let cells = r#"{"Ok":{"Sessions":[
        {"id":"s-live","address":"ABC123","state":"busy"},
        {"id":"s-other","address":"GHI789","state":"busy"}]}}"#;
    let hour = hear(&place.ears(), cells, &mut |_, _| true).expect("a run");
    assert_eq!(hour.stalled, 2, "{:?}", place.heard());
}

#[test]
fn a_first_run_sends_each_new_pain_to_its_owner_once() {
    let place = Place::new("first");
    place.routes();
    a_day(&place);
    let mut sent: Vec<(String, String)> = Vec::new();
    let hour = hear(&place.ears(), CELLS, &mut |to, text| {
        sent.push((to.to_string(), text.to_string()));
        true
    })
    .expect("a run");
    let to: Vec<&str> = sent.iter().map(|(to, _)| to.as_str()).collect();
    assert_eq!(
        to.iter().filter(|t| **t == "ABC123").count(),
        1,
        "one finding: {sent:?}"
    );
    assert!(hour.troubles.is_empty(), "a run that went well: {hour:?}");
    let fallen: Vec<&str> = sent
        .iter()
        .filter(|(to, _)| to == "ORCH01")
        .map(|(_, text)| text.as_str())
        .collect();
    assert!(
        fallen.len() == 1 && fallen[0].contains("slow") && !fallen[0].contains("broken again"),
        "the fallback wasn't sent the void's pain alone, once, with no note of the pain its \
         owner was sent: {fallen:?}"
    );
    assert!(!to.contains(&"VOID01"), "nothing goes to the void");
    let live = &sent.iter().find(|(to, _)| to == "ABC123").expect("sent").1;
    assert!(
        live.contains("broken again") && live.contains("status update"),
        "{live}"
    );
    assert!(
        live.contains("bash failed"),
        "the tool that failed before it: {live}"
    );
    assert!(!live.contains("love"), "praise isn't pain: {live}");
    assert!(
        !live.contains("fucking"),
        "older than a day isn't heard: {live}"
    );
    assert!(
        !live.contains("tight"),
        "what a ledger line carries goes to no one: {live}"
    );
    let heard = place.heard();
    assert_eq!(heard.len(), 4, "{heard:?}");
    assert!(
        heard.iter().any(|h| h.carried && h.entry == "e4"),
        "the ledger carries it: {heard:?}"
    );
    assert!(
        !heard.iter().any(|h| h.entry == "l1"),
        "a lab's words aren't his"
    );
    assert_eq!(hour.heard, 4);
    assert_eq!(hour.routed, 3);
    assert_eq!(hour.open, 2, "the void's pain is open to no cell");
    let kept: Hour = serde_json::from_str(
        &fs::read_to_string(place.root.join("state/hour.json")).expect("hour.json"),
    )
    .expect("an hour");
    assert_eq!(kept, hour);
    let misses = fs::read_to_string(place.root.join("misses.jsonl")).expect("misses written");
    let carried = misses
        .lines()
        .filter_map(|line| serde_json::from_str::<serde_json::Value>(line).ok())
        .find(|line| line["pain"] == "s-live/e4");
    assert_eq!(
        carried.map(|line| (line["owner"].clone(), line["carried"].clone())),
        Some((json!("Y"), json!(true))),
        "the pain a ledger line carried before it was sent wasn't written to that line's owner"
    );
}

/// On 5 December three things he said to other sessions each cost the
/// keeper a turn, as notes of pains their owners had been sent.
#[test]
fn the_keeper_hears_nothing_of_a_pain_its_owner_was_sent_whatever_the_routes_say_of_its_cell() {
    for (name, more) in [
        ("owned", r#""apart":[]"#),
        ("owned-told", r#""told":["abc123"]"#),
        ("owned-apart", r#""apart":["abc123"]"#),
    ] {
        let place = a_day_routed(name, more);
        let (hour, sent) = put_to_three(&place);
        for owner in ["ABC123", "GHI789"] {
            assert!(
                sent.iter().any(|(to, _)| to == owner),
                "under {more}, {owner} wasn't asked of its own pain: {sent:?}"
            );
        }
        let to_keeper: Vec<&str> = sent
            .iter()
            .filter(|(to, _)| to == "ORCH01")
            .map(|(_, text)| text.as_str())
            .collect();
        assert!(
            to_keeper.len() == 1
                && to_keeper[0].contains("launcher so slow")
                && !to_keeper[0].contains(route::FOR_THE_KEEPER),
            "under {more}, the keeper was sent more than the void's pain, which is its own \
             as the fallback: {to_keeper:?}"
        );
        assert!(
            hour.troubles.is_empty(),
            "under {more}, a run that went well said a trouble: {hour:?}"
        );
    }
}

/// A run at `place` whose node names three live cells, ABC123, GHI789 and
/// VOID01, and takes every send: its hour, and each send it was put, to
/// whom and saying what.
fn put_to_three(place: &Place) -> (Hour, Vec<(String, String)>) {
    let cells = r#"{"Ok":{"Sessions":[
        {"id":"s-live","address":"ABC123","state":"busy"},
        {"id":"s-other","address":"GHI789","state":"busy"},
        {"id":"s-void","address":"VOID01","state":"idle"}]}}"#;
    let mut sent: Vec<(String, String)> = Vec::new();
    let hour = hear(&place.ears(), cells, &mut |to, text| {
        sent.push((to.into(), text.into()));
        true
    })
    .expect("a run");
    (hour, sent)
}

/// A day of his, with a routes file holding `more` beside its usual
/// keys, and a pain in GHI789's session.
fn a_day_routed(name: &str, more: &str) -> Place {
    let place = Place::new(name);
    routed(&place, more);
    a_day(&place);
    place.log(
        "src",
        "s-other",
        Path::new("/home/j/src"),
        &[user(
            "o1",
            "2026-11-16T19:35:00.000Z",
            "no, the page is broken",
        )],
    );
    place
}

/// The usual routes file at `place`, holding `more` beside its keys.
fn routed(place: &Place, more: &str) {
    fs::write(
        place.root.join("state/routes.json"),
        format!(
            r#"{{"from":"EAR001","fallback":"ORCH01","ledgers":"ORCH01","never":["NEVER1"],
                {more}}}"#
        ),
    )
    .expect("routes written");
}

#[test]
fn a_later_run_sends_only_what_is_new() {
    let place = Place::new("later");
    place.routes();
    let live = a_day(&place);
    let mut count = 0;
    hear(&place.ears(), CELLS, &mut |_, _| {
        count += 1;
        true
    })
    .expect("a run");
    assert_eq!(count, 2, "the live cell's finding and the void's");
    let mut sent: Vec<(String, String)> = Vec::new();
    hear(&place.ears(), CELLS, &mut |to, text| {
        sent.push((to.into(), text.into()));
        true
    })
    .expect("a run");
    assert!(sent.is_empty(), "nothing new, nothing sent: {sent:?}");
    let mut file = fs::OpenOptions::new()
        .append(true)
        .open(&live)
        .expect("the log");
    writeln!(
        file,
        "{}",
        user("e5", "2026-11-16T19:58:00.000Z", "hold up, not that")
    )
    .expect("a line");
    hear(&place.ears(), CELLS, &mut |to, text| {
        sent.push((to.into(), text.into()));
        true
    })
    .expect("a run");
    assert!(
        sent.len() == 1 && sent[0].0 == "ABC123" && sent[0].1.contains("hold up"),
        "the new pain wasn't the one thing sent, to its owner: {sent:?}"
    );
    assert_eq!(place.heard().len(), 5);
}

#[test]
fn a_pain_that_did_not_go_is_sent_on_the_next_run() {
    let place = Place::new("failed");
    place.routes();
    a_day(&place);
    let hour = hear(&place.ears(), CELLS, &mut |_, _| false).expect("a run");
    assert_eq!(hour.routed, 0);
    assert_eq!(hour.open, 2, "the void's pain is open to no cell");
    let mut to: Vec<String> = Vec::new();
    hear(&place.ears(), CELLS, &mut |t, _| {
        to.push(t.into());
        true
    })
    .expect("a run");
    assert_eq!(to.iter().filter(|t| *t == "ABC123").count(), 1, "{to:?}");
}

#[test]
fn with_no_routes_nothing_is_sent_and_every_pain_waits() {
    let place = Place::new("unrouted");
    a_day(&place);
    let hour = hear(&place.ears(), CELLS, &mut |to, _| panic!("sent to {to}")).expect("a run");
    assert_eq!(hour.heard, 4);
    assert_eq!(hour.routed, 0);
    assert_eq!(hour.open, 2, "the void's pain is open to no cell");
}

#[test]
fn a_pain_hours_old_when_first_heard_goes_to_the_ledgers_keeper_alone() {
    let place = Place::new("stale");
    place.routes();
    place.log(
        "src",
        "s-live",
        Path::new("/home/j/src"),
        &[
            user("old", "2026-11-16T15:00:00.000Z", "status update please"),
            user("new", "2026-11-16T19:50:00.000Z", "no, that's broken"),
        ],
    );
    let mut sent: Vec<(String, String)> = Vec::new();
    hear(&place.ears(), CELLS, &mut |to, text| {
        sent.push((to.into(), text.into()));
        true
    })
    .expect("a run");
    let live = &sent.iter().find(|(to, _)| to == "ABC123").expect("sent").1;
    assert!(
        live.contains("broken") && !live.contains("status"),
        "{live}"
    );
    let notes: Vec<&str> = sent
        .iter()
        .filter(|(to, _)| to == "ORCH01")
        .map(|(_, text)| text.as_str())
        .collect();
    assert!(
        notes.len() == 1
            && notes[0].starts_with("1 pain heard from Joel that no owner has; yours to steer")
            && notes[0].contains("status update please")
            && !notes[0].contains("broken"),
        "the keeper wasn't asked to steer the old pain alone, with none its owner was sent: \
         {notes:?}"
    );
    assert!(
        place.heard().iter().all(|h| h.routed_at.is_some()),
        "the old one went to the keeper: {:?}",
        place.heard()
    );
}

#[test]
fn a_short_reply_said_twice_is_no_pain() {
    let place = Place::new("short");
    place.log(
        "src",
        "s-live",
        Path::new("/home/j/src"),
        &[
            user("a", "2026-11-16T19:10:00.000Z", "i sent the message"),
            user("b", "2026-11-16T19:20:00.000Z", "sent the messages"),
        ],
    );
    let hour = hear(&place.ears(), CELLS, &mut |_, _| true).expect("a run");
    assert_eq!(hour.heard, 0, "{:?}", place.heard());
}

#[test]
fn a_finding_names_five_pains_the_most_hit_first() {
    let place = Place::new("five");
    place.routes();
    let pains = [
        "no, the bar is broken",
        "the launcher is stuck on its first row",
        "no, wrong colour for the notices",
        "why did the kitty drawer close by itself",
        "the map keeps losing my place when it redraws",
        "no, the clock shows yesterday",
    ];
    let said: Vec<String> = pains
        .iter()
        .enumerate()
        .map(|(n, words)| {
            let at = format!("2026-11-16T19:{:02}:00.000Z", 10 + n * 5);
            user(&format!("e{n}"), &at, words)
        })
        .chain([user(
            "e9",
            "2026-11-16T19:59:00.000Z",
            "the launcher is stuck on its first row again",
        )])
        .collect();
    place.log("src", "s-live", Path::new("/home/j/src"), &said);
    let mut sent: Vec<(String, String)> = Vec::new();
    hear(&place.ears(), CELLS, &mut |to, text| {
        sent.push((to.into(), text.into()));
        true
    })
    .expect("a run");
    let finding = &sent.iter().find(|(to, _)| to == "ABC123").expect("sent").1;
    assert!(
        finding.contains("\n5. ") && !finding.contains("\n6. "),
        "{finding}"
    );
    assert!(
        finding.find("stuck").unwrap_or(usize::MAX) < finding.find("the bar").unwrap_or(0),
        "the one said twice leads: {finding}"
    );
    let routed = place
        .heard()
        .iter()
        .filter(|h| h.routed_at.is_some())
        .count();
    assert_eq!(
        routed, 5,
        "those past the fifth, not named, wait for the next run"
    );
}

#[test]
fn a_session_this_realm_does_not_know_is_never_sent_however_old() {
    let place = Place::new("unknown");
    place.routes();
    let said = [user("a", "2026-11-16T15:00:00.000Z", "no, that's broken")];
    place.log("src", "s-other", Path::new("/home/j/src"), &said);
    let hour = hear(&place.ears(), CELLS, &mut |to, text| {
        panic!("another realm's words went to {to}: {text}")
    })
    .expect("a run");
    assert_eq!(hour.open, 1, "it waits, counted open");
}

#[test]
fn a_pain_the_keeper_carries_later_is_closed() {
    let place = Place::new("closed");
    place.routes();
    let words = "no, the drawer forgets its place";
    let said = [user("a", "2026-11-16T19:50:00.000Z", words)];
    place.log("src", "s-live", Path::new("/home/j/src"), &said);
    let hour = hear(&place.ears(), CELLS, &mut |_, _| true).expect("a run");
    assert_eq!(hour.open, 1, "{hour:?}");
    place.carrying(words);
    let hour = hear(&place.ears(), CELLS, &mut |_, _| true).expect("a second run");
    assert_eq!(hour.open, 0, "carried since: {hour:?}");
}

/// The asks list, which no one has written since 29 November, held open
/// lines alike to things he says still, and a pain one carried went to
/// no cell.
#[test]
fn a_line_of_the_asks_list_carries_no_pain() {
    let place = Place::new("asks-unread");
    place.routes();
    let words = "no, the drawer forgets its place";
    let line = json!({"at": "x", "words": words, "owner": "Y"}).to_string();
    fs::write(place.root.join("asks.jsonl"), line).expect("an asks list");
    let said = [user("a", "2026-11-16T19:50:00.000Z", words)];
    place.log("src", "s-live", Path::new("/home/j/src"), &said);
    let mut sent: Vec<(String, String)> = Vec::new();
    let hour = hear(&place.ears(), CELLS, &mut |to, text| {
        sent.push((to.into(), text.into()));
        true
    })
    .expect("a run");
    assert!(
        sent.iter()
            .any(|(to, text)| to == "ABC123" && text.contains("drawer")),
        "a pain an asks line quotes wasn't sent to its own cell: {sent:?}"
    );
    assert!(
        hour.open == 1 && place.heard().iter().all(|h| !h.carried),
        "a line of the asks list carried a pain: {hour:?}"
    );
}

/// A place named `name` where one pain was heard and sent, its misses
/// ledger, and the line its miss was written as, for its owner's word.
fn a_pain_sent(name: &str) -> (Place, PathBuf, Value) {
    let place = Place::new(name);
    place.routes();
    let said = [user(
        "a",
        "2026-11-16T19:50:00.000Z",
        "no, the drawer forgets its place",
    )];
    place.log("src", "s-live", Path::new("/home/j/src"), &said);
    let hour = hear(&place.ears(), CELLS, &mut |_, _| true).expect("a run");
    assert_eq!(hour.open, 1, "heard and sent: {hour:?}");
    let misses = place.root.join("misses.jsonl");
    let written = fs::read_to_string(&misses).expect("its miss written");
    let line = serde_json::from_str(written.trim()).expect("one line");
    (place, misses, line)
}

/// On 1 December a miss of a cell then going by 8VBQXO stayed with
/// IHHRPH, the address it went by when his words were heard.
#[test]
fn a_run_moves_a_miss_to_the_address_its_cell_has_now() {
    let (place, misses, _) = a_pain_sent("renamed-run");
    let moved = r#"{"Ok":{"Sessions":[
        {"id":"s-live","address":"DEF456","state":"busy",
         "presence":{"addresses":["DEF456","ABC123"]}},
        {"id":"s-void","address":"VOID01","state":"idle"}]}}"#;
    let hour = hear(&place.ears(), moved, &mut |_, _| true).expect("a second run");
    let written = fs::read_to_string(&misses).expect("its miss");
    let line: Value = serde_json::from_str(written.trim()).expect("one line");
    assert_eq!(
        (&line["owner"], &line["owned_before"]),
        (&json!("DEF456"), &json!(["ABC123"])),
        "a run left a miss with the address its cell went by: {written}"
    );
    assert_eq!(
        hour.sent_to.keys().map(String::as_str).collect::<Vec<_>>(),
        ["DEF456"],
        "the hour named the cell its pain went to by an address it has no longer: {hour:?}"
    );
}

#[test]
fn a_run_leaves_a_miss_with_an_address_a_session_with_no_id_has() {
    let (place, misses, _) = a_pain_sent("renamed-idless");
    let shared = r#"{"Ok":{"Sessions":[
        {"id":"s-live","address":"DEF456","state":"busy",
         "presence":{"addresses":["DEF456","ABC123"]}},
        {"address":"ABC123","state":"idle"},
        {"id":"s-void","address":"VOID01","state":"idle"}]}}"#;
    hear(&place.ears(), shared, &mut |_, _| true).expect("a second run");
    let written = fs::read_to_string(&misses).expect("its miss");
    let line: Value = serde_json::from_str(written.trim()).expect("one line");
    assert_eq!(
        (&line["owner"], &line["owned_before"]),
        (&json!("ABC123"), &Value::Null),
        "a run moved a miss off an address a session with no id still has: {written}"
    );
}

/// On 26 November an owner said a pain heard at 10:35 was casual words,
/// not a hurt, and nothing could close it but its aging out.
#[test]
fn a_pain_its_owner_says_was_none_closes_with_why() {
    let (place, misses, mut line) = a_pain_sent("said-none");
    line["none"] = json!("");
    line["none_at_ms"] = json!(AT);
    fs::write(&misses, line.to_string() + "\n").expect("said none without why");
    let hour = hear(&place.ears(), CELLS, &mut |_, _| true).expect("a second run");
    assert_eq!(hour.open, 1, "none with no why closes nothing: {hour:?}");
    // Said three days on, so only the moment its owner's word was read
    // counts it closed today.
    let mut later = place.ears();
    later.at = AT + 3 * DAY_MS;
    line["none"] = json!("he was describing, not hurt");
    fs::write(&misses, line.to_string() + "\n").expect("said none");
    let hour = hear(&later, CELLS, &mut |_, _| true).expect("a third run");
    assert_eq!(
        (hour.open, hour.closed),
        (0, 1),
        "its owner's word closed it: {hour:?}"
    );
    let kept = place.heard();
    assert_eq!(
        (kept[0].none.as_deref(), kept[0].closed_at),
        (Some("he was describing, not hurt"), Some(later.at)),
        "why it was none, or when it was read, wasn't kept with it"
    );
    assert_eq!(
        kept[0].closed_by, None,
        "no landing is said to have closed it"
    );
    // Its owner takes the none back by naming a test in its place.
    let mut tested = line.clone();
    let fields = tested.as_object_mut().expect("a line of fields");
    fields.remove("none");
    fields.remove("none_at_ms");
    tested["test"] = json!("core modules/p tests/p.rs a_case");
    fs::write(&misses, tested.to_string() + "\n").expect("a test named");
    // Three days on, a pain nobody took up and whose thread was never seen
    // counts as lost rather than open, so it stands again as lost.
    let hour = hear(&later, CELLS, &mut |_, _| true).expect("a fourth run");
    let kept = place.heard();
    assert_eq!(
        (
            hour.open,
            hour.lost,
            hour.closed,
            kept[0].none.as_deref(),
            kept[0].closed_at
        ),
        (0, 1, 0, None, None),
        "a none its owner took back left the pain closed: {hour:?}"
    );
}

/// A real hurt mended by a change of conduct has no test, so its owner
/// says how it was fixed, and that closes it as a none would; said again
/// as a none, or a fix again, it stays closed from when it first was.
#[test]
fn a_pain_its_owner_says_was_fixed_closes_with_how() {
    let (place, misses, mut line) = a_pain_sent("said-fixed");
    line["fixed"] = json!("the drawer keeps its place now");
    line["fixed_at_ms"] = json!(AT);
    fs::write(&misses, line.to_string() + "\n").expect("said fixed");
    let hour = hear(&place.ears(), CELLS, &mut |_, _| true).expect("a second run");
    let kept = place.heard();
    assert_eq!(
        (hour.open, hour.closed, kept[0].fixed.as_deref()),
        (0, 1, Some("the drawer keeps its place now")),
        "its owner's word it was fixed didn't close it with how: {hour:?}"
    );
    let closed_at = kept[0].closed_at;
    assert!(closed_at.is_some(), "closed with no time it closed");
    // Said again as a none, it stays closed from when it first was.
    let mut later = place.ears();
    later.at = AT + DAY_MS;
    let mut none = line.clone();
    let fields = none.as_object_mut().expect("a line of fields");
    fields.remove("fixed");
    fields.remove("fixed_at_ms");
    none["none"] = json!("he was describing");
    none["none_at_ms"] = json!(AT);
    fs::write(&misses, none.to_string() + "\n").expect("said none");
    hear(&later, CELLS, &mut |_, _| true).expect("a third run");
    let kept = place.heard();
    assert_eq!(
        (
            kept[0].none.as_deref(),
            kept[0].fixed.as_deref(),
            kept[0].closed_at
        ),
        (Some("he was describing"), None, closed_at),
        "a fix said again as a none reopened it, or kept the fix"
    );
    // Said fixed again, the fix replaces the none, still closed from then.
    fs::write(&misses, line.to_string() + "\n").expect("said fixed again");
    hear(&later, CELLS, &mut |_, _| true).expect("a fourth run");
    let kept = place.heard();
    assert_eq!(
        (
            kept[0].fixed.as_deref(),
            kept[0].none.as_deref(),
            kept[0].closed_at
        ),
        (Some("the drawer keeps its place now"), None, closed_at),
        "a none said again as a fix reopened it, or kept the none"
    );
    // Taken back, by naming a test, it opens again.
    let mut tested = line.clone();
    let fields = tested.as_object_mut().expect("a line of fields");
    fields.remove("fixed");
    fields.remove("fixed_at_ms");
    tested["test"] = json!("core modules/p tests/p.rs a_case");
    fs::write(&misses, tested.to_string() + "\n").expect("a test named");
    let hour = hear(&later, CELLS, &mut |_, _| true).expect("a fifth run");
    let kept = place.heard();
    assert_eq!(
        (hour.lost, kept[0].fixed.as_deref(), kept[0].closed_at),
        (1, None, None),
        "a fix its owner took back left the pain closed, or uncounted: {hour:?}"
    );
}

#[test]
fn nothing_goes_to_a_cell_the_routes_say_never_to_whatever_its_case() {
    let place = Place::new("never");
    fs::write(
        place.root.join("state/routes.json"),
        r#"{"from":"EAR001","fallback":"void01","ledgers":"ORCH01","never":["VOID01"]}"#,
    )
    .expect("routes");
    a_day(&place);
    let mut live = 0;
    let hour = hear(&place.ears(), CELLS, &mut |to, text| {
        assert!(!to.eq_ignore_ascii_case("void01"), "sent the void: {text}");
        live += usize::from(to == "ABC123");
        true
    })
    .expect("a run");
    assert_eq!(live, 1, "the live cell still hears its own");
    assert!(
        hour.troubles.iter().any(|t| t.contains("void01")),
        "a fallback never sent to says so: {hour:?}"
    );
}

#[test]
fn a_command_that_hangs_gives_nothing_and_is_stopped() {
    let started = std::time::Instant::now();
    let mut sleeping = Command::new("sleep");
    sleeping.arg("30");
    assert_eq!(
        output_within(&mut sleeping, std::time::Duration::from_millis(200)),
        None
    );
    assert!(
        started.elapsed() < std::time::Duration::from_secs(5),
        "stopped, not waited on"
    );
    let mut echo = Command::new("echo");
    echo.arg("hi");
    assert_eq!(
        output_within(&mut echo, std::time::Duration::from_secs(5)).as_deref(),
        Some("hi\n")
    );
}

/// read's state of one session's turns: one begun at `enter` whose first
/// call waited `wait_ms` for pi.
fn timed(place: &Place, session: &str, enter: i64, wait_ms: i64) {
    let turns = json!([{"offset": 0, "enter": enter, "delivered": enter,
        "calls": [{"start": enter + wait_ms, "ms": 4000, "stop": "done"}],
        "again": false, "correction": false, "status": false}]);
    let name = format!("2026-11-16T10-00-00-000Z_{session}.jsonl");
    let kept = json!({"reader": "r", "logs": {name: {"end": 0, "open": false, "turns": turns}}});
    fs::write(place.root.join("state/pi-logs.json"), kept.to_string()).expect("written");
}

#[test]
fn a_turn_that_stalled_him_goes_to_its_cell_though_he_said_nothing() {
    let place = Place::new("stalled");
    place.routes();
    let said = [user("a", "2026-11-16T19:50:00.000Z", "make the bar green")];
    place.log("src", "s-live", Path::new("/home/j/src"), &said);
    // 19:50 UTC, and a three-minute wait for pi's first call.
    timed(&place, "s-live", 1_794_858_600_000, 180_000);
    let mut sent: Vec<(String, String)> = Vec::new();
    hear(&place.ears(), CELLS, &mut |to, text| {
        sent.push((to.into(), text.into()));
        true
    })
    .expect("a run");
    let finding = &sent.iter().find(|(to, _)| to == "ABC123").expect("sent").1;
    assert!(finding.contains("stalled"), "{finding}");
    assert!(
        finding.contains("lost him 120 s"),
        "read's own reckoning: {finding}"
    );
    assert!(
        !finding.contains("\"make the bar green\""),
        "what he said was no pain: {finding}"
    );
    assert!(
        !sent
            .iter()
            .any(|(to, text)| to == "ORCH01" && text.contains("turn of")),
        "a stall is no ask for the keeper: {sent:?}"
    );
    hear(&place.ears(), CELLS, &mut |to, text| {
        panic!("sent {to} again: {text}");
    })
    .expect("a second run");
}

#[test]
fn a_short_wait_is_no_stall() {
    let place = Place::new("short-wait");
    place.routes();
    let said = [user("a", "2026-11-16T19:50:00.000Z", "make the bar green")];
    place.log("src", "s-live", Path::new("/home/j/src"), &said);
    timed(&place, "s-live", 1_794_858_600_000, 20_000);
    hear(&place.ears(), CELLS, &mut |to, text| {
        panic!("a twenty-second wait sent {to}: {text}");
    })
    .expect("a run");
}

#[test]
fn what_he_hits_most_leads_the_hour() {
    let place = Place::new("worst");
    place.routes();
    place.log(
        "src",
        "s-live",
        Path::new("/home/j/src"),
        &[
            user(
                "a",
                "2026-11-16T19:10:00.000Z",
                "the launcher is so slow to open",
            ),
            user("b", "2026-11-16T19:20:00.000Z", "make the bar green"),
            user(
                "c",
                "2026-11-16T19:50:00.000Z",
                "why is the launcher still slow to open",
            ),
            user("d", "2026-11-16T19:55:00.000Z", "status update"),
        ],
    );
    let hour = hear(&place.ears(), CELLS, &mut |_, _| true).expect("a run");
    assert_eq!(hour.worst_hits, 2, "{hour:?}");
    assert!(
        hour.worst
            .as_deref()
            .is_some_and(|w| w.contains("slow to open")),
        "{hour:?}"
    );
}
