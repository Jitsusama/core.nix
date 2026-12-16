//! What a machine may ask of a lend: the request as it is carried on,
//! the budget it goes through and what it may spend, judged by the
//! lend that is the machine's own before anything is sent.

use base64::Engine as _;
use base64::engine::general_purpose::STANDARD;
use serde::Deserialize;

use crate::lend::Lend;
use crate::lend::serve::{HANDED_ON, MOST_BODY};
use crate::unlike::Kind as Unlike;

use super::named::{Named, Whom};
use super::refusal::{LENDS_NOTHING_TO, Refusal, name_only_said, refused, refused_elsewhere};
use super::spend::{Meter, millionths, spend_watch_allows, tier_priced};
use super::{Budget, Kind, Lender, Limits, METHODS, Spending, Used};

/// A lend as it is carried on: its method, path, headers and body.
pub(super) struct Asking {
    pub(super) method: String,
    pub(super) path: String,
    pub(super) headers: Vec<(String, String)>,
    pub(super) body: Vec<u8>,
}

/// Whether `machine` may ask `lend`: what is carried on, through which
/// budget, and how many requests a day it may make and what a model's
/// may spend. A machine whose name no make `booked` is known by its
/// link's word alone, which any machine that link lets in may say, so
/// the lend that names it whole is not its own, and no prefix stands
/// in for that lend: it may hold less than the prefix's does.
pub(super) fn allowed(
    lender: &Lender,
    (machine, booked): (&str, bool),
    lend: &Lend,
    used: &mut Used,
) -> Result<(Asking, Budget, Limits), Refusal> {
    let mut written = lender.written()?;
    if let Some(why) = lender.cut_off_why(machine) {
        return Err(refused(403, why).unlike(Unlike::LendCutOff));
    }
    let unnamed = |why: String| refused(403, why).unlike(Unlike::LendNotNamed);
    let vm = match written.names(machine) {
        Named::By(vm) => vm,
        Named::ByNone => return Err(unnamed(format!("{LENDS_NOTHING_TO}{machine}"))),
        Named::BySeveral(doubled) => return Err(unnamed(doubled.why(machine))),
    };
    if !booked && matches!(vm.whom, Whom::Name(_)) {
        return Err(unnamed(name_only_said(machine)));
    }
    let named = match lend.budget.as_deref() {
        None => vm.budget.clone(),
        Some(asked) if asked == vm.budget || vm.also.iter().any(|also| also == asked) => {
            asked.to_owned()
        }
        Some(asked) => {
            used.budget = Some(vm.budget.clone());
            let why = format!("{machine} may not borrow through the budget {asked}");
            return Err(refused_elsewhere(403, why).unlike(Unlike::LendBudget));
        }
    };
    used.budget = Some(named.clone());
    let (most, usd_a_day) = (vm.requests_a_day, vm.usd_a_day);
    let budget = written.budgets.remove(&named).ok_or_else(|| {
        refused(
            403,
            format!("the budget {named} isn't in this machine's lend"),
        )
    })?;
    used.service = budget.kind;
    if !METHODS.contains(&lend.method.as_str()) {
        let why = format!("a lend may not ask {}", lend.method);
        return Err(refused(403, why).unlike(Unlike::LendPath));
    }
    if !(spoken(&lend.path) && budget.paths.iter().any(|path| within(&lend.path, path))) {
        let why = format!("{machine} may not ask for {}", lend.path.escape_debug());
        return Err(refused(403, why).unlike(Unlike::LendPath));
    }
    let mut headers = Vec::new();
    for (name, value) in &lend.headers {
        let name = name.to_ascii_lowercase();
        if !HANDED_ON.contains(&name.as_str()) {
            continue;
        }
        if !spoken(value) {
            return Err(refused(400, format!("the header {name} isn't one")));
        }
        headers.push((name, value.clone()));
    }
    let body = STANDARD
        .decode(&lend.body)
        .map_err(|_| refused(400, "a lend's body isn't base64"))?;
    if body.len() > MOST_BODY {
        let why = format!("a lend's body is at most {MOST_BODY} bytes");
        return Err(refused(413, why).unlike(Unlike::LendCost));
    }
    used.request_bytes = body.len();
    let spending = match budget.kind {
        Kind::Models => Some(spending(
            lender,
            machine,
            (&named, &budget),
            usd_a_day,
            &body,
            used,
        )?),
        Kind::Forge => None,
    };
    Ok((
        Asking {
            method: lend.method.clone(),
            path: lend.path.clone(),
            headers,
            body,
        },
        budget,
        Limits {
            requests: most,
            spending,
        },
    ))
}

/// What a model's request `body` through `budget`, `named`, may spend of
/// `machine`'s `usd_a_day`; refused where its machine has no cap, its
/// budget no spend-watch budget or spend-watch says no, or where it names
/// no model priced, no most tokens to be answered with within the
/// model's most ([`Modelled::most`]), a service tier the lend holds no
/// price for or more answers than one, since what it may cost can't
/// then be bounded by the model's prices.
fn spending(
    lender: &Lender,
    machine: &str,
    (named, budget): (&str, &Budget),
    usd_a_day: Option<f64>,
    body: &[u8],
    used: &mut Used,
) -> Result<Spending, Refusal> {
    // A body that can't be read as a model's request names nothing.
    let modelled = serde_json::from_slice::<Modelled>(body).unwrap_or_default();
    used.model.clone_from(&modelled.model);
    let most_a_day = usd_a_day.and_then(millionths).ok_or_else(|| {
        let why =
            format!("this machine's lend caps no spend of {machine}'s, so it lends it no model");
        refused(403, why).unlike(Unlike::LendBudget)
    })?;
    // A budget handed here spends the money of the machine that handed
    // it, whose spend-watch is its own and not this machine's, so the
    // day's cap and count alone hold it here.
    let watched = match (&budget.handed, budget.spend_watch.as_deref()) {
        (Some(_), _) => None,
        (None, Some(watched)) => Some(watched),
        (None, None) => {
            let why = format!("the budget {named} names none in spend-watch, so it lends no model");
            return Err(refused(403, why).unlike(Unlike::LendBudget));
        }
    };
    let model = used
        .model
        .as_deref()
        .ok_or_else(|| refused(400, "a model's request names no model"))?;
    let price = budget
        .prices
        .get(model)
        .copied()
        .filter(|price| price.is_one())
        .ok_or_else(|| {
            let why = format!(
                "the model {} has no price in this machine's lend",
                model.escape_debug()
            );
            refused(403, why).unlike(Unlike::LendModel)
        })?;
    let unbounded = |refusal: Refusal| refusal.unlike(Unlike::LendCost);
    let most = modelled.most().map_err(unbounded)?;
    if most > price.most_output() {
        let why = format!(
            "a request of {model} may ask at most {} tokens, not {most}",
            price.most_output()
        );
        return Err(unbounded(refused(400, why)));
    }
    modelled.at_the_models_prices().map_err(unbounded)?;
    if let Some(watched) = watched {
        spend_watch_allows(lender.runtime.as_deref(), watched)
            .map_err(|refusal| refusal.unlike(Unlike::LendSpendWatch))?;
    }
    let asked = u64::try_from(body.len()).unwrap_or(u64::MAX);
    used.meter = Some(Meter::default());
    Ok(Spending {
        most: most_a_day,
        reserved: price.reserved(asked, most),
        price,
        asked,
        answered: most,
        streamed: modelled.stream == Some(true),
    })
}

/// The model a request's body asks for, and the most tokens it may
/// answer with, where it names them, with what else of it bears on what
/// it may cost.
#[derive(Default, Deserialize)]
struct Modelled {
    model: Option<String>,
    /// The most tokens answered, as a messages request names them, and
    /// a chat completion's once did.
    max_tokens: Option<u64>,
    /// The same, as a chat completion's request names them now.
    max_completion_tokens: Option<u64>,
    /// The same, as a responses request names them.
    max_output_tokens: Option<u64>,
    stream: Option<bool>,
    /// The service tier it asks to be made at, which sets its price.
    #[serde(default, deserialize_with = "asked")]
    service_tier: Option<serde_json::Value>,
    /// How many answers a chat completion's request asks, each of which
    /// may run to its most tokens.
    #[serde(default, deserialize_with = "asked")]
    n: Option<serde_json::Value>,
    /// The earlier answer a responses request goes on from, whose whole
    /// conversation its upstream asks with.
    #[serde(default, deserialize_with = "asked")]
    previous_response_id: Option<serde_json::Value>,
    /// The conversation its upstream keeps that a responses request
    /// goes on.
    #[serde(default, deserialize_with = "asked")]
    conversation: Option<serde_json::Value>,
    /// The prompt a responses request asks with: one its upstream
    /// keeps, named by its id, where it is no string.
    #[serde(default, deserialize_with = "asked")]
    prompt: Option<serde_json::Value>,
}

/// The word `said` hands of a model's request, as it was written:
/// none where it says nothing. A map of the name the library keeps
/// for a word's text is the map its upstream is handed, never that
/// text read again. One written that can't be read at all fails its
/// request's whole reading, so the request names nothing and is
/// refused.
fn asked<'de, D: serde::Deserializer<'de>>(said: D) -> Result<Option<serde_json::Value>, D::Error> {
    let (word, past) = crate::heard::word_or_past(said)?;
    if past {
        return Err(serde::de::Error::custom(
            "a word of a model's request can't be read",
        ));
    }
    Ok((!word.is_null()).then_some(word))
}

impl Modelled {
    /// The most tokens it may be answered with, its reasoning's among
    /// them: what it names as `max_tokens`, `max_completion_tokens` or
    /// `max_output_tokens`, whichever its upstream reads. Refused 400
    /// where it names none, and where two it names differ, since the
    /// lend can't tell which its upstream holds it to.
    fn most(&self) -> Result<u64, Refusal> {
        let named = [
            ("max_tokens", self.max_tokens),
            ("max_completion_tokens", self.max_completion_tokens),
            ("max_output_tokens", self.max_output_tokens),
        ];
        let mut named = named
            .into_iter()
            .filter_map(|(name, most)| most.map(|most| (name, most)));
        let (first, most) = named.next().ok_or_else(|| {
            refused(
                400,
                "a model's request names no max_tokens, max_completion_tokens or \
                 max_output_tokens",
            )
        })?;
        match named.find(|(_, other)| *other != most) {
            None => Ok(most),
            Some((other, differs)) => Err(refused(
                400,
                format!(
                    "a model's request names {first} {most} and {other} {differs}, which differ"
                ),
            )),
        }
    }

    /// Whether its model's prices, its body's bytes and its most tokens
    /// bound what it may cost. Refused 400 where it names a service
    /// tier the lend holds no price for ([`tier_priced`]), where it
    /// asks with what its upstream keeps, an earlier answer's
    /// conversation or a prompt stored there, none of it in its body,
    /// and where it asks more answers than one, each of which may run
    /// to its most tokens.
    fn at_the_models_prices(&self) -> Result<(), Refusal> {
        if let Some(tier) = self.service_tier.as_ref().filter(|tier| !tier_priced(tier)) {
            return Err(refused(
                400,
                format!(
                    "a model's request names the service tier {tier}, which this machine's \
                     lend has no price for"
                ),
            ));
        }
        let kept = [
            ("previous_response_id", self.previous_response_id.is_some()),
            ("conversation", self.conversation.is_some()),
            (
                "prompt",
                self.prompt
                    .as_ref()
                    .is_some_and(|prompt| !prompt.is_string()),
            ),
        ];
        if let Some((name, _)) = kept.into_iter().find(|(_, named)| *named) {
            return Err(refused(
                400,
                format!(
                    "a model's request names {name}, asking with what its upstream keeps, \
                     which its body can't bound"
                ),
            ));
        }
        match self.n.as_ref().filter(|n| n.as_u64() != Some(1)) {
            None => Ok(()),
            Some(n) => Err(refused(
                400,
                format!("a model's request may ask one answer, not {n}"),
            )),
        }
    }
}

/// Whether `said` can stand in a request's head as it is: printable,
/// with no space or line end in it but a header's inner spaces.
pub(super) fn spoken(said: &str) -> bool {
    said.bytes()
        .all(|byte| byte == b' ' || byte.is_ascii_graphic())
        && !said.starts_with(' ')
        && !said.ends_with(' ')
}

/// Whether `path` is `allowed`, or below it where `allowed` ends `/*`,
/// and climbs out of nowhere: its path only letters, digits, `/`, `_`,
/// `-` and `.`, its query only those but `/` and with `=` and `&`, and
/// nothing else, so no relay can read it as climbing by a separator or
/// an escape of its own. Only exactly, unless asked, since below a
/// path a model serves can lie another that spends far more, as a batch
/// of thousands does below `/v1/messages`.
fn within(path: &str, allowed: &str) -> bool {
    let (bare, query) = path.split_once('?').unwrap_or((path, ""));
    let plain = |byte: u8| byte.is_ascii_alphanumeric() || b"_-.".contains(&byte);
    let lent = match allowed.strip_suffix("/*") {
        Some(above) => bare
            .strip_prefix(above)
            .is_some_and(|rest| rest.len() > 1 && rest.starts_with('/')),
        None => bare == allowed,
    };
    lent && bare.starts_with('/')
        && bare.bytes().all(|byte| plain(byte) || byte == b'/')
        && query
            .bytes()
            .all(|byte| plain(byte) || byte == b'=' || byte == b'&')
        && !bare.split('/').any(|part| part == ".." || part == ".")
}
