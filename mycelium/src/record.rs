//! What the network keeps of the mesh, as clients read it: messages said
//! in groups, and the sessions that say them.
//!
//! PROTOCOL.md says what each field means and which machine may write it.

use std::sync::Arc;

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::declared::Kind;
use crate::group::Group;

/// Something said to one or more groups. Written once and never changed:
/// a correction is a new message that names the one it supersedes.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Message {
    /// Unique across the realm.
    pub id: String,
    /// When it was sent, as an RFC 3339 instant.
    pub at: String,
    /// Who sent it: a peer's address or a person's name.
    pub from: String,
    /// The groups it went to.
    pub groups: Vec<Group>,
    /// What the sender wants from those who hear it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub intent: Option<Intent>,
    /// What was said.
    pub text: String,
    /// The message this one answers.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub re: Option<String>,
    /// The message this one replaces.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub supersedes: Option<String>,
    /// The realm it crossed from, by a flow, for one that did.
    #[serde(default, rename = "fromRealm", skip_serializing_if = "Option::is_none")]
    pub from_realm: Option<String>,
    /// The realm it waits to cross into, for one a link carries to a
    /// machine whose node hands it across; no one in its own realm hears
    /// it.
    #[serde(default, rename = "forRealm", skip_serializing_if = "Option::is_none")]
    pub for_realm: Option<String>,
    /// That the hold it answers (`re`) is over on the person's word, said
    /// by a peer other than its holder.
    #[serde(
        default,
        rename = "endsHold",
        skip_serializing_if = "std::ops::Not::not"
    )]
    pub ends_hold: bool,
    /// The process that wrote its file, as the file says, so a sender
    /// reading through a node knows its own message come back; none
    /// where the file names none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pid: Option<u32>,
    /// That its sender is a conversation in a shared host, whose process
    /// its other conversations share, so the process alone isn't its
    /// sender.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub hosted: bool,
    /// A group it invites those it names to join, which each joins on
    /// hearing it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub invite: Option<String>,
    /// Every other field its file says, as it says them, so a field a
    /// sender adds after this node was built reaches those reading
    /// through it, as the harness's hold windows (`starts`, `ends`) do.
    /// Only the unanswered index reads one, `proposes`, and none crosses
    /// a realm.
    #[serde(flatten)]
    pub rest: serde_json::Map<String, Value>,
}

/// What a message asks of those who hear it, in the mesh's words.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Intent {
    /// Put something off until its sender says the hold is over.
    Hold,
    /// Wants an answer.
    Question,
    /// For whoever owns what it is about.
    Finding,
    /// Context only.
    Fyi,
    /// Change course, sent by an orchestrator.
    Pivot,
}

/// Who a record says asked for its session's cell, read as a start
/// reads it ([`crate::wire::Maker::or_none`]).
fn maker_or_none<'de, D: serde::Deserializer<'de>>(
    said: D,
) -> Result<Option<Box<crate::wire::Maker>>, D::Error> {
    crate::wire::Maker::or_none(said).map(|maker| maker.map(Box::new))
}

/// What a record says of its session's return, read so that one a
/// later build says in a shape this one can't read is read as none:
/// it costs a reader the word and not the record.
fn returning_or_none<'de, D: serde::Deserializer<'de>>(
    said: D,
) -> Result<Option<Box<Returning>>, D::Error> {
    let said = Option::<Value>::deserialize(said)?;
    Ok(said.and_then(|said| serde_json::from_value(said).ok()))
}

/// How the return of a session a boot ended stands, as its own
/// machine's node says it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Returns {
    /// Not begun yet: not asked in this boot, or refused for a
    /// cause that may pass and asked again while the boot lasts.
    Waits,
    /// Its node asked a start of it in this boot, and the start was
    /// held.
    Asked,
    /// Refused for good: nothing begins it again before its machine
    /// next boots.
    Failed,
    /// Its node keeps no line of it any more and begins it nowhere:
    /// it runs already, was carried away, or another session stands
    /// by its address.
    LetGo,
}

/// Who begins again a session a boot ended, as its own machine's
/// node says it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Begins {
    /// Its node, by itself, at a look: it asked the start, or asks
    /// it once the session's turn comes or what holds it back
    /// passes. Whoever else would begin it begins nothing.
    Node,
    /// No look of its node begins it, so it comes back only where
    /// another begins it: [`Cause`] says why.
    Hand,
}

/// Why no look of a session's node begins it again
/// ([`Begins::Hand`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Cause {
    /// It ran in a fence this machine's own launcher runs no
    /// command in now, so nothing may begin it there but in that
    /// fence: no wait mends it, only what the machine declares.
    Fence,
    /// Its start was refused for good in this boot.
    Refused,
    /// Its node was started to begin no session after a boot.
    BeginsNone,
    /// Two lines its node keeps each name it as theirs, and neither
    /// took the other over, so nothing there tells which hold it
    /// stood in: no look begins it while both stand.
    KeptTwice,
}

/// A word of a return as it was said, or none where a later build
/// says one this build can't read: it costs a reader the word and
/// not the return.
pub(crate) fn word_or_none<'de, D, T>(said: D) -> Result<Option<T>, D::Error>
where
    D: serde::Deserializer<'de>,
    T: serde::de::DeserializeOwned,
{
    let said = Option::<Value>::deserialize(said)?;
    Ok(said.and_then(|said| serde_json::from_value(said).ok()))
}

/// What a session's own machine's node says of bringing it back
/// after a boot that ended it, from the line that node keeps of the
/// hold it stood in. A word of that node alone: of a session on
/// another machine it is what a link carried of that machine's
/// node's word, without `said`. To be drawn and never weighed.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Returning {
    /// How its return stands.
    pub state: Returns,
    /// The hold the boot ended it in, by its id, which a join asked
    /// for that hold finds it by.
    pub was: String,
    /// The hold that resumes it now, by its id: there only while
    /// exactly one hold on its machine names it by the very word.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hold: Option<String>,
    /// Why, in one line a person reads cold, with no id and no path
    /// in it: always there but for one asked.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub why: Option<String>,
    /// The node's own sentence, in one line, as its log has it, for
    /// a hand.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub said: Option<String>,
    /// Who begins it again: left out of one let go, which nothing
    /// begins. Said on its own machine alone, where a shell that
    /// brings its person's sessions back acts on it; no link
    /// carries it, and no reader of another machine's row acts on
    /// one.
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "word_or_none"
    )]
    pub begins: Option<Begins>,
    /// Why no look of its node begins it, where a hand does; as
    /// `begins`, its own machine's word alone.
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "word_or_none"
    )]
    pub cause: Option<Cause>,
    /// The fence it ran in, as the line its node keeps says it,
    /// strict where the line says none: said wherever `begins`
    /// is, and as `begins` its own machine's word alone. One
    /// that begins it begins it in no looser fence, and a reader
    /// that can't read the word begins nothing by itself.
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "word_or_none"
    )]
    pub ran: Option<Kind>,
}

/// A session as its presence says it stands. Only the machine it runs on
/// writes its presence, and only that machine can say whether it lives.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Session {
    /// Its id, unique across the realm.
    pub id: String,
    /// Its address, by which peers reach it.
    pub address: String,
    /// The machine it runs on.
    pub machine: String,
    /// Its window's title, or the title its start named where its
    /// node's book keeps one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    /// The line it tells its peers about its work.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub working_on: Option<String>,
    /// The groups it hears.
    pub groups: Vec<Group>,
    /// How it stands.
    pub state: State,
    /// What it is doing now, such as a tool's name.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub step: Option<String>,
    /// Since when it has stood as it does.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub since: Option<String>,
    /// The orchestrator it answers to.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub orchestrated_by: Option<String>,
    /// The quest it works on, by id.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub quest: Option<String>,
    /// What it waits on its person for, while it does.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub wants: Option<Want>,
    /// What it landed lately, newest first, as its presence says: what its
    /// orchestrator would otherwise be told in a message.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub landings: Vec<Landing>,
    /// What its plan does next, and what it chose last, as its presence
    /// says.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub doing: Option<Doing>,
    /// Why it exists and what ends it, as its presence's `mission`
    /// says, judged by the node that lists it ([`crate::mesh::mission`]):
    /// there in the one shape, and none where its presence says none or
    /// says one in any other. A record's is read by the same judging.
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::mesh::mission::in_a_record"
    )]
    pub mission: Option<Box<Mission>>,
    /// What it did lately, newest first, as its presence says: its
    /// commits, pushes, changes proposed and merged, and stages moved.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub events: Vec<Event>,
    /// The window it runs in, for going to it. Only a session of this
    /// machine's has one, since a window is reached on its own machine.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub window: Option<Window>,
    /// The id a holder on its machine keeps it by, past any window, which
    /// `mycelium attach` takes up there.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub held: Option<String>,
    /// How many terminals are joined to its holder now, where one holds
    /// it and counts them: a window of the person's on any machine that
    /// joined it is one, whether it said which window it is or not.
    /// None is not known, as of a holder or a node from before the
    /// count, and never nobody there. A word of its machine's node, or
    /// of the link that carried it, to be drawn and never weighed, but
    /// by a machine's look to ease itself, of a session a holder of
    /// its own holds, as it reads whether that one is on the person's
    /// screen.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub joined: Option<u32>,
    /// Since when no terminal is joined to its holder, as an RFC 3339
    /// time, there only while `joined` is 0, and not then where its
    /// holder was told none ever was, until one has joined and left.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unjoined_since: Option<String>,
    /// The cell its machine's node booked as starting it, if that node
    /// started it for one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub started_by: Option<String>,
    /// The cell its start named as owning the work, as its asker said
    /// it, where its machine's node, or the node that relayed its start,
    /// books one: a word, not a proof.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub owner: Option<String>,
    /// The quest the cell that started it worked on as it asked, as that
    /// cell's own presence said, where the same book keeps one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub starter_quest: Option<String>,
    /// Who its start's asker said asked for its cell, a cell or the
    /// person, where the same book keeps one: a word, not a proof, to
    /// be drawn and never weighed. None says only that this node's
    /// book names none now, never that nobody asked: a carry, a hold
    /// started again and a line the book let go each end it. One a
    /// later build says in a shape this one can't read is read as
    /// none, so it costs a reader the word and not the record. Boxed,
    /// so a record naming none pays a pointer for it, as each record
    /// held pays for its room; one naming a maker pays a block more
    /// each time it is copied, to be weighed again should most name
    /// one.
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "maker_or_none"
    )]
    pub made_by: Option<Box<crate::wire::Maker>>,
    /// Who the node that counted its start found asking it, a cell or
    /// the person, where the same book keeps a line that says: of a
    /// start this node counted at its own socket, who its line is
    /// booked as asked by, and of one its maker's node relayed to
    /// it, what that node said. It is a node's reading and no proof,
    /// apart from [`Session::made_by`], the asker's own word, and
    /// like it to be drawn and never weighed. None says only that
    /// the book names nobody now: an agent's start no session
    /// claimed, a start its line says brought a session back or was
    /// a carry's arrival, a relayed one whose asker nobody said and
    /// a line the book let go each say none. Read and boxed as
    /// [`Session::made_by`] is.
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "maker_or_none"
    )]
    pub asked_by: Option<Box<crate::wire::Maker>>,
    /// What its own machine's node says of bringing it back after a
    /// boot that ended it: there only while that node keeps a line
    /// of the hold the boot ended it in, or let it go since the node
    /// started; of a session on another machine, what its link
    /// carried of that machine's node's word. None says the node
    /// brings nothing back for it, or no link said. One a later build says
    /// in a shape this one can't read is read as none. Boxed as
    /// [`Session::made_by`] is.
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "returning_or_none"
    )]
    pub returning: Option<Box<Returning>>,
    /// The ids of the holds it stood in before this one, each a
    /// hold whose line its node still kept as the session came to
    /// be here again, newest first and at most eight, as its own
    /// machine's node says them while it stands in a hold there
    /// ([`Session::held`]): a window that kept one of these ids,
    /// as from before a boot, is led by it to `held`. Empty where
    /// it stands in no hold or stood in none before; of another
    /// machine's, what its link carried of them, and empty where it
    /// carried none. An end from before this reads the row and
    /// drops it.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub held_before: Vec<String>,
    /// The words that join it from a terminal on this machine, when it
    /// is held, or in a pi host, and its machine is in reach. They are
    /// the node's own, to be run as given, but for a session in a pi
    /// host on this machine whose presence says the words that view
    /// it: those are given in their place, and are the session's own
    /// text.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub attach: Option<Vec<String>>,
    /// The pi host it runs in, by the host's own key, when it is one of
    /// many sessions sharing that one process rather than a process of
    /// its own. Its presence's owner is then the host's process, so no
    /// holder is its own, and a viewer joins it through the host.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub host: Option<String>,
    /// The conversation it is within its host, by the id that outlives
    /// the host's restarts, which a viewer joining it through the host
    /// names.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub conversation: Option<String>,
    /// The machines whose links here say it lives there while it is
    /// held here, least first: one session held twice, which nothing
    /// acts on ([`crate::link::starts::Asks::twice`]).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub twice: Vec<String>,
    /// When its machine last wrote its presence.
    pub at: String,
    /// Its presence whole, as its session wrote it, for a reader that
    /// shows more of it than the fields above; a session elsewhere's has
    /// its process taken out, and one whose presence names the machine
    /// reading it has none of it, an empty object
    /// ([`crate::mesh::session`]). Whether it lives is `state`, never
    /// this.
    /// Shared with the store's reading of it, as every copy of the
    /// sessions taken would otherwise copy each presence whole.
    #[serde(default, skip_serializing_if = "is_null")]
    pub presence: Arc<Value>,
}

impl Session {
    /// Whether it goes by `name`, in any case: as its address, or as any
    /// other address its presence says.
    #[must_use]
    pub fn goes_by(&self, name: &str) -> bool {
        self.address.eq_ignore_ascii_case(name)
            || self.presence["addresses"]
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(Value::as_str)
                .any(|address| address.eq_ignore_ascii_case(name))
    }

    /// Whether `name` is its own address ([`own_address`]), in any case,
    /// and one it goes by: the one address no other session says, where
    /// each other it says is its quest's or an older quest's, which
    /// every session of that quest says too.
    #[must_use]
    pub fn says_its_own(&self, name: &str) -> bool {
        self.goes_by(name) && own_address(&self.id).eq_ignore_ascii_case(name)
    }
}

/// The address the session `id` always has, as its harness mints it: the
/// last eight characters of its id, dashes aside, since an id begins
/// with its start time. It is spelt as the id spells it, and the harness
/// says it in capitals, so it is matched in any case. The link keeps a
/// copy of this rule of its own (`sessions_own`) until it reads this.
#[must_use]
pub fn own_address(id: &str) -> String {
    let plain: Vec<char> = id.chars().filter(|one| *one != '-').collect();
    plain[plain.len().saturating_sub(8)..].iter().collect()
}

/// Whether a presence held is none at all.
fn is_null(presence: &Arc<Value>) -> bool {
    presence.is_null()
}

/// What a session waits on its person for.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Want {
    /// What kind of wait, in the mesh's words: a question, an approval,
    /// blocked or an action.
    pub kind: String,
    /// Since when, as an RFC 3339 instant.
    pub since: String,
    /// What it asked or said, in one short line.
    pub said: String,
    /// The whole text it asked in, where it says more than `said`: its
    /// paragraphs and lines as written, for a reader that shows the
    /// question whole. A harness too old to say it leaves it out.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub asked: Option<String>,
}

/// Something a session landed: a change merged, or an item of its plan done.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Landing {
    /// When, as an RFC 3339 instant.
    pub at: String,
    /// What landed, by the name its own place gives it, such as
    /// `mycelium#81` or a plan's item.
    #[serde(rename = "ref")]
    pub reference: String,
    /// What it is, in one plain line.
    pub what: String,
    /// What it means to the person, when it means something to them.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub person: Option<String>,
}

/// What a session's plan does next, and what it chose last.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Doing {
    /// The plan, by id.
    pub plan: String,
    /// The plan's item it works on, by number, where it says one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub item: Option<u32>,
    /// What it does next, in one short line.
    pub next: String,
    /// What it chose last, in one short line, where it says one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub chose: Option<String>,
    /// When it said so, as an RFC 3339 instant.
    pub at: String,
}

/// Why a session exists and what ends it, as its presence's `mission`
/// says in the one shape a node keeps ([`crate::mesh::mission`]),
/// which alone reads one: a record's is read by that judging too.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Mission {
    /// Why it exists, in one line.
    pub purpose: String,
    /// What ends it.
    pub end: Ends,
    /// Who said so: whoever started it, or its own cell.
    pub by: SaidBy,
    /// When it was said, as JavaScript's `toISOString` writes a time.
    pub at: String,
    /// How many times it has changed.
    pub changes: u64,
}

/// What ends a session's mission.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Ends {
    /// What this line says, once it has come about.
    When(String),
    /// Nothing of its own: it stands, as what this names does.
    Standing(Stands),
}

/// What a session whose mission has no end of its own stands as.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Stands {
    /// A keeper.
    Keeper,
    /// An owner.
    Owner,
    /// A lead.
    Lead,
}

/// Who said a session's mission.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum SaidBy {
    /// Whoever started the session.
    Starter,
    /// The session's own cell.
    Cell,
}

/// Something a session did: a commit, a push, a change proposed or
/// merged, or a stage of its plan moved.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Event {
    /// When, as an RFC 3339 instant.
    pub at: String,
    /// What kind of thing it did.
    pub kind: EventKind,
    /// Where: a repository by its key, such as `github:Jitsusama/mycelium`,
    /// or a quest by its id.
    #[serde(rename = "where")]
    pub place: String,
    /// What it is, in one short line.
    pub title: String,
}

/// The kinds of thing a session's events say it did.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum EventKind {
    /// A commit made.
    Commit,
    /// A branch pushed.
    Push,
    /// A change proposed for review.
    Pr,
    /// A change merged.
    Merge,
    /// A plan's stage moved.
    Stage,
}

/// A terminal's window, as the terminal names it: for kitty, the window's
/// id and the socket kitty is told things on.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Window {
    /// The terminal, such as `kitty`.
    pub terminal: String,
    /// The window's id, within its terminal.
    pub id: String,
    /// What the id is unique within, such as kitty's socket.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub within: Option<String>,
    /// The app id the terminal's window was opened with, where whoever
    /// opened it said so, unique to it: the name a compositor lists that
    /// window by (niri's `app_id`), since one terminal process can draw
    /// several windows and its own ids mean nothing to the compositor.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub app_id: Option<String>,
    /// When the window was joined to what it shows, where whoever keeps
    /// it said so: a holder of the terminals joined to its hold, or a
    /// node of the joins here of sessions elsewhere.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub joined_at: Option<jiff::Timestamp>,
}

/// How a session stands.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum State {
    /// Running a turn.
    Busy,
    /// Running and waiting for something to do.
    Idle,
    /// Its process has gone.
    Ended,
    /// Its machine is out of reach, so whether it runs is unknown until a
    /// link comes back.
    Unreachable,
}

#[cfg(test)]
mod tests {
    mod landing;

    use serde_json::json;

    use super::Session;

    // A record is read as a socket's client reads it, from its text: a
    // word read out of a value already held proves less, as a value keeps
    // the last of a key said twice.
    #[test]
    fn a_records_maker_reads_from_its_text_as_said_and_one_unreadable_as_none() {
        let record = |maker: &str| {
            format!(
                r#"{{"id":"019a0000-0000-7000-8000-000000000000","address":"REEF01",
                    "machine":"kestrel","groups":[],"state":"busy",{maker}
                    "at":"2026-11-15T15:50:00Z"}}"#
            )
        };
        let said = |maker: &str| {
            let read: Session = serde_json::from_str(&record(&format!(r#""made_by":{maker},"#)))
                .unwrap_or_else(|why| panic!("a record saying {maker} reads: {why}"));
            let said = serde_json::to_value(&read).expect("a record is said");
            said.get("made_by").cloned()
        };
        assert_eq!(
            said(r#"{"cell":"7WRKR1"}"#),
            Some(json!({"cell": "7WRKR1"}))
        );
        assert_eq!(said(r#""person""#), Some(json!("person")));
        for unreadable in [
            r#"{"crew":["7WRKR1"]}"#,
            r#"{"cell":"not an address"}"#,
            r#"{"cell":"7WRKR1","crew":1}"#,
            r#"{"cell":"7WRKR1","cell":"7WRKR2"}"#,
            r#""people""#,
            r#"["7WRKR1"]"#,
            "7",
            "null",
        ] {
            assert_eq!(
                said(unreadable),
                None,
                "{unreadable} costs a reader the word and not the record"
            );
        }
        // Said twice, it is no record, as any word a record knows is
        // that is said twice.
        let twice = record(r#""made_by":"person","made_by":"person","#);
        assert!(
            serde_json::from_str::<Session>(&twice).is_err(),
            "a record saying it twice doesn't read"
        );
    }

    // Who a node found asking a start is said in the shape a maker
    // is, so a reader of one reads the other, and one a later build
    // says otherwise costs a reader that word alone.
    #[test]
    fn who_a_record_says_its_node_found_asking_reads_as_its_maker_does() {
        let said = |found: &str| {
            let record = format!(
                r#"{{"id":"019a0000-0000-7000-8000-000000000000","address":"REEF01",
                    "machine":"kestrel","groups":[],"state":"busy","asked_by":{found},
                    "at":"2026-11-15T15:50:00Z"}}"#
            );
            let read: Session = serde_json::from_str(&record)
                .unwrap_or_else(|why| panic!("a record saying {found} reads: {why}"));
            let said = serde_json::to_value(&read).expect("a record is said");
            said.get("asked_by").cloned()
        };
        assert_eq!(
            said(r#"{"cell":"7WRKR1"}"#),
            Some(json!({"cell": "7WRKR1"}))
        );
        assert_eq!(said(r#""person""#), Some(json!("person")));
        for unreadable in [r#"{"cell":"not an address"}"#, r#""people""#, "7", "null"] {
            assert_eq!(
                said(unreadable),
                None,
                "{unreadable} costs a reader the word and not the record"
            );
        }
    }

    // A record's mission is read by whoever holds a record as its node
    // judged its presence's, so a reader is given the one shape or
    // none, whichever build wrote the record.
    #[test]
    fn a_records_mission_reads_from_its_text_whole_in_its_shape_and_any_other_as_none() {
        let record = |mission: &str| {
            format!(
                r#"{{"id":"019a0000-0000-7000-8000-000000000000","address":"REEF01",
                    "machine":"kestrel","groups":[],"state":"busy",{mission}
                    "at":"2026-12-12T15:58:00Z"}}"#
            )
        };
        let said = |mission: &str| {
            let read: Session = serde_json::from_str(&record(&format!(r#""mission":{mission},"#)))
                .unwrap_or_else(|why| panic!("a record saying {mission} reads: {why}"));
            let said = serde_json::to_value(&read).expect("a record is said");
            (said.get("mission").cloned(), said["address"].clone())
        };
        let whole = |end: &str| {
            format!(
                r#"{{"purpose":"Carry the oars to the harbour","end":{end},"by":"cell",
                    "at":"2026-12-12T15:56:00.000Z","changes":3}}"#
            )
        };
        for end in [
            r#"{"when":"the oars are stowed"}"#,
            r#"{"standing":"keeper"}"#,
            r#"{"standing":"owner"}"#,
            r#"{"standing":"lead"}"#,
        ] {
            let end_said: serde_json::Value = serde_json::from_str(end).expect("an end");
            assert_eq!(
                said(&whole(end)),
                (
                    Some(json!({
                        "purpose": "Carry the oars to the harbour",
                        "end": end_said,
                        "by": "cell",
                        "at": "2026-12-12T15:56:00.000Z",
                        "changes": 3,
                    })),
                    json!("REEF01")
                ),
                "a mission ending {end} is read whole and said again as it was"
            );
        }
        let sixth = whole(r#"{"standing":"lead"}"#).replacen('{', r#"{"owner":"REEF01","#, 1);
        for unreadable in [
            whole(r#"{"standing":"steward"}"#),
            whole(r#"{"when":"dusk","standing":"lead"}"#),
            whole(r#"{"when":""}"#),
            whole(r#"{"standing":"lead"}"#).replace("15:56:00.000Z", "15:56:00Z"),
            whole(r#"{"standing":"lead"}"#).replace(r#""changes":3"#, r#""changes":3.0"#),
            whole(r#"{"standing":"lead"}"#).replace(r#""by":"cell","#, ""),
            sixth,
            r#""Carry the oars to the harbour""#.to_owned(),
            "7".to_owned(),
            "null".to_owned(),
        ] {
            assert_eq!(
                said(&unreadable),
                (None, json!("REEF01")),
                "{unreadable} costs a reader the word and not the record"
            );
        }
        // Said twice, it is no record, as any word a record knows is
        // that is said twice.
        let once = format!(r#""mission":{},"#, whole(r#"{"standing":"lead"}"#));
        let twice = record(&format!("{once}{once}"));
        assert!(
            serde_json::from_str::<Session>(&twice).is_err(),
            "a record saying it twice doesn't read"
        );
    }
}
