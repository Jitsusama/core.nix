//! A review a session approved for Joel, as its landing says it, and his
//! taking it back.
//!
//! A session he is behind posts a review on anyone's change with no
//! word of his typed. Where that review says yes to a merge, the session
//! says a landing with one field more, `approval`: the change (its page,
//! else its label), its author, the host's id of the review where it
//! gave one, and the words of his it went on, where it went on any.
//! Landed lists it as any landing and To Try never holds it, since it
//! asks him nothing: it is there so he can see what was said in his
//! name, and take it back.
//!
//! Taking it back is one ask of the shell's, by the landing's key alone
//! ([`WITHDRAW`]), which the landing's record carries whole while it can
//! be taken back. The daemon finds the landing it holds and asks the
//! node to steer the session that approved with an answer, as an answer
//! to what a session asks goes (wants.rs): the want is `approval:` and
//! the landing's own `at`, the value `withdraw`. Only that session holds
//! the host's word, so only it can dismiss the review; it then says the
//! same landing again with `withdrawn`: when, and how it went,
//! `dismissed` or the host's refusal in words. The shell names no
//! address, change or review, so an ask can take back only what a
//! landing held here says was approved.
//!
//! What it can't do: a session that has ended is steered by nothing, so
//! its landing carries no ask and the ask is refused saying where the
//! review can be dismissed by hand. What the host made of the steer is
//! known only once the session says the landing again.

use serde_json::{Value, json};
use terminal_kit::layout::blanked;

use crate::clock;
use crate::feedback::Landings;
use crate::tell::{Heard, Routes};

/// The shell's ask that takes an approval back, by its landing's key.
pub const WITHDRAW: &str = "withdraw-review";

/// How a session says a review was taken back at its host.
const DISMISSED: &str = "dismissed";

/// The most characters kept of a change's page or label.
const CHANGE_MOST: usize = 300;

/// The most kept of an author's name and of a review's id.
const NAME_MOST: usize = 80;

/// The most kept of his words it went on, and of a host's refusal.
const WORDS_MOST: usize = 200;

/// A word of a landing's `approval`, a session's own and so read as a
/// stranger's: cut to `most` characters and then blanked of what draws
/// nothing. A number is its digits, since a host's id of a review is
/// said as either.
fn worded(value: &Value, most: usize) -> String {
    let said = match value {
        Value::String(said) => said.clone(),
        Value::Number(said) => said.to_string(),
        _ => return String::new(),
    };
    let cut: String = said.chars().take(most).collect();
    blanked(&cut).trim().to_owned()
}

/// The approval `one` says, a landing as its session said it, as Landed
/// serves it: the change, and its author, the review's id and his words
/// where it says them; and once the session answered his taking it
/// back, `withdrawn`: when, in milliseconds since 1970 or null, whether
/// it was `taken` back, and the host's words `why` not. None where the
/// landing says no approval, names no change, or says no time it landed
/// that reads as one, since that time is what names it to its session.
pub fn of(one: &Value) -> Option<Value> {
    let said = &one["approval"];
    let change = worded(&said["change"], CHANGE_MOST);
    if !said.is_object() || change.is_empty() || clock::ms_of(&one["at"]).is_none() {
        return None;
    }
    let mut approval = json!({"change": change});
    for (field, most) in [
        ("author", NAME_MOST),
        ("review", NAME_MOST),
        ("on", WORDS_MOST),
    ] {
        let words = worded(&said[field], most);
        if !words.is_empty() {
            approval[field] = json!(words);
        }
    }
    let withdrawn = &said["withdrawn"];
    if withdrawn.is_object() {
        let how = worded(&withdrawn["how"], WORDS_MOST);
        let taken = how == DISMISSED;
        approval["withdrawn"] = json!({"at": clock::ms_of(&withdrawn["at"]), "taken": taken});
        if !taken {
            approval["withdrawn"]["why"] = json!(how);
        }
    }
    Some(approval)
}

/// How far `one`, a landing as said, stands: 0 where it says no
/// approval, 1 approved and unanswered, 2 answered that the host
/// wouldn't take it back, 3 taken back; and when it says that was
/// answered, in milliseconds, 0 where it says no time. Of two sayings
/// of one landing the one that stands further is the one to hold, and
/// of two alike the one answered later, since its session says the
/// same landing again to say each answer: so a copy that dropped the
/// approval gives way to one that bears it, and a taking back is never
/// unsaid by a refusal, however late that says it was.
pub fn stands(one: &Value) -> (u8, i64) {
    let Some(approval) = of(one) else {
        return (0, 0);
    };
    let withdrawn = &approval["withdrawn"];
    if !withdrawn.is_object() {
        return (1, 0);
    }
    let rank = if withdrawn["taken"] == true { 3 } else { 2 };
    (rank, withdrawn["at"].as_i64().unwrap_or(0))
}

/// The ask a landing's record carries while its approval can be taken
/// back, `key` the landing's own: none once it was taken back, and none
/// for a session that no longer `lives`, which nothing steers. One the
/// host refused to take back carries it still, so he can ask again.
pub fn withdraw(key: &str, approval: &Value, lives: bool) -> Option<Value> {
    (lives && approval["withdrawn"]["taken"] != true)
        .then(|| json!({"ask": WITHDRAW, "landing": key}))
}

/// `approval` as the record of the landing `key` serves it, with what
/// can still be done about it: the ask that takes it back while one can
/// be sent, and `ended` where its session no longer `lives` and the
/// review stands, when only the change's own page takes it back.
pub fn offered(key: &str, mut approval: Value, lives: bool) -> Value {
    match withdraw(key, &approval, lives) {
        Some(ask) => approval["withdraw"] = ask,
        None if approval["withdrawn"]["taken"] != true => approval["ended"] = json!(true),
        None => {}
    }
    approval
}

/// The page of the change `approval` is of, where it names one a
/// browser opens, for a landing that names no page of its own.
pub fn page(approval: &Value) -> Option<&str> {
    let change = approval["change"].as_str()?;
    change.starts_with("https://").then_some(change)
}

/// The node's ask for his Withdraw `said`, or why it isn't asked, and
/// none for any other ask. The landing is found among `landings` by its
/// key, and the session that approved by `routes`, at `now_ms`.
pub fn steer_of(
    said: &Value,
    landings: &Landings,
    routes: &Routes,
    now_ms: u128,
) -> Option<Result<Value, String>> {
    (said["ask"] == WITHDRAW).then(|| {
        let key = said["landing"].as_str().unwrap_or("");
        let landing = landings.get(key).ok_or_else(|| {
            format!(
                "no landing {key:?} is held here now, so no review was taken back: where \
                 its row still stands once Landed is read again, Withdraw there takes it back"
            )
        })?;
        let approval = &landing["approval"];
        let change = approval["change"].as_str().ok_or_else(|| {
            format!(
                "the landing {key:?} says no review approved, so there is none to take \
                 back: no press mends it, and what sent the ask must send it only as a \
                 landing's record carries it"
            )
        })?;
        if approval["withdrawn"]["taken"] == true {
            return Err(format!(
                "the review on {change} was taken back already, so nothing was sent: its \
                 row as it reads now says when"
            ));
        }
        let address = landing["session"]["address"].as_str().unwrap_or("");
        // Only the session whose own address it is: one that merely
        // lists it, as a successor does, approved nothing.
        let own = |heard: &Heard| heard.to.eq_ignore_ascii_case(address);
        let heard = routes.by_address(address).filter(own).ok_or_else(|| {
            format!(
                "the session that approved {change} isn't reached now, ended or on a \
                 machine out of reach, and only it could take its review back, so nothing \
                 was sent: open the change and dismiss the review on its page"
            )
        })?;
        let at = landing["at"].as_str().unwrap_or("");
        Ok(json!({"ask": "steer", "address": heard.to, "steer": {
            "act": "answer", "want": format!("approval:{at}"), "value": "withdraw",
            "from": "joel", "at": clock::text_of(i64::try_from(now_ms).unwrap_or(0))}}))
    })
}

#[cfg(test)]
mod tests;
