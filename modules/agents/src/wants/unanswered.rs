//! The mark a session leaves where an approval's panel went
//! unanswered: it asks nothing new, so nothing rings for it where
//! the ask it stands for reached here before it.
//!
//! A session whose panel stands ten minutes with no answer takes the
//! panel back and says a want in its place, an approval under the
//! panel's own start that offers nothing, so that its session stays
//! on his list: calls that need a yes are refused there until he is
//! seen. Served as any approval, it rang: the panel's ask had rung
//! ten minutes before, and the mark, which says no count, is known
//! here under another name than the panel's, so the shell took it
//! for an ask come anew (counted once, 2026-12-18: one panel, taken
//! back after its ten minutes, came to the shell's bell a second
//! time). Its session says so itself (`unanswered`, the harness's
//! lib/mesh/want.ts), and the bell is told here, where every want's
//! ring is judged, so it holds whether or not the shell heard the
//! panel.
//!
//! Only where this daemon did, though. A notice is given once as a
//! row rises to him, and a panel that stood its ten minutes while
//! this machine slept, this daemon was down or its session's machine
//! was cut off never rose: the mark is then the first he hears of a
//! session that needs his yes, and rings once as any approval
//! (DM2UB0's ruling, 2026-12-18). What reached here is read from
//! the asks kept (kept.rs), each session's record as it was last
//! made, which a file holds across a start of the daemon.

use serde_json::{Value, json};

use crate::address::capitals;

/// The word a mark's session says it by, and its record after it.
const WORD: &str = "unanswered";

/// Whether `wants` is such a mark: an approval that says its panel
/// went unanswered, plainly as `true`, and says no ask at all.
///
/// Beside an ask the word is not read, as its session reads it: an
/// approval that offers a choice, or takes his own words, is the ask
/// it is whatever it says of itself, and rings. Nor is it read where
/// an `ask` is said that offers nothing here, which is no harness's
/// writing: a presence is another program's, and what is read here
/// silences a bell, so anything short of the mark as the harness
/// writes it rings as it did. On any other kind the word says
/// nothing.
pub(super) fn marks(wants: &Value) -> bool {
    wants["kind"] == "approval" && wants[WORD] == true && wants["ask"].is_null()
}

/// Says on `record`, what is served of `wants`, that it is such a
/// mark (`unanswered`, there only then), by which [`heard`] finds it
/// and a reader tells it from an approval that asks his yes.
pub(super) fn said(record: &mut Value, wants: &Value) {
    if marks(wants) {
        record[WORD] = json!(true);
    }
}

/// The want records `made` of the sessions' presences, each mark
/// among them ringing for nothing where `kept`, the records kept as
/// each session last made them, shows the ask it stands for reached
/// here before it: under its session's address and its own start,
/// either an approval that is no mark and no look to read (the
/// panel, which keeps its place under that start until the mark
/// takes it), or the mark itself as it was last made, served
/// silent. A mark that finds neither is the rising and rings as any
/// approval, at this making and each after it, since what is kept
/// of it then says it rang.
///
/// One he put off rings for nothing while it is held, as any want,
/// and is judged the rising once its hour ends: what was kept of it
/// says it was put off, and no more of how it was judged before.
/// The shell rings for none it knows he put off while its ask
/// stands. And a mark says no count, so where two panels stood in
/// turn under one start and only the first reached here, the mark
/// of the second is silent. A mark that says no start is held to
/// none, and rings.
#[must_use]
pub fn heard<'a>(mut made: Vec<Value>, kept: impl Iterator<Item = &'a Value>) -> Vec<Value> {
    if !made.iter().any(|record| things(record).any(is_mark)) {
        return made;
    }
    // Who each start's ask reached here from, and under which start.
    let reached: Vec<(String, &Value)> = kept
        .flat_map(|record| {
            let address = capitals(record["address"].as_str().unwrap_or(""));
            things(record)
                .filter(|thing| stands_for_the_ask(thing))
                .map(move |thing| (address.clone(), &thing["since"]))
        })
        .collect();
    for record in &mut made {
        let address = capitals(record["address"].as_str().unwrap_or(""));
        let silent = |thing: &Value| {
            is_mark(thing)
                && thing["since"].is_string()
                && reached
                    .iter()
                    .any(|(from, since)| *from == address && **since == thing["since"])
        };
        if silent(record) {
            record["rings"] = json!(false);
        }
        for thing in record["also"].as_array_mut().into_iter().flatten() {
            if silent(thing) {
                thing["rings"] = json!(false);
            }
        }
    }
    made
}

/// A record's own want and each thing it says beside it.
fn things(record: &Value) -> impl Iterator<Item = &Value> {
    std::iter::once(record).chain(record["also"].as_array().into_iter().flatten())
}

/// Whether a thing served is a mark, as [`said`] said of it.
fn is_mark(thing: &Value) -> bool {
    thing[WORD] == true
}

/// Whether a thing kept shows a mark under its start has nothing new
/// to ring for: the approval the mark stands for, or the mark as it
/// was last made where that was served silent and not for his having
/// put it off.
fn stands_for_the_ask(thing: &Value) -> bool {
    if thing["wants"] != "approval" {
        return false;
    }
    if is_mark(thing) {
        thing["rings"] == false && thing["putOff"] != true
    } else {
        !super::shown_alone(thing)
    }
}

#[cfg(test)]
mod tests {
    use serde_json::{Value, json};

    use super::super::{JoelCan, PutOff, Session, asks, records};
    use super::heard;

    const SINCE: &str = "2026-12-18T10:45:05.790Z";

    /// A want of SKIFF's under the mark's id and start, saying `more`.
    fn want(more: &Value) -> Value {
        let mut wants = json!({"id": format!("approval@{SINCE}"), "kind": "approval",
            "since": SINCE});
        for (field, value) in more.as_object().into_iter().flatten() {
            wants[field] = value.clone();
        }
        wants
    }

    /// The mark as a presence says it, with `more` said beside it.
    fn mark(more: &Value) -> Value {
        let mut wants = want(&json!({"unanswered": true,
            "said": "A panel here went unanswered, so calls that need a yes are refused \
                until you are seen here"}));
        for (field, value) in more.as_object().into_iter().flatten() {
            wants[field] = value.clone();
        }
        wants
    }

    /// The panel the mark stands for, as a presence says it.
    fn panel() -> Value {
        want(&json!({"said": "Send", "ask":
            {"choices": [{"value": "allow", "label": "Allow"}], "raised": 2}}))
    }

    /// The record made of `wants`, the want the session at `address`
    /// leads with.
    fn made(address: &str, wants: &Value) -> Value {
        let mut record = asks(address, wants, (&PutOff::default(), 0));
        record["address"] = json!(address);
        record
    }

    /// What is served of a record `made`, with `kept` kept before it.
    fn after(made: &Value, kept: &[Value]) -> Value {
        heard(vec![made.clone()], kept.iter()).remove(0)
    }

    /// A mark whose panel never reached this daemon is the first he
    /// hears of a session that needs his yes, and rings once as any
    /// approval: with nothing kept, and with only what is not its
    /// panel kept, another session's, one under another start, and a
    /// look to read under its own.
    #[test]
    fn a_mark_whose_panel_never_reached_here_rings_as_the_rising() {
        let marked = made("SKIFF", &mark(&json!({})));
        let elsewhere = made("KELP", &panel());
        let earlier = made(
            "SKIFF",
            &json!({"kind": "approval", "since": "2026-12-18T10:30:00.000Z",
            "said": "Send", "ask": {"choices": [{"value": "allow"}], "raised": 1}}),
        );
        let look = made(
            "SKIFF",
            &want(&json!({"said": "Look: A review posted",
            "ask": {"choices": [{"value": "seen", "label": "Just See"}]}})),
        );
        for (kept, why) in [
            (vec![], "nothing is kept"),
            (vec![elsewhere], "another session's panel is kept"),
            (
                vec![earlier],
                "its session's panel under another start is kept",
            ),
            (vec![look], "a look to read under its start is kept"),
        ] {
            let served = after(&marked, &kept);
            assert_eq!(
                (&served["rings"], &served["unanswered"]),
                (&json!(true), &json!(true)),
                "whether the mark rings, and says it is one, where {why}"
            );
        }
    }

    /// A mark whose panel was served here rings for nothing. All else
    /// served of it is what the rising is served as, so his list
    /// shows it as it did.
    #[test]
    fn a_mark_whose_panel_reached_here_rings_for_nothing_and_is_served_as_it_was() {
        let marked = made("SKIFF", &mark(&json!({})));
        let silent = after(&marked, &[made("skiff", &panel())]);
        let mut rising = after(&marked, &[]);
        assert_eq!(
            (&silent["rings"], &rising["rings"]),
            (&json!(false), &json!(true)),
            "whether the mark rings after its panel reached here, and with nothing before it"
        );
        rising["rings"] = json!(false);
        assert_eq!(
            silent, rising,
            "all that is served of the mark but its ring is as it was"
        );
    }

    /// What is judged of a mark as it comes holds at each making
    /// after, when what is kept of its start is the mark itself: one
    /// served silent stays silent, a daemon started since reading the
    /// same of its file, and the rising goes on ringing, so the shell
    /// is never told of a ring and then that there was none.
    #[test]
    fn what_is_judged_of_a_mark_holds_at_each_making_after() {
        let marked = made("SKIFF", &mark(&json!({})));
        let silent = after(&marked, &[made("SKIFF", &panel())]);
        let rising = after(&marked, &[]);
        let then = |kept: &Value| {
            let next = after(&marked, std::slice::from_ref(kept));
            after(&marked, std::slice::from_ref(&next))["rings"].clone()
        };
        assert_eq!(
            (then(&silent), then(&rising)),
            (json!(false), json!(true)),
            "whether a mark served silent, and one served as the rising, rings two makings on"
        );
    }

    /// A session that leads with the mark, or says it beside what it
    /// leads with, keeps its place among what needs him, and a mark
    /// said beside is judged as one led with: silent after its panel
    /// was served beside the same question, which rings still.
    #[test]
    fn a_session_marked_stays_on_his_list() {
        let question = json!({"id": "question@2026-12-18T10:40:00.000Z", "kind": "question",
            "said": "which tide?", "since": "2026-12-18T10:40:00.000Z", "forPerson": true});
        let beside = |want: &Value| {
            let mut one = want.clone();
            one["forPerson"] = json!(true);
            json!({"standing": "running", "presence": {"addresses": ["KELP"],
                "wants": question, "wanting": [question, one]}})
        };
        let listed = |sessions: &[Value], kept: &[Value]| -> (Vec<Value>, Vec<Value>) {
            let sessions: Vec<Session> = sessions.iter().map(Session).collect();
            let made = records(&sessions, &JoelCan::default(), (&PutOff::default(), 0));
            let served = heard(made.clone(), kept.iter());
            let said = served
                .iter()
                .map(|one| {
                    let also = &one["also"][0];
                    json!([
                        one["address"],
                        one["wants"],
                        one["rings"],
                        also["wants"],
                        also["rings"]
                    ])
                })
                .collect();
            (said, made)
        };
        let (_, before) = listed(&[beside(&panel())], &[]);
        let leading = json!({"standing": "running", "presence": {"addresses": ["SKIFF"],
            "wants": mark(&json!({}))}});
        assert_eq!(
            listed(&[leading, beside(&mark(&json!({})))], &before).0,
            [
                json!(["KELP", "question", true, "approval", false]),
                json!(["SKIFF", "approval", true, null, null]),
            ],
            "each session's address, what it leads with and whether that rings, and the \
             same of what it says beside it, the oldest first"
        );
    }

    /// Only the mark as its session writes it is read as one: the
    /// word beside an ask of any shape, said any way but plainly, or
    /// on another kind, is served as no mark and rings as it did,
    /// whatever reached here before it.
    #[test]
    fn only_an_approval_that_says_no_ask_is_read_as_a_mark() {
        let choice = json!({"choices": [{"value": "allow", "label": "Allow"}], "raised": 2});
        let kept = [made("SKIFF", &panel())];
        for (more, why) in [
            (json!({"ask": choice}), "it offers a choice"),
            (
                json!({"ask": {"choices": [], "allowOther": true}}),
                "it takes his own words",
            ),
            (
                json!({"ask": {"choices": []}}),
                "it says an ask of no choice",
            ),
            (json!({"ask": {}}), "it says an ask of nothing"),
            (json!({"unanswered": "true"}), "it says the word as text"),
            (json!({"unanswered": 1}), "it says the word as a count"),
            (
                json!({"unanswered": false}),
                "it says it did not go unanswered",
            ),
            (json!({"kind": "question"}), "it is a question"),
        ] {
            let served = after(&made("SKIFF", &mark(&more)), &kept);
            assert_eq!(
                (&served["rings"], &served["unanswered"]),
                (&json!(true), &Value::Null),
                "whether it rings, and says it is a mark, where {why}"
            );
        }
        let blocked = after(&made("SKIFF", &mark(&json!({"kind": "blocked"}))), &kept);
        assert_eq!(
            (&blocked["rings"], &blocked["unanswered"]),
            (&json!(false), &Value::Null),
            "whether a run that ended blocked rings, which it never did, and says it is a mark"
        );
    }
}
