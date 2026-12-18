//! What a node's own dial says of the machine at its far end, and
//! how a run is taken over the one proof among them that is a name
//! and no key.

use std::sync::OnceLock;

use base64::Engine as _;
use base64::engine::general_purpose::STANDARD;

use super::dial;
use super::runs::RunSaid;
use crate::declared::Kind;
use crate::link::End;
use crate::store::Store;
use crate::wire::{By, Ran, Run};

/// What this node's own dial says of the machine at its far end,
/// beside the key a link came in by ([`End::proven`]).
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Dialled {
    /// Nothing: the other end dialled this one, or this node's dial
    /// pins no name and its place is not the name said, or a way
    /// this node keeps says otherwise of the name it said or the
    /// address dialled ([`reached::Unheld`]), for as long as one
    /// does.
    ///
    /// [`reached::Unheld`]: crate::link::reached::Unheld
    Unpinned,
    /// That a provider's program this node runs reached it, at a
    /// place that isn't the name it said. Its dial pins a name: the
    /// one the node booked the machine under where it made it, and
    /// else the first said over it, which its way keeps from then
    /// ([`pinned`]). It proves no sibling ([`End::proved`]).
    ///
    /// [`pinned`]: crate::link::pinned
    Program,
    /// That a provider's program this node runs reached it at the
    /// very place it names itself as ([`dial::places`]): whoever
    /// wrote this node that place, and the provider that carried the
    /// link there, held it to the name before it said one. It proves
    /// no sibling either.
    Placed,
    /// That it is the machine a line of this node's SSH file reaches:
    /// the dial pins the first name said over it ([`pinned`]), and
    /// SSH held the far end to a host key only as the options this
    /// node dials with say, which it neither sets nor checks: on a
    /// worker its maker's image sets them and tells it the key.
    /// Where this node keeps a way under that name or at that
    /// address, the two are the one way's; where it keeps neither,
    /// the line is its writer's word alone. A line of the file
    /// written from the ways this node holds has no writer but those
    /// ways, and proves no sibling so ([`End::proved`]).
    ///
    /// [`pinned`]: crate::link::pinned
    Line,
    /// That it is the machine a line of this node's SSH file reaches,
    /// and the file that line was read from names the machine there
    /// as it said itself ([`named_by_its_line`]): whoever wrote the
    /// line held its far end to that name before it said one, as a
    /// place that is the name does ([`Self::Placed`]), and SSH
    /// carried the link to the host key told beside it. It is a
    /// sibling proven as any line's far end is ([`Self::Line`]), and
    /// held to the ways kept alike.
    Named,
    /// That it is the machine a word of this node's own start
    /// reaches over SSH, over no line of a file, and that word is
    /// the name it said itself: whoever wrote the word wrote the
    /// name, as whoever wrote a line its file names so did
    /// ([`Self::Named`]), and SSH held the far end to a host key
    /// only as the options this node dials with say, which it
    /// neither sets nor checks. It is proved as such a line's far
    /// end is ([`End::proved`]) and weighed against no way kept: the
    /// ways speak of addresses, and a word with a dot or a colon in it,
    /// as a domain's name and most addresses have, is said by no
    /// far end, since a hello says a mesh name. No key is pinned by
    /// it and no name held: each link over the word is judged
    /// afresh. So a run over it alone is a fenced agent's at the
    /// least ([`End::taken_by_its_dial`]), a secret's value is not
    /// taken over it, and nothing that goes by a name held ahead of
    /// a hello reads it. One that said another name is
    /// [`Self::Unpinned`], and so is the dial held to a file of keys
    /// ([`Connection::keeps_copies`]), whose far end is a worker
    /// whatever it is named.
    ///
    /// [`Connection::keeps_copies`]: crate::link::dial::Connection::keeps_copies
    Word,
}

impl Dialled {
    /// Whether this dial held the far end to the name it said by a
    /// host key told beside that name, before it said one: only a
    /// line of the SSH file that names its machine
    /// ([`Self::Named`]). It is what a node vouches a pick passed
    /// on over (`asks/passed_on.rs`), and no other dial is: a bare
    /// word pins no key, a line that names nothing holds no name,
    /// and a program's way is its provider's word.
    pub(super) const fn holds_to_a_key_named(self) -> bool {
        matches!(self, Self::Named)
    }

    /// What the log says once as a link opens of `other`, a far end
    /// that said a name this node was given before any hello,
    /// whether or not the dial holds it to that name ahead, so the
    /// log tells such a link from one that proves nothing; none of
    /// any other dial.
    pub(super) fn says(self, other: &str) -> Option<String> {
        match self {
            Self::Named => Some(format!(
                "{other} is reached by a line of this node's SSH file that its file names so: \
                 it is held to that name before its hello"
            )),
            Self::Word => Some(format!(
                "{other} is reached over SSH by the name this node's start gives, and said \
                 that name: the word proves it, as far as a name and no key does"
            )),
            Self::Unpinned | Self::Program | Self::Placed | Self::Line => None,
        }
    }
}

/// What this node's dial says of its far end, which said it is
/// `said` ([`Dialled`]): a dial that pins a name, over no way a
/// program keeps, of a machine it doesn't release, is a line of the
/// SSH file, the one such dial there is; one that pins a name over a
/// way that lasts is a provider's program, the one dial that keeps
/// such a way, told apart by whether the place it dialled is that
/// name; and one that pins none and went over SSH to `word`, the
/// address its destination names, is a word of this node's start,
/// which proves the far end that said that very word.
pub(super) fn dialled_over(
    named: Option<&OnceLock<String>>,
    way: Option<&str>,
    (releases, word): (bool, Option<&str>),
    said: &str,
) -> Dialled {
    match (named.is_some(), way, releases) {
        (true, None, false) => Dialled::Line,
        (true, Some(way), _) if dial::places(way, said) => Dialled::Placed,
        (true, Some(_), _) => Dialled::Program,
        (false, None, false) if word == Some(said) => Dialled::Word,
        _ => Dialled::Unpinned,
    }
}

/// What this node's dial of a line of its SSH file says of its far
/// end, which said it is `said`, where the file that line was read
/// from names the machine it reaches `lined` ([`Connection::lined`]):
/// [`Dialled::Named`] where the two are one name, since whoever wrote
/// the line held the far end to it before it said one. One that says
/// another name is that file's machine by nobody's word: it is held
/// to neither name, as the far end of a line its file names nothing
/// for, which the log says. Any other dial is left as `dialled` has
/// it.
///
/// [`Connection::lined`]: crate::link::dial::Connection::lined
pub(super) fn named_by_its_line(dialled: Dialled, lined: Option<&str>, said: &str) -> Dialled {
    let Some(lined) = lined.filter(|_| dialled == Dialled::Line) else {
        return dialled;
    };
    if lined == said {
        return Dialled::Named;
    }
    said!(
        "{said} is reached by a line of this node's SSH file that its file names {lined}: it \
         is held to neither name before its hello, as the far end of a line its file names \
         nothing for"
    );
    dialled
}

impl<S: Store> End<S> {
    /// Whether the name this node dialled is all that proved the
    /// other end ([`Dialled::Word`]), which no key let in, since
    /// this node dialled it: less than a key a hand pinned, so a run
    /// over it is taken as [`Self::taken_by_its_dial`] says and a
    /// secret's value is not taken at all ([`Self::secret`]).
    pub(super) const fn by_the_word_alone(&self) -> bool {
        matches!(self.dialled, Dialled::Word)
    }

    /// `run`, numbered `ask`, as this end hands it to its node where
    /// the name this node dialled is all that proved the other end
    /// ([`Dialled::Word`]) and no key did: a fenced agent's at the
    /// least, whoever its far end says asks, since the name and no
    /// key is less than a key a hand pinned. The person's own is
    /// kept as one they asked, as their own node says of one it
    /// sends on as an agent's. One said as strict is left as it
    /// said, and so is every run over any other proof, and an act
    /// that names no command ([`Run::act`]): what an act runs is
    /// this machine's own declared words, in no fence, whoever asks
    /// it, and one that names a command beside is taken as a run
    /// is, for the node to refuse. The person's asker reads how it
    /// was taken on the run's error output, ahead of what the run
    /// says: a piece the run's window never counted, so the asker's
    /// taking of it lets the run say one piece more before it
    /// waits. An agent's asker reads nothing, since the node fences
    /// an agent's run whatever link it came over. The node may yet
    /// refuse the run, so the line says how it is taken and not
    /// that it runs.
    pub(super) fn taken_by_its_dial(&self, ask: u64, run: Run) -> Run {
        let fenced = By::Agent(Kind::Fence);
        let act = run.act.is_some() && run.command.is_empty();
        if !self.by_the_word_alone() || act || run.by.is_some_and(|by| by >= fenced) {
            return run;
        }
        if run.by == Some(By::Person) {
            let (here, other) = (&self.here, &self.other);
            let told = format!(
                "mycelium: {here} takes this as a fenced agent's, whoever asked it: it \
                 knows {other} only by the name it dialled, and takes a run as the \
                 person's only over a link a key or a line of its SSH file proved the \
                 other end of\n"
            );
            // The link outlives this call, so its loop is there to send it.
            let told = Ran::Err(STANDARD.encode(told));
            let _ = self.runs.saying.send(RunSaid::Ran(ask, told));
        }
        let asked_by = run.asked_by.or(run.by.filter(|by| *by == By::Person));
        Run {
            by: Some(fenced),
            asked_by,
            ..run
        }
    }
}
