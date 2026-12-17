//! Waking a parked session for a message carried in from another machine.
//!
//! A parked session's process is gone, and whoever holds it starts it again
//! once something writes the wake file its marker names. On its own machine
//! the sender writes it, judging whether the message would give the peer a
//! turn (the harness's `wakeParked`). A message carried in from another
//! machine has no sender here, so it rested until something local started:
//! a question from another machine sat ten minutes in a parked peer's
//! folder on 23 Nov 2026. So a link, having written such a message, wakes each parked
//! session it gives a turn to, as its sender would have.
//!
//! Long because its tests, half of it, each set out messages and the
//! sessions parked to hear them, for every way a turn is given or kept.
//!
//! A turn is given, as the harness judges it without its classifier, by a
//! pivot that reaches the session, a question or hold sent to its own
//! address, a question to a named group it is in, or an answer to a
//! question it asked, which it waits on whatever the answer is sent as. A
//! question that answers any message it sent asks it something, so it is
//! a turn too; any other answer to what it sent is read at its next
//! start, as its own machine would leave it. Until 7 December 2026 any
//! answer to any message it sent woke it, a start its own machine would
//! not have given. A session that leads others is woken besides for news
//! or a finding one of them puts to its address ([`led_gives_turn`]): it
//! has no next turn coming to read that at, and where no link judged
//! it an orchestrator parked on one machine slept on what its sessions
//! on another landed (7 December 2026).
//! Only this account's own markers are read, and only a wake file
//! in a folder of this account's that no other may write is written: where
//! the markers are another account's, as on a worker machine whose
//! sessions run as their own account, a marker could name any file of this
//! one's to be written over.
//!
//! A worker machine's sessions run as an account of their own, so a
//! message carried from one wakes less ([`worker_gives_turn`]): only a
//! question or hold to a session's own address, an answer as above to
//! one it sent, or word from a session it leads, never a group's
//! question nor a pivot but as such an answer, so one session
//! there can't wake every parked session of a group here; and a worker's link
//! wakes at most [`WORKER_WAKES`] a minute, the rest reading theirs at
//! their next start. A session that runs is woken by nothing here: it
//! reads a worker's question to a group it is in from its own watch, as
//! any session's, and whether that starts its turn is its harness's to
//! judge.

use std::io;
use std::path::{Path, PathBuf};
use std::time::UNIX_EPOCH;

use serde_json::{Value, json};

use crate::store::Presence;
use crate::store::folder::Folder;

/// The group every peer hears.
const ALL: &str = "#all";

/// The most sessions a worker machine's link wakes in a minute.
pub const WORKER_WAKES: usize = 6;

/// A parked session, as its marker says.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Parked {
    /// The session's id.
    pub session: String,
    /// The addresses it answers to.
    pub addresses: Vec<String>,
    /// The file that wakes it, once written.
    pub wake: PathBuf,
}

/// Every session parked on this machine as the markers in `park` say,
/// each made this boot ([`marker`]), since a marker from before the
/// machine started names a holder that is gone. Only a marker this
/// account wrote, in a folder no other account may write, is read.
#[must_use]
pub fn parked(park: &Path, booted: Option<i64>) -> Vec<Parked> {
    let Ok(folder) = Folder::open(park, &[]) else {
        return Vec::new();
    };
    if !folder.own() {
        return Vec::new();
    }
    let boot = crate::store::folders::boot_id();
    let names = folder.names().unwrap_or_default();
    names
        .into_iter()
        // The harness names markers in lower case, so a name ending
        // otherwise is no marker.
        .filter(|(name, _)| name.strip_suffix(".json").is_some() && !name.starts_with('.'))
        .filter_map(|(name, _)| marker(&folder, &name, booted, boot.as_deref()))
        .collect()
}

/// The marker `name` in `folder`, if it is this account's, made this
/// boot, and says what a marker says. One that names its boot is held
/// to `boot`, this boot's id, alone, as its harness holds it: the
/// boot's time is the wall clock less the time since boot, which a
/// clock stepped forward puts after a live park's file. One that
/// names none, or any while `boot` isn't known, is this boot's where
/// written since `booted` (milliseconds since the epoch), if known.
fn marker(folder: &Folder, name: &str, booted: Option<i64>, boot: Option<&str>) -> Option<Parked> {
    use std::os::unix::fs::MetadataExt;
    let file = folder.file(name).ok()??;
    let found = file.metadata().ok()?;
    if found.uid() != rustix::process::geteuid().as_raw() {
        return None;
    }
    let written = found
        .modified()
        .ok()?
        .duration_since(UNIX_EPOCH)
        .ok()
        .and_then(|since| i64::try_from(since.as_millis()).ok())?;
    let said: Value = serde_json::from_slice(&folder.read(name).ok()??).ok()?;
    let named = said.get("boot").and_then(Value::as_str);
    let this_boot = match (named.filter(|named| !named.is_empty()), boot) {
        (Some(named), Some(boot)) => named == boot,
        _ => booted.is_none_or(|booted| written >= booted),
    };
    if !this_boot {
        return None;
    }
    let session = said.get("session")?.as_str()?.to_owned();
    let addresses = said
        .get("addresses")?
        .as_array()?
        .iter()
        .filter_map(Value::as_str)
        .map(str::to_owned)
        .collect();
    let wake = PathBuf::from(said.get("wake")?.as_str()?);
    (wake.is_absolute() && name.strip_suffix(".json") == Some(session.as_str())).then_some(Parked {
        session,
        addresses,
        wake,
    })
}

/// Whether `message` would give `parked`, a member of `groups`, a turn were
/// it there: a pivot reaching it, a question or hold to its own address, a
/// question to a named group it is in, an answer to a question it asked
/// or a question answering any message it sent, as `earlier` says of the
/// message answered. Never one it sent itself.
#[must_use]
pub fn gives_turn(
    message: &Value,
    parked: &Parked,
    groups: &[String],
    earlier: impl Fn(&str) -> Option<Value>,
) -> bool {
    let its = |address: &str| {
        parked
            .addresses
            .iter()
            .any(|own| own.eq_ignore_ascii_case(address))
    };
    if message.get("from").and_then(Value::as_str).is_some_and(its) {
        return false;
    }
    let to: Vec<&str> = message
        .get("to")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
        .collect();
    let home = |group: &str| group.strip_prefix('@').is_some_and(its);
    let member = |group: &str| {
        groups
            .iter()
            .any(|own| own == group || own.starts_with(&format!("{group}/")))
    };
    let reaches = to
        .iter()
        .any(|group| *group == ALL || home(group) || member(group));
    if !reaches {
        return false;
    }
    // The message of its own that this one answers, where it does.
    let answered = message
        .get("re")
        .and_then(Value::as_str)
        .and_then(earlier)
        .filter(|answered| {
            answered
                .get("from")
                .and_then(Value::as_str)
                .is_some_and(its)
        });
    let asked = answered
        .as_ref()
        .is_some_and(|answered| answered.get("intent").and_then(Value::as_str) == Some("question"));
    match message.get("intent").and_then(Value::as_str) {
        Some("pivot") => true,
        Some("hold") if to.iter().any(|group| home(group)) => true,
        Some("question")
            if answered.is_some()
                || to.iter().any(|group| {
                    home(group) || (group.starts_with('#') && *group != ALL && member(group))
                }) =>
        {
            true
        }
        // It waits on an answer to its question, whatever that is
        // sent as; any other answer is read at its next start.
        _ => asked,
    }
}

/// Whether `message`, carried from a worker machine, gives `parked` a turn:
/// as [`gives_turn`] judges, and only as a question or hold to its own
/// address or an answer to one it sent that [`gives_turn`] takes as a
/// turn, never a question to a group nor a pivot as such: a pivot is
/// an answer as any other is, a turn only where what it answers is a
/// question the session asked.
#[must_use]
pub fn worker_gives_turn(
    message: &Value,
    parked: &Parked,
    groups: &[String],
    earlier: impl Fn(&str) -> Option<Value>,
) -> bool {
    let its = |address: &str| {
        parked
            .addresses
            .iter()
            .any(|own| own.eq_ignore_ascii_case(address))
    };
    let to_it = message
        .get("to")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
        .any(|group| group.strip_prefix('@').is_some_and(its));
    let asks = matches!(
        message.get("intent").and_then(Value::as_str),
        Some("question" | "hold")
    ) && to_it;
    // The message of its own that this one answers, where it does.
    let answered = || {
        message
            .get("re")
            .and_then(Value::as_str)
            .and_then(&earlier)
            .filter(|answered| {
                answered
                    .get("from")
                    .and_then(Value::as_str)
                    .is_some_and(its)
            })
    };
    let wanted = if message.get("intent").and_then(Value::as_str) == Some("pivot") {
        answered().is_some_and(|answered| {
            answered.get("intent").and_then(Value::as_str) == Some("question")
        })
    } else {
        asks || answered().is_some()
    };
    wanted && gives_turn(message, parked, groups, &earlier)
}

/// How long news is news: its harness reads an fyi older than this as
/// moved on, and starts no turn for it.
const NEWS_FOR: jiff::SignedDuration = jiff::SignedDuration::from_hours(1);

/// The address the session that sent `message` says leads it
/// (`orchestratedBy`), as the presence among `presences` that answers
/// to the sender's address says, where one is held here and says one.
#[must_use]
pub fn leader_of(message: &Value, presences: &[Presence]) -> Option<String> {
    let from = message.get("from")?.as_str()?;
    let sender = presences.iter().find(|presence| {
        (presence.body.get("addresses").and_then(Value::as_array))
            .is_some_and(|addresses| addresses.iter().any(|one| one.as_str() == Some(from)))
    })?;
    (sender.body.get("orchestratedBy")?.as_str()).map(str::to_owned)
}

/// Whether `message` gives `parked` a turn as word from a session it
/// leads: news or a finding put to its own address by a session whose
/// presence says `leader` leads it ([`leader_of`]), where `parked`
/// answers to that address. A parked session that leads others has no
/// next turn coming to read what they land at, so its harness wakes it
/// for any such line, and this is that judgement for one carried in.
/// News sent more than [`NEWS_FOR`] before `now` wakes nothing, as
/// there; a finding keeps. Who leads a session is that session's own
/// word, so from a worker machine it buys what a question put to the
/// same address does, a wake counted with the rest, and no more.
#[must_use]
pub fn led_gives_turn(
    message: &Value,
    parked: &Parked,
    leader: Option<&str>,
    now: jiff::Timestamp,
) -> bool {
    let its = |address: &str| {
        parked
            .addresses
            .iter()
            .any(|own| own.eq_ignore_ascii_case(address))
    };
    if !leader.is_some_and(its) || message.get("from").and_then(Value::as_str).is_some_and(its) {
        return false;
    }
    let put = message
        .get("to")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
        .any(|group| group.strip_prefix('@').is_some_and(its));
    if !put {
        return false;
    }
    match message.get("intent").and_then(Value::as_str) {
        Some("finding") => true,
        Some("fyi") => {
            let sent = message.get("at").and_then(Value::as_str);
            let sent = sent.and_then(|at| at.parse::<jiff::Timestamp>().ok());
            // A time that can't be read is no time past, as there.
            sent.is_none_or(|sent| now.duration_since(sent) <= NEWS_FOR)
        }
        _ => false,
    }
}

/// The folder `parked`'s wake file is written in, opened, and the
/// file's name there. Refused where it names no folder, or one that
/// isn't this account's alone.
fn wakes_in(parked: &Parked) -> io::Result<(Folder, &str)> {
    let (Some(folder), Some(name)) = (
        parked.wake.parent(),
        parked.wake.file_name().and_then(|name| name.to_str()),
    ) else {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "a wake file names no folder",
        ));
    };
    let folder = Folder::open(folder, &[])?;
    if !folder.own() {
        return Err(io::Error::new(
            io::ErrorKind::PermissionDenied,
            "a wake file's folder another account may write",
        ));
    }
    Ok((folder, name))
}

/// Whether [`wake`] would take `parked`'s wake file as one to write,
/// as far as is known before it is tried: it names a folder that is
/// this account's alone. The write itself may still fail.
#[must_use]
pub fn may_wake(parked: &Parked) -> bool {
    wakes_in(parked).is_ok()
}

/// Wakes `parked` for the message `id`, writing its wake file whole as the
/// harness does, `at` milliseconds since the epoch. Refused where the
/// file's folder isn't this account's alone.
pub fn wake(parked: &Parked, id: &str, at: i64) -> io::Result<()> {
    let (folder, name) = wakes_in(parked)?;
    let at = jiff::Timestamp::from_millisecond(at).unwrap_or(jiff::Timestamp::UNIX_EPOCH);
    let said = json!({"session": parked.session, "messageId": id, "at": at.to_string()});
    folder.write_whole(name, format!("{said}\n").as_bytes())
}

/// Wakes every session parked under `park` since `booted` that `message`,
/// `id`, gives a turn ([`gives_turn`]), each one's groups read from its
/// presence among `presences`, or as word from a session it leads
/// ([`led_gives_turn`]), the sender's leader read from its presence
/// there; answers the sessions woken and how many it left. From a worker
/// machine, `worker` says how many more it may wake, and only those
/// [`worker_gives_turn`] or [`led_gives_turn`] says are woken. One that
/// isn't woken reads the message at its next start all the same.
pub fn wake_for(
    park: &Path,
    booted: Option<i64>,
    id: &str,
    message: &Value,
    presences: &[Presence],
    earlier: impl Fn(&str) -> Option<Value>,
    worker: Option<usize>,
) -> (Vec<String>, usize) {
    // Most messages are news of a session none here leads, which gives
    // no turn, so no marker is read.
    let intent = message.get("intent").and_then(Value::as_str);
    let leader = matches!(intent, Some("fyi" | "finding"))
        .then(|| leader_of(message, presences))
        .flatten();
    let shaped = matches!(intent, Some("pivot" | "question" | "hold"));
    if !shaped && message.get("re").is_none() && leader.is_none() {
        return (Vec::new(), 0);
    }
    let now = jiff::Timestamp::now();
    let (mut woken, mut left) = (Vec::new(), 0);
    for one in parked(park, booted) {
        let groups: Vec<String> = presences
            .iter()
            .find(|presence| presence.elsewhere.is_none() && presence.session == one.session)
            .and_then(|presence| presence.body.get("groups")?.as_array().cloned())
            .into_iter()
            .flatten()
            .filter_map(|group| group.as_str().map(str::to_owned))
            .collect();
        let given = match worker {
            None => gives_turn(message, &one, &groups, &earlier),
            Some(_) => worker_gives_turn(message, &one, &groups, &earlier),
        };
        if !given && !led_gives_turn(message, &one, leader.as_deref(), now) {
            continue;
        }
        if worker.is_some_and(|most| woken.len() >= most) {
            left += 1;
            continue;
        }
        match wake(&one, id, jiff::Timestamp::now().as_millisecond()) {
            Ok(()) => woken.push(one.session),
            Err(error) => said!("couldn't wake {} for {id}: {error}", one.session),
        }
    }
    (woken, left)
}

#[cfg(test)]
mod tests {
    mod boots;
    use std::fs;
    use std::os::unix::fs::PermissionsExt;

    use super::*;

    /// A parked session `session`, answering to `address`, waking by a
    /// file in `wakes`, as the harness parks it under `park`.
    fn park_one(park: &Path, wakes: &Path, session: &str, address: &str) -> PathBuf {
        fs::create_dir_all(park).expect("the parked folder");
        fs::create_dir_all(wakes).expect("the wakes' folder");
        let wake = wakes.join(format!("{session}.wake"));
        fs::write(
            park.join(format!("{session}.json")),
            json!({"session": session, "addresses": [address], "wake": wake}).to_string(),
        )
        .expect("a marker");
        wake
    }

    fn turn(message: &Value, groups: &[&str], earlier: Option<&Value>) -> bool {
        let parked = Parked {
            session: "s1".to_owned(),
            addresses: vec!["SAK9FZ".to_owned()],
            wake: PathBuf::from("/nowhere/s1.wake"),
        };
        let groups: Vec<String> = groups.iter().map(|group| (*group).to_owned()).collect();
        gives_turn(message, &parked, &groups, |_| earlier.cloned())
    }

    #[test]
    fn a_question_hold_or_pivot_to_it_or_an_answer_to_it_gives_a_turn() {
        let to_it = |intent: &str| json!({"from": "WCJQSG", "to": ["@SAK9FZ"], "intent": intent});
        assert!(
            turn(&to_it("question"), &[], None),
            "a question to its address"
        );
        assert!(turn(&to_it("hold"), &[], None), "a hold to its address");
        assert!(turn(&to_it("pivot"), &[], None), "a pivot to its address");
        assert!(
            turn(
                &json!({"from": "WCJQSG", "to": ["#quest/wcjqsg"], "intent": "pivot"}),
                &["#quest/wcjqsg/kp0l6a"],
                None
            ),
            "a pivot to a group above one it is in"
        );
        assert!(
            turn(
                &json!({"from": "WCJQSG", "to": ["#harness"], "intent": "question"}),
                &["#harness"],
                None
            ),
            "a question to a named group it is in"
        );
        assert!(
            turn(
                &json!({"from": "WCJQSG", "to": ["@sak9fz"], "intent": "fyi", "re": "m1"}),
                &[],
                Some(&json!({"from": "SAK9FZ", "intent": "question"}))
            ),
            "an answer to a question it asked, its address in any case"
        );
    }

    #[test]
    fn news_its_own_words_and_what_never_reaches_it_wake_nothing() {
        assert!(
            !turn(
                &json!({"from": "WCJQSG", "to": ["@SAK9FZ"], "intent": "fyi"}),
                &[],
                None
            ),
            "news waits for its next start"
        );
        assert!(
            !turn(
                &json!({"from": "SAK9FZ", "to": ["@SAK9FZ"], "intent": "question"}),
                &[],
                None
            ),
            "nor its own question"
        );
        assert!(
            !turn(
                &json!({"from": "WCJQSG", "to": ["@OSPREY"], "intent": "question"}),
                &[],
                None
            ),
            "nor one to another"
        );
        assert!(
            !turn(
                &json!({"from": "WCJQSG", "to": ["#harness"], "intent": "hold"}),
                &["#harness"],
                None
            ),
            "nor a hold to a group, which parks peers rather than giving them a turn"
        );
        assert!(
            !turn(
                &json!({"from": "WCJQSG", "to": ["@SAK9FZ"], "intent": "fyi", "re": "m1"}),
                &[],
                Some(&json!({"from": "OSPREY"}))
            ),
            "nor an answer to another's"
        );
    }

    // A link woke a parked session for any message answering one it
    // had sent. Its harness starts it for an answer only where what is
    // answered is a question it asked, or the answer is itself a
    // question: any other answer waits for its next start.
    #[test]
    fn an_answer_gives_a_turn_only_to_a_question_it_asked_or_as_a_question() {
        let answer =
            |intent: &str| json!({"from": "WCJQSG", "to": ["#all"], "intent": intent, "re": "m1"});
        let sent = |intent: &str| json!({"from": "SAK9FZ", "intent": intent});
        for with in ["fyi", "finding", "hold", "question"] {
            assert!(
                turn(&answer(with), &[], Some(&sent("question"))),
                "a {with} answering a question it asked: it waits on that"
            );
        }
        for to in ["fyi", "finding", "hold", "pivot"] {
            assert!(
                turn(&answer("question"), &[], Some(&sent(to))),
                "a question answering a {to} it sent asks it something"
            );
            for with in ["fyi", "finding", "hold"] {
                assert!(
                    !turn(&answer(with), &[], Some(&sent(to))),
                    "a {with} answering a {to} it sent waits for its next start"
                );
            }
        }
        assert!(
            !turn(&answer("fyi"), &[], Some(&json!({"from": "SAK9FZ"}))),
            "nor one answering a message of its own that says no intent"
        );
        let anothers = json!({"from": "OSPREY", "intent": "question"});
        for with in ["fyi", "question"] {
            assert!(
                !turn(&answer(with), &[], Some(&anothers)),
                "nor a {with} answering a question another asked"
            );
        }
    }

    // The same from a worker machine, which wakes for less still.
    #[test]
    fn a_worker_wakes_a_session_for_an_answer_only_to_a_question_it_asked() {
        let parked = Parked {
            session: "s1".to_owned(),
            addresses: vec!["SAK9FZ".to_owned()],
            wake: PathBuf::from("/nowhere/s1.wake"),
        };
        let groups = ["#harness".to_owned()];
        let answer = json!({"from": "KESTREL", "to": ["#harness"], "intent": "fyi", "re": "m1"});
        let worker = |sent: &str| {
            let sent = json!({"from": "SAK9FZ", "intent": sent});
            worker_gives_turn(&answer, &parked, &groups, |_| Some(sent.clone()))
        };
        assert!(worker("question"), "news answering a question it asked");
        assert!(!worker("fyi"), "never news answering news it sent");
        assert!(!worker("hold"), "nor news answering a hold it sent");
    }

    // A room's seat can say no pivot, and the words here said a worker
    // wakes by none; yet one answering any line the session had sent
    // was let through as an answer and then given a turn as a pivot
    // (our council 000123, 7 December 2026). It is an answer as any
    // other is: a turn only where what it answers is a question the
    // session asked.
    #[test]
    fn a_worker_wakes_a_session_by_a_pivot_only_as_an_answer_to_its_question() {
        let parked = Parked {
            session: "s1".to_owned(),
            addresses: vec!["SAK9FZ".to_owned()],
            wake: PathBuf::from("/nowhere/s1.wake"),
        };
        let pivot = json!({"from": "KESTREL", "to": ["@SAK9FZ"], "intent": "pivot", "re": "m1"});
        let worker = |sent: &str| {
            let sent = json!({"from": "SAK9FZ", "intent": sent});
            worker_gives_turn(&pivot, &parked, &[], |_| Some(sent.clone()))
        };
        assert!(!worker("fyi"), "never a pivot answering news it sent");
        assert!(!worker("hold"), "nor one answering a hold it sent");
        assert!(worker("question"), "an answer to a question it asked");
    }

    /// The presence of the session answering to `address` on skiff,
    /// saying `leader` leads it where one does.
    fn presence_of(address: &str, leader: Option<&str>) -> Presence {
        let session = format!("s-{address}");
        let mut body = json!({"session": session, "addresses": [address]});
        if let Some(leader) = leader {
            body["orchestratedBy"] = json!(leader);
        }
        Presence {
            session,
            body: std::sync::Arc::new(body),
            elsewhere: Some("skiff".to_owned()),
            lives: true,
            unreachable_since: None,
        }
    }

    // KP0L6A, 7 December 2026 (68ecf181): a parked session that leads
    // others has no next turn coming to read their news at, so its
    // harness wakes it for news or a finding a session it leads puts
    // to its address. A link that carried such a line in woke it only
    // where the line answered one it had sent, and since that day only
    // where it answered a question: an orchestrator parked on one
    // machine slept on what its sessions on another landed.
    #[test]
    fn a_parked_session_is_woken_for_news_a_session_it_leads_puts_to_it() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let (park, wakes) = (dir.path().join("park"), dir.path().join("held"));
        let wake = park_one(&park, &wakes, "s1", "SAK9FZ");
        let presences = [
            presence_of("TERN01", Some("SAK9FZ")),
            presence_of("WREN01", Some("OSPREY")),
            presence_of("GULL01", None),
        ];
        let now = jiff::Timestamp::now();
        let line = |from: &str, to: &str, intent: &str, at: jiff::Timestamp| json!({"id": "m2", "from": from, "to": [to], "intent": intent, "at": at.to_string()});
        let woken = |message: &Value, worker: Option<usize>| {
            let (woken, left) = wake_for(&park, None, "m2", message, &presences, |_| None, worker);
            assert_eq!(left, 0, "none is left for want of a wake: {message}");
            let written = wake.exists();
            if written {
                fs::remove_file(&wake).expect("the wake is taken away");
            }
            assert_eq!(written, woken == ["s1"], "its file says what was woken");
            written
        };
        let old = now - jiff::SignedDuration::from_mins(61);
        for worker in [None, Some(WORKER_WAKES)] {
            for intent in ["fyi", "finding"] {
                assert!(
                    woken(&line("TERN01", "@SAK9FZ", intent, now), worker),
                    "a {intent} a session it leads puts to it, from a worker's link or not"
                );
                assert!(
                    !woken(&line("WREN01", "@SAK9FZ", intent, now), worker),
                    "never a {intent} of a session another leads"
                );
                assert!(
                    !woken(&line("GULL01", "@SAK9FZ", intent, now), worker),
                    "nor of one that says none leads it"
                );
                assert!(
                    !woken(&line("HERON1", "@SAK9FZ", intent, now), worker),
                    "nor of one whose presence isn't held here"
                );
                assert!(
                    !woken(&line("TERN01", "#all", intent, now), worker),
                    "nor a {intent} it wasn't put to by its address"
                );
            }
            assert!(
                !woken(&line("TERN01", "@SAK9FZ", "fyi", old), worker),
                "news past its hour has moved on, as its harness reads it"
            );
            assert!(
                woken(&line("TERN01", "@SAK9FZ", "finding", old), worker),
                "a finding keeps"
            );
        }
    }

    // A presence may say who leads its session, as a harness that
    // names one writes it. A link reads no such word: news or a
    // finding put to a parked session's address wakes it for nobody's
    // saying it leads them, and a question put there wakes it as any
    // sender's does.
    #[test]
    fn news_put_to_a_parked_session_wakes_it_for_no_word_of_who_leads() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let (park, wakes) = (dir.path().join("park"), dir.path().join("held"));
        let wake = park_one(&park, &wakes, "s1", "SAK9FZ");
        let presences = [presence_of("TERN01", Some("SAK9FZ"))];
        let now = jiff::Timestamp::now().to_string();
        let line = |intent: &str| {
            let to = ["@SAK9FZ"];
            json!({"id": "m2", "from": "TERN01", "to": to, "intent": intent, "at": now})
        };
        for worker in [None, Some(WORKER_WAKES)] {
            for intent in ["fyi", "finding"] {
                let message = line(intent);
                let (woken, left) =
                    wake_for(&park, None, "m2", &message, &presences, |_| None, worker);
                assert_eq!(
                    (woken, left),
                    (Vec::<String>::new(), 0),
                    "a {intent} of a session that says SAK9FZ leads it wakes nobody"
                );
                assert!(!wake.exists(), "no wake is written for a {intent}");
            }
            let message = line("question");
            let (woken, _) = wake_for(&park, None, "m2", &message, &presences, |_| None, worker);
            assert_eq!(woken, ["s1"], "a question put to its address wakes it");
            fs::remove_file(&wake).expect("the wake is taken away");
        }
    }

    #[test]
    fn a_parked_session_given_a_turn_is_woken_through_its_own_file() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let (park, wakes) = (dir.path().join("park"), dir.path().join("held"));
        let wake = park_one(&park, &wakes, "s1", "SAK9FZ");
        let other = park_one(&park, &wakes, "s2", "OSPREY");
        let message =
            json!({"id": "m2", "from": "WCJQSG", "to": ["@SAK9FZ"], "intent": "question"});

        let (woken, left) = wake_for(&park, None, "m2", &message, &[], |_| None, None);

        assert_eq!((woken, left), (vec!["s1".to_owned()], 0));
        let said: Value =
            serde_json::from_slice(&fs::read(&wake).expect("its wake written")).expect("json");
        assert_eq!(
            (said["session"].as_str(), said["messageId"].as_str()),
            (Some("s1"), Some("m2"))
        );
        assert!(!other.exists(), "the session it gives no turn sleeps on");
    }

    #[test]
    fn a_worker_wakes_a_session_only_for_its_own_and_only_so_many() {
        let worker = |message: &Value, groups: &[&str], earlier: Option<&Value>| {
            let parked = Parked {
                session: "s1".to_owned(),
                addresses: vec!["SAK9FZ".to_owned()],
                wake: PathBuf::from("/nowhere/s1.wake"),
            };
            let groups: Vec<String> = groups.iter().map(|group| (*group).to_owned()).collect();
            worker_gives_turn(message, &parked, &groups, |_| earlier.cloned())
        };
        let to_it = |intent: &str| json!({"from": "KESTREL", "to": ["@SAK9FZ"], "intent": intent});
        assert!(
            worker(&to_it("question"), &[], None),
            "a question to its address"
        );
        assert!(worker(&to_it("hold"), &[], None), "a hold to its address");
        assert!(!worker(&to_it("pivot"), &[], None), "never a pivot");
        assert!(
            !worker(
                &json!({"from": "KESTREL", "to": ["#harness"], "intent": "question"}),
                &["#harness"],
                None
            ),
            "never a question to a group it is in"
        );
        assert!(
            worker(
                &json!({"from": "KESTREL", "to": ["#harness"], "intent": "fyi", "re": "m1"}),
                &["#harness"],
                Some(&json!({"from": "SAK9FZ", "intent": "question"}))
            ),
            "an answer to a question it asked"
        );
        assert!(
            !worker(
                &json!({"from": "KESTREL", "to": ["#harness"], "intent": "fyi", "re": "m1"}),
                &["#harness"],
                Some(&json!({"from": "OSPREY"}))
            ),
            "never an answer to another's"
        );

        let dir = tempfile::tempdir().expect("a temporary folder");
        let (park, wakes) = (dir.path().join("park"), dir.path().join("held"));
        let all: Vec<PathBuf> = ["s1", "s2", "s3"]
            .into_iter()
            .map(|session| park_one(&park, &wakes, session, "SAK9FZ"))
            .collect();
        let message =
            json!({"id": "m2", "from": "KESTREL", "to": ["@SAK9FZ"], "intent": "question"});
        let (woken, left) = wake_for(&park, None, "m2", &message, &[], |_| None, Some(2));
        assert_eq!(
            (woken.len(), left),
            (2, 1),
            "two woken, one left for its next start"
        );
        assert_eq!(all.iter().filter(|wake| wake.exists()).count(), 2);
    }

    #[test]
    fn a_wake_never_goes_through_a_link_nor_into_a_folder_others_may_write() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let (park, wakes) = (dir.path().join("park"), dir.path().join("held"));
        let wake = park_one(&park, &wakes, "s1", "SAK9FZ");
        let mine = dir.path().join("mine.json");
        fs::write(&mine, b"{}").expect("a file of the account's own");
        std::os::unix::fs::symlink(&mine, &wake).expect("a link planted as the wake");
        let message = json!({"from": "WCJQSG", "to": ["@SAK9FZ"], "intent": "question"});

        assert_eq!(
            wake_for(&park, None, "m2", &message, &[], |_| None, None).0,
            ["s1"]
        );
        assert_eq!(
            fs::read(&mine).expect("it stands"),
            b"{}",
            "the link is replaced, never written through"
        );

        fs::set_permissions(&wakes, fs::Permissions::from_mode(0o777)).expect("opened to all");
        assert!(
            wake_for(&park, None, "m3", &message, &[], |_| None, None)
                .0
                .is_empty(),
            "a folder another account may write is never written in"
        );
        fs::set_permissions(&wakes, fs::Permissions::from_mode(0o755)).expect("closed again");
        fs::set_permissions(&park, fs::Permissions::from_mode(0o777))
            .expect("markers opened to all");
        assert!(
            parked(&park, None).is_empty(),
            "nor is a marker read from a folder another account may write"
        );
    }
}
