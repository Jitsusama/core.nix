//! A saying written down twice, as a round weighed again writes it, is
//! one saying: heard when it first was, and shown as last written.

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
        decisions: vec![shadowed, live],
        ..Kept::default()
    };
    let now = rows(&kept, 40, &words());
    assert!(
        now.len() == 1
            && now[0]["shadow"] == false
            && now[0]["words"] == "pineapple, said another way"
            && now[0]["since"] == 20,
        "a saying a reader in shadow wrote down, weighed again by one gone live, is \
         served with the words the later weighing heard, which Joel's press takes, and \
         is no later than it was: {now:?}"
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
    let mut kept = jokes(&[(opening, 20), (comment, 20)]);
    let now = rows(&kept, 40, &words());
    assert!(
        now.len() == 1 && now[0]["count"] == 2 && now[0]["saying"] == comment,
        "of two heard in one millisecond the latest is the one written last, which \
         was said last, whatever their keys: {now:?}"
    );

    // Lines that give no key are none of them the same saying.
    kept.decisions = vec![
        with(first_of(&kept), "key", json!("")),
        with(first_of(&kept), "key", json!("")),
    ];
    let now = rows(&kept, 40, &words());
    assert!(
        now.len() == 1 && now[0]["count"] == 2,
        "two lines that give no key are two sayings: {now:?}"
    );
}

/// The first decision line of `kept`.
fn first_of(kept: &Kept) -> Value {
    kept.decisions[0].clone()
}
