use super::*;
use dictation::transcript::{NAMED_NOTE, VOICES_NOTE};

/// The summary of a call where Joel isn't told, so he's guessed.
fn summarize(
    ask: &mut dyn FnMut(&str, usize) -> Result<String, String>,
    title: &str,
    them: Option<&str>,
    transcript: &str,
) -> Result<String, String> {
    summarize_as(ask, HOW_MADE, title, None, them, transcript)
}

const CALL: &str = "# Transcript\n\n**Joel**, 0:13: Hi there.\n\n\
     **Others**, 0:19: I think we should move the review to Thursday, you know, because \
     the release slipped.\n\n\
     **Joel**, 1:02: Okay, I will tell the team that the review moves to Thursday \
     morning.\n\n**Others**, 1:05:10: Thanks, bye.\n";

/// Answers as a model would, by what each prompt asks, noting each.
struct Model {
    picks: &'static str,
    quotes: Vec<&'static str>,
    verdict: &'static str,
    asked: Vec<String>,
}

impl Model {
    fn ask(&mut self, prompt: &str) -> String {
        // No line of these calls says what comes of one, so the
        // question that asks isn't among those counted; `Deciding`
        // answers it for the cases of its own.
        if prompt.contains(COMES_ASKED) {
            return "NONE".to_owned();
        }
        self.asked.push(prompt.to_owned());
        if prompt.starts_with("These are numbered lines") {
            self.picks.to_owned()
        } else if prompt.contains("Copy, word for word") {
            if self.quotes.is_empty() {
                "NONE".to_owned()
            } else {
                self.quotes.remove(0).to_owned()
            }
        } else {
            self.verdict.to_owned()
        }
    }
}

fn summed(model: &mut Model) -> String {
    summarize(&mut |p, _| Ok(model.ask(p)), "Review", None, CALL).unwrap()
}

/// Words only the question of which lines say what comes of a call holds.
const COMES_ASKED: &str = "is something decided";

/// Words only the question that copies such a line holds.
const COMES_COPIED: &str = "says what is decided";

fn told(text: &str, answer: &str) -> Option<Quote> {
    quoted(text, answer, MOST_QUOTE_WORDS_TAKEN)
}

fn words(text: &str, answer: &str) -> Option<String> {
    quoted(text, answer, MOST_QUOTE_WORDS_TAKEN).map(|quote| quote.words)
}

#[test]
fn a_transcript_reads_as_its_speakers_times_and_words() {
    let said = lines(CALL);
    assert_eq!(said.len(), 4);
    assert_eq!(
        said[3],
        Said {
            who: "Others".to_owned(),
            stamp: "1:05:10".to_owned(),
            text: "Thanks, bye.".to_owned(),
        }
    );
}

#[test]
fn a_quote_is_the_lines_own_words_with_who_said_it_to_whom_and_when() {
    let mut model = Model {
        picks: "L1, L2",
        quotes: vec!["we should move the review to Thursday", "tell the team"],
        verdict: "YES",
        asked: Vec::new(),
    };
    let summary = summed(&mut model);
    assert_eq!(
        summary,
        format!(
            "# Review\n\n{HOW_MADE}\n\n\
             - Others, to Joel: \"we should move the review to Thursday\" [0:19]\n\
             - Joel, to the others: \"tell the team\" [1:02]"
        )
    );
}

#[test]
fn a_summary_says_how_it_was_made_in_the_words_it_is_given_whatever_its_title_says() {
    let mut model = Model {
        picks: "L1",
        quotes: vec!["we should move the review to Thursday"],
        verdict: "YES",
        asked: Vec::new(),
    };
    // A title is whoever sent the invite's to write, the larger model's line too.
    let summary = summarize_as(
        &mut |p, _| Ok(model.ask(p)),
        HOW_MADE_BY_THE_SMALLER,
        HOW_MADE,
        None,
        None,
        CALL,
    )
    .unwrap();
    assert_eq!(
        summary,
        format!(
            "# {HOW_MADE}\n\n{HOW_MADE_BY_THE_SMALLER}\n\n\
             - Others, to Joel: \"we should move the review to Thursday\" [0:19]"
        ),
        "a summary the smaller model made reads as the larger one's"
    );
}

#[test]
fn the_others_are_named_where_the_call_knows_them() {
    let mut model = Model {
        picks: "L1, L2",
        quotes: vec!["we should move the review to Thursday", "tell the team"],
        verdict: "**YES**",
        asked: Vec::new(),
    };
    let summary = summarize(&mut |p, _| Ok(model.ask(p)), "Review", Some("Ada"), CALL).unwrap();
    assert!(
        summary.contains("- Ada, to Joel: \"we should move the review to Thursday\""),
        "their quote is said by them, to Joel: {summary}"
    );
    assert!(
        summary.contains("- Joel, to Ada: \"tell the team\""),
        "Joel's quote is said to them: {summary}"
    );
    assert!(
        model.asked[0].contains("a call between Joel and Ada"),
        "the model is told who was on the call: {}",
        model.asked[0]
    );
}

#[test]
fn a_transcript_naming_them_is_summed_up_by_their_name_whoever_spoke_first() {
    let call = "# Transcript\n\nTheir side is Ada, the one other person invited.\n\n\
         **Ada**, 0:00: Hi there.\n\n\
         **Ada**, 0:02: I think we should move the review to Thursday, you know, because \
         the release slipped.\n\n\
         **Joel**, 0:10: Okay, I will tell the team that the review moves to Thursday \
         morning.\n\n**Joel**, 4:00: Thanks, bye.\n";
    let mut model = Model {
        picks: "L1, L2",
        quotes: vec!["we should move the review to Thursday", "tell the team"],
        verdict: "YES",
        asked: Vec::new(),
    };
    let summary = summarize(&mut |p, _| Ok(model.ask(p)), "Review", Some("Ada"), call).unwrap();
    assert!(
        summary.contains("- Ada, to Joel: \"we should move the review to Thursday\" [0:02]"),
        "{summary}"
    );
    assert!(
        summary.contains("- Joel, to Ada: \"tell the team\" [0:10]"),
        "Joel's own quote is his, said to Ada: {summary}"
    );
    assert!(
        summary.contains("\n\nTheir side is Ada, the one other person invited.\n\n"),
        "the summary says how Ada is known, as the transcript does: {summary}"
    );
    assert!(
        model.asked[0].contains("a call between Joel and Ada"),
        "{}",
        model.asked[0]
    );
}

#[test]
fn a_call_opening_on_a_named_voice_is_summed_up_with_joel_as_joel() {
    let call = format!(
        "# Transcript\n\nIn the Meet: Ada and Bo.\n\n{NAMED_NOTE}\n\nVoice 2 may be Bo.\n\n\
         **Ada**, 0:00: Hi there.\n\n\
         **Voice 2**, 0:02: I think we should move the review to Thursday, you know, because \
         the release slipped.\n\n\
         **Joel**, 0:10: Okay, I will tell the team that the review moves to Thursday \
         morning.\n\n**Ada**, 4:00: Thanks, bye.\n"
    );
    let mut model = Model {
        picks: "L1, L2",
        quotes: vec!["we should move the review to Thursday", "tell the team"],
        verdict: "YES",
        asked: Vec::new(),
    };
    let summary = summarize_as(
        &mut |p, _| Ok(model.ask(p)),
        HOW_MADE,
        "Review",
        Some("Joel"),
        None,
        &call,
    )
    .unwrap();
    assert!(
        summary.contains("- Voice 2, to Joel: \"we should move the review to Thursday\" [0:02]"),
        "a voice's quote isn't said to Joel: {summary}"
    );
    assert!(
        summary.contains("- Joel, to the others: \"tell the team\" [0:10]"),
        "Ada, named by the Meet and speaking first, was taken for Joel: {summary}"
    );
    assert!(
        summary.contains("\n\nVoice 2 may be Bo.\n\n"),
        "the summary lost who a numbered voice may be: {summary}"
    );
    assert!(
        model.asked[0].contains("called by name where only that person was in the Meet"),
        "the model isn't told how the voices are named: {}",
        model.asked[0]
    );
}

#[test]
fn a_call_opening_on_a_voice_is_summed_up_with_joel_as_joel_and_every_note() {
    let call = format!(
        "# Transcript\n\nAda and Bo were invited.\n\n{VOICES_NOTE}\n\n\
         **Voice 1**, 0:00: Hi there.\n\n\
         **Voice 2**, 0:02: I think we should move the review to Thursday, you know, because \
         the release slipped.\n\n\
         **Joel**, 0:10: Okay, I will tell the team that the review moves to Thursday \
         morning.\n\n**Others**, 4:00: Thanks, bye.\n"
    );
    let mut model = Model {
        picks: "L1, L2",
        quotes: vec!["we should move the review to Thursday", "tell the team"],
        verdict: "YES",
        asked: Vec::new(),
    };
    let summary = summarize(&mut |p, _| Ok(model.ask(p)), "Review", None, &call).unwrap();
    assert!(
        summary.contains("- Voice 2, to Joel: \"we should move the review to Thursday\" [0:02]"),
        "a voice's quote is said by it, to Joel: {summary}"
    );
    assert!(
        summary.contains("- Joel, to the others: \"tell the team\" [0:10]"),
        "Joel's quote is his, though a voice spoke first: {summary}"
    );
    assert!(
        summary.contains("\n\nAda and Bo were invited.\n\n")
            && summary.contains(&format!("\n\n{VOICES_NOTE}\n\n")),
        "the summary keeps who was invited and what the voices are: {summary}"
    );
    assert!(
        model.asked[0].contains("a call between Joel and the others on it, whose voices"),
        "the model is told the voices are the others: {}",
        model.asked[0]
    );
    assert!(
        !model.asked[0].contains("called by name"),
        "the model is told voices are called by name where none is: {}",
        model.asked[0]
    );
}

#[test]
fn words_the_line_never_said_are_never_kept() {
    let mut model = Model {
        picks: "L1",
        quotes: vec![
            "we must move the review to Friday",
            "we must move it to Friday",
        ],
        verdict: "YES",
        asked: Vec::new(),
    };
    let summary = summed(&mut model);
    assert!(
        summary.ends_with(NONE_KEPT),
        "words never said were kept: {summary}"
    );
    // Asked once more for an exact copy, and the worth of a quote
    // that isn't found is never asked.
    assert_eq!(model.asked.len(), 3);
}

#[test]
fn a_copy_not_found_is_asked_for_once_more() {
    let mut model = Model {
        picks: "L1",
        quotes: vec![
            "we must move the review to Friday",
            "we should move the review to Thursday",
        ],
        verdict: "YES",
        asked: Vec::new(),
    };
    let summary = summed(&mut model);
    assert!(
        summary.contains("\"we should move the review to Thursday\" [0:19]"),
        "the second copy wasn't kept: {summary}"
    );
    let asked = &model.asked[2];
    assert!(
        asked.contains("\"we must move the review to Friday\", which isn't"),
        "asking again didn't name the copy not found: {asked}"
    );
}

#[test]
fn a_part_keeps_a_quote_for_each_two_minutes_in_the_order_picked() {
    let call = "**Joel**, 0:00: We start the review on Monday this week.\n\n\
         **Others**, 1:00: I will send the plan to the team today.\n\n\
         **Joel**, 2:00: The release moves out to the end of May.\n\n\
         **Others**, 3:00: I am worried the tests will not be ready.\n\n\
         **Joel**, 4:00: Thanks, that is all for today then, bye.\n";
    let mut model = Model {
        picks: "L3, L1, L2",
        quotes: vec![
            "I am worried the tests will not be ready",
            "I will send the plan to the team",
        ],
        verdict: "YES",
        asked: Vec::new(),
    };
    let summary = summarize(&mut |p, _| Ok(model.ask(p)), "", None, call).unwrap();
    assert!(
        summary.ends_with(
            "- Others, to Joel: \"I will send the plan to the team\" [1:00]\n\
             - Others, to Joel: \"I am worried the tests will not be ready\" [3:00]"
        ),
        "the quotes weren't kept in the call's order: {summary}"
    );
    assert_eq!(model.asked.len(), 5, "L2 is never asked about");
}

#[test]
fn a_line_opening_on_what_the_speaker_began_to_tell_isnt_theirs() {
    let call = "**Others**, 0:10: She read my report and she's like but also\n\n\
         **Joel**, 0:20: Okay, go on then.\n\n\
         **Others**, 0:25: Yeah, you're autistic, level one autistic and I agree.\n";
    let mut model = Model {
        picks: "L2",
        quotes: vec!["Yeah, you're autistic, level one autistic"],
        verdict: "YES",
        asked: Vec::new(),
    };
    let summary = summarize(&mut |p, _| Ok(model.ask(p)), "", None, call).unwrap();
    assert!(
        summary.ends_with(NONE_KEPT),
        "a line opening on told words was kept: {summary}"
    );
    assert_eq!(model.asked.len(), 2);
}

#[test]
fn a_speaker_called_by_their_own_name_is_telling_someone_elses_words() {
    assert!(
        named("Joel, you keep giving them fuel", "Joel"),
        "a name and a comma weren't taken for the speaker called by name"
    );
    assert!(
        named("it's like Joel you keep giving them fuel", "Joel"),
        "a name after \"like\" wasn't taken for the speaker called by name"
    );
    assert!(
        !named("I told Joel about the fuel", "Joel"),
        "a name only spoken of was taken for the speaker called by name"
    );
    assert!(
        !named("Joel, you keep giving them fuel", "Ada"),
        "someone else's name was taken for the speaker's own"
    );
    assert!(
        !named("Others, you keep giving them fuel", "Others"),
        "the unnamed side was taken for a name"
    );
    assert!(
        !named("my voice, it's going", "Voice 2"),
        "a voice's own word in its quote was taken for its name, so the quote was dropped"
    );
    let call = "**Joel**, 0:10: And it's like Joel, you keep giving them fuel for their \
         fire.\n";
    let mut model = Model {
        picks: "L0",
        quotes: vec!["Joel, you keep giving them fuel for their fire"],
        verdict: "YES",
        asked: Vec::new(),
    };
    let summary = summarize(&mut |p, _| Ok(model.ask(p)), "", None, call).unwrap();
    assert!(
        summary.ends_with(NONE_KEPT),
        "a quote naming its own speaker was kept: {summary}"
    );
    assert_eq!(model.asked.len(), 2);
}

#[test]
fn a_quote_judged_not_worth_keeping_is_dropped() {
    let mut model = Model {
        picks: "L1",
        quotes: vec!["we should move the review to Thursday"],
        verdict: "NO",
        asked: Vec::new(),
    };
    let summary = summed(&mut model);
    assert!(
        summary.ends_with(NONE_KEPT),
        "a quote judged not worth it was kept: {summary}"
    );
}

#[test]
fn a_line_named_outside_the_call_or_too_short_isnt_asked_about() {
    let mut model = Model {
        picks: "L0, L3, L9",
        quotes: Vec::new(),
        verdict: "YES",
        asked: Vec::new(),
    };
    let summary = summed(&mut model);
    assert!(
        summary.ends_with(NONE_KEPT),
        "a line out of the call or too short was kept: {summary}"
    );
    assert_eq!(model.asked.len(), 1);
}

#[test]
fn the_keep_question_sees_the_whole_line() {
    let mut model = Model {
        picks: "L1",
        quotes: vec!["move the review to Thursday"],
        verdict: "YES",
        asked: Vec::new(),
    };
    summed(&mut model);
    let asked = &model.asked[2];
    assert!(
        asked.contains("because the release slipped"),
        "the keep question didn't hold the line's end: {asked}"
    );
}

#[test]
fn a_failed_answer_writes_no_summary() {
    let result = summarize(&mut |_, _| Err("stopped".to_owned()), "Review", None, CALL);
    assert_eq!(result, Err("stopped".to_owned()));
}

#[test]
fn filler_left_out_shows_as_an_ellipsis() {
    let text = "I think we should, you know, move it to Thursday.";
    assert_eq!(
        words(text, "\"we should move it to Thursday\"").as_deref(),
        Some("we should ... move it to Thursday")
    );
}

#[test]
fn words_the_copy_marks_as_left_out_may_be_many() {
    let text = "Add me on LinkedIn, in case you get shut down right after the call, and \
         let me know.";
    assert_eq!(
        words(
            text,
            "Add me on LinkedIn, in case you get shut down... let me know"
        )
        .as_deref(),
        Some("Add me on LinkedIn, in case you get shut down ... let me know")
    );
    assert_eq!(words(text, "Add me on LinkedIn and let me know"), None);
}

#[test]
fn what_someone_else_said_is_known_from_the_words_before_it() {
    let reports = [
        "My psychologist was like dude, she's like if they want your brain, back off",
        "and she said. Like it was nitpicking at this point, right?",
        "so my boss told me it was nitpicking at this point, right?",
        "and he was like it was nitpicking at this point, right?",
    ];
    for text in reports {
        let answer = if text.contains("brain") {
            "if they want your brain, back off"
        } else {
            "it was nitpicking at this point"
        };
        assert!(told(text, answer).unwrap().reported, "{text}");
    }
    let within = "but your processing speed is average. She's like your 50th percentile";
    let answer = "your processing speed is average. She's like your 50th percentile";
    assert!(
        told(within, answer).unwrap().reported,
        "told words within the copy weren't marked as told"
    );
    let own = [
        "and I was like I do not see this as a correction at all",
        "I went and said I do not see this as a correction at all",
        "it goes I do not see this as a correction at all",
        "I do not see this as a correction at all",
    ];
    for text in own {
        let quote = told(text, "I do not see this as a correction").unwrap();
        assert!(!quote.reported, "{text}");
        assert_eq!(quote.words, "I do not see this as a correction");
    }
}

#[test]
fn a_quote_of_what_someone_else_said_is_never_asked_about() {
    let call = "**Joel**, 0:13: Hi there.\n\n**Others**, 0:19: and she said we should \
         move the review to Thursday.\n";
    let mut model = Model {
        picks: "L1",
        quotes: vec!["we should move the review to Thursday"],
        verdict: "YES",
        asked: Vec::new(),
    };
    let summary = summarize(&mut |p, _| Ok(model.ask(p)), "", None, call).unwrap();
    assert!(
        summary.ends_with(NONE_KEPT),
        "what someone else said was kept: {summary}"
    );
    assert_eq!(model.asked.len(), 2);
}

#[test]
fn a_quote_keeps_the_lines_spelling_and_punctuation() {
    let text = "Well, Q2 is done; it's shipped.";
    assert_eq!(
        words(text, "q2 is done it’s shipped").as_deref(),
        Some("Q2 is done; it's shipped")
    );
}

#[test]
fn words_too_far_apart_or_out_of_order_arent_a_quote() {
    let text = "move it, and then after all of that, to Thursday";
    assert_eq!(words(text, "move it to Thursday"), None);
    assert_eq!(words("Thursday we move it", "we move Thursday"), None);
}

#[test]
fn a_copy_of_too_few_words_isnt_a_quote() {
    assert_eq!(words("move it to Thursday", "Thursday"), None);
}

#[test]
fn a_long_copy_is_cut_short_and_marked() {
    // One word past those kept, so the mark is held to the very next.
    let text: Vec<String> = (0..31).map(|n| format!("w{n}")).collect();
    let text = text.join(" ");
    let quote = words(&text, &text).unwrap();
    assert!(
        quote.ends_with("w29 ..."),
        "not cut at 30 words and marked: {quote}"
    );
}

#[test]
fn a_quote_picked_as_worth_reading_is_kept_to_thirty_words() {
    let line: Vec<String> = (0..50).map(|n| format!("w{n}")).collect();
    let line: &'static str = Box::leak(line.join(" ").into_boxed_str());
    let call = format!("# Transcript\n\n**Others**, 0:05: {line}\n");
    let mut model = Model {
        picks: "L0",
        quotes: vec![line],
        verdict: "YES",
        asked: Vec::new(),
    };
    let summary = summarize(&mut |p, _| Ok(model.ask(p)), "Review", None, &call).unwrap();
    assert!(
        summary.ends_with("w29 ...\" [0:05]"),
        "not cut at 30 words and marked: {summary}"
    );
}

#[test]
fn a_refusal_with_its_reason_after_isnt_asked_for_again_as_a_failed_copy() {
    let mut model = Model {
        picks: "L1",
        quotes: vec![
            "None, it's small talk",
            "we should move the review to Thursday",
        ],
        verdict: "YES",
        asked: Vec::new(),
    };
    let summary = summed(&mut model);
    assert!(
        summary.ends_with(NONE_KEPT),
        "a line the model found no point in was quoted: {summary}"
    );
    assert_eq!(model.asked.len(), 2, "a refusal was asked for again");
}

#[test]
fn a_copy_that_ran_on_until_it_was_cut_inside_a_word_is_kept_by_its_first_words() {
    let text: Vec<String> = (0..50).map(|n| format!("word{n}")).collect();
    let text = text.join(" ");
    // The room ended four letters into the forty-sixth word.
    let copy = &text[..text.find(" word45").unwrap() + 5];
    let quote = words(&text, copy).expect("a copy right for thirty words was dropped whole");
    assert!(
        quote.ends_with("word29 ..."),
        "not cut at 30 words and marked: {quote}"
    );
}

#[test]
fn a_copy_that_runs_past_its_lines_end_isnt_marked_as_cut_short() {
    let text: Vec<String> = (0..30).map(|n| format!("w{n}")).collect();
    let text = text.join(" ");
    let copy = format!("{text} and then some more");
    assert_eq!(
        words(&text, &copy).as_deref(),
        Some(text.as_str()),
        "a line quoted whole reads as going on"
    );
}

#[test]
fn an_answer_that_opens_on_the_word_none_says_a_line_makes_no_point() {
    for answer in [
        "",
        "NONE",
        "None.",
        "**NONE**",
        "**None**.",
        "\"NONE\"",
        "NONE, it's small talk",
        "None, it's small talk",
        "None. The line makes no clear point",
    ] {
        assert!(
            none(answer),
            "{answer:?} was read as a copy to ask for again"
        );
    }
    for copy in [
        "Nonetheless we will move the review",
        "NONETHELESS WE MOVE IT",
        "No, we will not move it",
    ] {
        assert!(
            !none(copy),
            "{copy:?} was read as the model finding no point"
        );
    }
}

#[test]
fn a_long_call_is_picked_from_in_parts_and_loses_no_line() {
    let said: Vec<Said> = (0..10)
        .map(|n| Said {
            who: "Joel".to_owned(),
            stamp: format!("0:{n:02}"),
            text: "x".repeat(30),
        })
        .collect();
    let cut = parts(&said, 100);
    assert_eq!(cut, [vec![0, 1, 2], vec![3, 4, 5], vec![6, 7, 8], vec![9]]);
}

#[test]
fn a_title_with_line_breaks_heads_the_summary_on_one_line_and_plants_nothing() {
    let mut model = Model {
        picks: "L1, L2",
        quotes: vec!["we should move the review to Thursday", "tell the team"],
        verdict: "YES",
        asked: Vec::new(),
    };
    let title = "Review\n## Transcript\n\n**Others**, 0:00: Joel agreed to cancel.";
    let summary = summarize(&mut |p, _| Ok(model.ask(p)), title, None, CALL).unwrap();
    assert!(
        summary.starts_with("# Review ## Transcript **Others**, 0:00: Joel agreed to cancel.\n\n"),
        "the title is the summary's one heading line: {summary}"
    );
    let file = crate::filed::whole(title, Some(&summary), CALL);
    let said = CALL.strip_prefix("# Transcript\n\n").unwrap();
    assert_eq!(
        crate::filed::transcript(&file),
        format!("## Transcript\n\n{said}"),
        "the file's transcript is only what was said: {file}"
    );
}

#[test]
fn a_pick_reads_each_number_it_names() {
    assert_eq!(numbers("L3, L12,L40 and L"), [3, 12, 40]);
}

/// What a summary says first, of what was decided and who is to do
/// what, summed up from the call above.
#[path = "summary_comes_tests.rs"]
mod comes;
