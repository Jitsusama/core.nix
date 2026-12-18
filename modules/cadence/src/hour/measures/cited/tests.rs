//! The uncited-lines measure's cases: times, asks and the morning note's
//! items, each backed or not, and the hour's reading of the writer's day.
//!
//! Long because each way an ask, a time or a citation is misread is a
//! case of its own, most replayed from the line that misled, built in the
//! few helpers at the top, which every case shares.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use serde_json::json;

use super::logs::said_in;
use super::{
    CITES_LAST, DAY, KEEPER, Measure, SAYS, Said, cited_ids, clock_times, gathered, uncited,
};
use crate::mesh::Sent;

const NOW: i64 = 1_795_100_000;

/// The writer's first session's log, as pi names it.
const LOG: &str = "2026-11-25T10-00-00-000Z_s1.jsonl";

/// `at` seconds as the citations and the logs write a time.
fn iso(at: i64) -> String {
    jiff::Timestamp::from_second(at)
        .expect("a time in range")
        .to_string()
}

/// A citations file of one line for each of `cites`: written at, owner,
/// message and words.
fn cited(cites: &[(i64, &str, &str, &str)]) -> String {
    cites
        .iter()
        .map(|(at, owner, msgid, item)| {
            json!({"ts": iso(*at), "owner": owner, "msgid": msgid, "item": item}).to_string()
        })
        .collect::<Vec<_>>()
        .join("\n")
}

/// Who sent each message and what it said, by its short id.
fn sent(by: &[(&str, &str, &str)]) -> BTreeMap<String, Sent> {
    by.iter()
        .map(|(id, from, text)| {
            let message = Sent {
                from: (*from).to_owned(),
                text: (*text).to_owned(),
            };
            ((*id).to_owned(), message)
        })
        .collect()
}

/// `text` said to Joel a minute before now.
fn said(text: &str) -> Vec<Said> {
    vec![Said {
        at: NOW - 60,
        text: text.to_owned(),
    }]
}

/// The measure for what was `said`, the `note` and the `cites`, with
/// WCJQSG writing.
fn judged(said: &[Said], note: &str, cites: &str, by: &BTreeMap<String, Sent>) -> Measure {
    uncited(said, note, cites, by, "WCJQSG").expect("the citations read whole")
}

#[test]
fn a_switch_time_cited_from_the_switches_cell_counts_none() {
    let line = said("Switch 1195 goes live at 12:00, worst 13:00.");
    let cites = cited(&[(
        NOW - 300,
        "16V6F4",
        "aa11bb22",
        "live at 12:00, worst 13:00",
    )]);
    let by = sent(&[("aa11bb22", "16V6F4", "Live at 12:00, at worst 13:00.")]);
    let m = judged(&line, "", &cites, &by);
    assert!(m.behind.is_empty(), "a cited time counted: {:?}", m.behind);
    assert!(m.target.is_some(), "the measure went unjudged");
}

#[test]
fn a_switch_time_backed_by_another_cell_counts_naming_who_runs_the_switches() {
    for line in ["It rides the next switch at 12:00.", "Switching at 12:00."] {
        let cites = cited(&[(NOW - 300, "80ECO2", "aa11bb22", "12:00")]);
        let m = judged(
            &said(line),
            "",
            &cites,
            &sent(&[("aa11bb22", "80ECO2", "by 12:00")]),
        );
        let shown = line.trim_end_matches('.');
        assert_eq!(
            m.behind,
            [format!(
                "{shown}, a time with no word cited from 16V6F4 · WCJQSG"
            )],
            "a switch time not from the switches' cell went uncounted"
        );
    }
}

#[test]
fn a_live_time_counts_unless_another_cell_said_it_in_what_was_cited_before_it() {
    let line = said("core.nix#6609 goes live by 13:15.");
    let by = sent(&[
        ("aa11bb22", "80ECO2", "merged by 13:15"),
        ("cc33dd44", "WCJQSG", "13:15"),
        ("ff00ff00", "80ECO2", "no time here"),
    ]);
    let backed = cited(&[(NOW - 300, "80ECO2", "aa11bb22", "13:15")]);
    assert!(
        judged(&line, "", &backed, &by).behind.is_empty(),
        "a live time another cell gave counted"
    );
    let ago = NOW - 300;
    for (owner, msgid, at, item, why) in [
        ("WCJQSG", "cc33dd44", ago, "13:15", "the writer's word"),
        ("80ECO2", "cc33dd44", ago, "13:15", "another's message"),
        ("80ECO2", "eeee0000", ago, "13:15", "no message found"),
        ("80ECO2", "ff00ff00", ago, "13:15", "words with no time"),
        ("80ECO2", "aa11bb22", NOW, "13:15", "a later citation"),
        ("80ECO2", "aa11bb22", ago, "14:00", "another time"),
        ("", "", NOW, "", "no citation"),
    ] {
        let cites = if owner.is_empty() {
            String::new()
        } else {
            cited(&[(at, owner, msgid, item)])
        };
        let m = judged(&line, "", &cites, &by);
        assert!(
            (m.now - 1.0).abs() < f64::EPSILON,
            "a live time backed by {why} wasn't counted"
        );
        assert_eq!(m.owner, "WCJQSG", "the writer doesn't answer for {why}");
    }
}

#[test]
fn a_clock_time_is_matched_whole_and_each_in_a_line_needs_citing() {
    let line = said("It goes live at 2:00, worst 3:00.");
    let by = sent(&[
        ("aa11bb22", "80ECO2", "live at 12:00"),
        ("cc33dd44", "80ECO2", "live at 2:00"),
        ("ee55ff66", "80ECO2", "at worst 3:00"),
    ]);
    let ago = NOW - 300;
    for (cites, why) in [
        (
            vec![(ago, "80ECO2", "aa11bb22", "12:00")],
            "a citation of 12:00",
        ),
        (
            vec![(ago, "80ECO2", "cc33dd44", "2:00")],
            "the first time alone",
        ),
    ] {
        let m = judged(&line, "", &cited(&cites), &by);
        assert!(
            (m.now - 1.0).abs() < f64::EPSILON,
            "a line backed by {why} wasn't counted"
        );
    }
    let both = cited(&[
        (ago, "80ECO2", "cc33dd44", "2:00"),
        (ago, "80ECO2", "ee55ff66", "3:00"),
    ]);
    assert!(
        judged(&line, "", &both, &by).behind.is_empty(),
        "a line whose every time was cited counted"
    );
}

#[test]
fn a_clock_time_is_the_same_on_twelve_or_twenty_four_hours_and_with_a_leading_naught() {
    // WCJQSG's 19:11 line gave 6:18 as 16V6F4 said 18:18, cited both ways.
    let ago = NOW - 300;
    for (line, item, told) in [
        (
            "The update is live, since 6:18.",
            "since 6:18 (18:18)",
            "live at 18:18",
        ),
        (
            "- 05:08: it was live on your laptop",
            "live 5:08",
            "live since 5:08",
        ),
    ] {
        let cites = cited(&[(ago, "16V6F4", "aa11bb22", item)]);
        let m = judged(
            &said(line),
            "",
            &cites,
            &sent(&[("aa11bb22", "16V6F4", told)]),
        );
        assert!(
            m.behind.is_empty(),
            "{line:?} cited as {item:?} from {told:?} counted: {:?}",
            m.behind
        );
    }
    let other = cited(&[(ago, "16V6F4", "aa11bb22", "6:19")]);
    let m = judged(
        &said("The update is live, since 6:18."),
        "",
        &other,
        &sent(&[("aa11bb22", "16V6F4", "live at 18:19")]),
    );
    assert!(
        (m.now - 1.0).abs() < f64::EPSILON,
        "a time a minute off was read as cited"
    );
    let morning = cited(&[(ago, "16V6F4", "aa11bb22", "05:08")]);
    let m = judged(
        &said("It went live at 5:08."),
        "",
        &morning,
        &sent(&[("aa11bb22", "16V6F4", "live at 17:08")]),
    );
    assert!(
        (m.now - 1.0).abs() < f64::EPSILON,
        "a cite of the morning's 05:08 backed an owner's 17:08"
    );
}

#[test]
fn a_time_with_no_live_word_or_a_live_word_with_no_time_is_no_timed_line() {
    let line = said("The train lands by 12:45. The fix is live now. A 3:1 vote.");
    let m = judged(&line, "", "", &BTreeMap::new());
    assert!(m.behind.is_empty(), "a line counted: {:?}", m.behind);
}

/// A time naming when something was said tells when, not a live time, so
/// only the times a line gives need citing (WCJQSG's line of 29 Nov).
#[test]
fn a_time_naming_when_something_was_said_needs_no_citation() {
    let correction = "A correction to what I said at 04:45: the budget fix won't go live \
                      at the next laptop update.";
    let m = judged(&said(correction), "", "", &BTreeMap::new());
    assert!(
        m.behind.is_empty(),
        "a time naming when something was said counted: {:?}",
        m.behind
    );
    let given = said("What I said at 04:45 holds: it goes live at 12:00.");
    let m = judged(&given, "", "", &BTreeMap::new());
    assert_eq!(
        m.behind.len(),
        1,
        "a live time given beside a time something was said went uncounted"
    );
    let cites = cited(&[(NOW - 300, "80ECO2", "aa11bb22", "12:00")]);
    let by = sent(&[("aa11bb22", "80ECO2", "live at 12:00")]);
    assert!(
        judged(&given, "", &cites, &by).behind.is_empty(),
        "a line whose live time was cited counted for when something was said"
    );
    let unsaid = said("It goes unsaid at 04:45 and live at 12:00.");
    assert!(
        !judged(&unsaid, "", &cites, &by).behind.is_empty(),
        "a time after a word only ending in a saying was read as when it was said"
    );
}

#[test]
fn a_clock_time_is_its_hour_and_minute_and_whether_either_half_of_the_day() {
    let said = "at 10:06:44 pm, then 9:05, 22:45, 09:05 a.m., 12:30 and 0:30, 12:10am, \
                not 123:45, 12:345, 1:5, 24:00 or 1:75, nor 9:05 amid, \
                then 09:05, 12:30 pm, 9:05 P.M., 10:45\u{202f}PM and 7:15 AM";
    let read: Vec<(u32, u32, bool)> = clock_times(said)
        .iter()
        .map(|c| (c.hour, c.minute, c.dial))
        .collect();
    assert_eq!(
        read,
        [
            (22, 6, false),
            (9, 5, true),
            (22, 45, false),
            (9, 5, false),
            (12, 30, true),
            (0, 30, false),
            (0, 10, false),
            (9, 5, true),
            (9, 5, false),
            (12, 30, false),
            (21, 5, false),
            (22, 45, false),
            (7, 15, false),
        ],
        "a clock time read wrong"
    );
}

#[test]
fn two_times_twelve_hours_apart_are_one_only_when_one_is_on_the_dial() {
    let first = |text: &str| {
        *clock_times(text)
            .first()
            .unwrap_or_else(|| panic!("{text} read as no clock time"))
    };
    let one = |a: &str, b: &str| first(a).is(&first(b));
    for (a, b) in [
        ("10:45", "22:45"),
        ("22:45", "10:45"),
        ("12:30", "0:30"),
        ("9:05", "9:05"),
        ("09:05", "9:05"),
        ("9:05", "9:05 a.m"),
        ("22:45", "10:45\nAm I late?"),
    ] {
        assert!(one(a, b), "{a} wasn't taken as {b}");
    }
    for (a, b) in [
        ("22:45", "10:45 am"),
        ("10:45 am", "22:45"),
        ("10:45 pm", "10:45 am"),
        ("00:30", "12:30 pm"),
        ("10:45", "10:15"),
        ("09:05", "21:05"),
        ("21:05", "09:05"),
        ("10:45", "11:45"),
        ("10:45", "9:45"),
        ("22:45", "10:45 A.M"),
        ("22:45", "10:45 a.m."),
    ] {
        assert!(!one(a, b), "{a} was taken as {b}");
    }
}

#[test]
fn a_time_said_on_a_12_hour_clock_is_backed_by_its_owner_s_24_hour_one() {
    let line = said("Its owner now says it goes live about 10:45.");
    let by = sent(&[
        ("aa11bb22", "16V6F4", "goes live about 22:45"),
        ("cc33dd44", "16V6F4", "goes live about 22:15"),
    ]);
    let ago = NOW - 300;
    let backed = cited(&[(ago, "16V6F4", "aa11bb22", "live about 22:45")]);
    assert!(
        judged(&line, "", &backed, &by).behind.is_empty(),
        "10:45 wasn't taken as the 22:45 its owner gave"
    );
    let other = cited(&[(ago, "16V6F4", "cc33dd44", "live about 22:15")]);
    assert!(
        (judged(&line, "", &other, &by).now - 1.0).abs() < f64::EPSILON,
        "10:45 was taken as backed by a citation of 22:15"
    );
}

#[test]
fn a_dial_time_is_backed_only_where_the_citation_and_its_message_give_one_half() {
    let line = said("Its owner now says it goes live about 10:45.");
    let by = sent(&[("aa11bb22", "16V6F4", "goes live about 22:45")]);
    let ago = NOW - 300;
    let morning = cited(&[(ago, "16V6F4", "aa11bb22", "live about 10:45 am")]);
    assert!(
        (judged(&line, "", &morning, &by).now - 1.0).abs() < f64::EPSILON,
        "a citation of the morning backed a line by a message of the evening"
    );
    let evening = cited(&[(ago, "16V6F4", "aa11bb22", "live about 10:45 pm")]);
    assert!(
        judged(&line, "", &evening, &by).behind.is_empty(),
        "a citation of the evening didn't back a line by a message of the evening"
    );
}

#[test]
fn a_time_after_a_p_m_in_the_same_line_is_still_judged() {
    let by = sent(&[("aa11bb22", "16V6F4", "live at 22:45")]);
    let only_first = cited(&[(NOW - 300, "16V6F4", "aa11bb22", "live at 22:45")]);
    for text in [
        "It went live at 10:45 p.m. and then 23:30 for the rest.",
        "It went live at 10:45 P.M. and then 23:30 for the rest.",
        "It went live at 10:45 pm. and then 23:30 for the rest.",
        "It went live at 10:45pm. and then 23:30 for the rest.",
    ] {
        assert!(
            (judged(&said(text), "", &only_first, &by).now - 1.0).abs() < f64::EPSILON,
            "the 23:30 after the half in {text:?} went unjudged, read as a sentence of its own"
        );
    }
}

#[test]
fn a_sentence_ending_at_a_half_of_the_day_ends_before_a_capital() {
    let by = sent(&[("aa11bb22", "16V6F4", "live at 22:45")]);
    let cites = cited(&[(NOW - 300, "16V6F4", "aa11bb22", "live at 22:45")]);
    for text in [
        "The fix merged at 9:00 a.m. It goes live at 22:45.",
        "The train lands by 9:00 a.m. The fix is live now.",
        "The review was at 9:00 AM. It goes live at 22:45.",
        // Before a quote or a bracket the half's stop ends its sentence too.
        "The review was at 9:00 a.m. \"It goes live at 22:45,\" said its owner.",
        "The review was at 9:00 a.m. (It goes live at 22:45.)",
    ] {
        let m = judged(&said(text), "", &cites, &by);
        assert!(
            m.behind.is_empty(),
            "a time in the sentence before {text:?}'s live one was judged with it: {:?}",
            m.behind
        );
    }
    for (text, ask) in [
        (
            "It goes live at 10:45 p.m. Please approve the Chrome flag.",
            "Please approve the Chrome flag",
        ),
        (
            "The call is at 10 a.m. Could you approve the Chrome flag?",
            "Could you approve the Chrome flag",
        ),
        (
            "It goes live at 10:45 p.m. **Please approve the Chrome flag.**",
            "Please approve the Chrome flag",
        ),
    ] {
        let m = judged(&said(text), "", &cites, &by);
        assert_eq!(
            m.behind,
            [format!("{ask}, an ask citing no owner's word · WCJQSG")],
            "the ask after a half of the day in {text:?} went uncounted"
        );
    }
    // Before a digit the half's stop closes the half alone, so the time
    // before it is judged with the live one after.
    let line = said("The fix merged at 9:00 a.m. 2 hours on, it goes live at 22:45.");
    assert_eq!(
        judged(&line, "", &cites, &by).behind,
        [
            "The fix merged at 9:00 a.m. 2 hours on, ..., a time with no word cited from its owner \
          · WCJQSG"
        ],
        "a half's stop before a digit ended its sentence, or its times weren't judged as one \
         (#6959's round, F177)"
    );
}

#[test]
fn a_24_hour_line_is_not_backed_by_an_owner_s_dial_time() {
    let line = said("It goes live at 21:05.");
    let by = sent(&[("aa11bb22", "16V6F4", "goes live at 9:05")]);
    let cites = cited(&[(NOW - 300, "16V6F4", "aa11bb22", "live at 9:05")]);
    assert!(
        (judged(&line, "", &cites, &by).now - 1.0).abs() < f64::EPSILON,
        "an owner's 9:05 on the dial backed a line to Joel of 21:05"
    );
}

#[test]
fn a_line_s_half_must_be_given_by_both_its_citation_and_its_message() {
    let ago = NOW - 300;
    for (line, quoted, message, why) in [
        (
            "It goes live at 10:45 am.",
            "live at 10:45",
            "live at 22:45",
            "a message of the evening backed a line of the morning",
        ),
        (
            "It goes live at 10:45 am.",
            "live at 22:45",
            "live at 10:45",
            "a citation of the evening backed a line of the morning",
        ),
    ] {
        let by = sent(&[("aa11bb22", "16V6F4", message)]);
        let cites = cited(&[(ago, "16V6F4", "aa11bb22", quoted)]);
        assert!(
            (judged(&said(line), "", &cites, &by).now - 1.0).abs() < f64::EPSILON,
            "{why}"
        );
    }
}

#[test]
fn a_24_hour_time_is_not_backed_by_its_owner_s_time_twelve_hours_off() {
    let line = said("Its owner now says it goes live about 22:45.");
    let by = sent(&[("aa11bb22", "16V6F4", "goes live about 10:45 am")]);
    let stale = cited(&[(NOW - 300, "16V6F4", "aa11bb22", "live about 10:45 am")]);
    assert!(
        (judged(&line, "", &stale, &by).now - 1.0).abs() < f64::EPSILON,
        "22:45 was taken as backed by the morning's 10:45"
    );
}

#[test]
fn each_ask_of_joel_counts_unless_a_citation_s_words_are_all_in_it() {
    let text = "These need you:\n- Approve the Chrome flag.\n- Say which slot suits.\n\n\
                Other words here. Could you log in to the VPN?\n\
                **Blocked:** one thing left.\n1. Sign the form.\n2) Pick a name.\nIt waits.\n\
                - A list after.\n- Could you check the lock?\nShould I ship it or hold it?\n\
                I don't need you for anything:\n- All is well.";
    let cites = cited(&[
        (NOW - 300, "FCKPWX", "aa11bb22", "chrome flag"),
        (NOW - 300, "5HJZ8Z", "cc33dd44", "sign the form"),
        (NOW - 300, "5HJZ8Z", "eeee0000", ""),
        (NOW - 300, "5HJZ8Z", "eeee0000", "name"),
    ]);
    let by = sent(&[
        ("aa11bb22", "FCKPWX", "the Chrome flag"),
        ("cc33dd44", "OTHER1", "sign the form"),
        ("eeee0000", "5HJZ8Z", "a name"),
    ]);
    let m = judged(&said(text), "", &cites, &by);
    let asks = [
        "Say which slot suits",
        "Could you log in to the VPN",
        "Sign the form",
        "Pick a name",
        "Could you check the lock",
        "Should I ship it or hold it",
    ];
    let expected: Vec<String> = asks
        .iter()
        .map(|ask| format!("{ask}, an ask citing no owner's word · WCJQSG"))
        .collect();
    assert_eq!(
        m.behind, expected,
        "the asks backed, unbacked or no asks at all were read wrong"
    );
}

#[test]
fn labelled_descriptions_nested_points_and_a_need_denied_are_no_asks() {
    // On 28 November a backlog answer's labelled points ("**Scale:** the
    // views handle thousands of machines") counted as five asks citing no
    // owner, which hid the real misses among them (WCJQSG, e6766596).
    let text = "Nothing here needs you; the backlog by value:\n\
                - **Scale:** the views handle thousands of machines.\n\
                - **Why:** it's your biggest daily frustration.\n\n\
                These need you:\n\
                - Approve the Chrome flag.\n  - **Value:** less hunting.\n  - with a note under it\n\
                - **Small fixes:** no stuck text in the footer.\n\
                - **The flag:** could you turn it on?\n\
                - **Decision:** keep the dock or drop it.\n\
                - Your call: the old bar or the new.\n\
                - Say which slot suits.";
    let m = judged(&said(text), "", "", &BTreeMap::new());
    // A label naming a decision asks one, whatever follows it (#7485's
    // fourth round, F109, F116).
    let asks = [
        "Approve the Chrome flag",
        "The flag:** could you turn it on",
        "Decision:** keep the dock or drop it",
        "Your call: the old bar or the new",
        "Say which slot suits",
    ];
    let expected: Vec<String> = asks
        .iter()
        .map(|ask| format!("{ask}, an ask citing no owner's word · WCJQSG"))
        .collect();
    assert_eq!(
        m.behind, expected,
        "a labelled description, a nested point or a list under a need denied was read \
         as an ask, or an ask under a need was missed"
    );
}

#[test]
fn a_need_after_a_comma_heads_its_list_and_a_labelled_question_asks() {
    // A denial before a comma, as "No rush, but", isn't the need's; and a
    // point asking a question past its label asks (#7485's round, F2, F3).
    let text = "No rush, but these need you:\n\
                - Approve the Chrome flag.\n\
                - Pick a slot: 12:00 or 14:00?\n\
                - Scale: the views handle thousands of machines.";
    let m = judged(&said(text), "", "", &BTreeMap::new());
    let asks = ["Approve the Chrome flag", "Pick a slot: 12:00 or 14:00"];
    let expected: Vec<String> = asks
        .iter()
        .map(|ask| format!("{ask}, an ask citing no owner's word · WCJQSG"))
        .collect();
    assert_eq!(
        m.behind, expected,
        "a need after a comma headed nothing, or a labelled question wasn't an ask"
    );
}

#[test]
fn a_need_is_denied_only_by_a_word_denying_it() {
    // A "can't" about something else, or a denial before a dash, is no
    // denial of the need; a denial just before it, or a "nothing" or a
    // "none" in its clause, is (#7485's second round, F37, F43, F44).
    let text = "These can't wait and need you:\n\
                - Approve the flag.\n\n\
                Two I can't settle alone need you:\n\
                - Pick the slot.\n\n\
                No rush - these need you:\n\
                - Sign the form.\n\n\
                There's nothing here that needs you:\n\
                - The views moved left.\n\n\
                This doesn't really need you:\n\
                - The footer text is fixed.\n\n\
                None of these need you:\n\
                - The lock moved.\n\n\
                These have no owner and need you:\n\
                - Merge the fix.\n\n\
                These do not need you:\n\
                - The bar moved.\n\n\
                I'll never need you for these:\n\
                - The logs rotated.\n\n\
                Fixes with no owner need you:\n\
                - Merge the patch.\n\n\
                Nothing yet needs you:\n\
                - The bar moved again.\n\n\
                None of the fixes and docs need you:\n\
                - The docs moved.\n\n\
                This doesn\u{2019}t need you:\n\
                - The cache cleared.";
    let m = judged(&said(text), "", "", &BTreeMap::new());
    // A "no" past the clause's opening is about something else, an "and"
    // or a "yet" after a denial opening it joins no other clause, and a
    // curly apostrophe denies as a straight one does (#7485's third and
    // fourth rounds, F64, F97, F102, F108, F115).
    let asks = [
        "Approve the flag",
        "Pick the slot",
        "Sign the form",
        "Merge the fix",
        "Merge the patch",
    ];
    let expected: Vec<String> = asks
        .iter()
        .map(|ask| format!("{ask}, an ask citing no owner's word · WCJQSG"))
        .collect();
    assert_eq!(
        m.behind, expected,
        "a need was taken as denied by a word about something else, or a denied one \
         headed its list"
    );
}

#[test]
fn asks_past_a_dash_a_so_a_label_or_a_nested_point_are_read() {
    // A dash of any kind ends a denial's clause, as a "so" does; an n't
    // word denies only just before the need or across a word like
    // "really", never a verb such as "apply"; a label naming an ask, or
    // one an order follows, asks; and an ask in a point not taken whole is
    // read as anywhere else (#7485's fifth round, F131 to F135, F143,
    // F145, F158, F160; sixth, F166).
    let text = "No rush \u{2014} these need you:\n\
                - Approve the flag.\n\n\
                Nothing else is urgent \u{2013} these need you:\n\
                - Pick the slot.\n\n\
                Things I couldn't fix need you:\n\
                - Sign the form.\n\n\
                Two that can't wait need you:\n\
                - Merge the fix.\n\n\
                Patches I couldn't apply need you:\n\
                - Take the hotfix.\n\n\
                No other cell can merge these so they need you:\n\
                - Merge the patch.\n\n\
                These need you:\n\
                - **Ask:** turn the flag on.\n\
                - Next step: approve the Chrome flag.\n\
                - Merge: #7367 into main.\n\
                - **Scale:** the views moved. Please say which slot suits.\n\
                - Tasks: the logs rotated.\n\
                - Value: could you merge it.\n\
                - Two fixes:\n  - Please merge #7367.\n  - the docs moved";
    let m = judged(&said(text), "", "", &BTreeMap::new());
    let asks = [
        "Approve the flag",
        "Pick the slot",
        "Sign the form",
        "Merge the fix",
        "Take the hotfix",
        "Merge the patch",
        "Ask:** turn the flag on",
        "Next step: approve the Chrome flag",
        "Merge: #7367 into main",
        "Please say which slot suits",
        "Value: could you merge it",
        "Two fixes",
        "Please merge #7367",
    ];
    let expected: Vec<String> = asks
        .iter()
        .map(|ask| format!("{ask}, an ask citing no owner's word · WCJQSG"))
        .collect();
    assert_eq!(
        m.behind, expected,
        "a need was read as denied across a dash, a so or a word about something else, \
         or an ask past a label or in a nested point was missed"
    );
}

#[test]
fn plain_labelled_descriptions_are_no_asks_but_one_asking_after_its_label_is() {
    // WCJQSG's own backlog lines of 28 November, its labels unbolded
    // (d564e06d): asks restated, not asks or dates.
    let text = "These need you:\n\
                - Scale: the views handle thousands of machines, not about a hundred.\n\
                - The local web pages: they're useful and fast instead of messy and slow. \
                You called one useless.\n\
                - Small fixes: no stuck text in the footer, and old trees and quests are \
                cleaned up.\n\
                - Value: less hunting, and you act wherever you already are.\n\
                - Value: your own work stays smooth however many agents run.\n\
                - Why: it's your biggest daily frustration, and it decides the rest.\n\
                - The flag: could you turn it on?\n\
                - 12:00 suits, or say another.";
    let m = judged(&said(text), "", "", &BTreeMap::new());
    let asks = [
        "The flag: could you turn it on",
        "12:00 suits, or say another",
    ];
    let expected: Vec<String> = asks
        .iter()
        .map(|ask| format!("{ask}, an ask citing no owner's word · WCJQSG"))
        .collect();
    assert_eq!(
        m.behind, expected,
        "a plain labelled description was read as an ask, or one asking after its label or \
         a point opening with a time was missed"
    );
}

#[test]
fn a_line_both_timing_and_asking_counts_once() {
    let line = said("Can you check it goes live at 12:00?");
    let m = judged(&line, "", "", &BTreeMap::new());
    assert_eq!(
        m.behind,
        ["Can you check it goes live at 12:00, a time with no word cited from its owner · WCJQSG"],
        "one sentence was counted as two lines"
    );
}

const NOTE: &str = "## Overnight Into Wednesday\n\n\
    For your reading, a summary.\n\
    - Not an item.\n\n\
    **For you this morning (updated 10:31 am):**\n\n\
    - Pick a slot. <!-- owner: FCKPWX 6c213a39 -->\n\
    - Say yes\n  to the plan. <!-- owner: WCJQSG 11112222 -->\n\
    - Look at it. <!-- owner: FCKPWX 99999999 -->\n\
    1. Read this.\n\
    - Choose one. <!-- owner: 5HJZ8Z 33334444 -->\n  - with a note under it\n\n\
    **Earlier this morning, now settled:**\n\
    - An old item.\n";

#[test]
fn each_item_put_to_joel_names_a_message_its_owner_sent() {
    let by = sent(&[
        ("6c213a39", "FCKPWX", ""),
        ("11112222", "WCJQSG", ""),
        ("99999999", "5HJZ8Z", ""),
        ("33334444", "5HJZ8Z", ""),
    ]);
    let m = judged(&[], NOTE, "", &by);
    assert_eq!(
        m.behind,
        [
            "for you this morning: Say yes to the plan, naming no owner's message · WCJQSG",
            "for you this morning: Look at it, naming no owner's message · WCJQSG",
            "for you this morning: Read this, naming no owner's message · WCJQSG",
        ],
        "the items backed, unbacked, settled or under another heading were read wrong"
    );
}

#[test]
fn an_indented_list_is_read_item_by_item_with_its_points_carrying_each_on() {
    let note = "**For you:**\n  - Pick one.\n    - the first\n    - the second\n  - Read it.\n";
    let m = judged(&[], note, "", &BTreeMap::new());
    assert_eq!(
        m.behind,
        [
            "for you this morning: Pick one. - the first - the second, naming no owner's message \
             · WCJQSG",
            "for you this morning: Read it, naming no owner's message · WCJQSG",
        ],
        "an indented list was read as none, or its points as items of their own"
    );
}

#[test]
fn words_leading_into_the_list_are_passed_over_and_words_with_no_list_are_unread() {
    let note = "**For you:**\nTwo calls today:\n- Pick one.\n- Read it.\n**Later:**\n- Not one.\n";
    let m = judged(&[], note, "", &BTreeMap::new());
    assert_eq!(
        m.behind,
        [
            "for you this morning: Pick one, naming no owner's message · WCJQSG",
            "for you this morning: Read it, naming no owner's message · WCJQSG",
        ],
        "words leading into the list hid it, or the next part was read into it"
    );
    let said = uncited(
        &[],
        "**For you:**\nNothing urgent, see below.\n",
        "",
        &BTreeMap::new(),
        "WCJQSG",
    );
    assert_eq!(
        said.expect_err("words with no list were read as nothing put to him"),
        "the morning note's \"For you\" holds words but no list",
        "words with no list weren't said unread, with why"
    );
    let labelled = uncited(
        &[],
        "**For you:**\nNothing for you today.\n\nOvernight:\n- Built the thing.\n",
        "",
        &BTreeMap::new(),
        "WCJQSG",
    );
    assert_eq!(
        labelled.expect_err("the next part's list was read as put to him"),
        "the morning note's \"For you\" holds words but no list",
        "a plain label opening the next part was passed over as a lead-in"
    );
    let empty = judged(
        &[],
        "**For you:**\n\n## Overnight\n- Not one.\n",
        "",
        &BTreeMap::new(),
    );
    assert!(
        empty.behind.is_empty(),
        "an empty part read the next part's list as his: {empty:?}"
    );
}

#[test]
fn a_bold_line_or_words_on_the_opener_with_no_list_are_unread_not_nothing_for_him() {
    let read = |note: &str| uncited(&[], note, "", &BTreeMap::new(), "WCJQSG");
    let bold = read("**For you:**\n**Two calls today:**\n- Pick one.\n");
    assert_eq!(
        bold.expect_err("a bold lead-in was read as nothing put to him"),
        "the morning note's \"For you\" opens on a bold line that can't be told from the \
         next part",
        "a bold line after the opener wasn't said unread, with why"
    );
    let inline = read("**For you:** approve it <!-- owner: 16V6F4 aa11bb22 -->\n## Later\n");
    assert_eq!(
        inline.expect_err("words on the opener were read as nothing put to him"),
        "the morning note's \"For you\" holds words but no list",
        "words on the opener with no list weren't said unread, with why"
    );
    let timed = judged(
        &[],
        "**For you this morning (updated 10:31 am):**\nTwo calls:\n- Pick one.\n",
        "",
        &BTreeMap::new(),
    );
    assert_eq!(
        timed.behind,
        ["for you this morning: Pick one, naming no owner's message · WCJQSG"],
        "a time in the opener was read as words leading into the list"
    );
}

#[test]
fn only_the_messages_cited_are_asked_of_the_mesh() {
    let cites = cited(&[(NOW, "80ECO2", "aa11bb22", "12:00")]);
    assert_eq!(
        cited_ids(&cites, NOTE)
            .expect("the citations read whole")
            .into_iter()
            .collect::<Vec<_>>(),
        ["11112222", "33334444", "6c213a39", "99999999", "aa11bb22"],
        "a message cited was missed, or one not cited asked for"
    );
}

/// One assistant entry of a session log, saying `text` at `at`.
fn entry(at: i64, text: &str) -> String {
    json!({"type": "message", "timestamp": iso(at), "message": {"role": "assistant",
        "content": [{"type": "text", "text": text}]}})
    .to_string()
}

/// The mesh folder of the machine at `root`.
fn mesh_of(root: &Path) -> PathBuf {
    root.join("state/pi/agentic-harness.pi/mesh-workflow")
}

/// A machine at `root` whose mesh has the writer's presence and the
/// message `aa11bb22` from 16V6F4 sent at `sent_at`, and whose pi logs,
/// under `logs`, hold the writer saying a switch time a minute ago and
/// another over a day ago.
fn machine(root: &Path, sent_at: i64) {
    let mesh = mesh_of(root);
    fs::create_dir_all(mesh.join("messages")).expect("the messages folder is made");
    fs::create_dir_all(mesh.join("presence")).expect("the presence folder is made");
    let presence = json!({"session": "s1", "addresses": ["WCJQSG"], "state": "busy", "at": "1"});
    fs::write(mesh.join("presence/s1.json"), presence.to_string()).expect("presence is written");
    let id = format!("{}-16V6F4-1-aa11bb22", sent_at * 1000);
    let message = json!({"v": 1, "id": id, "at": iso(sent_at), "from": "16V6F4",
        "to": ["@WCJQSG"], "intent": "fyi", "text": "live at 12:00", "pid": 1});
    let written = mesh.join(format!("messages/{id}.json"));
    fs::write(written, message.to_string()).expect("the message is written");
    let logs = root.join("logs/--work--");
    fs::create_dir_all(&logs).expect("the logs folder is made");
    let log = [
        entry(NOW - DAY - 60, "Switch 1194 is live at 10:06."),
        json!({"type": "message", "timestamp": iso(NOW - 90),
            "message": {"role": "user", "content": "hi"}})
        .to_string(),
        entry(NOW - 60, "Switch 1195 goes live at 12:00."),
    ];
    fs::write(logs.join(LOG), log.join("\n")).expect("the log is written");
}

/// Writes `text` as `name` in the mission folder of the machine at `root`.
fn write_mission(root: &Path, name: &str, text: &str) {
    let mission = root.join("state/mission");
    fs::create_dir_all(&mission).expect("the mission folder is made");
    fs::write(mission.join(name), text).expect("the mission file is written");
}

/// Cites 16V6F4's message `aa11bb22` for 12:00 on the machine at `root`.
fn cite_the_switch(root: &Path) {
    let cites = cited(&[(NOW - 300, "16V6F4", "aa11bb22", "12:00")]);
    write_mission(root, "cited.jsonl", &cites);
}

fn read_at(root: &Path) -> Result<Measure, String> {
    gathered(
        root,
        &root.join("state"),
        &root.join("logs"),
        NOW,
        "2026-11-25",
        "WCJQSG",
    )
    .and_then(|(cited, _)| cited)
}

fn read_machine(root: &Path) -> Measure {
    read_at(root).unwrap_or_else(|why| panic!("a whole machine read unread: {why}"))
}

#[test]
fn the_hour_reads_the_writer_s_last_day_and_the_cell_it_cites() {
    let root = tempfile::tempdir().expect("a scratch folder");
    machine(root.path(), NOW - 600);
    assert_eq!(
        read_machine(root.path()).behind,
        ["Switch 1195 goes live at 12:00, a time with no word cited from 16V6F4 · WCJQSG"],
        "with no citations written, only the last day's line counted"
    );
    cite_the_switch(root.path());
    assert!(
        read_machine(root.path()).behind.is_empty(),
        "a line cited from the switches' cell counted"
    );
}

#[test]
fn the_hour_keeps_what_the_writer_s_logs_said_and_says_what_reading_them_cost() {
    let root = tempfile::tempdir().expect("a scratch folder");
    machine(root.path(), NOW - 600);
    read_machine(root.path());
    let kept = fs::read_to_string(root.path().join("lines-said.json"))
        .expect("nothing was kept of the writer's logs in cadence's folder");
    assert!(
        kept.contains(LOG),
        "what was kept names no log of the writer's: {kept}"
    );
    let line = crate::hour::reads::said();
    assert!(
        line.contains("the writer's logs "),
        "the hour's line of its reads leaves out the writer's logs: {line}"
    );
}

#[test]
fn the_morning_note_is_read_from_the_mission_folder() {
    let root = tempfile::tempdir().expect("a scratch folder");
    machine(root.path(), NOW - 600);
    cite_the_switch(root.path());
    let note = "**For you:**\n- Try it. <!-- owner: 16V6F4 aa11bb22 -->\n- And this.\n";
    write_mission(root.path(), "morning-2026-11-25.md", note);
    assert_eq!(
        read_machine(root.path()).behind,
        ["for you this morning: And this, naming no owner's message · WCJQSG"],
        "today's note wasn't read, or its cited item counted"
    );
}

#[test]
fn every_session_the_writer_went_by_is_read() {
    let root = tempfile::tempdir().expect("a scratch folder");
    machine(root.path(), NOW - 600);
    let presence = json!({"session": "s2", "addresses": ["WCJQSG"], "state": "busy", "at": "2"});
    let mesh = mesh_of(root.path());
    fs::write(mesh.join("presence/s2.json"), presence.to_string()).expect("presence is written");
    let logs = root.path().join("logs/--elsewhere--");
    fs::create_dir_all(&logs).expect("the logs folder is made");
    let log = entry(NOW - 30, "It goes live at 14:00.");
    fs::write(logs.join("2026-11-25T11-00-00-000Z_s2.jsonl"), log).expect("the log is written");
    assert!(
        (read_machine(root.path()).now - 2.0).abs() < f64::EPSILON,
        "a line from the session before the writer's restart was left out"
    );
}

#[test]
fn a_long_log_is_read_from_where_the_day_starts() {
    let root = tempfile::tempdir().expect("a scratch folder");
    let log = root.path().join(LOG);
    let mut lines: Vec<String> = (0..4320)
        .map(|n| entry(NOW - 3 * DAY + n * 60, "Nothing to say here at all."))
        .collect();
    lines.insert(10, "{\"assistant\": torn".to_owned());
    fs::write(&log, lines.join("\n")).expect("the log is written");
    let said = said_in(&log, NOW - DAY, NOW).expect("the day after the torn line reads whole");
    assert_eq!(said.len(), 1439, "the day's entries weren't each read once");
    assert!(
        said.iter().all(|s| s.at > NOW - DAY),
        "an entry from before the day was read"
    );
}

#[test]
fn a_torn_line_amid_the_day_leaves_the_log_unread_but_one_still_being_written_doesn_t() {
    let root = tempfile::tempdir().expect("a scratch folder");
    let log = root.path().join(LOG);
    let amid = [
        entry(NOW - 90, "First."),
        "{\"assistant\": torn".to_owned(),
        entry(NOW - 30, "Last."),
    ];
    fs::write(&log, amid.join("\n")).expect("the log is written");
    assert!(
        said_in(&log, NOW - DAY, NOW).is_err(),
        "a torn line amid the day read as whole"
    );
    let untimed = [
        entry(NOW - 90, "First."),
        "{\"assistant\": torn".to_owned(),
        "not a line of the log's at all".to_owned(),
    ];
    fs::write(&log, untimed.join("\n")).expect("the log is written");
    assert!(
        said_in(&log, NOW - DAY, NOW).is_err(),
        "a torn line amid the day, with only lines of no time after it, read as whole"
    );
    let last = [entry(NOW - 90, "First."), "{\"assistant\": to".to_owned()];
    fs::write(&log, last.join("\n")).expect("the log is written");
    assert_eq!(
        said_in(&log, NOW - DAY, NOW).ok().map(|said| said.len()),
        Some(1),
        "a last line still being written left the log unread"
    );
}

#[test]
fn a_torn_line_from_before_the_day_is_passed_over_once_a_later_line_dates_it() {
    let root = tempfile::tempdir().expect("a scratch folder");
    let log = root.path().join(LOG);
    let resumed = [
        entry(NOW - DAY - 120, "Before the crash."),
        "{\"assistant\": torn".to_owned(),
        "not a line of the log's at all".to_owned(),
        entry(NOW - DAY - 60, "Resumed."),
        entry(NOW - 30, "Today."),
    ];
    fs::write(&log, resumed.join("\n")).expect("the log is written");
    let said = said_in(&log, NOW - DAY, NOW).map(|said| said.len());
    assert_eq!(
        said.ok(),
        Some(1),
        "a torn line written before the day left the log unread for good"
    );
}

#[test]
fn a_torn_line_amid_the_day_isnt_dated_by_an_older_entry_that_isnt_a_message() {
    let root = tempfile::tempdir().expect("a scratch folder");
    let log = root.path().join(LOG);
    let header = json!({"type": "session", "timestamp": iso(NOW - 3 * DAY)});
    let resumed = [
        entry(NOW - 90, "First."),
        "{\"assistant\": torn".to_owned(),
        header.to_string(),
        entry(NOW - 30, "Last."),
    ];
    fs::write(&log, resumed.join("\n")).expect("the log is written");
    assert!(
        said_in(&log, NOW - DAY, NOW).is_err(),
        "a session header's older time dated a torn line amid the day"
    );
}

#[test]
fn a_message_sent_before_citations_reach_backs_nothing() {
    let root = tempfile::tempdir().expect("a scratch folder");
    machine(root.path(), NOW - CITES_LAST - 60);
    cite_the_switch(root.path());
    assert!(
        (read_machine(root.path()).now - 1.0).abs() < f64::EPSILON,
        "a message too old to look for read as backing the line"
    );
}

#[test]
fn a_message_whose_name_and_body_name_different_senders_backs_nothing() {
    let root = tempfile::tempdir().expect("a scratch folder");
    machine(root.path(), NOW - 600);
    let id = format!("{}-16V6F4-1-aa11bb22", (NOW - 600) * 1000);
    let forged = json!({"v": 1, "id": id, "at": iso(NOW - 600), "from": "WCJQSG",
        "to": ["@WCJQSG"], "intent": "fyi", "text": "live at 12:00", "pid": 1});
    let written = mesh_of(root.path()).join(format!("messages/{id}.json"));
    fs::write(written, forged.to_string()).expect("the message is written");
    cite_the_switch(root.path());
    assert!(
        (read_machine(root.path()).now - 1.0).abs() < f64::EPSILON,
        "a message named for 16V6F4 but sent by the writer backed its line"
    );
}

#[test]
fn a_citation_line_that_can_t_be_read_is_said_by_its_line_and_what_it_lacks() {
    let root = tempfile::tempdir().expect("a scratch folder");
    machine(root.path(), NOW - 600);
    let good = cited(&[(NOW - 300, "16V6F4", "aa11bb22", "12:00")]);
    let bad = "{\"ts\": \"not a time\"}";
    let zoneless = good.replace('Z', "");
    let ownerless = good.replace("\"owner\"", "\"who\"");
    for (text, line, why) in [
        (
            format!("{bad}\n{good}\n"),
            1,
            "its ts not a time with its zone",
        ),
        (
            format!("{good}\n\n{bad}\n"),
            3,
            "its ts not a time with its zone",
        ),
        (
            format!("{zoneless}\n{good}\n"),
            1,
            "its ts not a time with its zone",
        ),
        // As WCJQSG's cited.jsonl gave lines 316 to 318 on 28 November.
        (
            format!(
                "{{\"ts\": \"2026-11-28T00:01\", \"owner\": \"16V6F4\", \"msgid\": \
                 \"aa11bb22\", \"item\": \"12:00\"}}\n{good}\n"
            ),
            1,
            "its ts not a time with its zone",
        ),
        (format!("{ownerless}\n{good}\n"), 1, "its owner not text"),
        (format!("{{\n{good}\n"), 1, "not JSON"),
    ] {
        write_mission(root.path(), "cited.jsonl", &text);
        let m =
            read_at(root.path()).unwrap_or_else(|why| panic!("a bad citation read unread: {why}"));
        assert!(
            m.says.ends_with(&format!(
                "(1 line of cited.jsonl can't be read, backing nothing; the first, line {line}, \
                 {why})"
            )),
            "a citation that can't be read went unsaid, or not by its line: {}",
            m.says
        );
        assert!(
            m.now.abs() < f64::EPSILON,
            "a citation beside one that can't be read no longer backed its line: {:?}",
            m.behind
        );
    }
}

#[test]
fn what_can_t_be_read_leaves_the_measure_unjudged_saying_why() {
    let root = tempfile::tempdir().expect("a scratch folder");
    let unread = |root: &Path| read_at(root).err().unwrap_or_default();
    assert_eq!(
        unread(root.path()),
        "no mesh messages folder here",
        "a machine with no mesh wasn't said unread"
    );
    machine(root.path(), NOW - 600);
    let mission = root.path().join("state/mission");
    write_mission(root.path(), "cited.jsonl", "");
    write_mission(
        root.path(),
        "morning-2026-11-25.md",
        "## Today\n- An item.\n",
    );
    assert_eq!(
        unread(root.path()),
        "the morning note has no line opening \"For you\"",
        "a morning note in another shape was read as putting nothing to Joel"
    );
    // Questions-answered reads none of the citations, so stays judged
    // (#7485's fourth round, F98).
    let questions = gathered(
        root.path(),
        &root.path().join("state"),
        &root.path().join("logs"),
        NOW,
        "2026-11-25",
        "WCJQSG",
    )
    .map(|(_, questions)| questions.target);
    assert_eq!(
        questions,
        Ok(Some(0.0)),
        "questions-answered went unread with the morning note"
    );
    fs::remove_file(mission.join("morning-2026-11-25.md")).expect("the note is removed");
    fs::remove_file(mission.join("cited.jsonl")).expect("the citations are removed");
    fs::create_dir(mission.join("cited.jsonl")).expect("a folder stands in for the citations");
    assert!(
        unread(root.path()).contains("cited.jsonl can't be read: "),
        "citations there but unreadable weren't said unread"
    );
    fs::remove_dir(mission.join("cited.jsonl")).expect("the folder is removed");
    cite_the_switch(root.path());
    let id = format!("{}-16V6F4-1-aa11bb22", (NOW - 600) * 1000);
    let message = mesh_of(root.path()).join(format!("messages/{id}.json"));
    fs::write(&message, "{\"v\": 1, torn").expect("the message is torn");
    assert_eq!(
        unread(root.path()),
        "the message aa11bb22 cited can't be read",
        "a cited message that can't be read wasn't said unread"
    );
    fs::remove_file(message).expect("the message is removed");
    let log = root.path().join("logs/--work--").join(LOG);
    let timeless = json!({"type": "message", "message": {"role": "assistant", "content": []}});
    let lines = [timeless.to_string(), entry(NOW - 60, "Done.")];
    fs::write(&log, lines.join("\n")).expect("the log is written");
    assert!(
        unread(root.path()).ends_with("can't be read: an assistant entry has no time to read"),
        "an assistant entry with no time wasn't said unread"
    );
    fs::remove_file(log).expect("the log is removed");
    assert_eq!(
        unread(root.path()),
        "no log of WCJQSG's session s1",
        "a writer with no log wasn't said unread"
    );
    fs::remove_file(mesh_of(root.path()).join("presence/s1.json")).expect("presence is removed");
    assert_eq!(
        unread(root.path()),
        "no session here goes by WCJQSG",
        "a writer with no session wasn't said unread"
    );
    let state = root.path().join("state");
    let both = super::read(root.path(), &state, NOW, "2026-11-25", None);
    let keys: Vec<&str> = both.iter().map(|m| m.key.as_str()).collect();
    assert_eq!(
        keys,
        [super::KEY, super::answered::KEY],
        "an unread hour didn't give both its measures, in order"
    );
    for measure in &both {
        assert_eq!(measure.target, None, "an unread hour was judged");
        assert_eq!(measure.owner, KEEPER, "another answers for an unread hour");
        assert!(
            measure.says.contains("(unread: "),
            "an unread hour didn't say why: {}",
            measure.says
        );
    }
    assert!(
        both[0].says.starts_with(SAYS),
        "the unread citations measure lost its words: {}",
        both[0].says
    );
}
