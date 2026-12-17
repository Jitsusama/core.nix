//! What a sprout's seed leaves out, and what is said of the sprout by
//! its id: where its start went, what its seed left out once that
//! start has answered, and how the proof of its session ended.

use std::io::{self, Write};

use crate::flow::Code;
use crate::lines::RefusalLine;
use crate::wire::{Reply, Response, Started};

/// The most letters a refusal that ends on the way to begin its work
/// where it was asked runs to ([`LeftOut::begun_where_named`]).
const MOST_TOLD: usize = 240;

/// The way a sprout nobody named a machine for, asked of the cloud by
/// `machine` and begun nowhere, is begun there all the same, as it
/// ends that sprout's refusal.
fn way_named(machine: &str) -> String {
    format!(
        ". No machine was named for this work, which {machine}, one of the person's own \
         machines, asks of the cloud alone: name that machine to begin it there."
    )
}

/// What a sprout's seed leaves out, kept to be said once its start has
/// answered, since only then is the session it is about known.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LeftOut {
    /// The sprout's own id, which its seed carries where one is sent.
    pub(super) id: String,
    /// Each thing left out, with why, and after them what else its
    /// judging keeps to be said then ([`Self::judged_unruled`]).
    pub(super) reasons: Vec<String>,
    /// The machine that asked it of the cloud, where one did
    /// ([`Self::asked_of_the_cloud`]).
    pub(super) asked_by: Option<String>,
}

impl LeftOut {
    /// `why` a sprout nobody named a machine for went unbegun, asked
    /// on `machine`, one of the person's own outside the cloud, as
    /// its asker is told it: with the way to begin it there after
    /// ([`way_named`]), since such work is asked of the cloud alone
    /// and a refusal that says why no cloud machine took it speaks
    /// of what its asker never asked for. Whole, it runs to no more
    /// than [`MOST_TOLD`] letters: the refusal's own words give way
    /// where it would, cut at the last clause of theirs that fits,
    /// and the way is never cut.
    #[must_use]
    pub fn begun_where_named(why: &str, machine: &str) -> String {
        let way = way_named(machine);
        let own = why.trim_end_matches('.');
        let spare = MOST_TOLD.saturating_sub(way.chars().count());
        let fits = match own.char_indices().nth(spare) {
            Some((past, _)) => {
                let fits = &own[..past];
                fits.rfind([';', ',', ':'])
                    .map_or(fits, |clause| &fits[..clause])
            }
            None => own,
        };
        format!("{fits}{way}")
    }

    /// Whether `why` ends on the way a sprout `machine` asked of the
    /// cloud is begun there all the same
    /// ([`Self::begun_where_named`]): nothing but being asked of the
    /// cloud left such a sprout unbegun.
    #[must_use]
    pub fn ends_on_the_way(why: &str, machine: &str) -> bool {
        why.ends_with(&way_named(machine))
    }

    /// Keeps to be said once its start has answered, by its id and
    /// where it is held as each reason is ([`Self::told`]), that it
    /// was judged while what `machine`, the node's own, declares
    /// wasn't known ([`crate::declared::NotKnown`]), so no rule
    /// declared there moved its work. Whoever keeps the machine then
    /// reads which work began where a rule might have moved it; one
    /// whose start began nowhere says none.
    pub fn judged_unruled(&mut self, machine: &str) {
        self.reasons.push(format!(
            "what {machine} declares wasn't known as this was judged, the reading of its file \
             having given no answer, so no rule it declares moved this work"
        ));
    }

    /// Keeps that `machine`, one of its person's own outside the
    /// cloud, asked it of the cloud, since nothing named a machine
    /// for its work: said once its start has answered, as each
    /// reason is ([`Self::told`]), and added as a way to the words
    /// of a start that began nowhere, for its asker
    /// ([`Self::unbegun`]) and for the log ([`Self::began`]).
    pub fn asked_of_the_cloud(&mut self, machine: &str) {
        self.reasons.push(format!(
            "nothing named a machine for this work, so {machine}, one of the person's own \
             machines, asked it of the cloud"
        ));
        self.asked_by = Some(machine.to_owned());
    }

    /// `why` its start began nowhere, as its asker is told it: with
    /// the way to begin it on the machine that asked it of the
    /// cloud, where one did ([`Self::begun_where_named`]).
    #[must_use]
    pub fn unbegun(&self, why: String) -> String {
        match &self.asked_by {
            Some(machine) => Self::begun_where_named(&why, machine),
            None => why,
        }
    }

    /// What is said of it, given what its start answered: each reason
    /// once a session started, naming the sprout by its id, the machine
    /// it started on and the session holding it, since a seed too long
    /// for its session goes with its id, which then names nothing else;
    /// and nothing where none started, since then no quest is made at
    /// all. A start whose answer was lost on its way back from another
    /// machine counts as none, though it may have started there, and one
    /// that started counts even where its guard then ends it for
    /// beginning in home, which no answer says.
    #[must_use]
    pub fn told(&self, reply: &Reply) -> Vec<String> {
        let Ok(Response::Started(started)) = reply else {
            return Vec::new();
        };
        self.reasons
            .iter()
            .map(|why| format!("{}: {why}", self.on(started)))
            .collect()
    }

    /// The words each line of a sprout that started begins with: its
    /// id, the machine it started on and the hold it is held as there.
    fn on(&self, started: &Started) -> String {
        format!(
            "sprout {} on {}, held as {}",
            self.id, started.machine, started.held
        )
    }

    /// What is said of where its start went, whatever it answered:
    /// the machine it started on and its hold there, the words each
    /// later line of it begins with, or that it began nowhere and why,
    /// in its refusal's own words. Every sprout whose start is asked
    /// says one, a refused start too, so a search of the node's log by
    /// the sprout's id finds where each went; one refused as it is
    /// judged, before any start is asked, says none. A start whose answer
    /// was lost on its way back from another machine says it began
    /// nowhere, though it may have started there, since the node holds
    /// no machine and no hold to say of it. One the node asked of the
    /// cloud ([`Self::asked_of_the_cloud`]) says the way to begin it
    /// after its refusal's own words, which the log keeps whole.
    #[must_use]
    pub fn began(&self, reply: &Reply) -> String {
        match reply {
            Ok(Response::Started(started)) => self.on(started),
            Ok(_) => format!(
                "sprout {} began nowhere: its start answered with no session",
                self.id
            ),
            Err(why) => match &self.asked_by {
                Some(machine) => format!(
                    "sprout {} began nowhere: {}{}",
                    self.id,
                    why.trim_end_matches('.'),
                    way_named(machine)
                ),
                None => format!("sprout {} began nowhere: {why}", self.id),
            },
        }
    }

    /// What is said of the taints `keys` it said its work tolerates,
    /// by its id, the keys as a line says them ([`keys_said`]); and
    /// nothing of one that said none. A machine tainted to keep work
    /// off it takes a sprout that names the taint, so whoever keeps
    /// the machine reads here which sprout named which.
    #[must_use]
    pub fn tolerating(&self, keys: &[String]) -> Option<String> {
        let keys = (!keys.is_empty()).then(|| keys_said(keys))?;
        Some(format!(
            "sprout {} is asked as work tolerating {keys}",
            self.id
        ))
    }

    /// What is said as the proof of `started`'s session ends, whichever
    /// way it ends, under the words its start's line said
    /// ([`Self::began`]): that a session of it is present, or why none
    /// is, in the words its asker's answer opens with. Of a session
    /// present it says no address and no session, which the sessions
    /// listed under its hold say.
    #[must_use]
    pub fn proved(&self, started: &Started, proved: &Reply) -> String {
        let how = match proved {
            Ok(_) => "a session of it is present",
            Err(why) => why,
        };
        format!("{}: {how}", self.on(started))
    }

    /// Writes to `log` what [`Self::told`] says, a line each, as the node
    /// logs it once its start has answered. Each is escaped before it is
    /// written, since the machine and the held are a far node's words and
    /// a log takes a newline as a line's end.
    ///
    /// # Errors
    ///
    /// Where `log` can't be written.
    pub fn tell(&self, reply: &Reply, log: &mut (impl Write + ?Sized)) -> io::Result<()> {
        for said in self.told(reply) {
            line(&said, log)?;
        }
        Ok(())
    }

    /// Writes to `log` what it said its work tolerates
    /// ([`Self::tolerating`]), where it said anything.
    ///
    /// # Errors
    ///
    /// Where `log` can't be written.
    pub fn tell_tolerating(
        &self,
        keys: &[String],
        log: &mut (impl Write + ?Sized),
    ) -> io::Result<()> {
        self.tolerating(keys)
            .map_or(Ok(()), |said| line(&said, log))
    }

    /// Writes to `log` where its start went ([`Self::began`]) and,
    /// after it, what [`Self::tell`] writes.
    ///
    /// # Errors
    ///
    /// Where `log` can't be written.
    pub fn tell_began(&self, reply: &Reply, log: &mut (impl Write + ?Sized)) -> io::Result<()> {
        line(&self.began(reply), log)?;
        self.tell(reply, log)
    }

    /// Writes to `log` how the proof of `started`'s session ended
    /// ([`Self::proved`]).
    ///
    /// # Errors
    ///
    /// Where `log` can't be written.
    pub fn tell_proved(
        &self,
        started: &Started,
        proved: &Reply,
        log: &mut (impl Write + ?Sized),
    ) -> io::Result<()> {
        line(&self.proved(started, proved), log)
    }
}

/// How many of the keys a sprout said its work tolerates one line of
/// a log says; the rest it says as a count.
const KEYS_SAID_MOST: usize = 8;

/// The keys a sprout said its work tolerates, as one line of a log
/// says them: each in quotes as a string is written, so one that
/// holds a comma, a colon or a quote still reads as one key; and the
/// first [`KEYS_SAID_MOST`] and then how many more there were, since
/// a sprout may name more keys than one line says. Each is said
/// whole: a sprout that names one in more characters than
/// [`keys_refused`] lets is refused before a line says it.
#[must_use]
pub fn keys_said(keys: &[String]) -> String {
    let said: Vec<String> = (keys.iter().take(KEYS_SAID_MOST))
        .map(|key| format!("{key:?}"))
        .collect();
    let said = said.join(", ");
    match keys.len().saturating_sub(KEYS_SAID_MOST) {
        0 => said,
        more => format!("{said} and {more} more"),
    }
}

/// How many taints one sprout may name as tolerated
/// ([`keys_refused`]).
const KEYS_NAMED_MOST: usize = 32;

/// How many characters a sprout may name one such taint in, so a
/// line of a log says each key it is let name whole ([`keys_said`]).
const KEY_NAMED_MOST: usize = 64;

/// Why a sprout asked in `realm` that says its work tolerates `keys`
/// is refused, and none where it isn't. It names more than
/// [`KEYS_NAMED_MOST`]; or, naming no more, it names one in more than
/// [`KEY_NAMED_MOST`] characters, the first such as they were said.
/// The count is judged first, so one reason is said and never both,
/// and each ends on the call that names a key in that realm, as a
/// worker socket's other refusals of a sprout end. A key is its
/// asker's own word and nothing else bounds how many a sprout names
/// or how long one is. The command asks this before it asks a node,
/// since a node from before the bound judges nothing, and a node asks
/// it at either socket before any start is asked. A start another
/// node hands on is never asked it: the sprout it came of was, where
/// it was asked.
#[must_use]
pub fn keys_refused(keys: &[String], realm: &str) -> Option<String> {
    let names = format!("`mycelium --realm {realm} sprout --tolerate KEY -- WORDS`");
    if keys.len() > KEYS_NAMED_MOST {
        return Some(format!(
            "a sprout names at most {KEYS_NAMED_MOST} taints its work tolerates, and this one \
             names {}: name only those the machine it is meant for declares, as {names}",
            keys.len()
        ));
    }
    let long = (keys.iter().map(|key| key.chars().count())).find(|long| *long > KEY_NAMED_MOST)?;
    Some(format!(
        "a taint a sprout tolerates is named in at most {KEY_NAMED_MOST} characters, and one \
         here takes {long}: name it as its machine declares it, as {names}"
    ))
}

/// Why an agent's sprout judged on `machine`, the node's own, is
/// refused while what that machine declares isn't known
/// ([`crate::declared::NotKnown`]): a rule declared there says where
/// a sprout's work begins, and one judged as on a machine that
/// declares nothing would begin unmoved with nobody told. It says
/// how to go on, and where the file that gave no answer is named,
/// which the node's log says of each reading given up on.
#[must_use]
pub fn rules_not_known(machine: &str) -> String {
    format!(
        "what {machine} declares isn't known, the reading of its file having given no answer, \
         so a rule it declares for where a sprout's work begins can't be applied. Sprout again \
         in a moment; if it goes on, {machine}'s node's log names the file that gave none."
    )
}

/// The socket a sprout is refused at before any start of it is
/// asked, as a line of the node's log names it ([`Self::said`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RefusedAt {
    /// A worker socket, where a session in a hold asks.
    Worker,
    /// The node's own socket.
    Node,
}

impl RefusedAt {
    /// What a line says in place of a refusal that says back the cell
    /// a sprout named as where its work comes from, which is none.
    pub const NO_CELL: &str = "the cell it says its work comes from isn't a cell";

    /// What a line says in place of a refusal that says back the
    /// quest a sprout named, which is no quest's id.
    pub const NO_QUEST: &str = "the hypha it names isn't a hypha's id";

    /// What a line says in place of a refusal of the id a sprout
    /// named for its quest to be made under, which says that id back
    /// or says it beside a quest that stands.
    pub const NOT_MADE_AS: &str =
        "the id it names for its hypha to be made under isn't one it may name";

    /// What a line says in place of a refusal by `code`: the code's
    /// own clause, since such a refusal says back the folder, the
    /// place or the cell its asker named. A crossing's code is no
    /// sprout's, and is said as that.
    #[must_use]
    pub const fn coded(code: Code) -> &'static str {
        match code {
            Code::NoWork => "it says no work",
            Code::NotACell => Self::NO_CELL,
            Code::NeedsFolder => "the folder it names is a home folder",
            Code::NotHere => "the folder it names isn't one here",
            Code::NoSuchPlace => "the place it names is none here",
            Code::SeveralPlaces => "the place it names is several here",
            Code::NoMachine => "no machine takes it and none is made for it",
            Code::NoFlow | Code::NotText | Code::Unheard | Code::Unreached => {
                "its code is a crossing's, which no sprout is refused by"
            }
        }
    }

    /// The line the node's log says of a sprout refused here before
    /// any start of it is asked, at a worker socket one refused
    /// before its asker's hold is read: that one was refused, at
    /// which socket, and `why`, the words its asker hears or, where
    /// those say back what it named, the clause that stands for them
    /// ([`Self::NO_CELL`], [`Self::NO_QUEST`], [`Self::coded`]). No
    /// later line says a sprout refused so early, so without it
    /// whoever keeps the machine reads nothing of it. It says no
    /// key and no word the asker typed, save that a task of the
    /// node's that fell is said in its own words as they came, which
    /// its panic has written to the node's standard error already;
    /// and it is said once an ask, to sixty in the hour from the
    /// first at each socket and then at most one a minute, counted
    /// apart ([`RefusalLine`]), where it is said ([`Self::say`]) or
    /// written ([`Self::tell`]).
    #[must_use]
    pub fn said(self, why: &str) -> String {
        format!("{}: {why}", self.counted_as().opening())
    }

    /// Writes to `log` the line [`Self::said`] says of `why`, within
    /// the bound on such lines.
    ///
    /// # Errors
    ///
    /// Where `log` can't be written.
    pub fn tell(self, why: &str, log: &mut (impl Write + ?Sized)) -> io::Result<()> {
        self.counted_as().tell(&self.said(why), log)
    }

    /// Says in the node's log the line [`Self::said`] says of `why`,
    /// within the bound on such lines.
    pub fn say(self, why: &str) {
        self.counted_as().say(&self.said(why));
    }

    /// The kind its lines are counted as, which says the socket.
    const fn counted_as(self) -> RefusalLine {
        match self {
            Self::Worker => RefusalLine::AtWorker,
            Self::Node => RefusalLine::AtNode,
        }
    }
}

/// Writes `said` to `log` as one line, escaped first, since a far
/// node's words and a refusal's are in it and a log takes a newline as
/// a line's end.
fn line(said: &str, log: &mut (impl Write + ?Sized)) -> io::Result<()> {
    writeln!(log, "{}", crate::declared::controls_escaped(said))
}
