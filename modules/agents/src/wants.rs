//! What each session asks Joel, as For You's Needs You lists it: one
//! `want` record per session running or parked whose want is truly his
//! (`joels::asks_joel`), never one whose want is an action, since that's
//! one of its own items, which For You lists itself (Holding.wanting),
//! nor one asking for a secret, which is put to him where his yes
//! releases it, wherever that is set up (joels.rs says where).
//! Each says what it asked, since when, whether it's parked, and the
//! answers it offers to a single question (harness #1394), the one it
//! recommends first, so the shell reads them rather than parsing every
//! session's presence (KRINS0 item 2). Answering is asked of the daemon
//! too (`answer_of`), which finds the want by the session's address; the
//! shell names the want it was shown, and one the session no longer asks
//! is refused. Each says too whether it rings the
//! shell's bell (`rings`) and who it is (`known`), by which the shell
//! rings once for each (Sessions.qml's stopped), so the shell judges no
//! want itself (KRINS0 item 4, ending #3853's stopgap). Joel may put one
//! off for an hour (`PutOff`), and it says so and rings for none of it, so
//! the shell leaves it out of what needs him until then.
//!
//! Long because a want's record, its putting off, its ring and the
//! answer steered to it are each read from the same session's presence,
//! and their cases share its stand-in sessions.

use std::collections::BTreeMap;
use std::fs;
use std::io;
use std::path::Path;
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use serde_json::{Value, json};

use crate::acts;
use crate::address::{asked_by, capitals};
use crate::clock;
use crate::joels::{self, JoelCan};
use crate::receipts;
use crate::session::{Lives, Session};

/// The kind of a session's want record.
pub const KIND: &str = "want";

/// The place its keys are under, Agents'.
const PLACE: &str = "agents";

/// The want records served last, for answering one: shared between the
/// daemon's loop, which holds them, and its asks.
#[derive(Clone, Default)]
pub struct Wants(Arc<Mutex<Vec<Value>>>);

impl Wants {
    /// Holds the wants among `records` from now on.
    pub fn hold<'a>(&self, records: impl Iterator<Item = &'a Value>) {
        let held = records
            .filter(|record| record["kind"] == KIND)
            .cloned()
            .collect();
        *self.0.lock().unwrap_or_else(PoisonError::into_inner) = held;
    }

    /// Answers a want, steered through the node at `node`, refused where
    /// there's none; None for any ask but an answer.
    pub fn answer(&self, said: &Value, node: Option<&Path>, now_ms: u128) -> Option<Value> {
        let held = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        let steer = answer_of(said, &held, now_ms)?;
        drop(held);
        Some(match (steer, node) {
            (Err(why), _) => json!({"error": {"code": "not-an-ask", "message": why}}),
            (Ok(steer), Some(node)) => acts::done(Ok(steer), node),
            (Ok(_), None) => json!({"error": {"code": "unsteered",
                "message": "this machine runs no node to steer it through"}}),
        })
    }

    /// Who the want `{ "ask": "not-now", "address", "known" }` names is
    /// (`known`), refused where it names no ask Joel saw, where its session
    /// wants nothing, or where it asks other than the `known` he saw, which
    /// still needs him; None for any other ask.
    pub fn put_off(&self, said: &Value) -> Option<Result<String, String>> {
        if said["ask"] != "not-now" {
            return None;
        }
        // Only by an address of an address's shape, as an act is asked
        // (acts.rs): the long s reads as S in Unicode's capitals.
        let address = match asked_by("not-now", &said["address"]) {
            Ok(address) => address,
            Err(why) => return Some(Err(why)),
        };
        let Some(seen) = said["known"].as_str().filter(|seen| !seen.is_empty()) else {
            return Some(Err("not-now names no ask Joel saw".to_owned()));
        };
        let held = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        let known = held
            .iter()
            .find(|one| {
                one["address"]
                    .as_str()
                    .is_some_and(|own| capitals(own) == address)
            })
            .and_then(|one| one["known"].as_str())
            .map(str::to_owned);
        Some(match (known, seen) {
            (None, _) => Err(format!("{address} wants nothing of Joel to put off")),
            (Some(known), seen) if known != seen => Err(format!(
                "{address} asks something new, which still needs Joel"
            )),
            (Some(known), _) => Ok(known),
        })
    }
}

/// How long Not Now puts a want off: an hour, after which it needs Joel
/// again if it still stands (WCJQSG, 2026-11-16, on Joel's "i can't get
/// this highlighted notice to go away" of a yes waiting five hours).
pub const PUT_OFF_FOR_MS: u128 = 3_600_000;

/// The file beside the daemon's others that keeps the wants put off, so a
/// daemon started again within the hour still holds them off.
pub const PUT_OFF_FILE: &str = "wants-put-off.json";

/// The wants Joel put off, by who each is (`known`), each until when, in
/// milliseconds.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct PutOff(BTreeMap<String, u128>);

impl PutOff {
    /// What `path` keeps at `now_ms`, each held at most an hour from then
    /// whatever the file says or the clock did, or none put off when it
    /// isn't there or can't be read whole.
    pub fn read(path: &Path, now_ms: u128) -> Self {
        let said: Value = fs::read(path)
            .ok()
            .and_then(|bytes| serde_json::from_slice(&bytes).ok())
            .unwrap_or(Value::Null);
        let kept = said.as_object().map(|by| {
            by.iter()
                .filter_map(|(known, until)| {
                    let until = u128::from(until.as_u64()?).min(now_ms + PUT_OFF_FOR_MS);
                    Some((known.clone(), until))
                })
                .collect()
        });
        Self(kept.unwrap_or_default())
    }

    /// Writes what's put off to `path` whole, renamed into place.
    pub fn write(&self, path: &Path) -> io::Result<()> {
        if let Some(folder) = path.parent() {
            fs::create_dir_all(folder)?;
        }
        let writing = path.with_extension("json.new");
        let said: serde_json::Map<String, Value> = self
            .0
            .iter()
            .map(|(known, until)| (known.clone(), json!(u64::try_from(*until).unwrap_or(0))))
            .collect();
        fs::write(&writing, Value::Object(said).to_string())?;
        fs::rename(&writing, path)
    }

    /// Joel puts off the want `known` at `now_ms`, for an hour; those whose
    /// hour is over are let go, so what's kept never grows.
    pub fn put(&mut self, known: &str, now_ms: u128) {
        self.0.retain(|_, until| *until > now_ms);
        self.0.insert(known.to_owned(), now_ms + PUT_OFF_FOR_MS);
    }

    /// Whether a want's hour ended after `after_ms` and by `by_ms`, so it
    /// needs Joel again though no wait for it ended, as a sleep or a
    /// session said first leaves it.
    pub fn ended_between(&self, after_ms: u128, by_ms: u128) -> bool {
        self.0
            .values()
            .any(|until| *until > after_ms && *until <= by_ms)
    }

    /// Whether the want `known` is put off at `now_ms`.
    pub fn holds(&self, known: &str, now_ms: u128) -> bool {
        self.0.get(known).is_some_and(|until| *until > now_ms)
    }

    /// Whether what `one` wants of Joel now is put off at `now_ms`.
    pub fn holds_for(&self, one: Session, now_ms: u128) -> bool {
        one.presence()
            .and_then(|presence| presence.get("wants"))
            .filter(|wants| wants.is_object())
            .is_some_and(|wants| self.holds(&known(one.address(), wants), now_ms))
    }

    /// How long from `now_ms` until the soonest want still put off needs
    /// Joel again, so its record is made anew then, and at most a minute,
    /// since a sleep stops the wait's clock but not the hour's; none while
    /// none is.
    pub fn wait(&self, now_ms: u128) -> Option<Duration> {
        self.0
            .values()
            .filter(|until| **until > now_ms)
            .min()
            .map(|until| Duration::from_millis(u64::try_from(until - now_ms).unwrap_or(u64::MAX)))
            .map(|wait| wait.min(Duration::from_mins(1)))
    }
}

/// A want record per session asking Joel, the oldest ask first, one Joel
/// put off saying so at `now_ms`.
pub fn records(
    sessions: &[Session],
    joel_can: &JoelCan,
    (put_off, now_ms): (&PutOff, u128),
) -> Vec<Value> {
    let mut wanting: Vec<(String, Value)> = sessions
        .iter()
        .filter(|one| matches!(one.lives(), Lives::Running | Lives::Parked))
        .filter(|one| joels::asks_joel(one.presence(), joel_can))
        .filter_map(|one| {
            let wants = one.presence()?.get("wants")?;
            if wants["kind"] == "action" {
                return None;
            }
            let title = one.named().0;
            let asked = wants["said"]
                .as_str()
                .filter(|said| !said.is_empty())
                .map_or_else(|| title.clone(), str::to_owned);
            let since = wants["since"].as_str().unwrap_or("").to_owned();
            let known = known(one.address(), wants);
            let held_off = put_off.holds(&known, now_ms);
            let record = json!({
                "key": format!("{KIND}:{PLACE}:{}", one.address()),
                "kind": KIND,
                "address": one.address(),
                "title": title,
                "asked": asked,
                // The want's own kind and words, as the bell's notice says
                // them, since the presence may let them go before this does.
                "wants": wants["kind"].as_str().unwrap_or(""),
                "said": wants["said"].as_str().unwrap_or(""),
                "whole": whole(wants),
                "withheld": withheld(wants),
                "since": since,
                "parked": one.lives() == Lives::Parked,
                "answers": answers(wants),
                "rings": rings(wants) && !held_off,
                "putOff": held_off,
                "known": known,
            });
            Some((since, record))
        })
        .collect();
    wanting.sort_by(|a, b| a.0.cmp(&b.0));
    wanting.into_iter().map(|(_, record)| record).collect()
}

/// The most of a want's whole question read, in characters, as the
/// harness writes it: one past this is none of its writing, so it's left
/// for the short line (85PKB2, 2026-11-24).
const WHOLE_AT_MOST: usize = 4000;

/// What a want asks in full, as the harness keeps it beside its short
/// line (`asked`: paragraphs, list lines and indentation kept), so Talk and
/// For You show the whole question with its choices (Joel's bar of
/// 2026-11-24, that any surface he is in answers a question in full), and
/// its session's drawer reads it under what it needs him for; none
/// where it says no more than its short line, trimmed, or past
/// `WHOLE_AT_MOST`.
///
/// None too where it is a payload and no words (`a_payload`), whatever
/// kind its want says. The drawer alone refused one, so a secret's
/// payload under a kind spelt another way, which `joels::asks_joel`
/// takes for a want of his, was still served here as the want's whole
/// question, the item it names and the command it's for drawn where he
/// answers (a council, 2026-12-11). Every reader in this daemon asks
/// here, the want record and the drawer, so the refusal is here. The
/// shell's reading of a look (launcher/LookWants.js) takes the
/// presence's own `asked` and is not held by it.
pub fn whole(wants: &Value) -> &str {
    beside(wants)
        .filter(|asked| !a_payload(asked))
        .unwrap_or("")
}

/// Whether a want asks more than its short line and that is held back
/// as a payload, so where he answers can say there is more it can't
/// show rather than nothing. The harness writes no payload as the
/// whole ask of a question or a yes (read in its source at 5222958f,
/// 2026-12-11, by its keeper), but a session's own words may be bare
/// JSON, and a look said as a want carries whatever its session wrote.
pub fn withheld(wants: &Value) -> bool {
    beside(wants).is_some_and(a_payload)
}

/// What a want says beside its short line, where it says more than
/// that line and no more than the harness writes.
fn beside(wants: &Value) -> Option<&str> {
    let said = wants["said"].as_str().unwrap_or("").trim();
    wants["asked"]
        .as_str()
        .filter(|asked| !asked.trim().is_empty() && asked.trim() != said)
        .filter(|asked| asked.chars().count() <= WHOLE_AT_MOST)
}

/// Whether what a want asks in full is no words of its session's but a
/// payload: JSON that is an object, or a list holding one, as the node
/// reads a secret ask, or either written as a string. It is read as
/// the kit puts words on a line and with every letter that takes no
/// cell left out, so nothing unseen standing against a brace hides
/// it: read as written, a byte-order mark ahead of it failed the
/// reading and the payload was drawn with the mark dropped, and with
/// only the kit's unseen letters dropped a joiner, a soft hyphen or a
/// variation selector did the same (two councils, 2026-12-11).
///
/// Nor does it rest on the reading ending well, which let through
/// whatever stood after a payload, a second one on the next line, one
/// cut short and a list nested deeper than the reader goes. Each
/// value read before the reading fails is weighed, and a text that
/// leads with a brace or a bracket and anywhere opens an object as
/// JSON writes one is a payload though it never closes. A sentence in
/// quotes, a list of words and prose that opens with a brace are
/// words still.
fn a_payload(asked: &str) -> bool {
    fn holds_an_object(read: &Value) -> bool {
        match read {
            Value::Object(_) => true,
            Value::Array(items) => items.iter().any(holds_an_object),
            Value::String(written) => a_payload(written),
            _ => false,
        }
    }
    let mut letter = [0; 4];
    let seen: String = terminal_kit::layout::spaced(asked)
        .chars()
        .filter(|one| terminal_kit::layout::width(one.encode_utf8(&mut letter)) > 0)
        .collect();
    let seen = seen.trim();
    (seen.starts_with(['{', '[']) && opens_an_object(seen))
        || serde_json::Deserializer::from_str(seen)
            .into_iter::<Value>()
            .map_while(Result::ok)
            .any(|read| holds_an_object(&read))
}

/// Whether a text anywhere opens an object as JSON writes one: a
/// brace, a key in quotes and its colon, whatever follows or doesn't.
fn opens_an_object(text: &str) -> bool {
    text.match_indices('{').any(|(at, _)| {
        let Some(key) = text[at + 1..].trim_start().strip_prefix('"') else {
            return false;
        };
        let mut escaped = false;
        for (end, letter) in key.char_indices() {
            match letter {
                '\\' if !escaped => escaped = true,
                '"' if !escaped => return key[end + 1..].trim_start().starts_with(':'),
                _ => escaped = false,
            }
        }
        false
    })
}

/// Whether a want stops its session on Joel's keys now, a question or a
/// yes, which the shell's bell rings for: never a run that ended blocked
/// while he was away, which waits for him to look (WCJQSG's pivot,
/// 2026-11-12, on Joel's "my computer constantly dinging instead of being
/// brought to what i need to interact with"), nor a look that asks
/// nothing back, which is a thing to read (`joels::only_shows`).
fn rings(wants: &Value) -> bool {
    matches!(wants["kind"].as_str(), Some("question" | "approval")) && !joels::only_shows(wants)
}

/// Who a want is, whatever its words say as they count up, so one
/// rewording itself doesn't ring again: its session's address and the
/// harness's own id for it, else its kind and when it began, and its
/// words only when it says no start.
fn known(address: &str, wants: &Value) -> String {
    if let Some(id) = wants["id"].as_str().filter(|id| !id.is_empty()) {
        return format!("{address} {id}");
    }
    let kind = wants["kind"].as_str().unwrap_or("");
    let begun = wants["since"]
        .as_str()
        .or_else(|| wants["said"].as_str())
        .unwrap_or("");
    format!("{address} {kind} {begun}")
}

/// What a want offers, as the shell once read it for itself: null when
/// it offers no answers, else the want's id as the session knows it,
/// `<kind>@<since>`, its answers with the one it recommends first and the
/// rest in its order, each `{ value, label, description, recommended }`,
/// and whether it takes Joel's own words. A session elsewhere with them is
/// one Joel can answer from here (`Session::actionable`).
///
/// With them the count of its raising, `raised`, where its session names
/// one (the harness's `ask.raised`): the id is its kind's, kept through
/// every ask of the kind raised while another stands, so only the count
/// tells one ask from the next, two alike among them. A session that
/// names none, as one started before its harness counted, has none here.
///
/// [`raising`] reads the count.
pub(crate) fn answers(wants: &Value) -> Value {
    let ask = &wants["ask"];
    let (Some(given), Some(since)) = (ask["choices"].as_array(), clock::ms_of(&wants["since"]))
    else {
        return Value::Null;
    };
    let recommended = ask["recommended"].as_str().unwrap_or("");
    let choices: Vec<Value> = given
        .iter()
        .filter_map(|one| {
            let value = one["value"].as_str().filter(|value| !value.is_empty())?;
            let label = one["label"]
                .as_str()
                .filter(|label| !label.is_empty())
                .unwrap_or(value);
            Some(json!({
                "value": value,
                "label": label,
                "description": one["description"].as_str().unwrap_or(""),
                "recommended": !recommended.is_empty() && value == recommended,
            }))
        })
        .collect();
    if choices.is_empty() {
        return Value::Null;
    }
    let (first, rest): (Vec<Value>, Vec<Value>) = choices
        .into_iter()
        .partition(|one| one["recommended"] == true);
    let mut offered = json!({
        "want": format!("{}@{}", wants["kind"].as_str().unwrap_or(""), clock::text_of(since)),
        "choices": first.into_iter().chain(rest).collect::<Vec<_>>(),
        "own": ask["allowOther"] == true,
    });
    if let Some(raised) = raising(&ask["raised"]) {
        offered["raised"] = json!(raised);
    }
    offered
}

/// The most a raising counts to: the harness counts in JavaScript, whose
/// whole numbers are exact only this far.
const RAISED_MOST: u64 = (1 << 53) - 1;

/// The count of a raising, as the harness says one: a whole number from
/// one up. Anything else names none: a want's is left out of what it
/// offers, and an answer naming one is refused (`answer_of`).
fn raising(said: &Value) -> Option<u64> {
    said.as_u64()
        .filter(|count| (1..=RAISED_MOST).contains(count))
}

/// The node's ask that answers a session's want, as `acts::done` takes
/// it, from `{ "ask": "answer", "address", "want", "value" }` or `"other"`
/// for Joel's own words: the want found among `wants` by its address, so a
/// want gone or answered since is refused rather than answered, as is one
/// naming another `want` than it asks, so words given to what he was
/// shown never answer a newer ask. One naming none answers what it asks
/// now, as before shells named it: this daemon restarts on a switch, and
/// the shell before it, kept until the launcher's handed over, names none
/// and says nothing of a refusal. Every shell since names one, so this
/// goes once they all have (42P0R4, by Thu 3 Dec). None for any other
/// ask.
///
/// One naming the raising he was shown, `raised`, is refused the same way
/// where its session's ask now counts another, and is steered with the
/// count it named, which the session checks against the one standing as
/// the answer arrives: the id alone held his answer to a session's first
/// ask to be one to its next. One naming none says none, and is read as
/// before. One naming a `raised` that's no count is refused here, saying
/// so: left out, as it was, it went as an answer to whatever its session
/// asked by then, the very thing a count is named to stop (#9167's
/// round).
///
/// One naming a talk, `talk` (receipts.rs), is steered with it as the
/// steer's `id`, so its session says how the answer went on that talk's
/// lines; one naming a talk that's no answer's is refused, saying so.
pub fn answer_of(said: &Value, wants: &[Value], now_ms: u128) -> Option<Result<Value, String>> {
    if said["ask"] != "answer" {
        return None;
    }
    // Only by an address of an address's shape, as an act is asked
    // (acts.rs): this is the steer that carries Joel's answer, and the
    // long s reads as S in Unicode's capitals.
    let address = match asked_by("answer", &said["address"]) {
        Ok(address) => address,
        Err(why) => return Some(Err(why)),
    };
    let Some(offered) = wants
        .iter()
        .find(|one| {
            one["address"]
                .as_str()
                .is_some_and(|own| capitals(own) == address)
        })
        .map(|one| &one["answers"])
    else {
        return Some(Err(format!(
            "{address} asks Joel nothing he can answer here"
        )));
    };
    let Some(want) = offered["want"].as_str() else {
        return Some(Err(format!(
            "{address} asks Joel nothing he can answer here"
        )));
    };
    let raised = raising(&said["raised"]);
    if raised.is_none() && !said["raised"].is_null() {
        return Some(Err(format!(
            "the answer to {address} named a raising that's no count, so it wasn't sent"
        )));
    }
    let Ok(talk) = receipts::id_of(&said["talk"]) else {
        return Some(Err(format!(
            "the answer to {address} named a talk that's no answer's, so it wasn't sent"
        )));
    };
    let other_want = said["want"]
        .as_str()
        .is_some_and(|named| !named.is_empty() && named != want);
    let other_raising = raised
        .zip(raising(&offered["raised"]))
        .is_some_and(|(named, now)| named != now);
    if other_want || other_raising {
        return Some(Err(format!("{address} asks something else now")));
    }
    let mut steer = json!({
        "act": "answer",
        "want": want,
        "from": "joel",
        "at": clock::text_of(i64::try_from(now_ms).unwrap_or(0)),
    });
    if let Some(raised) = raised {
        steer["raised"] = json!(raised);
    }
    if let Some(talk) = talk {
        steer["id"] = json!(talk);
    }
    if let Some(value) = said["value"].as_str().filter(|value| !value.is_empty()) {
        steer["value"] = json!(value);
    } else if let Some(other) = said["other"]
        .as_str()
        .map(str::trim)
        .filter(|o| !o.is_empty())
    {
        steer["other"] = json!(other);
    } else {
        return Some(Err("an answer needs a value or Joel's own words".to_owned()));
    }
    Some(Ok(
        json!({"ask": "steer", "address": address, "steer": steer}),
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn asking(address: &str, standing: &str, wants: &Value) -> Value {
        json!({"standing": standing, "presence": {"addresses": [address],
            "questInfo": {"title": format!("{address} Quest")}, "wants": wants}})
    }

    fn served(sessions: &[Value]) -> Vec<Value> {
        served_at(sessions, &PutOff::default(), 0)
    }

    /// Each want record's session and the whole question it serves, "?"
    /// where it serves none as words.
    fn wholes(wants: &[Value]) -> Vec<(&str, &str)> {
        wants
            .iter()
            .map(|one| {
                (
                    one["address"].as_str().unwrap_or(""),
                    one["whole"].as_str().unwrap_or("?"),
                )
            })
            .collect()
    }

    fn served_at(sessions: &[Value], put_off: &PutOff, now_ms: u128) -> Vec<Value> {
        let sessions: Vec<Session> = sessions.iter().map(Session).collect();
        records(&sessions, &JoelCan::default(), (put_off, now_ms))
    }

    #[test]
    fn a_want_put_off_rings_for_nothing_for_an_hour_then_needs_joel_again() {
        let approval = json!({"kind": "approval", "said": "Run it",
            "since": "2026-11-16T08:32:01.765Z"});
        let sessions = [
            asking("KQL3KB", "running", &approval),
            asking("SKIFF", "running", &json!({"kind": "question"})),
        ];
        let mut put_off = PutOff::default();
        put_off.put("KQL3KB approval 2026-11-16T08:32:01.765Z", 1_000);
        let said = |now_ms| -> Vec<(Value, Value)> {
            served_at(&sessions, &put_off, now_ms)
                .iter()
                .map(|one| (one["putOff"].clone(), one["rings"].clone()))
                .collect()
        };
        // Served oldest asked first, SKIFF's, saying no time, before it.
        assert_eq!(
            said(1_000),
            [(json!(false), json!(true)), (json!(true), json!(false))],
            "the one put off says so and rings for nothing, and the other is as it was"
        );
        assert_eq!(
            said(1_000 + PUT_OFF_FOR_MS - 1),
            said(1_000),
            "for all of the hour"
        );
        assert_eq!(
            said(1_000 + PUT_OFF_FOR_MS),
            [(json!(false), json!(true)), (json!(false), json!(true))],
            "and once it's over the want needs Joel again"
        );
        let held = |at: usize, now_ms| put_off.holds_for(Session(&sessions[at]), now_ms);
        assert_eq!(
            [
                held(0, 1_000),
                held(1, 1_000),
                held(0, 1_000 + PUT_OFF_FOR_MS)
            ],
            [true, false, false],
            "a session's own want is put off for the hour, as its row reads it"
        );
    }

    #[test]
    fn what_is_put_off_is_kept_waited_for_and_let_go_once_over() {
        let mut put_off = PutOff::default();
        put_off.put("SKIFF question-1", 0);
        put_off.put("BUOY approval-1", 600_000);
        assert_eq!(
            put_off.wait(PUT_OFF_FOR_MS - 10_000),
            Some(Duration::from_secs(10)),
            "the soonest still put off is waited for"
        );
        assert_eq!(
            put_off.wait(600_000),
            Some(Duration::from_mins(1)),
            "a minute at most, lest a sleep carry the wait past its hour"
        );
        assert_eq!(
            put_off.wait(PUT_OFF_FOR_MS + 600_000),
            None,
            "and none once all are over"
        );
        put_off.put("KELP approval-2", PUT_OFF_FOR_MS);
        assert!(
            !put_off.0.contains_key("SKIFF question-1"),
            "one whose hour is over is let go as another is put off"
        );
        let path = std::env::temp_dir()
            .join(format!("agents-put-off-{}", std::process::id()))
            .join(PUT_OFF_FILE);
        put_off.write(&path).expect("kept");
        assert_eq!(
            PutOff::read(&path, PUT_OFF_FOR_MS),
            put_off,
            "read back as it was written"
        );
        let stepped_back = PutOff::read(&path, 0);
        assert!(
            stepped_back.holds("KELP approval-2", PUT_OFF_FOR_MS - 1)
                && !stepped_back.holds("KELP approval-2", PUT_OFF_FOR_MS),
            "read with the clock stepped back, held only an hour from then"
        );
        let _ = fs::remove_dir_all(path.parent().expect("its folder"));
        assert_eq!(
            PutOff::read(&path, 0),
            PutOff::default(),
            "and none when there's no file"
        );
    }

    #[test]
    fn not_now_names_the_want_its_session_asks() {
        let held = Wants::default();
        held.hold(
            served(&[asking(
                "SKIFF",
                "running",
                &json!({"kind": "approval", "id": "approval-1"}),
            )])
            .iter(),
        );
        assert_eq!(
            held.put_off(&json!({"ask": "not-now", "address": "skiff",
                "known": "SKIFF approval-1"})),
            Some(Ok("SKIFF approval-1".to_owned())),
            "the ask Joel saw, by its address whatever its case"
        );
        assert!(
            matches!(
                held.put_off(&json!({"ask": "not-now", "address": "SKIFF"})),
                Some(Err(_))
            ),
            "one naming no ask he saw is refused"
        );
        assert!(
            matches!(
                held.put_off(&json!({"ask": "not-now", "address": "BUOY",
                    "known": "BUOY approval-1"})),
                Some(Err(_))
            ),
            "a session wanting nothing is refused"
        );
        assert!(
            matches!(
                held.put_off(&json!({"ask": "not-now", "address": "SKIFF",
                    "known": "SKIFF approval-0"})),
                Some(Err(_))
            ),
            "a newer ask than the one he saw still needs him"
        );
        assert!(
            matches!(held.put_off(&json!({"ask": "not-now"})), Some(Err(_))),
            "and one naming no session is refused"
        );
        assert_eq!(
            held.put_off(&json!({"ask": "not-now", "address": "\u{17f}kiff",
                "known": "SKIFF approval-1"})),
            Some(Err(
                "not-now names \"\\u{17f}kiff\", which has no address's shape, so it's for no \
                 session"
                    .to_owned()
            )),
            "as is one naming it by a long s, which only Unicode's capitals read as SKIFF"
        );
        let mut odd = served(&[asking(
            "SKIFF",
            "running",
            &json!({"kind": "approval", "id": "approval-1"}),
        )]);
        odd[0]["address"] = json!("\u{17f}kiff");
        held.hold(odd.iter());
        assert_eq!(
            held.put_off(&json!({"ask": "not-now", "address": "SKIFF",
                "known": "SKIFF approval-1"})),
            Some(Err("SKIFF wants nothing of Joel to put off".to_owned())),
            "nor is a want held at a long s the one SKIFF is asked for"
        );
        assert_eq!(
            held.put_off(&json!({"ask": "answer"})),
            None,
            "another ask is none of this"
        );
    }

    #[test]
    fn each_session_asking_joel_is_a_want_the_oldest_first() {
        let question = json!({"kind": "question", "said": "which tide?",
            "since": "2026-11-13T05:00:00Z", "ask": {"recommended": "high",
                "allowOther": true, "choices": [
                    {"value": "low", "label": "Low Tide"},
                    {"value": "high", "label": "High Tide", "description": "at noon"},
                    {"value": ""}]}});
        let approval = json!({"kind": "approval", "since": "2026-11-13T04:00:00Z"});
        let wants = served(&[
            asking("SKIFF", "running", &question),
            asking("BUOY", "parked", &approval),
            asking(
                "KELP",
                "running",
                &json!({"kind": "action", "since": "2026-11-13T03:00:00Z"}),
            ),
            asking("REEF", "closed", &question),
            asking("TIDE", "running", &Value::Null),
        ]);
        let keys: Vec<&str> = wants.iter().filter_map(|one| one["key"].as_str()).collect();
        assert_eq!(
            keys,
            ["want:agents:BUOY", "want:agents:SKIFF"],
            "only those asking Joel, never an action nor one closed, the oldest first"
        );
        assert_eq!(
            wants[0],
            json!({"key": "want:agents:BUOY", "kind": "want", "address": "BUOY",
                "title": "BUOY Quest", "asked": "BUOY Quest", "wants": "approval", "said": "",
                "whole": "", "withheld": false, "since": "2026-11-13T04:00:00Z",
                "parked": true, "answers": null, "rings": true, "putOff": false,
                "known": "BUOY approval 2026-11-13T04:00:00Z"}),
            "one asking nothing in words is named by its session, and offers no answers"
        );
        assert_eq!(
            wants[1]["answers"],
            json!({"want": "question@2026-11-13T05:00:00.000Z", "own": true, "choices": [
                {"value": "high", "label": "High Tide", "description": "at noon",
                    "recommended": true},
                {"value": "low", "label": "Low Tide", "description": "", "recommended": false}]}),
            "its answers the recommended first, each labelled, its id as the session knows it"
        );
        assert_eq!(
            (&wants[1]["asked"], &wants[1]["wants"], &wants[1]["said"]),
            (
                &json!("which tide?"),
                &json!("question"),
                &json!("which tide?")
            ),
            "what it asked, in its words, and what kind of want it is"
        );
    }

    /// What a want asks in full is passed on whole, its lines kept, so Talk
    /// and For You say the question as it was put; one longer than the
    /// harness writes, blank, or no more than the short line is none, and
    /// the short line stands. The most is counted in characters, so one
    /// two bytes long fills it exactly.
    #[test]
    fn a_want_says_its_whole_question_lines_kept() {
        let asked = "Which tide do we sail on?\n\n- Low: calmer\n  - at dawn\n- High: faster";
        let want = |put: &Value| {
            json!({"kind": "question", "said": "Which tide do we sail on?",
                "asked": put, "since": "2026-11-13T05:00:00Z"})
        };
        let wants = served(&[
            asking("SKIFF", "running", &want(&json!(asked))),
            asking(
                "MAST",
                "running",
                &want(&json!("\u{e9}".repeat(WHOLE_AT_MOST))),
            ),
            asking(
                "BUOY",
                "running",
                &want(&json!("\u{e9}".repeat(WHOLE_AT_MOST + 1))),
            ),
            asking("KELP", "running", &want(&json!(" \n "))),
            asking("REEF", "running", &want(&json!(7))),
            asking(
                "KEEL",
                "running",
                &want(&json!(" Which tide do we sail on?\n")),
            ),
        ]);
        let most = "\u{e9}".repeat(WHOLE_AT_MOST);
        assert_eq!(
            wholes(&wants),
            [
                ("SKIFF", asked),
                ("MAST", most.as_str()),
                ("BUOY", ""),
                ("KELP", ""),
                ("REEF", ""),
                ("KEEL", "")
            ],
            "the whole as written, else none"
        );
        assert_eq!(
            wants[0]["asked"], "Which tide do we sail on?",
            "its short line is still what it asked"
        );
    }

    /// A whole ask that is a payload is served to no reader, and its
    /// record says one was held back: the one a node reads to release a
    /// secret, under a kind spelt another way, behind a letter unseen or
    /// a blank that is no space, or in a list. Nor behind a letter the
    /// kit keeps that takes no cell, against its braces or inside them;
    /// nor where a reading to its end would fail, with more after it, a
    /// second on the next line, cut short, in a list nested deeper than
    /// the reader goes, or written as a string, more after that too. One
    /// that only looks like one is words, served, and nothing is said
    /// held back.
    #[test]
    fn a_whole_ask_that_is_a_payload_is_never_served() {
        let payload = r#"{"kind":"secret-ask","item":"op://v/i/f","argv":["gh"]}"#;
        let marked = format!("\u{feff}\u{2800}{payload}\u{200b}\n");
        let deep = format!("{}{payload}{}", "[".repeat(200), "]".repeat(200));
        let held = [
            ("SKIFF", "secret_ask", payload.to_owned()),
            ("MAST", "question", marked),
            ("BUOY", "question", format!("[1, [{payload}]]")),
            ("KELP", "approval", " {\"target\": 1}\n".to_owned()),
            ("HULL", "secret_ask", format!("\u{200d}{payload}\u{fe0f}")),
            ("SPAR", "question", format!("\u{ad}{payload}")),
            ("BOOM", "question", payload.replacen('{', "{\u{200d}", 1)),
            ("YARD", "approval", format!("{payload};")),
            ("STAY", "question", format!("{payload}\n{payload}")),
            ("KNOT", "question", payload[..payload.len() - 9].to_owned()),
            ("DECK", "question", deep),
            ("BILGE", "question", format!("{};", Value::from(payload))),
        ];
        let words = [
            ("REEF", "\"Left, or right after the gate?\""),
            ("KEEL", "[\"left\", \"right\"]"),
            ("HELM", "{ left } or { right }?"),
            ("TILLER", "Say {\"left\": 1} or {\"right\": 2}?"),
        ];
        let asks = |address: &str, kind: &str, asked: &str| {
            let want = json!({"kind": kind, "said": "a secret for gh", "asked": asked,
                "since": "2026-12-11T05:00:00Z"});
            asking(address, "running", &want)
        };
        let sessions: Vec<Value> = held
            .iter()
            .map(|(address, kind, asked)| asks(address, kind, asked))
            .chain(words.map(|(address, asked)| asks(address, "question", asked)))
            .collect();
        let wants = served(&sessions);
        let wanted: Vec<(&str, &str)> = held
            .iter()
            .map(|(address, _, _)| (*address, ""))
            .chain(words)
            .collect();
        assert_eq!(
            wholes(&wants),
            wanted,
            "a payload is served as a want's whole question, or words that are none are held back"
        );
        let withheld: Vec<bool> = wants.iter().map(|one| one["withheld"] == true).collect();
        assert_eq!(
            withheld,
            [vec![true; held.len()], vec![false; words.len()]].concat(),
            "a payload held back isn't said so on its record, or words are said held back"
        );
        let said = Value::Array(wants).to_string();
        assert!(
            !said.contains("op://") && !said.contains("argv"),
            "a secret's item or its command is somewhere in the want records: {said}"
        );
    }

    #[test]
    fn a_session_asking_for_a_secret_has_no_want_record() {
        let secret = json!({"kind": "secret-ask", "id": "secret-ask@2026-12-04T21:00:00Z",
            "since": "2026-12-04T21:00:00Z", "said": "a secret for gh"});
        let wants = served(&[
            asking("ROOM", "running", &secret),
            asking("MOORED", "parked", &secret),
            asking("SKIFF", "running", &json!({"kind": "approval"})),
        ]);
        let served: Vec<&Value> = wants.iter().map(|one| &one["address"]).collect();
        assert_eq!(
            served,
            [&json!("SKIFF")],
            "Needs You lists the yes alone, a secret asked for running or parked left out"
        );
    }

    #[test]
    fn a_question_and_a_yes_ring_and_a_run_stuck_does_not() {
        let kinds = ["question", "approval", "blocked", "action"];
        let rang: Vec<bool> = kinds
            .iter()
            .map(|kind| rings(&json!({ "kind": kind })))
            .collect();
        assert_eq!(
            rang,
            [true, true, false, false],
            "only a question and a yes"
        );
        assert!(!rings(&Value::Null), "nor does no want");
        let wants = served(&[
            asking("SKIFF", "running", &json!({"kind": "question"})),
            asking("KELP", "running", &json!({"kind": "blocked"})),
        ]);
        let served: Vec<(&Value, &Value)> = wants
            .iter()
            .map(|one| (&one["address"], &one["rings"]))
            .collect();
        assert_eq!(
            served,
            [
                (&json!("SKIFF"), &json!(true)),
                (&json!("KELP"), &json!(false))
            ],
            "each want served says whether it rings, a run stuck listed but silent"
        );
    }

    #[test]
    fn a_look_asking_nothing_back_is_served_to_be_answered_and_rings_for_nothing() {
        let look = |choices: Value| {
            json!({"kind": "approval", "said": "Look: A review posted",
                "since": "2026-12-08T20:27:17.701Z", "ask": {"choices": choices}})
        };
        let wants = served(&[
            asking(
                "SKIFF",
                "running",
                &look(json!([{"value": "seen", "label": "Just See"}])),
            ),
            asking("KELP", "running", &look(json!([{"value": "Post It"}]))),
        ]);
        let served: Vec<(&Value, &Value, &Value)> = wants
            .iter()
            .map(|one| {
                (
                    &one["address"],
                    &one["rings"],
                    &one["answers"]["choices"][0]["value"],
                )
            })
            .collect();
        assert_eq!(
            served,
            [
                (&json!("SKIFF"), &json!(false), &json!("seen")),
                (&json!("KELP"), &json!(true), &json!("Post It")),
            ],
            "one that only shows him something is still served, so opening it answers it as \
             seen, but rings no bell; one with a choice of its own rings"
        );
    }

    #[test]
    fn a_want_is_known_by_who_it_is_never_by_its_words() {
        let since = "2026-11-06T21:00:00.000Z";
        let approval = |fields: Value| {
            let mut wants = json!({"kind": "approval", "since": since});
            if let (Some(wants), Some(fields)) = (wants.as_object_mut(), fields.as_object()) {
                wants.extend(fields.clone());
            }
            known("8IDU4E", &wants)
        };
        assert_eq!(
            approval(json!({"said": "Holds 2 calls"})),
            approval(json!({"said": "Holds 3 calls"})),
            "a want reworded is the same want"
        );
        assert_ne!(
            approval(json!({})),
            approval(json!({"since": "2026-11-06T21:05:00.000Z"})),
            "one raised again later is another"
        );
        assert_ne!(
            approval(json!({})),
            approval(json!({"kind": "question"})),
            "as is another kind begun at once"
        );
        assert_eq!(
            approval(json!({"id": "approval-1"})),
            "8IDU4E approval-1",
            "the harness's own id comes first"
        );
        assert_eq!(
            known("8IDU4E", &json!({"kind": "question", "said": "Push it?"})),
            "8IDU4E question Push it?",
            "its words only when it gives no start"
        );
    }

    /// SKIFF, running, asking a question since 05:00 that offers `high`.
    fn skiff_asks() -> Vec<Value> {
        served(&[asking(
            "SKIFF",
            "running",
            &json!({"kind": "question", "since": "2026-11-13T05:00:00Z",
                "ask": {"choices": [{"value": "high"}]}}),
        )])
    }

    #[test]
    fn an_answer_is_steered_to_the_want_its_session_asks() {
        let wants = skiff_asks();
        assert_eq!(
            answer_of(
                &json!({"ask": "answer", "address": "skiff", "value": "high",
                    "want": "question@2026-11-13T05:00:00.000Z"}),
                &wants,
                0
            ),
            Some(Ok(
                json!({"ask": "steer", "address": "SKIFF", "steer": {"act": "answer",
                "want": "question@2026-11-13T05:00:00.000Z", "from": "joel",
                "at": "1970-01-01T00:00:00.000Z", "value": "high"}})
            )),
            "by its address, whatever its case, the want's id found here"
        );
        assert_eq!(
            answer_of(
                &json!({"ask": "answer", "address": "SKIFF", "other": " both ",
                    "want": "question@2026-11-13T05:00:00.000Z"}),
                &wants,
                0
            )
            .and_then(Result::ok)
            .map(|ask| ask["steer"]["other"].clone()),
            Some(json!("both")),
            "Joel's own words, trimmed"
        );
        assert!(
            matches!(
                answer_of(
                    &json!({"ask": "answer", "address": "BUOY", "value": "x",
                        "want": "question@2026-11-13T05:00:00.000Z"}),
                    &wants,
                    0
                ),
                Some(Err(_))
            ),
            "a session asking nothing is refused"
        );
        assert_eq!(
            answer_of(
                &json!({"ask": "answer", "address": "\u{17f}kiff", "value": "high",
                    "want": "question@2026-11-13T05:00:00.000Z"}),
                &wants,
                0
            ),
            Some(Err(
                "answer names \"\\u{17f}kiff\", which has no address's shape, so it's for no \
                 session"
                    .to_owned()
            )),
            "as is one asked by a long s, which only Unicode's capitals read as SKIFF"
        );
        let mut odd = skiff_asks();
        odd[0]["address"] = json!("\u{17f}kiff");
        assert_eq!(
            answer_of(
                &json!({"ask": "answer", "address": "SKIFF", "value": "high",
                    "want": "question@2026-11-13T05:00:00.000Z"}),
                &odd,
                0
            ),
            Some(Err("SKIFF asks Joel nothing he can answer here".to_owned())),
            "nor is a want served at a long s the one SKIFF is asked for"
        );
        assert_eq!(
            answer_of(
                &json!({"ask": "answer", "address": "SKIFF",
                    "want": "question@2026-11-13T05:00:00.000Z"}),
                &wants,
                0
            ),
            Some(Err("an answer needs a value or Joel's own words".to_owned())),
            "an answer with no words is refused"
        );
        assert_eq!(
            answer_of(&json!({"ask": "talk"}), &wants, 0),
            None,
            "another ask is none of this"
        );
    }

    #[test]
    fn an_answer_naming_no_want_answers_what_its_session_asks_now() {
        let wants = skiff_asks();
        assert_eq!(
            answer_of(
                &json!({"ask": "answer", "address": "SKIFF", "value": "high"}),
                &wants,
                0
            ),
            answer_of(
                &json!({"ask": "answer", "address": "SKIFF", "value": "high",
                    "want": "question@2026-11-13T05:00:00.000Z"}),
                &wants,
                0
            ),
            "one naming no want answers what it asks now, as a shell before a switch names none"
        );
        for named in [json!(""), json!(null), json!(3)] {
            assert_eq!(
                answer_of(
                    &json!({"ask": "answer", "address": "SKIFF", "value": "high",
                        "want": named}),
                    &wants,
                    0
                ),
                answer_of(
                    &json!({"ask": "answer", "address": "SKIFF", "value": "high"}),
                    &wants,
                    0
                ),
                "a want of {named} is one naming none"
            );
        }
        assert_eq!(
            answer_of(
                &json!({"ask": "answer", "address": "SKIFF", "value": "high",
                    "want": "question@2026-11-13T05:00:00.000Z"}),
                &wants,
                0
            )
            .and_then(Result::ok)
            .map(|ask| ask["steer"]["want"].clone()),
            Some(json!("question@2026-11-13T05:00:00.000Z")),
            "one naming the want it asks is steered to it"
        );
        assert_eq!(
            answer_of(
                &json!({"ask": "answer", "address": "SKIFF", "value": "high",
                    "want": "question@2026-11-13T04:00:00.000Z"}),
                &wants,
                0
            ),
            Some(Err("SKIFF asks something else now".to_owned())),
            "one naming a want it no longer asks is refused"
        );
    }

    /// SKIFF asking as `skiff_asks` has it, its ask the raising counted `raised`.
    fn skiff_raised(raised: &Value) -> Vec<Value> {
        served(&[asking(
            "SKIFF",
            "running",
            &json!({"kind": "question", "since": "2026-11-13T05:00:00Z",
                "ask": {"choices": [{"value": "high"}], "raised": raised}}),
        )])
    }

    #[test]
    fn an_answer_names_the_raising_he_was_shown() {
        let named = |raised: Value| {
            json!({"ask": "answer", "address": "SKIFF", "value": "high",
                "want": "question@2026-11-13T05:00:00.000Z", "raised": raised})
        };
        let counted = skiff_raised(&json!(1_796_800_000_007_u64));
        assert_eq!(
            counted[0]["answers"]["raised"],
            json!(1_796_800_000_007_u64),
            "a want says the count of its raising with its answers"
        );
        let uncounted = [
            json!("7"),
            json!(-1),
            json!(1.5),
            json!(0),
            json!(RAISED_MOST + 1),
        ];
        for none in uncounted {
            assert_eq!(
                skiff_raised(&none)[0]["answers"].get("raised"),
                None,
                "a raising of {none} is none, so its answers say none"
            );
            assert_eq!(
                answer_of(&named(none.clone()), &counted, 0),
                Some(Err(
                    "the answer to SKIFF named a raising that's no count, so it wasn't sent"
                        .to_owned()
                )),
                "an answer naming {none} is refused, never sent on with no count"
            );
        }
        assert_eq!(
            skiff_raised(&json!(null))[0]["answers"].get("raised"),
            None,
            "a want saying no raising says none with its answers"
        );
        assert_eq!(
            answer_of(&named(json!(null)), &counted, 0)
                .and_then(Result::ok)
                .map(|ask| ask["steer"].get("raised").cloned()),
            Some(None),
            "an answer naming no raising is steered with none, as before"
        );
        assert_eq!(
            answer_of(&named(json!(1_796_800_000_007_u64)), &counted, 0)
                .and_then(Result::ok)
                .map(|ask| ask["steer"]["raised"].clone()),
            Some(json!(1_796_800_000_007_u64)),
            "one naming the raising it asks is steered with it"
        );
        assert_eq!(
            answer_of(&named(json!(1_796_800_000_006_u64)), &counted, 0),
            Some(Err("SKIFF asks something else now".to_owned())),
            "one naming a raising since replaced under the same id is refused"
        );
        assert_eq!(
            answer_of(&named(json!(7)), &skiff_asks(), 0)
                .and_then(Result::ok)
                .map(|ask| ask["steer"]["raised"].clone()),
            Some(json!(7)),
            "one naming a raising its want no longer counts is the session's to refuse"
        );
    }

    #[test]
    fn an_answer_names_the_talk_its_session_says_how_it_went_on() {
        // The ask's own id is the one its reply is told by, never the talk's.
        let named = |talk: Value| {
            json!({"ask": "answer", "id": "ask-7", "address": "SKIFF", "value": "high",
                "talk": talk})
        };
        let steered = |id: Value| {
            answer_of(&named(id), &skiff_asks(), 0)
                .and_then(Result::ok)
                .map(|ask| ask["steer"].get("id").cloned())
        };
        assert_eq!(
            steered(json!("answer-1796800000000-1")),
            Some(Some(json!("answer-1796800000000-1"))),
            "an answer naming its talk is steered with it"
        );
        assert_eq!(
            steered(json!(null)),
            Some(None),
            "one naming none is steered with none, as a shell before this sends it"
        );
        for other in [
            json!("talk-1796800000000-1"),
            json!("answer-a/b"),
            json!("answer-a.b_c"),
            json!(7),
        ] {
            assert_eq!(
                answer_of(&named(other.clone()), &skiff_asks(), 0),
                Some(Err(
                    "the answer to SKIFF named a talk that's no answer's, so it wasn't sent"
                        .to_owned()
                )),
                "an answer naming {other} as its talk is refused, never sent on"
            );
        }
    }
}
