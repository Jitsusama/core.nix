//! The asks a quest's read makes of other machines over this node's
//! links, kept apart from `../hyphae.rs`, which judges who reads,
//! answers from the node's own index and finds which machines a
//! record names: the machine a node hangs from and the machines
//! beside it, in what order and for how long each is asked, whose
//! answer is taken, and what a refusal says where none answers.
//! Nothing here looks at a store or at a record of what a worker was given.

use std::collections::BTreeMap;
use std::time::Duration;

use super::super::super::hyphae::{Hyphae, KIND};
use super::MOST_BESIDE;
use crate::link::NO_QUEST_ASKED;
use crate::link::hyphae::tagged;
use crate::link::starts::{AskedFor, Asks, NONE_HELD, QUEST_ANSWERED_WITHIN, Unsent};
use crate::wire::{Document, Hypha, Response};

/// What a refusal says after why the machine a node hangs from said
/// nothing of a quest, ahead of each machine beside that was asked
/// and why it answered nothing.
pub(super) const NOR_BESIDE: &str = "; and none of the machines beside it that its record says were given \
                          the hypha too answered for it: ";

/// The most letters of why a machine beside answered nothing that a
/// refusal says, since that machine wrote them.
const WHY_SAID: usize = 200;

/// What a refusal ends with where a machine it names said to ask
/// again: the words an asker knows such a refusal by.
const AGAIN: &str = "; ask again";

/// What stands for the letters cut from a why that said to ask
/// again, and keeps its word.
const CUT_AGAIN: &str = "...; ask again";

/// Whether `why`, a machine's refusal or this node's words for a
/// machine that said nothing, says to ask again: by its last words
/// alone, whatever stands before them, as each refusal that says so
/// ends.
fn says_again(why: &str) -> bool {
    why.ends_with("ask again")
}

/// What a view's refusal says after why the machine a node hangs
/// from said nothing, ahead of the one machine a line here says
/// keeps copies of the quests shared with it and why it answered no
/// view ([`view_or_copy`]).
pub(super) const NOR_COPY: &str = "; nor did the machine a line here says keeps copies of the \
                        hyphae shared with it answer one: ";

/// The most machines beside this one asked for a quest no record
/// names a machine for ([`unnamed`]), the first by name,
/// [`MOST_BESIDE`] at once: as many as a quest is named as given to.
/// A machine asked nothing ([`asked_nothing`]) is none of them.
const MOST_UNNAMED: usize = 32;

/// What a refusal says after why the machine a node hangs from
/// couldn't be asked, ahead of how many machines beside were asked
/// with no record naming them: a count and no names, since none of
/// them is one the maker said was given the quest.
pub(super) const NOR_PROVEN: &str =
    "; nor did any machine beside it that a link here proves answer for it: ";

/// What a refusal ends with where the machines beside were asked
/// for the quest a round ago that found none to hold it, and are
/// asked for it by no ask yet ([`rounded`]). It ends on when to
/// ask, and not on the word an asker takes to ask again at once,
/// which would be for the same answer.
const NOR_LATELY: &str = "; and no machine beside it is asked for this hypha yet: none of those \
                          asked for it within the last minute held it. Ask again once that minute \
                          is out";

/// Whether `refusal` is a machine's own word that it has no
/// document of the quest to give ([`NONE_HELD`]), said to a session
/// its book reads as one there: the quest is as unanswered as with
/// that machine asleep, and another machine may hold it.
fn none_held(refusal: &str) -> bool {
    refusal.contains(NONE_HELD)
}

/// What a reader is told where no machine answered a quest, `why`
/// being how each asked said so, and what the node remembers of it
/// in `hyphae`.
///
/// A round that asked the machines beside ([`far`], [`unnamed`])
/// and ended with none of them, nor the machine the node hangs
/// from, saying to ask again found none to hold the quest, and is
/// remembered so a while. `lately` says such a round is remembered
/// of `quest` still: none of those machines was asked this time,
/// and the refusal ends saying so.
pub(super) fn rounded(hyphae: &Hyphae, quest: &str, lately: bool, why: String) -> String {
    if lately {
        return format!("{why}{NOR_LATELY}");
    }
    let beside = why.contains(NOR_BESIDE) || why.contains(NOR_PROVEN);
    if beside && !says_again(&why) {
        hyphae.unheld.found_none(quest);
    }
    why
}

/// How a link here too old to be asked for a hypha is refused
/// ([`crate::link::carried`]), which says nothing of the hypha: as a
/// link writes it, and as one will once it says hypha. The second is
/// read here ahead of any end that writes it, since an end and its
/// node may be of two builds.
const TOO_OLD: [&str; 2] = [
    "is too old to carry a quest's ask",
    "is too old to carry a hypha's ask",
];

/// How a link refuses a quest's ask for a machine whose own mycelium
/// is older than that ask, and how that machine's end refuses one
/// where it holds no node's socket or no shares to answer by
/// ([`crate::link`], whose tests hold both): neither says anything
/// of the hypha, since that machine answers none at all. Each is
/// here as a link writes it and, after it, as one will once it says
/// hypha, read ahead of any end that writes it as [`TOO_OLD`] is.
const ANSWERS_NONE: [&str; 4] = [
    "is too old to answer a quest asked of it",
    "is too old to answer a hypha asked of it",
    "answers no quest over this link",
    "answers no hypha over this link",
];

/// What is answered through `asks` for the quest, the document and
/// the asker `asked` names in that order, with the machine that
/// answered; or why none did.
///
/// `lender`, the machine a node hangs from, is asked first, and alone
/// where no machine is `beside`. Where some are, they are asked too,
/// all at once, as soon as `lender` is known to say nothing of the
/// quest ([`lenders`]: no link reaches it, its link dropped, it
/// can't answer now, or it answers no quest at all) or once it has
/// said nothing for `after`. What
/// `lender` answers or refuses of the quest is taken where it comes
/// before theirs or by when theirs is looked at, since it answers for
/// more than they can. Once they are asked, the first of them to
/// answer the quest's own record is taken, though `lender` might yet
/// have said otherwise: a machine that says nothing for `after` is
/// waited on no longer than a machine beside takes to answer. One
/// that refuses or answers another quest ends nothing. None is waited
/// on past the one wait a quest's ask has from when this began, so
/// whoever reads through the node waits no longer for more machines
/// asked; and where none answers, the refusal says why `lender`
/// didn't and why each of them didn't ([`cut`]), and ends
/// `; ask again` where `lender` or any of them said to, since each
/// of their words lies inside the refusal and a reader knows one
/// to ask again by its last words.
pub(in super::super) async fn far<'by>(
    asks: &Asks,
    (lender, beside): (&str, &[String]),
    (quest, document, by): (&str, Option<&str>, impl Into<AskedFor<'by>>),
    after: Duration,
) -> Result<(String, Hypha), String> {
    // Where the asker runs is said to each machine asked, which
    // reads it a quest by that as the same session's own would.
    let held: AskedFor<'by> = by.into();
    let began = tokio::time::Instant::now();
    let lender_ask = asks.hypha_within(lender, (quest, document, held), QUEST_ANSWERED_WITHIN);
    tokio::pin!(lender_ask);
    if beside.is_empty() {
        let said = lender_ask.await.map_err(String::from)?;
        return answered(lender, quest, said);
    }
    // Why the lender answered nothing, once it is known that it won't.
    let mut unanswered = tokio::select! {
        biased;
        said = &mut lender_ask => match lenders(lender, quest, said) {
            Ok(word) => return word,
            Err(why) => Some(why),
        },
        () = tokio::time::sleep(after) => None,
    };
    let left = QUEST_ANSWERED_WITHIN.saturating_sub(began.elapsed());
    let mut asking = tokio::task::JoinSet::new();
    for machine in beside {
        ask_apart(&mut asking, (asks, machine), (quest, document, held), left);
    }
    // Why each machine beside answered nothing.
    let mut refused = BTreeMap::new();
    loop {
        tokio::select! {
            biased;
            said = &mut lender_ask, if unanswered.is_none() => match lenders(lender, quest, said) {
                Ok(word) => return word,
                Err(why) => unanswered = Some(why),
            },
            Some(joined) = asking.join_next() => {
                // An ask that stopped names its machine with no why.
                let Ok((machine, said)) = joined else { continue };
                let said = said.map_err(|unsent| unsent.why);
                match said.and_then(|said| answered(&machine, quest, said)) {
                    Ok(read) => return Ok(read),
                    Err(why) => {
                        refused.insert(machine, why);
                    }
                }
            }
            else => break,
        }
    }
    let beside: Vec<String> = beside
        .iter()
        .map(|machine| match refused.get(machine) {
            Some(why) => format!("{machine} ({})", cut(why)),
            None => machine.clone(),
        })
        .collect();
    let again = (unanswered.iter().chain(refused.values())).any(|why| says_again(why));
    Err(format!(
        "{}{NOR_BESIDE}{}{}",
        unanswered.unwrap_or_default(),
        beside.join(", "),
        if again { AGAIN } else { "" }
    ))
}

/// Why a machine beside answered nothing, as a refusal says it:
/// whole where it has no more than [`WHY_SAID`] letters. Of a
/// longer one, its first [`WHY_SAID`] letters; or, where it says
/// to ask again, as many of its first letters as leave room for
/// three dots and that word within [`WHY_SAID`], so the word is
/// kept and no why is said in more.
fn cut(why: &str) -> String {
    let first = |letters: usize| why.chars().take(letters).collect::<String>();
    let said = first(WHY_SAID);
    if said.len() == why.len() || !says_again(why) {
        return said;
    }
    format!("{}{CUT_AGAIN}", first(WHY_SAID - CUT_AGAIN.len()))
}

/// What is answered through `asks` for a quest's open view, named
/// with its asker in `asked` as [`far`] has them, with the machine
/// that answered; or why none did.
///
/// `lender`, the machine a node hangs from, holds the quest whole,
/// so it is asked first and whatever it says stands, a refusal and
/// a word to ask again among them ([`views`]). `keeper`, the one
/// machine a line here says keeps copies of the quests shared with
/// it, is asked only where `lender` is known to have said nothing
/// (it was asked nothing, its link went under the ask, or its wait
/// ran out) or once it has said nothing for `after`; from then the
/// first of the two to answer is taken, `lender` first where both
/// have. `keeper` is asked through the link that says the word as
/// the ask is put and no other ([`Asks::hypha_of_copy`]), and its
/// answer is taken only where it is a view beside the quest's own
/// record that says more than that the quest is kept home
/// ([`copy_of`]); anything else it says ends nothing, and `lender`
/// is waited on still. Neither is waited on past the one
/// wait a quest's ask has from when this began; and where neither
/// answers, the refusal says why `lender` said nothing and why
/// `keeper` answered none.
pub(super) async fn view_or_copy(
    asks: &Asks,
    (lender, keeper): (&str, &str),
    asked: (&str, Option<&str>, &str),
    after: Duration,
) -> Result<(String, Hypha), String> {
    let quest = asked.0;
    let began = tokio::time::Instant::now();
    let lender_ask = asks.hypha_within(lender, asked, QUEST_ANSWERED_WITHIN);
    tokio::pin!(lender_ask);
    // Why the lender said nothing, once it is known that it won't.
    let mut unanswered = tokio::select! {
        biased;
        said = &mut lender_ask => match views(lender, quest, said) {
            Ok(word) => return word,
            Err(why) => Some(why),
        },
        () = tokio::time::sleep(after) => None,
    };
    let left = QUEST_ANSWERED_WITHIN.saturating_sub(began.elapsed());
    // Of the link that says the word as this is put, and of no link
    // that took the keeper's name since it was chosen.
    let keeper_ask = asks.hypha_of_copy((keeper, lender), asked, left);
    tokio::pin!(keeper_ask);
    // Why the keeper answered no view, once it has said so.
    let mut uncopied = None;
    while unanswered.is_none() || uncopied.is_none() {
        tokio::select! {
            biased;
            said = &mut lender_ask, if unanswered.is_none() => match views(lender, quest, said) {
                Ok(word) => return word,
                Err(why) => unanswered = Some(why),
            },
            said = &mut keeper_ask, if uncopied.is_none() => {
                let said = said.map_err(|unsent| unsent.why);
                let read = said.and_then(|said| answered(keeper, quest, said));
                match read.map(|read| (copy_of(&read.1), read)) {
                    Ok((Some(true), read)) => return Ok(read),
                    // It says only that the quest is kept home, as
                    // any end not given it is told: no copy of it.
                    Ok((Some(false), _)) => {
                        uncopied = Some(format!(
                            "{keeper} says only that the hypha keeps its documents home"
                        ));
                    }
                    Ok((None, _)) => {
                        uncopied = Some(format!("{keeper} answered no view of the hypha"));
                    }
                    Err(why) => uncopied = Some(why),
                }
            }
        }
    }
    let why: String = (uncopied.unwrap_or_default().chars())
        .take(WHY_SAID)
        .collect();
    Err(format!(
        "{}{NOR_COPY}{keeper} ({why})",
        unanswered.unwrap_or_default()
    ))
}

/// Whether `answer` is a view of a quest's copy: none where it is
/// no open view, and no copy where the view says only that the
/// quest keeps its documents home, which is what an end that was
/// not given the quest is answered and says nothing of it.
fn copy_of(answer: &Hypha) -> Option<bool> {
    match &answer.document {
        Some(Document::Open(open)) => Some(!open.home),
        _ => None,
    }
}

/// What came of asking `lender`, the machine a node hangs from, for
/// a quest's open view: its word, an answer or a refusal, which
/// stands whatever it is; or why it said nothing: its ask wasn't
/// answered (no link reaches it, its link went, the wait ran out),
/// or this machine's own link refused for it with that machine
/// asked nothing ([`asked_nothing`]). Narrower than [`lenders`]: a
/// word to ask again, and a machine that answers no quest, are that
/// machine's own words of a quest it holds whole, and no copy is
/// read over them.
pub(super) fn views(
    lender: &str,
    quest: &str,
    said: Result<crate::wire::Reply, Unsent>,
) -> Result<Result<(String, Hypha), String>, String> {
    match said {
        Err(unsent) => Err(unsent.why),
        Ok(Err(why)) if asked_nothing(&why) => Err(why),
        Ok(said) => Ok(answered(lender, quest, said)),
    }
}

/// How the machines beside this one answered a quest none of them
/// gave a record of ([`unnamed`]).
#[derive(Debug, PartialEq, Eq)]
pub(in super::super) struct Unanswered {
    /// How many were asked.
    pub(in super::super) asked: usize,
    /// How many of those said they can't answer now, in a refusal
    /// that ends `ask again`.
    pub(in super::super) again: usize,
    /// How many this machine's own links asked nothing
    /// ([`asked_nothing`]), or dropped before they took the ask.
    pub(in super::super) unasked: usize,
}

impl Unanswered {
    /// No machine beside asked, nor passed over.
    pub(super) const NONE: Self = Self {
        asked: 0,
        again: 0,
        unasked: 0,
    };

    /// What a refusal says after why the machine a node hangs from
    /// was asked nothing: how many were asked, no machine named, and
    /// to ask again where any of them said so; nothing where none
    /// was asked.
    pub(super) fn said(&self) -> String {
        match (self.asked, self.again) {
            (0, _) => String::new(),
            (asked, 0) => format!("{NOR_PROVEN}{asked} asked"),
            (asked, again) => {
                format!("{NOR_PROVEN}{asked} asked, {again} of which said to ask again; ask again")
            }
        }
    }

    /// Says on the node's log, for the reader `by`, how many
    /// machines its own links asked nothing, where any: the reader
    /// is told of none of them.
    pub(super) fn told(&self, hyphae: &Hyphae, by: &str) {
        if self.unasked > 0 {
            let found = format!(
                "found this machine's own links asked {} of the machines beside it nothing",
                self.unasked
            );
            hyphae.told_of(by, &found);
        }
    }
}

/// What the machine `lender`, which this node hangs from, answers
/// for the quest, the document and the asker `asked` names in that
/// order; and where it was asked nothing ([`heard`]), or says it
/// has no document of the quest to give ([`none_held`]), and this
/// node `may_ask` them, what the machines beside it answer
/// ([`unnamed`]), all within the one wait a quest's ask has, which
/// begins here as `lender` is asked. `may_ask` is found only where
/// `lender` gave no word that stands.
///
/// # Errors
///
/// Why `lender` answered nothing, and how the machines beside
/// answered where they were asked.
pub(in super::super) async fn hung_then_beside<'by>(
    asks: &Asks,
    lender: &str,
    (quest, document, by): (&str, Option<&str>, impl Into<AskedFor<'by>>),
    may_ask: impl Future<Output = bool>,
) -> Result<(String, Hypha), (String, Unanswered)> {
    let held: AskedFor<'by> = by.into();
    let asked = (quest, document, held);
    let began = tokio::time::Instant::now();
    let said = asks.hypha_within(lender, asked, QUEST_ANSWERED_WITHIN);
    // Why that machine's word of the quest doesn't stand: it was
    // asked nothing, or has no document of the quest to give.
    let why = match heard(said.await) {
        Ok(Err(why)) if none_held(&why) => why,
        Ok(said) => {
            return answered(lender, asked.0, said).map_err(|why| (why, Unanswered::NONE));
        }
        Err(why) => why,
    };
    if !may_ask.await {
        return Err((why, Unanswered::NONE));
    }
    // No record names another machine a link here reaches.
    unnamed(asks, (Some(lender), &[]), asked, began)
        .await
        .map_err(|none| (why, none))
}

/// What the machines beside this one answer for the quest, the
/// document and the asker `asked` names in that order, where no
/// record names any of them for it or this node hangs from none:
/// the first to answer the quest's own record, with its name; or
/// how the rest answered.
///
/// Each machine a link here reaches but `lender`, the machine this
/// node hangs from where it hangs from one, and only those of
/// `named` where this machine's record names any for the quest, is
/// tried in the order of their names: [`MOST_BESIDE`] are out at
/// once, the next asked as
/// one of those answers or refuses, so a machine that says nothing
/// holds one of the eight and not the rest; and no more than
/// [`MOST_UNNAMED`] are asked, all inside the one wait a quest's
/// ask has from `began`, when its asking began. Each is told where
/// the asker runs and answers by its own book of starts, and by its
/// record of what the maker said this machine was given or reaches
/// where the ask names neither. A machine asked nothing
/// ([`asked_nothing`]) isn't counted
/// as asked: this machine's own link refused for it, since nothing
/// proves its far end or the link is too old, or dropped before it
/// took the ask. That is read from the last words of a refusal,
/// which a machine that was asked could write too.
pub(in super::super) async fn unnamed<'by>(
    asks: &Asks,
    (lender, named): (Option<&str>, &[String]),
    (quest, document, by): (&str, Option<&str>, impl Into<AskedFor<'by>>),
    began: tokio::time::Instant,
) -> Result<(String, Hypha), Unanswered> {
    let held: AskedFor<'by> = by.into();
    let reached = asks.reached();
    let mut reached = reached.iter().filter(|machine| {
        Some(machine.as_str()) != lender && (named.is_empty() || named.contains(machine))
    });
    let mut asking = tokio::task::JoinSet::new();
    let mut none = Unanswered::NONE;
    // How many are out, asked and yet to answer.
    let mut out = 0_usize;
    loop {
        while out < MOST_BESIDE && none.asked + out < MOST_UNNAMED {
            // The one wait is spent: no more is asked than was.
            let left = QUEST_ANSWERED_WITHIN.saturating_sub(began.elapsed());
            let Some(machine) = reached.next().filter(|_| !left.is_zero()) else {
                break;
            };
            ask_apart(&mut asking, (asks, machine), (quest, document, held), left);
            out += 1;
        }
        let Some(joined) = asking.join_next().await else {
            return Err(none);
        };
        out -= 1;
        // An ask that stopped asked nothing that is known.
        let Ok((machine, said)) = joined else {
            continue;
        };
        let Ok(said) = heard(said) else {
            none.unasked += 1;
            continue;
        };
        none.asked += 1;
        if matches!(&said, Err(why) if says_again(why)) {
            none.again += 1;
        }
        if let Ok(read) = answered(&machine, quest, said) {
            return Ok(read);
        }
    }
}

/// Whether `refusal` is one this machine wrote for a link of its own
/// with the other machine asked nothing: its end asks no quest over
/// a link nothing proves ([`NO_QUEST_ASKED`]), the link is too old to
/// carry the ask ([`TOO_OLD`]), or the other machine's mycelium is
/// too old to answer one (the first two of [`ANSWERS_NONE`]).
pub(super) fn asked_nothing(refusal: &str) -> bool {
    let unsent = [
        NO_QUEST_ASKED[0],
        NO_QUEST_ASKED[1],
        TOO_OLD[0],
        TOO_OLD[1],
        ANSWERS_NONE[0],
        ANSWERS_NONE[1],
    ];
    unsent.iter().any(|tail| refusal.ends_with(tail))
}

/// Asks `machine` inside `left` for the quest and the document
/// named, saying who it is asked for and where that asker runs, as
/// a task of `asking` that holds its own copy of each word and
/// ends with the machine and what came of its ask.
fn ask_apart(
    asking: &mut tokio::task::JoinSet<(String, Result<crate::wire::Reply, Unsent>)>,
    (asks, machine): (&Asks, &str),
    (quest, document, held): (&str, Option<&str>, AskedFor<'_>),
    left: Duration,
) {
    let (asks, machine) = (asks.clone(), machine.to_owned());
    let named = (quest.to_owned(), document.map(str::to_owned));
    let (by, reader) = (held.by.to_owned(), held.reader.cloned());
    asking.spawn(async move {
        let held = AskedFor {
            by: &by,
            reader: reader.as_ref(),
        };
        let asked = (named.0.as_str(), named.1.as_deref(), held);
        let said = asks.hypha_within(&machine, asked, left).await;
        (machine, said)
    });
}

/// What a machine said to a quest's ask, `said` being what came of
/// it: its answer or its refusal, a wait that ran out or a link that
/// dropped under the ask read as a refusal too, since it may have
/// heard the quest.
///
/// # Errors
///
/// With why, when the machine was asked nothing: no link took the
/// ask, or this machine's own link refused for it
/// ([`asked_nothing`]).
fn heard(said: Result<crate::wire::Reply, Unsent>) -> Result<crate::wire::Reply, String> {
    match said {
        Err(Unsent { why, sent: false }) => Err(why),
        Ok(Err(why)) if asked_nothing(&why) => Err(why),
        Err(unsent) => Ok(Err(unsent.why)),
        Ok(said) => Ok(said),
    }
}

/// What came of asking `lender`, the machine a node hangs from, for
/// `quest`: its word on the quest, an answer or a refusal, which
/// stands; or why it said nothing of it. That is where its ask
/// wasn't answered (no link reaches it, its link dropped, the wait
/// ran out), where it or its link says it can't answer now and to
/// `ask again`, where its link here is too old to carry a quest's
/// ask, where its link's own end asks it no quest ([`NO_QUEST_ASKED`]),
/// where it answers no quest at all ([`ANSWERS_NONE`]), and where
/// it says it has no document of the quest to give ([`none_held`]).
/// Then the quest is as unanswered as with that machine asleep, so
/// the machines beside are asked.
fn lenders(
    lender: &str,
    quest: &str,
    said: Result<crate::wire::Reply, Unsent>,
) -> Result<Result<(String, Hypha), String>, String> {
    match said {
        Err(unsent) => Err(unsent.why),
        Ok(Err(why)) if says_again(&why) || asked_nothing(&why) || none_held(&why) => Err(why),
        Ok(Err(why)) if ANSWERS_NONE.iter().any(|none| why.ends_with(none)) => Err(why),
        Ok(said) => Ok(answered(lender, quest, said)),
    }
}

/// The answer `machine` gave for `quest` in `said`, taken only as
/// that quest's own, the one a tag names among them
/// ([`tagged::names`]) and the one whose record names the document
/// it was asked by ([`tagged::id_answered`]); else why it is none.
fn answered(
    machine: &str,
    quest: &str,
    said: crate::wire::Reply,
) -> Result<(String, Hypha), String> {
    let answer = match said? {
        Response::Hypha(answer) => *answer,
        // No other answer is taken for a quest's ask, and why is said.
        _ => return Err(format!("{machine} answered no hypha")),
    };
    // The link holds an answer to the id asked; the key is what a
    // reader of the kind knows the record by.
    let key = answer.record.get("key").and_then(|key| key.as_str());
    let id = key.and_then(|key| key.strip_prefix(KIND)?.strip_prefix(':'));
    let by_document =
        tagged::is_document(quest) && tagged::id_answered(quest, &answer.record).is_some();
    if !id.is_some_and(|id| by_document || tagged::names(quest, id)) {
        return Err(format!("{machine} answered another hypha than was asked"));
    }
    Ok((machine.to_owned(), answer))
}
