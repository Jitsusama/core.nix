//! A quest the other end asks of this machine's node: how an end
//! that asks stands to this one, why one is answered no quest, and
//! the end's answer, handed on to what answers by what each machine
//! was given.

use crate::link::hyphae;
use crate::link::hyphae::reader::Reader;
use crate::link::{End, Here, Lending, There};
use crate::store::Store;

/// How an end that asks this one for a quest stands to it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(in crate::link) enum Beside {
    /// It is this machine's worker, or a machine its node made, and
    /// is answered by what this machine gave it.
    Given,
    /// It is a worker beside this one, a worker too: answered by
    /// what the machine that made this one said both were given,
    /// and past that, where its ask names a hold, by this machine's
    /// book of starts.
    Is,
    /// It would be one beside, once this machine's own node has
    /// said whether it is a worker: what it declares, and for one
    /// held by its reach what the node guards.
    NotYet,
    /// It would be one beside, had its link come in by its own key
    /// or been this node's dial of a line of its SSH file that
    /// proves its far end ([`End::proved`]): its name is its hello's
    /// word alone, or a ways line's place alone reached it.
    Unproven,
    /// It is none of those, and its link proved it ([`End::proved`]):
    /// the machine that made this one, or any machine where this one
    /// or that one is a lasting machine. Only machines of one realm
    /// link, and the realm bounds a read, so it is answered by this
    /// machine's book of starts, for the session its ask names, by
    /// its hold or, where it runs in none, by its id alone, and no
    /// ask that names neither. That book says yes of a
    /// hold it holds no start of, so what keeps a strict session
    /// out is the asking node, which names no hold it holds strict,
    /// and this machine's book only for a hold it began itself.
    /// Whether this end takes the other's word of a hold isn't
    /// asked here (`Sensing::untaken`): [`End::proved`] is the
    /// stronger proof of the name.
    Proved,
    /// It is none of those, and is answered no quest.
    Neither,
}

impl Beside {
    /// Why `other` is answered no quest by `here`, where it isn't.
    pub(in crate::link) fn refusal(self, here: &str, other: &str) -> Option<String> {
        match self {
            Self::Given | Self::Is | Self::Proved => None,
            Self::NotYet => Some(format!(
                "{here} answers {other}, a machine beside it, once {here}'s node has said \
                 whether {here} is a worker; ask again"
            )),
            Self::Unproven => Some(format!(
                "{here} answers a machine beside it only over a link that came in by that \
                 machine's own key, or one it dialled by a line of its SSH file, and this \
                 one with {other} is neither"
            )),
            Self::Neither => Some(format!(
                "{here} answers {other} a hypha only over a link it proves, for a session \
                 the ask names: ask from a session its node holds"
            )),
        }
    }
}

/// Why `other`, which stands to `here` as `stands`, is answered no
/// quest by it, where it isn't ([`Beside::refusal`]). One that would
/// be a machine beside it once `here`'s node has said whether it is
/// a worker is told, where `here` is held by its reach (`held`),
/// whose answer is waited on and who to ask where none comes, ahead
/// of the words a node reads such a refusal by.
pub(in crate::link) fn no_quest_beside(
    stands: Beside,
    held: bool,
    here: &str,
    other: &str,
) -> Option<String> {
    if held && matches!(stands, Beside::NotYet) {
        return Some(format!(
            "{here} answers no machine beside it until its node says what it guards, and \
             where none comes ask whoever started that node; ask again"
        ));
    }
    stands.refusal(here, other)
}

/// How an end that is neither this machine's worker nor a machine it
/// made stands to it when it asks for a quest, by what each end is
/// (`here` and `there`), whether the other `made` this machine, and
/// whether the other is `proven` to be its machine. Only a machine
/// that declared itself a worker, and didn't make this one, is one
/// beside it, and only a machine that declares itself a worker
/// answers one as that: a lasting machine was made by none, so no
/// record it holds is its maker's word. The record is read under the asker's
/// name, so that name must be more than its hello's word: the link
/// came in by a key pinned to it, or this node dialled it by a line
/// of its SSH file ([`End::proved`]), which on a room its maker told
/// it. Of two rooms only one dials, so the key alone left the one
/// that dialled answering the other nothing (KP0L6A 08e261f9).
///
/// The dial proves a place and not a name (20JEF4 85e24afc): the
/// name is the one that line's far end first said, held to the line
/// after. So a room takes each machine its SSH file names at its own
/// word for its name: a room beside it that says another's name
/// there is answered the quests the maker said that other was given
/// and this room holds, where over the key alone it was refused
/// (our council 000075; KP0L6A 5eb7aa43 lands it so). What closes it
/// is a dialled name proven only where the way kept under that name
/// holds the address dialled.
///
/// Any other end that is `proven` stands as one proved alone
/// ([`Beside::Proved`]): the machine that made this one, a lasting
/// machine a worker links, and any machine a lasting one links. No
/// record is read for it, so nothing rests on the name it said but
/// what the log calls it: its session is judged by this machine's
/// own book, and the answer goes back over the link that asked, to
/// the place a key or this node's own SSH file holds it to. Whether
/// the other `made` this machine only keeps it from standing as a
/// worker beside; it proves no maker, and none is needed. An end
/// behind which no node stands is judged of nothing.
pub(in crate::link) const fn stands_beside(
    (here, there): (Here, There),
    made: bool,
    proven: bool,
) -> Beside {
    let worker = !made && matches!(there, There::Worker);
    match here {
        Here::Worker if worker && proven => Beside::Is,
        Here::Worker if worker => Beside::Unproven,
        Here::Asking | Here::Unsaid | Here::Held if worker => Beside::NotYet,
        Here::Worker | Here::Asking | Here::Unsaid | Here::Held | Here::Lasting if proven => {
            Beside::Proved
        }
        _ => Beside::Neither,
    }
}

impl<S: Store> End<S> {
    /// Answers a quest the other end asks of this machine's node, away
    /// from the link's own work, only when the other end is a worker of
    /// this machine or a machine its node made, as for a lend, and this
    /// end holds its node's socket and the marks of what it gave
    /// ([`hyphae::Answering::answer`]); or when it is a machine beside
    /// this one ([`stands_beside`]), answered only by what the machine
    /// that made this one said both were given
    /// ([`hyphae::Answering::answer_beside`]). A worker of this machine,
    /// or a machine it made, whose node says which hold the asking
    /// session runs in, or the session it proved asks in none
    /// (`reader`), is answered as that session would
    /// be here where this machine's book of starts reads it so
    /// ([`hyphae::Answering::answer_held`]), and so is a machine
    /// beside this one, whose name its link proved; never a worker
    /// whose said fences this end hands its node none of
    /// ([`Sensing::untaken`]), which the log says. Any other end its
    /// link proved ([`Beside::Proved`]) is answered so too, by the
    /// book alone, and only an ask that names one so: the machine
    /// that made this one, and any machine where either is lasting.
    ///
    /// [`Sensing::untaken`]: crate::link::asks::senses::Sensing::untaken
    pub(in crate::link) fn hypha_here(
        &self,
        ask: u64,
        (quest, document, by): (String, Option<String>, String),
        reader: Reader,
    ) {
        let asked = hyphae::Asked {
            quest,
            document,
            by,
        };
        let places = self
            .exchange
            .as_ref()
            .map(|exchange| exchange.places().clone());
        let (here, other) = (&self.here, &self.other);
        let stands = if matches!(self.lender, Lending::NotToIt) {
            let homed = &self.homed;
            stands_beside((homed.here, homed.there), homed.made, self.proved())
        } else {
            Beside::Given
        };
        // An end proved alone is answered for a session, and so no
        // ask that names neither a hold nor a session proved.
        let stands = match stands {
            Beside::Proved if !reader.judged() => Beside::Neither,
            stands => stands,
        };
        let beside = matches!(stands, Beside::Is);
        // One a ways line's place alone reached is told what would
        // prove it, and not that no line of this node's dialled it.
        let waits = if matches!(stands, Beside::Unproven) {
            self.waits_on_a_way()
        } else {
            None
        };
        // Where a way kept may yet bear its name out the refusal
        // ends as one to ask again, which a machine's node that counts the
        // machines beside it that refused a quest reads by those last words
        // (`unnamed`, in the node's `worker::hyphae`). It is said wherever
        // this refusal is while a name is awaited, and so for as long as no
        // way kept bears that name out: the link's life, where none ever
        // does.
        let again = if self.awaited.is_some() {
            "; ask again"
        } else {
            ""
        };
        let waits = waits.map(|waits| {
            format!("{here} answers {other}, a machine beside it, no hypha: {waits}{again}")
        });
        let held = matches!(self.homed.here, Here::Held);
        let hands = if let Some(why) = waits.or_else(|| no_quest_beside(stands, held, here, other))
        {
            Err(why)
        } else {
            (self.node.clone().zip(places))
                .ok_or_else(|| format!("{} answers no quest over this link", self.here))
        };
        let between = hyphae::Between {
            here: self.here.clone(),
            other: self.other.clone(),
        };
        let answering = self.answering.clone();
        // The link outlives this call, so its loop is there to send it.
        let reply = move |reply| {
            let _ = answering.send((ask, reply));
        };
        let hyphae = self.hyphae.counting(self.unlike_kept());
        if matches!(stands, Beside::Proved) {
            let reach = hyphae::Reach::Proved(reader);
            hyphae.answer_by(reach, hands, between, asked, reply);
        } else if beside && reader.judged() {
            // Its name is proved, and its node says where a session
            // runs of no hold it holds strict.
            let reach = hyphae::Reach::BesideHeld(reader);
            hyphae.answer_by(reach, hands, between, asked, reply);
        } else if beside {
            hyphae.answer_beside(hands, between, asked, reply);
        } else if reader.judged() {
            let untaken = self.sensing.untaken().map(str::to_owned);
            let held = (asked, untaken.map_or(Ok(reader), Err));
            hyphae.answer_held(hands, between, held, reply);
        } else {
            hyphae.answer(hands, between, asked, reply);
        }
    }
}
