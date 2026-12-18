//! How a machine's take went, asked at a node's socket
//! ([`crate::wire::Request::Stood`]), and how another machine's
//! words are said to whoever reads them here.

use super::Shared;
use crate::hosted_attach;
use crate::record::Session;
use crate::store::Store;
use crate::wire::{NO_SUCH_ASK, Reply, Response};

/// The most characters of why another machine answered nothing that
/// are passed on.
const REFUSAL_MOST: usize = 600;

/// `why` another machine answered nothing, as its end or the link to
/// it said it, made fit for whoever reads it here: each character a
/// log line would escape is said as a space, so none of it moves a
/// reader's terminal, ends its line or turns the way the line reads,
/// and what is past [`REFUSAL_MOST`] characters is left off, saying
/// so. What an agents' machine answers is held to a shape, and why it
/// answered nothing is that machine's choosing as much. The worker socket
/// says its refusal of a machine no link reaches through this too, whose
/// name is the choosing of the session that asked.
pub(super) fn plain(why: &str) -> String {
    let spaced = |said: char| {
        if crate::declared::escaped(said) {
            ' '
        } else {
            said
        }
    };
    let mut plain: String = why.chars().take(REFUSAL_MOST).map(spaced).collect();
    if why.chars().nth(REFUSAL_MOST).is_some() {
        plain.push_str(" (cut short)");
    }
    plain
}

/// What is said in place of a hold that is no id.
pub(super) const NO_ID: &str = "under what is no id";

/// What is said in place of a hold another machine names that
/// something of a hold on this machine bears, or that this machine
/// can't look for among its own ([`crate::hold::lies`]): this node
/// reads an id as a hold of its own first, so words to run beside it
/// would act on that one where it lives, and no id it can't tell
/// from one is said.
pub(super) const AS_ONE_HERE: &str =
    "under an id this node can't tell from a hold of its own, so it isn't repeated";

/// The hold `held` where it is one to repeat: an id a holder could
/// have ([`crate::hold::is_an_id`]), or what a gate's or a lend's
/// run is held as ([`is_a_run`]). A hold another machine answered
/// or a lane's presence names is that machine's word, and a refusal
/// or a notice says a hold beside words to run, so any other is
/// said as [`NO_ID`]. No start is kept under one since 8 December
/// 2026 ([`super::held_by_an_id`]); a book of starts from before may
/// hold one, and a presence may name one at any time.
pub(super) fn repeated(held: &str) -> Option<&str> {
    Some(held).filter(|held| crate::hold::is_an_id(held) || is_a_run(held))
}

/// Whether `held` is shaped as the machine that runs a worker's gate
/// or lend answers its start: `gate-` or `lend-` and twelve
/// lowercase hex digits, the first of the commit or id asked
/// ([`super::run_held_as`]).
fn is_a_run(held: &str) -> bool {
    let digits = held
        .strip_prefix("gate-")
        .or_else(|| held.strip_prefix("lend-"));
    digits.is_some_and(|digits| {
        digits.len() == 12
            && digits
                .bytes()
                .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
    })
}

/// How many lines of one machine's sessions held as what is no
/// hold's id a node says in its log within [`NO_IDS_SAID_FOR`],
/// before it says once that no more of that machine's are said
/// ([`Shared::say_held_as_no_id`]). A line holds a session and the
/// word it is held as, so one session said under another word is
/// another line.
const NO_IDS_OF_ONE: usize = 8;

/// How many lines of holds that are no hold's id a node says within
/// [`NO_IDS_SAID_FOR`], whatever machines they name: the lines that
/// end a machine's share among them, and the last of them the one
/// that says no more are said.
const NO_IDS_MOST: usize = 64;

/// How long a line of a hold that is no hold's id is not said again:
/// until an hour from the first line said once the last hour ended,
/// one hour for every line, as the words another machine made up to
/// be said are paced elsewhere (`facts`'s unknown states), so they
/// spend one hour's lines and never the run's. A session on another
/// machine, whose words are built at each judging, is asked of at
/// each; one on this machine only as it is made again of its
/// presence. Each ask is held to this hour and the same bounds.
const NO_IDS_SAID_FOR: std::time::Duration = std::time::Duration::from_secs(3600);

/// What the lines of holds that are no hold's id say their sessions
/// are, where a line says that no more of them are said.
const HELD_AS_NO_ID: &str = "held as what is no hold's id";

/// What the lines of hosts and conversations that are none say
/// their sessions are ([`Shared::hosted_joins`]), likewise.
const HOSTED_AS_NONE: &str = "in what is no pi host or conversation of one";

/// The lines a node said of late of holds that are no hold's id, or
/// of hosts and conversations that are none: one kind's apart from
/// the other's, each with its own hour and bounds.
#[derive(Debug, Default)]
pub(super) struct NoIds {
    /// Each line said since `since`, with the machine it names.
    said: Vec<(String, String)>,
    /// When the first of them was said.
    since: Option<tokio::time::Instant>,
}

impl NoIds {
    /// What is to be said at `now` of `line`, which names `machine`
    /// and a session that is `what`:
    /// the line, where it wasn't said within [`NO_IDS_SAID_FOR`] of
    /// the first said and fewer than [`NO_IDS_OF_ONE`] others of that
    /// machine were; once for that machine, that no more of its are
    /// said; as the last of [`NO_IDS_MOST`] lines, that no more are
    /// said at all; and nothing past either. The lines said are the
    /// first asked in the hour, so where the sessions are judged in
    /// one order hour after hour the same are said and the rest are
    /// not.
    fn says(
        &mut self,
        (machine, what): (&str, &str),
        line: String,
        now: tokio::time::Instant,
    ) -> Option<String> {
        let lapsed = |since| now.duration_since(since) >= NO_IDS_SAID_FOR;
        if self.since.is_none_or(lapsed) {
            self.said.clear();
            self.since = Some(now);
        }
        let of_one = || self.said.iter().filter(|(one, _)| one == machine);
        let spent = self.said.len() >= NO_IDS_MOST || of_one().count() > NO_IDS_OF_ONE;
        if spent || of_one().any(|(_, said)| *said == line) {
            return None;
        }
        let line = if self.said.len() + 1 == NO_IDS_MOST {
            format!(
                "this node says no more than {NO_IDS_MOST} lines of sessions {what} in the \
                 hour from the first of them, this line the last, so more go unsaid until \
                 that hour ends"
            )
        } else if of_one().count() == NO_IDS_OF_ONE {
            format!(
                "more lines than the {NO_IDS_OF_ONE} said of one machine in one hour of such \
                 lines name a session on {machine} {what}, so no more of its are said until \
                 that hour, begun at the first such line of any machine, ends"
            )
        } else {
            line
        };
        self.said.push((machine.to_owned(), line.clone()));
        Some(line)
    }
}

impl<S: Store> Shared<S> {
    /// Says in this node's log that `session` is said to be held as
    /// `held`, which is no hold's id, so that no words join it
    /// ([`Self::attach`]): naming the session by its address and its
    /// id, so two that say one address read apart, and with the word
    /// said plain and cut ([`plain`]). Until 9 December 2026 nothing
    /// said it, and whoever asked to join such a session was told
    /// that no link reaches its machine. What it gives: whoever keeps
    /// this node reads which machine names a hold no holder gives,
    /// where a person only reads that one cell isn't joined.
    ///
    /// A line is said once within [`NO_IDS_SAID_FOR`], since the
    /// words of a session on another machine are built again each
    /// time the sessions are judged. Which sessions are held so, how
    /// many, and as what, is the word of whoever says their
    /// presences: so [`NO_IDS_OF_ONE`] lines of one machine's are
    /// said in that hour and then, once, that no more of its are,
    /// which leaves another machine's its lines; and [`NO_IDS_MOST`]
    /// lines are said in all, the last of them that no more are, so
    /// the log says where it stopped ([`NoIds::says`]). A session on
    /// this machine has its words built only as it is made again of
    /// its presence, so it is asked of then alone, under the same
    /// hour and bounds: one first made while the hour's lines are
    /// spent goes unsaid while its presence stands.
    ///
    /// A hold shaped as what a gate's or a lend's run is held as
    /// ([`is_a_run`]) is no id a holder gives either, and no words
    /// join it; but it is the shape a lane's presence names, so it
    /// is no line of the log and spends none of the hour's, whether
    /// or not this node asked that run.
    pub(super) fn say_held_as_no_id(&self, session: &Session, held: &str) {
        if is_a_run(held) {
            return;
        }
        let line = format!(
            "{} (session {}) on {} is said to be held as {:?}, which is no hold's id, so this \
             node says no words that join it",
            session.address,
            session.id,
            session.machine,
            plain(held)
        );
        let said = self.judgements.no_ids.lock();
        let mut said = said.unwrap_or_else(std::sync::PoisonError::into_inner);
        let of = (session.machine.as_str(), HELD_AS_NO_ID);
        let says = said.says(of, line, tokio::time::Instant::now());
        drop(said);
        if let Some(line) = says {
            said!("{line}");
        }
    }

    /// Whether the pi host `host` and the conversation `conversation`
    /// that another machine says `session` is in may be words of the
    /// command that joins it from here ([`Self::attach`]): the host
    /// one of this node's realm ([`hosted_attach::host_of`]) and the
    /// conversation one plain word
    /// ([`hosted_attach::shaped_as_a_conversation`]). Where not, it
    /// says in this node's log which session names what, the word
    /// plain and cut ([`plain`]) and what is said of it whole, once
    /// in an hour of such lines and
    /// under the bounds of [`Self::say_held_as_no_id`], counted apart
    /// from the lines of holds. Until 9 December 2026 both were words
    /// of that command whatever they were. What it gives: a word
    /// another machine chose is never one of a command run here
    /// where it could read as an option, and whoever keeps this node
    /// reads which machine said it.
    pub(super) fn hosted_joins(&self, session: &Session, host: &str, conversation: &str) -> bool {
        let why = match hosted_attach::host_of(&self.realm, host) {
            Err(why) => {
                // Why the word as it is said, cut, is no host: a word
                // that is none is none cut too, and where that ever
                // fails, why the whole word is none, cut.
                let cut = hosted_attach::host_of(&self.realm, &plain(host)).err();
                let why = cut.unwrap_or_else(|| plain(&why));
                format!("in a pi host that isn't joined, {why}")
            }
            Ok(()) if hosted_attach::shaped_as_a_conversation(conversation) => return true,
            Ok(()) => format!(
                "in its pi host {host} as {:?}, which is no conversation's id",
                plain(conversation)
            ),
        };
        let line = format!(
            "{} (session {}) on {} is said to be {why}, so this node says no words that join it",
            session.address, session.id, session.machine
        );
        let said = self.judgements.no_hosts.lock();
        let mut said = said.unwrap_or_else(std::sync::PoisonError::into_inner);
        let of = (session.machine.as_str(), HOSTED_AS_NONE);
        let says = said.says(of, line, tokio::time::Instant::now());
        drop(said);
        if let Some(line) = says {
            said!("{line}");
        }
        false
    }

    /// How the take of the build `machine` runs went: this machine's
    /// as its own record says it ([`crate::take::stood::answer`]), to
    /// whoever asks, since it names no session and changes nothing;
    /// and another's as that machine answers over the link reaching
    /// it, passed on whole or not at all. Whoever asks reads the
    /// answer here, at the one node it trusts, and that machine's end
    /// chose each word of it. So an answer that says another
    /// machine's name is refused, since whoever gathers the machines' words
    /// tells them apart by the name each says; so is one with a word out of
    /// the shape an agents' machine says it in
    /// ([`crate::take::stood::Stood::whole`]), and an answer to
    /// anything else. Why that machine answered nothing is heard as
    /// it said it, plain and no longer than its bound ([`plain`]),
    /// and under that machine's name where it begins as a worker
    /// socket's words for a line it doesn't know, which
    /// `mycelium stood` reads at a worker socket as the node it
    /// asked being from before the ask.
    pub(super) async fn stood(&self, machine: &str) -> Reply {
        if machine != self.machine {
            return match self.asks.stood(machine).await {
                Ok(Response::Stood(stood)) if stood.machine != machine => Err(format!(
                    "{machine} answered how its take went under another machine's name, so \
                     nothing of what it said is passed on"
                )),
                Ok(Response::Stood(stood)) if !stood.whole() => Err(format!(
                    "{machine} answered how its take went in words shaped as no room says \
                     them, so nothing of what it said is passed on"
                )),
                Ok(Response::Stood(stood)) => Ok(Response::Stood(stood)),
                Ok(_) => Err(format!(
                    "{machine} answered how its take went with an answer to something else, \
                     so nothing of it is passed on"
                )),
                Err(why) => match plain(&why) {
                    why if why.starts_with(NO_SUCH_ASK) => {
                        Err(format!("{machine} answered: {why}"))
                    }
                    why => Err(why),
                },
            };
        }
        let (builds, machine) = (self.builds.clone(), machine.to_owned());
        // Read apart from the node's own work: it looks at files.
        let read = move || crate::take::stood::answer(&builds, &machine);
        let lender = self.lends_from.as_deref().map(str::to_owned);
        match tokio::task::spawn_blocking(read).await {
            Ok(stood) => Ok(Response::Stood(Box::new(crate::take::stood::Stood {
                lender,
                ..stood
            }))),
            Err(error) => Err(format!("reading how its take went stopped: {error}")),
        }
    }
}
