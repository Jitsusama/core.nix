//! What a session of a machine this one only hears of asks him.
//!
//! A node lists a session of a machine it links only through
//! another's node where that session asks its person (mycelium's
//! protocol, The Daemon Interface): the row of a stub, told by its
//! presence saying the machine it was relayed from (`relayedFrom`)
//! and by nothing else. One thing said here crosses to such a
//! session: a pick, an answer that gives a choice its ask shows,
//! which the node hands to the node that told the stub. His own
//! words stay on the machine he types them on, and a yes is given on
//! the machine that asks it, so the node refuses each.
//!
//! So its record serves what crosses and no more: the choices its
//! leading ask lists, never his own words beside them, and none at
//! all for an approval, an ask that lists no choice, or a choice
//! that bids of a post in his name, whose bidding is kept by this
//! machine's node and read by another's. One that serves none is
//! answered in its session's window, where the node says how to open
//! it, and says which raising it is beside the nothing it offers
//! (bare.rs), as its choices would have. What a session asks
//! beside its first is not served: the node
//! passes a pick on only for the ask its presence leads with. And
//! none is served where the node doesn't say of its own machine that
//! a pick crosses from it (`picks_cross` on the stub's row): a node
//! that can prove no surface of his passes none on, and one that
//! says nothing of it is an older node, read as one that can't.
//!
//! The node answers a pick three ways, each under a code of its own
//! on its interface alone, so a pick goes by that road whatever
//! surface pressed it, naming that surface as the interface's steer
//! takes one ([`asked_on`]), since the node that told the stub passes
//! on only a pick whose surface this machine's node proved:
//! `steered`, the machine it lives on has it; `unreached`, nothing of it was written anywhere, so it is kept
//! and handed again (the crate's `unreached.rs`); and `refused`, in
//! one line that says where he answers instead, which is final and
//! is said to him as it came, kept nowhere. Each press says which it
//! met in the journal ([`met`]), by the row's address and its
//! machine and nothing of what he picked.

use serde_json::{Value, json};

use super::kept::quoted;

/// The word a stub's presence names the machine its session lives on
/// by, and the want's record after it.
const FROM: &str = "relayedFrom";

/// The word a stub's row says whether a pick crosses from this
/// machine by: the node's own, of its own machine.
const CROSSES: &str = "picks_cross";

/// The most letters of a machine's name that are said: a name is
/// another machine's word.
const NAME_AT_MOST: usize = 64;

/// The most letters of a surface's name the node's interface takes.
const SURFACE_AT_MOST: usize = 32;

/// The machine the session of `presence` lives on, where this one
/// only hears of it: the word its presence says it was relayed from,
/// on one line. None for any other session, and for a word that
/// names nothing.
pub(crate) fn on(presence: Option<&Value>) -> Option<String> {
    let said = presence?.get(FROM)?.as_str()?;
    let plain: String = said
        .chars()
        .map(|one| if one.is_control() { ' ' } else { one })
        .collect();
    let name: String = plain.trim().chars().take(NAME_AT_MOST).collect();
    (!name.is_empty()).then_some(name)
}

/// The machine the session a want `record` is of lives on, where the
/// record says it is one this machine only hears of.
#[must_use]
pub fn of(record: &Value) -> Option<&str> {
    record[FROM].as_str().filter(|on| !on.is_empty())
}

/// What `wants`, the ask such a session leads with, offers from
/// here: its choices as any ask serves them (`answers`), taking none
/// of his own words; null where nothing it offers crosses, as this
/// file's head says each.
pub(crate) fn picks(wants: &Value) -> Value {
    if wants["kind"] == "approval" {
        return Value::Null;
    }
    let mut offered = super::answers(wants);
    let choices = offered["choices"].as_array();
    let bids = |choices: &Vec<Value>| choices.iter().any(|one| one.get("bid").is_some());
    if choices.is_none_or(|choices| choices.is_empty() || bids(choices)) {
        return Value::Null;
    }
    offered["own"] = json!(false);
    offered
}

/// Whether the node says a pick crosses from this machine to the
/// session of `row`, a stub's row as the node lists it: only where
/// the row says so outright.
pub(crate) fn crosses(row: &Value) -> bool {
    row[CROSSES] == true
}

/// What `wants`, the ask the session of `row` leads with, offers from
/// here: where this machine only hears of that session its picks, or
/// nothing where none crosses, and its answers as any ask serves them
/// otherwise. It is what says whether such an ask is one he can act
/// on from here (session.rs).
pub(crate) fn offered(row: &Value, wants: &Value) -> Value {
    match on(row.get("presence")) {
        Some(_) if crosses(row) => picks(wants),
        Some(_) => Value::Null,
        None => super::answers(wants),
    }
}

/// The node's ask for `steer`, a pick for such a session, naming the
/// `surface` a key of his pressed it on as the interface's steer takes
/// one: a word of lowercase letters beside its address. Left as made
/// where none pressed it, and for a word the interface would refuse
/// the whole ask for, which then names none.
#[must_use]
pub fn asked_on(mut steer: Value, surface: Option<&str>) -> Value {
    let word = |surface: &&str| {
        (1..=SURFACE_AT_MOST).contains(&surface.len())
            && surface.bytes().all(|one| one.is_ascii_lowercase())
    };
    if let Some(surface) = surface.filter(word) {
        steer["surface"] = json!(surface);
    }
    steer
}

/// Makes `record`, the want record of a session that lives `on` a
/// machine this one only hears of, serve what crosses of `wants`:
/// its picks alone ([`picks`]) where the node's `row` of it says a
/// pick crosses, nothing beside its first, and the machine it lives
/// on. One left offering nothing says which raising it is beside
/// that, where its session counts one (bare.rs).
pub(super) fn served(record: &mut Value, row: &Value, wants: &Value, on: &str) {
    record[FROM] = json!(on);
    record["answers"] = if crosses(row) {
        picks(wants)
    } else {
        Value::Null
    };
    record["also"] = json!([]);
    super::bare::said(record, wants);
}

/// Why the answer `said` isn't sent where `record` is of a session
/// this machine only hears of and the answer gives his own words:
/// none for a pick, and for any other record. One line that ends on
/// where he answers, as the node's own refusal of such words does.
pub(super) fn words_refused(record: &Value, said: &Value, address: &str) -> Option<String> {
    let on = of(record)?;
    let picks = said["value"]
        .as_str()
        .is_some_and(|value| !value.is_empty());
    (!picks).then(|| stays(address, on))
}

/// The one line said of words for the session at `address`, which
/// lives `on` a machine this one only hears of: that they went
/// nowhere, and where they are said. Said wherever such words are
/// handed the daemon, an answer's or a talk's (main.rs), so the
/// person reads one sentence whichever field the words were typed in.
#[must_use]
pub fn stays(address: &str, on: &str) -> String {
    format!(
        "{address} lives on {on}, and only the choices it shows can be picked from \
         here: say this on {on}"
    )
}

/// The daemon's answer to a talk `said` for a session `routes` says
/// this machine only hears of: refused before the node is asked, in
/// [`stays`]' line, so the shell lays the words back where they were
/// typed. None for any other ask, and for a talk to any other session.
/// A talk the node was handed for such a session it refuses too, but
/// in words that name no field, and only after the shell let the words
/// go (DM2UB0's ruling, 2026-12-18).
pub fn talk_refused(said: &Value, routes: &crate::tell::Routes) -> Option<Value> {
    if said["ask"] != "talk" {
        return None;
    }
    let address = said["address"].as_str()?;
    let on = routes.lives_on(address)?;
    eprintln!("{}", kept_back(address, &on));
    Some(json!({"error": {"code": "refused", "message": stays(address, &on)}}))
}

/// The journal's line of words handed the daemon for the session at
/// `address`, which lives `on` a machine this one only hears of:
/// that they were sent nowhere, and nothing of what they said.
#[must_use]
pub fn kept_back(address: &str, on: &str) -> String {
    format!(
        "agents: words of the person's for a session on another machine, {} on {}: \
         sent nowhere, refused and said",
        quoted(address),
        quoted(on)
    )
}

/// The journal's line of a press on the row of the session at
/// `address`, which lives `on` a machine this one only hears of, as
/// the daemon `answered` it: which of the node's three answers it
/// met, and for one that met none the code it was answered under.
/// Nothing of what he picked.
#[must_use]
pub fn met(address: &str, on: &str, answered: &Value) -> String {
    let how = match answered["error"]["code"].as_str() {
        None if answered.get("kept").is_some() => "kept for reach".to_owned(),
        None => "steered".to_owned(),
        Some("refused") => "refused and said".to_owned(),
        Some(code) => format!("neither, not sent ({})", quoted(code)),
    };
    format!(
        "agents: a pick on a row from another machine, {} on {}: {how}",
        quoted(address),
        quoted(on)
    )
}

#[cfg(test)]
mod tests {
    use serde_json::{Value, json};

    use super::super::{PutOff, answer_of, records};
    use super::{asked_on, met, offered, picks};
    use crate::joels::JoelCan;
    use crate::session::Session;

    /// When each ask in these cases began.
    const SINCE: &str = "2026-12-17T11:00:00.000Z";

    /// A question of two choices that takes his own words too, at
    /// its fourth raising.
    fn question() -> Value {
        json!({"kind": "question", "said": "which tide?", "since": SINCE,
            "ask": {"choices": [{"value": "neap"}, {"value": "spring"}],
                "allowOther": true, "raised": 4}})
    }

    /// A session as the node lists the row of a stub: running, on
    /// kestrel, leading with `wants`.
    fn stub(wants: &Value) -> Value {
        json!({"standing": "running", "here": false, "machine": "kestrel", "picks_cross": true,
            "presence": {"addresses": ["SKIFF"], "title": "Sounding the Bar",
                "relayedFrom": "kestrel", "wants": wants}})
    }

    /// The want records served of `sessions`.
    fn served(sessions: &[Value]) -> Vec<Value> {
        let sessions: Vec<Session> = sessions.iter().map(Session).collect();
        records(&sessions, &JoelCan::default(), (&PutOff::default(), 0))
    }

    /// A row from another machine offers the choices its ask shows
    /// and no place for his own words, whatever its ask allows, says
    /// the machine it lives on, and serves nothing it asks beside its
    /// first: the node passes on a pick of its leading ask and
    /// refuses every other word. Served as a home session's, the row
    /// drew a field for his words and each thing beside, and every
    /// one was an act spent on a refusal.
    #[test]
    fn a_row_from_another_machine_serves_the_choices_it_shows_and_nothing_else() {
        let mut session = stub(&question());
        let beside = json!({"kind": "blocked", "said": "and the chart?", "forPerson": true,
            "since": "2026-12-17T11:05:00.000Z"});
        session["presence"]["wanting"] = json!([beside]);
        let made = served(&[session]);
        assert_eq!(made.len(), 1, "one record of its one session");
        assert_eq!(
            made[0]["answers"],
            json!({"want": format!("question@{SINCE}"), "own": false, "raised": 4,
                "choices": [
                    {"value": "neap", "label": "neap", "description": "", "recommended": false},
                    {"value": "spring", "label": "spring", "description": "",
                        "recommended": false}]}),
            "it serves another answer than the choices its ask shows, his own words \
             among them"
        );
        assert_eq!(
            (&made[0]["relayedFrom"], &made[0]["also"]),
            (&json!("kestrel"), &json!([])),
            "it doesn't say the machine it lives on, or serves what it asks beside its first"
        );
        let mut home = stub(&question());
        home["presence"]
            .as_object_mut()
            .expect("a presence")
            .remove("relayedFrom");
        let made = served(&[home]);
        assert_eq!(
            (&made[0]["answers"]["own"], made[0].get("relayedFrom")),
            (&json!(true), None),
            "a session this machine links itself is served as one only heard of"
        );
    }

    /// Its choices are served only where the node says a pick crosses
    /// from this machine: a node that proves no surface of his passes
    /// no pick on, and one that says nothing of it is older, read the
    /// same. Served anyway, each choice drawn was a press the node
    /// refused. Such a row still says where its session lives, and is
    /// no ask he can act on from here but by its window.
    #[test]
    fn a_row_no_pick_crosses_from_serves_no_choice() {
        let said = [
            (json!(false), "says none crosses"),
            (Value::Null, "says nothing"),
        ];
        for (crosses, what) in said {
            let mut session = stub(&question());
            session["picks_cross"] = crosses;
            let made = served(std::slice::from_ref(&session));
            assert_eq!(
                (&made[0]["answers"], &made[0]["relayedFrom"]),
                (&Value::Null, &json!("kestrel")),
                "a row whose node {what} serves a choice, or not where it lives"
            );
            assert_eq!(
                offered(&session, &question()),
                Value::Null,
                "a row whose node {what} is offered an answer from here"
            );
        }
        assert_eq!(
            offered(&stub(&question()), &question())["own"],
            json!(false),
            "a row a pick crosses from isn't offered its picks"
        );
    }

    /// The node's ask for such a pick names the surface that pressed
    /// it as the interface takes one, a word of 1 to 32 lowercase
    /// letters beside the address; a word of any other shape, for
    /// which the node would refuse the whole ask, is left out, and so
    /// is none.
    #[test]
    fn a_pick_for_another_machine_names_the_surface_that_pressed_it() {
        let steer = json!({"ask": "steer", "address": "SKIFF", "steer": {"act": "answer"}});
        assert_eq!(
            asked_on(steer.clone(), Some("launcher"))["surface"],
            json!("launcher"),
            "the surface that pressed it isn't named beside the address"
        );
        let long = "a".repeat(33);
        for surface in [
            None,
            Some(""),
            Some("Launcher"),
            Some("page 2"),
            Some(long.as_str()),
        ] {
            assert_eq!(
                asked_on(steer.clone(), surface),
                steer,
                "{surface:?} changed the ask, which the node refuses whole for such a word"
            );
        }
    }

    /// An ask of another machine's session that nothing picked from
    /// here answers offers nothing: one that takes only his words,
    /// which stay on the machine he types them on; an approval, a
    /// yes being given on the machine that asks it; and one whose
    /// choice bids of a post in his name, which this machine's node
    /// would keep and another's read. Its row is then the one
    /// answered in its window.
    #[test]
    fn an_ask_from_another_machine_that_no_pick_answers_offers_nothing() {
        let words = json!({"kind": "question", "said": "which trip?", "since": SINCE,
            "ask": {"choices": [], "allowOther": true}});
        let yes = json!({"kind": "approval", "said": "Run it", "since": SINCE,
            "ask": {"choices": [{"value": "yes"}, {"value": "no"}]}});
        let mut bids = question();
        bids["ask"]["choices"][0]["bid"] = json!({"change": "core#1", "mode": "post"});
        for (wants, what) in [
            (words, "his own words alone"),
            (yes, "a yes"),
            (bids, "a bid"),
        ] {
            assert_eq!(picks(&wants), Value::Null, "{what} was offered from here");
            let made = served(&[stub(&wants)]);
            assert_eq!(
                (&made[0]["answers"], &made[0]["relayedFrom"]),
                (&Value::Null, &json!("kestrel")),
                "{what}: its record offers an answer, or doesn't say where it lives"
            );
        }
    }

    /// His own words to such a row are refused at the daemon in one
    /// line that ends on where he answers, and nothing is sent: the
    /// node would refuse them, and what he types never leaves this
    /// machine for a refusal. A pick of a shown choice is steered,
    /// naming the raising its row showed and nothing the node takes
    /// of no pick.
    #[test]
    fn his_words_to_a_row_from_another_machine_are_refused_saying_where_he_answers() {
        let made = served(&[stub(&question())]);
        let said = |fields: Value| {
            let mut said = json!({"ask": "answer", "address": "SKIFF",
                "want": format!("question@{SINCE}"), "raised": 4});
            for (field, value) in fields.as_object().expect("fields") {
                said[field] = value.clone();
            }
            answer_of(&said, &made, 0).expect("an answer")
        };
        assert_eq!(
            said(json!({"other": "the ebb"})),
            Err(
                "SKIFF lives on kestrel, and only the choices it shows can be picked \
                 from here: say this on kestrel"
                    .to_owned()
            ),
            "his own words to a row from another machine weren't refused, saying where"
        );
        let steer = said(json!({"value": "neap"})).expect("a pick is steered");
        let words: Vec<&String> = steer["steer"]
            .as_object()
            .expect("a steer")
            .keys()
            .collect();
        assert_eq!(
            words,
            ["act", "at", "from", "raised", "value", "want"],
            "a pick says a word the node passes on no pick for"
        );
    }

    /// Each press on such a row says in the journal which of the
    /// node's three answers it met, by the row and its machine, so
    /// the hour counts them; one that met none says the code it was
    /// answered under. Never what he picked.
    #[test]
    fn a_press_on_a_row_from_another_machine_says_which_answer_it_met() {
        let said = |answered: Value| met("SKIFF", "kestrel", &answered);
        let opens = "agents: a pick on a row from another machine, SKIFF on kestrel: ";
        let refused = |code: &str| json!({"error": {"code": code, "message": "answer on kestrel"}});
        for (answered, how) in [
            (json!({"steered": {"machine": "kestrel"}}), "steered"),
            (json!({"kept": "SKIFF"}), "kept for reach"),
            (refused("refused"), "refused and said"),
            (refused("not-an-ask"), "neither, not sent (not-an-ask)"),
        ] {
            assert_eq!(said(answered), format!("{opens}{how}"));
        }
    }
}
