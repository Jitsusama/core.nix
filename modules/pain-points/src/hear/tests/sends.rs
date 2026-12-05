//! How a run's sends end within its time: a node that stops answering
//! holds the rest for the next run, a send that couldn't end in time
//! waits untried, and what waits spends no try.

use super::standing::runnable;
use super::*;
use std::time::{Duration, Instant};

/// A mycelium at `place` that notes the words of each ask, then runs
/// `then`, and the file it notes them in.
fn node_doing(place: &Place, then: &str) -> (PathBuf, PathBuf) {
    let mycelium = place.root.join("mycelium");
    let asked = place.root.join("asked");
    runnable(
        &mycelium,
        &format!(
            "#!{}\necho \"$*\" >> '{}'\n{then}\n",
            std::env::var("BASH").unwrap_or_else(|_| "/bin/sh".into()),
            asked.display()
        ),
    );
    (mycelium, asked)
}

/// The words of each ask the node was given.
fn asks(asked: &Path) -> Vec<String> {
    fs::read_to_string(asked)
        .unwrap_or_default()
        .lines()
        .map(str::to_owned)
        .collect()
}

/// A node at `mycelium` sending as EAR001, its sends ending in an hour.
fn an_hour_s_node(mycelium: PathBuf, limit: Duration) -> Node {
    let ends = Instant::now() + Duration::from_secs(3600);
    Node::new(mycelium, Some("EAR001".into()), ends, limit)
}

#[test]
fn a_node_that_stops_answering_is_asked_once_and_the_rest_wait() {
    let place = Place::new("silent-node");
    let (mycelium, asked) = node_doing(&place, "sleep 30");
    let mut node = an_hour_s_node(mycelium, Duration::from_secs(1));
    let started = Instant::now();
    let first = node.send("ABC123", "a finding");
    assert_eq!(first, Sent::Late, "a send that hangs is said as late");
    let second = node.send("GHI789", "another");
    assert_eq!(second, Sent::Held, "a send after it waits for the next run");
    assert_eq!(node.held, 1, "the held send is counted as the node's");
    assert_eq!(asks(&asked).len(), 1, "the node was asked only once");
    assert!(
        started.elapsed() < Duration::from_secs(5),
        "stopped, not waited on"
    );
}

#[test]
fn a_node_that_never_names_its_sessions_holds_the_run_s_sends() {
    let place = Place::new("stalled-sessions");
    let (mycelium, asked) = node_doing(&place, "sleep 30");
    let mut node = an_hour_s_node(mycelium, Duration::from_secs(1));
    assert_eq!(node.sessions(), "", "a stalled node names no sessions");
    let sent = node.send("ABC123", "a finding");
    assert_eq!(sent, Sent::Held, "a send after it waits for the next run");
    assert_eq!(
        asks(&asked),
        ["sessions"],
        "the node was asked only for sessions"
    );
}

#[test]
fn a_send_that_could_not_end_by_the_sends_end_waits_untried() {
    let place = Place::new("late-send");
    let (mycelium, asked) = node_doing(&place, r#"echo '{"Ok":{"Sent":1}}'"#);
    let limit = Duration::from_secs(20);
    // Sends that end ten seconds from now leave no room for one of twenty.
    let ends = Instant::now() + Duration::from_secs(10);
    let mut node = Node::new(mycelium, Some("EAR001".into()), ends, limit);
    let sent = node.send("ABC123", "a finding");
    assert_eq!(
        sent,
        Sent::OutOfTime,
        "a send 20 s long can't start 10 s short"
    );
    assert_eq!(node.held, 0, "a send out of time was counted as held");
    assert!(asks(&asked).is_empty(), "the node was never asked");
}

#[test]
fn a_send_the_node_refused_fails_and_the_next_is_still_tried() {
    let place = Place::new("refusing-node");
    let answer = place.root.join("answer");
    let (mycelium, asked) = node_doing(&place, &format!("cat '{}'", answer.display()));
    let mut node = an_hour_s_node(mycelium, Duration::from_secs(5));
    fs::write(&answer, r#"{"Err":"no such peer"}"#).expect("an answer");
    let refused = node.send("ABC123", "a finding");
    assert_eq!(refused, Sent::Failed, "a refusal is a failed send");
    fs::write(&answer, r#"{"Ok":{"Sent":1}}"#).expect("an answer");
    let took = node.send("GHI789", "a note");
    assert_eq!(took, Sent::Went, "a node that answers is asked again");
    assert_eq!(
        asks(&asked),
        [
            "send --from EAR001 --intent question --text a finding peer.abc123",
            "send --from EAR001 --intent question --text a note peer.ghi789",
        ],
        "each wasn't sent a question, by its cell's address"
    );
}

#[test]
fn a_mycelium_that_cant_start_holds_the_rest_of_the_run_untried() {
    let place = Place::new("unstarted-node");
    let (mycelium, asked) = node_doing(&place, r#"echo '{"Ok":{"Sent":1}}'"#);
    let missing = place.root.join("no-mycelium");
    let mut node = an_hour_s_node(missing.clone(), Duration::from_secs(5));
    let first = node.send("ABC123", "a finding");
    assert_eq!(
        first,
        Sent::Unstarted,
        "a send never started wasn't said as such"
    );
    assert_eq!(
        node.silent,
        Some(Silence::Unstarted(std::io::ErrorKind::NotFound)),
        "the node didn't keep why it couldn't start"
    );
    // Now it would start: the rest of the run still waits.
    fs::rename(&mycelium, &missing).expect("the mycelium put in place");
    let second = node.send("GHI789", "another");
    assert_eq!(
        second,
        Sent::Unstarted,
        "a send after one that couldn't start wasn't held as such"
    );
    assert!(
        asks(&asked).is_empty(),
        "the run asked the mycelium again once it couldn't start"
    );
    assert_eq!(
        node.held, 0,
        "sends that couldn't start were said as the mycelium stopped answering"
    );
}

#[test]
fn a_mycelium_that_cant_start_names_no_sessions_and_holds_the_run() {
    let place = Place::new("unstarted-sessions");
    let (mycelium, asked) = node_doing(&place, r#"echo '{"Ok":{"Sent":1}}'"#);
    let missing = place.root.join("no-mycelium");
    let mut node = an_hour_s_node(missing.clone(), Duration::from_secs(5));
    assert_eq!(
        node.sessions(),
        "",
        "a mycelium never started named sessions"
    );
    fs::rename(&mycelium, &missing).expect("the mycelium put in place");
    let sent = node.send("ABC123", "a finding");
    assert_eq!(
        sent,
        Sent::Unstarted,
        "a send after the sessions couldn't be asked was tried"
    );
    assert!(asks(&asked).is_empty(), "the run asked the mycelium again");
}

#[test]
fn a_send_as_no_one_waits_untried_and_is_counted() {
    let place = Place::new("no-one");
    let (mycelium, asked) = node_doing(&place, r#"echo '{"Ok":{"Sent":1}}'"#);
    let ends = Instant::now() + Duration::from_secs(3600);
    let mut no_one = Node::new(mycelium, None, ends, Duration::from_secs(5));
    let sent = no_one.send("ABC123", "a finding");
    assert_eq!(sent, Sent::Held, "a send as no one spent its try");
    assert_eq!(no_one.fromless, 1, "a send as no one went uncounted");
    assert!(
        asks(&asked).is_empty(),
        "the node was asked to send as no one"
    );
}

#[test]
fn a_text_no_send_can_carry_fails_and_the_next_send_goes() {
    let place = Place::new("nul-text");
    let (mycelium, asked) = node_doing(&place, r#"echo '{"Ok":{"Sent":1}}'"#);
    let mut node = an_hour_s_node(mycelium, Duration::from_secs(5));
    let refused = node.send("ABC123", "a\0finding");
    assert_eq!(
        refused,
        Sent::Failed,
        "a text no send can carry didn't spend its try"
    );
    assert_eq!(node.silent, None, "a text no send can carry held the run");
    let took = node.send("GHI789", "a note");
    assert_eq!(took, Sent::Went, "the send after it didn't go");
    assert_eq!(asks(&asked).len(), 1, "the node wasn't asked the one send");
}

#[test]
fn a_pain_for_a_fallback_never_sent_to_waits_with_its_tries() {
    let place = Place::new("refused-fallback");
    fs::write(
        place.root.join("state/routes.json"),
        r#"{"from":"EAR001","fallback":"VOID01","ledgers":"ORCH01","never":["VOID01"]}"#,
    )
    .expect("routes");
    a_day(&place);
    for _ in 0..5 {
        let hour = hear(&place.ears(), CELLS, &mut |_, _| true).expect("a run");
        assert_eq!(
            hour.troubles,
            ["routes.json's fallback VOID01 is one never to send to, so what goes to it waits"],
            "the refused fallback wasn't the one thing said of the run: {hour:?}"
        );
    }
    let heard = place.heard();
    let void = heard
        .iter()
        .find(|h| h.words.contains("why is the launcher so slow"))
        .expect("the void's pain heard");
    assert!(
        void.routed_at.is_none() && void.tries == 0,
        "the pain for a fallback never sent to was taken as sent, or spent tries: {void:?}"
    );
}

#[test]
fn a_pain_too_old_for_its_owner_waits_with_its_tries_for_a_keeper_never_sent_to() {
    let place = Place::new("refused-keeper");
    fs::write(
        place.root.join("state/routes.json"),
        r#"{"from":"EAR001","fallback":"ORCH01","ledgers":"VOID01","never":["VOID01"]}"#,
    )
    .expect("routes");
    place.log(
        "src",
        "s-live",
        Path::new("/home/j/src"),
        &[user(
            "old",
            "2026-11-16T15:00:00.000Z",
            "status update please",
        )],
    );
    for _ in 0..5 {
        let hour = hear(&place.ears(), CELLS, &mut |to, _| {
            assert_ne!(to, "VOID01", "a keeper never sent to was sent to");
            true
        })
        .expect("a run");
        assert_eq!(
            hour.troubles,
            ["routes.json's keeper VOID01 is one never to send to, so what goes to it waits"],
            "the refused keeper wasn't the one thing said of the run: {hour:?}"
        );
    }
    let heard = place.heard();
    let old = heard
        .iter()
        .find(|h| h.words.contains("status update please"))
        .expect("the old pain heard");
    assert!(
        old.routed_at.is_none() && old.tries == 0,
        "the old pain for a keeper never sent to was taken as sent, or spent tries: {old:?}"
    );
}

#[test]
fn a_held_send_spends_no_try() {
    let place = Place::new("held");
    place.routes();
    a_day(&place);
    for _ in 0..5 {
        let hour = hear_putting(&place.ears(), CELLS, &mut |_, _| Sent::Held).expect("a run");
        assert!(
            hour.troubles.is_empty(),
            "a held send read as a failed one: {hour:?}"
        );
    }
    let mut to_owner = 0;
    hear(&place.ears(), CELLS, &mut |to, _| {
        to_owner += usize::from(to == "ABC123");
        true
    })
    .expect("a run");
    assert_eq!(to_owner, 1, "five held runs left the pain its three tries");
}

#[test]
fn sends_out_of_the_run_s_time_are_a_trouble_of_the_hour_and_keep_their_tries() {
    let place = Place::new("out-of-time-hour");
    place.routes();
    a_day(&place);
    for _ in 0..5 {
        let mut tried = 0;
        let hour = hear_putting(&place.ears(), CELLS, &mut |_, _| {
            tried += 1;
            Sent::OutOfTime
        })
        .expect("a run");
        // The day's live pain to its owner and the void's to the fallback.
        assert_eq!(tried, 2, "the run didn't try the day's two sends");
        assert_eq!(
            hour.troubles,
            [format!(
                "{tried} sends wait for the next run, as its time for sends ran out"
            )],
            "a run too slow to send didn't say so alone, with how many"
        );
    }
    let mut to_owner = 0;
    hear(&place.ears(), CELLS, &mut |to, _| {
        to_owner += usize::from(to == "ABC123");
        true
    })
    .expect("a run");
    assert_eq!(
        to_owner, 1,
        "five runs out of time left the pain its three tries"
    );
}

#[test]
fn a_pain_too_old_for_its_owner_keeps_its_tries_while_the_keeper_s_ask_is_untried() {
    for untried in [Sent::OutOfTime, Sent::Held, Sent::Unstarted] {
        an_old_pain_with_its_keeper(untried);
    }
}

/// A pain too old for its owner, its keeper's ask answered `untried` five
/// runs, keeps its tries and goes to the keeper with the next run's.
fn an_old_pain_with_its_keeper(untried: Sent) {
    let place = Place::new("old-untried");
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
    for _ in 0..5 {
        let keeper_out = |to: &str| if to == "ORCH01" { untried } else { Sent::Went };
        hear_putting(&place.ears(), CELLS, &mut |to, _| keeper_out(to)).expect("a run");
    }
    let heard = place.heard();
    let old = heard
        .iter()
        .find(|h| h.words.contains("status update please"))
        .expect("the old pain heard");
    assert!(
        old.routed_at.is_none() && old.tries == 0,
        "the old pain was taken as routed, or spent tries, while its keeper's ask was \
         {untried:?}: {old:?}"
    );
    let mut to_keeper = Vec::new();
    hear(&place.ears(), CELLS, &mut |to, text| {
        if to == "ORCH01" {
            to_keeper.push(text.to_owned());
        }
        true
    })
    .expect("a run");
    assert!(
        to_keeper
            .iter()
            .any(|text| text.contains("status update please")),
        "five runs {untried:?} spent the old pain's tries: {to_keeper:?}"
    );
}

/// Seventeen pains kept at `place` as heard three hours and more after
/// he said each, so none went to its owner and each is the keeper's to
/// steer. Each was said a minute before the one kept before it and hit
/// once less, so the fifteen said longest ago are neither the first
/// fifteen kept nor the fifteen he hit most.
fn seventeen_heard_late(place: &Place) {
    let kept: Vec<String> = (0..route::NOTED_AT_MOST + 2)
        .map(|n| {
            let said = AT - 3 * HOUR_MS - 60_000 * i64::try_from(n).expect("a small count");
            json!({"key": format!("s-live/e{n}"), "session": "s-live",
                "entry": format!("e{n}"), "at": said, "carried": false,
                "words": format!("page {n} is broken"), "kinds": ["corrected"],
                "hits": 20 - n})
            .to_string()
        })
        .collect();
    fs::write(place.root.join("state/heard.jsonl"), kept.join("\n") + "\n").expect("kept");
}

/// The keeper's notes of a run at `place`, the first answered as the
/// first of `answers` and so on, the last of them answering any after,
/// and the hour's troubles.
fn keeper_noted(place: &Place, answers: &[Sent]) -> (Vec<String>, Vec<String>) {
    let mut notes = Vec::new();
    let hour = hear_putting(&place.ears(), CELLS, &mut |to, text| {
        if to == "ORCH01" {
            notes.push(text.to_owned());
            answers[(notes.len() - 1).min(answers.len() - 1)]
        } else {
            Sent::Went
        }
    })
    .expect("a run");
    (notes, hour.troubles)
}

/// A note joins the thread of each pain it names and no other's, so a
/// pain marked as gone in a note that had no room to name it could be
/// taken up by no answer, and was never sent again. Each fifteen has a
/// note of its own in the one run, so none waits a run for room.
#[test]
fn a_keepers_note_marks_only_the_pains_it_names_and_the_next_takes_the_rest() {
    let place = Place::new("noted-most");
    place.routes();
    seventeen_heard_late(&place);
    let named = |note: &str, h: &Heard| note.contains(&format!("#{},", h.entry));
    let (notes, troubles) = keeper_noted(&place, &[Sent::Went, Sent::Failed]);
    assert!(
        notes.len() == 2
            && notes[0].starts_with("15 pains heard from Joel")
            && notes[1].starts_with("2 pains heard from Joel")
            && ["#e0,", "#e1,"]
                .iter()
                .all(|entry| notes[1].contains(entry) && !notes[0].contains(entry)),
        "a run's notes weren't one of the fifteen said longest ago and one of the two \
         said last: {notes:?}"
    );
    let heard = place.heard();
    let (sent, unsent): (Vec<&Heard>, Vec<&Heard>) =
        heard.iter().partition(|h| h.routed_at.is_some());
    assert!(
        sent.len() == route::NOTED_AT_MOST
            && sent
                .iter()
                .all(|h| named(&notes[0], h) && h.to.as_deref() == Some("ORCH01") && h.tries == 0)
            && unsent
                .iter()
                .all(|h| named(&notes[1], h) && h.to.is_none() && h.tries == SEND_TRIES + 1),
        "the pains marked as gone to the keeper weren't the fifteen the note that went \
         names, or the note that failed didn't spend a try of its two alone: {heard:?}"
    );
    assert!(
        troubles.iter().any(|t| t == "1 sends failed")
            && !troubles.iter().any(|t| t.contains("behind")),
        "the keeper's note that failed wasn't one of the hour's troubles, or pains were \
         said to wait behind it though it named the last: {troubles:?}"
    );
    let (next, _) = keeper_noted(&place, &[Sent::Went]);
    let heard = place.heard();
    assert!(
        next.len() == 1
            && next[0].starts_with("2 pains heard from Joel")
            && heard.iter().all(|h| h.routed_at.is_some())
            && heard.iter().filter(|h| named(&next[0], h)).count() == 2,
        "the two whose note failed didn't go in the next run's: {next:?} {heard:?}"
    );
}

/// A note the keeper isn't sent, failed or late, ends the run's notes
/// and spends a try of the pains it names alone. Those behind it are
/// said to wait, and keep their tries for a note of their own, so a note
/// that fails for what it holds, or a keeper out for a few runs, costs
/// them nothing.
#[test]
fn a_note_its_keeper_isnt_sent_costs_the_pains_behind_it_no_try() {
    let behind = "2 late pains wait for the next run, behind a note their keeper wasn't sent";
    let given_up = format!("gave up on 15 pains the node never took after {SEND_TRIES} sends each");
    for (answer, name) in [(Sent::Failed, "noted-failed"), (Sent::Late, "noted-late")] {
        let place = Place::new(name);
        place.routes();
        seventeen_heard_late(&place);
        let mut troubles = Vec::new();
        for run in 1..=SEND_TRIES {
            let (notes, said) = keeper_noted(&place, &[answer]);
            assert_eq!(
                notes.len(),
                1,
                "a note {answer:?} on run {run} didn't end the run's notes: {notes:?}"
            );
            troubles = said;
        }
        let heard = place.heard();
        let untried: Vec<&str> = heard
            .iter()
            .filter(|h| h.tries == 0)
            .map(|h| h.entry.as_str())
            .collect();
        assert!(
            untried == ["e0", "e1"]
                && heard
                    .iter()
                    .all(|h| h.routed_at.is_none() && [0, 2 * SEND_TRIES].contains(&h.tries)),
            "three notes {answer:?} didn't spend the tries of the fifteen they named and \
             of those alone: {heard:?}"
        );
        assert!(
            troubles.contains(&given_up) && troubles.iter().any(|t| t == behind),
            "the fifteen weren't said given up on, or the two behind them weren't said \
             to wait, after notes {answer:?}: {troubles:?}"
        );
        let (after, _) = keeper_noted(&place, &[Sent::Went]);
        let sent = place
            .heard()
            .iter()
            .filter(|h| h.routed_at.is_some())
            .count();
        assert!(
            after.len() == 1 && after[0].starts_with("2 pains heard from Joel") && sent == 2,
            "the two behind notes {answer:?} didn't go once a note could: {after:?}"
        );
    }
}

/// The keeper is asked only of a pain said within the day, so one that
/// passes a day old with no note of it sent goes to no one. The hour
/// says so for an hour from then, where it said nothing.
#[test]
fn a_late_pain_that_passes_a_day_old_with_no_note_sent_is_said_given_up() {
    let place = Place::new("noted-aged");
    place.routes();
    // One a ledger line carries is no pain of the keeper's, so it is none
    // given up on as it ages.
    let said = [
        ("old", false, "page 1 is broken"),
        ("carried", true, "the bar is tight"),
    ];
    let kept = said.map(|(entry, carried, words)| {
        json!({"key": format!("s-live/{entry}"), "session": "s-live", "entry": entry,
            "at": AT - DAY_MS + 6 * 60_000, "carried": carried, "words": words,
            "kinds": ["corrected"], "hits": 1})
        .to_string()
    });
    fs::write(place.root.join("state/heard.jsonl"), kept.join("\n") + "\n").expect("kept");
    let aged = "gave up on 1 pains that passed a day old with no note of them sent to their keeper";
    // A run so many `minutes` on, its keeper's note answered `answer`:
    // how many notes it sent, and whether the hour said the pain aged.
    let run = |minutes: i64, answer: Sent| {
        let ears = Ears {
            at: AT + minutes * 60_000,
            ..place.ears()
        };
        let mut notes = 0;
        let hour = hear_putting(&ears, CELLS, &mut |to, _| {
            if to == "ORCH01" {
                notes += 1;
                answer
            } else {
                Sent::Went
            }
        })
        .expect("a run");
        (notes, hour.troubles.iter().any(|t| t == aged))
    };
    assert_eq!(
        run(0, Sent::Failed),
        (1, false),
        "a pain six minutes short of a day old wasn't put to its keeper, or was said aged"
    );
    for minutes in [10, 65] {
        assert_eq!(
            run(minutes, Sent::Went),
            (0, true),
            "a pain a day old {minutes} minutes on, its one note failed, was put to its \
             keeper still, or went to no one with nothing said"
        );
    }
    assert_eq!(
        run(70, Sent::Went),
        (0, false),
        "a pain was still said aged over an hour after it passed a day old"
    );
}

/// The time the unit gives a run, as `home.nix` says it: in minutes or
/// seconds, or nothing for a value said another way.
fn unit_time(nix: &str) -> Option<Duration> {
    let line = nix
        .lines()
        .find(|line| line.trim_start().starts_with("TimeoutStartSec"))?;
    let (_, value) = line.split_once('"')?;
    let (value, _) = value.split_once('"')?;
    let (count, unit) = value.split_at(value.find(|c: char| !c.is_ascii_digit())?);
    let count: u64 = count.parse().ok()?;
    match unit {
        "min" => Some(Duration::from_secs(count * 60)),
        "s" => Some(Duration::from_secs(count)),
        _ => None,
    }
}

#[test]
fn a_run_ends_its_sends_and_asks_inside_the_time_its_unit_allows() {
    let nix = include_str!("../../../home.nix");
    let allowed = unit_time(nix).expect("home.nix gives the run its time in minutes or seconds");
    let asks_end = super::super::ASKS_END;
    assert!(
        SENDS_END < asks_end && asks_end + Duration::from_secs(20) <= allowed,
        "the run's sends end at {SENDS_END:?} and its asks at {asks_end:?}, which leaves no \
         time to write what it heard inside the {allowed:?} its unit allows"
    );
}
