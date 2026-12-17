use super::*;
use crate::axes::words::tested as words;

/// 12:00 on 26 November 2026, Toronto time, in seconds.
const NOON: i64 = 1_795_712_400;

fn pain(owner: &str, at: i64, said: &str) -> Pain {
    Pain {
        words: said.to_owned(),
        what: format!("what went wrong with {said}"),
        owner: owner.to_owned(),
        at: Some(at),
        fix: None,
        held: None,
    }
}

fn entry(key: &str, owner: &str, evidence: &str, due: i64) -> Entry {
    serde_json::from_value(json!({
        "key": key, "owner": owner, "first": "2026-11-26", "last": "2026-11-26",
        "last_to": NOON, "due": due, "words": "close the\n  hole", "axis": "slips",
        "evidence": evidence, "fell_when": "", "open": true, "told": null,
        "late": false, "kind": "hole",
    }))
    .expect("an entry parses")
}

/// The rows and headline of `open`, with the seats in `on` at work,
/// `titles` by address and his order as `flags` give it.
fn shown(
    open: &[Open],
    on: &[&str],
    titles: &[(&str, &str)],
    flags: &[&str],
) -> (Vec<Value>, Value) {
    let titles = titles
        .iter()
        .map(|(seat, title)| ((*seat).to_owned(), (*title).to_owned()))
        .collect();
    let ranking: Vec<Rank> = flags.iter().filter_map(|flag| Rank::parse(flag)).collect();
    let seats = Seats {
        on: &|seat| on.contains(&seat),
        titles: &titles,
        order: &ranking,
    };
    made(open, &seats, &words())
}

fn keys(rows: &[Value]) -> Vec<&str> {
    rows.iter().filter_map(|row| row["key"].as_str()).collect()
}

#[test]
fn each_pain_and_each_must_a_session_filed_is_open_under_its_seat() {
    let mut closed = entry(
        "security:shut",
        "HOLDER",
        "filed by HOLDER with `cadence owe`",
        0,
    );
    closed.open = false;
    let ledger = [
        entry("hour:slow", "HOLDER", "the hour's card", NOON),
        entry(
            "security:hole",
            "HOLDER",
            "filed by HOLDER with `cadence owe`",
            NOON - 1,
        ),
        entry(
            "docs:note",
            "WRITER",
            "filed by WRITER with `cadence owe`, with no outside time",
            NOON - 1,
        ),
        closed,
    ];
    let said = vec![
        pain("HOLDER", NOON - 60, "the bar is slow"),
        pain("HOLDER", NOON - 60, "the bar is still slow"),
        Pain {
            at: None,
            ..pain("", 0, "nobody answers this")
        },
    ];
    let open = open(said, &ledger, NOON);
    let read: Vec<(&str, &str, &str)> = open
        .iter()
        .map(|one| (one.owner.as_str(), one.id.as_str(), one.name.as_str()))
        .collect();
    assert_eq!(
        read,
        [
            ("HOLDER", "1795712340", "the bar is slow"),
            ("HOLDER", "1795712340.2", "the bar is still slow"),
            ("", "undated", "nobody answers this"),
            ("HOLDER", "must:security:hole", "close the hole"),
            ("WRITER", "must:docs:note", "close the hole"),
        ],
        "a pain wasn't found again by when he said it, two of one second weren't told \
         apart, or a must closed or of the hour's own was taken as one a session filed"
    );
    assert_eq!(
        [&open[3].what, &open[4].what],
        [
            &Kind::Must {
                beats: Some(NOON - 1),
                past: true
            },
            &Kind::Must {
                beats: None,
                past: false
            },
        ],
        "a must past its outside time didn't say so, or one filed with no outside \
         time read as past one"
    );
}

#[test]
fn seats_come_in_his_order_then_those_not_on_it_then_the_most_open() {
    let open = open(
        vec![
            pain("BUSY", 1, "a"),
            pain("BUSY", 2, "b"),
            pain("BUSY", 3, "c"),
            pain("IDLE", 4, "d"),
            pain("IDLE2", 5, "e"),
            pain("IDLE2", 6, "f"),
            pain("RANKED", 7, "g"),
            pain("", 8, "h"),
        ],
        &[],
        NOON,
    );
    let (rows, head) = shown(&open, &["BUSY", "RANKED"], &[], &["rooms=RANKED"]);
    let seats: Vec<&str> = rows
        .iter()
        .filter(|row| row["depth"] == 0)
        .filter_map(|row| row["key"].as_str())
        .collect();
    assert_eq!(
        seats,
        [
            "row:asked:RANKED",
            "row:asked:IDLE2",
            "row:asked:none",
            "row:asked:IDLE",
            "row:asked:BUSY",
        ],
        "a seat his order covers didn't lead, one on it came before one not, or of two \
         not on it the one with fewer open led"
    );
    assert_eq!(
        (&head["said"], &head["glyph"]),
        (&json!("4 of 8 with no one on it"), &json!("failed")),
        "the headline didn't count what the seats not on it, and nobody, hold"
    );
    let (_, head) = shown(&open[..3], &["BUSY"], &[], &[]);
    assert_eq!(
        (&head["said"], &head["glyph"]),
        (&json!("3 open"), &Value::Null),
        "with every seat on it the headline still wore the failed mark"
    );
    let (rows, head) = shown(&[], &[], &[], &[]);
    assert_eq!(
        (rows.len(), &head["said"]),
        (0, &json!("nothing you asked for is open"))
    );
}

// The headline says its counts as numbers too, so what reads it for a
// judgement, as the agents' Health does, parses no words, and says in
// so many words that it was read. A seat not on it holds two here, so
// asks with no one on them aren't taken for seats.
#[test]
fn the_headline_says_what_is_open_and_with_no_one_on_it_as_numbers() {
    let open = open(
        vec![
            pain("BUSY", 1, "a"),
            pain("BUSY", 2, "b"),
            pain("IDLE", 3, "c"),
            pain("", 4, "d"),
            pain("IDLE", 5, "e"),
        ],
        &[],
        NOON,
    );
    let counts = |open: &[Open], on: &[&str]| {
        let (_, head) = shown(open, on, &[], &[]);
        ["open", "off", "unread"].map(|count| head[count].clone())
    };
    assert_eq!(
        [
            counts(&open, &["BUSY"]),
            counts(&open[..2], &["BUSY"]),
            counts(&[], &[]),
        ],
        [
            [json!(5), json!(3), json!(false)],
            [json!(2), json!(0), json!(false)],
            [json!(0), json!(0), json!(false)],
        ],
        "the headline didn't say what is open, and what has no one on it, as numbers"
    );
}

#[test]
fn a_seat_says_its_quest_how_many_it_has_open_and_only_then_that_it_is_not_on_them() {
    let open = open(
        vec![
            pain("HOLDER", 1, "a"),
            pain("HOLDER", 2, "b"),
            pain("LOOSE", 3, "c"),
        ],
        &[],
        NOON,
    );
    let titles = [("HOLDER", "Make the Bar Fast")];
    let (rows, _) = shown(&open, &["HOLDER"], &titles, &["typing=HOLDER"]);
    assert_eq!(
        keys(&rows),
        [
            "row:asked:HOLDER",
            "row:asked:HOLDER:1",
            "row:asked:HOLDER:2",
            "row:asked:LOOSE",
            "row:asked:LOOSE:3",
        ],
        "a seat's pains didn't follow it, oldest first"
    );
    let (on, off) = (&rows[0], &rows[3]);
    assert_eq!(
        (&on["name"], &on["side"], &on["glyph"], &on["acts"]),
        (
            &json!("Make the Bar Fast"),
            &json!([{"said": "2 open"}]),
            &Value::Null,
            &json!([{"key": "verb:more", "step": "rows"}]),
        ),
        "a seat on it said more than its hypha and its count, or Return didn't step in"
    );
    assert_eq!(
        (&on["kind"], &on["owner"]),
        (&json!("seat"), &json!("HOLDER")),
        "a seat's row didn't say it is one, or whose, which the shell talks by"
    );
    assert_eq!(
        on["drawer"]["facts"],
        json!([
            {"name": "Open", "said": "2"},
            {"name": "On It", "said": "yes"},
            {"name": "Rank", "said": "typing"},
        ])
    );
    assert_eq!(
        (&off["name"], &off["side"], &off["glyph"]),
        (
            &json!("LOOSE, a session with no quest"),
            &json!([{"said": "1 open"}, {"said": "not on it"}]),
            &json!("failed"),
        ),
        "a seat not on it didn't say so under the failed mark, or one with no hypha \
         wasn't told apart by its address"
    );
    assert_eq!(
        off["drawer"]["facts"],
        json!([{"name": "Open", "said": "1"}, {"name": "On It", "said": "no"}]),
        "a seat no rank covers still named a rank"
    );
}

#[test]
fn a_pain_says_his_words_talks_to_its_seat_and_tells_a_fix_only_where_one_is_named() {
    let said = vec![
        Pain {
            fix: Some("bar::opens_in_a_frame".to_owned()),
            held: Some("its fix isn't on this machine".to_owned()),
            ..pain("HOLDER", NOON, "the bar is slow")
        },
        Pain {
            what: "left by nobody".to_owned(),
            ..pain("", NOON, "left by nobody")
        },
    ];
    let (rows, _) = shown(&open(said, &[], NOON), &["HOLDER"], &[], &[]);
    let (named, bare) = (&rows[3], &rows[1]);
    assert_eq!(
        (
            &named["name"],
            &named["side"],
            &named["parent"],
            &named["depth"]
        ),
        (
            &json!("the bar is slow"),
            &json!([{"said": "fix named"}]),
            &json!("row:asked:HOLDER"),
            &json!(1),
        )
    );
    assert_eq!(
        (&named["kind"], &named["owner"]),
        (&json!("pain"), &json!("HOLDER")),
        "a pain's row didn't say it is one, or who answers, which the shell talks by"
    );
    assert_eq!(
        named["acts"],
        json!([
            {"key": "verb:agent:talk", "ask": {"ask": "talk", "address": "HOLDER"}},
            {"key": "verb:copy", "copy": "the bar is slow"},
        ]),
        "Return didn't talk to the seat first, with his words to copy after"
    );
    assert_eq!(
        named["drawer"]["facts"],
        json!([
            {"name": "Answered By", "said": "HOLDER, a session with no quest"},
            {"name": "Said", "said": "", "at": NOON * 1000, "as": "on"},
            {"name": "What Went Wrong", "said": "what went wrong with the bar is slow"},
            {"name": "Fix", "said": "bar::opens_in_a_frame"},
            {"name": "Waits On", "said": "its fix isn't on this machine"},
        ]),
        "a pain's drawer didn't say who answers, the day he said it, what went wrong, \
         the fix named and what it waits on"
    );
    assert_eq!(
        (&bare["side"], &bare["acts"], &bare["glyph"]),
        (
            &json!([]),
            &json!([{"key": "verb:copy", "copy": "left by nobody"}]),
            &Value::Null,
        ),
        "a pain with no fix named said something at its side, or one nobody answers \
         for offered a seat to talk to"
    );
    assert_eq!(
        bare["drawer"]["facts"],
        json!([
            {"name": "Answered By", "said": "nobody yet"},
            {"name": "Said", "said": "", "at": NOON * 1000, "as": "on"},
        ]),
        "what went wrong was told twice where it is all the ledger kept of his words"
    );
}

#[test]
fn a_must_wears_the_failed_mark_only_past_an_outside_time() {
    let ledger = [
        entry(
            "security:hole",
            "HOLDER",
            "filed by HOLDER with `cadence owe`",
            NOON - 1,
        ),
        entry(
            "security:next",
            "HOLDER",
            "filed by HOLDER with `cadence owe`",
            NOON + 1,
        ),
        entry(
            "docs:note",
            "HOLDER",
            "filed by HOLDER with `cadence owe`, with no outside time",
            NOON - 1,
        ),
    ];
    let (rows, _) = shown(&open(Vec::new(), &ledger, NOON), &["HOLDER"], &[], &[]);
    let read: Vec<(&str, &Value, &Value)> = rows[1..]
        .iter()
        .map(|row| {
            (
                row["key"].as_str().unwrap_or(""),
                &row["side"],
                &row["glyph"],
            )
        })
        .collect();
    let none = json!([{"said": "said by its session"}]);
    let past = json!([{"said": "said by its session"}, {"said": "past its time"}]);
    assert_eq!(
        read,
        [
            (
                "row:asked:HOLDER:must:security:hole",
                &past,
                &json!("failed")
            ),
            ("row:asked:HOLDER:must:security:next", &none, &Value::Null),
            ("row:asked:HOLDER:must:docs:note", &none, &Value::Null),
        ],
        "a must not yet at its outside time, or filed with none, read as past one"
    );
    assert_eq!(
        (&rows[1]["kind"], &rows[1]["drawer"]["eyebrow"]),
        (&json!("must"), &json!("owed by its session")),
    );
    // Its words are its session's: at #8227's merged head the act after
    // Return copied them for him to say as his own (its light round, F38).
    assert_eq!(
        (&rows[1]["name"], &rows[1]["acts"]),
        (
            &json!("close the hole"),
            &json!([
                {"key": "verb:agent:talk", "ask": {"ask": "talk", "address": "HOLDER"}},
                {"key": "verb:copy", "copy": "security:hole"},
            ]),
        ),
        "a must didn't copy the key its session knows it by, or copied its words"
    );
    assert_eq!(
        [
            &rows[1]["drawer"]["facts"][1],
            &rows[3]["drawer"]["facts"][1]
        ],
        [
            &json!({"name": "Must Beat", "said": "", "at": (NOON - 1) * 1000, "as": "dated"}),
            &Value::Null,
        ],
        "a must's outside time wasn't in its drawer, or one with none still gave a time"
    );
}

/// What a must copies is its session's own text, which no row showed:
/// at #8246's head he copied a key he couldn't read, line breaks and
/// all (its round, F14).
#[test]
fn a_must_shows_the_key_it_copies_on_one_line_and_copies_nothing_where_it_has_none() {
    let filed = "filed by HOLDER with `cadence owe`, with no outside time";
    let ledger = [
        entry("docs:\n  note", "HOLDER", filed, NOON),
        entry(" ", "HOLDER", filed, NOON),
    ];
    let (rows, _) = shown(&open(Vec::new(), &ledger, NOON), &["HOLDER"], &[], &[]);
    let talk = json!({"key": "verb:agent:talk", "ask": {"ask": "talk", "address": "HOLDER"}});
    let owner = json!({"label": "owner", "value": "HOLDER"});
    let read = |row: &Value| {
        (
            row["key"].clone(),
            row["acts"].clone(),
            row["drawer"]["nerd"].clone(),
        )
    };
    assert_eq!(
        [read(&rows[1]), read(&rows[2])],
        [
            (
                json!("row:asked:HOLDER:must:docs: note"),
                json!([talk, {"key": "verb:copy", "copy": "docs: note"}]),
                json!([owner, {"label": "key", "value": "docs: note"}]),
            ),
            (
                json!("row:asked:HOLDER:must:"),
                json!([talk]),
                json!([owner]),
            ),
        ],
        "a must's drawer didn't show the key it copies, on one line, or one with no key \
         copied nothing for him to say"
    );
}

/// A session chooses the owner it files a must under, as it chooses its
/// key: at #8227's merged head a must filed under a seat his order
/// covers led the list at that seat's rank (its light round, F37, F46).
#[test]
fn a_must_alone_gives_its_seat_no_rank_and_an_owner_is_read_in_one_form() {
    let filed = "filed by OTHER1 with `cadence owe`, with no outside time";
    let ledger = [
        entry("x:forged", "ranked (was other1)", filed, NOON),
        entry("x:kept", "QEST-20261126-BUSY01", filed, NOON),
    ];
    let said = vec![pain("busy01", 1, "a"), pain("BUSY01", 2, "b")];
    let open = open(said, &ledger, NOON);
    let order = ["typing=RANKED", "rooms=BUSY01"];
    let (rows, _) = shown(&open, &["BUSY01", "RANKED"], &[], &order);
    assert_eq!(
        keys(&rows),
        [
            "row:asked:BUSY01",
            "row:asked:BUSY01:1",
            "row:asked:BUSY01:2",
            "row:asked:BUSY01:must:x:kept",
            "row:asked:RANKED",
            "row:asked:RANKED:must:x:forged",
        ],
        "a seat holding only a must led by a rank he gave its address, or one seat \
         written in another case, by its hypha or with a helper was two rows"
    );
    assert_eq!(
        [
            &rows[0]["drawer"]["facts"][2],
            &rows[4]["drawer"]["facts"][2]
        ],
        [&json!({"name": "Rank", "said": "rooms"}), &Value::Null],
        "a seat with a pain of his lost its rank, or one with only a must named one"
    );
}

/// A row is kept by its key, so of two with one key the later replaces
/// the earlier unsaid (#8227's light round, F39).
#[test]
fn no_owner_as_written_lands_on_another_rows_key() {
    let said = vec![
        pain("HOLDER", 5, "his"),
        pain("holder:5", 6, "an owner written as a row inside a seat"),
        pain("holder%3A5", 9, "an owner written as that seat's own key"),
        pain("none", 7, "an owner written as nobody"),
        pain("", 8, "nobody answers this"),
    ];
    let (rows, _) = shown(&open(said, &[], NOON), &[], &[], &[]);
    let mut served = keys(&rows);
    served.sort_unstable();
    assert_eq!(
        served,
        [
            "row:asked:HOLDER",
            "row:asked:HOLDER%253A5",
            "row:asked:HOLDER%253A5:9",
            "row:asked:HOLDER%3A5",
            "row:asked:HOLDER%3A5:6",
            "row:asked:HOLDER:5",
            "row:asked:NONE",
            "row:asked:NONE:7",
            "row:asked:none",
            "row:asked:none:8",
        ],
        "an owner holding a colon, a seat's key as written, or the word none, took \
         another row's key"
    );
}

#[test]
fn a_ledger_with_a_line_torn_is_unread_and_keeps_the_last_rows() {
    assert!(
        !torn("{\"a\": 1}\n\n{\"b\": 2}\n"),
        "whole lines read as torn"
    );
    assert!(
        torn("{\"a\": 1}\n{\"b\": "),
        "a half-written line read as whole"
    );
    assert_eq!(
        unread_made(&words()),
        json!({
            "keep": true,
            "head": {
                "key": "head:asked",
                "place": "asked",
                "said": "can't read what you asked for now",
                "glyph": "failed",
                "unread": true,
                "why": "failed",
            },
        }),
        "an unread ledger's headline didn't say that it is unread, and why, as data"
    );
}

#[test]
fn his_order_is_each_rank_given_after_the_words() {
    let given = |flags: &[&str]| ranks(flags.iter().map(|flag| (*flag).to_owned()));
    let named = |order: Vec<Rank>| order.into_iter().map(|rank| rank.name).collect::<Vec<_>>();
    assert_eq!(
        given(&["--rank", "typing=A,B", "--rank", "rooms=C"]).map(named),
        Ok(vec!["typing".to_owned(), "rooms".to_owned()])
    );
    assert_eq!(
        given(&["--rank", "typing=A", "--rank", "passed over"]).map(|order| order.len()),
        Ok(2),
        "a rank that covers nothing lost its number"
    );
    assert_eq!(
        [given(&["--rank"]), given(&["--other", "x"])].map(|read| read.is_err()),
        [true, true],
        "a flag with no value, or one it doesn't take, went unsaid"
    );
}
