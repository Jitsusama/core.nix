//! What is kept of Slack's word for a conversation's sort, over answers
//! made up here: that its word alone makes a channel, how long one it
//! wouldn't say the sort of rests, and that each rest ends.

use serde_json::json;

use super::*;
use crate::sense::tests::{lists, unit};

/// Slack's answer that it can't find the conversation asked of.
fn not_found() -> Value {
    json!({"ok": false, "error": "channel_not_found"})
}

/// Turns `rounds` asking rounds, saying whether `id` rested through
/// every one of them but the last, and whether it rests after it.
fn rested(sorts: &mut Sorts, id: &str, rounds: u32) -> (bool, bool) {
    let mut through = true;
    for _ in 1..rounds {
        sorts.turned();
        through &= sorts.rests(id);
    }
    sorts.turned();
    (through, sorts.rests(id))
}

/// Takes that the asking stopped at `id`, Slack having `said` what
/// stops it when asked its sort, as the round that asked says it:
/// whether `id` rests now.
fn stopped(sorts: &mut Sorts, id: &str, said: Option<&Value>) -> bool {
    assert_eq!(
        sorts.took(id, said),
        Err(Short::Stop),
        "{said:?} stops the asking"
    );
    sorts.stopped(id, None, false) == Stop::RestsAll
}

/// Slack's answer that the conversation `id` is a channel.
fn channel(id: &str) -> Value {
    json!({"ok": true, "channel": {"id": id, "is_channel": true}})
}

/// The unit of the thread `stamp` of the channel C4.
fn thread(stamp: &str) -> Unit {
    unit(&format!("slack/harbour/channels/C4/1796497200.{stamp}"))
}

#[test]
fn a_conversation_is_of_the_sort_slack_answers_and_of_none_it_doesn_t() {
    let mut sorts = Sorts::default();
    let listed = lists(&[]);
    let says = |id: &str, what: Value| json!({"ok": true, "channel": {"id": id, "name": what}});
    let channel = json!({"ok": true, "channel": {"id": "C2", "is_channel": true}});
    assert_eq!(sorts.took("C2", Some(&channel)), Ok(Sort::Channel));
    let direct = json!({"ok": true, "channel": {"id": "C7", "is_mpim": true, "is_channel": true}});
    assert_eq!(
        sorts.took("C7", Some(&direct)),
        Ok(Sort::Direct),
        "a group's direct message is one though it says it is a channel besides"
    );
    assert_eq!(
        (sorts.of("C2", &listed), sorts.of("C7", &listed)),
        (Some(Sort::Channel), Some(Sort::Direct)),
        "what Slack answered is kept"
    );
    assert!(
        !sorts.rests("C2") && !sorts.rests("C7"),
        "and one it sorted rests nowhere"
    );
    for unsaid in [
        says("C6", json!("a name")),
        not_found(),
        json!({"ok": true}),
    ] {
        let mut sorts = Sorts::default();
        assert_eq!(
            sorts.took("C6", Some(&unsaid)),
            Err(Short::Unread),
            "{unsaid} says no sort, so the conversation is unread"
        );
        assert_eq!(sorts.of("C6", &listed), None, "and is of no sort");
        assert!(sorts.rests("C6"), "and rests");
    }
}

#[test]
fn one_slack_wont_say_the_sort_of_rests_two_hours_of_rounds_and_no_longer() {
    let mut sorts = Sorts::default();
    assert_eq!(sorts.took("C6", Some(&not_found())), Err(Short::Unread));
    assert_eq!(
        rested(&mut sorts, "C6", RESTS_UNSAID),
        (true, false),
        "it rests each of {RESTS_UNSAID} asking rounds, and its rest ends with the last"
    );
    assert_eq!(
        RESTS_UNSAID, 240,
        "two hours of rounds, so ids a cell chooses cost an ask each that seldom"
    );
}

#[test]
fn one_slack_twice_stops_at_rests_as_a_unit_it_wont_read_and_no_longer() {
    for stop in [None, Some(json!({"ok": false, "error": "internal_error"}))] {
        let mut sorts = Sorts::default();
        assert!(
            !stopped(&mut sorts, "C4", stop.as_ref()),
            "a first stop rests nothing: {stop:?}"
        );
        assert!(
            stopped(&mut sorts, "C4", stop.as_ref()),
            "the second running rests it: {stop:?}"
        );
        assert_eq!(
            rested(&mut sorts, "C4", RESTS_UNREAD),
            (true, false),
            "for each of {RESTS_UNREAD} asking rounds, and its rest ends with the last"
        );
    }
}

#[test]
fn a_stop_is_held_only_where_whoever_asked_says_it() {
    let mut sorts = Sorts::default();
    for _ in 0..2 {
        assert_eq!(sorts.took("C4", None), Err(Short::Stop));
    }
    assert!(
        !sorts.rests("C4"),
        "what Slack answered of a sort holds no stop by itself, so the round that says \
         its stop holds each once, asked a sort or what a unit holds"
    );
    assert_eq!(
        sorts.stopped("C4", None, false),
        Stop::Held,
        "and the first it says is a first"
    );
}

#[test]
fn a_stop_at_the_sort_asked_for_a_unit_is_no_stop_at_the_unit() {
    let at = thread("000100");
    let mut sorts = Sorts::default();
    assert_eq!(
        sorts.stopped("C4", Some(&at), false),
        Stop::Held,
        "a first stop is held"
    );
    assert_eq!(sorts.took("C4", Some(&channel("C4"))), Ok(Sort::Channel));
    assert_eq!(
        sorts.stopped("C4", Some(&at), false),
        Stop::Held,
        "with no sort said the first was at the asking of that, which Slack then \
         answered, so a stop at what the unit holds is the unit's first"
    );
}

#[test]
fn a_stop_at_a_unit_that_rested_before_is_held_against_nothing() {
    let mut sorts = Sorts::default();
    assert_eq!(sorts.took("C4", Some(&channel("C4"))), Ok(Sort::Channel));
    assert_eq!(
        sorts.stopped("C4", Some(&thread("000100")), true),
        Stop::RestsUnit,
        "a unit that rested before rests again at its one stop"
    );
    assert_eq!(
        sorts.stopped("C4", Some(&thread("000200")), false),
        Stop::Held,
        "which is held against no other unit of its conversation"
    );
    let mut sorts = Sorts::default();
    assert_eq!(
        sorts.stopped("C4", Some(&thread("000100")), true),
        Stop::Held,
        "with no sort said the stop was at the asking of that, of which the unit \
         having rested says nothing: it is a first at the sort, and held"
    );
    assert_eq!(
        sorts.stopped("C4", Some(&thread("000100")), true),
        Stop::RestsAll,
        "and a second rests the conversation, as any two at the asking of a sort"
    );
}

#[test]
fn only_a_unit_slack_read_since_a_stop_stops_as_its_own_first() {
    let (at, sibling) = (thread("000200"), thread("000100"));
    // A stop held at one unit of C4, and what Slack answered of its
    // sibling since: nothing, that it wouldn't read it, or what it holds.
    let held = |read: Option<bool>| {
        let mut sorts = Sorts::default();
        assert_eq!(sorts.took("C4", Some(&channel("C4"))), Ok(Sort::Channel));
        assert_eq!(sorts.stopped("C4", Some(&at), false), Stop::Held);
        if let Some(read) = read {
            sorts.answered("C4", &sibling, read);
        }
        sorts
    };
    for unread in [None, Some(false)] {
        assert_eq!(
            held(unread).stopped("C4", Some(&sibling), false),
            Stop::RestsAll,
            "{unread:?}: a unit Slack wasn't asked of since the stop, or wouldn't read, \
             says nothing of the conversation answering, so a stop at it rests all"
        );
    }
    assert_eq!(
        held(Some(true)).stopped("C4", Some(&thread("000300")), false),
        Stop::RestsAll,
        "and one unit read speaks for no other, so naming a unit Slack reads beside \
         each new one that stops keeps the conversation from no rest"
    );
    let mut sorts = held(Some(true));
    assert_eq!(
        sorts.stopped("C4", Some(&sibling), false),
        Stop::Held,
        "Slack read the unit since the stop at another, so its stop is its own first"
    );
    assert_eq!(
        sorts.stopped("C4", Some(&at), false),
        Stop::RestsAll,
        "held in the other's place, with nothing read since: a stop at the other is \
         one at another ask again, and rests the conversation"
    );
}

#[test]
fn a_rest_outlives_whatever_named_its_conversation() {
    let mut sorts = Sorts::default();
    let channel = json!({"ok": true, "channel": {"id": "C2", "is_channel": true}});
    assert_eq!(sorts.took("C2", Some(&channel)), Ok(Sort::Channel));
    assert_eq!(sorts.took("C6", Some(&not_found())), Err(Short::Unread));
    sorts.keep(|_| false);
    assert_eq!(
        sorts.of("C2", &lists(&[])),
        None,
        "what was learnt of a conversation nothing names is forgotten"
    );
    assert!(
        sorts.rests("C6"),
        "a rest is kept whatever names its conversation, so a cell that drops a unit and \
         says it again buys no second ask"
    );
}

/// What is kept of C4 once it has rested its rest out: after two stops
/// running where `first` is none, and otherwise after that answer,
/// which says no sort of it.
fn rested_out(first: Option<&Value>) -> Sorts {
    let mut sorts = Sorts::default();
    let rest = if first.is_some() {
        assert!(
            sorts.took("C4", first).is_err(),
            "what puts C4 to rest sorts nothing: {first:?}"
        );
        RESTS_UNSAID
    } else {
        stopped(&mut sorts, "C4", None);
        assert!(
            stopped(&mut sorts, "C4", None),
            "two stops running put C4 to rest"
        );
        RESTS_UNREAD
    };
    assert_eq!(rested(&mut sorts, "C4", rest), (true, false));
    sorts
}

#[test]
fn one_that_rested_rests_again_at_its_first_stop_while_anything_names_it() {
    for first in [None, Some(not_found())] {
        let mut sorts = rested_out(first.as_ref());
        sorts.keep(|id| id == "C4");
        assert!(
            stopped(&mut sorts, "C4", None),
            "one stop rests a conversation that rested before, so one Slack keeps failing \
             on stops one round each time its rest ends and not two: {first:?}"
        );
        assert_eq!(
            rested(&mut sorts, "C4", RESTS_UNREAD),
            (true, false),
            "as long as one it twice stopped at, and no longer"
        );
        let mut sorts = rested_out(first.as_ref());
        sorts.keep(|_| false);
        assert!(
            !stopped(&mut sorts, "C4", None),
            "one nothing names once its rest is over is forgotten, so no more are kept \
             than rest or are named: {first:?}"
        );
    }
}

#[test]
fn one_slack_sorts_after_its_rest_is_kept_as_any_other() {
    let mut sorts = rested_out(Some(&not_found()));
    let channel = json!({"ok": true, "channel": {"id": "C4", "is_channel": true}});
    assert_eq!(sorts.took("C4", Some(&channel)), Ok(Sort::Channel));
    assert_eq!(sorts.of("C4", &lists(&[])), Some(Sort::Channel));
    assert!(!sorts.rests("C4"), "and rests no more");
    assert!(
        !stopped(&mut sorts, "C4", None),
        "nor is a stop at it after that the stop of one that rested"
    );
}

#[test]
fn another_conversation_s_answer_unsays_no_stop() {
    let mut sorts = Sorts::default();
    stopped(&mut sorts, "C4", None);
    let channel = json!({"ok": true, "channel": {"id": "C5", "is_channel": true}});
    assert_eq!(sorts.took("C5", Some(&channel)), Ok(Sort::Channel));
    sorts.answered("C5", &unit("slack/harbour/channels/C5"), true);
    assert!(
        stopped(&mut sorts, "C4", None),
        "two stops running at one conversation rest it whatever Slack sorted or \
         answered of another between, so a cell naming a new conversation each round \
         keeps none from its rest"
    );
}

#[test]
fn an_answer_of_a_conversation_unsays_the_stop_at_it() {
    let mut sorts = Sorts::default();
    stopped(&mut sorts, "C4", None);
    let channel = json!({"ok": true, "channel": {"id": "C4", "is_channel": true}});
    assert_eq!(sorts.took("C4", Some(&channel)), Ok(Sort::Channel));
    // What was learnt of it forgotten, as once nothing names it, it is
    // asked of again.
    sorts.keep(|_| false);
    assert!(
        !stopped(&mut sorts, "C4", None),
        "Slack answered of it between its two stops, so they weren't running and the \
         second is a first, which rests nothing"
    );
}

#[test]
fn an_answer_of_what_a_conversation_holds_unsays_what_its_sort_would() {
    let at = thread("000100");
    let mut sorts = Sorts::default();
    assert_eq!(sorts.took("C4", Some(&channel("C4"))), Ok(Sort::Channel));
    assert_eq!(sorts.stopped("C4", Some(&at), false), Stop::Held);
    sorts.answered("C4", &at, false);
    assert_eq!(
        sorts.stopped("C4", Some(&at), false),
        Stop::Held,
        "Slack answered of the unit between its two stops, so the second is a first"
    );
    let mut sorts = rested_out(None);
    sorts.keep(|id| id == "C4");
    sorts.answered("C4", &at, true);
    assert_eq!(
        sorts.stopped("C4", None, false),
        Stop::Held,
        "and one that rested before and was answered of since rests at no first stop, \
         so an outage costs it nothing once it is over"
    );
    let mut sorts = Sorts::default();
    assert_eq!(sorts.took("C6", Some(&not_found())), Err(Short::Unread));
    sorts.answered("C6", &unit("slack/harbour/channels/C6"), true);
    assert!(
        sorts.rests("C6"),
        "a rest that runs yet stands whatever is taken as answered of it"
    );
}

/// What `sorts` says now in the journal.
fn said(sorts: &mut Sorts) -> String {
    let mut notes = Vec::new();
    sorts.tells(&mut notes);
    String::from_utf8(notes).expect("text")
}

/// Turns the asking rounds in which no second answer gone astray is
/// said.
fn quiet_out(sorts: &mut Sorts) {
    for _ in 0..RESTS_UNSAID {
        sorts.turned();
    }
}

#[test]
fn only_an_answer_of_the_ask_a_stop_was_at_unsays_it() {
    let (at, sibling) = (thread("000200"), thread("000100"));
    let mut sorts = Sorts::default();
    assert_eq!(sorts.took("C4", Some(&channel("C4"))), Ok(Sort::Channel));
    assert_eq!(sorts.stopped("C4", Some(&at), false), Stop::Held);
    sorts.answered("C4", &sibling, true);
    // What it is forgotten, as once nothing names it, and said again.
    sorts.keep(|_| false);
    assert_eq!(sorts.took("C4", Some(&channel("C4"))), Ok(Sort::Channel));
    assert_eq!(
        sorts.stopped("C4", Some(&at), false),
        Stop::RestsUnit,
        "an answer of another unit of the conversation, or of its sort, says nothing \
         of the unit the asking stopped at, whose second stop rests it, and it alone"
    );
    assert!(
        !sorts.rests("C4"),
        "the unit's rest is its asker's to keep, and the conversation rests for none"
    );
    assert_eq!(
        sorts.stopped("C4", Some(&thread("000300")), false),
        Stop::RestsAll,
        "and the stop that rested it is held yet against its conversation, all of \
         which a stop at a unit Slack hasn't read since rests"
    );
}

#[test]
fn a_second_stop_at_another_ask_of_a_conversation_rests_all_of_it() {
    let mut sorts = Sorts::default();
    assert_eq!(sorts.took("C4", Some(&channel("C4"))), Ok(Sort::Channel));
    assert_eq!(
        sorts.stopped("C4", Some(&thread("000200")), false),
        Stop::Held
    );
    assert_eq!(
        sorts.stopped("C4", Some(&thread("000100")), false),
        Stop::RestsAll,
        "a stop at a second unit of a conversation while the first is held rests the \
         conversation, so a cell naming a new thread each round stops no round after"
    );
    assert_eq!(
        rested(&mut sorts, "C4", RESTS_UNREAD),
        (true, false),
        "for each of {RESTS_UNREAD} asking rounds, and its rest ends with the last"
    );
    assert_eq!(
        sorts.stopped("C4", Some(&thread("000300")), false),
        Stop::Held,
        "and a stop at a unit of it after that is a first: only the asking of its \
         sort rests one that rested before at once"
    );
    let mut sorts = Sorts::default();
    assert_eq!(sorts.took("C4", Some(&channel("C4"))), Ok(Sort::Channel));
    assert_eq!(
        sorts.stopped("C4", Some(&thread("000200")), false),
        Stop::Held
    );
    sorts.keep(|_| false);
    assert_eq!(
        sorts.stopped("C4", Some(&thread("000200")), false),
        Stop::RestsAll,
        "a stop with the conversation's sort unsaid was at the asking of that, \
         whichever unit it was asked for, so it is another ask than the unit's own"
    );
}

#[test]
fn the_first_answer_of_another_conversation_than_asked_is_said_by_the_id_asked() {
    let mut sorts = Sorts::default();
    let channel = json!({"ok": true, "channel": {"id": "C4", "is_channel": true}});
    assert_eq!(sorts.took("C4", Some(&channel)), Ok(Sort::Channel));
    assert_eq!(sorts.took("C6", Some(&not_found())), Err(Short::Unread));
    stopped(&mut sorts, "C7", None);
    assert_eq!(
        said(&mut sorts),
        "",
        "an answer of the one asked, a refusal and a stop are each Slack's own word, and \
         nothing is said of an answer gone astray"
    );
    assert_eq!(sorts.took("C5", Some(&channel)), Err(Short::Unread));
    let nameless = json!({"ok": true, "channel": {"is_channel": true}});
    assert_eq!(sorts.took("C8", Some(&nameless)), Err(Short::Unread));
    let told = said(&mut sorts);
    assert!(
        told.starts_with("<4>Slack, asked what the conversation C5 is, answered of another")
            && told.ends_with("and Slack has answered of one asked\n")
            && !told.contains("C8"),
        "the first Slack answered of another than asked is said, by the id asked: {told}"
    );
    assert_eq!(sorts.took("C9", Some(&channel)), Err(Short::Unread));
    assert_eq!(
        (said(&mut sorts), said(&mut sorts)),
        (String::new(), String::new()),
        "and no other straight after, so a Slack whose answers changed shape fills no \
         journal"
    );
}

#[test]
fn an_answer_gone_astray_is_said_again_once_slack_answered_of_one_asked_and_rounds_went_by() {
    let channel = json!({"ok": true, "channel": {"id": "C4", "is_channel": true}});
    let astray = |sorts: &mut Sorts, id: &str| {
        assert_eq!(
            sorts.took(id, Some(&channel)),
            Err(Short::Unread),
            "an answer of C4 sorts no {id}"
        );
        said(sorts)
    };
    let mut sorts = Sorts::default();
    assert!(
        astray(&mut sorts, "C5").contains("the conversation C5 is"),
        "the first gone astray is said"
    );
    quiet_out(&mut sorts);
    assert_eq!(
        astray(&mut sorts, "C6"),
        "",
        "Slack has answered of none asked since, so its answers have the shape that \
         was said still, however many rounds went by"
    );
    assert_eq!(sorts.took("C4", Some(&channel)), Ok(Sort::Channel));
    let told = astray(&mut sorts, "C7");
    assert!(
        told.contains("the conversation C7 is"),
        "Slack answered of one asked since the last was said, so one gone astray now \
         is news and is said by its id: {told}"
    );
    assert_eq!(sorts.took("C4", Some(&channel)), Ok(Sort::Channel));
    assert_eq!(
        astray(&mut sorts, "C8"),
        "",
        "one more within the rounds the last is asked again in is not said, so a \
         Slack that answers some and not others says one line in that many rounds"
    );
    quiet_out(&mut sorts);
    let told = astray(&mut sorts, "C9");
    assert!(
        told.contains("the conversation C9 is"),
        "those rounds gone by, the answer of one asked that came within them counts: \
         {told}"
    );
}

#[test]
fn a_stop_is_held_by_its_age_whatever_names_its_conversation() {
    let mut sorts = Sorts::default();
    stopped(&mut sorts, "C4", None);
    sorts.keep(|_| false);
    assert!(
        stopped(&mut sorts, "C4", None),
        "a stop is held though nothing names its conversation for a round, so a cell \
         that drops a unit and says it again keeps none from its rest"
    );
    let mut sorts = Sorts::default();
    stopped(&mut sorts, "C4", None);
    for _ in 1..STOP_HELD {
        sorts.turned();
    }
    assert!(
        stopped(&mut sorts, "C4", None),
        "and for each of {STOP_HELD} asking rounds but the last, so a second within \
         them rests it"
    );
    let mut sorts = Sorts::default();
    stopped(&mut sorts, "C4", None);
    for _ in 0..STOP_HELD {
        sorts.turned();
    }
    assert!(
        !stopped(&mut sorts, "C4", None),
        "past them it is forgotten, so a stop then is a first and rests nothing"
    );
    assert!(stopped(&mut sorts, "C4", None), "and is held in its turn");
}

#[test]
fn a_stop_at_another_conversation_forgets_none() {
    let mut sorts = Sorts::default();
    stopped(&mut sorts, "C4", None);
    stopped(&mut sorts, "C5", None);
    stopped(&mut sorts, "C4", None);
    assert!(
        sorts.rests("C4") && !sorts.rests("C5"),
        "each conversation's stops are counted for it alone, so one Slack stops at \
         between two stops at another keeps that one from no rest"
    );
    assert!(
        stopped(&mut sorts, "C5", None),
        "and rests at its own second"
    );
}

#[test]
fn a_stop_at_one_whose_rest_runs_neither_cuts_nor_lengthens_it() {
    let mut sorts = Sorts::default();
    assert_eq!(sorts.took("C6", Some(&not_found())), Err(Short::Unread));
    sorts.turned();
    assert!(
        stopped(&mut sorts, "C6", None),
        "one at rest rests on through a stop at it"
    );
    assert_eq!(
        rested(&mut sorts, "C6", RESTS_UNSAID - 1),
        (true, false),
        "nothing asks of one at rest, and were it asked and stopped at, its rest \
         would run on as it was"
    );
}

#[test]
fn a_conversation_a_stop_rests_whole_is_said_once_by_its_id() {
    let mut sorts = Sorts::default();
    assert_eq!(sorts.took("C4", Some(&channel("C4"))), Ok(Sort::Channel));
    assert_eq!(
        sorts.stopped("C4", Some(&thread("000200")), false),
        Stop::Held
    );
    assert_eq!(
        said(&mut sorts),
        "",
        "a stop that is held rests nothing, so nothing is said of it"
    );
    assert_eq!(
        sorts.stopped("C4", Some(&thread("000100")), false),
        Stop::RestsAll
    );
    assert_eq!(
        said(&mut sorts),
        format!(
            "<4>Slack stopped the asking again at the conversation C4, so every unit of it \
             rests {RESTS_UNREAD} asking rounds, those Slack wasn't asked of too\n"
        ),
        "a stop that rests a whole conversation is said by the conversation's id, so \
         whoever reads the count of units at rest can tell which it is"
    );
    assert_eq!(said(&mut sorts), "", "and it is said once");
    let mut sorts = Sorts::default();
    assert_eq!(sorts.took("C4", Some(&channel("C4"))), Ok(Sort::Channel));
    for stop in [Stop::Held, Stop::RestsUnit] {
        assert_eq!(sorts.stopped("C4", Some(&thread("000200")), false), stop);
    }
    assert_eq!(
        said(&mut sorts),
        "",
        "a stop that rests its unit alone rests no other of the conversation, and \
         nothing is said of it"
    );
}

#[test]
fn an_answer_of_another_conversation_than_was_asked_of_sorts_nothing() {
    for said in [
        json!({"ok": true, "channel": {"id": "C9", "is_channel": true}}),
        json!({"ok": true, "channel": {"is_channel": true}}),
    ] {
        let mut sorts = Sorts::default();
        assert_eq!(
            sorts.took("C2", Some(&said)),
            Err(Short::Unread),
            "{said} isn't Slack's word for the conversation asked of"
        );
        assert_eq!(sorts.of("C2", &lists(&[])), None, "so it is no channel");
        assert_eq!(sorts.of("C9", &lists(&[])), None, "nor is the one it named");
    }
}
