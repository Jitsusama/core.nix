//! By which of this machine's records the end of a link reaches a
//! quest it asks for ([`Reach`]), and the one that is no mark of a
//! quest given: this machine's own book of starts, which its node
//! reads for the hold the asking session runs in, or for the session
//! alone where its node proved one that runs in no hold.
//!
//! A session on a worker of this machine, on a machine it made, on a
//! machine beside it or on any other its link proved is read a quest
//! as the same session would be here: by the fence the book wrote for
//! its hold, and not by what its machine was given, since the realm
//! bounds a read and a share only what is copied unasked. The asking
//! end's node says the hold and the session, which it reads of its own
//! records and says of no hold it holds strict; whether they read as
//! here is this machine's node's to say of its own book, asked once
//! across its socket and never tried again. A node that doesn't know
//! the ask, or says a word this build doesn't know, reads as no yes;
//! one that gives no answer at all is said so, as it is of the quest's
//! own ask, since asking again may find it there.
//!
//! A quest this machine holds no folder of is read so too where its
//! node kept a copy of it, read from a machine that node hung from:
//! it is judged by the README the copy keeps ([`read_in`]), and the
//! node answers it of what it kept, to this end alone. So a session
//! on a worker beside reads a quest neither holds while the machine
//! both hang from gives no answer.

use std::io;
use std::path::{Path, PathBuf};

use super::reader::{NONE_HELD, Reader};
use super::tagged::{is_tag, is_tag_or_document};
use super::{
    Answering, Between, NODE_WITHIN, Unreached, Went, one_lined, reaches, reaches_beside, unreached,
};
use crate::client::Client;
use crate::node::document::{kept_home, says_it_is_of, stores_keeping};
use crate::place::recorded_realm;
use crate::share::exchange::Places;
use crate::share::ledger::is_quest;
use crate::unlike::Kind;
use crate::wire::{ReadsAs, ReadsAsHere, Reply, Request, Response};

impl Answering {
    /// It, counting in the file `kept` each quest this machine holds
    /// that it refuses an end that doesn't reach it: a session on
    /// this machine reads any quest it holds, so each is a difference
    /// this machine makes ([`Kind::LinkQuestRead`]). With none it
    /// counts nothing, as an end told no folder of its machine's own.
    pub(in crate::link) fn counting(&self, kept: Option<PathBuf>) -> Self {
        Self {
            unlike: kept,
            ..self.clone()
        }
    }

    /// Says `line` on the log as any is said ([`Self::tell`]), of an
    /// ask that was judged and went as `went`, counted first where
    /// the other end was refused the quest for not reaching it and
    /// `held` says this machine holds a record of it ([`held_here`]).
    /// One this machine's node refused or didn't answer is refused
    /// any session so, and counted as nothing; so is one held on
    /// another machine alone, which a session here is read none of
    /// either, or an end that asks every machine for a quest would be
    /// counted on each of them.
    pub(super) fn tell_judged(&self, line: String, went: &Went, held: (&Path, &str)) {
        let unreached = matches!(
            went,
            Went::Unreached | Went::UnreachedSo(_) | Went::NotAsHere(_) | Went::Unread(_)
        );
        if unreached
            && let Some(kept) = &self.unlike
            && held_here(held.0, held.1)
        {
            crate::unlike::count_in(kept, Kind::LinkQuestRead, None);
        }
        self.tell(line, went);
    }
}

/// Whether the store `quests` holds a record of the quest asked for
/// as `quest`, by its id or by the tag its id ends in: a folder so
/// named. The refusal's words never say which, so only the count
/// does, and it names no quest.
fn held_here(quests: &Path, quest: &str) -> bool {
    if is_quest(quest) {
        return quests.join(quest).is_dir();
    }
    let ends_in =
        |name: &str| is_quest(name) && name.rsplit_once('-').is_some_and(|(_, tag)| tag == quest);
    is_tag(quest)
        && std::fs::read_dir(quests).is_ok_and(|mut records| {
            records.any(|record| {
                record.is_ok_and(|record| record.file_name().to_str().is_some_and(ends_in))
            })
        })
}

/// By which of this machine's records an end reaches a quest.
#[derive(Clone)]
pub(in crate::link) enum Reach {
    /// By what this machine gave it ([`reaches`]): its worker, or a
    /// machine it made, whose ask names no hold and no session.
    Given,
    /// By what the machine that made this one said the other was
    /// given or reaches ([`reaches_beside`]): a machine beside it
    /// whose ask names no hold and no session.
    Beside,
    /// By what the machine that made this one said, as
    /// [`Self::Beside`], and else by this machine's book of starts,
    /// as [`Self::Held`]: a machine beside it, its name proved, for
    /// the session its node says runs where the reader says.
    BesideHeld(Reader),
    /// By what this machine gave it, as [`Self::Given`], and else by
    /// this machine's book of starts, for the session its node says
    /// runs where the reader says ([`reads_as_here`]): its worker, or
    /// a machine it made.
    Held(Reader),
    /// By this machine's book of starts alone, as [`Self::Held`]: a
    /// machine its link proved that is none of those, for the
    /// session its node says runs where the reader says. This
    /// machine gave it nothing and holds nobody's word of what it was
    /// given, so no mark is looked at, and a quest is read to it
    /// only where its README names this machine's realm as its own
    /// ([`says_it_is_of`]): nothing else shows it to be the realm's.
    Proved(Reader),
    /// By what this machine gave it alone, as [`Self::Given`]: its
    /// node said where the asker runs, and this end takes no such
    /// word of it, for the reason said. Nothing proved its name
    /// ahead of its hello as a said fence asks, and the book is
    /// asked of a hold under the name of the machine it is on.
    Untaken(String),
}

impl Reach {
    /// Whether it is of a machine beside this one, or of one that
    /// stands as near: none that hangs from this machine.
    pub(super) const fn beside(&self) -> bool {
        matches!(self, Self::Beside | Self::BesideHeld(_) | Self::Proved(_))
    }

    /// Whether `between.other` reaches `quest` by it, asking the node
    /// at `node` where it goes by the book of starts.
    ///
    /// # Errors
    ///
    /// When that node gave no answer of its book.
    pub(super) fn judge(
        &self,
        node: &Path,
        places: &Places,
        between: &Between,
        quest: &str,
    ) -> io::Result<Result<(), Unreached>> {
        let other = &between.other;
        let (reader, by_marks) = match self {
            Self::Given => return Ok(reaches(places, other, quest)),
            Self::Beside => return Ok(reaches_beside(places, other, quest)),
            Self::Untaken(why) => {
                let by_marks = reaches(places, other, quest);
                return Ok(by_marks.map_err(|by_marks| untaken(by_marks, between, why)));
            }
            Self::Held(reader) => (reader, reaches(places, other, quest)),
            Self::BesideHeld(reader) => (reader, reaches_beside(places, other, quest)),
            Self::Proved(reader) => (reader, Err(Unreached::ByMarks)),
        };
        let Err(by_marks) = by_marks else {
            return Ok(Ok(()));
        };
        let by_book = reads_as_here(node, places, between, reader, quest)?;
        // A proved end was given nothing here, so no word shows the
        // quest to be its realm's but the quest's own: one whose
        // README doesn't name this machine's realm stays as one
        // that keeps its documents home, a person's own among them.
        let shown = || {
            let (stores, realm) = (read_in(places, quest), recorded_realm(&places.state));
            let says = |store: &PathBuf| says_it_is_of(store, quest, &realm);
            !stores.is_empty() && stores.iter().all(says)
        };
        let by_book = match by_book {
            Ok(()) if matches!(self, Self::Proved(_)) && !shown() => Err(Unreached::KeptHome),
            by_book => by_book,
        };
        Ok(by_book.map_err(|by_book| match (by_book, by_marks) {
            // The book's no is told the same whatever a mark says,
            // so the refusal tells nothing of what is held here; a
            // mark this machine couldn't read is its own fault, and
            // the log says that one.
            (Unreached::NotAsHere(why, _), Unreached::Unread(mark)) => {
                Unreached::NotAsHere(why, Some(mark))
            }
            (by_book, Unreached::ByMarks) => by_book,
            (_, by_marks) => by_marks,
        }))
    }

    /// Why `other` is answered nothing of a quest it doesn't reach
    /// by it, in words that name no quest and are the same whether
    /// this machine holds the quest or not.
    pub(super) fn refusal(&self, here: &str, other: &str) -> String {
        match self {
            Self::Given | Self::Held(_) | Self::Untaken(_) => unreached(here, other),
            Self::Beside | Self::BesideHeld(_) => format!(
                "{here} answers {other}, a machine beside it, for a hypha {here} shares \
                 still that the machine that made {here} said {other} was given too or \
                 reaches, and this is none. Ask the machine that gave it"
            ),
            Self::Proved(_) => format!(
                "{here} answers {other} no hypha by an id shaped as none's. Ask by a hypha's id"
            ),
        }
    }

    /// What `between.other` is told of `quest`, refused it as
    /// `unreached`, and how that went, for the log. The end is told
    /// the same of a quest it doesn't reach, of one this machine
    /// can't say it reaches and of one no word of a hold stood for,
    /// so the refusal tells nothing of what is held here; the log
    /// says which it was, and of a quest it doesn't reach whether
    /// the ask named no hold ([`named_none`]). A session read as
    /// here is told what is so of a quest it is answered no
    /// document of ([`no_document`]), and the log says what kept it
    /// ([`kept_from`]). The book's
    /// reason is told as the node said it; the log says it on its
    /// one line, no longer than any other why, or the mark this
    /// machine couldn't read where there is one.
    pub(super) fn refused(
        &self,
        unreached: Unreached,
        between: &Between,
        quest: &str,
    ) -> (Reply, Went) {
        let by_marks = || Err(self.refusal(&between.here, &between.other));
        match unreached {
            Unreached::ByMarks if matches!(self, Self::Given) => {
                (by_marks(), Went::UnreachedSo(named_none(&between.other)))
            }
            Unreached::ByMarks => (by_marks(), Went::Unreached),
            Unreached::KeptHome => (
                Err(no_document(between, quest)),
                Went::UnreachedSo(kept_from(&between.here, matches!(self, Self::Proved(_)))),
            ),
            Unreached::Unread(mark) => (by_marks(), Went::Unread(one_lined(&mark))),
            Unreached::NoWord(why) if matches!(self, Self::Proved(_)) => {
                (Err(no_word(between)), Went::NotAsHere(one_lined(&why)))
            }
            Unreached::NoWord(why) => (by_marks(), Went::NotAsHere(one_lined(&why))),
            Unreached::NotAsHere(why, unread) => (
                Err(not_as_here(between, &why, quest)),
                unread.map_or_else(
                    || Went::NotAsHere(one_lined(&why)),
                    |mark| Went::Unread(one_lined(&mark)),
                ),
            ),
        }
    }
}

/// What `between.other`, an end proved alone ([`Reach::Proved`]), is
/// told where `between.here`'s node gave no word of the hold its
/// ask names: what is so, and no way, since nothing that end does
/// mends it. It is the same whatever is held here.
fn no_word(between: &Between) -> String {
    let Between { here, other } = between;
    format!(
        "{here} answers {other} a hypha by its own book of starts alone, and its node gave no \
         word of the hold the ask names"
    )
}

/// What the log says more of a quest `other` doesn't reach, asked
/// with no hold named: such an ask is judged by what its machine
/// was given alone, and comes of an asker that runs in no hold or
/// of an end from before the word of one.
fn named_none(other: &str) -> String {
    format!(
        "its ask named no hold (its asker runs in none, or {other}'s build is from before that \
         word)"
    )
}

/// What the log says more of a quest the other end doesn't reach,
/// asked for a session `here`'s book reads as one here: the quest
/// keeps its documents home, which is read so of one `here` holds
/// no README of that it can read ([`kept_home`]), and of an end
/// `proved` alone of one whose README doesn't name `here`'s realm.
fn kept_from(here: &str, proved: bool) -> String {
    let unnamed = if proved {
        format!(" or its README doesn't name {here}'s realm")
    } else {
        String::new()
    };
    format!(
        "its session reads as here but the hypha keeps its documents home{unnamed}, or {here} \
         holds no README of it that it can read"
    )
}

/// What `between.other` is told of `quest`, asked for a session
/// `between.here`'s book reads as one here, where that machine
/// holds no README of the quest it can read or the quest keeps its
/// documents home ([`kept_home`]): what is so, which names no share,
/// since none would mend it, and the call any cell is answered by.
/// It tells the two apart no more than the view that call reads
/// does, in the words a worker's node knows it by ([`NONE_HELD`]).
/// The quest is named as it was asked for: the book is asked only
/// of an id shaped as a quest's, or of a tag ([`reads_as_here`]).
fn no_document(between: &Between, quest: &str) -> String {
    let Between { here, other } = between;
    format!(
        "{here}'s node answers {other} no document of {quest}: {NONE_HELD}. Its open view is \
         answered to any cell: `mycelium hyphae show {quest} --open`"
    )
}

/// Whether `error` is of a whole line a node wrote that this build
/// couldn't read, and not of a node that wrote none.
pub(super) fn unreadable(error: &io::Error) -> bool {
    type Inner = dyn std::error::Error + Send + Sync;
    (error.get_ref()).is_some_and(Inner::is::<serde_json::Error>)
}

/// What `by_marks` is of an end whose word of a hold this machine
/// doesn't take, for `why`: the end is told what it is told of any
/// quest it doesn't reach, and the log says, of each quest so
/// refused, why the book wasn't asked.
fn untaken(by_marks: Unreached, between: &Between, why: &str) -> Unreached {
    let Between { here, other } = between;
    match by_marks {
        Unreached::ByMarks => Unreached::NoWord(format!(
            "{here} takes no word of {other}'s of the hold a session runs in: {why}"
        )),
        unread => unread,
    }
}

/// The stores whose README of `quest` says the marks it is read by:
/// this machine's own, where it holds a folder of the quest; and
/// else each folder its node kept a copy of the quest in, read from
/// a machine that node hung from ([`stores_keeping`]), which a
/// session here is read while that machine gives no answer. None
/// where neither holds it.
fn read_in(places: &Places, quest: &str) -> Vec<PathBuf> {
    if places.quests.join(quest).is_dir() {
        return vec![places.quests.clone()];
    }
    stores_keeping(&places.state, quest)
}

/// Whether `quest` keeps its documents home ([`kept_home`]) by any
/// README it is read by ([`read_in`]), which it does where there is
/// none: the node reads one of them, and nothing here says which.
fn keeps_home(places: &Places, quest: &str) -> bool {
    let stores = read_in(places, quest);
    stores.is_empty() || stores.iter().any(|store| kept_home(store, quest))
}

/// Whether the session of `between.other` that runs where `reader`
/// says is read `quest` as the same session would be on this machine:
/// the node at `node` says of its book of starts that the hold reads
/// so, and the quest doesn't keep its documents home ([`keeps_home`]),
/// which is read as kept where its README can't be. The hold asked of
/// is the one the reader's grew below, where its node says one; of
/// a reader that says a session and no hold, as a conversation a pi
/// host runs, the book is asked of the session alone. A
/// tag comes here only where this machine's node answered no one
/// hypha by it ([`super::tagged`]), so it is read as a hypha held
/// nowhere here is, and no folder named as a tag is shaped is read
/// by it.
///
/// # Errors
///
/// When the node gave no answer: it wasn't there, hung up, or said
/// nothing in [`NODE_WITHIN`]. What it answered that is no yes is no
/// error of this kind: [`Unreached::NotAsHere`] with the node's
/// reason where its book reads the hold as none it started, or as
/// one started strict; [`Unreached::ByMarks`] where the reader names
/// no hold and no session, or the id is no quest's, no tag and no
/// document's; [`Unreached::KeptHome`] where the node says yes and
/// the quest keeps its documents home, or is named by a tag or a
/// document's id this machine's index holds none for; and
/// [`Unreached::NoWord`] where the node refused the ask, as a node
/// from before it does, or said a word this build doesn't know.
fn reads_as_here(
    node: &Path,
    places: &Places,
    between: &Between,
    reader: &Reader,
    quest: &str,
) -> io::Result<Result<(), Unreached>> {
    let other = &between.other;
    if !reader.judged() || (!is_quest(quest) && !is_tag_or_document(quest)) {
        return Ok(Err(Unreached::ByMarks));
    }
    let unsaid = format!("its node didn't say whether a hold of {other}'s reads as here");
    let ask = Request::ReadsAsHere(ReadsAsHere {
        machine: other.clone(),
        held: reader.hold().unwrap_or_default().to_owned(),
        session: reader.session.clone(),
    });
    let unread = |why: &str| Unreached::NoWord(format!("{unsaid}: {why}"));
    let asked = Client::connect_within(node, NODE_WITHIN).and_then(|mut node| node.ask(&ask));
    let said = match asked {
        Ok(said) => said,
        // A whole line this build can't read is a word it doesn't
        // know, which is no yes; any other failure is no answer.
        Err(error) if unreadable(&error) => return Ok(Err(unread(&error.to_string()))),
        Err(error) => return Err(io::Error::new(error.kind(), format!("{unsaid}: {error}"))),
    };
    Ok(match said {
        Ok(Response::ReadsAsHere(ReadsAs::Yes))
            if !is_quest(quest) || keeps_home(places, quest) =>
        {
            Err(Unreached::KeptHome)
        }
        Ok(Response::ReadsAsHere(ReadsAs::Yes)) => Ok(()),
        Ok(Response::ReadsAsHere(ReadsAs::No(why))) => Err(Unreached::NotAsHere(why, None)),
        Ok(_) => Err(unread("what it said is no answer to that ask")),
        Err(why) => Err(unread(&why)),
    })
}

/// Why `between.other` is answered nothing of `quest` for a session
/// this machine's book of starts doesn't read as one of its own, for
/// `reason`: in words that are the same whether this machine holds
/// the quest or not, and end on the call any cell is answered by. The
/// call names the quest as it was asked for: a reason comes only of
/// an id shaped as a quest's, or of a tag ([`reads_as_here`]).
fn not_as_here(between: &Between, reason: &str, quest: &str) -> String {
    let Between { here, other } = between;
    format!(
        "{here} reads a hypha to a session of {other}'s as it would to the same session here, \
         by the fence {here}'s own book of starts wrote for its hold, and no hold of {other}'s \
         in that book reads so: {reason}. A hypha's open view is answered to any cell: \
         `mycelium hyphae show {quest} --open`"
    )
}
