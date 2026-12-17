//! What a reading's flags say as sentences: one for each machine that
//! is over, however many have room beside it, one for each key
//! machines refuse by, the lean of an imbalanced realm, and the flags
//! held as a few words each.

use std::fmt::Write as _;

use super::super::{Flag, IMBALANCE, Load, Pack, Reading, why_kept};
use super::{aged, named, percent};
use crate::swarm::unmarked;

/// How many machines that refuse by one key are named, the rest
/// counted.
const MOST_NAMED: usize = 3;

/// A sentence for each flag, in their order, but one for each machine
/// that is over, however many have room beside it: they are counted
/// and the best of them named, where each was a sentence of its own.
pub(super) fn flagged(reading: &Reading) -> Vec<(&'static str, String)> {
    let mut sentences = Vec::new();
    let mut said: Vec<&str> = Vec::new();
    for flag in &reading.flags {
        let Flag::HotWhileCool { hot, .. } = flag else {
            sentences.push(sentence(flag, reading));
            continue;
        };
        if said.contains(&hot.as_str()) {
            continue;
        }
        said.push(hot);
        let cools: Vec<&str> = (reading.flags.iter())
            .filter_map(|other| match other {
                Flag::HotWhileCool { hot: theirs, cool } if theirs == hot => Some(cool.as_str()),
                _ => None,
            })
            .collect();
        sentences.push(match cools.as_slice() {
            [_] => sentence(flag, reading),
            _ => hot_while(hot, &cools, reading),
        });
    }
    sentences
}

/// What one machine over beside several with room means: how many
/// have room, how many of those are cordoned, and the one or two new
/// work should go to, as placement orders them: those not cordoned
/// before those that are, the least loaded first. One that refuses is
/// no place for new work, so it is neither counted nor named; nor is
/// one whose facts aren't fresh, nor one the reading holds no row
/// of, which nothing shows takes work.
/// Where each refuses, runs that still go to them are said
/// ([`Load::takes_runs`]), so rooms that lost one token together
/// aren't read as closed to builds.
fn hot_while(hot: &str, cools: &[&str], reading: &Reading) -> (&'static str, String) {
    let load = |name: &str| reading.machines.iter().find(|one| one.machine == name);
    let is_cordoned = |name: &str| load(name).is_some_and(|one| one.cordoned.is_some());
    let weight = |name: &str| load(name).and_then(|one| one.load).unwrap_or(f64::INFINITY);
    let mut takers: Vec<&str> = (cools.iter().copied())
        .filter(|name| load(name).is_some_and(|one| one.refuses.is_none() && one.fresh()))
        .collect();
    if let [cool] = takers.as_slice() {
        let alone = Flag::HotWhileCool {
            hot: hot.to_owned(),
            cool: (*cool).to_owned(),
        };
        return sentence(&alone, reading);
    }
    let hot = unmarked(hot);
    let count = takers.len();
    if count == 0 {
        return ("hot while cool", no_taker(&hot, cools, reading));
    }
    takers.sort_by(|a, b| {
        (is_cordoned(a).cmp(&is_cordoned(b)))
            .then(weight(a).total_cmp(&weight(b)))
            .then(a.cmp(b))
    });
    let off = takers.iter().filter(|name| is_cordoned(name)).count();
    let free = count - off;
    let fit = if free == 0 { count } else { free };
    let best: Vec<String> = (takers.iter().take(2.min(fit)))
        .map(|name| unmarked(name))
        .collect();
    let names = best.join(" or ");
    let said = if off == 0 {
        let least = if count > 2 {
            ", the least loaded of them,"
        } else {
            ","
        };
        format!(
            "{hot} is over while {count} machines have room; new work should go to \
             {names}{least}"
        )
    } else if free == 0 && reading.machines.iter().any(takes_as_any) {
        return (
            "hot while cool",
            format!(
                "{hot} is over while {count} machines have room, each of them cordoned, so \
                 new work goes to them only where no other machine fits as well"
            ),
        );
    } else if free == 0 {
        let least = if count > 2 {
            "the least loaded of them, "
        } else {
            ""
        };
        format!(
            "{hot} is over while {count} machines have room, each of them cordoned; new work \
             should go to {names} still, {least}{NONE_WITHIN},"
        )
    } else {
        let those = match free {
            1 => "which isn't",
            2 => "which aren't",
            _ => "the least loaded of those that aren't",
        };
        format!(
            "{hot} is over while {count} machines have room, {off} of them cordoned; new work \
             should go to {names}, {those},"
        )
    };
    (
        "hot while cool",
        format!("{said} and each minute of this counts against place's weights"),
    )
}

/// A sentence for the machines that refuse by each key, in the order
/// the keys are first met: those that take work alone, since one that
/// isn't ready is said as that; [`MOST_NAMED`] of them named and the
/// rest counted; and why, where they share one. A row kept before
/// its key was said refuses by the cordon's. Those runs still go to
/// ([`Load::takes_runs`]) are said apart from those under the same
/// key that take none, since one sentence for both is untrue of one.
pub(super) fn refusing(reading: &Reading) -> Vec<(&'static str, String)> {
    let refusers: Vec<(&Load, String, String)> = (reading.machines.iter())
        .filter(|one| one.ready)
        .filter_map(|one| {
            let why = why_kept(one.refuses.as_deref()?);
            Some((one, key_of(one), why))
        })
        .collect();
    let mut keys: Vec<(&str, bool)> = Vec::new();
    for (one, key, _) in &refusers {
        if !keys.contains(&(key.as_str(), one.takes_runs.is_still())) {
            keys.push((key, one.takes_runs.is_still()));
        }
    }
    let said_of = |(key, runs): (&str, bool)| {
        let of_key: Vec<&(&Load, String, String)> = (refusers.iter())
            .filter(|one| one.1 == key && one.0.takes_runs.is_still() == runs)
            .collect();
        let machines: Vec<&str> = (of_key.iter()).map(|one| one.0.machine.as_str()).collect();
        let who = listed(&machines);
        let mut said = format!("{who} {}", takes(runs, of_key.len() != 1, key));
        let why = of_key.first().map_or("", |one| one.2.as_str());
        if !why.is_empty() && of_key.iter().all(|one| one.2 == why) {
            let _ = write!(said, ", since {why}");
        }
        ("refuses", said)
    };
    keys.into_iter().map(said_of).collect()
}

/// What `hot` over beside several `cools` means where none of them is
/// a place for new work: those whose facts aren't fresh are counted
/// first, since nothing says they have room still, and of the rest,
/// which refuse or which the reading holds no row of, it says what
/// they take, of one by name.
fn no_taker(hot: &str, cools: &[&str], reading: &Reading) -> String {
    let load = |name: &str| reading.machines.iter().find(|one| one.machine == name);
    let unfresh = |name: &str| load(name).is_some_and(|one| one.refuses.is_none() && !one.fresh());
    let rest: Vec<&str> = (cools.iter().copied())
        .filter(|name| !unfresh(name))
        .collect();
    let stale = cools.len() - rest.len();
    if rest.is_empty() {
        return format!(
            "{hot} is over while {stale} machines last said they had room, but none of them \
             says facts fresh enough to place by"
        );
    }
    let known = rest.iter().all(|name| load(name).is_some());
    let runs = (rest.iter())
        .filter(|name| load(name).is_some_and(|one| one.takes_runs.is_still()))
        .count();
    let only = "each takes only work that tolerates what it refuses by";
    let but = match rest.as_slice() {
        [one] if stale > 0 => match load(one) {
            Some(row) => format!("{} {}", unmarked(one), tolerating(row)),
            None => format!("nothing here shows {} takes new work", unmarked(one)),
        },
        _ if !known => "nothing here shows any of them takes new work".to_owned(),
        _ if runs == 0 => only.to_owned(),
        _ if runs == rest.len() => {
            "each takes runs, and of sessions only those that tolerate what it refuses by"
                .to_owned()
        }
        _ => format!("{only}, though runs still go to {runs} of them"),
    };
    let have = format!("{hot} is over while {} machines have room", cools.len());
    match (stale, rest.len()) {
        (0, _) => format!("{have}, but {but}"),
        (1, 1) => format!("{have}, but 1 of them says no fresh facts, and {but}"),
        (1, _) => format!("{have}, but 1 of them says no fresh facts, and of the rest {but}"),
        (_, 1) => format!("{have}, but {stale} of them say no fresh facts, and {but}"),
        _ => format!("{have}, but {stale} of them say no fresh facts, and of the rest {but}"),
    }
}

/// `machines` as a sentence lists them: [`MOST_NAMED`] of them named,
/// each as [`named`] draws it, and the rest counted.
pub(super) fn listed(machines: &[&str]) -> String {
    let names: Vec<String> = (machines.iter().take(MOST_NAMED))
        .map(|one| named(one))
        .collect();
    match (names.as_slice(), machines.len() - names.len()) {
        ([one], 0) => one.clone(),
        ([first @ .., last], 0) => format!("{} and {last}", first.join(", ")),
        (all, more) => format!("{} and {more} more", all.join(", ")),
    }
}

/// What the pack's sentence says, after its figures, of the machines
/// being emptied that hold runs or sessions still ([`Pack::laden`]):
/// how many, the cores of their work that are weighed as landing on
/// the rest, or that no machine is let go where one doesn't say its
/// figures, and which, as [`listed`] names them. Nothing where none
/// does.
pub(super) fn laden(pack: &Pack) -> String {
    let names: Vec<&str> = pack.laden.iter().map(String::as_str).collect();
    let which = listed(&names);
    let (those, their) = match names.len() {
        0 => return String::new(),
        1 => ("1 machine being emptied holds".to_owned(), "its"),
        many => (format!("{many} machines being emptied hold"), "their"),
    };
    let still = format!("; {those} runs or sessions still");
    match pack.laden_cores {
        Some(cores) => format!(
            "{still}, {their} {cores:.0} cores of work weighed as landing on the rest: {which}"
        ),
        None => format!("{still} and not each says its figures, so no machine is let go: {which}"),
    }
}

/// The key `one` refuses by, as a sentence says it: the cordon's in a
/// row kept before the key was said. Between backticks where it is a
/// plain word, as a start names it (`--tolerate`). Any other is quoted
/// as an odd name is ([`named`]): a key is the machine's own word, so
/// none closes the backticks and writes on as the sentence's own.
fn key_of(one: &Load) -> String {
    let key = why_kept(
        one.refuses_by
            .as_deref()
            .unwrap_or(crate::placement::CORDONED),
    );
    let drawn = named(&key);
    if drawn == key {
        format!("`{key}`")
    } else {
        drawn
    }
}

/// The flags held, each in a few words, but a machine that is over
/// said once, with how many have room beside it where more than one
/// does. One that refuses by `reading`'s rows is counted out, as its
/// sentence leaves it out, and so is one whose facts there aren't
/// fresh; where none is left it says which: that none has fresh
/// facts where each is stale, that each refuses or has no fresh
/// facts where some are stale and the rest refuse, and that each
/// refuses where each does, what they refuse said as sessions where
/// runs still go to each ([`Load::takes_runs`]).
pub(super) fn shorts(held: &[Flag], reading: &Reading) -> Vec<String> {
    let load = |name: &str| reading.machines.iter().find(|one| one.machine == name);
    let refuses = |name: &str| load(name).is_some_and(|one| one.refuses.is_some());
    let unheard = |name: &str| load(name).is_some_and(|one| !one.fresh());
    let only_sessions = |hot: &str| {
        (held.iter()).all(|other| match other {
            Flag::HotWhileCool { hot: theirs, cool } if theirs == hot => {
                load(cool).is_some_and(|one| one.takes_runs.is_still())
            }
            _ => true,
        })
    };
    let mut said: Vec<&str> = Vec::new();
    let mut shorts = Vec::new();
    for flag in held {
        let Flag::HotWhileCool { hot, .. } = flag else {
            shorts.push(short(flag));
            continue;
        };
        if said.contains(&hot.as_str()) {
            continue;
        }
        said.push(hot);
        let beside: Vec<&Flag> = (held.iter())
            .filter(|other| {
                matches!(other, Flag::HotWhileCool { hot: theirs, cool }
                    if theirs == hot && !refuses(cool))
            })
            .collect();
        let cools: Vec<&Flag> = (beside.iter().copied())
            .filter(|other| !matches!(other, Flag::HotWhileCool { cool, .. } if unheard(cool)))
            .collect();
        let all = (held.iter())
            .filter(
                |other| matches!(other, Flag::HotWhileCool { hot: theirs, .. } if theirs == hot),
            )
            .count();
        shorts.push(match cools.as_slice() {
            [] if beside.len() == all => {
                format!("{} hot while none with room has fresh facts", unmarked(hot))
            }
            // Some are stale and the rest refuse. It says no more of
            // one that refuses than its row's own word, since a room
            // that lacks a thing still takes runs.
            [] if !beside.is_empty() => {
                format!(
                    "{} hot while each with room refuses or has no fresh facts",
                    unmarked(hot)
                )
            }
            [] if only_sessions(hot) => {
                format!(
                    "{} hot while each with room refuses sessions",
                    unmarked(hot)
                )
            }
            [] => format!("{} hot while each with room refuses", unmarked(hot)),
            [one] => short(one),
            many => format!("{} hot while {} cool", unmarked(hot), many.len()),
        });
    }
    shorts
}

/// The sentence saying what `flag` means and what follows from it, as
/// its word and the rest.
fn sentence(flag: &Flag, reading: &Reading) -> (&'static str, String) {
    let load = |name: &str| reading.machines.iter().find(|one| one.machine == name);
    match flag {
        // A cool machine the reading holds no row of is shown to take
        // none of the work.
        Flag::HotWhileCool { hot, cool } if load(cool).is_none() => (
            "hot while cool",
            format!(
                "{hot} is over while {cool} has room, but nothing here shows {cool} takes \
                 new work",
                hot = unmarked(hot),
                cool = unmarked(cool),
            ),
        ),
        // A cool machine that refuses takes none of the work.
        Flag::HotWhileCool { hot, cool } if load(cool).is_some_and(|one| one.refuses.is_some()) => {
            (
                "hot while cool",
                format!(
                    "{hot} is over while {cool} has room, but {cool} {}",
                    load(cool).map(tolerating).unwrap_or_default(),
                    hot = unmarked(hot),
                    cool = unmarked(cool),
                ),
            )
        }
        // A cool machine whose facts aren't fresh is no place to send
        // work by what it last said; its own flag says why.
        Flag::HotWhileCool { hot, cool } if load(cool).is_some_and(|one| !one.fresh()) => (
            "hot while cool",
            format!(
                "{hot} is over while {cool} last said it had room, but {cool}'s facts aren't \
                 fresh enough to place by, so no new work should go there by them",
                hot = unmarked(hot),
                cool = unmarked(cool),
            ),
        ),
        // A cordoned machine with room goes before one that is over,
        // so the cordon keeps work off the cool one only for a machine
        // within its limits that isn't cordoned, which is no fault of
        // place's weights. With none, the work still goes to the
        // cordoned one.
        Flag::HotWhileCool { hot, cool }
            if load(cool).is_some_and(|one| one.cordoned.is_some()) =>
        {
            let said = if reading.machines.iter().any(takes_as_any) {
                format!(
                    "{hot} is over while {cool} has room, but {cool} is cordoned, so {ONLY_WHERE}",
                    hot = unmarked(hot),
                    cool = unmarked(cool),
                )
            } else {
                format!(
                    "{hot} is over while {cool} has room; new work should go to {cool}, \
                     cordoned as it is, {NONE_WITHIN}, and each minute of this counts against \
                     place's weights",
                    hot = unmarked(hot),
                    cool = unmarked(cool),
                )
            };
            ("hot while cool", said)
        }
        Flag::HotWhileCool { hot, cool } => (
            "hot while cool",
            format!(
                "{hot} is over while {cool} has room; new work should go to {cool}, \
                 and each minute of this counts against place's weights",
                hot = unmarked(hot),
                cool = unmarked(cool),
            ),
        ),
        Flag::Stranded { machine, spent } if spent == "memory" => (
            "stranded",
            format!(
                "{machine}'s memory is nearly all used while its processors idle; \
                 work there waits on memory while the processors go unused",
                machine = unmarked(machine),
            ),
        ),
        Flag::Stranded { machine, .. } => (
            "stranded",
            format!(
                "{machine}'s processors are spent while half its memory or more is \
                 free; work there waits on processors while the memory goes unused",
                machine = unmarked(machine),
            ),
        ),
        Flag::Stale { machine } => (
            "stale",
            stale(machine, load(machine).and_then(|one| one.age)),
        ),
        Flag::Imbalanced => ("imbalanced", imbalanced(reading)),
    }
}

/// What stale facts mean, as a person reads it: how old `machine`'s
/// are where `age` says, or how far ahead they are dated, where its
/// clock or the reader's runs wrong and an age would say nothing, or
/// that they say no time, where no link is to blame.
fn stale(machine: &str, age: Option<i64>) -> String {
    let machine = unmarked(machine);
    if let Some(ahead) = age.filter(|&age| age < 0) {
        return format!(
            "{machine}'s facts are dated {} ahead, too far from now to place by; its clock \
             or this machine's may be wrong, and placing there is placing blind",
            aged(ahead.saturating_neg())
        );
    }
    let Some(old) = age.map(aged) else {
        return format!(
            "{machine}'s facts say no time that can be read for when they were measured, \
             so they can't be placed by; placing there is placing blind"
        );
    };
    format!(
        "{machine}'s facts are {old} old, too old to place by; its link may \
         be slow or down, and placing there is placing blind"
    )
}

/// What placement keeps of a cordoned machine, as the sentences of a
/// machine it would otherwise send new work to end. Of work that
/// doesn't tolerate the cordon's key, which weighs it as any machine.
const ONLY_WHERE: &str = "new work goes there only where no other machine fits as well";

/// What a machine that refuses does, after its name: the key it
/// refuses by is said as a start names it (`--tolerate`).
fn tolerating(one: &Load) -> String {
    takes(one.takes_runs.is_still(), false, &key_of(one))
}

/// What one machine that refuses by `key` does, or `many` of them:
/// where `runs` go there still ([`Load::takes_runs`]) it is said, so
/// no reader takes a room that lacks a token for one closed to
/// builds.
fn takes(runs: bool, many: bool, key: &str) -> String {
    let takes = if many { "take" } else { "takes" };
    if runs {
        format!("{takes} runs, and of sessions only those that tolerate {key}")
    } else {
        format!("{takes} only work that tolerates {key}")
    }
}

/// Why new work still goes to a cordoned machine with room: no
/// machine goes before it ([`takes_as_any`]).
const NONE_WITHIN: &str = "since no machine that isn't cordoned is within its limits";

/// Whether `one` goes before a cordoned machine with room, as far as
/// its row shows: ready, not over, neither cordoned nor refusing, and
/// heard, whatever room it has, since placement orders a cordoned
/// machine after any that isn't and is neither over, saturated nor
/// unheard. A row shows a machine heard by a load said of facts no
/// further from now than may be placed by; one that says no load or
/// no age, or facts dated too far ahead, isn't shown so. A row
/// doesn't say a machine is
/// saturated, or kept lively within its ceiling, so such a one reads
/// as going before here though placement puts it after.
fn takes_as_any(one: &Load) -> bool {
    let heard = one.load.is_some() && one.fresh();
    one.ready && !one.over && one.cordoned.is_none() && one.refuses.is_none() && heard
}

/// What an imbalanced realm means: which machine carries most, which
/// least, and where new work leans, or would but for a cordon.
fn imbalanced(reading: &Reading) -> String {
    let mut known: Vec<&Load> = reading
        .machines
        .iter()
        .filter(|one| one.ready && one.load.is_some())
        .collect();
    known.sort_by(|a, b| b.load.unwrap_or(0.0).total_cmp(&a.load.unwrap_or(0.0)));
    let (Some(most), Some(end)) = (known.first(), known.last()) else {
        return format!("the machines' loads spread past {IMBALANCE:.2}");
    };
    // New work leans to the least loaded machine that takes it: one
    // that refuses is passed over for the next, and so is one whose
    // facts aren't fresh, which placement places none by. A stale
    // one is named only where no other that doesn't refuse is left,
    // and one that refuses only where none is left at all but the
    // one that carries most.
    let others =
        || (known.iter().rev()).filter(|one| one.refuses.is_none() && one.machine != most.machine);
    let least = (others().find(|one| one.fresh()))
        .or_else(|| others().next())
        .unwrap_or(end);
    let per_core = |one: &Load, long: bool| match (one.busy_per_core, long) {
        (Some(each), true) => format!(" and {each:.2} busy sessions a core"),
        (Some(each), false) => format!(" and {each:.2}"),
        (None, _) => String::new(),
    };
    // A machine being emptied is soon the least loaded, so where new
    // work is kept off the least loaded the lean is said as a cordon
    // keeps it, whatever the others are: one over, saturated or
    // unheard doesn't fit as well, and the work still goes to the
    // cordoned.
    let leans = if least.refuses.is_some() {
        format!(
            "which would lean new work to {}, but it {}",
            unmarked(&least.machine),
            tolerating(least)
        )
    } else if !least.fresh() {
        format!(
            "which would lean new work to {}, but its facts can't be placed by",
            unmarked(&least.machine)
        )
    } else if least.cordoned.is_some() {
        format!(
            "which would lean new work to {}, but it is cordoned, so {ONLY_WHERE}",
            unmarked(&least.machine)
        )
    } else {
        format!(
            "so new work leans to {} until the two even out",
            unmarked(&least.machine)
        )
    };
    format!(
        "{} carries {}{}, {} {}{}; place weighs headroom, {leans}",
        unmarked(&most.machine),
        percent(most.load),
        per_core(most, true),
        unmarked(&least.machine),
        percent(least.load),
        per_core(least, false),
    )
}

/// A flag in a few words, for the flags held.
fn short(flag: &Flag) -> String {
    match flag {
        Flag::HotWhileCool { hot, cool } => {
            format!("{} hot while {} cool", unmarked(hot), unmarked(cool))
        }
        Flag::Stranded { machine, .. } => format!("{} stranded", unmarked(machine)),
        Flag::Stale { machine } => format!("{} stale", unmarked(machine)),
        Flag::Imbalanced => "imbalanced".to_owned(),
    }
}
