//! How an act's answer and a failed run read, and what a node is
//! handed of a stop.

use serde_json::json;

mod copies;

use super::{
    ACT_SAID, Act, Answer, CUT, Failed, Gift, HERE_SAID, NODE_SAID, Reached, Road, WORDS_MOST,
    asked, by_hand, copy, read, run_failed,
};

/// How `answer` to an act reads: which way, and for a failure
/// whether it never ran, what it holds back, its machine or,
/// alone, the stop a node refused or one never sent, and why; for
/// an act left to the run, who said so, the machine of itself or
/// another.
fn reads(answer: Result<&str, &str>) -> (&'static str, bool, &'static str, String) {
    let answer = answer.map(str::to_owned).map_err(str::to_owned);
    match read(answer, "mycelium can't run: ") {
        Answer::Done => ("done", false, "", String::new()),
        Answer::Unkept(why, its_own) => {
            let who = if its_own { "itself" } else { "another" };
            ("unkept", false, who, why.unwrap_or_default())
        }
        Answer::Failed(failed) => {
            let holds = match (failed.alone, failed.refused) {
                (false, false) => "machine",
                (true, false) => "unsent",
                (true, true) => "refused",
                (false, true) => "refused, yet not alone",
            };
            ("failed", failed.never_ran, holds, failed.why)
        }
    }
}

#[test]
fn an_act_names_its_realm_first_and_its_machine_and_stop_after_the_options_end() {
    let room = |realm: Option<&str>| Reached {
        machine: "room".to_owned(),
        realm: realm.map(str::to_owned),
        asked: true,
    };
    let standing = json!({"words": "stop", "resumed": null});
    let resumed = json!({"words": "stop", "resumed": {"at": 5}});
    let words =
        |act: Act<'_>, name: &str, realm: Option<&str>| asked(act, name, &room(realm), 9).join(" ");
    assert_eq!(
        words(Act::Keep(&standing), "n", Some("work")),
        concat!(
            "stops keep --realm work -- room ",
            r#"{"id":"n","resumed":null,"sent":9,"words":"stop"}"#
        ),
        "a standing stop is a keep of its copy, in the realm the machine is reached in, \
         saying when it was sent"
    );
    assert_eq!(
        (
            words(Act::Keep(&resumed), "n", None),
            words(Act::End("here", 7), "n", None)
        ),
        (
            r#"stops keep -- room {"id":"n","resumed":{"at":5},"sent":9,"words":"stop"}"#
                .to_owned(),
            concat!(
                r#"stops keep -- room {"id":"n","resumed":{"at":7,"by":"pineapple, "#,
                r#"which keeps it no longer on here"},"sent":9}"#
            )
            .to_owned()
        ),
        "a stop resumed is a keep of its copy as resumed, so a node holds what refuses \
         the stop sent before it; one kept here no longer is a keep too, of a bare \
         copy that says it was resumed, as of the moment given and not of when it \
         was sent, and never a drop; each comes after the options' end"
    );
}

#[test]
fn only_the_word_for_the_act_asked_reads_as_done() {
    let done = ("done", false, "", String::new());
    assert_eq!(
        reads(Ok("kept slack-C1-1.0\n")),
        done,
        "a keep kept, whatever follows the word"
    );
    for (said, why) in [
        ("dropped\n", "mycelium didn't answer `kept`: dropped"),
        ("keptish\n", "mycelium didn't answer `kept`: keptish"),
        ("not kept\n", "mycelium didn't answer `kept`: not kept"),
        (" \n", "mycelium answered nothing"),
    ] {
        assert_eq!(
            reads(Ok(said)),
            ("failed", false, "machine", why.to_owned()),
            "{said:?} doesn't say the copy is kept, so the stop is given again"
        );
    }
}

#[test]
fn how_the_client_ended_says_whether_the_run_is_asked_or_the_act_failed() {
    for (status, who, whose) in [
        (78, Some(NODE_SAID), "itself"),
        (76, Some(ACT_SAID), "another"),
        (64, Some(HERE_SAID), "another"),
        (77, None, "itself"),
    ] {
        let said = format!("mycelium: of (exit status: 65), not for it (exit status: {status})");
        let told = who.map_or_else(String::new, |who| format!("{who}{said}"));
        assert_eq!(
            reads(Err(&said)),
            ("unkept", false, whose, told),
            "ending {status}, the act isn't for the machine, and what was said of why \
             is kept to tell, opened by who is known to have said it; only the \
             machine's own node, or its end of the link, says it of the machine itself"
        );
    }
    let room = "r".repeat(34);
    let old = format!(
        "mycelium: too-old: {room}'s link here is too old to carry a stop's record \
         (exit status: 76)"
    );
    let (.., told) = reads(Err(&old));
    assert!(
        told.starts_with(&format!("{ACT_SAID}mycelium: too-old: {room}'s link here ")),
        "the longest of the lines its owners word for 76, of a room named in 34 \
         characters, still says whose is too old in the start that is told: {told}"
    );
    let unreached = "mycelium: unreached: no link reaches room now (exit status: 69)";
    assert_eq!(
        reads(Err(unreached)),
        ("failed", true, "machine", unreached.to_owned()),
        "one the act never reached never ran it, as a run that never ran"
    );
    for refused in [
        "mycelium: refused: its folder holds 256 stops (exit status: 65)",
        "mycelium: said (exit status: 78) of another (exit status: 65)",
    ] {
        assert_eq!(
            reads(Err(refused)),
            ("failed", false, "refused", refused.to_owned()),
            "a record a node refused failed alone, whatever else its machine takes, \
             as one its node answered, and no run is asked"
        );
    }
    for said in [
        "mycelium: unknown: room didn't answer within 30 s (exit status: 75)",
        "mycelium: No such file or directory (os error 2) (exit status: 1)",
        "mycelium: cut off (exit status: 78) (signal: 9 (SIGKILL))",
        "mycelium: (exit status: 78 )",
    ] {
        assert_eq!(
            reads(Err(said)),
            ("failed", false, "machine", said.to_owned()),
            "any other end is a failure that may have reached it, and no run is asked"
        );
    }
    let unsent = "mycelium can't run: Argument list too long (os error 7)";
    assert_eq!(
        reads(Err(unsent)),
        ("failed", false, "unsent", unsent.to_owned()),
        "an act that couldn't start here sent nothing, so it too failed alone"
    );
    for printed in [
        "mycelium can't run: so it printed (exit status: 1)",
        "mycelium can't run: so it printed (signal: 9 (SIGKILL))",
        "mycelium can't run: so it printed (signal: 34)",
    ] {
        assert_eq!(
            (
                reads(Err(printed)),
                run_failed(printed, None, "mycelium can't run: ").alone,
            ),
            (("failed", false, "machine", printed.to_owned()), false),
            "a client that started ended with a status or by a signal, so what it \
             or a machine's run printed, opening as one that couldn't start does, \
             is no act or run unsent"
        );
    }
    assert!(
        run_failed(unsent, None, "mycelium can't run: ").alone,
        "and a run that couldn't start here is one unsent, as an act"
    );
}

#[test]
fn a_copy_holds_what_a_guard_reads_under_the_name_kept_here_with_its_words_cut() {
    let long = "\u{e9}".repeat(WORDS_MOST + 1);
    let record = json!({
        "id": "slack:C1:1.0", "shadow": false, "said_by": "U1", "where": "there",
        "words": long, "said_at": "1.0", "heard_at": 2, "by_joel": false,
        "reaches": ["everything"], "fell_back": false, "resumed": null,
        "widened": {"at": 1, "by": "joel"}, "stopped_by": null,
    });

    let copied = copy("slack-C1-1.0", &record, 7);

    let cut = format!("{}{CUT}", "\u{e9}".repeat(WORDS_MOST));
    assert_eq!(
        copied,
        json!({
            "id": "slack-C1-1.0", "shadow": false, "said_by": "U1", "where": "there",
            "words": cut, "reaches": ["everything"], "resumed": null, "sent": 7,
        }),
        "only what a guard reads, the id the file's name, when it was sent, the words \
         cut by characters"
    );
    let mut whole = record.clone();
    whole["words"] = json!("\u{e9}".repeat(WORDS_MOST));
    assert_eq!(
        copy("n", &whole, 0)["words"],
        whole["words"],
        "words no longer than the most are kept whole"
    );
    assert_eq!(
        copy("n", &json!({"shadow": false, "sent": 1}), 3),
        json!({"id": "n", "shadow": false, "sent": 3}),
        "a field the record lacks is left out"
    );
}

#[test]
fn a_refused_resume_or_end_names_the_drop_as_a_person_types_it_and_a_stop_names_none() {
    let refused = || Failed {
        why: "its node refused".to_owned(),
        never_ran: false,
        alone: true,
        refused: true,
        road: Road::Act,
    };
    let at = |machine: &str, realm: Option<&str>| Reached {
        machine: machine.to_owned(),
        realm: realm.map(str::to_owned),
        asked: true,
    };
    let (odd, plain) = (at("room one", Some("my work")), at("room-1", None));
    let unrefused = Failed {
        refused: false,
        ..refused()
    };
    let holds = "a copy of the stop standing there, if one is, holds while this is refused, \
                 and should that last, a person ends it by mycelium";
    let drop_by = |typed: &str| {
        Some(format!(
            "{holds}{typed}, typed on the machine that made it, whose word alone its \
             node takes"
        ))
    };
    assert_eq!(
        (
            by_hand(&refused(), Gift::Resume, &odd, "stop-all-1"),
            by_hand(&refused(), Gift::Removal, &plain, "slack-C1-1.000000"),
            by_hand(&refused(), Gift::Resume, &at("nothing", Some("all")), "3"),
            by_hand(&refused(), Gift::Stop, &plain, "stop-all-1"),
            by_hand(&unrefused, Gift::Resume, &plain, "stop-all-1"),
        ),
        (
            drop_by(" --realm 'my work' stops drop -- 'room one' stop-all-1"),
            drop_by(" stops drop -- room-1 slack-C1-1.000000"),
            drop_by(" --realm 'all' stops drop -- 'nothing' '3'"),
            None,
            None,
        ),
        "a refused resume or end names the drop with its realm, machine and name, each \
         as a shell takes it, one that reads as no name in quotes as the line's head \
         says it, and where it is typed; a refused stop, and a failure \
         that was no refusal, name none"
    );
    let unwhole = at("r\u{e9}sum\u{e9}", None);
    assert_eq!(
        by_hand(&refused(), Gift::Resume, &unwhole, "stop-all-1"),
        Some(format!(
            "{holds} stops drop, typed on the machine that made it, and after a -- with \
             the machine's name and the stop's whole, neither taken from a name this \
             line marks, the machine being (perhaps not to the letter) \
             'r\u{e9}sum\u{e9}' and the stop stop-all-1"
        )),
        "a machine whose name the line can't say to the letter has the drop named \
         without its words, and each name said marked after it, beside the \
         words they go with"
    );
    let far = at("room one", Some("b\u{fc}ro"));
    let said = by_hand(&refused(), Gift::Resume, &far, "stop-all-1").unwrap_or_default();
    assert!(
        said.ends_with(
            "said here as (perhaps not to the letter) 'b\u{fc}ro', and after a -- with \
             the machine's name and the stop's whole, neither taken from a name this \
             line marks, the machine being 'room one' and the stop stop-all-1"
        ),
        "a realm the line can't say to the letter loses the drop its words too, so \
         each name is said after it as a shell takes it, though both are whole: {said}"
    );
    let quoted = at("it's", Some("work's"));
    let said = by_hand(&refused(), Gift::Resume, &quoted, "stop-all-1").unwrap_or_default();
    assert!(
        said.ends_with(
            "said here as (perhaps not to the letter) 'work'\\''s', and after a -- with \
             the machine's name and the stop's whole, neither taken from a name this \
             line marks, the machine being (perhaps not to the letter) 'it'\\''s' and \
             the stop stop-all-1"
        ),
        "a realm and a machine whose only fault is a quote of its own lose the drop \
         its words as well, and each is said marked beside it: {said}"
    );
}
