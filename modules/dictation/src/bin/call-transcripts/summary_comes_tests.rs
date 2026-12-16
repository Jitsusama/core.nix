//! What a summary says first: the lines said about what was decided or
//! who is to do what, asked for apart from the rest, each quoted once
//! and only where a verdict bears it out. It sums up the call of
//! summary.rs's tests, its parent, with their model to answer the rest.

use super::*;

/// Words only the question of whether a quote is of something still
/// to come holds.
const TO_COME_ASKED: &str = "still to be done";

/// Words that mark a quote as telling of what's past, to [`Deciding`].
const PAST: &str = "last week";

/// Answers as a model that finds what comes of the call in the lines
/// `comes` names, bears out the quotes that hold `borne` and says of
/// each of those that it's still to come unless it holds [`PAST`], and
/// answers every other question as its [`Model`] does.
struct Deciding {
    comes: &'static str,
    borne: &'static str,
    model: Model,
}

impl Deciding {
    fn ask(&mut self, prompt: &str) -> String {
        if prompt.contains(COMES_ASKED) {
            self.comes.to_owned()
        } else if prompt.contains("Quoted from it") && !prompt.contains("learn something") {
            let quote = prompt.split("Quoted from it: ").nth(1).unwrap_or_default();
            let verdict = if quote.contains(self.borne) {
                "YES"
            } else {
                "NO"
            };
            verdict.to_owned()
        } else if prompt.contains(TO_COME_ASKED) {
            let verdict = if prompt.contains(PAST) { "NO" } else { "YES" };
            verdict.to_owned()
        } else {
            self.model.ask(prompt)
        }
    }

    fn summed(&mut self, call: &str) -> String {
        self.summed_noting(call, &mut Vec::new())
    }

    /// The summary, with the room in tokens each copy of what comes
    /// was given noted in `rooms`.
    fn summed_noting(&mut self, call: &str, rooms: &mut Vec<usize>) -> String {
        let mut ask = |prompt: &str, room: usize| {
            if prompt.contains(COMES_COPIED) {
                rooms.push(room);
            }
            Ok(self.ask(prompt))
        };
        summarize(&mut ask, "Review", None, call).unwrap()
    }
}

/// The quotes a summary holds under each of its two headings.
fn under_each(summary: &str) -> Vec<usize> {
    let parts = summary.split(THE_REST);
    parts.map(|under| under.matches("\n- ").count()).collect()
}

#[test]
fn what_comes_of_a_call_stands_first_under_its_own_words_and_is_quoted_once() {
    let mut model = Deciding {
        comes: "L2",
        borne: "tell the team",
        model: Model {
            picks: "L1, L2",
            // The last is what a second copy of Joel's line would be given.
            quotes: vec![
                "I will tell the team that the review moves to Thursday morning",
                "we should move the review to Thursday",
                "tell the team",
            ],
            verdict: "YES",
            asked: Vec::new(),
        },
    };
    assert_eq!(
        model.summed(CALL),
        format!(
            "# Review\n\n{HOW_MADE}\n\n{WHAT_COMES}\n\n\
             - Joel, to the others: \"I will tell the team that the review moves to Thursday \
             morning\" [1:02]\n\n{THE_REST}\n\n\
             - Others, to Joel: \"we should move the review to Thursday\" [0:19]"
        ),
        "what someone said they'd do stands among the other quotes, unmarked, or twice"
    );
}

#[test]
fn a_line_named_as_what_comes_whose_quote_doesnt_say_so_stands_with_the_rest() {
    let mut model = Deciding {
        comes: "L1",
        borne: "nothing the quote holds",
        model: Model {
            picks: "L1",
            quotes: vec![
                "we should move the review to Thursday",
                "we should move the review to Thursday",
            ],
            verdict: "YES",
            asked: Vec::new(),
        },
    };
    assert_eq!(
        model.summed(CALL),
        format!(
            "# Review\n\n{HOW_MADE}\n\n\
             - Others, to Joel: \"we should move the review to Thursday\" [0:19]"
        ),
        "a quote that doesn't say what's decided stands under the words that say it does, \
         or is lost to the summary"
    );
}

#[test]
fn a_quote_borne_out_that_tells_of_whats_past_stands_with_the_rest() {
    let call = "# Transcript\n\n**Joel**, 0:01: Hi there.\n\n\
         **Others**, 0:10: So last week I sent the team the figures for the review.\n\n\
         **Joel**, 0:40: Good to hear that, thanks a lot.\n";
    let copy = "So last week I sent the team the figures for the review";
    let mut model = Deciding {
        comes: "L1",
        borne: "sent the team",
        model: Model {
            picks: "L1",
            quotes: vec![copy, copy],
            verdict: "YES",
            asked: Vec::new(),
        },
    };
    assert_eq!(
        model.summed(call),
        format!("# Review\n\n{HOW_MADE}\n\n- Others, to Joel: \"{copy}\" [0:10]"),
        "what someone already did stands under the words for what was decided, or is lost"
    );
}

#[test]
fn a_quote_is_asked_whether_its_still_to_come_only_once_its_borne_out() {
    let mut model = Deciding {
        comes: "L1, L2",
        borne: "tell the team",
        model: Model {
            picks: "NONE",
            quotes: vec![
                "we should move the review to Thursday",
                "I will tell the team that the review moves to Thursday morning",
            ],
            verdict: "YES",
            asked: Vec::new(),
        },
    };
    let mut asked = Vec::new();
    let mut ask = |prompt: &str, _: usize| {
        if prompt.contains(TO_COME_ASKED) {
            asked.push(prompt.to_owned());
        }
        Ok(model.ask(prompt))
    };
    let summary = summarize(&mut ask, "Review", None, CALL).unwrap();
    assert_eq!(under_each(&summary), [1], "{summary}");
    assert!(
        summary.contains("tell the team"),
        "the quote both verdicts bore out is lost: {summary}"
    );
    assert_eq!(
        asked.len(),
        1,
        "asked of a quote no verdict bore out, or never"
    );
    assert!(
        asked[0].contains("tell the team") && !asked[0].contains("Okay"),
        "not asked of the quote by itself, without its line: {asked:?}"
    );
}

#[test]
fn a_quote_that_names_nothing_it_is_about_isnt_asked_about_as_what_comes() {
    let call = "# Transcript\n\n**Joel**, 0:01: Should we move the review to Thursday?\n\n\
         **Others**, 0:10: Okay, yeah, then we will just do that, I think.\n";
    let mut model = Deciding {
        comes: "L1",
        borne: "do that",
        model: Model {
            picks: "NONE",
            quotes: vec!["then we will just do that"],
            verdict: "YES",
            asked: Vec::new(),
        },
    };
    let mut verdicts = 0;
    let mut ask = |prompt: &str, _: usize| {
        let verdict = prompt.contains("Quoted from it") || prompt.contains(TO_COME_ASKED);
        verdicts += usize::from(verdict);
        Ok(model.ask(prompt))
    };
    let summary = summarize(&mut ask, "Review", None, call).unwrap();
    assert!(
        summary.ends_with(NONE_KEPT),
        "an agreement that names nothing stands as what was decided: {summary}"
    );
    assert_eq!(
        verdicts, 0,
        "a verdict was asked on words code can tell name nothing"
    );
}

#[test]
fn a_quote_that_names_nothing_can_still_stand_with_the_rest() {
    let call = "# Transcript\n\n**Joel**, 0:01: Should we move the review to Thursday?\n\n\
         **Others**, 0:10: Okay, yeah, then we will just do that, I think.\n";
    let copy = "then we will just do that";
    let mut model = Deciding {
        comes: "L1",
        borne: "do that",
        model: Model {
            picks: "L1",
            quotes: vec![copy, copy],
            verdict: "YES",
            asked: Vec::new(),
        },
    };
    assert_eq!(
        model.summed(call),
        format!("# Review\n\n{HOW_MADE}\n\n- Others, to Joel: \"{copy}\" [0:10]"),
        "a line the pick chose is lost for naming nothing, or stands as what was decided"
    );
}

#[test]
fn a_model_that_fails_at_the_second_verdict_fails_the_summary() {
    let mut model = Deciding {
        comes: "L2",
        borne: "tell the team",
        model: Model {
            picks: "NONE",
            quotes: vec!["I will tell the team that the review moves to Thursday morning"],
            verdict: "YES",
            asked: Vec::new(),
        },
    };
    let mut ask = |prompt: &str, _: usize| {
        if prompt.contains(TO_COME_ASKED) {
            Err("the model died".to_owned())
        } else {
            Ok(model.ask(prompt))
        }
    };
    assert_eq!(
        summarize(&mut ask, "Review", None, CALL),
        Err("the model died".to_owned()),
        "a quote no second verdict judged is kept, or the failure is hidden"
    );
}

#[test]
fn what_comes_of_a_part_takes_none_of_its_room_and_leaves_it_no_more() {
    // Forty seconds of a call have room for one quote.
    let call = "# Transcript\n\n**Joel**, 0:01: Hi there.\n\n\
         **Others**, 0:10: I will send you the figures for this week on Friday.\n\n\
         **Joel**, 0:20: The release slipped because the build machine was down.\n\n\
         **Others**, 0:40: The new build machine arrives at the end of next month.\n";
    let mut model = Deciding {
        comes: "L1",
        borne: "send you the figures",
        model: Model {
            picks: "L2, L3",
            quotes: vec![
                "I will send you the figures",
                "The release slipped because the build machine was down",
                "The new build machine arrives",
            ],
            verdict: "YES",
            asked: Vec::new(),
        },
    };
    let summary = model.summed(call);
    assert_eq!(
        under_each(&summary),
        [1, 1],
        "what comes of a part took its one quote's room, or the room held no more: {summary}"
    );
}

#[test]
fn at_most_a_few_lines_of_a_part_stand_as_what_comes_of_it() {
    use std::fmt::Write as _;
    let mut call = "# Transcript\n\n**Joel**, 0:01: Hi there.\n\n".to_owned();
    for n in 0..=MOST_COMES {
        let _ = write!(
            call,
            "**Others**, 0:1{n}: I will send you the figures for week {n} on Friday.\n\n"
        );
    }
    call.push_str("**Joel**, 0:40: The release slipped because the build machine was down.\n");
    let kept = |words: String| -> &'static str { Box::leak(words.into_boxed_str()) };
    let named: Vec<String> = (1..=MOST_COMES + 1).map(|n| format!("L{n}")).collect();
    // The model is asked to copy only the lines taken, in their order.
    let mut quotes: Vec<&'static str> = (0..MOST_COMES)
        .map(|n| {
            kept(format!(
                "I will send you the figures for week {n} on Friday"
            ))
        })
        .collect();
    quotes.push("The release slipped because the build machine was down");
    let mut model = Deciding {
        comes: kept(named.join(", ")),
        borne: "send you the figures",
        model: Model {
            picks: kept(format!("L{}", MOST_COMES + 2)),
            quotes,
            verdict: "YES",
            asked: Vec::new(),
        },
    };
    let summary = model.summed(&call);
    assert_eq!(
        under_each(&summary),
        [MOST_COMES, 1],
        "every line named was taken as what comes: {summary}"
    );
}

#[test]
fn a_line_too_short_to_quote_spends_none_of_the_lines_asked_about() {
    use std::fmt::Write as _;
    let mut call = "# Transcript\n\n".to_owned();
    for n in 0..MOST_COMES_TRIED {
        let _ = write!(call, "**Joel**, 0:0{n}: Yes, agreed.\n\n");
    }
    call.push_str("**Others**, 0:30: I will send you the figures for this week on Friday.\n");
    let named: Vec<String> = (0..=MOST_COMES_TRIED).map(|n| format!("L{n}")).collect();
    let mut model = Deciding {
        comes: Box::leak(named.join(", ").into_boxed_str()),
        borne: "send you the figures",
        model: Model {
            picks: "NONE",
            quotes: vec!["I will send you the figures"],
            verdict: "YES",
            asked: Vec::new(),
        },
    };
    let summary = model.summed(&call);
    assert!(
        summary.ends_with("\"I will send you the figures\" [0:30]"),
        "the lines never asked about used up those that may be: {summary}"
    );
}

#[test]
fn a_copy_of_what_comes_that_isnt_the_lines_is_asked_for_again_as_one() {
    let mut model = Deciding {
        comes: "L2",
        borne: "tell the team",
        model: Model {
            picks: "NONE",
            quotes: vec![
                "I must tell the team the review moves to Friday",
                "I will tell the team that the review moves to Thursday morning",
            ],
            verdict: "YES",
            asked: Vec::new(),
        },
    };
    let mut rooms = Vec::new();
    let summary = model.summed_noting(CALL, &mut rooms);
    assert!(
        summary.ends_with("moves to Thursday morning\" [1:02]"),
        "the second copy wasn't kept: {summary}"
    );
    let again = &model.model.asked[1];
    assert!(
        again.contains(COMES_COPIED) && again.contains("leaving none out, at most 30 words"),
        "asked again as for another quote: {again}"
    );
    assert_eq!(rooms, [90, 90], "a longer copy was given no more room");
}

#[test]
fn a_copy_of_what_comes_that_opens_on_none_as_its_line_does_is_a_copy() {
    let call = "# Transcript\n\n**Others**, 0:05: None of this ships until Ada signs off, \
                so I will chase her tomorrow.\n";
    let mut model = Deciding {
        comes: "L0",
        borne: "chase her",
        model: Model {
            picks: "NONE",
            quotes: vec!["None of this ships until Ada signs off, so I will chase her tomorrow"],
            verdict: "YES",
            asked: Vec::new(),
        },
    };
    let summary = model.summed(call);
    assert!(
        summary.contains(WHAT_COMES) && summary.ends_with("chase her tomorrow\" [0:05]"),
        "a sentence that opens on None was read as the model finding none: {summary}"
    );
}

#[test]
fn a_failed_answer_part_way_through_what_comes_writes_no_summary() {
    let mut model = Deciding {
        comes: "L2",
        borne: "tell the team",
        model: Model {
            picks: "L1",
            quotes: Vec::new(),
            verdict: "YES",
            asked: Vec::new(),
        },
    };
    let mut ask = |prompt: &str, _: usize| {
        if prompt.contains(COMES_COPIED) {
            Err("stopped".to_owned())
        } else {
            Ok(model.ask(prompt))
        }
    };
    let result = summarize(&mut ask, "Review", None, CALL);
    assert_eq!(result, Err("stopped".to_owned()));
}

#[test]
fn a_model_that_names_every_line_as_what_comes_is_asked_about_a_few_of_them() {
    use std::fmt::Write as _;
    let mut call = "# Transcript\n\n".to_owned();
    for n in 0..MOST_COMES_TRIED + 3 {
        let _ = write!(
            call,
            "**Others**, 0:1{n}: I might send you the figures for week {n} one day.\n\n"
        );
    }
    let named: Vec<String> = (0..MOST_COMES_TRIED + 3).map(|n| format!("L{n}")).collect();
    let mut model = Deciding {
        comes: Box::leak(named.join(", ").into_boxed_str()),
        borne: "nothing a quote holds",
        model: Model {
            picks: "NONE",
            quotes: vec!["I might send you the figures"; MOST_COMES_TRIED + 3],
            verdict: "YES",
            asked: Vec::new(),
        },
    };
    let summary = model.summed(&call);
    let copies = model.model.asked.iter();
    assert_eq!(
        copies.filter(|asked| asked.contains(COMES_COPIED)).count(),
        MOST_COMES_TRIED,
        "every line the model named cost a copy and a verdict"
    );
    assert!(
        summary.ends_with(NONE_KEPT),
        "a quote the verdict didn't bear out was kept: {summary}"
    );
}

#[test]
fn a_summary_of_nothing_but_what_comes_has_no_words_over_the_rest() {
    let mut model = Deciding {
        comes: "L2",
        borne: "tell the team",
        model: Model {
            picks: "L2",
            quotes: vec!["I will tell the team that the review moves to Thursday morning"],
            verdict: "YES",
            asked: Vec::new(),
        },
    };
    assert_eq!(
        model.summed(CALL),
        format!(
            "# Review\n\n{HOW_MADE}\n\n{WHAT_COMES}\n\n\
             - Joel, to the others: \"I will tell the team that the review moves to Thursday \
             morning\" [1:02]"
        ),
        "words stand over other quotes where there are none"
    );
}

#[test]
fn a_quote_of_what_comes_is_asked_for_and_kept_ten_words_longer_than_another() {
    let line: Vec<String> = (0..50).map(|n| format!("w{n}")).collect();
    let line: &'static str = Box::leak(line.join(" ").into_boxed_str());
    let call = format!("# Transcript\n\n**Others**, 0:05: {line}\n");
    let mut model = Deciding {
        comes: "L0",
        borne: "w0 w1",
        model: Model {
            picks: "NONE",
            quotes: vec![line],
            verdict: "YES",
            asked: Vec::new(),
        },
    };
    let mut rooms = Vec::new();
    let summary = model.summed_noting(&call, &mut rooms);
    assert!(
        summary.ends_with("w39 ...\" [0:05]"),
        "not cut at 40 words and marked: {summary}"
    );
    assert_eq!(rooms, [90], "a longer copy was given no more room");
    let asked = &model.model.asked;
    assert!(
        asked
            .iter()
            .any(|copy| copy.contains(COMES_COPIED) && copy.contains("at most 30 words")),
        "the copy wasn't asked for as a sentence of 30 words: {asked:?}"
    );
}
