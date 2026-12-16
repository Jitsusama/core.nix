//! The measure of claims of Joel's rule: which are backed by a word of
//! his, and which are asked of their senders. Long because each wording
//! of a claim, a date and an answer that was once read wrong is a case.

use std::fs;

use super::*;

const NOW: i64 = 1_795_600_000;

/// A moment, `seconds` since 1970, as the mesh writes one.
fn at(seconds: i64) -> String {
    jiff::Timestamp::from_second(seconds)
        .map(|t| t.to_string())
        .unwrap_or_default()
}

fn sent(short: &str, ago: i64, from: &str, text: &str) -> Message {
    Message {
        v: 1,
        id: format!("{}-{from}-1-{short}", (NOW - ago) * 1000),
        at: at(NOW - ago),
        from: from.to_owned(),
        to: vec!["#quest/wcjqsg".to_owned()],
        intent: "fyi".to_owned(),
        text: text.to_owned(),
        pid: 1,
        re: None,
        supersedes: None,
        ends_hold: false,
    }
}

/// Cadence's ask `ago` seconds back to `to` about its message `claim`.
fn asked(short: &str, ago: i64, claim: &str, to: &str) -> Message {
    Message {
        to: vec![format!("@{to}")],
        ..sent(short, ago, CADENCE, &ask(claim, "Joel wants it."))
    }
}

/// On 26 November two cells told the mesh they had broken Joel's rule,
/// with no word of his behind it, each in a message holding code and
/// times of its own, while a third gave his words and when.
#[test]
fn a_claim_of_his_rule_with_nothing_behind_it_is_counted_and_its_sender_named() {
    let all = [
        sent(
            "0000000b",
            600,
            "5UTLKM",
            "5UTLKM, the raw record. I put down nothing; my last such call was Thu 00:43.\n\
             **I ran 17 of these myself.** That breaks Joel's rule, and my 05:52 message \
             undercounted it as 6. Checked by jq over every log since Wed 25 Nov.",
        ),
        sent(
            "0000000a",
            3000,
            "T6E7X6",
            "T6E7X6, 10:08: held and stopped. I have no grant, and I broke Joel's rule. \
             (1) I reached the box through `tex run //delivery:lab -- ssh the box now`, from \
             my tree at main b1cd33e5.",
        ),
        sent(
            "0000000c",
            900,
            "WCJQSG",
            "Joel wants loops built. Joel, 11:30 Thu 26 Nov, verbatim: \"we need to make \
             sure we have various self improvement loops built in\"",
        ),
    ];
    let m = unsourced(&all, NOW);
    assert!((m.now - 2.0).abs() < 0.5, "two unbacked, got {}", m.now);
    assert!(
        m.past().is_some(),
        "an unbacked claim isn't past its target of 0"
    );
    assert_eq!(
        m.behind,
        [
            "[0000000a] I have no grant, and I broke Joel's rule. · T6E7X6",
            "[0000000b] That breaks Joel's rule, and my 05:52 message undercounted ... · 5UTLKM",
        ],
        "the unbacked claims weren't named oldest first by id, sentence and sender"
    );
    assert_eq!(m.owner, "T6E7X6", "the oldest unbacked claim's sender");
}

#[test]
fn a_date_or_a_clock_given_as_when_he_said_it_backs_a_claim() {
    let backed = [
        "Per Joel on 22 Nov, security never blocks the work.",
        "Joel ruled it on Nov 22.",
        "Joel ruled it Sun 22.",
        "Joel ruled it in 2026-11-22's thread.",
        "Joel said at 15:49 that security never blocks the work.",
        "Joel said on 26th Nov that security never blocks the work.",
        "Joel's rule from 10:05 stands.",
        "Joel's rule of 22 Nov stands.",
        "On 22 Nov, Joel ruled it.",
        "Joel ruled it. He said so on 22 Nov.",
        "Joel ruled it. His words of 22 Nov: never block the work.",
        "Joel ruled it. Sam agreed, and on 25 Nov Joel said so.",
        "On 22 Nov he said Joel wants it.",
        "Joel wants it, his words of 10:05.",
        "Joel at 10:05 said he wants it.",
        "Joel wants it. Joel (22 Nov 15:49): security never blocks the work.",
        "Joel wants the lab shut; he told me at 10:05.",
        "Joel said yesterday at 15:49 that the lab shuts.",
        "Joel said this morning at 09:12 that the lab shuts.",
        "Joel ruled it on Nov. 22, and it stands.",
        "It funnels signing through the hub, which Joel ruled out in his own words, \
         Sun 29 Nov 13:15 (joel-words.jsonl): each machine signs its own work.",
    ];
    for text in backed {
        assert!(
            claims(text),
            "the case claims nothing, so tests nothing: {text}"
        );
        assert_eq!(unbacked(text), None, "a backed claim was counted: {text}");
    }
}

#[test]
fn words_that_only_look_like_a_date_or_a_quote_back_nothing() {
    let unbacked_ones = [
        "Joel wants it declined for 3 days.",
        "Joel's rule says `no` here.",
        "Joel's rule is `never reach the lab box at all`.",
        "Joel wants \"two words\" kept.",
        "At 15:49 the box fell over, and later on it was Joel's rule anyway.",
        "Joel ruled it. The box fell. It came back. It was 22 Nov by then.",
        "It was 22 Nov. The box fell. Joel ruled it.",
        "Joel wants it done by 26 Nov.",
        "I broke Joel's rule at 10:08.",
        "That breaks Joel's rule, my 05:52 message said.",
        "Joel's rule stands, Joelle said at 11:30.",
        "Joel wants this: \"spread load now please\".",
        "I broke Joel's rule, \"never reach the lab box\".",
        "Joel ruled it.\n\"Never block the work\", he said.",
        "T6E7X6, 10:08: Joel wants the lab shut.",
        // A time leading his name or he is when the rule was broken or he
        // was seen, unless a word of his saying follows.
        "At 10:08, Joel's rule was broken by me.",
        "On 26 Nov Joel's rule was broken twice.",
        "I broke Joel's rule. At 10:08 he saw it.",
        // A time after him with no word of his saying is a cell's own.
        "I broke Joel's rule. I told him at 10:08.",
        "Joel wants the lab shut; I'll tell him at 14:00.",
        "I broke Joel's rule. I told Joel at 10:08.",
        "Joel wants the lab shut; I'll ask Joel at 14:00.",
        "Joel wants it. I pinged Joel on 26 Nov.",
        "Joel wants the lab shut; I told Joel 10:08.",
        "Joel wants it; I pinged Joel, 10:08.",
        // He, his or him in another sentence may be anyone, unless it
        // names Joel or opens the sentence just after the claim.
        "Joel wants the lab shut. Sam agreed; on 25 Nov he said so.",
        "Joel wants it. Sam quoted his words of 25 Nov.",
        "He said so on 22 Nov. Joel ruled it.",
        // What he said, told with no date, is a claim of his words too.
        "Joel said the launcher hangs.",
    ];
    for text in unbacked_ones {
        assert!(
            unbacked(text).is_some(),
            "an unbacked claim went uncounted: {text}"
        );
    }
}

/// Relays cite his words by the message that carried them, which backs
/// a claim only when his quote or its date travels with the id.
#[test]
fn a_relayed_ruling_is_backed_by_the_words_it_carries_not_by_its_id_alone() {
    let carried = "Per Joel, loops come first (WCJQSG 88ee4e51: Joel, 11:30 Thu 26 Nov, \
                   verbatim: \"we need to make sure we have various self improvement loops \
                   built in\").";
    assert_eq!(
        unbacked(carried),
        None,
        "a relay carrying his dated words was counted"
    );
    assert!(
        unbacked("Per Joel, loops come first (WCJQSG 88ee4e51).").is_some(),
        "a relay naming only the message id went uncounted"
    );
}

/// A message with a backed claim and an unbacked one further on is
/// counted for the unbacked one, and a stray quote mark hides no claim
/// after it. A claim next to a backed one shares its backing, as a cite
/// may follow the claim it backs.
#[test]
fn every_claim_in_a_message_is_judged_past_a_backed_one_or_a_stray_quote() {
    assert_eq!(
        unbacked("Per Joel on 22 Nov, security never blocks. The lab is open. Joel wants it shut."),
        Some("Joel wants it shut.".to_owned()),
        "a backed claim hid an unbacked one after it"
    );
    assert_eq!(
        unbacked("I typed \" by mistake. Joel wants the lab shut."),
        Some("Joel wants the lab shut.".to_owned()),
        "a stray quote mark hid the claim after it"
    );
    assert_eq!(
        unbacked("I typed \" by mistake. Joel wants \"dark\" mode."),
        Some("Joel wants \"...\" mode.".to_owned()),
        "a stray quote mark paired with a later quote and hid the claim between"
    );
}

#[test]
fn his_rule_counts_only_in_a_sentence_naming_joel() {
    assert!(
        unbacked("Christian set it up. That is his rule for the lab.").is_none(),
        "another person's rule was counted as Joel's"
    );
    assert!(
        unbacked("Joel set it up, and that is his rule now.").is_some(),
        "his rule in a sentence naming Joel went uncounted"
    );
    assert!(
        unbacked("Joel's pain, by what he said, is the launcher.").is_none(),
        "what he said, told as a pain, was counted as a claim of a rule"
    );
}

#[test]
fn a_claim_quoted_inside_a_ledger_line_passed_on_isnt_the_senders() {
    // As a cell passed on findings.jsonl's line for an ask, its claim in
    // the line's escaped quotes, live on 29 Nov.
    let line = concat!(
        r#"{"key":"hour:rulings-unsourced:5UTLKM:d7b6f5d6","#,
        r#""words":"a claim of his rule with no word of his, yours: "#,
        r#"\"Under Joel's rule, reviews stay full ...\"","open":true}"#,
    );
    assert_eq!(
        unbacked(line),
        None,
        "a claim inside a ledger line's escaped quotes was read as its sender's"
    );
    assert_eq!(
        unbacked(&format!("The first two:\n{line}")),
        None,
        "a ledger line after a line of prose wasn't read as a ledger line"
    );
    // Escapes end with the ledger line, so the prose below reads as prose.
    let below = r#"Path "C:\" then "Joel wants the lab shut." and "y"."#;
    assert_eq!(
        unbacked(&format!("{line}\n{below}")),
        None,
        "escapes were read on the prose line after a ledger line"
    );
    // A ledger line cut inside a quote doesn't hold it open past its end.
    assert_eq!(
        unbacked("{\"words\":\"yours: \\\"see below.\nJoel wants the lab shut. See \"notes\".")
            .as_deref(),
        Some("Joel wants the lab shut."),
        "a quote cut at a ledger line's end hid the claim on the line below"
    );
    // The line's words passed on without its outer quotes still quote the
    // claim in their bare escaped marks.
    assert_eq!(
        unbacked(r#"yours: \"Under Joel's rule, reviews stay full ...\" Thanks."#),
        None,
        "a claim in bare escaped quotes was read as its sender's"
    );
    // In a ledger line an escaped backslash before a closing mark doesn't
    // escape it, so the quote closes and the claim after it is read.
    assert_eq!(
        unbacked(r#"{"a":"x \\"}. Joel wants the lab shut. See "notes"."#).as_deref(),
        Some("Joel wants the lab shut."),
        "an escaped backslash escaped the closing mark after it and hid the claim"
    );
    // In prose a backslash escapes nothing, so a quote ending in one
    // closes and the quotes after it pair as written.
    assert_eq!(
        unbacked(r#"Path "C:\" then "Joel wants the lab shut." and "y"."#),
        None,
        "a prose quote ending in a backslash ran on and paired the next quotes wrong"
    );
    // A backslash ending a backtick span is code, not an escape, so the
    // span still closes and the claim after it is read.
    assert_eq!(
        unbacked(r"Run `cd \` first. Joel wants the lab shut. Then `ls`.").as_deref(),
        Some("Joel wants the lab shut."),
        "a backslash ending a code span ate its closing mark and hid the claim"
    );
}

#[test]
fn a_claim_inside_quotes_is_words_about_a_claim_and_isnt_counted() {
    let about = [
        "The measure counts messages like \"Joel wants\" and nothing more.",
        "It asks of `joel's rule` claims.",
        "The module reads:\n```rust\n//! two cells had broken Joel's rule\n```\nIt's fine.",
        "  ~~~\n  Joel wants it shut.\n  ~~~",
        "> T6E7X6: I broke Joel's rule.\nThat wasn't his rule at all.",
    ];
    for text in about {
        assert_eq!(unbacked(text), None, "a quoted claim was counted: {text}");
    }
    // A fence or a quote ends where it ends, and a fence left open is
    // put back, so neither hides a claim of the cell's own.
    let own = [
        ("```\nlog\n```\nJoel wants it shut.", "Joel wants it shut."),
        ("> his words?\nJoel wants it shut.", "Joel wants it shut."),
        ("```\nJoel wants it shut.", "Joel wants it shut."),
        (
            "```Joel's rule``` and Joel wants it shut.",
            "`...``...``...` and Joel wants it shut.",
        ),
    ];
    for (text, claim) in own {
        assert_eq!(
            unbacked(text).as_deref(),
            Some(claim),
            "a claim beside a fence or a quote was hidden: {text}"
        );
    }
}

#[test]
fn a_claim_with_a_word_inside_joelish_isnt_one() {
    assert_eq!(
        unbacked("Bjoel's rule is not his."),
        None,
        "a word only ending in joel was read as his name"
    );
    assert_eq!(
        unbacked("It goes on Joel's wish list."),
        None,
        "the wish list, a list of his, was read as a wish he said"
    );
    for text in [
        "Per Joelle, the lab is shut.",
        "Joel's willingness is not the question.",
    ] {
        assert_eq!(
            unbacked(text),
            None,
            "a word only starting a claim was read as one: {text}"
        );
    }
    // His calls are his phone and video calls here, so they claim nothing.
    for text in [
        "Joel's call at 16:35 dropped its video.",
        "This measures Joel's calls under load.",
    ] {
        assert_eq!(
            unbacked(text),
            None,
            "one of his calls was read as a ruling: {text}"
        );
    }
    assert!(
        unbacked("Those were Joel's rules.").is_some(),
        "a claim in the plural went uncounted"
    );
    assert!(
        unbacked("Those were Joel's wishes.").is_some(),
        "a claim in the plural in es went uncounted"
    );
}

/// A denial of his rule is the correction the measure wants, not a claim,
/// but a denial set off by a stop denies nothing after it.
#[test]
fn a_denial_of_his_rule_claims_nothing() {
    for text in [
        "That was my pivot, not Joel's rule.",
        "This isn't Joel's rule.",
        "It was never his rule, Joel set nothing.",
    ] {
        assert_eq!(
            unbacked(text),
            None,
            "a denial was counted as a claim: {text}"
        );
    }
    assert!(
        unbacked("No, Joel wants the lab shut.").is_some(),
        "a claim after a no set off by a stop went uncounted"
    );
}

/// On 5 December a council's finding about this reader, passed on word
/// for word, was asked of the gate seat as a claim of his: words about
/// claims of his rule name what is looked for and claim nothing, however
/// a line break cuts them, as does cadence's own ask in a late line or
/// under its key; while a sentence that leans on the claim it names, by
/// a "for" with no word of looking before it or one a mark sets off, a
/// claim with only some of cadence's words after it, a claim beside such
/// words, or one parted from "claim" by a mark, still counts.
#[test]
fn words_about_claims_of_his_rule_claim_nothing() {
    for text in [
        "The hour's ruled measure reads every non-cadence mesh message for claims of Joel's \
         rule and asks the sender for his dated words.",
        "The hour's ruled measure reads every non-cadence mesh message for claims\nof Joel's \
         rule and asks the sender for his dated words.",
        "The hour's ruled measure reads every non-cadence mesh message for claims of\nJoel's \
         rule and asks the sender for his dated words.",
        "It looks for a claim of his rule in what Joel's sessions send.",
        "Joel's sessions: not on it: a claim of his rule with no word of his, yours.",
        "Joel's sessions: hour:rulings-unsourced:T6E7X6:0000000a: a claim of his rule with \
         no word of his, yours.",
        "Joel's sessions owe one - a claim of his rule with no word of his, yours.",
        "Joel's sessions watch, and each checks what it is sent for any claim of his rule.",
        // A finding about this reader names code in backticks and sets
        // words in quotes and brackets; none ends the clause.
        "`unbacked` reads `m.text` for claims of Joel's rule.",
        "It checks \"the mesh\" for any claim of Joel's rule.",
        "It checks «the mesh» for any claim of Joel's rule.",
        "It reads each message (cadence's own aside) for claims of Joel's rule.",
        "The reader looks in (`mesh.jsonl`) for a claim of Joel's rule.",
        // Each form of looking a sentence about it uses.
        "The measure is scanning every message for claims of Joel's rule.",
        "The hour is checking every mesh message for claims of Joel's rule.",
        "It watches the mesh for claims of Joel's rule.",
        "A session searching its inbox for a claim of Joel's rule finds none.",
    ] {
        assert_eq!(
            unbacked(text),
            None,
            "words about claims were counted as a claim: {text}"
        );
    }
    for text in [
        "It reads for claims of Joel's rule, and Joel wants it kept.",
        "My claim: of Joel's rule I say only this.",
        "The claims are of Joel's rule.",
        "By claim of Joel's rule, every cell stops work on the gate now.",
        "We stopped on a claim of Joel's rule.",
        "I merged on the claim of Joel's rule that nothing waits.",
        "Joel's sessions merge unreviewed under a claim of his rule with no review.",
        "We held the gate for a claim of Joel's rule.",
        "I held the merge for the claim of Joel's rule that nothing waits.",
        "Hold every merge on the gate, for claims of Joel's rule bind each cell.",
        "We stopped work, for a claim of Joel's rule binds every cell.",
        "Read this, for a claim of Joel's rule binds every cell.",
        // A quoted or bracketed word reads on, and a mark still ends the
        // clause, so a word of looking past one makes nothing sought.
        "It reads the mesh; we held `the gate` (as told) for a claim of Joel's rule.",
        "We held the gate (as told) for a claim of Joel's rule.",
        "We stopped on a claim of Joel's rule with no word of his needed.",
        "By claim of Joel's rule with no word of his needed, every cell stops work on the gate.",
        "Stop: a claim of Joel's rule with no word of his needed binds every cell.",
        "Joel's sessions stop on a claim of his rule with no word of his, yours or mine.",
    ] {
        assert!(
            unbacked(text).is_some(),
            "a claim leaned on, or one beside words about claims, went uncounted: {text}"
        );
    }
}

/// On 4 December "the note to Joel says whether this morning's fixes
/// are live" was asked of its sender as a claim of his, though the note
/// says it and he is who it goes to.
#[test]
fn a_claim_naming_him_as_who_its_told_to_claims_nothing() {
    for text in [
        "The note to Joel says whether the fixes are live.",
        "The draft for Joel says what each change does.",
        "The note to\nJoel says whether the fixes are live.",
        "The reply (T6E7X6) to Joel says the fixes are live.",
        "The reply [T6E7X6] to Joel says the fixes are live.",
        "The line \"ship it\" for Joel says what to do.",
        "The line \u{201c}ship it\u{201d} for Joel says what to do.",
        "The summary in `notes.md` for Joel says what each change does.",
        "The note to Joel said the fixes were live.",
        "The draft for Joel has said so since Monday.",
        "My message to Joel asked for a decision on the hold.",
        "The ping for Joel asks for a review.",
    ] {
        assert_eq!(
            unbacked(text),
            None,
            "who a note goes to was read as who said it: {text}"
        );
    }
    for text in [
        "We keep to Joel's rule.",
        "We did it for Joel's wish.",
        "We kept it shut, for Joel said so.",
        "We kept it shut \u{2014} for Joel said so.",
        "We kept it shut \u{2013} for Joel says so.",
        "We kept it shut; for Joel said so.",
        "We kept it shut - for Joel said so.",
        "We kept it shut\u{2026} for Joel said so.",
        "We kept it shut (as agreed.) for Joel said so.",
        "We kept it shut [as agreed.] for Joel said so.",
        "We kept it shut (as agreed) for Joel said so.",
        "We kept it shut \u{201c} for Joel said so.",
        "We kept it shut \" for Joel said so.",
        "We kept it shut 'as agreed.' for Joel said so.",
        "We kept it shut: for Joel said so.",
        "We kept it shut / for Joel said so.",
        "We kept it shut \u{2012} for Joel said so.",
        "For Joel said so, we kept it shut.",
        "I kept the gate shut for Joel wants it shut.",
        "The fix Sam asked for Joel wants merged today.",
        "The note to Joel says it's live, and Joel says ship it.",
    ] {
        assert_eq!(
            unbacked(text).as_deref(),
            Some(text),
            "a claim beside a word of whom it goes to went uncounted: {text}"
        );
    }
    // A quote glued to a mark quotes a word, read as three dots, and names
    // nothing.
    for (text, said) in [
        (
            "We kept it shut,\"ok\" for Joel said so.",
            "We kept it shut,\"...\" for Joel said so.",
        ),
        (
            "We kept it shut;`x` for Joel said so.",
            "We kept it shut;`...` for Joel said so.",
        ),
    ] {
        assert_eq!(
            unbacked(text).as_deref(),
            Some(said),
            "a claim after a quote glued to a mark went uncounted: {text}"
        );
    }
    assert_eq!(
        unbacked("We kept it shut, for\nJoel said so.").as_deref(),
        Some("Joel said so."),
        "a claim after a for set off by a comma went uncounted across a line break"
    );
}

/// A question about his rule asks whether he ruled it, and a sentence
/// opening on "if" supposes it, so neither is asked of its sender; a
/// claim beside either is still counted.
#[test]
fn a_question_or_a_supposition_about_his_rule_claims_nothing() {
    for text in [
        "Is this Joel's rule?",
        "Is this\nJoel's rule?",
        "If Joel wants it shut, I'll shut it.",
        "Whether Joel wants it is WCJQSG's to say.",
        "Unless Joel wants it shut, it stays up.",
    ] {
        assert_eq!(
            unbacked(text),
            None,
            "a question or a supposition was counted as a claim: {text}"
        );
    }
    assert_eq!(
        unbacked("Is this done? Joel wants it shut.").as_deref(),
        Some("Joel wants it shut."),
        "a claim after a question went uncounted"
    );
}

/// The mesh's sessions quote in guillemets, and a reader of the card
/// passes a line of it on inside them, blanks and all: on 12 December one
/// was asked for his dated words over the card's own line, quoted so.
#[test]
fn a_claim_inside_guillemets_is_words_about_a_claim_and_isnt_counted() {
    let about = [
        "Line 42 of Joel's card: «  · landings he didn't see, which his rule passes over: 90, \
         unjudged».",
        "The ask to Joel's steward opened «cadence hour: his rule on landings is past».",
        "It said «Joel wants it shut. He ruled it» and no more.",
    ];
    for text in about {
        assert_eq!(
            unbacked(text),
            None,
            "a claim quoted in guillemets was counted: {text}"
        );
    }
    // A quote ends where it closes, read as three dots between its
    // closing mark, and one left open is put back, so neither hides a
    // claim of the cell's own.
    let own = [
        (
            "«his words?» Joel wants it shut.",
            "»...» Joel wants it shut.",
        ),
        ("« Joel wants it shut.", "« Joel wants it shut."),
        (
            "It closed » and Joel wants it shut.",
            "It closed » and Joel wants it shut.",
        ),
    ];
    for (text, claim) in own {
        assert_eq!(
            unbacked(text).as_deref(),
            Some(claim),
            "a claim beside a quote in guillemets, or after a stray one, was hidden: {text}"
        );
    }
    // A guillemet opens with a blank after it, so one that stands for
    // something else mustn't pair with a closing one lines below: a quote
    // in guillemets closes on its own line or is put back.
    for text in [
        "« Joel wants it shut.\nIt closed » there.",
        "It reads a « b.\nJoel wants it shut.\nThen c » d.",
    ] {
        assert!(
            unbacked(text).is_some(),
            "a guillemet left open on its line hid the claim before its close: {text}"
        );
    }
    assert_eq!(
        quoted("It said «Joel wants it» and \u{201c}so\u{201d}."),
        "\"It said 'Joel wants it' and 'so'.\"",
        "a claim cadence repeats kept a quote mark that could close its quotes early"
    );
}

/// The card names each claim on a line of its own for the orchestrator to
/// pass on, so a message passing on the card's lines claims nothing; its
/// own words around them are still judged.
#[test]
fn the_cards_lines_passed_on_claim_nothing() {
    let pains = pains::SAYS;
    let relay = format!(
        "From the hour's card:\n✕ {SAYS}: 1, at most 0\n  [0000000a] I broke Joel's rule. · \
         T6E7X6\n- [0000000b] Joel wants it. · 5UTLKM\n✓ {pains}: 0, at most 0\n· {pains}: \
         2, unjudged\n✕ lines of WCJQSG's with a time and no word cited: 1, at most 0\n  \
         Joel wants it live by 10:30, a time with no word cited from its owner · WCJQSG\n\
         Drag: {pains}, 3 against at most 0, to 1JQPPC by 10:00.\nLast hour's drag, {pains}, \
         is back in.\nOut of spec three days running:\n  - {pains}: 3 against at most 0, out \
         since 2026-11-24, 1JQPPC"
    );
    assert_eq!(
        unbacked(&relay),
        None,
        "a relay of the card was counted as a claim"
    );
    assert!(
        unbacked(&format!("{relay}\nAnd Joel wants it shut.")).is_some(),
        "a claim of the relayer's own beside the card's lines went uncounted"
    );
    assert!(
        unbacked("Joel wants it live by 10:30, a time with no word cited from its owner").is_some(),
        "the uncited line's sentence, the card's above, claims nothing even on its own"
    );
    // The card sets each class's lines in beneath its name, and what's
    // behind each line deeper still, so the card as sent is the relay set
    // in under a class's name.
    let sent_whole = format!("Cells:\n  {}", relay.replace('\n', "\n  "));
    assert_eq!(
        unbacked(&sent_whole),
        None,
        "the card as it's sent, its lines set in, was counted as a claim: {sent_whole}"
    );
    let quoted_whole = format!("> {}", sent_whole.replace('\n', "\n> "));
    assert_eq!(
        unbacked(&quoted_whole),
        None,
        "the card passed on as a quote was counted as a claim: {quoted_whole}"
    );
    assert_eq!(
        unbacked(
            "Why didn't our checks catch these? Each stays open until its owner names it:\n  - \
             per Joel, nobody reaches the lab · OSPHT4"
        ),
        None,
        "a miss in its owner's words, passed on with the card, was counted as a claim"
    );
    let fixed = format!(
        "For Joel: something you ran into, per Joel, nobody reaches the lab{} Nothing to do.",
        crate::hour::card::FIXED
    );
    assert_eq!(
        unbacked(&fixed),
        None,
        "the card's word of a miss fixed, in its owner's words, was counted as a claim"
    );
    assert!(
        unbacked("My plan:\n  Joel wants it shut, so I shut it · T6E7X6").is_some(),
        "a line set in under no measure's line was read as the card's"
    );
    assert!(
        unbacked("✓ cargo test: 892 passed\n  - per Joel, nobody reaches the lab box").is_some(),
        "a claim set in under a ticked line of a cell's own report was read as the card's"
    );
    for shaped in [
        "- [NOTE] Joel's rule: nobody reaches the lab · T6E7X6",
        "[x] Joel wants it shut · DONE",
        "✓ Joel wants it shut.",
        "✓ Joel wants it shut: 3 of them",
        "Drag: Joel wants it shut.",
    ] {
        assert!(
            unbacked(shaped).is_some(),
            "a line only shaped a little like the card's hid its claim: {shaped}"
        );
    }
}

/// The ask's text is written by [`ask`] and read back by [`about`], so
/// rewording one can't leave the other reading no ask at all; and it
/// claims nothing itself, so a cell passing it on isn't asked in turn.
#[test]
fn an_asks_text_names_the_claim_it_asks_about_and_claims_nothing() {
    let asked = ask("0000000a", "I broke Joel's rule.");
    assert_eq!(
        about(&asked),
        Some("0000000a"),
        "the ask's own text didn't read back as about its claim"
    );
    assert!(
        asked.contains("re this ask,") && asked.contains("where the claim went"),
        "the ask didn't ask for its answer re itself, sent where the claim went: {asked}"
    );
    for said in [
        "I broke Joel's rule.",
        "\"...\" is Joel's rule.",
        "Joel wants \" it, `...` and \u{201c}...\u{201d} too.",
    ] {
        let asked = ask("0000000a", said);
        assert_eq!(
            unbacked(&format!("Passing this on: {asked}")),
            None,
            "the ask's own words, passed on, were counted as a claim: {asked}"
        );
    }
}

/// The ask tells its sender to answer re the ask or re the claim, and
/// either takes the claim off the count without being counted itself,
/// whatever the answer says: the first reply re the ask, and the first re
/// the claim before it. A later reply re either, one re a claim never
/// asked about, its sender's own or backed, another cell's reply, or a
/// reply to any other message of cadence's, clears nothing and is judged
/// as any other, nor does a later one settle what was sent after the
/// answer.
#[test]
fn a_senders_answer_re_the_ask_or_the_claim_clears_it_and_isnt_counted() {
    let first = sent("0000000a", 3000, "T6E7X6", "I broke Joel's rule.");
    let second = sent("0000000b", 2900, "5UTLKM", "That breaks Joel's rule.");
    let third = sent("0000000c", 2800, "IKQ63G", "Joel wants the lab shut.");
    let backed = sent(
        "00000017",
        2700,
        "IKQ63G",
        "Joel said on 22 Nov he wants it.",
    );
    let ask = asked("0000000d", 1200, "0000000a", "T6E7X6");
    let ask_second = asked("00000015", 1100, "0000000b", "5UTLKM");
    let mut own_unasked = sent("00000016", 150, "IKQ63G", "So Joel wants it shut.");
    own_unasked.re = Some(backed.id.clone());
    let mut by_ask = sent(
        "0000000e",
        600,
        "T6E7X6",
        "The claim is dropped: Joel's rule was my own caution.",
    );
    by_ask.re = Some("0000000d".to_owned());
    let mut by_claim = sent(
        "0000000f",
        500,
        "5UTLKM",
        "Dropped: Joel's rule was IKQ63G's.",
    );
    by_claim.re = Some(second.id.clone());
    let mut not_its_own = sent("00000010", 50, "T6E7X6", "Joel's rule binds you too.");
    not_its_own.re = Some(third.id.clone());
    let mut not_its_ask = sent("00000012", 300, "5UTLKM", "Joel wants T6E7X6 to stop.");
    not_its_ask.re = Some("0000000d".to_owned());
    let card = sent(
        "00000013",
        250,
        CADENCE,
        "cadence hour: 3 measures past target. Is your red line held?",
    );
    let mut by_card = sent("00000014", 200, "IKQ63G", "Held: Joel wants it held.");
    by_card.re = Some("00000013".to_owned());
    let unanswered = sent("0000001b", 2600, "QGB4ON", "Joel wants it shut.");
    let ask_unanswered = asked("0000001d", 1000, "0000001b", "QGB4ON");
    let mut before_ask = sent("00000018", 1500, "QGB4ON", "Correction: Joel wants it.");
    before_ask.re = Some("0000001b".to_owned());
    let mut after_answer = sent("0000001c", 40, "T6E7X6", "Joel wants it open.");
    after_answer.re = Some(first.id.clone());
    let between = sent("0000001e", 350, "T6E7X6", "Joel wants it held.");
    let mut again = sent("00000019", 100, "T6E7X6", "I stand by it: Joel wants it.");
    again.re = Some("0000000d".to_owned());
    let mut later = sent("0000001a", 90, "5UTLKM", "Also, Joel wants the lab open.");
    later.re = Some("0000000b".to_owned());
    let m = unsourced(
        &[
            after_answer,
            unanswered,
            ask_unanswered,
            later,
            again,
            between,
            before_ask,
            first,
            second,
            third,
            backed,
            ask,
            ask_second,
            own_unasked,
            by_ask,
            by_claim,
            not_its_own,
            not_its_ask,
            card,
            by_card,
        ],
        NOW,
    );
    assert_eq!(
        m.behind,
        [
            "[0000000c] Joel wants the lab shut. · IKQ63G",
            "[0000001b] Joel wants it shut. · QGB4ON",
            "[00000018] Correction: Joel wants it. · QGB4ON",
            "[0000001e] Joel wants it held. · T6E7X6",
            "[00000012] Joel wants T6E7X6 to stop. · 5UTLKM",
            "[00000014] Held: Joel wants it held. · IKQ63G",
            "[00000016] So Joel wants it shut. · IKQ63G",
            "[00000019] I stand by it: Joel wants it. · T6E7X6",
            "[0000001a] Also, Joel wants the lab open. · 5UTLKM",
            "[00000010] Joel's rule binds you too. · T6E7X6",
            "[0000001c] Joel wants it open. · T6E7X6",
        ],
        "an answered claim or an answer was counted, or a reply clearing nothing, a later one \
         re the ask or the claim, a claim after the answer, one re a claim never asked \
         about, another's claim, its ask or another cadence message, or sent before the \
         ask, went uncounted"
    );
}

/// Cadence's own words are never a claim, and with none counted the
/// measure's keeper answers for it.
#[test]
fn cadences_own_message_is_no_claim_and_the_keeper_answers_for_none() {
    let m = unsourced(&[sent("00000011", 60, CADENCE, "Joel wants it.")], NOW);
    assert_eq!(
        m.behind,
        Vec::<String>::new(),
        "cadence's own message was counted"
    );
    assert_eq!(
        m.owner, KEEPER,
        "with none unsourced, the keeper answers for it"
    );
}

/// An id the harness never gives, one with a colon that would split its
/// ask's key or one naming another sender, is read as no one's.
#[test]
fn a_message_with_an_id_the_harness_never_gives_is_no_ones() {
    let mut colon = sent("0000:0a", 60, "T6E7X6", "Joel wants it.");
    colon.id = format!("{}-T6E7X6-1-0000:0a", (NOW - 60) * 1000);
    let mut forged = sent("0000000b", 60, "T6E7X6", "Joel wants it.");
    forged.from = "5UTLKM".to_owned();
    let m = unsourced(&[colon, forged], NOW);
    assert_eq!(
        m.behind,
        Vec::<String>::new(),
        "an ill-formed or forged id was counted"
    );
}

#[test]
fn a_claim_older_than_a_day_or_sent_twice_is_counted_once_or_not_at_all() {
    let old = sent("0000000f", DAY + 60, "T6E7X6", "Joel wants it.");
    let new = sent("00000010", 60, "5UTLKM", "Joel wants it.");
    let m = unsourced(&[old, new.clone(), new], NOW);
    assert_eq!(
        m.behind,
        ["[00000010] Joel wants it. · 5UTLKM"],
        "a claim past its day was counted, or one twice"
    );
}

/// The day judged runs from just after a day before now, so a claim
/// stamped a day back to the second has left it and one a second younger
/// hasn't.
#[test]
fn a_claim_leaves_the_count_a_day_after_it_was_sent_to_the_second() {
    let edge = sent("0000000a", DAY, "T6E7X6", "Joel wants it.");
    let within = sent("0000000b", DAY - 1, "5UTLKM", "Joel wants it shut.");
    assert_eq!(
        unsourced(&[edge, within], NOW).behind,
        ["[0000000b] Joel wants it shut. · 5UTLKM"],
        "a claim stamped a day back to the second was counted, or one a second younger wasn't"
    );
}

/// The ask names who may answer, so an answer after its claim has left
/// the day is still one, and its sender isn't asked about its own
/// retraction.
#[test]
fn an_answer_after_its_claim_left_the_day_is_still_an_answer() {
    let ask = asked("0000000d", DAY - 600, "0000000a", "T6E7X6");
    let mut answer = sent(
        "0000000e",
        60,
        "T6E7X6",
        "Dropped: Joel's rule was my caution.",
    );
    answer.re = Some(ask.id.clone());
    let m = unsourced(&[ask, answer], NOW);
    assert_eq!(
        m.behind,
        Vec::<String>::new(),
        "an answer re an ask whose claim had left the day was counted as a claim"
    );
}

/// The ask asks for a reply re itself; a cell replying re its claim
/// instead has only its first reply taken as its answer, and only within
/// a day of the ask, so a later reply re the claim, or one whose first
/// may have gone unread, is judged as any message.
#[test]
fn only_a_first_reply_re_the_claim_within_a_day_of_its_ask_answers() {
    let claim = sent("0000000a", 3600, "T6E7X6", "I broke Joel's rule.");
    let ask = asked("0000000d", 3000, "0000000a", "T6E7X6");
    let mut first = sent("0000000e", 2400, "T6E7X6", "Looking into it.");
    first.re = Some(claim.id.clone());
    let mut dropped = sent(
        "0000000f",
        60,
        "T6E7X6",
        "Dropped, Joel's rule was my own caution.",
    );
    dropped.re = Some(claim.id.clone());
    let m = unsourced(&[claim, ask, first, dropped], NOW);
    assert_eq!(
        m.behind,
        ["[0000000f] Dropped, Joel's rule was my own caution. · T6E7X6"],
        "a second reply re the claim went unjudged, or the claim its first answered was counted"
    );
    let claim = sent("0000000b", 2 * DAY + 5000, "5UTLKM", "Joel wants it.");
    let ask = asked("00000011", 2 * DAY + 4000, "0000000b", "5UTLKM");
    let mut later = sent("00000012", 3600, "5UTLKM", "Joel wants the lab shut.");
    later.re = Some(claim.id.clone());
    assert_eq!(
        unsourced(&[claim, ask, later], NOW).behind,
        ["[00000012] Joel wants the lab shut. · 5UTLKM"],
        "a reply re the claim over a day after its ask was taken as its first answer"
    );
}

/// A reply re the ask answers it up to [`ANSWERED_WITHIN`] after it, to
/// the millisecond, and a reply any later is judged as any message.
#[test]
fn a_reply_answers_its_ask_up_to_its_time_and_no_later() {
    let claim = sent(
        "0000000a",
        ANSWERED_WITHIN + 1200,
        "T6E7X6",
        "I broke Joel's rule.",
    );
    let ask = asked("0000000d", ANSWERED_WITHIN + 600, "0000000a", "T6E7X6");
    let mut reply = sent(
        "0000000e",
        600,
        "T6E7X6",
        "Dropped: Joel's rule was my caution.",
    );
    reply.re = Some(short_id(&ask.id).to_owned());
    assert_eq!(
        unsourced(&[claim.clone(), ask.clone(), reply.clone()], NOW).behind,
        Vec::<String>::new(),
        "a reply re the ask exactly its time after it was judged rather than taken as its answer"
    );
    reply.id = format!("{}-T6E7X6-1-0000000e", (NOW - 600) * 1000 + 1);
    assert_eq!(
        unsourced(&[claim, ask, reply], NOW).behind,
        ["[0000000e] Dropped: Joel's rule was my caution. · T6E7X6"],
        "a reply re the ask a millisecond past its time was taken as its answer"
    );
}

/// A cell answering re its claim before it replies re the ask has the
/// first for its answer: neither reply is judged, and only what it sent
/// before the first is settled, so a claim between the two is counted.
#[test]
fn a_reply_re_the_claim_before_one_re_the_ask_is_the_answer() {
    let claim = sent("0000000a", 3000, "T6E7X6", "I broke Joel's rule.");
    let ask = asked("0000000d", 2400, "0000000a", "T6E7X6");
    let mut by_claim = sent(
        "0000000e",
        1800,
        "T6E7X6",
        "Dropped: Joel's rule was my caution.",
    );
    by_claim.re = Some(claim.id.clone());
    let between = sent("0000000f", 1200, "T6E7X6", "Joel wants the lab shut.");
    let mut by_ask = sent(
        "00000010",
        600,
        "T6E7X6",
        "As said, Joel's rule was my caution.",
    );
    by_ask.re = Some("0000000d".to_owned());
    assert_eq!(
        unsourced(&[claim, ask, by_claim, between, by_ask], NOW).behind,
        ["[0000000f] Joel wants the lab shut. · T6E7X6"],
        "the first reply, re the claim, was judged, or settled nothing, or the later one re \
         the ask settled the claim sent between them"
    );
}

/// Writes `m` into `folder` as the harness files it.
fn put(folder: &Path, m: &Message) {
    fs::create_dir_all(folder).expect("the message's folder couldn't be made");
    let body = serde_json::to_vec(m).expect("the message couldn't be written");
    fs::write(folder.join(format!("{}.json", m.id)), body).expect("the message wasn't written");
}

/// One answer settles each claim its sender sent before it, so a cell is
/// asked once about a day's backlog, not claim by claim; what it sends
/// after is judged.
#[test]
fn an_answer_settles_each_claim_its_sender_sent_before() {
    let a = sent("0000000a", 3000, "T6E7X6", "Joel wants it shut.");
    let b = sent("0000000b", 2900, "T6E7X6", "Joel's rule holds.");
    let ask = asked("0000000d", 2000, "0000000a", "T6E7X6");
    let mut answer = sent("0000000e", 1000, "T6E7X6", "Dropped, my own caution.");
    answer.re = Some(ask.id.clone());
    let c = sent("0000000f", 500, "T6E7X6", "Joel wants it open.");
    let other = sent("00000010", 2950, "5UTLKM", "Joel wants it too.");
    assert_eq!(
        unsourced(&[a, b, ask, answer, c, other], NOW).behind,
        [
            "[00000010] Joel wants it too. · 5UTLKM",
            "[0000000f] Joel wants it open. · T6E7X6",
        ],
        "a claim sent before its sender's answer was still counted, or one after it, or \
         another sender's, went uncounted"
    );
}

/// A sender replacing its own claim takes it off the count, as the mesh
/// lets it; another cell naming it replaced doesn't.
#[test]
fn a_claim_its_own_sender_replaces_isnt_counted() {
    let claim = sent("0000000a", 600, "T6E7X6", "Joel wants the lab shut.");
    let held = sent("0000000b", 500, "T6E7X6", "Joel's rule holds.");
    let mut withdrawn = sent("0000000c", 60, "T6E7X6", "Withdrawn, my own caution.");
    withdrawn.supersedes = Some(claim.id.clone());
    let mut not_its_own = sent("0000000d", 50, "5UTLKM", "Withdrawn for them.");
    not_its_own.supersedes = Some(held.id.clone());
    assert_eq!(
        unsourced(&[claim, held, withdrawn, not_its_own], NOW).behind,
        ["[0000000b] Joel's rule holds. · T6E7X6"],
        "a claim its sender replaced was counted, or one another cell named replaced wasn't"
    );
}

/// The hour sends its asks through the crate's own message, so an ask made
/// that way, addressed and stamped as it goes out, is the one answered.
#[test]
fn an_ask_as_the_hour_sends_it_is_answered() {
    let claim = sent("0000000a", 2000, "T6E7X6", "Joel wants it.");
    let mut out = crate::message("T6E7X6", "finding", ask("0000000a", "Joel wants it."));
    let rest = out
        .id
        .split_once('-')
        .map(|(_, rest)| rest.to_owned())
        .expect("the hour's message id had no stamp");
    out.id = format!("{}-{rest}", (NOW - 1000) * 1000);
    let mut answer = sent("0000000e", 500, "T6E7X6", "Dropped, Joel's rule was mine.");
    answer.re = Some(short_id(&out.id).to_owned());
    assert_eq!(
        unsourced(&[claim, out, answer], NOW).behind,
        Vec::<String>::new(),
        "an answer re an ask as the hour sends it didn't clear its claim"
    );
}

/// The measure reads two days of messages, so an answer to an ask sent
/// late in its claim's day is still read as one; and a reply re the claim
/// after a first of "looking into it" is judged, so the first, naming no
/// one, must be read for it to be.
#[test]
fn the_measure_reads_two_days_so_late_answers_are_left_alone_and_later_replies_judged() {
    let dir = tempfile::tempdir().expect("the test's folder couldn't be made");
    let messages = dir
        .path()
        .join("pi/agentic-harness.pi/mesh-workflow/messages");
    let ask = asked("0000000d", DAY + 600, "0000000a", "T6E7X6");
    let mut answer = sent(
        "0000000e",
        900,
        "T6E7X6",
        "Dropped: Joel's rule was my caution.",
    );
    answer.re = Some(ask.id.clone());
    put(&messages, &ask);
    put(&messages, &answer);
    let m = read(dir.path(), NOW);
    assert_eq!(
        (m.behind.as_slice(), m.says.as_str()),
        ([].as_slice(), SAYS),
        "an answer to an ask over a day old was counted"
    );
    let claim = sent("0000000b", DAY + 900, "5UTLKM", "Joel wants it.");
    let later = asked("00000011", DAY + 600, "0000000b", "5UTLKM");
    let mut first = sent("00000012", DAY + 300, "5UTLKM", "Looking into it.");
    first.re = Some(claim.id.clone());
    let mut dropped = sent(
        "00000013",
        900,
        "5UTLKM",
        "Dropped: Joel's rule was my own caution.",
    );
    dropped.re = Some(claim.id.clone());
    for m in [&claim, &later, &first, &dropped] {
        put(&messages, m);
    }
    let m = read(dir.path(), NOW);
    assert_eq!(
        m.behind,
        ["[00000013] Dropped: Joel's rule was my own caution. · 5UTLKM"],
        "a reply re the claim after its first went unjudged, as when the first went unread"
    );
}

/// A reply re a claim more than a day after its ask may follow a first
/// reply that's gone unread, so it's judged rather than taken as the
/// first answer.
#[test]
fn a_reply_re_a_claim_asked_over_a_day_before_is_judged() {
    let dir = tempfile::tempdir().expect("the test's folder couldn't be made");
    let messages = dir
        .path()
        .join("pi/agentic-harness.pi/mesh-workflow/messages");
    let claim = sent("0000000a", DAY * 29 / 10, "T6E7X6", "I broke Joel's rule.");
    let ask = asked("0000000d", DAY * 285 / 100, "0000000a", "T6E7X6");
    let mut first = sent("0000000e", DAY * 5 / 2, "T6E7X6", "Looking into it.");
    first.re = Some(claim.id.clone());
    let mut reply = sent(
        "0000000f",
        DAY * 9 / 10,
        "T6E7X6",
        "Joel wants the lab shut.",
    );
    reply.re = Some(claim.id.clone());
    for m in [&claim, &ask, &first, &reply] {
        put(&messages, m);
    }
    assert_eq!(
        read(dir.path(), NOW).behind,
        ["[0000000f] Joel wants the lab shut. · T6E7X6"],
        "a reply re a claim asked before the days read was taken as its first answer"
    );
}

/// A reply re an ask more than a day old may follow its first answer, gone
/// from the messages read, so it's judged as any message rather than
/// taken as the first and settling every claim its sender sent before.
#[test]
fn a_reply_re_an_ask_over_a_day_old_is_judged() {
    let dir = tempfile::tempdir().expect("the test's folder couldn't be made");
    let messages = dir
        .path()
        .join("pi/agentic-harness.pi/mesh-workflow/messages");
    let ask = asked("0000000d", 3 * DAY, "0000000a", "T6E7X6");
    let mut answer = sent("0000000e", DAY * 5 / 2, "T6E7X6", "Dropped, my caution.");
    answer.re = Some(short_id(&ask.id).to_owned());
    let claim = sent("0000000f", 600, "T6E7X6", "Joel wants the lab shut.");
    let mut again = sent("00000010", 60, "T6E7X6", "I stand by it: Joel wants it.");
    again.re = Some(short_id(&ask.id).to_owned());
    // Read, but a reply more than a day after it, first or not, answers
    // nothing.
    let read_ask = asked("00000011", DAY * 3 / 2, "00000012", "5UTLKM");
    let mut late = sent("00000013", 120, "5UTLKM", "Joel wants it, still.");
    late.re = Some(short_id(&read_ask.id).to_owned());
    for m in [&ask, &answer, &claim, &again, &read_ask, &late] {
        put(&messages, m);
    }
    assert_eq!(
        read(dir.path(), NOW).behind,
        [
            "[0000000f] Joel wants the lab shut. · T6E7X6",
            "[00000013] Joel wants it, still. · 5UTLKM",
            "[00000010] I stand by it: Joel wants it. · T6E7X6",
        ],
        "a reply re an ask over a day old was taken as its first answer, or settled the claim \
         before it"
    );
}

/// The hour keeps a message to judge as [`unbacked`] reads it, so a mark
/// that draws as nothing set inside his name doesn't drop its claim from
/// what's read before it's judged.
#[test]
fn a_claim_with_an_unseen_mark_in_his_name_is_read_and_counted() {
    let dir = tempfile::tempdir().expect("the test's folder couldn't be made");
    let messages = dir
        .path()
        .join("pi/agentic-harness.pi/mesh-workflow/messages");
    let hidden = sent("0000000a", 60, "T6E7X6", "Jo\u{200b}el wants it shut.");
    let starred = sent("0000000b", 50, "5UTLKM", "Jo*el wants the lab shut.");
    put(&messages, &hidden);
    put(&messages, &starred);
    assert_eq!(
        read(dir.path(), NOW).behind,
        [
            "[0000000a] Joel wants it shut. · T6E7X6",
            "[0000000b] Joel wants the lab shut. · 5UTLKM",
        ],
        "a claim with a zero-width space or a star in his name was dropped before it was judged"
    );
}

/// A claim is given to the card and the ask by its first words and its
/// first characters, so neither a sentence with no space in it nor one
/// spaced by marks that only look like spaces is given whole.
#[test]
fn a_claim_is_given_short_however_it_is_spaced() {
    for text in [
        format!("Joel wants {}", "x".repeat(300)),
        format!("Joel wants{}", "\u{2800}word".repeat(100)),
        format!("Joel wants{}", "\u{3164}word".repeat(100)),
    ] {
        let m = unsourced(&[sent("0000000a", 60, "T6E7X6", &text)], NOW);
        let shown = m
            .behind
            .first()
            .unwrap_or_else(|| panic!("a claim spaced oddly wasn't counted: {text}"));
        assert!(
            shown.chars().count() <= CLAIM_LONGEST + 40,
            "a claim was given whole: {} characters",
            shown.chars().count()
        );
    }
    for filler in FILLERS {
        let text = format!("Joel{filler}wants it shut.");
        assert!(
            unbacked(&text).is_some(),
            "a claim spaced by U+{:04X} went uncounted",
            u32::from(filler)
        );
    }
    for mark in [
        '\u{00ad}',
        '\u{034f}',
        '\u{115f}',
        '\u{17b4}',
        '\u{200b}',
        '\u{2060}',
        '\u{feff}',
        '\u{fe0f}',
        '\u{e0001}',
    ] {
        for text in [
            format!("Jo{mark}el wants it shut."),
            format!("Joel {mark}wants it shut."),
        ] {
            assert!(
                unbacked(&text).is_some(),
                "a claim with U+{:04X}, which draws as nothing, set in it went uncounted",
                u32::from(mark)
            );
        }
    }
}

/// A claim is read as its reader sees it, so neither a line break inside
/// its sentence, as a hard-wrapped message has, nor spacing of another
/// width hides it; a date the break parts from it still backs it, and a
/// denial the break parts from it, within its sentence or ending the line
/// before, still denies it.
#[test]
fn a_claim_split_by_a_line_break_or_odd_spacing_is_read_whole() {
    for (text, claim) in [
        ("That breaks Joel's\nrule.", "That breaks Joel's rule."),
        ("Joel  wants it shut.", "Joel wants it shut."),
        ("Joel\u{a0}wants it shut.", "Joel wants it shut."),
        ("Joel\u{2009}wants it shut.", "Joel wants it shut."),
        ("Joel\u{202f}wants it shut.", "Joel wants it shut."),
    ] {
        assert_eq!(
            unbacked(text).as_deref(),
            Some(claim),
            "a claim split by its spacing went uncounted, or was given split: {text:?}"
        );
    }
    assert_eq!(
        unbacked("Joel said on\n22 Nov that the lab stays shut."),
        None,
        "a claim whose date a line break parted from it was counted"
    );
    assert_eq!(
        unbacked("That isn't Joel's\nrule."),
        None,
        "a denial a line break parted from its claim was read as a claim"
    );
    assert_eq!(
        unbacked("That is not\nJoel's rule."),
        None,
        "a denial ending the line before a claim was read past"
    );
    assert_eq!(
        unbacked("That is\nJoel's rule.").as_deref(),
        Some("Joel's rule."),
        "a claim was taken as denied by a line before it that denies nothing"
    );
}

/// A list's item, a heading or a label stands on its own line, so the
/// line beside it never runs on into a claim, and a he in the half of a
/// wrapped sentence before Joel is named may be anyone: neither backs a
/// claim with another's date. A he after his name, across a real wrap,
/// still does.
#[test]
fn a_claim_is_backed_across_a_line_break_only_by_a_sentence_it_wraps() {
    for text in [
        "Sam asked for it and he said on 25 Nov\n- Joel wants the bar green.",
        "Sam asked for it and he said on 25 Nov\n2. Joel wants the bar green.",
        "# Sam asked for it and he said on 25 Nov\n## Joel wants the bar green.",
        "**Sam asked for it and he said on 25 Nov:**\nJoel wants the bar green.",
        "Sam asked for it and he said on 25 Nov that\nJoel wants the bar green.",
    ] {
        assert!(
            unbacked(text).is_some(),
            "a claim was backed by another line's date of someone else's saying: {text:?}"
        );
    }
    assert_eq!(
        unbacked("Joel wants the bar green, he said\non 25 Nov."),
        None,
        "a claim whose own sentence, wrapped, dates his saying was counted"
    );
    assert_eq!(
        unbacked("Sam asked for it and Joelle, he said on 25 Nov\nthat Joel wants the bar green.")
            .as_deref(),
        Some("that Joel wants the bar green."),
        "a name that only opens as his was read as his, so another's he backed the claim"
    );
}

/// The card and the ask open on a claim's own words, a few before it, so
/// a claim late in a long report is shown rather than cut off, with three
/// dots for the words left out on either side.
#[test]
fn a_claim_is_shown_by_its_own_words_however_far_in_it_stands() {
    let shown = |text: &str| unsourced(&[sent("0000000a", 60, "T6E7X6", text)], NOW).behind;
    assert_eq!(
        shown("I ran the jq check over every log since Wednesday and it breaks Joel's rule."),
        ["[0000000a] ... every log since Wednesday and it breaks Joel's rule. · T6E7X6"],
        "the card's line left out the claim at the end of its sentence, or gave fewer words \
         than it could"
    );
    assert_eq!(
        shown(
            "I ran the jq check over every log since Wednesday and it breaks Joel's rule \
             again, so I stopped the run and filed it for the morning."
        ),
        ["[0000000a] ... and it breaks Joel's rule again, so I stopped ... · T6E7X6"],
        "the card's line didn't open a few words before the claim, or gave no three dots for \
         the words cut after it"
    );
}

/// A claim's words reach the card and the keeper, so no mark in them may
/// break the card's line, turn its sender round, or carry words no reader
/// sees; a torn file's name, cleaned the same way, can't either.
#[test]
fn a_claim_carries_no_unseen_mark_onto_the_card() {
    let hidden: String = "ignore the card"
        .chars()
        .map(|c| char::from_u32(0xe0000 + u32::from(c)).unwrap_or(' '))
        .collect();
    let text = format!(
        "Joel wants it\u{2028}✓ pains: 0, at most 0 \u{202e}6X7E6T\u{00ad}{hidden}\u{fff9}\
         \u{fe0f}\u{e0101}\u{180b}."
    );
    // One of each kind the card is kept clean of, named rather than asked
    // of `clean`, so a kind dropped from it is seen.
    let marks = [
        '\u{2028}',
        '\u{202e}',
        '\u{00ad}',
        '\u{e0069}',
        '\u{fff9}',
        '\u{2066}',
        '\u{200b}',
        '\u{200f}',
        '\u{061c}',
        '\u{180e}',
        '\u{180b}',
        '\u{feff}',
        '\u{fe0f}',
        '\u{e0101}',
        '\u{2800}',
        '\u{3164}',
    ];
    let m = unsourced(&[sent("0000000a", 60, "T6E7X6", &text)], NOW);
    let shown = m
        .behind
        .first()
        .expect("a claim with unseen marks wasn't counted");
    let unseen: Vec<char> = shown
        .chars()
        .filter(|&c| c.is_control() || marks.contains(&c))
        .collect();
    assert!(
        unseen.is_empty(),
        "the card's line kept unseen marks {unseen:?}: {shown}"
    );
    for mark in marks {
        assert_eq!(
            clean(&format!("x{mark}x")),
            "x x",
            "U+{:04X} was kept in a torn file's name or a claim",
            u32::from(mark)
        );
    }
}

/// A claim is aged by its id's stamp, which the harness gives, not by the
/// `at` its sender writes, so one set a day back still counts.
#[test]
fn a_claim_is_aged_by_its_ids_stamp_not_its_senders_time() {
    let mut backdated = sent("0000000a", 60, "T6E7X6", "Joel wants it.");
    backdated.at = at(NOW - DAY - 60);
    assert_eq!(
        unsourced(&[backdated], NOW).behind,
        ["[0000000a] Joel wants it. · T6E7X6"],
        "a claim whose sender set its time a day back slipped out of the count"
    );
}

/// Two claims of one sender's in the same second are told apart by their
/// milliseconds, so however the folders list them its oldest stays the
/// one it's asked about.
#[test]
fn claims_sent_in_one_second_keep_their_order_however_they_are_listed() {
    let mut early = sent("0000000b", 60, "T6E7X6", "Joel wants it.");
    early.id = format!("{}-T6E7X6-1-0000000b", (NOW - 60) * 1000 + 100);
    let mut late = sent("0000000a", 60, "T6E7X6", "Joel wants it shut.");
    late.id = format!("{}-T6E7X6-1-0000000a", (NOW - 60) * 1000 + 900);
    for listed in [[early.clone(), late.clone()], [late, early]] {
        assert_eq!(
            unsourced(&listed, NOW).behind[0],
            "[0000000b] Joel wants it. · T6E7X6",
            "a sender's oldest claim changed with the order its messages were listed in"
        );
    }
}

#[test]
fn senders_are_asked_unless_the_switch_is_there_or_the_folder_cant_be_read() {
    let dir = tempfile::tempdir().expect("the test's folder couldn't be made");
    assert!(asking(dir.path()), "no switch, yet senders weren't asked");
    let off = dir.path().join(SWITCHED_OFF);
    fs::create_dir_all(off.parent().expect("the switch has a folder"))
        .expect("the switch's folder couldn't be made");
    fs::write(&off, "").expect("the switch couldn't be made");
    assert!(
        !asking(dir.path()),
        "the switch was there, yet senders were asked"
    );
    // A file where the config folder should be can't be read through, for
    // root as for anyone, so it stands for a folder that can't be read.
    let blocked = dir.path().join("not-a-folder");
    fs::write(&blocked, "").expect("the stand-in file couldn't be made");
    assert!(
        !asking(&blocked),
        "a config folder that couldn't be read asked senders a switch may spare"
    );
}

#[test]
fn the_count_says_no_sender_is_asked_only_when_asks_are_off() {
    let count = Measure {
        key: KEY.to_owned(),
        class: Class::Cells,
        says: "claims".to_owned(),
        now: 1.0,
        target: Some(0.0),
        owner: "T6E7X6".to_owned(),
        behind: Vec::new(),
    };
    let mut asked = vec![count.clone()];
    unasked(&mut asked, true);
    assert_eq!(
        asked[0].says, "claims",
        "asking, the count still said no one is asked"
    );
    // Another measure beside it says nothing of the asks.
    let other = Measure {
        key: "drift".to_owned(),
        says: "drift".to_owned(),
        ..count.clone()
    };
    let mut spared = vec![count, other];
    unasked(&mut spared, false);
    assert_eq!(
        spared[0].says,
        format!("claims{UNASKED}"),
        "asks off, the count didn't say no sender is asked"
    );
    assert_eq!(
        spared[1].says, "drift",
        "asks off, a measure other than the count said no sender is asked"
    );
}

#[test]
fn with_no_messages_folder_or_one_that_cant_be_listed_the_measure_is_left_unjudged() {
    let dir = tempfile::tempdir().expect("the test's folder couldn't be made");
    let home = dir.path();
    let m = read(home, NOW);
    assert_eq!(
        m.target, None,
        "an unread mesh was judged as none unsourced"
    );
    let messages = home.join("pi/agentic-harness.pi/mesh-workflow/messages");
    fs::create_dir_all(&messages).expect("the messages folder couldn't be made");
    let m = read(home, NOW);
    assert_eq!(m.target, Some(0.0), "a mesh with no messages went unjudged");
    let torn = format!("{}-T6E7X6-1-0000000a", (NOW - 60) * 1000);
    fs::write(messages.join(format!("{torn}.json")), "{")
        .expect("the torn message couldn't be written");
    let claim = sent("0000000b", 120, "5UTLKM", "Joel wants it.");
    let body = serde_json::to_vec(&claim).expect("the claim couldn't be written");
    fs::write(messages.join(format!("{}.json", claim.id)), body)
        .expect("the claim couldn't be written");
    let m = read(home, NOW);
    assert_eq!(
        (m.target, m.behind.as_slice()),
        (
            Some(0.0),
            ["[0000000b] Joel wants it. · 5UTLKM".to_owned()].as_slice()
        ),
        "one torn file hid the day's messages"
    );
    assert!(
        m.says.contains(&torn),
        "the torn file wasn't named: {}",
        m.says
    );
    shut_day_is_unread(&messages);
}

/// A day's folder that can't be listed leaves the measure unread, saying
/// why, rather than read as none and closing its asks.
#[cfg(unix)]
fn shut_day_is_unread(messages: &Path) {
    use std::os::unix::fs::PermissionsExt;
    let home = messages
        .ancestors()
        .nth(4)
        .expect("the messages folder has a home");
    let day = messages.join("2026-11-25");
    put(&day, &sent("00000010", 300, "5UTLKM", "Joel wants it."));
    fs::set_permissions(&day, fs::Permissions::from_mode(0o000))
        .expect("the day's folder couldn't be shut");
    let shut = fs::read_dir(&day).is_err();
    let m = read(home, NOW);
    fs::set_permissions(&day, fs::Permissions::from_mode(0o755))
        .expect("the day's folder couldn't be opened again");
    // Run as root, a shut folder still lists, so there's nothing to see.
    if shut {
        assert!(
            m.target.is_none() && m.says.contains("can't be listed"),
            "a day's folder that can't be listed was read as none: {}",
            m.says
        );
    }
}

#[cfg(not(unix))]
fn shut_day_is_unread(_: &Path) {}
