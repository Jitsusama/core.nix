//! What a summary says first: the lines said about what was decided or
//! who is to do what, asked for apart from the rest, each quoted once
//! and only where a verdict bears it out. It sums up the call of
//! summary.rs's tests, its parent, with their model to answer the rest.

use super::*;

/// Answers as a model that finds what comes of the call in the lines
/// `comes` names and bears out the quotes that hold `borne`, and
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
        } else {
            self.model.ask(prompt)
        }
    }

    fn summed(&mut self, call: &str) -> String {
        summarize(&mut |p, _| Ok(self.ask(p)), "Review", None, call).unwrap()
    }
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
fn what_comes_of_a_part_takes_none_of_its_room_and_is_at_most_a_few_lines() {
    use std::fmt::Write as _;
    // Forty seconds of a call have room for one quote.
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
    let quotes: Vec<usize> = summary
        .split(THE_REST)
        .map(|under| under.matches("\n- ").count())
        .collect();
    assert_eq!(
        quotes,
        [MOST_COMES, 1],
        "what comes of a part took its one quote's room, or every line named was taken: \
         {summary}"
    );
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
    let summary = model.summed(&call);
    assert!(
        summary.ends_with("w39 ...\" [0:05]"),
        "not cut at 40 words and marked: {summary}"
    );
    let asked = &model.model.asked;
    assert!(
        asked
            .iter()
            .any(|copy| copy.contains(COMES_COPIED) && copy.contains("at most 30 words")),
        "the copy wasn't asked for as a sentence of 30 words: {asked:?}"
    );
}
