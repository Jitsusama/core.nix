//! A saying written down twice, as a round weighed again writes it, is
//! one saying: shown as last written, and heard since its lines last
//! came to make of it what that does.

use super::*;

/// `line`, with its `field` set to `value`.
fn with(mut line: Value, field: &str, value: Value) -> Value {
    line[field] = value;
    line
}

/// What's kept of one thread's jokes, each a key and when it was heard,
/// in the order written.
fn jokes(lines: &[(&str, u64)]) -> Kept {
    Kept {
        decisions: lines
            .iter()
            .map(|(key, heard_at)| line(key, "slack:C1:0.5", "waved:joke", *heard_at))
            .collect(),
        ..Kept::default()
    }
}

#[test]
fn a_stop_written_down_again_isnt_one_more_said_in_its_thread() {
    let kept = Kept {
        stops: vec![standing("slack:C1:1.0", &["pr:example/shop#12"], false)],
        decisions: vec![
            line("slack:C1:0.9", "slack:C1:0.5", "stop", 5),
            line("slack:C1:1.0", "slack:C1:0.5", "stop", 10),
            line("slack:C1:2.0", "slack:C1:0.5", "stop", 20),
            // The round weighed again: each of its lines a second time.
            line("slack:C1:0.9", "slack:C1:0.5", "stop", 25),
            line("slack:C1:1.0", "slack:C1:0.5", "stop", 26),
            line("slack:C1:2.0", "slack:C1:0.5", "stop", 27),
        ],
        ..Kept::default()
    };
    let rows = rows(&kept, 30, &words());
    assert_eq!(
        rows[0]["count"], 2,
        "the stop and the one said after it, each once: neither a line written down \
         again, nor the stop said before this one and written again after it, is one \
         more said since"
    );
}

#[test]
fn an_alert_written_down_again_is_heard_when_it_first_was() {
    // Written as a reader writes them, the later line later in its file,
    // and the other way about.
    let orders: [&[(&str, u64)]; 2] = [
        &[
            ("slack:C1:2.0", 20),
            ("slack:C1:3.0", 30),
            ("slack:C1:2.0", 38),
            ("slack:C1:3.0", 39),
        ],
        &[
            ("slack:C1:2.0", 38),
            ("slack:C1:3.0", 39),
            ("slack:C1:2.0", 20),
            ("slack:C1:3.0", 30),
        ],
    ];
    for order in orders {
        let mut kept = jokes(order);
        let now = rows(&kept, 40, &words());
        assert!(
            now.len() == 1
                && now[0]["count"] == 2
                && now[0]["saying"] == "slack:C1:3.0"
                && now[0]["since"] == 30,
            "two jokes, each written down twice, are two, the latest named by when it \
             was first heard: {now:?} {order:?}"
        );
        kept.acted
            .push(json!({"at": 35, "act": "dismiss", "key": now[0]["key"]}));
        assert!(
            rows(&kept, 40, &words()).is_empty(),
            "and both are gone once dismissed, though each was written down again \
             after: {order:?}"
        );
        kept.decisions
            .push(line("slack:C1:5.0", "slack:C1:0.5", "waved:joke", 50));
        let again = rows(&kept, 60, &words());
        assert!(
            again.len() == 1 && again[0]["count"] == 1 && again[0]["saying"] == "slack:C1:5.0",
            "back for a joke first heard since, alone: {again:?} {order:?}"
        );
    }

    // Written down again a week on: its week isn't begun again.
    let key = "slack:C1:2.0";
    let kept = jokes(&[(key, 20), (key, 20 + OFFERED_FOR)]);
    let last = rows(&kept, 20 + OFFERED_FOR, &words());
    let past = rows(&kept, 21 + OFFERED_FOR, &words());
    assert!(
        last.len() == 1 && last[0]["since"] == 20 && past.is_empty(),
        "a joke written down again as its week ends is offered to the end of that \
         week, and no second one: {last:?} {past:?}"
    );
}

#[test]
fn a_stops_repeats_are_counted_by_its_threads_stop_lines_alone() {
    let thread = "slack:C1:0.5";
    let mut kept = Kept {
        stops: vec![standing("slack:C1:1.0", &["pr:example/shop#12"], false)],
        decisions: vec![
            line("slack:C1:1.0", thread, "stop", 10),
            line("slack:C1:2.0", thread, "stop", 20),
            line("slack:C1:2.0", thread, "nothing", 27),
        ],
        ..Kept::default()
    };
    let after = rows(&kept, 30, &words());
    kept.decisions = vec![
        line("slack:C1:0.9", thread, "stop", 5),
        line("slack:C1:1.0", thread, "stop", 10),
        line("slack:C1:0.9", thread, "nothing", 15),
        line("slack:C1:0.9", thread, "stop", 25),
    ];
    let before = rows(&kept, 30, &words());
    assert!(
        after[0]["count"] == 2 && before[0]["count"] == 1,
        "a stop's repeats are counted by its thread's stop lines alone: one said \
         after it stays a repeat though a later weighing made nothing of it, and one \
         said before it is none though a line that isn't a stop's lies between its \
         two: {after:?} {before:?}"
    );
    kept.decisions = vec![
        with(
            line("slack:C1:0.9", thread, "stop", 5),
            "shadow",
            json!(true),
        ),
        line("slack:C1:1.0", thread, "stop", 10),
        line("slack:C1:0.9", thread, "stop", 25),
    ];
    let live = rows(&kept, 30, &words());
    assert_eq!(
        live[0]["count"], 1,
        "nor is one said before it, in shadow, a repeat for being written again \
         live after: a stop is said when it first was, whoever was reading: {live:?}"
    );
}

#[test]
fn an_alert_written_down_again_is_shown_as_it_was_last_written() {
    let first = line("slack:C1:2.0", "slack:C1:0.5", "waved:joke", 20);
    let shadowed = with(first.clone(), "shadow", json!(true));
    let live = with(
        line("slack:C1:2.0", "slack:C1:0.5", "waved:joke", 38),
        "text",
        json!("pineapple, said another way"),
    );
    let mut kept = Kept {
        decisions: vec![shadowed.clone(), live.clone()],
        ..Kept::default()
    };
    let now = rows(&kept, 40, &words());
    assert!(
        now.len() == 1
            && now[0]["shadow"] == false
            && now[0]["words"] == "pineapple, said another way"
            && now[0]["since"] == 38,
        "a saying a reader in shadow wrote down, weighed again by one gone live, is \
         served with the words the later weighing heard, which Joel's press takes, and \
         is heard when it was written live, since nothing in shadow is served: {now:?}"
    );
    // The other way about, as a clock set back between them leaves it:
    // the line written last is the one heard first.
    kept.decisions = vec![live.clone(), shadowed];
    let now = rows(&kept, 40, &words());
    assert!(
        now.len() == 1
            && now[0]["shadow"] == true
            && now[0]["words"] == "pineapple override jk"
            && now[0]["since"] == 20,
        "it is the line written last that is shown, and not the one heard latest: \
         {now:?}"
    );
    // Live, then written again by a reader in shadow: no later than it was.
    kept.decisions = vec![first, with(live, "shadow", json!(true))];
    let now = rows(&kept, 40, &words());
    assert!(
        now.len() == 1
            && now[0]["shadow"] == true
            && now[0]["words"] == "pineapple, said another way"
            && now[0]["since"] == 20,
        "a live saying written again in shadow is shown as that, and is heard no \
         later for it: {now:?}"
    );
    // So it is not its thread's latest, and takes no live row from Joel.
    kept.decisions
        .insert(1, line("slack:C1:3.0", "slack:C1:0.5", "waved:joke", 30));
    let now = rows(&kept, 40, &words());
    assert!(
        now.len() == 1
            && now[0]["shadow"] == false
            && now[0]["saying"] == "slack:C1:3.0"
            && now[0]["count"] == 2,
        "a live joke heard after it stays the row's saying, served, though the \
         earlier one was written again in shadow since: {now:?}"
    );

    // Weighed again as something else: what it now is decides its row.
    kept.decisions = vec![
        line("slack:C1:2.0", "slack:C1:0.5", "nothing", 20),
        line("slack:C1:2.0", "slack:C1:0.5", "stop-asked", 38),
        line("slack:C1:3.0", "slack:C1:0.5", "waved:joke", 21),
        line("slack:C1:3.0", "slack:C1:0.5", "nothing", 39),
    ];
    let now = rows(&kept, 40, &words());
    assert!(
        now.len() == 1 && now[0]["what"] == "asked" && now[0]["saying"] == "slack:C1:2.0",
        "an alert only the later weighing found is shown, and one it no longer finds \
         isn't: {now:?}"
    );
}

#[test]
fn sayings_heard_at_once_keep_the_order_they_were_written_in() {
    let opening = "github:example/shop#12:opening";
    let comment = "github:example/shop#12:comment:5";
    let kept = jokes(&[(opening, 20), (comment, 20)]);
    let now = rows(&kept, 40, &words());
    assert!(
        now.len() == 1 && now[0]["count"] == 2 && now[0]["saying"] == comment,
        "of two heard in one millisecond the latest is the one written last, which \
         was said last, whatever their keys: {now:?}"
    );
}

#[test]
fn a_line_that_gives_no_key_is_a_saying_of_its_own() {
    let keyed = line("slack:C1:2.0", "slack:C1:0.5", "waved:joke", 20);
    let keyless = with(keyed.clone(), "key", json!(""));
    let kept = Kept {
        decisions: vec![keyless.clone(), keyed.clone(), keyed, keyless],
        ..Kept::default()
    };
    let now = rows(&kept, 40, &words());
    assert!(
        now.len() == 1 && now[0]["count"] == 3,
        "two lines that give no key are two sayings, and neither is, or takes the \
         place of, the one written down twice between them: {now:?}"
    );
}

#[test]
fn a_saying_gone_live_is_heard_when_it_did() {
    let thread = "slack:C1:0.5";
    let shadowed = |at| {
        with(
            line("slack:C1:2.0", thread, "waved:joke", at),
            "shadow",
            json!(true),
        )
    };
    let mut kept = Kept {
        decisions: vec![shadowed(20), line("slack:C1:3.0", thread, "waved:joke", 30)],
        ..Kept::default()
    };
    let shown = rows(&kept, 34, &words());
    assert!(
        shown.len() == 1
            && shown[0]["shadow"] == false
            && shown[0]["saying"] == "slack:C1:3.0"
            && shown[0]["count"] == 2,
        "the live joke is served, its row counting the one in shadow: {shown:?}"
    );
    kept.acted
        .push(json!({"at": 35, "act": "dismiss", "key": shown[0]["key"]}));
    kept.decisions
        .push(line("slack:C1:2.0", thread, "waved:joke", 38));
    let now = rows(&kept, 40, &words());
    assert!(
        now.len() == 1
            && now[0]["count"] == 1
            && now[0]["saying"] == "slack:C1:2.0"
            && now[0]["shadow"] == false
            && now[0]["since"] == 38,
        "a joke only ever written in shadow when Joel dismissed its thread's row, \
         which counted it and offered neither its words nor a press on it, is shown \
         once a reader gone live writes it: {now:?}"
    );
    // Dismissed as live, and its round weighed again: gone for good.
    kept.acted
        .push(json!({"at": 40, "act": "dismiss", "key": now[0]["key"]}));
    kept.decisions
        .push(line("slack:C1:2.0", thread, "waved:joke", 45));
    let gone = rows(&kept, 50, &words());
    assert!(
        gone.is_empty(),
        "and dismissed once live it stays dismissed, though written down again \
         after: {gone:?}"
    );

    // In shadow for more than a week, then live: offered from then.
    let late = 38 + OFFERED_FOR;
    kept = Kept {
        decisions: vec![
            shadowed(20),
            line("slack:C1:2.0", thread, "waved:joke", late),
        ],
        ..Kept::default()
    };
    let now = rows(&kept, late + 1, &words());
    assert!(
        now.len() == 1 && now[0]["since"] == late,
        "one in shadow for more than a week is offered its week from when it was \
         written live: {now:?}"
    );
}

#[test]
fn an_alert_a_later_weighing_found_is_heard_when_it_became_one() {
    let thread = "slack:C1:0.5";
    let mut kept = Kept {
        decisions: vec![
            line("slack:C1:2.0", thread, "nothing", 20),
            line("slack:C1:3.0", thread, "stop-asked", 30),
        ],
        ..Kept::default()
    };
    let shown = rows(&kept, 34, &words());
    assert!(
        shown.len() == 1 && shown[0]["count"] == 1 && shown[0]["saying"] == "slack:C1:3.0",
        "one ask to stop is shown: {shown:?}"
    );
    kept.acted
        .push(json!({"at": 35, "act": "dismiss", "key": shown[0]["key"]}));
    // The round weighed again, the earlier message edited into an ask.
    kept.decisions
        .push(line("slack:C1:2.0", thread, "stop-asked", 38));
    kept.decisions
        .push(line("slack:C1:3.0", thread, "stop-asked", 39));
    let now = rows(&kept, 40, &words());
    assert!(
        now.len() == 1
            && now[0]["count"] == 1
            && now[0]["saying"] == "slack:C1:2.0"
            && now[0]["since"] == 38,
        "a message that was no ask when Joel dismissed the row is shown once a later \
         weighing finds it one, heard as that when that was written, and the ask he \
         dismissed stays gone: {now:?}"
    );

    // An ask, then nothing, then an ask again: heard when it last became one.
    kept.decisions = vec![
        line("slack:C1:2.0", thread, "stop-asked", 10),
        line("slack:C1:2.0", thread, "nothing", 20),
        line("slack:C1:2.0", thread, "stop-asked", 38),
    ];
    let now = rows(&kept, 40, &words());
    assert!(
        now.len() == 1 && now[0]["since"] == 38,
        "one that stopped being an ask before the press, and is one again since, is \
         shown: {now:?}"
    );

    // Nothing for more than a week, then an ask: offered from then.
    let late = 38 + OFFERED_FOR;
    kept = Kept {
        decisions: vec![
            line("slack:C1:2.0", thread, "nothing", 20),
            line("slack:C1:2.0", thread, "stop-asked", late),
        ],
        ..Kept::default()
    };
    let last = rows(&kept, late + OFFERED_FOR, &words());
    let past = rows(&kept, late + OFFERED_FOR + 1, &words());
    assert!(
        last.len() == 1 && last[0]["since"] == late && past.is_empty(),
        "an ask found in a message first weighed more than a week before is offered \
         its week from when it was found, and no longer: {last:?} {past:?}"
    );

    // Found an ask after one heard since: the latest, by when it was found.
    kept = Kept {
        decisions: vec![
            line("slack:C1:2.0", thread, "nothing", 20),
            line("slack:C1:3.0", thread, "stop-asked", 30),
            line("slack:C1:2.0", thread, "stop-asked", 38),
            line("slack:C1:3.0", thread, "stop-asked", 39),
        ],
        ..Kept::default()
    };
    let now = rows(&kept, 40, &words());
    assert!(
        now.len() == 1
            && now[0]["count"] == 2
            && now[0]["saying"] == "slack:C1:2.0"
            && now[0]["since"] == 38,
        "of two asks the row names the one found an ask last, though it was written \
         first and the other's line is the later written: {now:?}"
    );

    // Found an ask, dismissed as one, and weighed again: gone for good.
    kept = Kept {
        decisions: vec![
            line("slack:C1:2.0", thread, "nothing", 20),
            line("slack:C1:2.0", thread, "stop-asked", 38),
        ],
        ..Kept::default()
    };
    let found = rows(&kept, 39, &words());
    let key = found.first().map_or(Value::Null, |row| row["key"].clone());
    kept.acted
        .push(json!({"at": 40, "act": "dismiss", "key": key}));
    kept.decisions
        .push(line("slack:C1:2.0", thread, "stop-asked", 45));
    let gone = rows(&kept, 50, &words());
    assert!(
        found.len() == 1 && gone.is_empty(),
        "an ask a later weighing found, dismissed as one, stays dismissed though \
         its round is weighed again: {found:?} {gone:?}"
    );
}
