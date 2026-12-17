//! A page's words: a talk, and an answer in the person's own words, that
//! the sites' server asks for a page of the person's (modules/local-sites),
//! said to the node as pressed on a surface of their own, `page`
//! (asker.rs's `PAGE`). A session's harness reads that word on the line
//! and leaves the line out of what tells it a person is behind the
//! session: the words start its turn and read as the person's, and by
//! themselves let nothing be posted, approved or merged in their name.
//!
//! Words are a page's on either of two grounds. Who sent them is asked
//! of their connection (asker.rs's `the_sites`), whatever the ask says
//! of a key, and the sites' server's are a page's. And an ask that
//! says `page: true` is taken at its word whoever sent it: the mark
//! only takes away what the words may do, so a sender's own say is
//! enough to lower them, and the sites' server says it on every word
//! it sends. A steer naming no surface reads at a session as the
//! person's own line, so a page's words must never go so, as they
//! would where the account's manager was a moment silent. The journal
//! says each one taken on its word alone.
//!
//! Only words are marked: a pick of a choice a session offers goes from
//! that server as from any program, naming no surface, and one that
//! bids on a post in the person's name is refused for want of their
//! key (wants/bid.rs). Nothing is refused here: words that say nothing
//! of a page, from a sender not shown to be the sites' server, are
//! steered as every such ask was, naming no surface.
//!
//! An answer kept for a session nothing hears keeps the page beside it
//! ([`kept_as`]), in the daemon's memory with the answer and never in
//! its file, and is handed that session later as a page's
//! ([`kept_on`]). Only the page is so kept, the mark that takes away:
//! an answer pressed on the launcher is handed later naming none, as
//! it was.

use serde_json::{Value, json};

use crate::asker;

/// Whether the ask `said` says words in the person's name: a talk with
/// words to say, or an answer that picks no choice and gives words in
/// its place, which is how each is read where it is steered (acts.rs's
/// `steer_of`, wants.rs's `answer_of`).
#[must_use]
pub fn words(said: &Value) -> bool {
    let says = |field: &str| {
        said[field]
            .as_str()
            .is_some_and(|text| !text.trim().is_empty())
    };
    match said["ask"].as_str() {
        Some("talk") => says("text"),
        Some("answer") => said["value"].as_str().is_none_or(str::is_empty) && says("other"),
        _ => false,
    }
}

/// The surface a page's words are said to the node as pressed on: a
/// page's where the ask `said` says words ([`words`]) and either
/// `sites`, what asker.rs makes of its connection, takes it for the
/// sites' server's, or the ask says `page: true` itself; none
/// otherwise, for the launcher's own rule to say (peered.rs's
/// `pressed_on`). Who sent it is asked only of an ask that says words.
///
/// `journal` is handed a line and the reason it is paced by. Words
/// taken for a page's on their sender's word alone say so
/// ([`on_its_word`]), whyever the sender wasn't shown. Words that say
/// nothing of a page, whose sender couldn't be told, as where the
/// account's manager gave no answer, say they go unmarked
/// ([`unmarked`]); from another program they say nothing, since any
/// program sends those, and one that says `keyed` is the launcher's
/// rule's to say. No line holds a word of its sender's.
pub fn on(
    said: &Value,
    sites: impl FnOnce() -> Result<(), String>,
    journal: impl FnOnce(String, &str),
) -> Option<&'static str> {
    if !words(said) {
        return None;
    }
    let which = if said["ask"] == "talk" {
        "a talk"
    } else {
        "an answer"
    };
    match sites() {
        Ok(()) => Some(asker::PAGE),
        Err(why) if said["page"] == Value::Bool(true) => {
            journal(on_its_word(which, &why), &format!("{SAID_SO}{why}"));
            Some(asker::PAGE)
        }
        Err(why) => {
            if why != asker::NOT_THE_SITES && said["keyed"] != Value::Bool(true) {
                journal(unmarked(which, &why), &why);
            }
            None
        }
    }
}

/// What paces the line [`on_its_word`] makes apart from the line
/// [`unmarked`] makes for the same reason: the start of the reason it
/// is paced by.
pub const SAID_SO: &str = "on its sender's word: ";

/// What the journal says of words, `which` of a talk and an answer,
/// said a page's with nothing but their sender's own word for it, and
/// `why` the sender wasn't shown to be the sites' server.
#[must_use]
pub fn on_its_word(which: &str, why: &str) -> String {
    format!("agents: {which} is steered as a page's on its sender's word alone, since {why}")
}

/// The person's `answer` as it is kept for a session nothing hears,
/// pressed on `surface`: with the page beside it where a page's words
/// are kept, and as it was for any other, the launcher's too. What is
/// kept so is held in the daemon's memory with the answer (kept.rs),
/// never in its file, which a program the person runs may write.
#[must_use]
pub fn kept_as(mut answer: Value, surface: Option<&str>) -> Value {
    if surface == Some(asker::PAGE) {
        answer["surface"] = json!(asker::PAGE);
    }
    answer
}

/// The surface an `answer` kept is handed its session later as
/// pressed on: a page's where the page was kept beside it
/// ([`kept_as`]), and none for any other, so nothing kept is handed
/// as pressed on a surface that says more than a page does.
#[must_use]
pub fn kept_on(answer: &Value) -> Option<&'static str> {
    (answer["surface"] == asker::PAGE).then_some(asker::PAGE)
}

/// What the journal says of words, `which` of a talk and an answer,
/// steered naming no surface where who sent them couldn't be told, and
/// `why`.
#[must_use]
pub fn unmarked(which: &str, why: &str) -> String {
    format!(
        "agents: {which} in its sender's words is steered naming no surface, whether a page \
         of his sites sent it or not, since {why}"
    )
}

/// The daemon's `answer` to an ask said on `surface`, as its asker reads
/// it: one that says the person's answer was `kept`, for a session
/// nothing hears, says the page beside it where a page's words were
/// kept, so the sites' server can tell that from an answer kept
/// naming none. An answer steered says its surface as the node laid
/// it (acts.rs's `done_by`), and the launcher's are as they were.
#[must_use]
pub fn answered(mut answer: Value, surface: Option<&str>) -> Value {
    if surface == Some(asker::PAGE) && answer.get("kept").is_some() {
        answer["surface"] = json!(asker::PAGE);
    }
    answer
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::wants;

    fn another() -> Result<(), String> {
        Err(asker::NOT_THE_SITES.to_owned())
    }

    #[test]
    fn words_the_sites_server_sent_or_that_say_so_are_said_as_a_pages() {
        let talk = json!({"ask": "talk", "address": "ABCDEF", "text": "go on"});
        let words = json!({"ask": "answer", "address": "ABCDEF", "other": "the blue key"});
        for (said, what) in [(&talk, "a talk"), (&words, "an answer in words")] {
            assert_eq!(
                on(said, || Ok(()), |_, _| ()),
                Some("page"),
                "{what} the sites' server sent wasn't said as a page's"
            );
            let mut says = said.clone();
            says["page"] = json!(true);
            assert_eq!(
                on(&says, another, |_, _| ()),
                Some("page"),
                "{what} that says it is a page's, from another program, wasn't said as one"
            );
            for no_word in [json!(false), json!("true"), json!(1), Value::Null] {
                let mut says = said.clone();
                says["page"] = no_word;
                assert_eq!(
                    on(&says, another, |_, _| ()),
                    None,
                    "{says} from another program, which doesn't say `page: true`, was said \
                     as a page's"
                );
            }
            assert_eq!(
                on(said, another, |_, _| ()),
                None,
                "{what} another program sent was said as a page's"
            );
        }
        let mut keyed = talk.clone();
        keyed["keyed"] = json!(true);
        assert_eq!(
            on(&keyed, || Ok(()), |_, _| ()),
            Some("page"),
            "a talk the sites' server sent saying a key made it wasn't said as a page's"
        );
        let mut named = talk;
        named["surface"] = json!("page");
        assert_eq!(
            on(&named, another, |_, _| ()),
            None,
            "a talk that names the page itself, from another program, was said as a page's"
        );
    }

    #[test]
    fn a_pick_and_an_act_from_the_sites_server_name_no_surface() {
        for said in [
            json!({"ask": "answer", "address": "ABCDEF", "value": "yes"}),
            json!({"ask": "answer", "address": "ABCDEF", "value": "yes", "page": true}),
            json!({"ask": "pause", "address": "ABCDEF", "page": true}),
            json!({"ask": "answer", "address": "ABCDEF", "value": "yes", "other": "and more"}),
            json!({"ask": "answer", "address": "ABCDEF"}),
            json!({"ask": "answer", "address": "ABCDEF", "other": " "}),
            json!({"ask": "answer", "address": "ABCDEF", "other": 7}),
            json!({"ask": "talk", "address": "ABCDEF"}),
            json!({"ask": "talk", "address": "ABCDEF", "text": " \n"}),
            json!({"ask": "pause", "address": "ABCDEF"}),
            json!({"ask": "stop", "address": "ABCDEF", "text": "go on"}),
            json!({"ask": "withdraw-review", "address": "ABCDEF", "other": "words"}),
            json!({"address": "ABCDEF", "text": "go on"}),
        ] {
            let mut asked = false;
            let surface = on(
                &said,
                || {
                    asked = true;
                    Ok(())
                },
                |_, _| (),
            );
            assert_eq!(surface, None, "{said} was said as a page's words");
            assert!(
                !asked,
                "who sent {said}, which says no words, was asked of the kernel"
            );
        }
    }

    /// What is marked is what is steered as words: an answer read here
    /// as words is one wants.rs steers with `other`, and no other is.
    #[test]
    fn an_answer_is_words_just_where_it_is_steered_as_words() {
        let want = json!({"kind": wants::KIND, "address": "ABCDEF",
            "answers": {"want": "which", "choices": [{"value": "yes"}]}});
        for (value, other) in [
            (json!("yes"), Value::Null),
            (json!("yes"), json!("and more")),
            (json!(""), json!("the blue key")),
            (Value::Null, json!("the blue key")),
            (json!(7), json!("the blue key")),
            (Value::Null, json!("  the blue key ")),
        ] {
            let mut said = json!({"ask": "answer", "address": "ABCDEF", "want": "which"});
            for (field, given) in [("value", &value), ("other", &other)] {
                if !given.is_null() {
                    said[field] = given.clone();
                }
            }
            let steered = wants::answer_of(&said, std::slice::from_ref(&want), 7)
                .and_then(Result::ok)
                .map(|ask| ask["steer"]["other"].is_string());
            assert_eq!(
                Some(words(&said)),
                steered,
                "{said} is read as words here and steered otherwise"
            );
        }
    }

    #[test]
    fn words_whose_sender_couldnt_be_told_are_said_in_the_journal() {
        let untold = "who asked can't be told: no bus";
        let cant = || Err(untold.to_owned());
        let talk = json!({"ask": "talk", "address": "ABCDEF", "text": "words the sender chose"});
        let words = json!({"ask": "answer\nagents: a line", "other": "its own"});
        let answer = json!({"ask": "answer", "address": "ABCDEF", "other": "the blue key"});
        let mut lines = Vec::new();
        for said in [&talk, &words, &answer] {
            let surface = on(said, cant, |line, _| lines.push(line));
            assert_eq!(surface, None, "{said} names no surface all the same");
        }
        let steered = "in its sender's words is steered naming no surface, whether a page of \
                       his sites sent it or not, since";
        assert_eq!(
            lines,
            [
                format!("agents: a talk {steered} {untold}"),
                format!("agents: an answer {steered} {untold}"),
            ],
            "each line names a talk or an answer and why, in no word of the sender's, and an \
             ask by another name says none"
        );
        let mut quiet = Vec::new();
        let mut keyed = talk.clone();
        keyed["keyed"] = json!(true);
        for (said, sites) in [(&talk, another()), (&talk, Ok(())), (&keyed, cant())] {
            let _ = on(said, || sites, |line, _| quiet.push(line));
        }
        assert!(
            quiet.is_empty(),
            "another program's words, the sites' server's own, and words that say a key made \
             them, which the launcher's rule says, say nothing here: {quiet:?}"
        );
    }

    /// Words that say they are a page's are taken at that word, since
    /// it only takes away what they may do; the journal says each one
    /// the sites' server wasn't shown to send, and why, paced apart
    /// from the line of words that say no such thing.
    #[test]
    fn words_said_a_pages_on_their_senders_word_alone_are_said_in_the_journal() {
        let untold = "who asked can't be told: no bus";
        let talk = json!({"ask": "talk", "address": "ABCDEF", "text": "go on", "page": true});
        let answer = json!({"ask": "answer", "address": "ABCDEF", "other": "the blue key",
            "page": true, "keyed": true});
        let mut lines = Vec::new();
        for (said, why) in [(&talk, untold), (&answer, asker::NOT_THE_SITES)] {
            let surface = on(
                said,
                || Err(why.to_owned()),
                |line, paced| lines.push((line, paced.to_owned())),
            );
            assert_eq!(
                surface,
                Some("page"),
                "{said} wasn't said as a page's on its word"
            );
        }
        let alone = "is steered as a page's on its sender's word alone, since";
        assert_eq!(
            lines,
            [
                (
                    format!("agents: a talk {alone} {untold}"),
                    format!("on its sender's word: {untold}")
                ),
                (
                    format!("agents: an answer {alone} {}", asker::NOT_THE_SITES),
                    format!("on its sender's word: {}", asker::NOT_THE_SITES)
                ),
            ],
            "each line names a talk or an answer and why its sender wasn't shown, paced by a \
             reason of its own"
        );
        let mut quiet = Vec::new();
        let _ = on(&talk, || Ok(()), |line, _| quiet.push(line));
        assert!(
            quiet.is_empty(),
            "words the sites' server was shown to send were said in the journal: {quiet:?}"
        );
    }

    /// An answer kept for a session nothing hears keeps the page it
    /// was pressed on beside it, and is handed later as a page's; no
    /// other surface is kept, and none is read from a word that isn't
    /// the page's own.
    #[test]
    fn only_a_pages_answer_is_kept_with_its_surface_and_handed_as_a_pages() {
        let answer = json!({"want": "which", "other": "the blue key"});
        let paged = kept_as(answer.clone(), Some("page"));
        assert_eq!(
            paged,
            json!({"want": "which", "other": "the blue key", "surface": "page"}),
            "a page's answer wasn't kept with its surface beside it"
        );
        assert_eq!(
            kept_on(&paged),
            Some("page"),
            "a page's answer kept isn't handed later as a page's"
        );
        for surface in [None, Some("launcher")] {
            let kept = kept_as(answer.clone(), surface);
            assert_eq!(
                kept, answer,
                "an answer pressed on {surface:?} isn't kept as it was"
            );
            assert_eq!(kept_on(&kept), None, "it is handed later naming a surface");
        }
        for laid in [
            json!("launcher"),
            json!("Page"),
            json!(true),
            json!(["page"]),
        ] {
            let mut kept = answer.clone();
            kept["surface"] = laid;
            assert_eq!(
                kept_on(&kept),
                None,
                "{kept} is handed later naming a surface, which only the page's own word is"
            );
        }
    }

    #[test]
    fn only_a_pages_answer_kept_says_the_page_beside_it() {
        let kept = json!({"kept": "ABCDEF"});
        assert_eq!(
            answered(kept.clone(), Some("page")),
            json!({"kept": "ABCDEF", "surface": "page"}),
            "a page's words kept didn't say the page beside them"
        );
        for surface in [None, Some("launcher")] {
            assert_eq!(
                answered(kept.clone(), surface),
                kept,
                "an answer kept as pressed on {surface:?} isn't as it was"
            );
        }
        for answer in [
            json!({"steered": {"machine": "skiff"}}),
            json!({"steered": {"machine": "skiff", "surface": "page"}}),
            json!({"error": {"code": "not-an-ask", "message": "ABCDEF asks something else now"}}),
        ] {
            assert_eq!(
                answered(answer.clone(), Some("page")),
                answer,
                "an answer that says nothing was kept isn't as it was"
            );
        }
    }
}
